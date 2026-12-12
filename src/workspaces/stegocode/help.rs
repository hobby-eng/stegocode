//! The words behind each help marker, and the settings guide they link to. The guide opens from a
//! fixed table of headings, with the system's own viewer (`files::viewer`).

use super::*;
use std::path::Path;
use stego_core::{Tuning, WorkFactor};

/// One marker's explanation: its title, a few plain lines and the guide heading it links to.
pub(super) struct Topic {
    pub key: &'static str,
    pub title: &'static str,
    pub heading: &'static str,
    pub body: String,
}

/// The guide, where a release or this repository keeps it.
const GUIDE: &str = "docs/SETTINGS.md";
/// The guide in an installed documentation folder, one folder up from the program.
const INSTALLED_GUIDE: &str = "share/doc/stegocode/SETTINGS.md";
/// The key the Help menu and F1 use for the guide as a whole.
const GUIDE_TOP: &str = "guide";

fn range(key: &str) -> String {
    Tuning::KEYS
        .iter()
        .find(|info| info.key == key)
        .map_or_else(String::new, |info| {
            format!(
                "Default {}; range {} to {}.",
                info.neutral, info.lowest, info.highest
            )
        })
}

fn topic(key: &'static str, title: &'static str, heading: &'static str, body: String) -> Topic {
    Topic {
        key,
        title,
        heading,
        body,
    }
}

/// Every marker of the window, its dialogs included.
pub(super) fn topics() -> Vec<Topic> {
    let mut all = writing_topics();
    all.extend(tuning_topics());
    all.extend(execution_topics());
    all
}

fn writing_topics() -> Vec<Topic> {
    vec![
        topic(
            "record-mode",
            "Record mode",
            "Record mode",
            "How the secret is stored. Standard gives the most room under one password. The three decoy modes add a decoy message with its own password; the secret behind it is smaller. StegoCode starts with With decoy; the core's default is Standard.".into(),
        ),
        topic(
            "distribution",
            "Distribution",
            "Distribution",
            format!("All photos: every photo is needed to read. Any k of n: any k photos are enough, for 2 to {} photos; only such a set can get another photo later. Default: all photos.", stego_core::THRESHOLD_MAX),
        ),
        topic(
            "cost-model",
            "Cost model",
            "Cost model",
            "Decides where changes are least visible. Default and recommended for now: J-UNIWARD. J-MiPOD and J-CRFW are alternatives. UERD is outdated, easier to detect and not recommended.".into(),
        ),
        topic(
            "site-rule",
            "Site rule",
            "Site rule",
            "Which coefficients may change. StegoCode starts with grow1, the only rule With decoy uses; the core's default is frozen1. Rules that change zeros need a photo with standard Huffman tables. Which rule hides best is not measured yet.".into(),
        ),
        topic(
            "payload-rate",
            "Payload rate α",
            "Payload rate",
            format!("Record bits per non-zero AC coefficient. With decoy pads the decoy record to this size; the secret takes about 5 % of its bits. More gives more room but makes the photo easier to detect. Default {}; up to 0.05 is recommended, above 0.1 is riskier, above 0.2 is not recommended. Range {}–{}.", settings::rate_text(Rate::RECOMMENDED), settings::rate_text(Rate::MIN), settings::rate_text(Rate::MAX)),
        ),
        topic(
            "sigma",
            "J-UNIWARD σ exponent E",
            "J-UNIWARD sigma exponent",
            format!("Replaces J-UNIWARD's constant σ with 2^E; other cost models ignore it. {} Keep -6, the published value, unless you follow a measurement.", range("sigma")),
        ),
    ]
}

