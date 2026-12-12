//! The protected session: admission checks run before any secret field exists, and leaving the
//! session wipes every input, after a prompt when something is unsaved.
use super::*;
pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, closing) = (ui.as_weak(), state.clone());
    ui.on_close_session(move || {
        if let Some(ui) = weak.upgrade() {
            request_leave(&ui, &mut closing.borrow_mut(), Target::Session);
        }
    });
    let (weak, choosing) = (ui.as_weak(), state.clone());
    ui.on_leave_choice(move |choice| {
        let Some(ui) = weak.upgrade() else { return };
        let mut state = choosing.borrow_mut();
        let Some(target) = state.leave_prompt.take() else {
            return;
        };
        match choice {
            1 => discard(&ui, &mut state, target),
            2 if !ui.get_busy() => {
                state.leave_after_save = Some(target);
                drop(state);
                ui.invoke_save();
            }
            _ => {}
        }
    });
    let (weak, clearing) = (ui.as_weak(), state.clone());
    ui.on_clear_session(move || {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_busy() || ui.get_memory_preparing() {
            return;
        }
        let mut state = clearing.borrow_mut();
        clear(&ui, &mut state);
        open(&ui, &mut state);
    });
}

/// Runs admission with the memory the default work factor needs.
pub(super) fn open(ui: &Main, state: &mut State) {
    if ui.get_memory_preparing() {
        return;
    }
    enter(
        ui,
        state,
        crate::security::check_locked_memory(stego_core::WorkFactor::default().memory_kib()),
    );
}

/// Admission runs before allocating or opening private input fields.
pub(super) fn enter(ui: &Main, state: &mut State, memory_check: Result<(), String>) {
    if state.fields.is_some() {
        return;
    }
    if !state.worker_ready || state.protection.is_some() {
        ui.set_toast("Protected operation unavailable; startup checks have not passed.".into());
        return;
    }
    if let Err(error) = memory_check {
        ui.set_memory_limits(crate::security::memory::limits_text().into());
        if !ui.get_memory_preparing() {
            ui.set_memory_result(error.into());
        }
        ui.invoke_show_memory_preparation();
        return;
    }
    // Taken before any field exists: no hibernation image while the session holds secrets.
    #[cfg(any(target_os = "macos", windows))]
    let awake = match secret_protection_core::KeepAwake::new("StegoCode has a session open") {
        Ok(hold) => hold,
        Err(error) => {
            let error = format!("Cannot keep the system awake while secrets are open: {error}");
            ui.set_toast(error.into());
            return;
        }
    };
    match Fields::new() {
        Ok(fields) => {
            state.fields = Some(fields);
            #[cfg(any(target_os = "macos", windows))]
            {
                state.awake = Some(awake);
            }
            ui.set_toast("Add carrier photos to begin".into());
            show_protection(ui, state);
            load_arguments(ui, state);
        }
        Err(error) => ui.set_toast(error.into()),
    }
}

pub(super) fn clear(ui: &Main, state: &mut State) {
    ui.set_active_record(-1);
    ui.invoke_hide_operation_error();
    ui.invoke_hide_report();
    state.fit_report = None;
    ui.invoke_hide_memory_preparation();
    ui.invoke_hide_leave_prompt();
    state.saved_generation = None;
    state.running_generation = None;
    state.leave_prompt = None;
    state.leave_after_save = None;
    state.leave_after_stop = None;
    ui.invoke_close_generator();
    passwords::hide_passwords(ui, state);
    state.fields = None;
    #[cfg(any(target_os = "macos", windows))]
    {
        state.awake = None;
    }
    state.load_epoch = state.load_epoch.wrapping_add(1);
    ui.set_session_epoch(ui.get_session_epoch().wrapping_add(1));
    state.additional = None;
    state.picking_additional = false;
    ui.set_additional_name("".into());
    ui.set_recovery_action(0);
    ui.set_part_number(1);
    ui.set_read_behind(false);
    state.photos.clear();
    state.pending.clear();
    state.arguments.clear();
    state.payload = None;
    state.decoy_file = None;
    state.answer = None;
    state.asked = None;
    state.pending_output = None;
    state.output = None;
    state.capacity = None;
    state.fit_report = None;
    ui.set_single_record(false);
    state.outer_capacity = None;
    ui.set_capacity_note("".into());
    ui.set_output_label("Save to…".into());
    presentation::show_capacity(ui, state);
    state.fit_due = None;
    state.fit_generation += 1;
    state
        .fit_clock
        .store(state.fit_generation, std::sync::atomic::Ordering::Relaxed);
    ui.set_pw_dots("".into());
    ui.set_decoy_pw_dots("".into());
    ui.set_message_text("".into());
    ui.set_decoy_text("".into());
    ui.set_spread(1);
    ui.set_threshold(2);
    ui.set_generated_lines(ModelRc::new(VecModel::default()));
    ui.set_payload_label("Choose a file".into());
    ui.set_decoy_label("Choose a decoy file".into());
    ui.set_preview_caption("".into());
    ui.set_selected(-1);
    ui.set_photo_cells(ModelRc::new(VecModel::default()));
    ui.set_photo_notices(ModelRc::new(VecModel::default()));
    ui.set_toast("".into());
    show_rows(ui, state);
    show_protection(ui, state);
}

