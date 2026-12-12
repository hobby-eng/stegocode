//! Deterministic GUI-state regressions; no native window or private input is needed.
use super::*;
use slint::platform::{
    Platform, WindowAdapter,
    software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
};

struct TestPlatform(Rc<MinimalSoftwareWindow>, Rc<RefCell<String>>);
impl Platform for TestPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
    fn clipboard_text(&self, clipboard: slint::platform::Clipboard) -> Option<String> {
        matches!(clipboard, slint::platform::Clipboard::DefaultClipboard)
            .then(|| self.1.borrow().clone())
    }
    fn set_clipboard_text(&self, text: &str, clipboard: slint::platform::Clipboard) {
        assert!(matches!(
            clipboard,
            slint::platform::Clipboard::DefaultClipboard
        ));
        *self.1.borrow_mut() = text.into();
    }
}
fn photo(n: u8) -> Photo {
    Photo {
        path: PathBuf::from(format!("public-{n}.jpg")),
        facts: Facts {
            ok: true,
            ..Default::default()
        },
        thumb: Image::default(),
        hash: [n; 32],
        bytes: Arc::new(Vec::new()),
        room: None,
        notices: Vec::new(),
    }
}
fn fit() -> sizing::Estimate {
    sizing::Estimate {
        fit: stego_core::Fit {
            secret: stego_core::Room {
                needed: 3,
                recommended: 100,
                maximum: 200,
                limiting: None,
            },
            decoy: None,
            may_lose: 0,
        },
        rooms: vec![Some(100)],
        notices: vec![Vec::new()],
        used: 3,
        complete: true,
        known: true,
        outer_used: 0,
    }
}
#[test]
fn asynchronous_results_and_destination_keep_the_current_state()
-> Result<(), Box<dyn std::error::Error>> {
    let clipboard = Rc::new(RefCell::new(String::new()));
    slint::platform::set_platform(Box::new(TestPlatform(
        MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer),
        Rc::clone(&clipboard),
    )))?;
    let ui = Main::new()?;
    assert_eq!(ui.get_capacity_unit(), 2);
    set_about(&ui);
    assert_eq!(ui.get_version(), env!("CARGO_PKG_VERSION"));
    assert_eq!(ui.get_licence(), "MIT OR Apache-2.0");
    assert_eq!(
        ui.get_project_link(),
        "https://github.com/hobby-eng/stegocode"
    );
    ui.set_capacity_unit(1);
    #[cfg(target_os = "linux")]
    desktop::check_stale_drop(&ui)?;
    for (i, model) in CostModel::ALL.into_iter().enumerate() {
        ui.set_model_i(i as i32);
        assert_eq!(settings_of(&ui, 1).cost_model, model);
    }
    ui.set_model_i(0);
    // A typed rate is used once valid; a refused one keeps the rate in force and says why.
    for (text, thousandths, refused) in [
        ("0.100", 100, false),
        ("0.0001", 100, true),
        ("abc", 100, true),
        ("0.050", 50, false),
    ] {
        ui.set_rate_text(text.into());
        settings::edited(&ui, "rate", text);
        assert_eq!(settings_of(&ui, 1).rate.thousandths(), thousandths);
        assert_eq!(ui.get_invalid().rate, refused);
        assert_eq!(ui.get_settings_error().is_empty(), !refused);
    }
    check_settings_dialog(&ui);
    check_profile(&ui, &clipboard)?;
    check_full_self_test(&ui);
    check_reports(&ui);
    check_recover_method(&ui);
    passwords::check_editing(&ui, &clipboard)?;
    protected_editor::check_editing(&ui, &clipboard)?;
    let layout_output = std::env::var_os("STEGOCODE_LAYOUT_OUTPUT").map(PathBuf::from);
    layout_check::check(&ui, layout_output.as_deref())?;
    for role in [PICK_OUTPUT, 8] {
        let mut state = State {
            pending_output: Some((2, 0)),
            ..Default::default()
        };
        handle_event(
            &ui,
            &mut state,
            tasks::Event::Picked(
                role,
                ui.get_session_epoch(),
                Err("Synthetic chooser failure".into()),
            ),
        );
        assert!(state.pending_output.is_none());
    }
    for count in [1, 2] {
        let mut destination = State {
            photos: (0..count).map(photo).collect(),
            output: Some((2, "/public/out.jpg".into())),
            output_is_file: count != 1,
            ..Default::default()
        };
        refresh(&ui, &mut destination, false);
        assert!(destination.output.is_none());
    }
    let mut switching = State {
        photos: vec![photo(1)],
        pending: vec![PathBuf::from("public-late.jpg")],
        ..Default::default()
    };
    ui.set_tab(0);
    let old_epoch = switching.load_epoch;
    presentation::switch_tab(&ui, &mut switching, 1);
    assert!(switching.photos.is_empty());
    assert!(switching.pending.is_empty());
    assert_eq!(ui.get_photo_count(), 0);
    assert_eq!(ui.get_selected(), -1);
    assert_ne!(old_epoch, switching.load_epoch);
    switching.photos.push(photo(2));
    presentation::switch_tab(&ui, &mut switching, 0);
    assert!(switching.photos.is_empty());
    let mut capacity_state = State {
        capacity: Some((800, 4096)),
        ..Default::default()
    };
    ui.set_tab(0);
    presentation::show_capacity(&ui, &capacity_state);
    assert!(ui.get_secret_overflow());
    capacity_state.capacity = Some((5000, 4096));
    presentation::show_capacity(&ui, &capacity_state);
    assert!(!ui.get_secret_overflow());
    for reversed in [false, true] {
        let mut state = State {
            photos: vec![photo(1)],
            fit_generation: 9,
            ..Default::default()
        };
        let mut answers = vec![
            Tell::Fit(8, Err("Stale result".into())),
            Tell::Fit(9, Ok(fit())),
        ];
        if reversed {
            answers.reverse();
        }
        handle_answers(&ui, &mut state, answers);
        assert_eq!(ui.get_capacity_total(), "100 B");
        assert!(ui.get_capacity_note().is_empty());
        assert_eq!(state.photos[0].room, Some(100));
    }
    // Merely selecting a photo and receiving its passport must not dirty saved inputs.
    ui.set_selected(0);
    let settings = settings_of(&ui, 1);
    let mut saved = State {
        photos: vec![photo(1)],
        fit_generation: 9,
        saved_generation: Some(9),
        capacity: Some((100, 3)),
        asked: Some((0, settings)),
        ..Default::default()
    };
    saved.photos[0].room = Some(100);
    handle_answers(
        &ui,
        &mut saved,
        vec![Tell::Answer(0, settings, [1; 32], Answer::default())],
    );
    assert_eq!(saved.fit_generation, 9);
    assert_eq!(saved.capacity, Some((100, 3)));
    assert!(!entry::unsaved(&ui, &saved));
    // Empty payload capacity is visible but never authorizes writing an empty record.
    let mut empty = fit();
    empty.used = 0;
    empty.complete = false;
    let mut empty_state = State::default();
    sizing::show(&ui, &mut empty_state, Ok(empty));
    assert!(ui.get_capacity_note().contains("enter a secret"));
    assert_eq!(ui.get_capacity_total(), "100 B");
    assert_eq!(ui.get_capacity_used(), "0 B");
    let mut missing = fit();
    missing.complete = false;
    missing.known = false;
    missing.rooms = vec![None];
    empty_state.photos = vec![photo(1)];
    sizing::show(&ui, &mut empty_state, Ok(missing));
    assert_eq!(ui.get_capacity_total(), "—");
    assert!(empty_state.photos[0].room.is_none());
    assert!(ui.get_capacity_note().contains("Enter the decoy"));
    sizing::show(&ui, &mut empty_state, Err("Refused public fixture".into()));
    assert_eq!(ui.get_capacity_total(), "—");
    assert!(ui.get_capacity_note().contains("Refused public fixture"));
    let mut paired = fit();
    paired.fit.decoy = Some(stego_core::Room {
        needed: 20,
        recommended: 80,
        maximum: 100,
        limiting: None,
    });
    paired.outer_used = 20;
    sizing::show(&ui, &mut empty_state, Ok(paired));
    assert!(
        empty_state
            .fit_report
            .as_deref()
            .unwrap()
            .contains("200 maximum bytes")
    );
    assert_eq!(ui.get_capacity_total(), "100 B");
    assert_eq!(ui.get_outer_capacity_total(), "80 B");
    assert_eq!(ui.get_outer_capacity_used(), "20 B");
    assert_eq!(ui.get_outer_capacity_free(), "60 B");
    ui.set_capacity_unit(0);
    presentation::show_capacity(&ui, &empty_state);
    assert_eq!(ui.get_outer_capacity_total(), "640 bit");
    ui.set_capacity_unit(1);
    sizing::schedule(&ui, &mut empty_state);
    assert!(empty_state.fit_report.is_none());
    assert_eq!(ui.get_outer_capacity_total(), "—");
    assert!(empty_state.photos[0].room.is_none());
    let state = Rc::new(RefCell::new(State {
        photos: vec![photo(1)],
        ..Default::default()
    }));
    wire_settings(&ui, &state);
    ui.set_tab(1);
    ui.invoke_settings_changed();
    state.borrow_mut().fit_due = Some(std::time::Instant::now() - Duration::from_secs(1));
    sizing::poll(&ui, &mut state.borrow_mut());
    assert!(state.borrow().fit_due.is_none());
    ui.set_tab(0);
    ui.invoke_settings_changed();
    assert!(state.borrow().fit_due.is_some());
    {
        let mut state = state.borrow_mut();
        state.pending_output = Some((2, state.fit_generation));
        state.fit_generation += 1;
        assert!(actions::accept_output(&ui, &mut state).is_err());
        state.pending_output = Some((2, state.fit_generation));
        ui.set_tab(1);
        assert!(actions::accept_output(&ui, &mut state).is_err());
        state.pending_output = Some((3, state.fit_generation));
        assert!(actions::accept_output(&ui, &mut state).is_ok());
        assert!(actions::accept_output(&ui, &mut state).is_err());
        drop(state);
    }
    ui.set_pim_i(17);
    ui.set_level(3);
    ui.set_decoy_pim(23);
    ui.set_decoy_level(6);
    let job = actions::job_of(&ui, &state.borrow(), 4);
    assert_eq!((job.pim.as_str(), job.memory), ("17", 3));
    assert_eq!((job.decoy_pim.as_str(), job.decoy_memory), ("23", 6));
    ui.set_tab(0);
    ui.set_spread(0);
    ui.set_threshold(5);
    ui.set_selected(4);
    let state = Rc::new(RefCell::new(State {
        photos: (0..5).map(photo).collect(),
        ..Default::default()
    }));
    let (send, _receive) = mpsc::channel();
    wire_photos(&ui, &state, &send);
    ui.invoke_remove_selected();
    assert_eq!(state.borrow().photos.len(), 5);
    assert_eq!(ui.get_threshold(), 5);
    assert!(ui.get_toast().contains("Lower k"));
    ui.set_threshold(4);
    ui.invoke_remove_selected();
    assert_eq!(state.borrow().photos.len(), 4);
    ui.set_threshold(5);
    assert!(sizing::check_threshold(&settings_of(&ui, 4), 4).is_err());
    ui.set_threshold(2);
    assert!(sizing::check_threshold(&settings_of(&ui, 17), 17).is_err());
    assert!(sizing::check_threshold(&settings_of(&ui, 2), 2).is_ok());
    // Late file-dialog results and carrier loads must not repopulate a closed session.
    let mut closing = State {
        photos: vec![photo(7)],
        pending: vec!["public-7.jpg".into()],
        ..Default::default()
    };
    let old_epoch = ui.get_session_epoch();
    ui.set_pw_dots("•••".into());
    entry::clear(&ui, &mut closing);
    assert!(closing.photos.is_empty());
    assert!(closing.fields.is_none());
    assert!(ui.get_pw_dots().is_empty());
    assert_eq!(ui.get_photo_count(), 0);
    for epoch in [old_epoch, ui.get_session_epoch()] {
        handle_event(
            &ui,
            &mut closing,
            tasks::Event::Picked(PICK_PHOTOS, epoch, Ok(vec!["public-7.jpg".into()])),
        );
        assert!(closing.pending.is_empty());
    }
    closing.pending.push("public-7.jpg".into());
    let old_load = closing.load_epoch.wrapping_sub(1);
    handle_answers(
        &ui,
        &mut closing,
        vec![Tell::Failed(
            old_load,
            "public-7.jpg".into(),
            "stale failure".into(),
        )],
    );
    assert_eq!(closing.pending.len(), 1);
    assert!(!ui.get_toast().contains("stale failure"));
    assert!(job.strict);
    // Cancellation must not hide an unconfirmed worker termination.
    let cancellation = Arc::new(tasks::Cancellation::default());
    assert!(cancellation.request());
    let mut cancelling = State {
        cancellation: Some(cancellation),
        ..Default::default()
    };
    handle_event(
        &ui,
        &mut cancelling,
        tasks::Event::Finished(Err(crate::jobs::WORKER_END_ERROR.into())),
    );
    assert!(ui.get_toast().contains("did not confirm termination"));

    check_admission(&ui)?;
    check_shortcuts(&ui);
    check_leaving(&ui);
    Ok(())
}

