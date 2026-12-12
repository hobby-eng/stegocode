//! Every function a person meets in StegoCode, in one place: its title as the window shows it,
//! where it is, its shortcut, what it does, the stego-core items it uses and where it works.
//! `cargo xtask features` writes docs/FEATURES.md and the core coverage table from this list and
//! checks that each titled control of the window has its entry; the shortcuts dialog reads it.
//! This file has no imports, so the xtask includes it as it is.
#![allow(
    dead_code,
    reason = "the program reads the shortcuts; the xtask that includes this file reads the rest"
)]

/// One function of the window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Feature {
    /// A stable name, never shown.
    pub(crate) id: &'static str,
    /// The title as the window shows it.
    pub(crate) title: &'static str,
    /// The part of the guide it belongs to.
    pub(crate) group: Group,
    /// Where it is: a menu path, a panel or a dialog.
    pub(crate) place: &'static str,
    /// The keys and the words the shortcuts dialog shows for them.
    pub(crate) keys: Option<(&'static str, &'static str)>,
    /// Whether it shows in Simple too or only in Advanced.
    pub(crate) view: View,
    /// Where it works.
    pub(crate) systems: Systems,
    /// Whether it belongs to the standalone window, to the window inside Medley, or to both.
    pub(crate) host: Host,
    /// Other titles the window shows for it, such as a button's other states.
    pub(crate) labels: &'static [&'static str],
    /// Its heading in docs/SETTINGS.md, or empty.
    pub(crate) guide: &'static str,
    /// The stego-core items it calls or shows.
    pub(crate) core: &'static [&'static str],
    /// What it does, in a few plain sentences.
    pub(crate) about: &'static str,
}

/// The parts of the guide, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Photos,
    Hide,
    Recover,
    Passwords,
    Settings,
    Tools,
    View,
    Help,
    Session,
    Keys,
}

impl Group {
    /// Every part, in the guide's order.
    pub(crate) const ALL: [Self; 10] = [
        Self::Photos,
        Self::Hide,
        Self::Recover,
        Self::Passwords,
        Self::Settings,
        Self::Tools,
        Self::View,
        Self::Help,
        Self::Session,
        Self::Keys,
    ];

    /// The part's heading in the guide.
    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Photos => "Photos",
            Self::Hide => "Hide",
            Self::Recover => "Recover",
            Self::Passwords => "Passwords",
            Self::Settings => "Stego settings",
            Self::Tools => "Tools",
            Self::View => "View",
            Self::Help => "Help",
            Self::Session => "Session",
            Self::Keys => "Keys in fields and dialogs",
        }
    }
}

/// Where in the two views a function shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    Both,
    Advanced,
}

/// The systems a function works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Systems {
    /// Linux, Windows and macOS.
    All,
    /// Wherever secret entry is open: Linux today.
    WithSecrets,
    /// Linux only.
    Linux,
}

impl Systems {
    /// Where it works, in words.
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::All => "Linux, Windows, macOS",
            Self::WithSecrets => "Linux; Windows and macOS once secret entry opens there",
            Self::Linux => "Linux",
        }
    }
}

/// The window a function belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    Both,
    Standalone,
    Hosted,
}

impl Feature {
    const fn new(
        id: &'static str,
        title: &'static str,
        group: Group,
        place: &'static str,
        about: &'static str,
    ) -> Self {
        Self {
            id,
            title,
            group,
            place,
            keys: None,
            view: View::Both,
            systems: Systems::WithSecrets,
            host: Host::Both,
            labels: &[],
            guide: "",
            core: &[],
            about,
        }
    }
    const fn keys(mut self, keys: &'static str, words: &'static str) -> Self {
        self.keys = Some((keys, words));
        self
    }
    const fn advanced(mut self) -> Self {
        self.view = View::Advanced;
        self
    }
    const fn everywhere(mut self) -> Self {
        self.systems = Systems::All;
        self
    }
    const fn linux(mut self) -> Self {
        self.systems = Systems::Linux;
        self
    }
    const fn host(mut self, host: Host) -> Self {
        self.host = host;
        self
    }
    const fn labels(mut self, labels: &'static [&'static str]) -> Self {
        self.labels = labels;
        self
    }
    const fn guide(mut self, heading: &'static str) -> Self {
        self.guide = heading;
        self
    }
    const fn core(mut self, items: &'static [&'static str]) -> Self {
        self.core = items;
        self
    }
}

/// The core items every writing setting reaches.
const SETTINGS: &[&str] = &[
    "Settings",
    "Mode",
    "CostModel",
    "SiteRule",
    "Length",
    "Rate",
];

