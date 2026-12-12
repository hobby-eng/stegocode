//! The StegoCode workspace: the window's carriers, secret fields, recovery and passport, wired to
//! the core's isolated worker. Photos are public and read here; secrets stay in the fields until a
//! job takes them to the worker.

mod actions;
mod clipboard;
mod desktop;
mod entry;
mod fields;
mod help;
#[cfg(test)]
mod host_tests;
mod imports;
#[cfg(test)]
mod layout_check;
mod memory;
mod passport;
mod passwords;
mod photos;
mod presentation;
mod progress;
mod protected_editor;
mod reports;
mod self_test;
mod settings;
mod sizing;
mod tasks;
#[cfg(test)]
mod tests;

use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, mpsc},
    time::Duration,
};

use slint::{ComponentHandle, Image, ModelRc, SharedString, Timer, TimerMode, VecModel};
use stego_core::{CostModel, Length, Mode, Rate, Settings, SiteRule};

use crate::{files, jobs::Job};
use actions::{start_job, wire_jobs};
use fields::{DECOY_PASSWORD, DECOY_TEXT, Fields, PASSWORD, TEXT};
use photos::{Answer, Facts};

slint::slint! {
    #[edition = "1.19"]
    import { Main, PhotoRow, Cell, NoticeRow, SettingsCheck, Help, HelpEntry, CheckRow, KeyRow, Theme, EditorTools, EditorGlyph, EditorLayout, EditorPosition } from "../../ui/app.slint";
    export { Main, PhotoRow, Cell, NoticeRow, SettingsCheck, Help, HelpEntry, CheckRow, KeyRow, Theme, EditorTools, EditorGlyph, EditorLayout, EditorPosition }
}

/// File choices: photos to add, a new output.
const PICK_PHOTOS: i32 = 0;
const PICK_OUTPUT: i32 = 4;
const PICK_ADDITIONAL: i32 = 1;
/// Files are refused until admission has opened the protected session.
const SESSION_CLOSED: &str = "Files can be added once the protected session is open.";

struct Photo {
    path: PathBuf,
    facts: Facts,
    thumb: Image,
    hash: [u8; 32],
    bytes: Arc<Vec<u8>>,
    room: Option<usize>,
    /// The notices writing into it would give that ask something of the person.
    notices: Vec<stego_core::Notice>,
}

/// A job the window runs besides hiding and reading; its reply goes to its own dialog.
enum Running {
    /// The full self-test, and when it started.
    SelfTest(std::time::Instant),
    Inspection(String),
}

/// Work for the thread that reads photos and asks the core about them, so the window never waits.
enum Ask {
    Load(u64, PathBuf),
    Answer(usize, Settings, [u8; 32], Arc<Vec<u8>>),
    Fit(sizing::Request),
}

enum Tell {
    Folder(u64, PathBuf, Result<Vec<PathBuf>, String>),
    Loaded(u64, PathBuf, Box<photos::Photo>),
    Failed(u64, PathBuf, String),
    Answer(usize, Settings, [u8; 32], Answer),
    Fit(u64, Result<sizing::Estimate, String>),
}

#[derive(Default)]
struct State {
    progress: progress::Display,
    drop_regions: Rc<RefCell<desktop::Regions>>,
    photos: Vec<Photo>,
    pending: Vec<PathBuf>,
    fields: Option<Fields>,
    protection: Option<String>,
    worker_ready: bool,
    self_test: String,
    cancellation: Option<Arc<tasks::Cancellation>>,
    requests: Option<mpsc::Sender<tasks::Request>>,
    asks: Option<mpsc::Sender<Ask>>,
    answer: Option<(usize, Settings, Answer)>,
    asked: Option<(usize, Settings)>,
    payload: Option<PathBuf>,
    decoy_file: Option<PathBuf>,
    additional: Option<PathBuf>,
    picking_additional: bool,
    fit_due: Option<std::time::Instant>,
    fit_generation: u64,
    pending_output: Option<(u8, u64)>,
    output: Option<(u8, PathBuf)>,
    output_is_file: bool,
    capacity: Option<(usize, usize)>,
    outer_capacity: Option<(usize, usize)>,
    fit_report: Option<String>,
    /// Carriers named on the command line, loaded once the session opens.
    arguments: Vec<PathBuf>,
    saved_generation: Option<u64>,
    running_generation: Option<u64>,
    leave_prompt: Option<entry::Target>,
    leave_after_save: Option<entry::Target>,
    leave_after_stop: Option<entry::Target>,
    load_epoch: u64,
    fit_clock: Arc<std::sync::atomic::AtomicU64>,
    /// The settings in force when the settings dialog opened, for its Cancel.
    settings_snapshot: Option<settings::Snapshot>,
    /// The job in flight when it is not a hide or a read.
    running: Option<Running>,
    /// The last full self-test's report, for Copy report; public check names only.
    self_test_report: String,
    /// Keeps a Windows or macOS system awake while the session is open, so that no hibernation
    /// image takes its secrets to the disk.
    #[cfg(any(target_os = "macos", windows))]
    awake: Option<secret_protection_core::KeepAwake>,
}

