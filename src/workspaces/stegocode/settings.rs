//! The settings dialog and the typed settings: payload rate, cost tuning, PIM fields, worker
//! threads, the resets and the profile line. A refused text stays on screen, marked with its reason, and the value
//! in force stays what it was.

use super::*;
use stego_core::{Tuning, TuningKey, WorkFactor};

/// The tuning keys with a field of their own besides σ, in the core's order.
pub(super) const TUNING_FIELDS: [&str; 5] = ["mul0", "mul12", "mul21", "comp", "loop"];
/// J-UNIWARD's published σ exponent, which changes nothing.
pub(super) const PUBLISHED_SIGMA: i32 = -6;
/// The most threads a job may name; the worker checks the same bound.
pub(super) const MAX_THREADS: usize = 64;
/// Each thread beyond the first takes about 1 MiB in the core's coder and a 1 MiB protected
/// stack in a strict job. Together they may take at most a tenth of the free memory.
const THREAD_BYTES: u64 = 2 * 1024 * 1024;
const THREAD_SHARE: u64 = 10;
/// A profile is one short line; anything longer on the clipboard is not one.
const PROFILE_MAX: usize = 512;

/// The settings in force when the dialog opened, for Cancel.
pub(super) struct Snapshot {
    ints: [i32; 13],
    single_record: bool,
    tuning: SharedString,
}

/// The name of a typed setting in messages.
fn label(key: &str) -> &'static str {
    match key {
        "rate" => "Payload rate",
        "sigma" => "J-UNIWARD σ exponent",
        "mul0" => "Zero transitions (mul0)",
        "mul12" => "Magnitude 1 → 2 (mul12)",
        "mul21" => "Magnitude 2 → 1 (mul21)",
        "comp" => "Block penalty (comp)",
        "loop" => "Balancing rounds (loop)",
        "pim" => "Secret PIM",
        "decoy-pim" => "Decoy PIM",
        _ => "This setting",
    }
}

fn key_info(key: &str) -> Option<&'static TuningKey> {
    Tuning::KEYS.iter().find(|info| info.key == key)
}

/// A rate with three decimals, as its field shows it.
pub(super) fn rate_text(rate: Rate) -> String {
    let thousandths = rate.thousandths();
    format!("{}.{:03}", thousandths / 1000, thousandths % 1000)
}

/// The rate a text names, or why it is refused.
pub(super) fn parse_rate(text: &str) -> Result<Rate, String> {
    Rate::parse(text.trim()).map_err(|_| {
        format!(
            "{}: use a number from {} to {} in steps of 0.001, such as 0.050.",
            label("rate"),
            rate_text(Rate::MIN),
            rate_text(Rate::MAX)
        )
    })
}

/// The rate in force.
pub(super) fn rate(ui: &Main) -> Rate {
    u16::try_from(ui.get_rate_thousandths())
        .ok()
        .and_then(|value| Rate::from_thousandths(value).ok())
        .unwrap_or(Rate::RECOMMENDED)
}

/// One tuning key's text checked against the core's range: the trimmed text, or why not.
pub(super) fn check_key(key: &str, text: &str) -> Result<String, String> {
    let info = key_info(key).ok_or_else(|| "Unknown tuning key.".to_owned())?;
    let text = text.trim();
    // A number alone: a comma or an equals sign would add keys of its own.
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-');
    if plain && Tuning::parse(&format!("{key}={text}")).is_ok() {
        return Ok(text.to_owned());
    }
    let kind = if matches!(key, "loop" | "sigma") {
        "a whole number"
    } else {
        "a number with at most three decimals"
    };
    Err(format!(
        "{}: use {kind} from {} to {}.",
        label(key),
        info.lowest,
        info.highest
    ))
}

/// A PIM from its field, or why it is refused.
pub(super) fn parse_pim(key: &str, text: &str) -> Result<i32, String> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|pim| *pim <= WorkFactor::MAX_PIM)
        .and_then(|pim| i32::try_from(pim).ok())
        .ok_or_else(|| {
            format!(
                "{}: use a whole number from 0 to {}.",
                label(key),
                WorkFactor::MAX_PIM
            )
        })
}

