//! Calls the real Core API. Neither this module nor the wire opens a path.

use super::{Outcome, OutputFile, config::password, service::Stop, wire::Request};
use std::fmt::Write as _;
use stego_core::protect;
use stego_core::{
    self as core, Addition, Content, Cover, Fit, Locking, Notice, Password, Random, RawReason,
    Reading, Settings, StegoError, WorkFactor,
};

const MIB: u64 = 1024 * 1024;
const BASE_WORKER_ROOM: u64 = 32 * MIB;

struct OsRandom;

impl Random for OsRandom {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), StegoError> {
        getrandom::fill(bytes).map_err(|_| StegoError::Random)
    }
}

pub(super) fn run(
    request: Request<'_>,
    budget: u64,
    frame_bytes: usize,
    stop: &Stop,
) -> Result<Outcome, String> {
    stop.check()?;
    let strict = request.job.strict && (1..=5).contains(&request.job.operation);
    let locked = !request.job.without_lock;
    let work = || execute(request, budget.saturating_sub(frame_bytes as u64), stop);
    if strict && locked {
        // The inner result is the operation or its ordinary error. The outer result records
        // whether Core could provide its strict memory guarantees.
        core::strict(|| Ok(work())).map_err(|error| error.to_string())?
    } else if strict {
        // Without the lock, by the person's choice: SPC's own strict work with every other
        // guarantee, which Core's jobs take as their host's and require of each page.
        crate::security::strict(work)?
    } else {
        work()
    }
}

fn execute(request: Request<'_>, budget: u64, stop: &Stop) -> Result<Outcome, String> {
    let job = &request.job;
    if job.operation == 6 {
        return self_test(core::startup_self_test());
    }
    if job.operation == 7 {
        admit(192 * MIB, budget)?;
        return self_test(core::full_self_test());
    }
    let settings = job.settings()?;
    if request.covers.is_empty() {
        return Err("Add at least one carrier.".into());
    }
    if job.operation == 0 {
        return inspect(&request, &settings, budget, stop);
    }

    let main = (job.operation >= 2).then(|| job.work(false)).transpose()?;
    let second = (job.operation == 4
        || job.operation == 2 && job.use_decoy
        || job.operation == 5 && job.behind)
        .then(|| job.work(true))
        .transpose()?;
    let stretch = main
        .into_iter()
        .chain(second)
        .map(|work| u64::from(work.memory_kib()) * 1024)
        .max()
        .unwrap_or(0);

    // Refuse an impossible stretch before decoding a carrier or constructing password owners.
    admit(stretch.saturating_add(BASE_WORKER_ROOM), budget)?;
    let images = open_photos(&request, &settings, budget, stretch, stop)?;
    let photos = images.covers.iter().collect::<Vec<_>>();

    match job.operation {
        1 => fit(&request, &photos, &settings),
        2 => hide(&request, &photos, &settings, main, second, stop),
        3 | 4 => reveal(&request, &photos, main, second, stop),
        5 => extend(
            &request,
            &photos,
            images.additional.as_ref(),
            &settings,
            main,
            second,
            stop,
        ),
        _ => Err("Unknown operation.".into()),
    }
}

struct Photos {
    covers: Vec<Cover>,
    additional: Option<Cover>,
}

fn open_photos(
    request: &Request<'_>,
    settings: &Settings,
    budget: u64,
    stretch: u64,
    stop: &Stop,
) -> Result<Photos, String> {
    let extra = if request.job.operation == 5 {
        Some(
            request
                .additional
                .ok_or("Choose the replacement or additional photo.")?,
        )
    } else {
        None
    };
    let mut covers = Vec::with_capacity(request.covers.len() + usize::from(extra.is_some()));
    let mut retained = BASE_WORKER_ROOM;
    let mut rest = 0;
    for bytes in request.covers.iter().copied().chain(extra) {
        stop.check()?;
        let estimated = core::memory_estimate(bytes).map_err(|error| error.to_string())?;
        admit(retained.saturating_add(estimated), budget)?;
        let cover = Cover::new(copy_photo(bytes)?).map_err(|error| error.to_string())?;
        let capacity = cover.capacity(settings);
        retained = retained.saturating_add(capacity.photo_bytes);
        rest = rest.max(capacity.memory_bytes.saturating_sub(capacity.photo_bytes));
        covers.push(cover);
    }
    admit(retained.saturating_add(rest.max(stretch)), budget)?;
    let additional = if extra.is_some() { covers.pop() } else { None };
    Ok(Photos { covers, additional })
}