/// Keeps the native window and its event pumps alive for exactly one session.
pub struct Workspace {
    ui: Main,
    _timers: [Timer; 3],
}

impl Workspace {
    pub(crate) fn run(&self) -> Result<(), slint::PlatformError> {
        self.ui.run()
    }

    pub(crate) fn show_for(
        &self,
        viewer: &slint::Window,
        appearance: crate::Appearance,
        resume: impl Fn(crate::Appearance) -> Result<(), slint::PlatformError> + 'static,
    ) -> Result<(), slint::PlatformError> {
        let ui = &self.ui;
        ui.set_hosted(true);
        show_keys(ui, true);
        ui.global::<Theme>().set_v(appearance.theme);
        ui.set_depth(i32::from(appearance.advanced));
        ui.set_menu_visible(appearance.menu_visible);
        let weak = ui.as_weak();
        ui.on_resume_viewer(move || {
            let Some(ui) = weak.upgrade() else { return };
            let style = crate::Appearance {
                theme: ui.global::<Theme>().get_v(),
                advanced: ui.get_depth() == 1,
                menu_visible: ui.get_menu_visible(),
            };
            match resume(style) {
                Ok(()) => {
                    let _ = ui.hide();
                }
                Err(error) => ui.set_toast(format!("Cannot reopen the viewer: {error}").into()),
            }
        });
        let size = viewer.size();
        if viewer.is_visible() && size.width > 0 && size.height > 0 {
            ui.window().set_size(size);
            ui.window().set_maximized(viewer.is_maximized());
        }
        ui.show()?;
        if viewer.is_visible()
            && let Err(error) = viewer.hide()
        {
            let _ = ui.hide();
            return Err(error);
        }
        Ok(())
    }
}

pub(crate) fn create(
    protection: Result<(), String>,
    paths: Vec<PathBuf>,
    prepared: bool,
) -> Result<Workspace, slint::PlatformError> {
    // A new window asks for locked memory again; no secret exists yet.
    crate::security::require_lock();
    let ui = Main::new()?;
    set_options(&ui);
    set_about(&ui);
    ui.set_apple(cfg!(target_vendor = "apple"));
    show_keys(&ui, false);
    ui.set_rows(ModelRc::new(VecModel::<PhotoRow>::default()));
    ui.set_count_text("No photos yet".into());
    ui.set_toast("Add photos to hide in or to read from".into());

    let (events, incoming) = mpsc::channel();
    let (tells, told) = mpsc::channel();
    let state = Rc::new(RefCell::new(State {
        protection: protection.clone().err(),
        self_test: "running".into(),
        asks: start_reader(tells).ok(),
        arguments: paths,
        ..State::default()
    }));
    if protection.is_ok() {
        match tasks::start(events.clone()) {
            Ok(requests) => state.borrow_mut().requests = Some(requests),
            Err(error) => ui.set_toast(format!("The job thread could not start: {error}").into()),
        }
    }
    show_protection(&ui, &state.borrow());
    entry::wire(&ui, &state);
    let _memory_timer = memory::wire(&ui, &state);

    wire_photos(&ui, &state, &events);
    protected_editor::wire(&ui, &state);
    wire_jobs(&ui, &state, &events);
    reports::wire(&ui, &state);
    wire_settings(&ui, &state);
    settings::wire(&ui, &state);
    help::wire(&ui);
    self_test::wire(&ui, &state);
    presentation::wire(&ui, &state);
    passwords::wire(&ui, &state);
    let _desktop_timer = desktop::wire(&ui, &state);

    if prepared {
        if let Some(error) = &state.borrow().protection {
            return Err(slint::PlatformError::Other(error.clone()));
        }
        if state.borrow().requests.is_none() {
            return Err(slint::PlatformError::Other(
                "Protected worker could not start.".into(),
            ));
        }
        let ready = incoming
            .recv_timeout(Duration::from_secs(60))
            .map_err(|_| {
                slint::PlatformError::Other("Protected startup did not complete.".into())
            })?;
        let mut state = state.borrow_mut();
        // A successful Ready event runs admission, memory check included.
        handle_event(&ui, &mut state, ready);
        if state.fields.is_none() || !state.worker_ready {
            return Err(slint::PlatformError::Other(
                "Protected startup checks refused entry.".into(),
            ));
        }
        // Keep the return shortcut and close actions gated until the parent receives
        // the handoff. Otherwise a live viewer could keep its readiness pipe open.
        ui.set_memory_preparing(true);
    }

    let mut handoff = prepared.then(std::time::Instant::now);
    let weak = ui.as_weak();
    let waiting = Rc::clone(&state);
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut state = waiting.borrow_mut();
        if let Some(start) = handoff {
            use slint::winit_030::WinitWindowAccessor;
            let ready = ui.window().is_visible() && ui.window().has_winit_window();
            if !ready && start.elapsed() < Duration::from_secs(10) {
                return;
            }
            handoff = None;
            if !ready
                || state.fields.is_none()
                || !state.worker_ready
                || crate::security::memory::notify_ready().is_err()
            {
                let _ = ui.hide();
                return;
            }
            ui.set_memory_preparing(false);
        }
        let events: Vec<tasks::Event> = incoming.try_iter().collect();
        for event in events {
            handle_event(&ui, &mut state, event);
        }
        sizing::poll(&ui, &mut state);
        if ui.get_busy() {
            state.progress.refresh(&ui);
        }
        let answers: Vec<Tell> = told.try_iter().collect();
        if !answers.is_empty() {
            handle_answers(&ui, &mut state, answers);
        }
    });
    refresh(&ui, &mut state.borrow_mut(), false);
    Ok(Workspace {
        ui,
        _timers: [timer, _memory_timer, _desktop_timer],
    })
}