/// The real memory limit decides whether startup admission opens the fields.
fn limit_allows_entry() -> bool {
    crate::security::check_locked_memory(stego_core::WorkFactor::default().memory_kib()).is_ok()
}

/// Admission runs when the worker is ready and checks memory before any secret field exists.
fn check_admission(ui: &Main) -> Result<(), Box<dyn std::error::Error>> {
    ui.show()?;
    let mut admission = State::default();
    entry::enter(ui, &mut admission, Ok(()));
    assert!(
        admission.fields.is_none(),
        "No fields before the worker is ready"
    );
    handle_event(ui, &mut admission, tasks::Event::Ready(Ok(())));
    assert!(admission.worker_ready);
    assert_eq!(admission.fields.is_some(), limit_allows_entry());
    assert_eq!(ui.get_memory_prompt_visible(), !limit_allows_entry());
    entry::clear(ui, &mut admission);
    assert!(!ui.get_memory_prompt_visible());
    entry::enter(
        ui,
        &mut admission,
        Err("Synthetic low memlock limit".into()),
    );
    assert!(ui.get_memory_prompt_visible());
    assert!(admission.fields.is_none());
    // Send real toolkit key events while the popup's memory input holds focus.
    use slint::platform::{Key, WindowEvent};
    for event in [
        WindowEvent::KeyPressed {
            text: Key::Escape.into(),
        },
        WindowEvent::KeyReleased {
            text: Key::Escape.into(),
        },
    ] {
        ui.window().dispatch_event(event);
    }
    assert!(!ui.get_memory_prompt_visible());
    assert!(admission.fields.is_none());
    assert!(!ui.get_memory_preparing());
    // With adequate limits, entry creates protected fields.
    entry::enter(ui, &mut admission, Ok(()));
    assert!(admission.fields.is_some());
    assert!(!ui.get_memory_prompt_visible());
    entry::clear(ui, &mut admission);
    admission.protection = Some("Synthetic unavailable protection".into());
    for memory in [Err("Synthetic low memlock limit".into()), Ok(())] {
        entry::enter(ui, &mut admission, memory);
        assert!(!ui.get_memory_prompt_visible());
        assert!(admission.fields.is_none());
    }
    // A worker that fails to start keeps the session closed and the refusal on screen.
    let mut failed = State::default();
    handle_event(
        ui,
        &mut failed,
        tasks::Event::Ready(Err("Synthetic worker refusal".into())),
    );
    assert!(!failed.worker_ready && failed.fields.is_none());
    assert!(!ui.get_protected());
    assert!(ui.get_protection().contains("Synthetic worker refusal"));
    entry::enter(ui, &mut failed, Ok(()));
    assert!(failed.fields.is_none());
    // Command-line carriers wait for admission; anything but JPEG photos and folders is refused.
    let (asks, _asked) = mpsc::channel();
    let mut startup = State {
        worker_ready: true,
        asks: Some(asks),
        arguments: vec!["public-argument.jpg".into(), "public-notes.txt".into()],
        ..Default::default()
    };
    handle_event(
        ui,
        &mut startup,
        tasks::Event::Picked(
            PICK_PHOTOS,
            ui.get_session_epoch(),
            Ok(vec!["public-early.jpg".into()]),
        ),
    );
    assert!(startup.pending.is_empty());
    entry::enter(ui, &mut startup, Ok(()));
    assert!(startup.fields.is_some());
    assert_eq!(startup.pending, vec![PathBuf::from("public-argument.jpg")]);
    assert!(startup.arguments.is_empty());
    assert!(ui.get_toast().contains("JPEG"));
    entry::clear(ui, &mut startup);
    Ok(())
}