fn copy_photo(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut owned = Vec::new();
    owned
        .try_reserve_exact(bytes.len())
        .map_err(|_| "There is not enough memory to open the photo.")?;
    owned.extend_from_slice(bytes);
    Ok(owned)
}

fn admit(bytes: u64, budget: u64) -> Result<(), String> {
    if bytes <= budget {
        return Ok(());
    }
    Err(format!(
        "This operation needs about {} MiB. About {} MiB are available to the worker. \
         Reduce the memory level, use fewer or smaller photos, or close other applications.",
        bytes.div_ceil(MIB),
        budget / MIB
    ))
}

fn inspect(
    request: &Request<'_>,
    settings: &Settings,
    budget: u64,
    stop: &Stop,
) -> Result<Outcome, String> {
    let mut report = String::new();
    for (index, bytes) in request.covers.iter().enumerate() {
        stop.check()?;
        if let Ok(estimated) = core::memory_estimate(bytes) {
            admit(estimated.saturating_add(BASE_WORKER_ROOM), budget)?;
        }
        let file = core::inspect(bytes);
        if request.covers.len() > 1 {
            let _ = write!(report, "Photo {} · ", index + 1);
        }
        let _ = writeln!(report, "{} · {} bytes", file.format.name(), file.file_bytes);
        if let Some(photo) = file.photo {
            let _ = writeln!(
                report,
                "  {} × {} px · {} · {} · {} scans",
                photo.width,
                photo.height,
                file.coding.name(),
                photo.subsampling,
                photo.scans
            );
            if let Some(quality) = photo.quality {
                let _ = writeln!(report, "  Estimated quality {quality}");
            }
        }
        match file.usable {
            Err(error) => {
                let _ = writeln!(report, "  Unavailable with the default settings: {error}");
            }
            Ok(()) => {
                let cover = Cover::new(copy_photo(bytes)?).map_err(|error| error.to_string())?;
                let capacity = cover.capacity(settings);
                let _ = writeln!(
                    report,
                    "  Recommended room {} bytes · maximum {} bytes · {} sites",
                    capacity.recommended_bytes, capacity.max_bytes, capacity.sites
                );
                if let Some(hidden) = capacity.hidden_bytes {
                    let _ = writeln!(report, "  Estimated hidden room {hidden} bytes");
                }
                for notice in cover.notices(settings) {
                    let _ = writeln!(report, "  {}", notice_line(notice));
                }
            }
        }
        let _ = writeln!(
            report,
            "  {} JPEG segments{} · {} trailing bytes",
            file.segments.len(),
            if file.truncated { " or more" } else { "" },
            file.trailing_bytes
        );
        let cap = if request.covers.len() == 1 {
            file.segments.len()
        } else {
            24
        };
        for segment in file.segments.iter().take(cap) {
            let _ = writeln!(
                report,
                "    {} · offset {} · {} bytes",
                segment.name, segment.offset, segment.bytes
            );
        }
        if file.segments.len() > cap {
            let _ = writeln!(
                report,
                "  Inspect one photo to list every recorded segment."
            );
        }
    }
    Ok(Outcome::report(report))
}

fn contents(request: &Request<'_>) -> Result<(Content, Option<Content>), String> {
    let main = content(
        request.job.payload_kind,
        request.payload,
        request.payload_name,
    )?;
    let decoy = request
        .job
        .use_decoy
        .then(|| {
            content(
                request.job.decoy_kind,
                request.decoy_payload,
                request.decoy_name,
            )
        })
        .transpose()?;
    Ok((main, decoy))
}