/// The KEY=VALUE pairs of a tuning text.
fn pairs(text: &str) -> Vec<(String, String)> {
    text.split(',')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

/// The tuning in force from the key fields: each taken text, or that key's value in force before
/// when its text is refused. The core's text form, holding only what differs from the default.
pub(super) fn compose(previous: &str, texts: &[(&str, String)]) -> String {
    let before = pairs(previous);
    let parts: Vec<String> = texts
        .iter()
        .filter_map(|(key, text)| {
            check_key(key, text)
                .ok()
                .or_else(|| {
                    before
                        .iter()
                        .find(|(known, _)| known == key)
                        .map(|(_, value)| value.clone())
                })
                .map(|value| format!("{key}={value}"))
        })
        .collect();
    Tuning::parse(&parts.join(","))
        .map(|tuning| tuning.to_string())
        .unwrap_or_else(|_| previous.to_owned())
}

/// What a key's field shows for a tuning text: its value or the neutral one, factors with three
/// decimals as the core counts them.
pub(super) fn key_text(key: &str, tuning: &str) -> String {
    let neutral = key_info(key).map_or("0", |info| info.neutral);
    let value = pairs(tuning)
        .into_iter()
        .find(|(known, _)| known == key)
        .map_or_else(|| neutral.to_owned(), |(_, value)| value);
    if key.starts_with("mul") {
        let (whole, fraction) = value.split_once('.').unwrap_or((&value, ""));
        format!("{whole}.{fraction:0<3}")
    } else {
        value
    }
}

/// The tuning in force: the key fields' tuning, and σ under J-UNIWARD, the only model it fits.
pub(super) fn tuning(ui: &Main, model: CostModel) -> Tuning {
    let mut text = ui.get_tuning_text().to_string();
    let sigma = ui.get_sigma_exponent();
    if model == CostModel::JUniward && sigma != PUBLISHED_SIGMA {
        if !text.is_empty() {
            text.push(',');
        }
        text.push_str(&format!("sigma={sigma}"));
    }
    Tuning::parse(&text).unwrap_or_default()
}

/// The distribution picker's lines for `photos` photos: every photo, or any k of them.
pub(super) fn distribution_options(photos: usize) -> Vec<String> {
    match photos {
        0 => vec!["All photos".into()],
        1 => vec!["Single photo".into()],
        n if n <= stego_core::THRESHOLD_MAX => std::iter::once("All photos".to_owned())
            .chain((2..=n).map(|k| format!("Any {k} of {n}")))
            .collect(),
        _ => vec!["All photos".into()],
    }
}

/// Threads for "Auto": the processor's cores, capped by free memory and by 64.
pub(super) fn auto_threads(cores: usize, free_bytes: u64) -> usize {
    let by_memory = free_bytes / THREAD_SHARE / THREAD_BYTES;
    let by_memory = usize::try_from(by_memory.saturating_add(1)).unwrap_or(usize::MAX);
    cores.min(by_memory).clamp(1, MAX_THREADS)
}

/// The thread picker's lines: Auto with its count, then every manual value.
pub(super) fn thread_options(auto: usize) -> Vec<String> {
    let plural = |n: usize| if n == 1 { "thread" } else { "threads" };
    std::iter::once(format!("Auto · {auto} {}", plural(auto)))
        .chain((1..=MAX_THREADS).map(|n| format!("{n} {}", plural(n))))
        .collect()
}

/// Counts the cores and the free memory again and shows the automatic choice.
pub(super) fn refresh_threads(ui: &Main) {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let free = secret_protection_core::available_memory().unwrap_or(0);
    let auto = auto_threads(cores, free);
    ui.set_auto_threads(i32::try_from(auto).unwrap_or(1));
    ui.set_thread_options(names(thread_options(auto).into_iter()));
}

/// The threads a job uses: the automatic count, or the manual value.
pub(super) fn workers(ui: &Main) -> usize {
    match usize::try_from(ui.get_threads_i()) {
        Ok(0) | Err(_) => usize::try_from(ui.get_auto_threads()).unwrap_or(1),
        Ok(manual) => manual,
    }
    .clamp(1, MAX_THREADS)
}

fn field_texts(ui: &Main) -> [(&'static str, String); 5] {
    [
        ("mul0", ui.get_mul0_text().into()),
        ("mul12", ui.get_mul12_text().into()),
        ("mul21", ui.get_mul21_text().into()),
        ("comp", ui.get_comp_text().into()),
        ("loop", ui.get_loop_text().into()),
    ]
}

/// Marks every refused text and lists the reasons.
pub(super) fn show_checks(ui: &Main) {
    let mut reasons = Vec::new();
    let mut refused = |result: Result<(), String>| match result {
        Ok(()) => false,
        Err(reason) => {
            reasons.push(reason);
            true
        }
    };
    let key = |name: &str, text: SharedString| check_key(name, &text).map(drop);
    let invalid = SettingsCheck {
        rate: refused(parse_rate(&ui.get_rate_text()).map(drop)),
        sigma: refused(key("sigma", ui.get_sigma_text())),
        mul0: refused(key("mul0", ui.get_mul0_text())),
        mul12: refused(key("mul12", ui.get_mul12_text())),
        mul21: refused(key("mul21", ui.get_mul21_text())),
        comp: refused(key("comp", ui.get_comp_text())),
        rounds: refused(key("loop", ui.get_loop_text())),
        pim: refused(parse_pim("pim", &ui.get_pim_text()).map(drop)),
        decoy_pim: refused(parse_pim("decoy-pim", &ui.get_decoy_pim_text()).map(drop)),
    };
    ui.set_invalid(invalid);
    ui.set_settings_error(reasons.join("\n").into());
}

/// Every typed field from the values in force; refused texts are dropped.
pub(super) fn show_texts(ui: &Main) {
    ui.set_rate_text(rate_text(rate(ui)).into());
    ui.set_sigma_text(ui.get_sigma_exponent().to_string().into());
    let tuning = ui.get_tuning_text();
    ui.set_mul0_text(key_text("mul0", &tuning).into());
    ui.set_mul12_text(key_text("mul12", &tuning).into());
    ui.set_mul21_text(key_text("mul21", &tuning).into());
    ui.set_comp_text(key_text("comp", &tuning).into());
    ui.set_loop_text(key_text("loop", &tuning).into());
    ui.set_pim_text(ui.get_pim_i().to_string().into());
    ui.set_decoy_pim_text(ui.get_decoy_pim().to_string().into());
    show_checks(ui);
}

/// Takes a typed value when its text is valid; a refused one leaves the value in force.
pub(super) fn edited(ui: &Main, key: &str, text: &str) {
    match key {
        "rate" => {
            if let Ok(rate) = parse_rate(text) {
                ui.set_rate_thousandths(i32::from(rate.thousandths()));
            }
        }
        "sigma" => {
            if let Some(exponent) = check_key(key, text).ok().and_then(|t| t.parse().ok()) {
                ui.set_sigma_exponent(exponent);
            }
        }
        "pim" => {
            if let Ok(pim) = parse_pim(key, text) {
                ui.set_pim_i(pim);
            }
        }
        "decoy-pim" => {
            if let Ok(pim) = parse_pim(key, text) {
                ui.set_decoy_pim(pim);
            }
        }
        key if TUNING_FIELDS.contains(&key) => {
            let tuning = compose(&ui.get_tuning_text(), &field_texts(ui));
            ui.set_tuning_text(tuning.into());
        }
        _ => {}
    }
    show_checks(ui);
}

fn take(ui: &Main) -> Snapshot {
    Snapshot {
        single_record: ui.get_single_record(),
        ints: [
            ui.get_mode_i(),
            ui.get_spread(),
            ui.get_threshold(),
            ui.get_model_i(),
            ui.get_rule_i(),
            ui.get_rate_thousandths(),
            ui.get_sigma_exponent(),
            ui.get_length_i(),
            ui.get_threads_i(),
            ui.get_pim_i(),
            ui.get_level(),
            ui.get_decoy_pim(),
            ui.get_decoy_level(),
        ],
        tuning: ui.get_tuning_text(),
    }
}

fn restore(ui: &Main, snapshot: &Snapshot) {
    let [
        mode,
        spread,
        threshold,
        model,
        rule,
        rate,
        sigma,
        length,
        threads,
        pim,
        level,
        dpim,
        dlevel,
    ] = snapshot.ints;
    ui.set_single_record(snapshot.single_record);
    ui.set_mode_i(mode);
    ui.set_spread(spread);
    ui.set_threshold(threshold);
    ui.set_model_i(model);
    ui.set_rule_i(rule);
    ui.set_rate_thousandths(rate);
    ui.set_sigma_exponent(sigma);
    ui.set_length_i(length);
    ui.set_threads_i(threads);
    ui.set_pim_i(pim);
    ui.set_level(level);
    ui.set_decoy_pim(dpim);
    ui.set_decoy_level(dlevel);
    ui.set_tuning_text(snapshot.tuning.clone());
    show_texts(ui);
}

/// Every key of the cost tuning back at the value that changes nothing.
pub(super) fn reset_tuning(ui: &Main) {
    ui.set_tuning_text(Tuning::default().to_string().into());
    ui.set_sigma_exponent(PUBLISHED_SIGMA);
    show_texts(ui);
}

/// The writing settings and both work-factor pairs as a fresh start shows them: a decoy under
/// J-UNIWARD and grow1, the recommended rate, every photo needed, automatic threads, PIM 0 and
/// memory level 0.
/// Passwords, texts and files are not settings and stay.
pub(super) fn start(ui: &Main) {
    ui.set_single_record(false);
    let work = WorkFactor::default();
    ui.set_mode_i(index(&Mode::ALL, &Mode::Decoy));
    ui.set_spread(1);
    ui.set_threshold(2);
    ui.set_model_i(index(&CostModel::ALL, &CostModel::JUniward));
    ui.set_rule_i(index(&SiteRule::ALL, &SiteRule::Grow1));
    ui.set_rate_thousandths(i32::from(Rate::RECOMMENDED.thousandths()));
    ui.set_length_i(index(&Length::ALL, &Length::WhenNeeded));
    reset_tuning(ui);
    ui.set_threads_i(0);
    for (pim, level) in [
        (
            Main::set_pim_i as fn(&Main, i32),
            Main::set_level as fn(&Main, i32),
        ),
        (Main::set_decoy_pim, Main::set_decoy_level),
    ] {
        pim(ui, i32::try_from(work.pim()).unwrap_or(0));
        level(ui, i32::try_from(work.memory_level()).unwrap_or(0));
    }
    show_texts(ui);
}

/// A tuning without σ, which has a field of its own, as text; and σ's exponent.
pub(super) fn split_sigma(tuning: &Tuning) -> (String, i32) {
    let all = pairs(&tuning.to_string());
    let sigma = all
        .iter()
        .find(|(key, _)| key == "sigma")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(PUBLISHED_SIGMA);
    let rest: Vec<String> = all
        .into_iter()
        .filter(|(key, _)| key != "sigma")
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    (rest.join(","), sigma)
}

/// Sets every control a profile names: mode, rule, model, tuning, rate and length. Distribution,
/// threads and work factors are not part of a profile and stay.
pub(super) fn apply_profile(ui: &Main, settings: &Settings) {
    let (tuning, sigma) = split_sigma(&settings.tuning);
    ui.set_mode_i(index(&Mode::ALL, &settings.mode));
    ui.set_rule_i(index(&SiteRule::ALL, &settings.site_rule));
    ui.set_model_i(index(&CostModel::ALL, &settings.cost_model));
    ui.set_rate_thousandths(i32::from(settings.rate.thousandths()));
    ui.set_length_i(index(&Length::ALL, &settings.length));
    ui.set_tuning_text(tuning.into());
    ui.set_sigma_exponent(sigma);
    show_texts(ui);
}

/// Where a profile line stands among the core's measured profiles, counted after "Custom" at 0.
pub(super) fn measured_index(profile: &str) -> i32 {
    Settings::PROFILES
        .iter()
        .position(|measured| *measured == profile)
        .map_or(0, |found| i32::try_from(found + 1).unwrap_or(0))
}

/// Reads a profile line and applies it; a refused line changes nothing and says why.
pub(super) fn paste_profile(ui: &Main, text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() || text.len() > PROFILE_MAX || text.contains(char::is_whitespace) {
        return Err("the clipboard does not hold a profile line".into());
    }
    let settings = Settings::from_profile(text).map_err(|error| error.to_string())?;
    apply_profile(ui, &settings);
    Ok(settings.profile())
}

fn note(ui: &Main, text: &str, bad: bool) {
    ui.set_settings_note(text.into());
    ui.set_settings_note_bad(bad);
}

pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, edits) = (ui.as_weak(), Rc::clone(state));
    ui.on_setting_edited(move |key, text| {
        if let Some(ui) = weak.upgrade() {
            edited(&ui, &key, &text);
            refresh(&ui, &mut edits.borrow_mut(), true);
        }
    });
    let (weak, opening) = (ui.as_weak(), Rc::clone(state));
    ui.on_open_settings(move || {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_busy() {
            return;
        }
        refresh_threads(&ui);
        opening.borrow_mut().settings_snapshot = Some(take(&ui));
        show_texts(&ui);
        note(&ui, "", false);
        ui.invoke_show_settings_popup();
    });
    let (weak, cancelling) = (ui.as_weak(), Rc::clone(state));
    ui.on_cancel_settings(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut state = cancelling.borrow_mut();
        if let Some(snapshot) = state.settings_snapshot.take() {
            restore(&ui, &snapshot);
        }
        ui.invoke_hide_settings_popup();
        refresh(&ui, &mut state, true);
    });
    let (weak, closing) = (ui.as_weak(), Rc::clone(state));
    ui.on_done_settings(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut state = closing.borrow_mut();
        state.settings_snapshot = None;
        show_texts(&ui);
        ui.invoke_hide_settings_popup();
        refresh(&ui, &mut state, true);
    });
    wire_resets(ui, state);
    wire_profile(ui, state);
}