fn wire_settings(ui: &Main, state: &Rc<RefCell<State>>) {
    let weak = ui.as_weak();
    let changed = Rc::clone(state);
    ui.on_settings_changed(move || {
        if let Some(ui) = weak.upgrade() {
            refresh(&ui, &mut changed.borrow_mut(), true);
        }
    });
}

fn names(items: impl Iterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items.map(SharedString::from).collect::<Vec<_>>(),
    ))
}

fn index<T: PartialEq>(items: &[T], wanted: &T) -> i32 {
    items
        .iter()
        .position(|item| item == wanted)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or_default()
}

/// The package's own version, licence and project link, for About StegoCode.
fn set_about(ui: &Main) {
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_licence(env!("CARGO_PKG_LICENSE").into());
    ui.set_project_link(env!("CARGO_PKG_REPOSITORY").into());
}

/// The pickers' lists and the choice the window starts with: a decoy under J-UNIWARD and grow1.
fn set_options(ui: &Main) {
    ui.set_part_limit(stego_core::THRESHOLD_MAX as i32);
    ui.set_mode_options(names(Mode::ALL.iter().map(|mode| mode.name().to_owned())));
    ui.set_model_options(names(
        CostModel::ALL.iter().map(|model| model.name().to_owned()),
    ));
    ui.set_rule_options(names(
        SiteRule::ALL.iter().map(|rule| rule.name().to_owned()),
    ));
    ui.set_length_options(names(
        Length::ALL.iter().map(|length| length.name().to_owned()),
    ));
    ui.set_measured_options(names(
        std::iter::once("Custom".to_owned()).chain(
            Settings::PROFILES
                .iter()
                .map(|profile| (*profile).to_owned()),
        ),
    ));
    ui.set_memory_options(names((0..30).map(|level| {
        let kib = stego_core::WorkFactor::new(0, level)
            .map(|w| w.memory_kib())
            .unwrap_or(0);
        format!("{level} · {}", presentation::memory_label(kib))
    })));
    settings::refresh_threads(ui);
    settings::start(ui);
}

fn pick<T: Copy>(items: &[T], at: i32) -> T {
    let at = usize::try_from(at).unwrap_or_default();
    items[at.min(items.len() - 1)]
}

fn settings_of(ui: &Main, _photos: usize) -> Settings {
    let cost_model = pick(&CostModel::ALL, ui.get_model_i());
    let mode = pick(&Mode::ALL, ui.get_mode_i());
    Settings {
        mode,
        cost_model,
        site_rule: if mode == Mode::Decoy {
            SiteRule::Grow1
        } else {
            pick(&SiteRule::ALL, ui.get_rule_i())
        },
        rate: settings::rate(ui),
        length: pick(&Length::ALL, ui.get_length_i()),
        needed: (ui.get_spread() == 0).then(|| u8::try_from(ui.get_threshold()).unwrap_or(2)),
        tuning: settings::tuning(ui, cost_model),
        workers: settings::workers(ui),
    }
}

