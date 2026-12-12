//! Replace the current window only after protected startup has been confirmed.
use super::*;
enum Event {
    Ready,
    Finished(Result<(), String>),
}

pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) -> Timer {
    ui.set_memory_limits(crate::security::memory::limits_text().into());
    ui.set_unlocked_warning(unlocked_warning().into());
    let (weak, choosing) = (ui.as_weak(), state.clone());
    ui.on_continue_without_lock(move || {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_memory_preparing() || ui.get_busy() {
            return;
        }
        go_on_without_lock(&ui, &mut choosing.borrow_mut());
    });
    let (sent, received) = mpsc::channel();
    let (weak, preparing) = (ui.as_weak(), state.clone());
    ui.on_prepare_memory(move |mib| {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_memory_preparing() || ui.get_busy() { return; }
        if entry::unsaved(&ui, &preparing.borrow()) {
            ui.set_memory_result("Save or clear the current work before restarting with a new memory limit.".into());
            return;
        }
        let Ok(mib) = u64::try_from(mib) else { return };
        let sent = sent.clone();
        match std::thread::Builder::new().name("memory-launch".into()).spawn(move || {
            let ready = sent.clone();
            let result = crate::security::memory::launch(mib, move || { let _ = ready.send(Event::Ready); });
            let _ = sent.send(Event::Finished(result));
        }) {
            Ok(_) => {
                ui.set_memory_preparing(true);
                ui.set_memory_result("Authorizing and checking the protected window. This window closes only after StegoCode is ready.".into());
            }
            Err(_) => ui.set_memory_result("Cannot start memory preparation.".into()),
        }
    });
    let (weak, closing) = (ui.as_weak(), state.clone());
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        let Some(ui) = weak.upgrade() else { return };
        for event in received.try_iter() {
            match event {
                Event::Ready => {
                    ui.set_memory_preparing(false);
                    ui.invoke_hide_memory_preparation();
                    entry::request_leave(
                        &ui,
                        &mut closing.borrow_mut(),
                        entry::Target::Application,
                    );
                }
                Event::Finished(result) => {
                    ui.set_memory_preparing(false);
                    if let Err(error) = result {
                        ui.set_memory_result(error.into());
                    }
                }
            }
        }
    });
    timer
}

/// The person's choice for this run: from now on secrets need every guarantee but the lock, and
/// no password is asked. The window says so until it closes; the next start asks again.
pub(super) fn go_on_without_lock(ui: &Main, state: &mut State) {
    crate::security::go_on_without_lock();
    ui.invoke_hide_memory_preparation();
    show_protection(ui, state);
    if state.fields.is_none() {
        entry::enter(ui, state, Ok(()));
    }
    refresh(ui, state, false);
}

/// What going on without locked memory loses and what still holds, from the protections the
/// startup checks confirm on this system.
pub(super) fn unlocked_warning() -> String {
    let stretch = presentation::memory_label(stego_core::WorkFactor::default().memory_kib());
    let (still, lost) = if cfg!(target_os = "linux") {
        (
            "the no-swap scope, core dumps off, no reading by other programs, the startup trace \
             check, a fresh isolated worker for each job and wiping after use",
            "locking as a second barrier should swap ever be allowed, and secrets beyond the \
             limit lie in ordinary pages, not Linux's secret memory",
        )
    } else {
        (
            "every protection the startup checks confirmed, a fresh isolated worker for each job \
             and wiping after use",
            "locking, which keeps secrets out of swap",
        )
    };
    format!(
        "No password is asked. Secrets and the key stretch's memory ({stretch} at the default \
         level, more above it) then need not be locked in RAM; StegoCode still locks what the \
         current limit allows. Still on: {still}. Lost: {lost}. Hibernation saves locked memory \
         too, so it does not change. Higher memory levels can run. This lasts until StegoCode \
         closes."
    )
}