fn wire_resets(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, resetting) = (ui.as_weak(), Rc::clone(state));
    ui.on_reset_tuning(move || {
        if let Some(ui) = weak.upgrade() {
            reset_tuning(&ui);
            note(&ui, "The cost tuning is back at its defaults.", false);
            refresh(&ui, &mut resetting.borrow_mut(), true);
        }
    });
    let (weak, resetting) = (ui.as_weak(), Rc::clone(state));
    ui.on_reset_all_settings(move || {
        if let Some(ui) = weak.upgrade() {
            start(&ui);
            note(&ui, "Every setting is back as StegoCode starts.", false);
            refresh(&ui, &mut resetting.borrow_mut(), true);
        }
    });
}

fn wire_profile(ui: &Main, state: &Rc<RefCell<State>>) {
    let weak = ui.as_weak();
    ui.on_copy_profile(move || {
        let Some(ui) = weak.upgrade() else { return };
        match clipboard::write(&ui.get_profile_text()) {
            Ok(()) => note(
                &ui,
                "Profile copied. It holds no passwords or work factors.",
                false,
            ),
            Err(error) => note(&ui, &error, true),
        }
    });
    let (weak, choosing) = (ui.as_weak(), Rc::clone(state));
    ui.on_measured_chosen(move || {
        let Some(ui) = weak.upgrade() else { return };
        let chosen = usize::try_from(ui.get_measured_i())
            .ok()
            .and_then(|place| place.checked_sub(1))
            .and_then(|place| Settings::PROFILES.get(place));
        if let Some(text) = chosen {
            match Settings::from_profile(text) {
                Ok(settings) => {
                    apply_profile(&ui, &settings);
                    note(
                        &ui,
                        &format!("Measured profile applied: {text}. Rate and length are at the core's defaults."),
                        false,
                    );
                }
                Err(error) => note(&ui, &error.to_string(), true),
            }
        }
        // "Custom" changes nothing; the picker goes back to what is in force.
        refresh(&ui, &mut choosing.borrow_mut(), true);
    });
    let (weak, pasting) = (ui.as_weak(), Rc::clone(state));
    ui.on_paste_profile(move || {
        let Some(ui) = weak.upgrade() else { return };
        match clipboard::read().and_then(|text| paste_profile(&ui, &text)) {
            Ok(profile) => {
                note(&ui, &format!("Profile applied: {profile}"), false);
                refresh(&ui, &mut pasting.borrow_mut(), true);
            }
            Err(error) => {
                let reason = error.trim_end_matches('.');
                note(
                    &ui,
                    &format!("The profile was not applied: {reason}."),
                    true,
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_takes_thousandths_from_its_range_and_refuses_the_rest() {
        assert_eq!(parse_rate("0.050").map(Rate::thousandths), Ok(50));
        assert_eq!(parse_rate(" 0.001 ").map(Rate::thousandths), Ok(1));
        assert_eq!(parse_rate("1").map(Rate::thousandths), Ok(1000));
        assert_eq!(parse_rate("0.25").map(Rate::thousandths), Ok(250));
        for wrong in [
            "0",
            "0.0005",
            "1.001",
            "",
            "0,05",
            ".05",
            "abc",
            "0.05,loop=3",
        ] {
            let reason = parse_rate(wrong).err().unwrap_or_default();
            assert!(reason.contains("0.001 to 1.000"), "{wrong}: {reason}");
        }
        assert_eq!(rate_text(Rate::RECOMMENDED), "0.050");
        assert_eq!(rate_text(Rate::MIN), "0.001");
        assert_eq!(rate_text(Rate::MAX), "1.000");
    }

    #[test]
    fn each_tuning_key_takes_its_core_range_and_nothing_else() {
        for info in Tuning::KEYS {
            assert!(check_key(info.key, info.lowest).is_ok(), "{}", info.key);
            assert!(check_key(info.key, info.highest).is_ok(), "{}", info.key);
            assert!(check_key(info.key, info.neutral).is_ok(), "{}", info.key);
            let reason = check_key(info.key, "1001").err().unwrap_or_default();
            assert!(reason.contains(info.lowest) && reason.contains(info.highest));
        }
        assert!(check_key("mul0", "0").is_err());
        assert!(check_key("mul0", "1.0001").is_err());
        assert!(check_key("loop", "33").is_err());
        assert!(check_key("loop", "1.5").is_err());
        assert!(check_key("sigma", "-1").is_err());
        assert!(check_key("comp", "-1").is_err());
        // A value that smuggles another key in is refused.
        assert!(check_key("mul0", "1,loop=5").is_err());
        assert!(check_key("mul0", "1=2").is_err());
        assert!(check_key("colour", "1").is_err());
    }

    #[test]
    fn the_tuning_keeps_the_last_valid_value_of_a_refused_key() {
        let texts = |mul0: &str, looped: &str| {
            [
                ("mul0", mul0.to_owned()),
                ("mul12", "1.000".to_owned()),
                ("mul21", "1.000".to_owned()),
                ("comp", "2".to_owned()),
                ("loop", looped.to_owned()),
            ]
        };
        let first = compose("", &texts("4.000", "8"));
        assert_eq!(first, "mul0=4,comp=2,loop=8");
        let refused = compose(&first, &texts("4.000", "99"));
        assert_eq!(refused, "mul0=4,comp=2,loop=8");
        let neutral = compose(&refused, &texts("1.000", "0"));
        assert_eq!(neutral, "comp=2");
        assert_eq!(key_text("mul0", "mul0=1.5"), "1.500");
        assert_eq!(key_text("mul12", ""), "1.000");
        assert_eq!(key_text("comp", ""), "0");
        assert_eq!(key_text("loop", "loop=8"), "8");
    }

    #[test]
    fn a_pim_is_a_whole_number_up_to_the_core_limit() {
        assert_eq!(parse_pim("pim", "0"), Ok(0));
        assert_eq!(parse_pim("pim", " 1023 "), Ok(1023));
        for wrong in ["1024", "-1", "", "1.5", "x"] {
            assert!(parse_pim("pim", wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn automatic_threads_follow_the_cores_within_free_memory_and_64() {
        let gib = 1024 * 1024 * 1024;
        assert_eq!(auto_threads(8, 16 * gib), 8);
        assert_eq!(auto_threads(128, 64 * gib), MAX_THREADS);
        assert_eq!(auto_threads(0, 16 * gib), 1);
        assert_eq!(auto_threads(16, 0), 1);
        // 100 MiB free: a tenth is 10 MiB, room for 5 threads beyond the first.
        assert_eq!(auto_threads(16, 100 * 1024 * 1024), 6);
        let options = thread_options(6);
        assert_eq!(options.len(), MAX_THREADS + 1);
        assert_eq!(options[0], "Auto · 6 threads");
        assert_eq!(options[1], "1 thread");
        assert_eq!(options[MAX_THREADS], "64 threads");
    }

    #[test]
    fn distribution_offers_every_k_of_a_small_set() {
        assert_eq!(distribution_options(0), ["All photos"]);
        assert_eq!(distribution_options(1), ["Single photo"]);
        assert_eq!(
            distribution_options(3),
            ["All photos", "Any 2 of 3", "Any 3 of 3"]
        );
        assert_eq!(distribution_options(16).len(), 16);
        assert_eq!(distribution_options(17), ["All photos"]);
    }
}