fn tuning_topics() -> Vec<Topic> {
    let keep = "Keep the default unless you follow a measurement; a reader needs none of it.";
    vec![
        topic(
            "mul0",
            "Zero transitions · mul0",
            "Zero transitions (mul0)",
            format!(
                "How many times dearer a change that makes or removes a zero is. {} {keep}",
                range("mul0")
            ),
        ),
        topic(
            "mul12",
            "Magnitude 1 → 2 · mul12",
            "Magnitude 1 to 2 (mul12)",
            format!(
                "How many times dearer a change from one to two is. {} {keep}",
                range("mul12")
            ),
        ),
        topic(
            "mul21",
            "Magnitude 2 → 1 · mul21",
            "Magnitude 2 to 1 (mul21)",
            format!(
                "How many times dearer a change from two to one is. {} {keep}",
                range("mul21")
            ),
        ),
        topic(
            "comp",
            "Block penalty · comp",
            "Block penalty (comp)",
            format!(
                "Makes it dearer to leave a magnitude class that a block holds little of. {} {keep}",
                range("comp")
            ),
        ),
        topic(
            "loop",
            "Balancing rounds · loop",
            "Balancing rounds (loop)",
            format!(
                "Rounds that keep the count of every magnitude at every frequency; they take more memory and time. {} {keep}",
                range("loop")
            ),
        ),
    ]
}

fn execution_topics() -> Vec<Topic> {
    vec![
        topic(
            "locked-memory",
            "Locked memory",
            "Locked memory",
            "StegoCode keeps secrets and the key stretch's memory locked in RAM, which needs a locked-memory limit of their size. Preparing memory raises the limit for one run, with your system password. Continuing without locked memory asks no password and keeps every other protection; the guide says what it loses and how to raise the limit once for good.".into(),
        ),
        topic(
            "length-policy",
            "JPEG length policy",
            "JPEG length policy",
            "Whether a written photo keeps the original's exact file size. Default auto: the size is kept where the photo needs it. strict and plain refuse more photos; free is for measurements.".into(),
        ),
        topic(
            "worker-threads",
            "Worker threads",
            "Worker threads",
            format!("Threads a job may use. Auto takes the processor's cores, capped by free memory and by {}. The written files are the same for any value; more threads finish sooner and use a little more memory.", settings::MAX_THREADS),
        ),
        topic(
            "cipher",
            "Cipher",
            "Cipher",
            "XChaCha20-Poly1305, fixed by the record format; the key comes from the password through Argon2id. Shown for reference; it cannot be changed.".into(),
        ),
        topic(
            "pim",
            "PIM",
            "PIM",
            format!("Multiplies the Argon2id passes: 3 × (PIM + 1). Default 0; range 0–{}. Higher values slow every guess and every honest read alike. Reading needs the same PIM; it is not stored in the photo.", WorkFactor::MAX_PIM),
        ),
        topic(
            "memory-level",
            "Memory level",
            "Memory level",
            format!("Argon2id memory, from 128 MiB at level 0 to 3 TiB at level {}. Default 0. A higher level makes guessing dearer but needs that memory to read. Reading needs the same level.", WorkFactor::MAX_MEMORY_LEVEL),
        ),
        topic(
            "profile",
            "Profile",
            "Profile",
            "Every writing setting as one line, such as decoy/grow1/juniward. Copy puts it on the clipboard; Paste sets every control from a copied line. It holds no passwords or work factors.".into(),
        ),
    ]
}

/// A heading's anchor as Markdown viewers make it: lower case, words joined by hyphens.
pub(super) fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn entry(key: &str) -> HelpEntry {
    topics()
        .into_iter()
        .find(|topic| topic.key == key)
        .map_or_else(HelpEntry::default, |topic| HelpEntry {
            title: topic.title.into(),
            body: topic.body.into(),
            link: format!("Settings guide: {}", topic.heading.to_lowercase()).into(),
        })
}