fn work_of(ui: &Main) -> (u32, u32) {
    (
        ui.get_pim_i().clamp(0, 1023) as u32,
        ui.get_level().clamp(0, 29) as u32,
    )
}

// ---------------------------------------------------------------------------------------------
// Photos.

fn start_reader(tells: mpsc::Sender<Tell>) -> std::io::Result<mpsc::Sender<Ask>> {
    let (asks, asked) = mpsc::channel::<Ask>();
    std::thread::Builder::new()
        .name("stegocode-photos".into())
        .spawn(move || {
            for ask in asked {
                let tell = match ask {
                    Ask::Load(epoch, path) if path.is_dir() => {
                        let result = imports::folder(&path);
                        Tell::Folder(epoch, path, result)
                    }
                    Ask::Load(epoch, path) => match read(&path) {
                        Ok(bytes) => {
                            let name = files::label(&path);
                            Tell::Loaded(epoch, path, Box::new(photos::load(name, bytes)))
                        }
                        Err(error) => Tell::Failed(epoch, path, error),
                    },
                    Ask::Answer(at, settings, hash, bytes) => {
                        Tell::Answer(at, settings, hash, photos::answer(&bytes, &settings))
                    }
                    Ask::Fit(request) => {
                        if request.stale() {
                            continue;
                        }
                        Tell::Fit(request.generation, sizing::calculate(&request))
                    }
                };
                if tells.send(tell).is_err() {
                    return;
                }
            }
        })?;
    Ok(asks)
}

fn read(path: &std::path::Path) -> Result<Vec<u8>, String> {
    if !imports::jpeg(path) {
        return Err("Choose a JPEG carrier (.jpg or .jpeg).".into());
    }
    files::read_preview(path)
}

fn ask_load(state: &mut State, path: PathBuf) {
    if (!path.is_dir() && !imports::jpeg(&path))
        || state.photos.len() + state.pending.len() >= files::MAX_PHOTOS
    {
        return;
    }
    if state.photos.iter().any(|photo| photo.path == path) || state.pending.contains(&path) {
        return;
    }
    if let Some(asks) = &state.asks
        && asks.send(Ask::Load(state.load_epoch, path.clone())).is_ok()
    {
        state.pending.push(path);
    }
}

/// Loads the carriers named on the command line; admission calls it once the session is open.
fn load_arguments(ui: &Main, state: &mut State) {
    let paths = std::mem::take(&mut state.arguments);
    if paths
        .iter()
        .any(|path| !path.is_dir() && !imports::jpeg(path))
    {
        ui.set_toast("Carriers accept JPEG photos or folders containing JPEG photos.".into());
    } else if !paths.is_empty() {
        ui.set_toast("Loading the photos named on the command line…".into());
    }
    for path in paths {
        ask_load(state, path);
    }
}

fn wire_photos(ui: &Main, state: &Rc<RefCell<State>>, events: &mpsc::Sender<tasks::Event>) {
    let weak = ui.as_weak();
    let events = events.clone();
    let adding = Rc::clone(state);
    ui.on_add_files(move || {
        let Some(ui) = weak.upgrade() else { return };
        if adding.borrow().fields.is_none() {
            ui.set_toast(SESSION_CLOSED.into());
            return;
        }
        if ui.get_busy() {
            ui.set_toast("Wait for the operation before adding files.".into());
            return;
        }
        choose(&ui, &events, PICK_PHOTOS, 0);
        ui.set_toast("Choose photos in the window that opens; several at once work".into());
    });
    let weak = ui.as_weak();
    let changed = Rc::clone(state);
    ui.on_select(move |at| {
        if let Some(ui) = weak.upgrade() {
            select(&ui, &mut changed.borrow_mut(), at);
        }
    });
    let weak = ui.as_weak();
    let changed = Rc::clone(state);
    ui.on_remove_selected(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut state = changed.borrow_mut();
        let Ok(at) = usize::try_from(ui.get_selected()) else {
            return;
        };
        if at >= state.photos.len() || ui.get_busy() {
            return;
        }
        if ui.get_spread() == 0 && state.photos.len() <= ui.get_threshold() as usize {
            ui.set_toast("Lower k or choose All photos before removing this carrier.".into());
            return;
        }
        let gone = state.photos.remove(at);
        state.answer = None;
        state.asked = None;
        ui.set_toast(
            format!(
                "Removed {} from the set; the file on disk stays",
                gone.facts.name
            )
            .into(),
        );
        let left = state.photos.len();
        show_rows(&ui, &state);
        if left > 0 {
            select(
                &ui,
                &mut state,
                i32::try_from(at.min(left - 1)).unwrap_or_default(),
            );
        } else {
            ui.set_selected(-1);
            ui.set_photo_cells(ModelRc::new(VecModel::<Cell>::default()));
            ui.set_photo_notices(ModelRc::new(VecModel::default()));
            ui.set_preview_caption("".into());
        }
        refresh(&ui, &mut state, true);
    });
}