/// Where leaving goes: a fresh session after admission (inside a host, back to the host), or
/// closing the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Session,
    Application,
}

pub(super) fn unsaved(ui: &Main, state: &State) -> bool {
    // A successful job covers only its active inputs. Hidden drafts still need a choice.
    if let Some(fields) = &state.fields {
        let writing = ui.get_tab() == 0;
        let paired = writing && ui.get_has_decoy();
        let two_passwords = if writing {
            paired
        } else {
            ui.get_read_behind()
        };
        if (fields.len(TEXT) > 0 && (!writing || ui.get_kind() != 0))
            || (fields.len(DECOY_TEXT) > 0 && (!paired || ui.get_decoy_kind() != 0))
            || (fields.len(DECOY_PASSWORD) > 0 && !two_passwords)
        {
            return true;
        }
    }
    let populated = !state.photos.is_empty()
        || state.additional.is_some()
        || state.payload.is_some()
        || state.decoy_file.is_some()
        || state.fields.as_ref().is_some_and(|f| {
            [PASSWORD, TEXT, DECOY_PASSWORD, DECOY_TEXT]
                .into_iter()
                .any(|i| f.len(i) > 0)
        });
    !state.pending.is_empty() || populated && state.saved_generation != Some(state.fit_generation)
}
pub(super) fn request_leave(ui: &Main, state: &mut State, target: Target) {
    if state.leave_prompt.is_some() || ui.get_memory_preparing() {
        return;
    }
    if ui.get_busy() || unsaved(ui, state) {
        state.leave_prompt = Some(target);
        ui.invoke_close_generator();
        ui.invoke_show_leave_prompt();
    } else {
        finish(ui, state, target);
    }
}
fn finish(ui: &Main, state: &mut State, target: Target) {
    clear(ui, state);
    match target {
        Target::Session if ui.get_hosted() => {
            ui.invoke_resume_viewer();
            // A viewer that could not reopen leaves this window up: it gets a fresh session,
            // and the reason stays on screen.
            if ui.window().is_visible() {
                let reason = ui.get_toast();
                open(ui, state);
                ui.set_toast(reason);
            }
        }
        Target::Session => open(ui, state),
        Target::Application => {
            if let Err(error) = ui.hide() {
                ui.set_toast(format!("Could not close window: {error}").into());
            }
        }
    }
}
fn discard(ui: &Main, state: &mut State, target: Target) {
    if ui.get_busy() {
        state.leave_after_stop = Some(target);
        let stopping = state.cancellation.as_ref().is_some_and(|c| c.request());
        ui.set_toast(
            if stopping {
                "Stopping before leaving…"
            } else {
                "Waiting for output publication before leaving…"
            }
            .into(),
        );
    } else {
        finish(ui, state, target);
    }
}
pub(super) fn after_operation(
    ui: &Main,
    state: &mut State,
    succeeded: bool,
    terminated: bool,
) -> bool {
    let discard = state.leave_after_stop.take();
    let save = state.leave_after_save.take();
    if !terminated {
        return false;
    }
    let target = discard.or(save.filter(|_| {
        succeeded
            && state.pending.is_empty()
            && state.saved_generation == Some(state.fit_generation)
    }));
    if let Some(target) = target {
        finish(ui, state, target);
        true
    } else {
        false
    }
}