/// Where the guide may lie for the program at `program`: in a `docs` folder beside it or one
/// folder up, or in the installed documentation folder. Only a debug build also looks in the
/// tree it was built from, so a release carries no path of the build machine.
fn guide_places(program: &Path) -> Vec<PathBuf> {
    let mut places = Vec::new();
    if let Some(folder) = program.parent() {
        places.push(folder.join(GUIDE));
        if let Some(parent) = folder.parent() {
            places.push(parent.join(GUIDE));
            places.push(parent.join(INSTALLED_GUIDE));
        }
    }
    #[cfg(debug_assertions)]
    places.push(Path::new(env!("CARGO_MANIFEST_DIR")).join(GUIDE));
    places
}

fn guide_path() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    guide_places(&program)
        .into_iter()
        .find(|path| path.is_file())
}

/// Opens the guide at a topic's heading with the desktop's own viewer; the key `guide` opens
/// it at the top.
fn open_guide(ui: &Main, key: &str) {
    let heading = if key == GUIDE_TOP {
        None
    } else {
        let Some(topic) = topics().into_iter().find(|topic| topic.key == key) else {
            return;
        };
        Some(anchor(topic.heading))
    };
    let Some(path) = guide_path() else {
        ui.set_toast(
            "The settings guide is not installed: StegoCode looks for docs/SETTINGS.md beside the program."
                .into(),
        );
        return;
    };
    in_background(
        ui,
        move || crate::files::viewer::open_document(&path, heading.as_deref()),
        "The settings guide could not be opened.",
    );
}

/// Runs `open` on a thread of its own, as the system's viewer may take a while to answer, and
/// shows `failure` when it did not open.
fn in_background(ui: &Main, open: impl FnOnce() -> bool + Send + 'static, failure: &'static str) {
    let weak = ui.as_weak();
    let spawned = std::thread::Builder::new()
        .name("stegocode-guide".into())
        .spawn(move || {
            if !open() {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_toast(failure.into());
                    }
                });
            }
        });
    if spawned.is_err() {
        ui.set_toast(failure.into());
    }
}

/// The project's form for a new issue and its releases page: fixed addresses, which carry nothing
/// of the session.
const NEW_ISSUE: &str = "https://github.com/hobby-eng/stegocode/issues/new";
const RELEASES: &str = "https://github.com/hobby-eng/stegocode/releases";

/// The Help menu's two pages on the project's site. StegoCode itself makes no network request:
/// a tool that called home would show that it is used. The browser opens each page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    BugReport,
    Updates,
}

impl Link {
    /// The window's number of each page.
    fn of(kind: i32) -> Option<Self> {
        match kind {
            0 => Some(Self::BugReport),
            1 => Some(Self::Updates),
            _ => None,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::BugReport => "Report a bug",
            Self::Updates => "Check for updates",
        }
    }

    /// The address the browser opens; a report starts with the version, system and processor.
    fn url(self) -> String {
        match self {
            Self::BugReport => format!(
                "{NEW_ISSUE}?body={}",
                crate::files::viewer::percent_encoded(facts().as_bytes(), b"")
            ),
            Self::Updates => RELEASES.to_owned(),
        }
    }

    /// What the dialog says before the browser opens.
    fn text(self) -> String {
        match self {
            Self::BugReport => format!(
                "Opens a new issue on GitHub in your browser. The address below starts the report \
                 with these facts alone, which you can change there: {}. Nothing of this session \
                 goes with it: no photos, file names, passwords or settings.",
                facts()
            ),
            Self::Updates => format!(
                "This is StegoCode {}. StegoCode makes no network request itself, as a tool that \
                 called home would show that it is used: the releases page opens in your \
                 browser, to compare.",
                env!("CARGO_PKG_VERSION")
            ),
        }
    }
}

