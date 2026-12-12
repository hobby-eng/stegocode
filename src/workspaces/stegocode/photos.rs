//! A photo in the window's lists: what the core says of it, its thumbnail, and its SHA-256, by
//! which the same file added twice counts once. Photos are public; nothing here holds a secret.

use sha2::{Digest as _, Sha256};
use slint::{Rgba8Pixel, SharedPixelBuffer};
use stego_core::{AfterImage, Content, Cover, Mode, Notice, Settings};

const THUMB: (u32, u32) = (180, 140);

/// What the window shows of a photo, as text.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// The name it is listed and saved under.
    pub name: String,
    /// Width × height.
    pub dims: String,
    /// The JPEG coding and subsampling.
    pub format: String,
    /// The file's size.
    pub size: String,
    /// Coding, quality and scans.
    pub container: String,
    /// The non-zero AC coefficients, which the rate counts in.
    pub coefficients: String,
    /// The restart markers.
    pub restart: String,
    /// What follows the image.
    pub after: String,
    /// "ready", or why the core does not take it.
    pub status: String,
    /// The core's own words for why it does not take the photo; empty when it does.
    pub reason: String,
    /// Whether the core takes it.
    pub ok: bool,
}

/// A photo read into the window.
pub struct Photo {
    /// What the window shows of it.
    pub facts: Facts,
    /// Its thumbnail.
    pub thumb: Option<SharedPixelBuffer<Rgba8Pixel>>,
    /// The file's bytes.
    pub bytes: Vec<u8>,
    /// The file's SHA-256.
    pub hash: [u8; 32],
}

/// The SHA-256 of a file.
#[must_use]
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// A size in bytes as people read it.
#[must_use]
pub fn bytes_text(n: usize) -> String {
    match n {
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / 1_048_576.0),
        n if n >= 1 << 10 => format!("{:.1} KB", n as f64 / 1024.0),
        n => format!("{n} B"),
    }
}

/// Reads a photo: the core's answer for it and a thumbnail.
#[must_use]
pub fn load(name: String, bytes: Vec<u8>) -> Photo {
    let mut facts = Facts {
        name,
        size: bytes_text(bytes.len()),
        format: "—".into(),
        ..Facts::default()
    };
    match Cover::new(bytes.clone()) {
        Ok(cover) => describe(&cover, &mut facts),
        Err(e) => {
            facts.status = short(&format!("{e:?}"));
            facts.reason = sentence(&e.to_string());
        }
    }
    let mut thumb = None;
    if let Ok(image) = image::load_from_memory(&bytes) {
        if facts.dims.is_empty() {
            facts.dims = format!("{} × {}", image.width(), image.height());
        }
        thumb = Some(pixels(&image, THUMB));
    }
    let hash = sha256(&bytes);
    Photo {
        facts,
        thumb,
        bytes,
        hash,
    }
}

fn describe(cover: &Cover, facts: &mut Facts) {
    let info = cover.info();
    facts.dims = format!("{} × {}", info.width, info.height);
    // A greyscale photo has no chroma, so it cannot keep its length by moving chroma.
    let coding = if info.components == 1 {
        "Baseline greyscale".to_owned()
    } else {
        format!("Baseline {}", info.subsampling)
    };
    facts.format.clone_from(&coding);
    facts.container = format!(
        "{coding} · Q {} · {} scan{}",
        info.quality
            .map_or_else(|| "?".to_owned(), |q| q.to_string()),
        info.scans,
        if info.scans == 1 { "" } else { "s" }
    );
    facts.coefficients = format!("{:.2} M nonzero AC", info.nonzero_ac as f64 / 1e6);
    facts.restart = if info.restart_interval == 0 {
        "None".into()
    } else {
        format!("Every {} MCUs", info.restart_interval)
    };
    let extra = if info.extra_images > 0 {
        format!(" · {} extra images", info.extra_images)
    } else {
        String::new()
    };
    let memory = if info.camera_memory {
        " · camera memory"
    } else {
        ""
    };
    facts.after = format!("{}{extra}{memory}", after_image(info.after_image));
    (facts.status, facts.ok) = match cover.writable() {
        Ok(()) => ("ready".into(), true),
        Err(e) => {
            facts.reason = sentence(&e.to_string());
            (short(&format!("{e:?}")), false)
        }
    };
}

/// What follows the image, in words.
fn after_image(after: AfterImage) -> &'static str {
    match after {
        AfterImage::Nothing => "Nothing",
        AfterImage::Zeros => "Zeros",
        AfterImage::SectorRest => "The rest of the camera's last sector (camera memory)",
        AfterImage::SamsungRecords => "Samsung SEF records",
        AfterImage::PhotoMechanic => "Photo Mechanic soft edits",
        AfterImage::PixelDebug => "Pixel camera debug records",
        AfterImage::HuaweiTrace => "Huawei camera trace",
        AfterImage::OnePlusBuffer => "The rest of a OnePlus camera buffer",
        AfterImage::AsFound => "Data kept as found",
    }
}