/// The functions, by part.
pub(crate) const FEATURES: &[Feature] = &[
    // Photos.
    Feature::new("add-files", "Add files…", Group::Photos, "Carriers panel; File menu",
        "Adds carrier photos, or in Recover the photos of a set, through the system's file dialog. \
         Each photo is read, checked and shown with its room; the same photo added twice counts once.")
        .keys("Ctrl+O", "Add files")
        .labels(&["Carriers", "Input files"])
        .core(&["Cover", "Capacity", "memory_estimate", "CARRIERS_MAX"]),
    Feature::new("drop-files", "Drop files", Group::Photos, "Carriers panel, Secret File and Decoy File",
        "Photos dropped on the carrier list join it; a file dropped on a File tab becomes that \
         record's payload. Paths never reach a password field."),
    Feature::new("photo-details", "Photo details", Group::Photos, "Below the carrier list",
        "The selected photo's size, coding, quality, scans, restart interval, what follows the \
         image, camera memory and every notice the core gives for it, each with its own text.")
        .core(&["PhotoInfo", "AfterImage", "Notice", "RawReason", "Damage"]),
    Feature::new("remove-selected", "Remove selected", Group::Photos, "Below the carrier list",
        "Takes the selected photo off the list. The file stays where it is."),
    Feature::new("capacity", "Capacity", Group::Photos, "Below the carrier list, Hide tab",
        "Estimates the room for the secret and the decoy in the selected photos, with the used and \
         free bytes, from the core's own calculation for the payloads, mode and threshold. The \
         Units picker switches between bits, bytes, kB, MB, KiB and MiB.")
        .labels(&["Units"])
        .core(&["fit", "Fit", "Room"]),
    // Hide.
    Feature::new("hide-tab", "Hide", Group::Hide, "The Hide tab",
        "Writes the secret, and in a decoy mode the decoy, into the photos, each as text or one file."),
    Feature::new("payload", "Text or File", Group::Hide, "Secret and Decoy cards",
        "Each record takes text typed into a protected field or one file, whose name is stored \
         with it.")
        .labels(&["Secret", "Decoy", "Outer record"])
        .core(&["Content", "Kind", "FILE_NAME_MAX"]),
    Feature::new("one-record", "One record only", Group::Hide, "Secret card, Advanced or when set",
        "Writes just the main message in a mode that normally takes two; the second message stays \
         in the form for later.")
        .advanced(),
    Feature::new("save", "Save and verify", Group::Hide, "Bottom of the cards",
        "Runs the operation in a fresh isolated worker, reads every new photo back with each \
         password, and saves the result under a new name; Stop operation cancels at the next \
         checkpoint. A report lists each photo's changes and the memory checks.")
        .labels(&["Stop operation", "Save to…", "Choose output file…", "Choose output folder…"])
        .core(&["hide", "hide_monitored", "Secret", "HideResult", "HideReport", "FileReport",
            "RecordReport", "Layer", "Digest", "hex", "Locking", "Monitor", "Progress", "Step",
            "Random", "strict", "protect", "StegoError"]),
    // Recover.
    Feature::new("recover-tab", "Recover", Group::Recover, "The Recover tab",
        "Reads a record from the photos of a set and saves it as a new file: recovered text as \
         message.txt, a file under its stored name. Nothing existing is replaced.")
        .labels(&["Recover & verify", "Recovery"])
        .core(&["reveal", "reveal_monitored", "Reading", "Revealed", "ReadReport"]),
    Feature::new("read-behind", "Read behind an outer record", Group::Recover, "Recover tab",
        "Reads the secret behind a decoy, with both passwords and both work-factor pairs.")
        .core(&["reveal_behind", "reveal_behind_monitored"]),
    Feature::new("extend", "Add a photo to a set", Group::Recover, "Recover tab",
        "Writes one more part of a k-of-n set into a fresh photo, or a stand-in for a lost part \
         with Replace a numbered photo and its number. The secret does not change; a report gives \
         the number, the parts at hand and the highest issued.")
        .labels(&["Replace a numbered photo", "Add & verify", "Replace & verify",
            "Choose a new JPEG…", "Include the secret behind the decoy"])
        .core(&["extend", "extend_monitored", "Addition", "Place", "ExtendReport", "Membership",
            "SetError"]),
    // Passwords.
    Feature::new("password", "Password", Group::Passwords, "Secret and Decoy cards",
        "A protected field, masked unless revealed, checked against the core's rules before a job: \
         its length, its characters, and two equal passwords refused.")
        .labels(&["Password & parameters"])
        .core(&["Password", "PASSWORD_MIN", "PASSWORD_MAX", "Password::same_as"]),
    Feature::new("work-factors", "Password work factors", Group::Passwords, "Secret and Decoy cards",
        "The PIM, 0 to 1023, and the memory level, 0 to 29 (128 MiB to 3 TiB), of each password. \
         Reading needs the same two; the photo does not store them.")
        .labels(&["PIM", "Memory", "Secret PIM", "Decoy PIM", "Secret memory level",
            "Decoy memory level"])
        .guide("Memory level")
        .core(&["WorkFactor"]),
    Feature::new("generator", "Password generator", Group::Passwords, "Generate password… beside a password",
        "Makes a random password of EFF words or characters straight into the protected field, \
         with its strength in bits; Copy puts it on the clipboard.")
        .labels(&["Generate password…", "Generate and use", "Copy", "Clear", "Lowercase letters",
            "Uppercase letters", "Digits", "Special characters",
            "Exclude similar characters · O o 0 I l 1"]),
    // Settings.
    Feature::new("stego-settings", "Stego settings", Group::Settings, "Hide tab, beside the cards",
        "The record mode and distribution, and in Advanced the cost model, site rule, payload rate \
         and length policy, each with a help marker.")
        .everywhere()
        .core(SETTINGS),
    Feature::new("record-mode", "Record", Group::Settings, "Stego settings; settings dialog",
        "Standard, With decoy, Decoy with a secret inside or Nested.")
        .everywhere().guide("Record mode").labels(&["Record mode", "Record and distribution"]).core(&["Mode"]),
    Feature::new("distribution", "Distribution", Group::Settings, "Stego settings; settings dialog",
        "All photos, or any k of n photos with Required k.")
        .everywhere().guide("Distribution").core(&["THRESHOLD_MAX"]),
    Feature::new("cost-model", "Cost model", Group::Settings, "Stego settings, Advanced; settings dialog",
        "J-UNIWARD, J-MiPOD, J-CRFW or the outdated UERD.")
        .everywhere().advanced().guide("Cost model").labels(&["Embedding method"]).core(&["CostModel"]),
    Feature::new("site-rule", "Site rule", Group::Settings, "Stego settings, Advanced; settings dialog",
        "Which coefficients may change; With decoy always uses grow1.")
        .everywhere().advanced().guide("Site rule").core(&["SiteRule"]),
    Feature::new("payload-rate", "Payload rate α", Group::Settings, "Stego settings, Advanced; settings dialog",
        "A number from 0.001 to 1.000; a refused value keeps the rate in force and says why.")
        .everywhere().advanced().guide("Payload rate").labels(&["Payload rate"]).core(&["Rate"]),
    Feature::new("length-policy", "JPEG length policy", Group::Settings, "Stego settings, Advanced; settings dialog",
        "Whether a written photo keeps its exact file size.")
        .everywhere().advanced().guide("JPEG length policy").core(&["Length"]),
    Feature::new("all-settings", "All settings…", Group::Settings, "Stego settings",
        "Opens every writing setting in one dialog: mode and distribution, cost model, site rule, \
         rate, each cost-tuning key, the length policy, worker threads and both work-factor pairs. \
         Done keeps the changes; Cancel restores what was in force.")
        .everywhere()
        .labels(&["Done", "Cancel", "Container and execution", "Password work factors"])
        .core(&["Settings::PROFILES"]),
    Feature::new("cost-tuning", "Cost tuning", Group::Settings, "Settings dialog, Advanced",
        "Every tuning key of the cost models with its range: sigma, mul0, mul12, mul21, comp and \
         loop.")
        .everywhere().advanced().guide("J-UNIWARD sigma exponent")
        .labels(&["J-UNIWARD sigma exponent", "J-UNIWARD σ exponent E", "mul0", "mul12", "mul21",
            "comp", "loop", "Zero transitions · mul0", "Magnitude 1 → 2 · mul12",
            "Magnitude 2 → 1 · mul21", "Block penalty · comp", "Balancing rounds · loop", "Defaults"])
        .core(&["Tuning", "TuningKey"]),
    Feature::new("reset-tuning", "Reset tuning to defaults", Group::Settings, "Settings dialog",
        "Brings every tuning key back to its default.")
        .everywhere().advanced(),
    Feature::new("reset-all", "Reset all to defaults", Group::Settings, "Settings dialog",
        "Brings every writing setting and both work-factor pairs back to what a fresh start shows.")
        .everywhere(),
    Feature::new("cipher", "Cipher", Group::Settings, "Settings dialog",
        "XChaCha20-Poly1305, fixed by the record format; shown, not chosen.")
        .everywhere().guide("Cipher"),
    Feature::new("worker-threads", "Worker threads", Group::Settings, "Settings dialog, Advanced",
        "Auto, from the cores and free memory, or 1 to 64. Written files do not depend on it.")
        .everywhere().advanced().guide("Worker threads"),
    Feature::new("profile", "Profile", Group::Settings, "Settings dialog",
        "Every writing setting as one line of text. Copy puts it on the clipboard and Paste sets \
         every control from a copied line; Measured profile applies one of the profiles the core's \
         measurements test. It holds no passwords or work factors.")
        .everywhere().guide("Profile").labels(&["Paste", "Measured profile", "Profile text"]),
    // Tools.
    Feature::new("prepare-memory", "Prepare memory…", Group::Tools, "Tools menu; startup memory dialog",
        "Opens StegoCode again with a higher locked-memory limit for that run; the system asks for \
         a password only where StegoCode cannot raise the limit itself. Continue without locked \
         memory instead asks for none and keeps every other protection.")
        .linux()
        .guide("Locked memory")
        .labels(&["Prepare locked memory", "Continue to StegoCode", "Continue without locked memory",
            "Or continue without locked memory"]),
    Feature::new("inspect", "Inspect selected photo…", Group::Tools, "Tools menu",
        "Shows the selected photo's container report: format, coding, segments and notices.")
        .core(&["inspect", "Inspection", "Format", "Coding", "Segment"]),
    Feature::new("capacity-report", "Capacity report…", Group::Tools, "Tools menu, Hide tab",
        "How many bytes each message needs, the recommended and maximum estimates, and which photo \
         limits the set."),
    Feature::new("self-test", "Full self-test…", Group::Tools, "Tools menu",
        "Runs every check of the core in a fresh worker and lists each result with its time; Copy \
         report copies the list. The startup self-test runs at every start and opens the fields.")
        .labels(&["Full self-test", "Copy report", "Run again"])
        .core(&["full_self_test", "startup_self_test", "SelfTest", "Check"]),
    // View.
    Feature::new("simple", "Simple", Group::View, "View menu; header",
        "Shows the essential controls and notices.")
        .everywhere().keys("Ctrl+1", "Simple view"),
    Feature::new("advanced", "Advanced", Group::View, "View menu; header",
        "Adds the full settings, every notice and the passport.")
        .everywhere().keys("Ctrl+2", "Advanced view"),
    Feature::new("passport", "Passport", Group::View, "Bottom of the window, Advanced",
        "The method, the set, the key stretch, keys, cipher, check, self-test and protection, with \
         every notice of the selected photo.")
        .everywhere().advanced()
        .core(&["parameters", "Parameters", "KDF_LANES"]),
    Feature::new("appearance", "Graphite", Group::View, "View menu",
        "The window's look: Graphite, Light or Night.")
        .everywhere().labels(&["Light", "Night"]),
    Feature::new("menu", "Hide menu", Group::View, "View menu; header",
        "Hides or shows the menu bar.")
        .everywhere().keys("Ctrl+M", "Hide or show the menu").labels(&["Show menu"]),
    // Help.
    Feature::new("help-markers", "Help markers", Group::Help, "A round ? beside a setting",
        "A few lines on the setting, its recommended range and a link to its section of the \
         settings guide.")
        .everywhere(),
    Feature::new("guide", "Settings guide", Group::Help, "Help menu",
        "Opens docs/SETTINGS.md with the system's own viewer.")
        .everywhere().keys("F1", "Open the settings guide"),
    Feature::new("shortcuts", "Keyboard shortcuts", Group::Help, "Help menu",
        "Lists the keys of this guide's shortcuts.")
        .everywhere(),
    Feature::new("report-bug", "Report a bug…", Group::Help, "Help menu",
        "Opens the project's issue form in the browser, starting the report with the version, the \
         system and the processor alone; the dialog shows the address first.")
        .everywhere().labels(&["Open in browser"]),
    Feature::new("updates", "Check for updates…", Group::Help, "Help menu",
        "Shows the running version and opens the releases page in the browser to compare. \
         StegoCode makes no network request itself.")
        .everywhere(),
    Feature::new("about", "About StegoCode", Group::Help, "Help menu",
        "The version, the licence, the project link and the Slint credit.")
        .everywhere().labels(&["StegoCode"]),
    // Session.
    Feature::new("clear-session", "Clear session", Group::Session, "File menu; bottom of the cards",
        "Wipes every input and result and checks the protections again, without a question; \
         Close session does the same after asking about unsaved work.")
        .labels(&["Close session"]),
    Feature::new("unsaved", "Unsaved changes", Group::Session, "A dialog before leaving",
        "Asks before unsaved input or a running job is wiped by closing, leaving or exiting.")
        .labels(&["Discard and leave", "Stop and leave", "Save and leave", "Recover and leave"]),
    Feature::new("operation-error", "Operation did not complete", Group::Session, "A dialog after a job",
        "The core's own message when an operation stops, such as a wrong password or a damaged \
         photo."),
    Feature::new("exit", "Exit", Group::Session, "File menu",
        "Asks about unsaved work, wipes the session and ends every worker.")
        .everywhere().host(Host::Standalone).keys("Ctrl+Q", "Exit StegoCode"),
    Feature::new("back-to-medley", "Back to Medley", Group::Session, "File menu, inside Medley",
        "Asks about unsaved work, wipes the session and returns to the viewer.")
        .everywhere().host(Host::Hosted).keys("Ctrl+F5", "Back to Medley"),
    // Keys in fields and dialogs.
    Feature::new("select-all", "Select all", Group::Keys, "Text and password fields",
        "Selects all of a field.")
        .everywhere().keys("Ctrl+A", "Select all in a text or password field"),
    Feature::new("paste", "Paste", Group::Keys, "Text and password fields",
        "Pastes into a field; clipboard copies are outside SPC's protection.")
        .everywhere().keys("Ctrl+V", "Paste into a text or password field"),
    Feature::new("close-dialog", "Close", Group::Keys, "Dialogs",
        "Closes the settings, self-test or memory dialog.")
        .everywhere().keys("Esc", "Close the settings, self-test or memory dialog"),
    Feature::new("next-control", "Next control", Group::Keys, "Everywhere",
        "Moves to the next control.")
        .everywhere().keys("Tab", "Move to the next control"),
];