/// The facts a new bug report starts with: the version, the system and the processor.
fn facts() -> String {
    format!(
        "StegoCode {} on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

pub(super) fn wire(ui: &Main) {
    ui.global::<Help>().on_entry(|key| entry(key.as_str()));
    let weak = ui.as_weak();
    ui.global::<Help>().on_open_guide(move |key| {
        if let Some(ui) = weak.upgrade() {
            open_guide(&ui, &key);
        }
    });
    let weak = ui.as_weak();
    ui.on_show_link(move |kind| {
        if let (Some(ui), Some(link)) = (weak.upgrade(), Link::of(kind)) {
            ui.set_link_kind(kind);
            ui.set_link_title(link.title().into());
            ui.set_link_text(link.text().into());
            ui.set_link_address(link.url().into());
            ui.invoke_show_link_dialog();
        }
    });
    let weak = ui.as_weak();
    ui.on_open_link(move |kind| {
        if let (Some(ui), Some(link)) = (weak.upgrade(), Link::of(kind)) {
            let url = link.url();
            in_background(
                &ui,
                move || crate::files::viewer::open_link(&url),
                "The browser could not be opened.",
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUIDE_TEXT: &str = include_str!("../../../docs/SETTINGS.md");

    #[test]
    fn every_marker_links_to_a_heading_of_the_settings_guide() {
        let headings: Vec<&str> = GUIDE_TEXT
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .collect();
        let all = topics();
        for topic in &all {
            assert!(headings.contains(&topic.heading), "{}", topic.heading);
            let lines = topic.body.matches(". ").count() + 1;
            assert!((2..=5).contains(&lines), "{}: {lines} sentences", topic.key);
            assert!(!topic.body.contains('!'));
        }
        let mut keys: Vec<_> = all.iter().map(|topic| topic.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), all.len(), "a topic is listed twice");
        for key in ["mul0", "mul12", "mul21", "comp", "loop", "sigma"] {
            assert!(keys.contains(&key), "{key} has no marker");
        }
        assert_eq!(anchor("Magnitude 1 to 2 (mul12)"), "magnitude-1-to-2-mul12");
        assert_eq!(
            anchor("J-UNIWARD sigma exponent"),
            "j-uniward-sigma-exponent"
        );
    }

    #[test]
    fn the_guide_is_looked_for_beside_the_program_and_one_folder_up() {
        let places = guide_places(Path::new("/opt/stegocode/bin/StegoCode"));
        assert_eq!(
            places[..3],
            [
                PathBuf::from("/opt/stegocode/bin/docs/SETTINGS.md"),
                PathBuf::from("/opt/stegocode/docs/SETTINGS.md"),
                PathBuf::from("/opt/stegocode/share/doc/stegocode/SETTINGS.md"),
            ]
        );
        // The build tree is a debug build's last resort; a release never names it.
        assert_eq!(places.len(), if cfg!(debug_assertions) { 4 } else { 3 });
    }

    #[test]
    fn the_help_links_are_fixed_and_carry_only_the_version_and_system() {
        assert_eq!(
            Link::Updates.url(),
            "https://github.com/hobby-eng/stegocode/releases"
        );
        let report = format!(
            "https://github.com/hobby-eng/stegocode/issues/new?body=StegoCode%20{}%20on%20{}%20{}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        assert_eq!(Link::BugReport.url(), report);
        // The dialog shows what the address sends, and the version for the updates page.
        assert!(Link::BugReport.text().contains(&facts()));
        assert!(Link::Updates.text().contains(env!("CARGO_PKG_VERSION")));
        assert_eq!(Link::of(0), Some(Link::BugReport));
        assert_eq!(Link::of(1), Some(Link::Updates));
        assert_eq!(Link::of(2), None);
    }

    #[test]
    fn the_rate_marker_gives_the_recommended_range() {
        let rate = topics()
            .into_iter()
            .find(|topic| topic.key == "payload-rate")
            .map(|topic| topic.body)
            .unwrap_or_default();
        assert!(rate.contains("Default 0.050"));
        assert!(rate.contains("up to 0.05 is recommended"));
        assert!(rate.contains("above 0.2 is not recommended"));
        assert!(rate.contains("0.001–1.000"));
    }
}