/// Shows photo `at` in the carrier details and the passport.
fn select(ui: &Main, state: &mut State, at: i32) {
    ui.set_selected(at);
    if let Some(photo) = usize::try_from(at).ok().and_then(|at| state.photos.get(at)) {
        ui.set_preview_caption(caption(photo).into());
    }
    refresh(ui, state, false);
}

fn caption(photo: &Photo) -> String {
    format!("{} · {}", photo.facts.name, photo.facts.dims)
}

fn row(photo: &Photo, unit: i32) -> PhotoRow {
    PhotoRow {
        thumb: photo.thumb.clone(),
        name: photo.facts.name.clone().into(),
        format: photo.facts.format.clone().into(),
        size: photo.facts.size.clone().into(),
        room: photo
            .room
            .map_or_else(|| "—".to_owned(), |n| presentation::units(n, unit))
            .into(),
        notice: !photo.notices.is_empty(),
    }
}

fn show_rows(ui: &Main, state: &State) {
    ui.set_photo_count(i32::try_from(state.photos.len()).unwrap_or(0));
    ui.set_distribution_options(names(
        settings::distribution_options(state.photos.len()).into_iter(),
    ));
    let rows: Vec<PhotoRow> = state
        .photos
        .iter()
        .map(|p| row(p, ui.get_capacity_unit()))
        .collect();
    ui.set_rows(ModelRc::new(VecModel::from(rows)));
    let ready = state.photos.iter().filter(|photo| photo.facts.ok).count();
    ui.set_count_text(format!("{} photos · {ready} ready", state.photos.len()).into());
}

fn handle_answers(ui: &Main, state: &mut State, answers: Vec<Tell>) {
    let mut rows_changed = false;
    let mut again = false;
    let mut inputs_changed = false;
    for tell in answers {
        match tell {
            Tell::Folder(epoch, path, result) => {
                if epoch != state.load_epoch || !state.pending.contains(&path) {
                    continue;
                }
                state.pending.retain(|p| *p != path);
                match result {
                    Ok(paths)
                        if paths.len() + state.photos.len() + state.pending.len()
                            <= files::MAX_PHOTOS =>
                    {
                        if paths.is_empty() {
                            ui.set_toast("No JPEG photos in this folder.".into());
                        }
                        for path in paths {
                            ask_load(state, path);
                        }
                    }
                    Ok(_) => ui.set_toast("Choose at most 256 JPEG photos in total.".into()),
                    Err(error) => ui.set_toast(error.into()),
                }
            }
            Tell::Loaded(epoch, path, photo) => {
                if epoch != state.load_epoch {
                    continue;
                }
                if !state.pending.contains(&path) {
                    continue;
                }
                state.pending.retain(|pending| *pending != path);
                if let Some(same) = state.photos.iter().find(|known| known.hash == photo.hash) {
                    ui.set_toast(
                        format!(
                            "{} is the same file as {}: counted once",
                            photo.facts.name, same.facts.name
                        )
                        .into(),
                    );
                    continue;
                }
                let photos::Photo {
                    facts,
                    thumb,
                    bytes,
                    hash,
                } = *photo;
                let thumb = thumb.map(Image::from_rgba8).unwrap_or_default();
                ui.set_toast(format!("Added {}", facts.name).into());
                state.photos.push(Photo {
                    path,
                    facts,
                    thumb,
                    hash,
                    bytes: Arc::new(bytes),
                    room: None,
                    notices: Vec::new(),
                });
                if state.photos.len() == 1 {
                    select(ui, state, 0);
                }
                rows_changed = true;
                inputs_changed = true;
                again = true;
            }
            Tell::Fit(generation, result) => {
                if generation == state.fit_generation {
                    sizing::show(ui, state, result);
                }
            }
            Tell::Failed(epoch, path, error) => {
                if epoch != state.load_epoch {
                    continue;
                }
                state.pending.retain(|pending| *pending != path);
                ui.set_toast(format!("{}: {error}", files::label(&path)).into());
            }
            Tell::Answer(at, settings, hash, answer) => {
                if state.asked == Some((at, settings))
                    && state.photos.get(at).is_some_and(|p| p.hash == hash)
                {
                    state.answer = Some((at, settings, answer));
                    state.asked = None;
                    again = true;
                }
            }
        }
    }
    if rows_changed {
        show_rows(ui, state);
    }
    if again {
        refresh(ui, state, inputs_changed);
    }
}