/// The core items the window does not call, with the reason.
pub(crate) const CORE_NOT_CALLED: &[(&str, &str)] = &[
    (
        "Handling",
        "Not called; the window follows it: Simple shows the essential notices, the Advanced \
         passport lists every notice.",
    ),
    (
        "algorithm::*",
        "Not offered: research building blocks that the jobs use inside the core.",
    ),
];

/// Keys as a system names them: Slint reads ⌘ on Apple's systems where the shortcuts say Ctrl.
pub(crate) fn shown(keys: &str, apple: bool) -> String {
    if apple {
        keys.replacen("Ctrl+", "⌘", 1)
    } else {
        keys.to_owned()
    }
}

/// The shortcuts dialog's rows for the standalone window or the one inside Medley, with the keys
/// as the system names them.
pub(crate) fn key_rows(hosted: bool, apple: bool) -> Vec<(String, &'static str)> {
    FEATURES
        .iter()
        .filter(|feature| match feature.host {
            Host::Both => true,
            Host::Standalone => !hosted,
            Host::Hosted => hosted,
        })
        .filter_map(|feature| feature.keys)
        .map(|(keys, words)| (shown(keys, apple), words))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_function_has_its_own_id_and_title() {
        for (index, feature) in FEATURES.iter().enumerate() {
            assert!(!feature.about.is_empty(), "{}", feature.id);
            for other in &FEATURES[index + 1..] {
                assert_ne!(feature.id, other.id);
            }
        }
    }

    #[test]
    fn the_shortcuts_dialog_names_exit_or_the_way_back_to_medley() {
        let has = |rows: &[(String, &str)], keys: &str, words: &str| {
            rows.iter().any(|(own, said)| own == keys && *said == words)
        };
        let standalone = key_rows(false, false);
        let hosted = key_rows(true, false);
        assert!(has(&standalone, "Ctrl+Q", "Exit StegoCode"));
        assert!(!standalone.iter().any(|(keys, _)| keys == "Ctrl+F5"));
        assert!(has(&hosted, "Ctrl+F5", "Back to Medley"));
        assert!(!hosted.iter().any(|(keys, _)| keys == "Ctrl+Q"));
        assert!(has(&standalone[..1], "Ctrl+O", "Add files"));
    }

    #[test]
    fn apple_systems_name_command_where_the_shortcuts_say_ctrl() {
        let rows = key_rows(false, true);
        assert!(rows.iter().any(|(keys, _)| keys == "⌘O"));
        assert!(rows.iter().any(|(keys, _)| keys == "F1"));
        assert!(!rows.iter().any(|(keys, _)| keys.contains("Ctrl")));
    }
}