/// Leaving never drops unsaved input without a choice; failed saving keeps the session.
fn check_leaving(ui: &Main) {
    let leaving = Rc::new(RefCell::new(State {
        photos: vec![photo(1)],
        fit_generation: 19,
        ..Default::default()
    }));
    entry::wire(ui, &leaving);
    let (events, _events_rx) = mpsc::channel();
    wire_jobs(ui, &leaving, &events);
    ui.invoke_close_session();
    assert!(ui.get_leave_prompt_visible());
    ui.invoke_hide_leave_prompt();
    ui.invoke_leave_choice(0);
    assert_eq!(leaving.borrow().photos.len(), 1);
    ui.invoke_close_session();
    ui.invoke_hide_leave_prompt();
    ui.invoke_leave_choice(2); // startup not ready: no successful save, the session stays
    assert_eq!(leaving.borrow().photos.len(), 1);
    assert!(leaving.borrow().leave_after_save.is_none());
    ui.invoke_close_session();
    ui.invoke_hide_leave_prompt();
    ui.invoke_leave_choice(1);
    assert!(leaving.borrow().photos.is_empty());
    assert!(leaving.borrow().fields.is_none());
    // Once the worker is ready, closing the session opens a fresh one through admission.
    {
        let mut state = leaving.borrow_mut();
        state.worker_ready = true;
        state.photos.push(photo(2));
    }
    ui.invoke_close_session();
    ui.invoke_hide_leave_prompt();
    ui.invoke_leave_choice(1);
    assert!(leaving.borrow().photos.is_empty());
    assert_eq!(leaving.borrow().fields.is_some(), limit_allows_entry());
    // Clear session is explicit: no prompt, the same fresh admission.
    leaving.borrow_mut().photos.push(photo(3));
    ui.invoke_clear_session();
    assert!(!ui.get_leave_prompt_visible());
    assert!(leaving.borrow().photos.is_empty());
    assert_eq!(leaving.borrow().fields.is_some(), limit_allows_entry());
    entry::clear(ui, &mut leaving.borrow_mut());
    for success in [false, true] {
        let mut state = State {
            photos: vec![photo(1)],
            fit_generation: 20,
            running_generation: Some(20),
            leave_after_save: Some(entry::Target::Session),
            ..Default::default()
        };
        let result = if success {
            Ok(tasks::Completion {
                report: "Saved fixture".into(),
                published: true,
            })
        } else {
            Err("Public test refusal".into())
        };
        handle_event(ui, &mut state, tasks::Event::Finished(result));
        assert_eq!(state.photos.is_empty(), success);
        assert!(state.leave_after_save.is_none());
    }
    let mut cancelled = State {
        pending_output: Some((2, 1)),
        leave_after_save: Some(entry::Target::Session),
        ..Default::default()
    };
    handle_event(
        ui,
        &mut cancelled,
        tasks::Event::Picked(PICK_OUTPUT, ui.get_session_epoch(), Ok(Vec::new())),
    );
    assert!(cancelled.leave_after_save.is_none());
    assert!(cancelled.pending_output.is_none());

    // A diagnostic result is not a successful save. Pending/new inputs also keep the session.
    for (published, pending, changed) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let mut state = State {
            photos: vec![photo(1)],
            fit_generation: if changed { 31 } else { 30 },
            running_generation: Some(30),
            leave_after_save: Some(entry::Target::Session),
            pending: if pending {
                vec!["public-loading.jpg".into()]
            } else {
                Vec::new()
            },
            ..Default::default()
        };
        handle_event(
            ui,
            &mut state,
            tasks::Event::Finished(Ok(tasks::Completion {
                report: "No record or incomplete set".into(),
                published,
            })),
        );
        assert_eq!(state.photos.len(), 1);
        assert!(entry::unsaved(ui, &state));
    }
    // Refusal to confirm worker termination also refuses a pending discard-and-leave.
    let mut refused = State {
        photos: vec![photo(1)],
        leave_after_stop: Some(entry::Target::Session),
        ..Default::default()
    };
    handle_event(
        ui,
        &mut refused,
        tasks::Event::Finished(Err(crate::jobs::WORKER_END_ERROR.into())),
    );
    assert_eq!(refused.photos.len(), 1);
}

