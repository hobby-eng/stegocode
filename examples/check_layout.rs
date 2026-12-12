//! Render the StegoCode window with synthetic images, without a display server.
use slint::{
    ComponentHandle, ModelRc, PhysicalSize, PlatformError, SharedString, VecModel,
    platform::{
        Platform, PointerEventButton, WindowAdapter, WindowEvent,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    },
};
use std::{path::Path, rc::Rc};
slint::slint! {
    #[edition = "1.19"]
    import { Main, PhotoRow, Cell, NoticeRow, Help, HelpEntry, CheckRow, Theme } from "../ui/app.slint";
    export { Main, PhotoRow, Cell, NoticeRow, Help, HelpEntry, CheckRow, Theme }
}
#[path = "../src/workspaces/stegocode/layout_check.rs"]
mod layout_check;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
struct SnapshotPlatform(Rc<MinimalSoftwareWindow>);
impl Platform for SnapshotPlatform {
    fn create_window_adapter(&self) -> std::result::Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}
fn names(items: impl Iterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items.map(SharedString::from).collect::<Vec<_>>(),
    ))
}
fn save(ui: &Main, output: &Path, name: &str) -> Result<()> {
    let pixels = ui.window().take_snapshot()?;
    image::save_buffer(
        output.join(name),
        pixels.as_bytes(),
        pixels.width(),
        pixels.height(),
        image::ColorType::Rgba8,
    )?;
    Ok(())
}
fn click(ui: &Main, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    for event in [
        WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        },
        WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        },
    ] {
        ui.window().dispatch_event(event);
    }
}
fn size_argument(index: usize, default: u32, range: std::ops::RangeInclusive<u32>) -> Result<u32> {
    let value = std::env::args()
        .nth(index)
        .map(|s| s.parse::<u32>())
        .transpose()?
        .unwrap_or(default);
    if !range.contains(&value) {
        return Err(format!("Window size must be within {range:?}").into());
    }
    Ok(value)
}
fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--native-frame") {
        return native_frame();
    }
    let output = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .ok_or("Pass a new output directory")?;
    std::fs::create_dir(&output)?;
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(SnapshotPlatform(window.clone())))?;
    let ui = Main::new()?;
    let width = size_argument(2, 1060, 960..=4096)?;
    let height = size_argument(3, 800, 720..=2160)?;
    window.set_size(PhysicalSize::new(width, height));
    fill(&ui);
    ui.show()?;
    for (theme, name) in [(3, "gray"), (4, "light"), (1, "night")] {
        if std::env::args()
            .nth(4)
            .is_some_and(|selected| selected != name)
        {
            continue;
        }
        ui.global::<Theme>().set_v(theme);
        for (depth, tab, suffix) in [
            (0, 0, "stego"),
            (1, 0, "stego-advanced"),
            (1, 1, "recover-advanced"),
        ] {
            ui.set_depth(depth);
            ui.set_tab(tab);
            save(&ui, &output, &format!("{name}-{suffix}.png"))?;
            if tab == 1 {
                ui.set_part_limit(stego_core::THRESHOLD_MAX as i32);
                ui.set_part_number(3);
                ui.set_additional_name("Photo-05.jpg".into());
                for (action, suffix) in [(1, "add"), (2, "replace")] {
                    ui.set_recovery_action(action);
                    save(&ui, &output, &format!("{name}-{suffix}.png"))?;
                }
                ui.set_recovery_action(0);
            }
        }
    }
    ui.global::<Theme>().set_v(3);
    ui.set_tab(0);
    layout_check::check(&ui, Some(&output))?;
    for (theme, name) in [(3, "gray"), (4, "light"), (1, "night")] {
        if std::env::args()
            .nth(4)
            .is_some_and(|selected| selected != name)
        {
            continue;
        }
        ui.global::<Theme>().set_v(theme);
        popups(&ui, &output, name)?;
        menus(&ui, &output, name)?;
        narrow(&ui, &window, &output, name)?;
    }
    ui.global::<Theme>().set_v(3);
    println!("Final appearance: {}", ui.global::<Theme>().get_v());
    Ok(())
}