/// The core's lower-case message as a sentence.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        format!(
            "{}{}.",
            first.to_uppercase(),
            chars.as_str().trim_end_matches('.')
        )
    })
}

/// An error's name, short enough for the status column.
fn short(text: &str) -> String {
    text.split(['(', ' ', '{'])
        .next()
        .unwrap_or(text)
        .to_owned()
}

fn pixels(
    image: &image::DynamicImage,
    (width, height): (u32, u32),
) -> SharedPixelBuffer<Rgba8Pixel> {
    let small = image.thumbnail(width, height).to_rgba8();
    SharedPixelBuffer::clone_from_slice(small.as_raw(), small.width(), small.height())
}

/// What the core says of one photo under some settings: its job's memory and the notices the
/// person would get, or why the core refuses the photo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The job's memory.
    pub memory: String,
    /// The notices writing into it gives, in the core's order.
    pub notices: Vec<Notice>,
    /// Why the core refuses the photo, when it does.
    pub refused: Option<String>,
}

/// The core's answer for one photo.
#[must_use]
pub fn answer(bytes: &[u8], settings: &Settings) -> Answer {
    match Cover::new(bytes.to_vec()) {
        Ok(cover) => {
            let c = cover.capacity(settings);
            let notices = cover.notices(settings);
            // Every photo the settings take carries at least one notice: none means a refusal.
            let refused = notices.is_empty().then(|| refusal(&cover, settings));
            Answer {
                memory: format!("about {:.1} GB", c.memory_bytes as f64 / 1e9),
                notices,
                refused,
            }
        }
        Err(e) => Answer {
            memory: "—".into(),
            notices: Vec::new(),
            refused: Some(format!("{e:?}")),
        },
    }
}

/// Why `settings` refuse a photo that opens: the core's own reason, from a one-byte trial fit.
fn refusal(cover: &Cover, settings: &Settings) -> String {
    let trial = || -> Result<(), stego_core::StegoError> {
        let probe = Content::text("x")?;
        let decoy = (settings.mode != Mode::Standard)
            .then(|| Content::text("x"))
            .transpose()?;
        stego_core::fit(&[cover], settings, &probe, decoy.as_ref()).map(drop)
    };
    match trial() {
        Err(error) => format!("Refused under these settings: {error}"),
        Ok(()) => "Refused under these settings".into(),
    }
}

/// A notice that asks something of the person beyond keeping the original private, which every
/// written photo asks: the carrier details show these in a frame of their own.
#[must_use]
pub fn needs_attention(notice: Notice) -> bool {
    notice.essential() && notice != Notice::KeepOriginalPrivate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_people_read_them() {
        assert_eq!(bytes_text(900), "900 B");
        assert_eq!(bytes_text(2048), "2.0 KB");
        assert_eq!(bytes_text(3 << 20), "3.0 MB");
    }

    #[test]
    fn a_file_that_is_no_photo_is_refused_with_a_reason() {
        let p = load("notes.txt".into(), b"not a photo".to_vec());
        assert!(!p.facts.ok);
        assert!(!p.facts.status.is_empty());
        assert_eq!(p.facts.reason, "The file is not a readable JPEG photo.");
        assert!(p.thumb.is_none());
    }

    #[test]
    fn a_photo_the_settings_refuse_names_the_reason_instead_of_no_notices() {
        // A greyscale photo opens, but cannot keep its length: only chroma can make that up.
        let mut random = 7_u32;
        let image = image::GrayImage::from_fn(64, 64, |_, _| {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Luma([random.to_le_bytes()[2]])
        });
        let mut grey = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut grey, 90)
            .encode_image(&image)
            .unwrap();
        let facts = load("grey.jpg".into(), grey.clone()).facts;
        assert!(
            facts.container.starts_with("Baseline greyscale · Q "),
            "{}",
            facts.container
        );
        assert_eq!(facts.after, "Nothing");
        let open = answer(&grey, &Settings::default());
        assert!(open.refused.is_none(), "{:?}", open.refused);
        assert!(!open.notices.is_empty());
        let kept_length = Settings {
            length: stego_core::Length::Always,
            ..Settings::default()
        };
        let refused = answer(&grey, &kept_length);
        assert!(refused.notices.is_empty());
        assert!(
            refused
                .refused
                .as_deref()
                .is_some_and(|reason| reason.starts_with("Refused under these settings")),
            "{:?}",
            refused.refused
        );
    }

    #[test]
    fn errors_shorten_to_their_name() {
        assert_eq!(short("Damaged(LeftOver)"), "Damaged");
        assert_eq!(short("NotJpeg"), "NotJpeg");
    }
}