fn content(kind: u8, bytes: &[u8], file_name: &[u8]) -> Result<Content, String> {
    match kind {
        // A mnemonic is exact text in the present Core format.
        0 | 2 => {
            let text = std::str::from_utf8(bytes).map_err(|_| "The text must be valid UTF-8.")?;
            Content::text(text).map_err(|error| error.to_string())
        }
        1 => {
            let name = if file_name.is_empty() {
                "payload.bin"
            } else {
                std::str::from_utf8(file_name).map_err(|_| "The file name must be UTF-8.")?
            };
            Content::file_from(name, bytes).map_err(|error| error.to_string())
        }
        _ => Err("Unknown payload kind.".into()),
    }
}

fn fit(request: &Request<'_>, photos: &[&Cover], settings: &Settings) -> Result<Outcome, String> {
    let (main, decoy) = contents(request)?;
    let estimate =
        core::fit(photos, settings, &main, decoy.as_ref()).map_err(|error| error.to_string())?;
    Ok(Outcome::report(fit_report(&estimate)))
}

pub(super) fn fit_report(result: &Fit) -> String {
    let mut report = String::new();
    for (kind, room) in [
        Some(("Main", result.secret)),
        result.decoy.map(|room| ("Decoy", room)),
    ]
    .into_iter()
    .flatten()
    {
        let _ = writeln!(
            report,
            "{kind}: {} needed · {} recommended · {} maximum bytes",
            room.needed, room.recommended, room.maximum
        );
        if let Some(index) = room.limiting {
            let _ = writeln!(
                report,
                "  Photo {} first reaches the recommended limit.",
                index + 1
            );
        }
        let result = if room.fits() {
            "Fits at the selected rate."
        } else if room.possible() {
            "Within the maximum, above the recommended rate."
        } else {
            "Too large for this selection."
        };
        let _ = writeln!(report, "  {result}");
    }
    let _ = writeln!(report, "Photos the set can lose: {}", result.may_lose);
    lock_choice(&mut report);
    report
}

fn work_password(bytes: &[u8], work: Option<WorkFactor>) -> Result<Password, String> {
    password(
        bytes,
        work.ok_or("A password's memory settings are missing.")?,
    )
}

fn hide(
    request: &Request<'_>,
    photos: &[&Cover],
    settings: &Settings,
    main: Option<WorkFactor>,
    second: Option<WorkFactor>,
    stop: &Stop,
) -> Result<Outcome, String> {
    let (payload, decoy_payload) = contents(request)?;
    let main = work_password(request.password, main)?;
    let decoy = second
        .map(|work| password(request.decoy_password, work))
        .transpose()?;
    let secret = core::Secret {
        content: &payload,
        password: &main,
    };
    let decoy = decoy_payload
        .as_ref()
        .zip(decoy.as_ref())
        .map(|(content, password)| core::Secret { content, password });
    let hidden = core::hide_monitored(photos, settings, secret, decoy, &mut OsRandom, stop)
        .map_err(|error| error.to_string())?;
    let data = hidden.report();
    let mut report = format!(
        "Read-back verified {} photo(s). Main payload: {} bytes.\n",
        data.files.len(),
        data.secret_bytes
    );
    if let Some((bytes, _)) = data.decoy {
        let _ = writeln!(report, "Decoy payload: {bytes} bytes.");
    }
    digest_lines(&mut report, "Main payload", &data.secret_sha256);
    if let Some((_, digest)) = &data.decoy {
        digest_lines(&mut report, "Decoy payload", digest);
    }
    for (index, file) in data.files.iter().enumerate() {
        file_lines(&mut report, &format!("Photo {}", index + 1), file);
    }
    locking(&mut report, data.locking);
    let files = hidden
        .files()
        .iter()
        .enumerate()
        .map(|(index, bytes)| OutputFile::new(&format!("photo-{:03}.jpg", index + 1), bytes))
        .collect::<Result<_, _>>()?;
    Ok(Outcome { report, files })
}