/// Every cell from the settings in force and the selected photo; asks the core about the photo
/// when the settings or the photo changed, and for every photo's room when `rooms` is set.
fn refresh(ui: &Main, state: &mut State, rooms: bool) {
    if state
        .output
        .as_ref()
        .is_some_and(|(operation, _)| *operation == 2)
        && state.output_is_file != (state.photos.len() == 1)
    {
        state.output = None;
        ui.set_output_label("Save to…".into());
    }
    let settings = settings_of(ui, state.photos.len());
    if rooms {
        sizing::schedule(ui, state);
    }
    let (method, profile) = passport::method(&settings, ui.get_has_decoy());
    // Adding or replacing a photo writes with these settings, so the passport shows them.
    ui.set_method_cells(ModelRc::new(VecModel::from(
        if ui.get_tab() == 0 || ui.get_recovery_action() != 0 {
            method
        } else {
            passport::recovery_method()
        },
    )));
    ui.set_measured_i(settings::measured_index(&profile));
    ui.set_profile_text(profile.into());
    let protection = ui.get_protection().to_string();
    ui.set_key_cells(ModelRc::new(VecModel::from(passport::keys(
        &settings,
        work_of(ui),
        (ui.get_decoy_pim(), ui.get_decoy_level()),
        &state.self_test,
        &protection,
        ui.get_tab() != 0,
        if ui.get_tab() == 0 {
            ui.get_has_decoy()
        } else {
            ui.get_read_behind()
        },
    ))));
    show_photo_passport(ui, state);
}

fn show_photo_passport(ui: &Main, state: &mut State) {
    let settings = settings_of(ui, state.photos.len());
    let Some(at) = usize::try_from(ui.get_selected()).ok() else {
        return;
    };
    let Some(photo) = state.photos.get(at) else {
        return;
    };
    let fresh = state
        .answer
        .as_ref()
        .filter(|answer| answer.0 == at && answer.1 == settings)
        .map(|answer| &answer.2);
    ui.set_photo_notices(ModelRc::new(VecModel::from(passport::attention(fresh))));
    ui.set_photo_cells(ModelRc::new(VecModel::from(passport::photo(
        &photo.facts,
        fresh,
        &photo.room.filter(|_| ui.get_tab() == 0).map_or_else(
            || "—".into(),
            |n| presentation::units(n, ui.get_capacity_unit()),
        ),
    ))));
    if fresh.is_none()
        && state.asked != Some((at, settings))
        && let Some(asks) = &state.asks
        && asks
            .send(Ask::Answer(
                at,
                settings,
                photo.hash,
                Arc::clone(&photo.bytes),
            ))
            .is_ok()
    {
        state.asked = Some((at, settings));
    }
}

// ---------------------------------------------------------------------------------------------
// Secret fields.

fn show_fields(ui: &Main, fields: &Fields) {
    ui.set_pw_dots(fields.password_shown(PASSWORD, ui.get_password_visible()));
    ui.set_message_text(fields.display_text(TEXT));
    ui.set_decoy_text(fields.display_text(DECOY_TEXT));
    ui.set_decoy_pw_dots(fields.password_shown(DECOY_PASSWORD, ui.get_decoy_password_visible()));
}

/// The passport's protection line once every check passed; it names a run without locked memory.
fn protected_text(locked: bool) -> &'static str {
    if locked {
        "Window: no swap · no dumps · startup untraced. Worker checks passed; strict memory is checked per operation."
    } else {
        "Window: no swap · no dumps · startup untraced. Worker checks passed; strict memory is checked per operation without locked memory, off by your choice for this window."
    }
}

fn show_protection(ui: &Main, state: &State) {
    let (text, ok) = match (&state.protection, state.worker_ready) {
        (Some(error), _) => (format!("Not protected: {error}"), false),
        (None, false) => ("Starting the core's isolated worker…".to_owned(), false),
        (None, true) => (
            protected_text(crate::security::lock_required()).to_owned(),
            true,
        ),
    };
    ui.set_protection(text.into());
    ui.set_protected(ok);
    ui.set_memory_unlocked(!crate::security::lock_required());
    ui.set_secrets_open(ok && state.fields.is_some());
}