/// Synthetic public fixtures for every part of the screen.
fn fill(ui: &Main) {
    ui.set_mode_options(names(stego_core::Mode::ALL.iter().map(|m| m.name().into())));
    ui.set_model_options(names(
        stego_core::CostModel::ALL.iter().map(|m| m.name().into()),
    ));
    ui.set_rule_options(names(
        stego_core::SiteRule::ALL.iter().map(|m| m.name().into()),
    ));
    ui.set_length_options(names(
        stego_core::Length::ALL.iter().map(|m| m.name().into()),
    ));
    ui.set_memory_options(names((0..30).map(|n| {
        format!(
            "{n} · {} MiB",
            stego_core::WorkFactor::new(0, n)
                .map(|w| w.memory_kib() / 1024)
                .unwrap_or(0)
        )
    })));
    let cells = |pairs: &[(&str, &str)]| {
        ModelRc::new(VecModel::from(
            pairs
                .iter()
                .map(|(label, value)| Cell {
                    label: (*label).into(),
                    value: (*value).into(),
                    note: "Synthetic display fixture".into(),
                    warn: false,
                })
                .collect::<Vec<_>>(),
        ))
    };
    ui.set_method_cells(cells(&[
        ("Mode", "Nested"),
        ("Secret layer", "Padding"),
        ("Cost model", "J-UNIWARD"),
        ("Site rule", "grow1"),
        ("Trellis", "h = 10"),
        ("Rate", "0.050"),
        ("Length", "auto"),
    ]));
    ui.set_key_cells(cells(&[
        ("Set", "Any 2 of 3"),
        ("Secret stretch", "PIM 0 · L0"),
        ("Keys", "HKDF-SHA-256"),
        ("Cipher", "XChaCha20"),
        ("Check", "Read-back"),
        ("Self-test", "Passed"),
        ("Protection", "SPC 0.4.1"),
    ]));
    ui.set_photo_cells(cells(&[
        ("Container", "Baseline"),
        ("Coefficients", "0.9 M AC"),
        ("Restart", "None"),
        ("After image", "None"),
        ("Room", "3.4 KiB"),
        ("Memory", "0.2 GB"),
        (
            "Notices",
            "Keep the original private · Taken in Samsung Expert RAW mode",
        ),
    ]));
    // The notice a Samsung Expert RAW photo carries, as the carrier details frame it.
    ui.set_photo_notices(ModelRc::new(VecModel::from(vec![NoticeRow {
        title: "Taken in Samsung Expert RAW mode".into(),
        text: "If you have a companion DNG, keep it private too. It may contain a copy of this JPEG, and whoever has it can compare it with the written photo.".into(),
    }])));
    ui.set_capacity_total("3481 B".into());
    ui.set_capacity_used("32 B".into());
    ui.set_capacity_free("3449 B".into());
    ui.set_set_notices(
        "Notice on 1 photo: Photo-01.jpg (Taken in Samsung Expert RAW mode). Select it for details.".into(),
    );
    ui.set_profile_text("decoy/grow1/juniward".into());
    ui.set_measured_options(ModelRc::new(VecModel::from(vec![
        SharedString::from("Custom"),
        SharedString::from("standard/frozen1/juniward"),
        SharedString::from("decoy/grow1/juniward"),
    ])));
    ui.set_measured_i(2);
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(480, 320);
    for (i, p) in buffer.make_mut_slice().iter_mut().enumerate() {
        let x = (i % 480) as u8;
        let y = (i / 480) as u8;
        *p = slint::Rgba8Pixel::new(x, y, 90, 255);
    }
    let photo = slint::Image::from_rgba8(buffer);
    let rows = (0..4)
        .map(|n| PhotoRow {
            name: format!("Photo-{:02}.jpg", n + 1).into(),
            thumb: photo.clone(),
            format: "Baseline 4:4:4".into(),
            size: "1.2 MiB".into(),
            room: "3.4 KiB".into(),
            notice: n == 0,
        })
        .collect::<Vec<_>>();
    ui.set_rows(ModelRc::new(VecModel::from(rows)));
    ui.set_preview_caption("Photo-01.jpg · 1024 × 1024".into());
    ui.set_photo_count(4);
    ui.set_count_text("4 photos · 4 ready".into());
    ui.set_protection("Layout fixture — no secrets".into());
    ui.set_payload_label("A deliberately very long public fixture filename.bin · 32 B".into());
    ui.set_mode_i(2);
    ui.set_kind(1);
}