fn reveal(
    request: &Request<'_>,
    photos: &[&Cover],
    main: Option<WorkFactor>,
    second: Option<WorkFactor>,
    stop: &Stop,
) -> Result<Outcome, String> {
    let main = work_password(request.password, main)?;
    let reading = if let Some(work) = second {
        let outer = password(request.decoy_password, work)?;
        core::reveal_behind_monitored(photos, &outer, &main, stop)
    } else {
        core::reveal_monitored(photos, &main, stop)
    }
    .map_err(|error| error.to_string())?;

    let mut report = match reading {
        Reading::Complete(result) => {
            let data = result.report();
            let mut report = format!(
                "Recovered {} bytes from {} photo(s). Other sets found: {}.\n",
                data.content_bytes,
                data.files.len(),
                data.other_sets
            );
            if data.other_sets > 0 {
                let _ = writeln!(
                    report,
                    "  The password also opened records outside this set: read their photos apart to see them."
                );
            }
            digest_lines(&mut report, "Recovered message", &data.sha256);
            for (index, _, record) in &data.files {
                let _ = writeln!(report, "Photo {} · {}", index + 1, record_line(record));
            }
            locking(&mut report, data.locking);
            let content = result.content();
            // The stored name goes straight into protected pages, never an ordinary string.
            let name = match content.kind() {
                core::Kind::Text => "message.txt",
                core::Kind::File => content.name(),
            };
            let files = vec![OutputFile::new(name, content.bytes())?];
            return Ok(Outcome { report, files });
        }
        Reading::Nothing => {
            "No record opened. Check the photo set, password, PIM and memory level.".into()
        }
        Reading::Incomplete { found, needed } => {
            format!("Opened {found} of {needed} required parts. Add more photos from the same set.")
        }
        Reading::Conflict { photos } => {
            let names = photos
                .iter()
                .map(|index| (index + 1).to_string())
                .collect::<Vec<_>>();
            if names.is_empty() {
                "The opened parts conflict. Try a clean set of photos.".into()
            } else {
                format!(
                    "Parts conflict at photos {}. Check the selection.",
                    names.join(", ")
                )
            }
        }
        Reading::Unsupported => "A record opened in a form this Core version cannot read.".into(),
    };
    report.push('\n');
    Ok(Outcome::report(report))
}

fn extend(
    request: &Request<'_>,
    photos: &[&Cover],
    additional: Option<&Cover>,
    settings: &Settings,
    main: Option<WorkFactor>,
    second: Option<WorkFactor>,
    stop: &Stop,
) -> Result<Outcome, String> {
    let main = work_password(request.password, main)?;
    let outer = second
        .map(|work| password(request.decoy_password, work))
        .transpose()?;
    let (opens, behind) = roles(&main, outer.as_ref());
    let addition = Addition {
        photos,
        photo: additional.ok_or("Choose an additional photo.")?,
        password: opens,
        behind,
        place: request.job.place()?,
    };
    let extended = core::extend_monitored(&addition, settings, &mut OsRandom, stop)
        .map_err(|error| error.to_string())?;
    let data = extended.report();
    let mut report = format!(
        "Read-back verified the new photo, number {}, with the photos given.\n",
        data.set.number
    );
    membership_lines(&mut report, "Set", &data.set);
    if let Some(behind) = &data.behind {
        membership_lines(&mut report, "Secret behind the decoy", behind);
    }
    file_lines(&mut report, "New photo", &data.file);
    lock_choice(&mut report);
    let files = vec![OutputFile::new(
        &format!("photo-{:03}.jpg", data.set.number),
        extended.file(),
    )?];
    Ok(Outcome { report, files })
}

fn self_test(test: core::SelfTest) -> Result<Outcome, String> {
    let mut report = String::new();
    for check in test.checks() {
        let _ = writeln!(
            report,
            "{} · {}",
            if check.passed { "Pass" } else { "Fail" },
            check.name
        );
    }
    if test.passed() {
        Ok(Outcome::report(report))
    } else {
        Err(report)
    }
}

