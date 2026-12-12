//! The passport of the advanced mode: every setting in force and what the core said, as labelled
//! cells with a plain note each. It only shows; the settings are chosen above it.

use stego_core::{Length, Mode, Settings, WorkFactor};

use super::photos::{Answer, Facts, needs_attention};
use super::{Cell, NoticeRow};
use crate::jobs::{notice_text, notice_title};

/// The fixed parameters every record of this core version uses.
const FIXED: stego_core::Parameters = stego_core::parameters();

/// The key stretch's name and version, without the core's note on where its work comes from.
fn kdf_name() -> &'static str {
    FIXED.kdf.split(';').next().unwrap_or(FIXED.kdf)
}

fn cell(label: &str, value: impl Into<String>, note: impl Into<String>) -> Cell {
    Cell {
        label: label.into(),
        value: value.into().into(),
        note: note.into().into(),
        warn: false,
    }
}

/// The method's cells and the profile's name.
pub fn method(settings: &Settings, paired: bool) -> (Vec<Cell>, String) {
    let (coder, layer, layer_note, mode_note) = match settings.mode {
        Mode::Standard => (
            "ternary STC",
            "None",
            "one record, one password",
            "One record written with ±1 changes.",
        ),
        Mode::Decoy => (
            "binary STC",
            "Wet paper on directions",
            "the secret rides in the signs of the decoy's changes",
            "A decoy record with its own password; the secret hides in its changes.",
        ),
        Mode::Nested => (
            "ternary STC",
            "Sealed in the decoy's padding",
            "opening it takes the decoy password first",
            "The decoy is a standard record; its padding holds the secret.",
        ),
        Mode::Separate => (
            "ternary STC, twice",
            "A record of its own",
            "in a part of the photo its password chooses",
            "Secret and decoy are separate records, each with its own password.",
        ),
    };
    let (coder, layer, layer_note, mode_note) = if paired || settings.mode == Mode::Standard {
        (coder, layer, layer_note, mode_note)
    } else {
        let coder = if settings.mode == Mode::Decoy {
            "binary STC"
        } else {
            "ternary STC"
        };
        (
            coder,
            "None",
            "One record, one password",
            "Only the main message is written.",
        )
    };
    let profile = settings.profile();
    let mut cells = vec![
        cell(
            "Mode",
            format!("{} · {coder}", settings.mode.name()),
            mode_note,
        ),
        cell("Secret layer", layer, layer_note),
        cell(
            "Cost model",
            settings.cost_model.name(),
            settings.cost_model.description(),
        ),
        cell(
            "Site rule",
            settings.site_rule.name(),
            settings.site_rule.description(),
        ),
        cell(
            "Trellis",
            format!(
                "h = {} · {}-bit segments",
                FIXED.stc_height, FIXED.stc_segment_bits
            ),
            "Syndrome-trellis code: the fewest, cheapest changes.",
        ),
        cell(
            "Rate",
            format!(
                "{:.3} bits / nonzero AC",
                f64::from(settings.rate.thousandths()) / 1000.0
            ),
            "The planned density; the room is reckoned from it.",
        ),
        cell(
            "Length",
            settings.length.name(),
            length_note(settings.length),
        ),
    ];
    if let Err(error) = Settings::from_profile(&profile) {
        cells.push(Cell {
            label: "Allowed".into(),
            value: format!("Refused: {error:?}").into(),
            note: format!("The core refuses this choice: {error:?}").into(),
            warn: true,
        });
    }
    (cells, profile)
}

fn length_note(length: Length) -> &'static str {
    match length {
        Length::Plain => "Only a plain JPEG with nothing after the image.",
        Length::Strict => "Nothing after the image moves; nothing is kept as found.",
        Length::Always => "Every photo keeps its exact length.",
        Length::WhenNeeded => "The length is kept where a change would show or stop writing.",
        Length::Free => "The image takes any new length; for measurements.",
    }
}

/// What keys the records: the set, the stretch, keys, cipher, check, self-test and protection.
pub fn keys(
    settings: &Settings,
    work: (u32, u32),
    decoy_work: (i32, i32),
    self_test: &str,
    protection: &str,
    recovery: bool,
    has_outer: bool,
) -> Vec<Cell> {
    let (pim, level) = work;
    let stretch = WorkFactor::new(pim, level).map_or_else(
        |_| "—".to_owned(),
        |work| {
            format!(
                "{} · {} · {} passes · {} lanes",
                kdf_name(),
                super::presentation::memory_label(work.memory_kib()),
                work.passes(),
                FIXED.kdf_lanes
            )
        },
    );
    let set = if recovery {
        cell(
            "Set",
            "N/A",
            "Determined only after authenticated recovery.",
        )
    } else {
        match settings.needed {
            Some(needed) => cell(
                "Set",
                format!("Reed–Solomon {needed} of n + Shamir key"),
                format!("Any {needed} photos open it; each carries one piece."),
            ),
            None => cell(
                "Set",
                "Split over every photo",
                "Every photo is needed to open it.",
            ),
        }
    };
    let mut cells = vec![
        set,
        cell(
            "Key stretch",
            stretch,
            format!("Memory level {level}, PIM {pim}: the reader enters the same two."),
        ),
        cell(
            "Keys",
            "HKDF-SHA-256 per layer",
            "A key of its own for each record; the site order comes from it.",
        ),
        cell("Cipher", FIXED.cipher, "Fixed by the record format."),
        cell(
            "Check",
            "Read back · SHA-256",
            "Each new photo is read with every password before it is saved.",
        ),
        cell(
            "Self-test",
            self_test,
            "Known answers of every part, at each start.",
        ),
        cell(
            "Protection",
            protection,
            "The window and the core's worker.",
        ),
    ];
    if has_outer {
        cells.push(cell(
            "Decoy password",
            format!("PIM {} · memory L{}", decoy_work.0, decoy_work.1),
            "Whoever has only it sees the decoy.",
        ));
    }
    cells
}

