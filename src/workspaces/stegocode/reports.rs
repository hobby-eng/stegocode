//! Public carrier diagnostics and the current fit, without submitting passwords or payloads.
use super::*;
use secret_protection_core::Secret;

pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, current) = (ui.as_weak(), state.clone());
    ui.on_inspect_photo(move || {
        let Some(ui) = weak.upgrade() else { return };
        if let Err(error) = inspect(&ui, &mut current.borrow_mut()) {
            ui.invoke_show_operation_error(error.into());
        }
    });
    let (weak, current) = (ui.as_weak(), state.clone());
    ui.on_capacity_report(move || {
        let Some(ui) = weak.upgrade() else { return };
        let state = current.borrow();
        let report = state.fit_report.as_deref().unwrap_or(
            "Add photos and fill in the active messages. Wait for the capacity calculation to finish.",
        );
        ui.invoke_show_report("Capacity at the current settings".into(), report.into());
    });
}

pub(super) fn inspect(ui: &Main, state: &mut State) -> Result<(), String> {
    if ui.get_busy() || !state.worker_ready || ui.get_memory_preparing() || state.fields.is_none() {
        return Err("Wait for the protected workspace to be ready.".into());
    }
    let photo = usize::try_from(ui.get_selected())
        .ok()
        .and_then(|i| state.photos.get(i))
        .ok_or("Select a photo first.")?;
    let mut job = actions::job_of(ui, state, 0);
    job.threshold.clear();
    job.use_decoy = false;
    let empty = || Secret::try_with_capacity(0).map_err(|e| e.to_string());
    let cancellation = Arc::new(tasks::Cancellation::default());
    let request = tasks::Request {
        job,
        sources: files::Sources {
            covers: vec![photo.path.clone()],
            cover_hashes: vec![photo.hash],
            ..Default::default()
        },
        secrets: [empty()?, empty()?, empty()?, empty()?],
        cancellation: cancellation.clone(),
    };
    state
        .requests
        .as_ref()
        .ok_or("The job thread closed.")?
        .send(request)
        .map_err(|_| "The job thread closed.")?;
    state.cancellation = Some(cancellation);
    state.running = Some(Running::Inspection(files::label(&photo.path)));
    state.progress.start();
    state.progress.refresh(ui);
    ui.set_busy(true);
    ui.set_toast("Inspecting the selected photo…".into());
    Ok(())
}

pub(super) fn finish(
    ui: &Main,
    state: &mut State,
    label: String,
    result: Result<tasks::Completion, String>,
) {
    let stopped = state.cancellation.take().is_some_and(|c| c.requested());
    ui.set_busy(false);
    let terminated = result
        .as_ref()
        .err()
        .is_none_or(|e| e != crate::jobs::WORKER_END_ERROR);
    if entry::after_operation(ui, state, false, terminated) {
        return;
    }
    if stopped && terminated {
        ui.set_toast("Inspection stopped.".into());
        return;
    }
    match result {
        Ok(done) => {
            ui.set_toast("Photo inspection complete.".into());
            ui.invoke_show_report(
                "Photo inspection".into(),
                format!("{label}\n{}", done.report).into(),
            );
        }
        Err(error) => {
            ui.set_toast("Photo inspection failed.".into());
            ui.invoke_show_operation_error(error.into());
        }
    }
}
