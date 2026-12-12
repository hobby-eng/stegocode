//! The full self-test from the Tools menu: the core's known answers and a whole job on its sample
//! photo, run in a fresh worker like any operation, with every check listed in a dialog.

use super::*;
use std::time::Instant;

/// Every check of a report: whether it passed and its name. The worker writes one per line.
pub(super) fn checks(report: &str) -> Vec<(bool, String)> {
    report
        .lines()
        .filter_map(|line| {
            line.strip_prefix("Pass · ")
                .map(|name| (true, name.trim().to_owned()))
                .or_else(|| {
                    line.strip_prefix("Fail · ")
                        .map(|name| (false, name.trim().to_owned()))
                })
        })
        .collect()
}

/// The dialog's line under the title: the total and the time.
pub(super) fn summary(checks: &[(bool, String)], seconds: u64) -> String {
    let passed = checks.iter().filter(|(ok, _)| *ok).count();
    format!(
        "{passed} of {} checks passed in {seconds} s. Published known answers for every algorithm, then a whole hide-and-read job on the built-in sample photo.",
        checks.len()
    )
}

/// The text Copy report puts on the clipboard: public check names and outcomes only.
pub(super) fn report_text(checks: &[(bool, String)], summary: &str) -> String {
    let mut text = String::from("StegoCode full self-test\n");
    for (passed, name) in checks {
        text.push_str(if *passed { "✓ " } else { "✗ " });
        text.push_str(name);
        text.push('\n');
    }
    text.push_str(summary);
    text.push('\n');
    text
}

/// Starts the test in a fresh worker and opens the dialog.
pub(super) fn start(ui: &Main, state: &mut State) {
    ui.invoke_show_self_test();
    let result = (|| -> Result<(), String> {
        if !state.worker_ready || state.requests.is_none() {
            return Err("The core's worker is not ready yet.".into());
        }
        if ui.get_busy() {
            return Err("Wait until the running operation ends.".into());
        }
        crate::security::check_locked_memory(stego_core::WorkFactor::default().memory_kib())?;
        let empty =
            || secret_protection_core::Secret::try_with_capacity(0).map_err(|e| e.to_string());
        let request = tasks::Request {
            job: Job {
                operation: 7,
                ..Job::default()
            },
            sources: files::Sources::default(),
            secrets: [empty()?, empty()?, empty()?, empty()?],
            cancellation: Arc::new(tasks::Cancellation::default()),
        };
        let cancellation = Arc::clone(&request.cancellation);
        state
            .requests
            .as_ref()
            .ok_or_else(|| "The job thread closed.".to_owned())?
            .send(request)
            .map_err(|_| "The job thread closed.".to_owned())?;
        state.cancellation = Some(cancellation);
        Ok(())
    })();
    match result {
        Ok(()) => {
            state.running = Some(Running::SelfTest(Instant::now()));
            state.progress.start();
            state.progress.refresh(ui);
            ui.set_busy(true);
            ui.set_self_test_running(true);
            ui.set_self_test_rows(ModelRc::new(VecModel::<CheckRow>::default()));
            ui.set_self_test_summary(
                "Running the full self-test in a fresh worker. It checks every algorithm against published answers, then hides and reads on a sample photo; this takes about a minute.".into(),
            );
            ui.set_toast("Full self-test running in the core's isolated worker…".into());
        }
        Err(error) => {
            ui.set_self_test_running(false);
            ui.set_self_test_summary(format!("The self-test did not start: {error}").into());
        }
    }
}

/// Shows the result: each check, or why no check ran. Whether every check passed; none when no
/// check ran.
pub(super) fn finish(
    ui: &Main,
    state: &mut State,
    started: Instant,
    result: Result<String, String>,
) -> Option<bool> {
    let seconds = started.elapsed().as_secs();
    let text = match &result {
        Ok(report) | Err(report) => report.as_str(),
    };
    let found = checks(text);
    let summary = if found.is_empty() {
        format!(
            "The self-test did not complete: {}",
            text.lines().next().unwrap_or("no reply")
        )
    } else {
        summary(&found, seconds)
    };
    let rows: Vec<CheckRow> = found
        .iter()
        .map(|(passed, name)| CheckRow {
            name: name.clone().into(),
            passed: *passed,
        })
        .collect();
    ui.set_self_test_rows(ModelRc::new(VecModel::from(rows)));
    ui.set_self_test_running(false);
    ui.set_self_test_summary(summary.clone().into());
    ui.set_toast(
        format!(
            "Full self-test: {}",
            summary.split(". ").next().unwrap_or("")
        )
        .into(),
    );
    state.self_test_report = report_text(&found, &summary);
    (!found.is_empty()).then(|| found.iter().all(|(passed, _)| *passed))
}

pub(super) fn wire(ui: &Main, state: &Rc<RefCell<State>>) {
    let (weak, starting) = (ui.as_weak(), Rc::clone(state));
    ui.on_run_full_self_test(move || {
        if let Some(ui) = weak.upgrade() {
            start(&ui, &mut starting.borrow_mut());
        }
    });
    let (weak, copying) = (ui.as_weak(), Rc::clone(state));
    ui.on_copy_self_test_report(move || {
        let Some(ui) = weak.upgrade() else { return };
        let report = copying.borrow().self_test_report.clone();
        if report.is_empty() {
            return;
        }
        match clipboard::write(&report) {
            Ok(()) => ui.set_toast("Self-test report copied.".into()),
            Err(error) => ui.set_toast(error.into()),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_lists_each_check_with_its_mark_the_total_and_the_time() {
        let report = "Pass · SHA-256: FIPS 180-2 B.1\nFail · Argon2id: RFC 9106 5.3\nnot a check\n";
        let found = checks(report);
        assert_eq!(
            found,
            [
                (true, "SHA-256: FIPS 180-2 B.1".to_owned()),
                (false, "Argon2id: RFC 9106 5.3".to_owned())
            ]
        );
        let line = summary(&found, 38);
        assert!(line.starts_with("1 of 2 checks passed in 38 s."));
        let text = report_text(&found, &line);
        assert!(text.contains("✓ SHA-256: FIPS 180-2 B.1\n"));
        assert!(text.contains("✗ Argon2id: RFC 9106 5.3\n"));
        assert!(text.ends_with(&format!("{line}\n")));
    }
}