/// The settings dialog: tuning fields combine into one tuning, Cancel puts back what was in force,
/// and the resets bring back the defaults and the start-up choice.
fn check_settings_dialog(ui: &Main) {
    let dialog = Rc::new(RefCell::new(State::default()));
    settings::wire(ui, &dialog);
    settings::start(ui);
    let edit = |key: &str, text: &str| {
        match key {
            "mul0" => ui.set_mul0_text(text.into()),
            "loop" => ui.set_loop_text(text.into()),
            "sigma" => ui.set_sigma_text(text.into()),
            "comp" => ui.set_comp_text(text.into()),
            _ => ui.set_pim_text(text.into()),
        }
        ui.invoke_setting_edited(key.into(), text.into());
    };
    ui.invoke_open_settings();
    assert!(ui.get_settings_visible());
    edit("mul0", "4");
    edit("loop", "99");
    assert_eq!(settings_of(ui, 1).tuning.to_string(), "mul0=4");
    assert!(ui.get_invalid().rounds && !ui.get_invalid().mul0);
    assert!(ui.get_settings_error().contains("loop"));
    edit("sigma", "-8");
    assert_eq!(settings_of(ui, 1).tuning.to_string(), "mul0=4,sigma=-8");
    ui.set_model_i(1);
    assert_eq!(settings_of(ui, 1).tuning.to_string(), "mul0=4");
    edit("pim", "17");
    assert_eq!(ui.get_pim_i(), 17);
    ui.invoke_cancel_settings();
    assert!(!ui.get_settings_visible());
    assert_eq!(settings_of(ui, 1).tuning, stego_core::Tuning::default());
    assert_eq!((ui.get_model_i(), ui.get_pim_i()), (0, 0));
    assert_eq!(ui.get_loop_text(), "0");
    assert!(!ui.get_invalid().rounds && ui.get_settings_error().is_empty());
    ui.invoke_open_settings();
    ui.set_mode_i(0);
    ui.set_rule_i(0);
    ui.set_length_i(0);
    ui.set_spread(0);
    ui.set_threshold(3);
    ui.set_level(3);
    ui.set_decoy_pim(9);
    ui.set_decoy_level(2);
    edit("comp", "2");
    ui.invoke_reset_tuning();
    assert_eq!(settings_of(ui, 3).tuning, stego_core::Tuning::default());
    assert_eq!(ui.get_mode_i(), 0);
    // Threads: automatic by default, a manual value from the picker, automatic again on reset.
    settings::refresh_threads(ui);
    let auto = usize::try_from(ui.get_auto_threads()).unwrap_or(0);
    assert!((1..=settings::MAX_THREADS).contains(&auto));
    ui.set_threads_i(0);
    assert_eq!(settings_of(ui, 1).workers, auto);
    ui.set_threads_i(8);
    assert_eq!(settings_of(ui, 1).workers, 8);
    assert_eq!(actions::job_of(ui, &State::default(), 2).workers, "8");
    ui.invoke_reset_all_settings();
    let fresh = settings_of(ui, 3);
    assert_eq!(
        (fresh.mode, fresh.site_rule, fresh.cost_model),
        (Mode::Decoy, SiteRule::Grow1, CostModel::JUniward)
    );
    assert_eq!(
        (fresh.rate, fresh.length, fresh.needed),
        (Rate::RECOMMENDED, Length::WhenNeeded, None)
    );
    assert_eq!(
        (
            ui.get_pim_i(),
            ui.get_level(),
            ui.get_decoy_pim(),
            ui.get_decoy_level()
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(ui.get_rate_text(), "0.050");
    assert_eq!(ui.get_threads_i(), 0);
    ui.invoke_done_settings();
    assert!(!ui.get_settings_visible() && dialog.borrow().settings_snapshot.is_none());
}

/// Every tested profile reads back as the same line; a refused one changes nothing; Copy puts
/// the line in force on the clipboard.
fn check_profile(ui: &Main, clipboard: &Rc<RefCell<String>>) -> Result<(), String> {
    let profiles = Rc::new(RefCell::new(State::default()));
    settings::wire(ui, &profiles);
    ui.set_pim_i(5);
    ui.set_threads_i(3);
    for text in Settings::PROFILES {
        assert_eq!(settings::paste_profile(ui, text)?, text);
        assert_eq!(settings_of(ui, 1).profile(), text, "{text}");
    }
    // The measured-profile picker applies each profile and then shows it as the one in force.
    for (place, text) in Settings::PROFILES.iter().enumerate().rev() {
        let place = i32::try_from(place + 1).map_err(|e| e.to_string())?;
        ui.set_measured_i(place);
        ui.invoke_measured_chosen();
        assert_eq!(ui.get_profile_text(), *text);
        assert_eq!(ui.get_measured_i(), place);
    }
    ui.set_rate_thousandths(20);
    settings::show_texts(ui);
    refresh(ui, &mut profiles.borrow_mut(), false);
    assert_eq!(
        ui.get_measured_i(),
        0,
        "a rate off the default is a custom profile"
    );
    ui.set_measured_i(0);
    ui.invoke_measured_chosen();
    assert!(ui.get_profile_text().ends_with(",rate=0.02"));
    assert_eq!((ui.get_pim_i(), ui.get_threads_i()), (5, 3));
    let before = settings_of(ui, 1);
    for wrong in [
        "standard/frozen2/juniward",
        "decoy/frozen1/juniward",
        "standard/frozen1/jmipod,sigma=-8",
        "standard/frozen1/juniward,rate=2",
        "a secret password",
        "",
    ] {
        assert!(settings::paste_profile(ui, wrong).is_err(), "{wrong}");
        assert_eq!(settings_of(ui, 1), before, "{wrong}");
    }
    *clipboard.borrow_mut() = "standard/ones10/jmipod,mul0=2,loop=4,rate=0.02".into();
    ui.invoke_paste_profile();
    assert!(!ui.get_settings_note_bad(), "{}", ui.get_settings_note());
    assert_eq!(
        ui.get_profile_text(),
        "standard/ones10/jmipod,mul0=2,loop=4,rate=0.02"
    );
    assert_eq!(ui.get_rate_text(), "0.020");
    *clipboard.borrow_mut() = "not a profile".into();
    ui.invoke_paste_profile();
    assert!(ui.get_settings_note_bad());
    assert!(!ui.get_settings_note().contains("not a profile"));
    clipboard.borrow_mut().clear();
    ui.invoke_copy_profile();
    assert_eq!(
        *clipboard.borrow(),
        "standard/ones10/jmipod,mul0=2,loop=4,rate=0.02"
    );
    settings::start(ui);
    ui.set_pim_i(0);
    Ok(())
}

/// A full self-test's reply fills its dialog, saves nothing and frees the window; a test that
/// cannot start says why.
fn check_full_self_test(ui: &Main) {
    use slint::Model;
    for (result, rows, summary, outcome) in [
        (
            Ok(tasks::Completion {
                report: "Pass · SHA-256: FIPS 180-2 B.1\nPass · A whole job\n".into(),
                published: false,
            }),
            2,
            "2 of 2 checks passed",
            "full test passed",
        ),
        (
            Err("Pass · SHA-256: FIPS 180-2 B.1\nFail · Argon2id: RFC 9106 5.3\n".into()),
            2,
            "1 of 2 checks passed",
            "full test failed",
        ),
        (
            Err(crate::jobs::WORKER_END_ERROR.into()),
            0,
            "The self-test did not complete",
            "passed",
        ),
    ] {
        let (events, _) = mpsc::channel();
        let mut testing = State {
            running: Some(Running::SelfTest(std::time::Instant::now())),
            photos: vec![photo(1)],
            fit_generation: 4,
            worker_ready: true,
            requests: Some(events),
            self_test: "passed".into(),
            ..Default::default()
        };
        ui.set_busy(true);
        ui.set_self_test_running(true);
        handle_event(ui, &mut testing, tasks::Event::Finished(result));
        assert!(!ui.get_busy() && !ui.get_self_test_running());
        assert_eq!(ui.get_self_test_rows().row_count(), rows);
        assert!(ui.get_self_test_summary().starts_with(summary));
        assert!(testing.running.is_none() && testing.saved_generation.is_none());
        assert_eq!(testing.self_test, outcome);
        // A failed check closes writing and reading for the run, as a failed startup test does.
        let failed = outcome == "full test failed";
        assert_eq!(testing.protection.is_some(), failed);
        assert_eq!(testing.worker_ready, !failed);
        assert_eq!(testing.photos.len(), usize::from(!failed));
    }
    let mut refused = State::default();
    self_test::start(ui, &mut refused);
    assert!(ui.get_self_test_summary().contains("did not start"));
    assert!(refused.running.is_none() && !ui.get_busy());
    ui.invoke_hide_self_test();
}

/// The menus' keyboard shortcuts reach the window wherever the focus is.
fn check_shortcuts(ui: &Main) {
    use slint::platform::{Key, WindowEvent};
    let control = |text: &str| {
        let events = [
            WindowEvent::KeyPressed {
                text: Key::Control.into(),
            },
            WindowEvent::KeyPressed { text: text.into() },
            WindowEvent::KeyReleased { text: text.into() },
            WindowEvent::KeyReleased {
                text: Key::Control.into(),
            },
        ];
        for event in events {
            ui.window().dispatch_event(event);
        }
    };
    ui.set_depth(0);
    control("2");
    assert_eq!(ui.get_depth(), 1, "Ctrl+2 opens the advanced view");
    control("1");
    assert_eq!(ui.get_depth(), 0, "Ctrl+1 opens the simple view");
    let shown = ui.get_menu_visible();
    control("m");
    assert_eq!(
        ui.get_menu_visible(),
        !shown,
        "Ctrl+M hides or shows the menu"
    );
    control("m");
    assert_eq!(ui.get_menu_visible(), shown);
    // Ctrl+O, like the menu entry and the button, waits while a job runs.
    let added = Rc::new(std::cell::Cell::new(0));
    let count = added.clone();
    ui.on_add_files(move || count.set(count.get() + 1));
    ui.set_secrets_open(true);
    ui.set_busy(true);
    control("o");
    assert_eq!(added.get(), 0, "Ctrl+O waits while a job runs");
    ui.set_busy(false);
    control("o");
    assert_eq!(added.get(), 1);
    ui.set_secrets_open(false);
}

/// Before writing, every photo's notices count, not only the selected one's; after a job the
/// whole report opens, with each photo's notices and what else the password found.
fn check_reports(ui: &Main) {
    use stego_core::{Notice, RawReason};
    let raw = Notice::RawFile(RawReason::SamsungExpertRaw);
    let mut noticed = State {
        photos: vec![photo(1), photo(2)],
        ..Default::default()
    };
    let mut estimate = fit();
    estimate.rooms = vec![Some(100), Some(100)];
    estimate.notices = vec![
        vec![Notice::KeepOriginalPrivate, Notice::SameLength],
        vec![Notice::KeepOriginalPrivate, raw],
    ];
    sizing::show(ui, &mut noticed, Ok(estimate));
    assert!(noticed.photos[0].notices.is_empty());
    assert_eq!(noticed.photos[1].notices, [raw]);
    assert!(
        ui.get_set_notices()
            .contains("Taken in Samsung Expert RAW mode")
    );
    sizing::schedule(ui, &mut noticed);
    assert!(ui.get_set_notices().is_empty());
    for (tab, report, title) in [
        (
            0,
            "Read-back verified 2 photo(s). Main payload: 32 bytes.\nPhoto 2 · 9 coefficient changes · 0 chroma changes\n  Taken in Samsung Expert RAW mode. If you have a companion DNG, keep it private too.\nCore memory checks: secrets locked yes · KDF workspace locked yes · core dumps disabled yes.\n\nSaved to /public/out.",
            "Hide report",
        ),
        (
            1,
            "Recovered 5 bytes from 2 photo(s). Other sets found: 1.\nCore memory checks: secrets locked yes · KDF workspace locked yes · core dumps disabled yes.\n\nSaved the recovered file in /public.",
            "Recovery report",
        ),
    ] {
        ui.set_tab(tab);
        let mut state = State {
            photos: vec![photo(1)],
            running_generation: Some(1),
            fit_generation: 1,
            ..Default::default()
        };
        handle_event(
            ui,
            &mut state,
            tasks::Event::Finished(Ok(tasks::Completion {
                report: report.into(),
                published: true,
            })),
        );
        assert_eq!(ui.get_report_title(), title);
        assert_eq!(ui.get_report_text(), report);
        assert_eq!(ui.get_toast(), report.lines().last().unwrap_or_default());
        ui.invoke_hide_report();
    }
    ui.set_tab(0);
}

/// Adding or replacing a photo writes with the method settings, so the Recover tab shows them.
fn check_recover_method(ui: &Main) {
    use slint::Model;
    let mut state = State::default();
    let first = |ui: &Main| {
        ui.get_method_cells()
            .row_data(0)
            .map(|cell| cell.value.to_string())
            .unwrap_or_default()
    };
    ui.set_tab(1);
    ui.set_recovery_action(0);
    refresh(ui, &mut state, false);
    assert_eq!(first(ui), "N/A");
    ui.set_recovery_action(1);
    refresh(ui, &mut state, false);
    assert_ne!(first(ui), "N/A");
    ui.set_recovery_action(0);
    ui.set_tab(0);
}

/// Going on without locked memory is the person's choice in the memory dialog, never the default;
/// it reaches each job and the protection line, and the early lock check lets every level run.
/// It changes the whole process, so it runs in a child of the test binary.
#[test]
fn going_on_without_locked_memory_reaches_the_jobs_and_the_passport()
-> Result<(), Box<dyn std::error::Error>> {
    const CHILD: &str = "STEGOCODE_WINDOW_WITHOUT_LOCK";
    const NAME: &str = "workspaces::stegocode::tests::going_on_without_locked_memory_reaches_the_jobs_and_the_passport";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe()?)
            .args(["--exact", NAME, "--test-threads=1"])
            .env(CHILD, "1")
            .status()?;
        assert!(status.success());
        return Ok(());
    }
    slint::platform::set_platform(Box::new(TestPlatform(
        MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer),
        Rc::new(RefCell::new(String::new())),
    )))?;
    let ui = Main::new()?;
    let state = Rc::new(RefCell::new(State {
        worker_ready: true,
        ..Default::default()
    }));
    let _timer = memory::wire(&ui, &state);
    show_protection(&ui, &state.borrow());
    assert!(crate::security::lock_required());
    assert!(!ui.get_memory_unlocked());
    assert!(!actions::job_of(&ui, &state.borrow(), 2).without_lock);
    assert!(!ui.get_protection().contains("off by your choice"));
    assert_eq!(ui.get_memory_choice_offered(), memory::CHOICE_OFFERED);
    if !memory::CHOICE_OFFERED {
        // Windows and macOS: secret entry is closed, so the window offers no choice.
        assert!(memory::unlocked_warning().is_empty());
        ui.invoke_continue_without_lock();
        assert!(crate::security::lock_required());
        return Ok(());
    }
    let warning = memory::unlocked_warning();
    for part in [
        "No password is asked",
        "Still on:",
        "Lost:",
        "until this window closes",
    ] {
        assert!(warning.contains(part), "{part}");
    }
    // Neither a running job nor a memory preparation lets the choice through.
    ui.set_busy(true);
    ui.invoke_continue_without_lock();
    assert!(crate::security::lock_required());
    ui.set_busy(false);
    ui.set_memory_preparing(true);
    ui.invoke_continue_without_lock();
    assert!(crate::security::lock_required());
    ui.set_memory_preparing(false);

    ui.invoke_continue_without_lock();
    assert!(!crate::security::lock_required());
    assert!(ui.get_memory_unlocked());
    assert!(actions::job_of(&ui, &state.borrow(), 2).without_lock);
    assert!(
        ui.get_protection()
            .contains("without locked memory, off by your choice for this window")
    );
    let deepest = stego_core::WorkFactor::new(0, stego_core::WorkFactor::MAX_MEMORY_LEVEL)?;
    assert!(crate::security::check_locked_memory(deepest.memory_kib()).is_ok());
    Ok(())
}