// ---------------------------------------------------------------------------------------------
// Jobs.

fn choose(ui: &Main, events: &mpsc::Sender<tasks::Event>, role: i32, operation: i32) -> bool {
    let operation = if matches!(role, PICK_OUTPUT | 8)
        && (operation == 5 || operation == 2 && ui.get_photo_count() == 1)
    {
        1
    } else {
        operation
    };
    let events = events.clone();
    let epoch = ui.get_session_epoch();
    if let Err(error) = std::thread::Builder::new()
        .name("stegocode-picker".into())
        .spawn(move || {
            let _ = events.send(tasks::Event::Picked(
                role,
                epoch,
                files::choose(role, operation),
            ));
        })
    {
        ui.set_toast(format!("The file chooser could not start: {error}").into());
        return false;
    }
    true
}

/// Route a worker reply or file selection back to its originating operation.
fn handle_event(ui: &Main, state: &mut State, event: tasks::Event) {
    if let tasks::Event::Picked(_, epoch, _) = &event
        && *epoch != ui.get_session_epoch()
    {
        return;
    }
    match event {
        tasks::Event::Ready(result) => {
            match result {
                Ok(()) => {
                    state.worker_ready = true;
                    state.self_test = "passed".into();
                }
                Err(error) => {
                    state.worker_ready = false;
                    state.requests = None;
                    state.self_test = "failed".into();
                    entry::clear(ui, state);
                    ui.set_busy(false);
                    // The refusal stays on screen and keeps admission closed for this run.
                    state.protection = Some(error.clone());
                    ui.set_toast(error.into());
                }
            }
            show_protection(ui, state);
            refresh(ui, state, false);
            if state.worker_ready {
                entry::open(ui, state);
            }
        }
        tasks::Event::Progress(at) => {
            if ui.get_busy() {
                state.progress.update(at);
                state.progress.refresh(ui);
            }
        }
        tasks::Event::Publishing => {
            if ui.get_busy() {
                state.progress.publishing();
                state.progress.refresh(ui);
            }
        }
        tasks::Event::Finished(result) => {
            if let Some(running) = state.running.take() {
                match running {
                    Running::SelfTest(started) => finish_self_test(ui, state, started, result),
                    Running::Inspection(label) => reports::finish(ui, state, label, result),
                }
                return;
            }
            let stopped = state
                .cancellation
                .take()
                .is_some_and(|stop| stop.requested());
            ui.set_busy(false);
            let succeeded = result.as_ref().is_ok_and(|done| done.published) && !stopped;
            let terminated = result
                .as_ref()
                .err()
                .is_none_or(|e| e != crate::jobs::WORKER_END_ERROR);
            let generation = state.running_generation.take();
            if succeeded {
                state.saved_generation = generation;
            }
            let failed = result
                .as_ref()
                .err()
                .filter(|error| !stopped || **error != stego_core::StegoError::Stopped.to_string());
            if let Some(error) = failed {
                ui.invoke_show_operation_error(error.clone().into());
            }
            let completed = result.is_ok() && !stopped;
            let report = match result {
                Err(error) if stopped && error == stego_core::StegoError::Stopped.to_string() => {
                    "Stopped; nothing was saved.".to_owned()
                }
                Err(error) => format!("Did not complete: {error}"),
                Ok(done) => done.report,
            };
            ui.set_toast(report.lines().last().unwrap_or_default().into());
            if !entry::after_operation(ui, state, succeeded, terminated) {
                // The whole report: every photo's notices, the memory checks, other sets found.
                if let Some(title) = completed.then(|| report_title(actions::operation(ui))) {
                    ui.invoke_show_report(title.into(), report.into());
                }
                refresh(ui, state, false);
            }
        }
        tasks::Event::Picked(PICK_ADDITIONAL, _, choice) => {
            if !std::mem::take(&mut state.picking_additional)
                || ui.get_busy()
                || actions::operation(ui) != 5
            {
                return;
            }
            match choice {
                Ok(paths) => {
                    let Some(path) = paths.first().map(PathBuf::from) else {
                        return;
                    };
                    if !imports::jpeg(&path) || !path.is_file() {
                        ui.invoke_show_operation_error(
                            "Choose a JPEG file for the new photo.".into(),
                        );
                        return;
                    }
                    ui.set_additional_name(files::label(&path).into());
                    state.additional = Some(path);
                    refresh(ui, state, true);
                }
                Err(error) => ui.invoke_show_operation_error(error.into()),
            }
        }
        tasks::Event::Picked(role, _, Err(error)) => {
            if matches!(role, PICK_OUTPUT | 8) {
                state.leave_after_save = None;
                state.pending_output = None;
            }
            ui.invoke_show_operation_error(error.clone().into());
            ui.set_toast(error.into());
        }
        tasks::Event::Picked(PICK_PHOTOS, _, Ok(paths)) => {
            if state.fields.is_none() {
                return;
            }
            for path in paths {
                ask_load(state, PathBuf::from(path));
            }
        }
        tasks::Event::Picked(8, _, Ok(paths)) => {
            if let Some(path) = paths.into_iter().next() {
                if actions::accept_output(ui, state).is_ok() {
                    let path = PathBuf::from(path);
                    ui.set_output_label(format!("Output: {}", path.display()).into());
                    state.output_is_file = state.photos.len() == 1;
                    state.output = Some((actions::operation(ui), path));
                } else {
                    ui.set_toast("Settings changed; choose the output again.".into());
                }
            } else {
                state.pending_output = None;
            }
        }
        tasks::Event::Picked(PICK_OUTPUT, _, Ok(paths)) => {
            if let Some(output) = paths.into_iter().next() {
                let result = actions::accept_output(ui, state)
                    .and_then(|()| start_job(ui, state, PathBuf::from(output)));
                if let Err(error) = result {
                    state.leave_after_save = None;
                    ui.invoke_show_operation_error(error.clone().into());
                    ui.set_toast(error.into());
                }
            } else {
                state.leave_after_save = None;
                state.pending_output = None;
            }
        }
        tasks::Event::Picked(role @ (2 | 3), _, Ok(paths)) => {
            if state.fields.is_some()
                && !ui.get_busy()
                && let Some(path) = paths.first()
            {
                assign_payload(ui, state, role, PathBuf::from(path));
            }
        }
        tasks::Event::Picked(..) => {}
    }
}

