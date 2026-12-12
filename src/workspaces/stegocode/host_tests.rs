//! The actual StegoCode window in a host event loop. No display server or passwords.
use super::*;
use crate::{Appearance, Desktop};
use slint::platform::{
    Key, Platform, WindowAdapter, WindowEvent,
    software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
};

struct Windows;

impl Platform for Windows {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

slint::slint! {
    #[edition = "1.19"]
    export component Viewer inherits Window {
        in-out property <int> selected: 7;
    }
}

fn shortcut(ui: &Main) {
    for key in [Key::Control, Key::F5] {
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    }
    for key in [Key::F5, Key::Control] {
        ui.window()
            .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    }
}

#[test]
fn shared_window_returns_to_same_viewer_even_if_admission_fails()
-> Result<(), Box<dyn std::error::Error>> {
    slint::platform::set_platform(Box::new(Windows))?;
    let viewer = Viewer::new()?;
    viewer.show()?;
    let mut desktop = Desktop {
        protection: Err("Test admission refused".into()),
        paths: vec![PathBuf::from("public.jpg")],
        prepared: false,
    };
    let initial = Appearance {
        theme: 1,
        advanced: true,
        menu_visible: false,
    };
    let returned = Rc::new(RefCell::new(None));
    for attempt in 0..2 {
        let result = returned.clone();
        let weak = viewer.as_weak();
        let screen = desktop.open(viewer.window(), initial, move |style| {
            let viewer = weak.upgrade().expect("host outlives workspace");
            *result.borrow_mut() = Some(style);
            viewer.show()
        })?;
        let ui = &screen.ui;
        assert!(ui.get_hosted());
        assert!(ui.window().is_visible());
        assert!(!viewer.window().is_visible());
        assert_eq!(ui.get_depth(), 1);
        assert!(!ui.get_menu_visible());
        assert_eq!(ui.global::<Theme>().get_v(), 1);
        assert_eq!(ui.get_photo_count(), 0);
        assert!(!ui.get_secrets_open());
        ui.set_memory_preparing(true);
        shortcut(ui);
        ui.invoke_close_session();
        ui.window().dispatch_event(WindowEvent::CloseRequested);
        assert!(!viewer.window().is_visible());
        assert!(ui.window().is_visible());
        assert!(returned.borrow().is_none());
        ui.set_memory_preparing(false);
        ui.set_depth(0);
        ui.set_menu_visible(true);
        ui.global::<Theme>().set_v(4);
        if attempt == 0 {
            shortcut(ui);
        } else {
            ui.invoke_close_session();
        }
        assert!(viewer.window().is_visible());
        assert!(!ui.window().is_visible());
        assert_eq!(viewer.get_selected(), 7);
        assert_eq!(
            returned.borrow_mut().take(),
            Some(Appearance {
                theme: 4,
                advanced: false,
                menu_visible: true
            })
        );
        let weak = ui.as_weak();
        drop(screen);
        assert!(
            weak.upgrade().is_none(),
            "session may not retain its own window"
        );
    }
    assert_eq!(desktop.take_paths(), vec![PathBuf::from("public.jpg")]);
    assert!(desktop.take_paths().is_empty());
    viewer.hide()?;
    Ok(())
}

#[test]
fn switching_recovery_action_discards_the_old_destination() -> Result<(), Box<dyn std::error::Error>>
{
    slint::platform::set_platform(Box::new(Windows))?;
    let ui = Main::new()?;
    set_options(&ui);
    ui.set_tab(1);
    let state = Rc::new(RefCell::new(State::default()));
    let (events, _) = mpsc::channel();
    wire_jobs(&ui, &state, &events);
    assert_eq!(actions::operation(&ui), 3);
    ui.set_read_behind(true);
    assert_eq!(actions::operation(&ui), 4);
    let epoch = ui.get_session_epoch();
    state.borrow_mut().output = Some((4, "recovered".into()));
    state.borrow_mut().pending_output = Some((4, 0));
    ui.set_recovery_action(1);
    ui.invoke_recovery_changed();
    assert!(state.borrow().pending_output.is_none());
    assert!(state.borrow().output.is_none());
    assert_eq!(actions::operation(&ui), 5);
    let next = actions::job_of(&ui, &state.borrow(), 5);
    assert!(next.behind && next.place.is_empty());
    ui.set_recovery_action(2);
    ui.set_part_number(ui.get_part_limit());
    ui.invoke_recovery_changed();
    let numbered = actions::job_of(&ui, &state.borrow(), 5);
    assert_eq!(numbered.place, stego_core::THRESHOLD_MAX.to_string());
    handle_event(
        &ui,
        &mut state.borrow_mut(),
        tasks::Event::Picked(8, epoch, Ok(vec!["previous.jpg".into()])),
    );
    assert!(state.borrow().output.is_none());
    state.borrow_mut().additional = Some("sample.jpg".into());
    presentation::switch_tab(&ui, &mut state.borrow_mut(), 0);
    assert_eq!(actions::operation(&ui), 2);
    assert!(state.borrow().additional.is_none());
    assert!(!ui.get_read_behind());
    assert_eq!(ui.get_recovery_action(), 0);
    Ok(())
}

#[test]
fn single_record_uses_only_the_main_message_in_each_write_mode()
-> Result<(), Box<dyn std::error::Error>> {
    slint::platform::set_platform(Box::new(Windows))?;
    let ui = Main::new()?;
    set_options(&ui);
    let state = State::default();
    ui.set_rule_i(0);
    for mode in Mode::ALL {
        ui.set_mode_i(index(&Mode::ALL, &mode));
        ui.set_single_record(false);
        let pair = actions::job_of(&ui, &state, 2);
        assert_eq!(pair.use_decoy, mode != Mode::Standard);
        ui.set_single_record(true);
        let single = actions::job_of(&ui, &state, 2);
        assert!(!single.use_decoy);
        assert_eq!(single.mode, pair.mode);
        let expected = if mode == Mode::Decoy {
            SiteRule::Grow1
        } else {
            SiteRule::ALL[0]
        };
        assert_eq!(settings_of(&ui, 1).site_rule, expected);
    }
    Ok(())
}

#[test]
fn a_successful_save_does_not_discard_an_excluded_text_draft()
-> Result<(), Box<dyn std::error::Error>> {
    slint::platform::set_platform(Box::new(Windows))?;
    let ui = Main::new()?;
    set_options(&ui);
    let mut fields = Fields::new()?;
    fields.edit_range(DECOY_TEXT, "public draft", 0, 0, 0)?;
    let state = State {
        fields: Some(fields),
        saved_generation: Some(0),
        ..State::default()
    };
    ui.set_decoy_kind(0);
    assert!(!entry::unsaved(&ui, &state));
    ui.set_single_record(true);
    assert!(entry::unsaved(&ui, &state));
    ui.set_single_record(false);
    ui.set_decoy_kind(1);
    assert!(entry::unsaved(&ui, &state));
    ui.set_decoy_kind(0);
    ui.set_tab(1);
    assert!(entry::unsaved(&ui, &state));
    Ok(())
}

#[test]
fn closing_the_hosted_window_goes_back_to_the_viewer() -> Result<(), Box<dyn std::error::Error>> {
    slint::platform::set_platform(Box::new(Windows))?;
    let viewer = Viewer::new()?;
    viewer.show()?;
    let mut desktop = Desktop {
        protection: Err("Test admission refused".into()),
        paths: Vec::new(),
        prepared: false,
    };
    let appearance = Appearance {
        theme: 3,
        advanced: false,
        menu_visible: true,
    };
    let resumed = Rc::new(RefCell::new(0));
    let count = resumed.clone();
    let weak = viewer.as_weak();
    let screen = desktop.open(viewer.window(), appearance, move |_| {
        *count.borrow_mut() += 1;
        weak.upgrade().map_or(Ok(()), |viewer| viewer.show())
    })?;
    // The window manager's close, Alt+F4 and the header's × all send this request.
    screen
        .ui
        .window()
        .dispatch_event(WindowEvent::CloseRequested);
    assert_eq!(*resumed.borrow(), 1, "closing goes back to the viewer");
    assert!(viewer.window().is_visible());
    assert!(!screen.ui.window().is_visible());
    drop(screen);
    // A viewer that cannot reopen leaves this window up, with a session and the reason.
    let screen = desktop.open(viewer.window(), appearance, |_| {
        Err(slint::PlatformError::Other("Test viewer refused".into()))
    })?;
    screen
        .ui
        .window()
        .dispatch_event(WindowEvent::CloseRequested);
    assert!(screen.ui.window().is_visible());
    assert!(screen.ui.get_toast().contains("Cannot reopen the viewer"));
    drop(screen);
    viewer.hide()?;
    Ok(())
}

#[test]
fn passwords_follow_the_core_rules_before_a_job_starts() -> Result<(), Box<dyn std::error::Error>> {
    let typed = |first: &str, second: &str| -> Result<Fields, String> {
        let mut fields = Fields::new()?;
        fields.edit_range(PASSWORD, first, 0, 0, 0)?;
        fields.edit_range(DECOY_PASSWORD, second, 0, 0, 0)?;
        Ok(fields)
    };
    let one = [true, false, false, false];
    let two = [true, false, true, false];
    let fields = typed("a public password 1", "short")?;
    assert!(actions::check_passwords(&fields, one, 3).is_ok());
    let short = actions::check_passwords(&fields, two, 2).unwrap_err();
    assert!(short.starts_with("Decoy password: "), "{short}");
    let empty = actions::check_passwords(&typed("", "")?, one, 3).unwrap_err();
    assert!(empty.starts_with("Password: "), "{empty}");
    // A composed and a decomposed é are one password after NFKD, so the pair is refused.
    let same = typed("caf\u{e9} public password", "cafe\u{301} public password")?;
    assert!(
        actions::check_passwords(&same, two, 2)
            .unwrap_err()
            .contains("must differ")
    );
    assert!(
        actions::check_passwords(&same, two, 4)
            .unwrap_err()
            .contains("the same")
    );
    let different = typed("caf\u{e9} public password", "another public password")?;
    assert!(actions::check_passwords(&different, two, 5).is_ok());
    Ok(())
}

#[test]
fn actions_that_cannot_run_are_refused_by_their_handlers() -> Result<(), Box<dyn std::error::Error>>
{
    slint::platform::set_platform(Box::new(Windows))?;
    let ui = Main::new()?;
    set_options(&ui);
    let state = Rc::new(RefCell::new(State::default()));
    let (events, _) = mpsc::channel();
    wire_jobs(&ui, &state, &events);
    wire_photos(&ui, &state, &events);
    // No protected session: choosing an output opens no chooser.
    ui.invoke_choose_output();
    assert!(state.borrow().pending_output.is_none());
    assert_eq!(
        ui.get_toast(),
        "An output can be chosen once the protected session is open."
    );
    // A job is running: adding files waits for it.
    state.borrow_mut().fields = Some(Fields::new()?);
    ui.set_busy(true);
    ui.invoke_add_files();
    assert_eq!(
        ui.get_toast(),
        "Wait for the operation before adding files."
    );
    ui.set_busy(false);
    Ok(())
}

/// Inside a host the window opens again in the same process; each new window asks for locked
/// memory again, whatever the one before chose. The choice is process-wide, so the check runs in
/// a child of the test binary.
#[test]
fn a_window_opened_again_asks_for_locked_memory_again() -> Result<(), Box<dyn std::error::Error>> {
    const CHILD: &str = "STEGOCODE_HOSTED_LOCK_AGAIN";
    const NAME: &str =
        "workspaces::stegocode::host_tests::a_window_opened_again_asks_for_locked_memory_again";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe()?)
            .args(["--exact", NAME, "--test-threads=1"])
            .env(CHILD, "1")
            .status()?;
        assert!(status.success());
        return Ok(());
    }
    slint::platform::set_platform(Box::new(Windows))?;
    let viewer = Viewer::new()?;
    viewer.show()?;
    let mut desktop = Desktop {
        protection: Err("Test admission refused".into()),
        paths: Vec::new(),
        prepared: false,
    };
    let appearance = Appearance {
        theme: 1,
        advanced: false,
        menu_visible: true,
    };
    let first = desktop.open(viewer.window(), appearance, |_| Ok(()))?;
    crate::security::go_on_without_lock();
    drop(first);
    assert!(!crate::security::lock_required());
    let second = desktop.open(viewer.window(), appearance, |_| Ok(()))?;
    assert!(crate::security::lock_required());
    assert!(!second.ui.get_memory_unlocked());
    Ok(())
}