/// The selected photo, and the core's answer for it under the settings once it has come.
pub fn photo(facts: &Facts, answer: Option<&Answer>, room: &str) -> Vec<Cell> {
    let pending = "reckoning…";
    vec![
        cell("Container", facts.container.clone(), facts.dims.clone()),
        cell(
            "Coefficients",
            facts.coefficients.clone(),
            "What the rate counts in.",
        ),
        cell(
            "Restart markers",
            facts.restart.clone(),
            "Written back as the camera wrote them.",
        ),
        cell(
            "After the image",
            facts.after.clone(),
            "Kept byte for byte.",
        ),
        cell(
            "Secret capacity",
            room,
            "Estimate for the current payload shapes in this photo alone; the complete set is calculated separately.",
        ),
        cell(
            "Memory",
            answer.map_or(pending, |answer| answer.memory.as_str()),
            "For this photo's job.",
        ),
        cell(
            "Notices",
            answer.map_or_else(|| pending.to_owned(), notices),
            "What the program tells the person.",
        ),
        // A photo that opens may still be refused by the settings in force: that reason wins.
        Cell {
            label: "Status".into(),
            value: answer
                .and_then(|answer| answer.refused.clone())
                .unwrap_or_else(|| facts.status.clone())
                .into(),
            note: if facts.reason.is_empty() {
                facts.name.clone()
            } else {
                facts.reason.clone()
            }
            .into(),
            warn: !facts.ok || answer.is_some_and(|answer| answer.refused.is_some()),
        },
    ]
}

/// Encoding choices cannot be inferred from encrypted carrier bytes before recovery.
pub fn recovery_method() -> Vec<Cell> {
    [
        "Mode",
        "Secret layer",
        "Cost model",
        "Site rule",
        "Trellis",
        "Rate",
        "Length",
    ]
    .into_iter()
    .map(|label| cell(label, "N/A", "Not inferred before recovery."))
    .collect()
}

/// The notice titles of a photo for its Notices line, or why the core refuses it.
fn notices(answer: &Answer) -> String {
    if let Some(refused) = &answer.refused {
        return refused.clone();
    }
    if answer.notices.is_empty() {
        return "None".into();
    }
    answer
        .notices
        .iter()
        .map(|notice| notice_title(*notice))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The notices that ask something of the person, each with its title and text, for a frame of
/// its own in the carrier details.
pub fn attention(answer: Option<&Answer>) -> Vec<NoticeRow> {
    answer
        .map(|answer| answer.notices.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|notice| needs_attention(**notice))
        .map(|notice| NoticeRow {
            title: notice_title(*notice).into(),
            text: notice_text(*notice).into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stego_core::{Notice, RawReason};

    #[test]
    fn the_key_cells_name_the_cores_own_parameters() {
        let cells = keys(
            &Settings::default(),
            (0, 0),
            (0, 0),
            "passed",
            "on",
            false,
            false,
        );
        let value = |label: &str| {
            cells
                .iter()
                .find(|cell| cell.label == label)
                .map(|cell| cell.value.to_string())
                .unwrap_or_default()
        };
        assert!(
            value("Key stretch").starts_with("Argon2id v1.3 · "),
            "{}",
            value("Key stretch")
        );
        assert!(value("Key stretch").ends_with(&format!("· {} lanes", stego_core::KDF_LANES)));
        assert_eq!(value("Cipher"), stego_core::parameters().cipher);
        let (method, _) = method(&Settings::default(), false);
        let trellis = method
            .iter()
            .find(|cell| cell.label == "Trellis")
            .map(|cell| cell.value.to_string());
        assert_eq!(
            trellis.as_deref(),
            Some(
                format!(
                    "h = {} · {}-bit segments",
                    stego_core::algorithm::stc::HEIGHT,
                    stego_core::algorithm::stc::SEGMENT_BITS
                )
                .as_str()
            )
        );
    }

    #[test]
    fn the_raw_notice_shows_in_the_notices_line_and_in_a_frame_of_its_own() {
        let answer = Answer {
            memory: "about 0.2 GB".into(),
            notices: vec![
                Notice::KeepOriginalPrivate,
                Notice::RawFile(RawReason::SamsungExpertRaw),
                Notice::SameLength,
            ],
            refused: None,
        };
        let cells = photo(&Facts::default(), Some(&answer), "—");
        let line = cells
            .iter()
            .find(|cell| cell.label == "Notices")
            .map(|cell| cell.value.to_string())
            .unwrap_or_default();
        assert_eq!(
            line,
            "Keep the original private · Taken in Samsung Expert RAW mode · Keeps its exact size"
        );
        let frames = attention(Some(&answer));
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].title, "Taken in Samsung Expert RAW mode");
        assert!(frames[0].text.starts_with("If you have a companion DNG"));
        assert!(attention(None).is_empty());
        let refused = Answer {
            refused: Some("NotJpeg".into()),
            ..Answer::default()
        };
        assert_eq!(notices(&refused), "NotJpeg");
        assert_eq!(notices(&Answer::default()), "None");
    }
}