/// Which password opens the set and which the secret behind it. With two, the second field
/// (the decoy's) opens the set and the first is the secret behind it; with one, it opens the set.
fn roles<'a>(
    first: &'a Password,
    second: Option<&'a Password>,
) -> (&'a Password, Option<&'a Password>) {
    second.map_or((first, None), |opens| (opens, Some(first)))
}

/// A message's SHA-256 for the person to compare. A short message can be guessed from it, so it
/// is shown only in this report and never logged.
fn digest_lines(report: &mut String, label: &str, digest: &core::Digest) {
    let _ = writeln!(report, "{label} SHA-256: {}", digest.hex());
}

/// One record as written or read: its layer, rule, part and size, and its key stretch.
fn record_line(record: &core::RecordReport) -> String {
    format!(
        "{} record · {} · part {} of {} · {} message bytes · key stretch {} MiB, {} passes",
        record.layer.name(),
        record.site_rule.name(),
        u32::from(record.part) + 1,
        record.parts,
        record.part_bytes,
        record.kdf_memory_kib / 1024,
        record.kdf_passes
    )
}

/// One written photo: its changes, the rate it reached, each record and each notice.
fn file_lines(report: &mut String, label: &str, file: &core::FileReport) {
    let _ = writeln!(
        report,
        "{label} · {} coefficient changes · {} chroma changes · {:.3} bits per non-zero AC",
        file.changes, file.chroma_changes, file.bits_per_nonzero_ac
    );
    let _ = writeln!(report, "  {}", record_line(&file.secret));
    if let Some(decoy) = &file.decoy {
        let _ = writeln!(report, "  {}", record_line(decoy));
    }
    if let Some(free) = file.free_changes {
        let _ = writeln!(
            report,
            "  {free} changes free to move either way carry the secret"
        );
    }
    for notice in &file.notices {
        let _ = writeln!(report, "  {}", notice_line(*notice));
    }
}

/// The new photo's place in one set, and what the photos given say about the others.
fn membership_lines(report: &mut String, label: &str, set: &core::Membership) {
    let _ = writeln!(
        report,
        "{label}: number {} · any {} of the {} different numbers at hand open it · highest number issued {}",
        set.number, set.needed, set.numbers, set.issued
    );
    if set.at_hand {
        let _ = writeln!(
            report,
            "  A photo with number {} was among those given: the new photo holds the same part, and the two count as one.",
            set.number
        );
    }
}

fn locking(report: &mut String, status: Locking) {
    let host_frames = protect::unlocked_counts();
    let _ = writeln!(
        report,
        "{}",
        memory_checks(status, crate::security::lock_required())
    );
    if host_frames.buffers != 0 {
        let _ = writeln!(
            report,
            "The worker has used protected buffers beyond its locking budget."
        );
    }
}

/// The memory line of a report whose job gives no memory checks of its own: it says so where
/// the person went on without locked memory.
fn lock_choice(report: &mut String) {
    if !crate::security::lock_required() {
        let _ = writeln!(
            report,
            "Core memory checks: locked memory off by your choice for this window."
        );
    }
}
/// The report's line on memory; it names a run without locked memory first.
fn memory_checks(status: Locking, locked: bool) -> String {
    format!(
        "Core memory checks: {}secrets locked {} · KDF workspace locked {} · core dumps disabled {}.",
        if locked {
            ""
        } else {
            "locked memory off by your choice for this window · "
        },
        yes_no(status.secrets),
        yes_no(status.stretch),
        yes_no(status.no_core_dumps)
    )
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// A notice's short title, for the passport and the carrier details.
pub(crate) fn notice_title(notice: Notice) -> &'static str {
    match notice {
        Notice::KeepOriginalPrivate => "Keep the original private",
        Notice::KeepNeighboursPrivate => "Keep nearby shots private",
        Notice::RawFile(RawReason::SamsungExpertRaw) => "Taken in Samsung Expert RAW mode",
        Notice::RawFile(_) => "The camera saved a RAW file",
        Notice::SameLength => "Keeps its exact size",
        Notice::NewLength => "File size changes",
        Notice::RestartPlaces => "Restart table written again",
        Notice::StaleRestartPlaces => "Stale restart table kept",
        Notice::KeptAsFound => "Data kept unchecked",
        Notice::SuspectRecord => "Camera record after the image",
        // The enum is open: a later core may add a notice this version does not know.
        _ => "Another notice",
    }
}