/// The report dialog's title after a job of `operation`.
fn report_title(operation: u8) -> &'static str {
    match operation {
        2 => "Hide report",
        3 | 4 => "Recovery report",
        _ => "Verified set member",
    }
}

/// The full self-test's reply fills its dialog; it saves nothing, but a pending leave goes on.
fn finish_self_test(
    ui: &Main,
    state: &mut State,
    started: std::time::Instant,
    result: Result<tasks::Completion, String>,
) {
    state.cancellation = None;
    ui.set_busy(false);
    let terminated = result
        .as_ref()
        .err()
        .is_none_or(|error| error != crate::jobs::WORKER_END_ERROR);
    match self_test::finish(ui, state, started, result.map(|done| done.report)) {
        Some(true) => state.self_test = "full test passed".into(),
        Some(false) => {
            // As after a failed startup self-test: no secret field and no job for this run.
            state.self_test = "full test failed".into();
            state.worker_ready = false;
            state.requests = None;
            entry::clear(ui, state);
            state.protection = Some(
                "The full self-test failed. Writing and reading stay closed for this run; the self-test report lists the failed checks."
                    .into(),
            );
            show_protection(ui, state);
        }
        None => {}
    }
    if !entry::after_operation(ui, state, false, terminated) {
        refresh(ui, state, false);
    }
}

fn assign_payload(ui: &Main, state: &mut State, role: i32, path: PathBuf) {
    match files::payload_size(&path) {
        Ok(bytes) => {
            ui.set_active_record(if role == 2 { 0 } else { 1 });
            let label = format!("{} · {}", files::label(&path), photos::bytes_text(bytes));
            if role == 2 {
                state.payload = Some(path);
                ui.set_payload_label(label.into());
            } else {
                state.decoy_file = Some(path);
                ui.set_decoy_label(label.into());
            }
            refresh(ui, state, true);
        }
        Err(error) => ui.set_toast(error.into()),
    }
}

/// The shortcuts dialog's rows, from the feature list; inside Medley, Ctrl+F5 goes back to it.
fn show_keys(ui: &Main, hosted: bool) {
    let rows: Vec<KeyRow> = crate::features::key_rows(hosted, ui.get_apple())
        .into_iter()
        .map(|(keys, what)| KeyRow {
            keys: keys.into(),
            what: what.into(),
        })
        .collect();
    ui.set_key_rows(ModelRc::new(VecModel::from(rows)));
}