/// The password generator and the memory preparation, as they open over the screen.
fn popups(ui: &Main, output: &Path, theme: &str) -> Result<()> {
    ui.on_password_entropy(|kind, count, _, _, _, _, _| {
        let size: f64 = if kind == 1 { 7776.0 } else { 79.0 };
        format!(
            "Generator entropy: ≈ {:.1} bits",
            f64::from(count) * size.log2()
        )
        .into()
    });
    for (kind, name) in [(1, "password-words"), (2, "password-characters")] {
        ui.set_generator_kind(kind);
        ui.set_generator_count(if kind == 1 { 6 } else { 24 });
        ui.invoke_show_generator(0);
        ui.set_generated_lines(ModelRc::new(VecModel::from(vec![SharedString::from(
            "public layout fixture password",
        )])));
        ui.set_generator_status(
            "Copy requested. Clipboard history may retain the password.".into(),
        );
        save(ui, output, &format!("{theme}-{name}.png"))?;
        ui.invoke_close_generator();
    }
    ui.set_memory_limits("This window: 8 MiB soft / 8 MiB hard. The new limit applies only to the new window and its workers.".into());
    ui.set_memory_result("No secret state is transferred to the new window.".into());
    ui.invoke_show_memory_preparation();
    save(ui, output, &format!("{theme}-memory-preparation.png"))?;
    ui.invoke_hide_memory_preparation();
    // The settings dialog in the advanced mode, every section shown.
    ui.set_depth(1);
    ui.invoke_show_settings_popup();
    save(ui, output, &format!("{theme}-settings-dialog.png"))?;
    // The payload rate's help marker in the dialog, opened by a real click.
    ui.global::<Help>().on_entry(|_| HelpEntry {
        title: "Payload rate α".into(),
        body: "Record bits per non-zero AC coefficient. With decoy pads the decoy record to this size; the secret takes about 5 % of its bits. More gives more room but makes the photo easier to detect. Default 0.050; up to 0.05 is recommended, above 0.1 is riskier, above 0.2 is not recommended. Range 0.001–1.000.".into(),
        link: "Settings guide: payload rate".into(),
    });
    click(ui, 268., 297.);
    save(ui, output, &format!("{theme}-help-popover.png"))?;
    click(ui, 700., 380.);
    ui.invoke_hide_settings_popup();
    // The full self-test's dialog with the checks of a finished run.
    let checks = [
        "SHA-256: FIPS 180-2 B.1",
        "HKDF-SHA-256: RFC 5869 A.1",
        "XChaCha20-Poly1305: draft-irtf-cfrg-xchacha A.1",
        "Argon2id: RFC 9106 5.3",
        "Reed–Solomon: 01 02 03 04 gives parity 45 5E",
        "Shamir and dispersal: 2 of 3 open, 1 does not (round trip)",
        "Argon2id at the default 128 MiB: the reference implementation's answer",
        "A whole job: hide in the sample photo and read back (round trip)",
    ];
    ui.set_self_test_rows(ModelRc::new(VecModel::from(
        checks
            .iter()
            .map(|name| CheckRow {
                name: (*name).into(),
                passed: true,
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_self_test_summary("8 of 8 checks passed in 38 s. Published known answers for every algorithm, then a whole hide-and-read job on the built-in sample photo.".into());
    ui.set_protected(true);
    ui.invoke_show_self_test();
    save(ui, output, &format!("{theme}-self-test.png"))?;
    ui.invoke_hide_self_test();
    // A report from the Tools menu, with the core's own lines for a public fixture photo.
    ui.invoke_show_report(
        "Photo inspection".into(),
        "Photo 1 · JPEG · 1258291 bytes\n  1024 × 1024 px · Baseline · 4:4:4 · 1 scans\n  Estimated quality 92\n  Recommended room 3481 bytes · maximum 17405 bytes · 139240 sites\n  Keep the original photo private. If the camera also saved a RAW file, keep that file private too.\n  14 JPEG segments · 0 trailing bytes".into(),
    );
    save(ui, output, &format!("{theme}-report.png"))?;
    ui.invoke_hide_report();
    ui.invoke_hide_leave_prompt();
    ui.invoke_close_generator();
    Ok(())
}

/// Each menu opened by a real click on its entry; extra x,y arguments probe further clicks.
fn menus(ui: &Main, output: &Path, theme: &str) -> Result<()> {
    ui.set_menu_visible(true);
    ui.set_depth(1);
    let _ = ui.window().take_snapshot()?;
    for (x, name) in [
        (38., "file"),
        (86., "view"),
        (136., "tools"),
        (186., "help"),
    ] {
        click(ui, x, 80.);
        save(ui, output, &format!("{theme}-{name}-menu.png"))?;
        // A click outside the open menu closes it before the next one opens.
        click(ui, 700., 80.);
    }
    ui.invoke_show_shortcuts();
    save(ui, output, &format!("{theme}-keyboard-shortcuts.png"))?;
    ui.invoke_hide_shortcuts();
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_licence(env!("CARGO_PKG_LICENSE").into());
    ui.set_project_link(env!("CARGO_PKG_REPOSITORY").into());
    ui.invoke_show_about();
    save(ui, output, &format!("{theme}-about.png"))?;
    ui.invoke_hide_about();
    for (index, point) in std::env::args().skip(5).enumerate() {
        let (x, y) = point.split_once(',').ok_or("Expected x,y probe point")?;
        click(ui, x.parse()?, y.parse()?);
        save(ui, output, &format!("{theme}-menu-step-{index}.png"))?;
    }
    Ok(())
}

// Inspect the real backend decorations; an offscreen render cannot establish their absence.
fn native_frame() -> Result<()> {
    use slint::winit_030::WinitWindowAccessor;
    let output = std::env::args_os()
        .nth(2)
        .map(std::path::PathBuf::from)
        .ok_or("Pass a new output directory")?;
    std::fs::create_dir(&output)?;
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .select()?;
    let ui = Main::new()?;
    let closed = Rc::new(std::cell::Cell::new(false));
    let close_seen = closed.clone();
    ui.window().on_close_requested(move || {
        close_seen.set(true);
        slint::CloseRequestResponse::KeepWindowShown
    });
    let result = Rc::new(std::cell::RefCell::new(None));
    let outcome = result.clone();
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
        let check = || -> std::result::Result<(), String> {
            let ui = weak.upgrade().ok_or("Window disappeared")?;
            if ui.window().with_winit_window(|w| w.is_decorated()) != Some(false) {
                return Err("Native window decorations are still enabled".into());
            }
            save(&ui, &output, "native-window.png").map_err(|e| e.to_string())?;
            ui.window()
                .dispatch_event_with_result(WindowEvent::CloseRequested)
                .map_err(|e| e.to_string())?;
            if !closed.get() || !ui.window().is_visible() {
                return Err("Close request bypassed its veto handler".into());
            }
            Ok(())
        };
        *outcome.borrow_mut() = Some(check());
        let _ = slint::quit_event_loop();
    });
    ui.run()?;
    result
        .borrow_mut()
        .take()
        .ok_or("Native check did not run")??;
    println!("Native decorations disabled; close-request veto preserved.");
    Ok(())
}

/// The advanced screen at the narrowest window the program allows.
fn narrow(ui: &Main, window: &MinimalSoftwareWindow, output: &Path, theme: &str) -> Result<()> {
    let size = window.size();
    window.set_size(PhysicalSize::new(960, 800));
    ui.set_depth(1);
    ui.set_tab(0);
    ui.set_model_i(0);
    save(ui, output, &format!("{theme}-narrow-advanced.png"))?;
    window.set_size(size);
    Ok(())
}