/// What a notice tells the person, in plain sentences.
pub(crate) fn notice_text(notice: Notice) -> &'static str {
    match notice {
        Notice::KeepOriginalPrivate => {
            "Keep the original photo private. If the camera also saved a RAW file, keep that file private too."
        }
        Notice::KeepNeighboursPrivate => {
            "This camera may leave pieces of each photo in the next ones. Keep the photos taken just before and after this one private too."
        }
        Notice::RawFile(RawReason::SamsungExpertRaw) => {
            "If you have a companion DNG, keep it private too. It may contain a copy of this JPEG, and whoever has it can compare it with the written photo."
        }
        Notice::RawFile(_) => {
            "The camera's records say it saved a RAW file with this photo. Keep that file private too; whoever has it can compare it with the written photo."
        }
        Notice::SameLength => {
            "The file keeps its exact length, so nothing after the image moves. Some colour coefficients change by one to keep it."
        }
        Notice::NewLength => {
            "The file's length changes. What follows the image moves, and every field that points at it is written again."
        }
        Notice::RestartPlaces => {
            "Apple's table of restart places is written again to match the new image data."
        }
        Notice::StaleRestartPlaces => {
            "Apple's table of restart places did not match this photo, as an editor leaves it, and is kept as it was."
        }
        Notice::KeptAsFound => {
            "Some data in this file is kept byte for byte, its meaning unchecked. A camera signature or other data bound to the image would show the change. A photo of the same camera, taken only for that, with the camera's name, helps a later version follow it."
        }
        Notice::SuspectRecord => {
            "A camera record after the image (a Samsung SEF record) is kept in place. It may check the image, and whoever checks it would see the change."
        }
        _ => "The core reports a notice this version cannot describe.",
    }
}

