//! Typed settings. A refused text stays on screen, marked with its reason, and the value in force
//! stays what it was.

use super::*;

/// The name of a typed setting in messages.
fn label(key: &str) -> &'static str {
    match key {
        "rate" => "Payload rate",
        _ => "This setting",
    }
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
    ui.set_rate_invalid(refused(parse_rate(&ui.get_rate_text()).map(drop)));
    ui.set_settings_error(reasons.join("\n").into());
}

/// Every typed field from the values in force; refused texts are dropped.
pub(super) fn show_texts(ui: &Main) {
    ui.set_rate_text(rate_text(rate(ui)).into());
    show_checks(ui);
}

/// Takes a typed value when its text is valid; a refused one leaves the value in force.
pub(super) fn edited(ui: &Main, key: &str, text: &str) {
    if key == "rate"
        && let Ok(rate) = parse_rate(text)
    {
        ui.set_rate_thousandths(i32::from(rate.thousandths()));
    }
    show_checks(ui);
}

pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, edits) = (ui.as_weak(), Rc::clone(state));
    ui.on_setting_edited(move |key, text| {
        if let Some(ui) = weak.upgrade() {
            edited(&ui, &key, &text);
            refresh(&ui, &mut edits.borrow_mut(), true);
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
}