/// One report line: the title where it adds a fact, then the text.
pub(crate) fn notice_line(notice: Notice) -> String {
    match notice {
        Notice::RawFile(_) => format!("{}. {}", notice_title(notice), notice_text(notice)),
        _ => notice_text(notice).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [Notice; 9] = [
        Notice::KeepOriginalPrivate,
        Notice::KeepNeighboursPrivate,
        Notice::RawFile(RawReason::SamsungExpertRaw),
        Notice::SameLength,
        Notice::NewLength,
        Notice::RestartPlaces,
        Notice::StaleRestartPlaces,
        Notice::KeptAsFound,
        Notice::SuspectRecord,
    ];

    fn record(layer: core::Layer) -> core::RecordReport {
        core::RecordReport {
            layer,
            site_rule: core::SiteRule::Grow1,
            body_bytes: 64,
            record_bits: 700,
            part: 1,
            parts: 3,
            part_bytes: 12,
            kdf_memory_kib: 128 * 1024,
            kdf_passes: 3,
        }
    }

    #[test]
    fn with_two_passwords_the_decoy_opens_the_set_and_the_first_is_behind_it() -> Result<(), String>
    {
        let work = WorkFactor::default();
        let secret = password(b"the secret password", work)?;
        let decoy = password(b"the decoy password", work)?;
        let (opens, behind) = roles(&secret, None);
        assert!(opens.same_as(&secret) && behind.is_none());
        let (opens, behind) = roles(&secret, Some(&decoy));
        assert!(opens.same_as(&decoy));
        assert!(behind.is_some_and(|behind| behind.same_as(&secret)));
        Ok(())
    }

    #[test]
    fn the_reports_give_each_record_and_the_set_numbers() {
        let file = core::FileReport {
            photo: core::PhotoInfo {
                width: 64,
                height: 64,
                components: 3,
                subsampling: "4:2:0",
                quality: Some(90),
                scans: 1,
                restart_interval: 0,
                nonzero_ac: 900,
                file_bytes: 4000,
                extra_images: 0,
                after_image: core::AfterImage::Nothing,
                camera_memory: false,
            },
            sites: 1000,
            changes: 9,
            chroma_changes: 2,
            notices: vec![Notice::KeepOriginalPrivate, Notice::SameLength],
            free_changes: Some(7),
            bits_per_nonzero_ac: 0.0484,
            secret: record(core::Layer::Hidden),
            decoy: Some(record(core::Layer::Decoy)),
        };
        let mut report = String::new();
        file_lines(&mut report, "Photo 1", &file);
        assert!(report.starts_with(
            "Photo 1 · 9 coefficient changes · 2 chroma changes · 0.048 bits per non-zero AC\n"
        ));
        let hidden = format!(
            "  {} record · grow1 · part 2 of 3 · 12 message bytes · key stretch 128 MiB, 3 passes\n",
            core::Layer::Hidden.name()
        );
        assert!(report.contains(&hidden), "{report}");
        assert!(report.contains(&format!("  {} record", core::Layer::Decoy.name())));
        assert!(report.contains("  7 changes free to move either way carry the secret\n"));
        assert!(report.contains(&notice_line(Notice::SameLength)));
        let mut set = String::new();
        let mut membership = core::Membership {
            number: 2,
            at_hand: false,
            needed: 2,
            numbers: 3,
            issued: 4,
        };
        membership_lines(&mut set, "Set", &membership);
        assert_eq!(
            set,
            "Set: number 2 · any 2 of the 3 different numbers at hand open it · highest number issued 4\n"
        );
        membership.at_hand = true;
        membership_lines(&mut set, "Set", &membership);
        assert!(set.ends_with("and the two count as one.\n"));
    }

    #[test]
    fn a_run_without_locked_memory_says_so_in_every_memory_line() {
        let status = Locking {
            secrets: true,
            stretch: false,
            no_core_dumps: true,
        };
        assert_eq!(
            memory_checks(status, true),
            "Core memory checks: secrets locked yes · KDF workspace locked no · core dumps disabled yes."
        );
        assert_eq!(
            memory_checks(status, false),
            "Core memory checks: locked memory off by your choice for this window · secrets locked yes · KDF workspace locked no · core dumps disabled yes."
        );
    }

    #[test]
    fn every_known_notice_has_its_own_title_and_text() {
        let mut titles: Vec<_> = KNOWN.iter().map(|n| notice_title(*n)).collect();
        let mut texts: Vec<_> = KNOWN.iter().map(|n| notice_text(*n)).collect();
        for list in [&mut titles, &mut texts] {
            assert!(list.iter().all(|line| !line.is_empty()));
            assert!(!list.contains(&"Another notice"));
            assert!(!list.contains(&"The core reports a notice this version cannot describe."));
            list.sort_unstable();
            list.dedup();
            assert_eq!(
                list.len(),
                KNOWN.len(),
                "a notice shares its words with another"
            );
        }
    }

    #[test]
    fn the_expert_raw_notice_names_its_reason_and_the_companion_dng() {
        let notice = Notice::RawFile(RawReason::SamsungExpertRaw);
        assert_eq!(notice_title(notice), "Taken in Samsung Expert RAW mode");
        assert_eq!(
            notice_text(notice),
            "If you have a companion DNG, keep it private too. It may contain a copy of this \
             JPEG, and whoever has it can compare it with the written photo."
        );
        assert!(notice_line(notice).starts_with("Taken in Samsung Expert RAW mode. If you have"));
        assert_eq!(
            notice_line(Notice::SameLength),
            notice_text(Notice::SameLength)
        );
    }
}
