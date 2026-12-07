//! Bounded image attachments: the terminal validates type, dimensions and the
//! served limits before any request, sends each pending image as one bounded
//! file part beside the text part, and holds no model endpoint or limit of its
//! own. Wire admission and limits are owned by ARBORA-A2A-R001.5.3 through
//! R001.5.8; this module carries TUIG-RUNTIME-R012.5.2 consumer behavior.
use serde_json::Value;
use std::path::Path;

/// The placeholder label ends at this many characters.
pub const MAX_LABEL_CHARS: usize = 40;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
const BASE64_ALPHABET: [u8; 64] =
    *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// One pending image. The name is a label, never a path sent to Arbora.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub media_type: &'static str,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// The typed refusal a refused attachment shows; each names its served limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentRefusal {
    Missing,
    NotRegular,
    Unreadable,
    UnsupportedType,
    CorruptHeader,
    LimitsUnavailable,
    OverPartLimit,
    OverCountLimit,
    OverRequestLimit,
}

impl AttachmentRefusal {
    // spec: TUIG-RUNTIME-R012.5.2.3
    /// The one-line notice the terminal shows for this refusal.
    pub fn notice(&self) -> String {
        let reason = match self {
            Self::Missing => "no readable file at that path",
            Self::NotRegular => "that path is not a regular file",
            Self::Unreadable => "that file cannot be read",
            Self::UnsupportedType => "only PNG, JPEG and WebP images are supported",
            Self::CorruptHeader => "that image header cannot be read",
            Self::LimitsUnavailable => "the served file-part limits are unavailable",
            Self::OverPartLimit => "the image exceeds the served per-part byte limit",
            Self::OverCountLimit => "the images exceed the served image count limit",
            Self::OverRequestLimit => "the images exceed the served request byte limit",
        };
        format!("image refused: {reason}")
    }
}

/// The file-part limits the agent card serves (ARBORA-A2A-R001.5.6). An absent
/// or malformed section parses to `None` and the image send fails closed; the
/// terminal never substitutes a limit of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentLimits {
    pub media_types: Vec<String>,
    pub max_part_bytes: usize,
    pub max_request_bytes: usize,
    pub max_images: usize,
}

impl AttachmentLimits {
    // spec: TUIG-RUNTIME-R012.5.2.3
    /// Read the served limits from an authorized Agent Card.
    pub fn from_card(card: &Value) -> Option<Self> {
        let served = card.pointer("/capabilities/fileParts")?;
        let media_types = served.get("mediaTypes")?.as_array()?;
        let mut kinds = Vec::new();
        for kind in media_types {
            kinds.push(kind.as_str()?.to_owned());
        }
        if kinds.is_empty() {
            return None;
        }
        let limit = |key: &str| {
            served
                .get(key)?
                .as_u64()?
                .try_into()
                .ok()
                .filter(|bytes: &usize| *bytes != 0)
        };
        Some(Self {
            media_types: kinds,
            max_part_bytes: limit("maxPartBytes")?,
            max_request_bytes: limit("maxRequestBytes")?,
            max_images: limit("maxImages")?,
        })
    }
}

fn be_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let mut value = [0_u8; 4];
    value.copy_from_slice(bytes.get(offset..offset + 4)?);
    Some(u32::from_be_bytes(value))
}

fn le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let mut value = [0_u8; 4];
    value.copy_from_slice(bytes.get(offset..offset + 4)?);
    Some(u32::from_le_bytes(value))
}

fn png_dimensions(bytes: &[u8]) -> Result<(u32, u32), AttachmentRefusal> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return Err(AttachmentRefusal::CorruptHeader);
    }
    let width = be_u32(bytes, 16).ok_or(AttachmentRefusal::CorruptHeader)?;
    let height = be_u32(bytes, 20).ok_or(AttachmentRefusal::CorruptHeader)?;
    if width == 0 || height == 0 {
        return Err(AttachmentRefusal::CorruptHeader);
    }
    Ok((width, height))
}

fn sof_marker(marker: u8) -> bool {
    matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
}

fn jpeg_dimensions(bytes: &[u8]) -> Result<(u32, u32), AttachmentRefusal> {
    let mut offset = 2;
    while offset + 9 < bytes.len() {
        if bytes[offset] != 0xFF {
            return Err(AttachmentRefusal::CorruptHeader);
        }
        let marker = bytes[offset + 1];
        if marker == 0xFF {
            offset += 1;
            continue;
        }
        // Standalone markers carry no segment payload.
        if marker == 0x01 || matches!(marker, 0xD0..=0xD9) {
            offset += 2;
            continue;
        }
        let length = u16::from_be_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;
        if length < 2 || offset + 2 + length > bytes.len() {
            return Err(AttachmentRefusal::CorruptHeader);
        }
        if sof_marker(marker) {
            let height = u16::from_be_bytes([bytes[offset + 5], bytes[offset + 6]]) as u32;
            let width = u16::from_be_bytes([bytes[offset + 7], bytes[offset + 8]]) as u32;
            if width == 0 || height == 0 {
                return Err(AttachmentRefusal::CorruptHeader);
            }
            return Ok((width, height));
        }
        offset += 2 + length;
    }
    Err(AttachmentRefusal::CorruptHeader)
}

fn webp_dimensions(bytes: &[u8]) -> Result<(u32, u32), AttachmentRefusal> {
    let fourcc = &bytes[12..16];
    match fourcc {
        b"VP8X" if bytes.len() >= 30 => {
            let width = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]) + 1;
            let height = u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]) + 1;
            Ok((width, height))
        }
        b"VP8L" if bytes.len() >= 25 && bytes[20] == 0x2F => {
            let value = le_u32(bytes, 21).ok_or(AttachmentRefusal::CorruptHeader)?;
            let width = (value & 0x3FFF) + 1;
            let height = ((value >> 14) & 0x3FFF) + 1;
            Ok((width, height))
        }
        b"VP8 "
            if bytes.len() >= 30 && bytes[23] == 0x9D && bytes[24] == 0x01 && bytes[25] == 0x2A =>
        {
            // The lossy frame carries the true dimensions as two little-endian
            // 14-bit fields right after the sync code.
            let width = u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF;
            let height = u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF;
            if width == 0 || height == 0 {
                return Err(AttachmentRefusal::CorruptHeader);
            }
            Ok((width as u32, height as u32))
        }
        _ => Err(AttachmentRefusal::CorruptHeader),
    }
}

fn detect(bytes: &[u8]) -> Result<(&'static str, (u32, u32)), AttachmentRefusal> {
    if bytes.starts_with(&PNG_SIGNATURE[..]) {
        return Ok(("image/png", png_dimensions(bytes)?));
    }
    if bytes.starts_with(&[0xFF, 0xD8][..]) {
        return Ok(("image/jpeg", jpeg_dimensions(bytes)?));
    }
    if bytes.len() >= 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok(("image/webp", webp_dimensions(bytes)?));
    }
    Err(AttachmentRefusal::UnsupportedType)
}

impl Attachment {
    /// Read one named regular file once and detect its image from the leading
    /// signature and header. A missing, unreadable, non-regular or unsupported
    /// file refuses and changes nothing else.
    // spec: TUIG-RUNTIME-R012.5.2.1
    pub fn from_path(path: &Path) -> Result<Self, AttachmentRefusal> {
        let metadata = std::fs::metadata(path).map_err(|_| AttachmentRefusal::Missing)?;
        if !metadata.is_file() {
            return Err(AttachmentRefusal::NotRegular);
        }
        let bytes = std::fs::read(path).map_err(|_| AttachmentRefusal::Unreadable)?;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self::from_bytes(name, bytes)
    }

    /// Detect an image carried in memory (a clipboard image or a drop); the
    /// terminal never writes these bytes to disk.
    // spec: TUIG-RUNTIME-R012.5.2.2
    pub fn from_bytes(name: String, bytes: Vec<u8>) -> Result<Self, AttachmentRefusal> {
        let (media_type, (width, height)) = detect(&bytes)?;
        Ok(Self {
            name,
            media_type,
            width,
            height,
            bytes,
        })
    }

    /// The sanitized label: control characters removed, ending at 40 characters.
    pub fn label(&self) -> String {
        self.name
            .chars()
            .filter(|character| !character.is_control())
            .take(MAX_LABEL_CHARS)
            .collect()
    }

    /// The placeholder shown when no inline graphics protocol is detected or a
    /// thumbnail decode fails: `[image: name WxH size]`.
    // spec: TUIG-RUNTIME-R012.5.2.4
    pub fn placeholder(&self) -> String {
        format!(
            "[image: {} {}x{} {}]",
            self.label(),
            self.width,
            self.height,
            format_size(self.bytes.len())
        )
    }

    /// Refuse before any request: an unsupported media type or a part over the
    /// served per-part byte limit. Unavailable limits refuse the send.
    // spec: TUIG-RUNTIME-R012.5.2.3
    pub fn check(&self, limits: Option<&AttachmentLimits>) -> Result<(), AttachmentRefusal> {
        let Some(limits) = limits else {
            return Err(AttachmentRefusal::LimitsUnavailable);
        };
        if !limits
            .media_types
            .iter()
            .any(|kind| kind == self.media_type)
        {
            return Err(AttachmentRefusal::UnsupportedType);
        }
        if self.bytes.len() > limits.max_part_bytes {
            return Err(AttachmentRefusal::OverPartLimit);
        }
        Ok(())
    }

    /// The pending group in one bounded A2A file part: standard-alphabet
    /// base64 of the image bytes with its media type.
    pub fn file_part(&self) -> Value {
        serde_json::json!({
            "kind": "file",
            "file": {
                "name": self.label(),
                "mimeType": self.media_type,
                "bytes": encode_base64(&self.bytes),
            }
        })
    }
}

/// Refuse a pending group before any request: the served image count limit and
/// the served request byte limit, then every part individually.
// spec: TUIG-RUNTIME-R012.5.2.3
pub fn check_group(
    attachments: &[Attachment],
    limits: Option<&AttachmentLimits>,
) -> Result<(), AttachmentRefusal> {
    let Some(limits) = limits else {
        return Err(AttachmentRefusal::LimitsUnavailable);
    };
    if attachments.len() > limits.max_images {
        return Err(AttachmentRefusal::OverCountLimit);
    }
    let total: usize = attachments.iter().map(|item| item.bytes.len()).sum();
    if total > limits.max_request_bytes {
        return Err(AttachmentRefusal::OverRequestLimit);
    }
    for attachment in attachments {
        attachment.check(Some(limits))?;
    }
    Ok(())
}

/// A capability query answer affirms an inline graphics protocol only when it
/// answers `OK`; a timeout, refusal or malformed answer never does. The query
/// sequence and its 200 ms timeout live at the terminal seam.
// spec: TUIG-RUNTIME-R012.5.2.4
pub fn graphics_protocol_supported(answer: Option<&str>) -> bool {
    answer.is_some_and(|answer| answer.trim() == "OK")
}

/// The notice the terminal shows when no clipboard reader is reachable.
pub const CLIPBOARD_UNAVAILABLE: &str = "clipboard image unavailable";

/// What one clipboard read carries: an image, text, or nothing reachable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardContent {
    Image(Vec<u8>),
    Text(String),
    Unreachable,
}

/// The paste-key outcome: one pending attachment, pasted text, or the
/// unavailable notice with zero attachments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardPaste {
    Attachment(Attachment),
    Text(String),
    Unavailable,
}

/// Turn one clipboard read into the paste-key outcome. An image becomes one
/// pending attachment through the same signature and header checks as a file;
/// a corrupt image refuses. The terminal never writes clipboard bytes to disk.
// spec: TUIG-RUNTIME-R012.5.2.2
pub fn paste_clipboard(content: ClipboardContent) -> Result<ClipboardPaste, AttachmentRefusal> {
    match content {
        ClipboardContent::Image(bytes) => Ok(ClipboardPaste::Attachment(Attachment::from_bytes(
            "clipboard".into(),
            bytes,
        )?)),
        ClipboardContent::Text(text) => Ok(ClipboardPaste::Text(text)),
        ClipboardContent::Unreachable => Ok(ClipboardPaste::Unavailable),
    }
}

fn format_size(bytes: usize) -> String {
    const KIB: usize = 1024;
    const MIB: usize = 1024 * 1024;
    if bytes < KIB {
        format!("{bytes} B")
    } else if bytes < MIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    }
}

/// Standard-alphabet base64 with padding; the crate adds no dependency.
pub fn encode_base64(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0] as u32,
            chunk.get(1).copied().unwrap_or(0) as u32,
            chunk.get(2).copied().unwrap_or(0) as u32,
        ];
        let group = (b[0] << 16) | (b[1] << 8) | b[2];
        encoded.push(BASE64_ALPHABET[(group >> 18) as usize & 63] as char);
        encoded.push(BASE64_ALPHABET[(group >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            encoded.push(BASE64_ALPHABET[(group >> 6) as usize & 63] as char);
        } else {
            encoded.push('=');
        }
        if chunk.len() > 2 {
            encoded.push(BASE64_ALPHABET[group as usize & 63] as char);
        } else {
            encoded.push('=');
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&PNG_SIGNATURE);
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    // spec: TUIG-RUNTIME-R012.5.2.1
    #[test]
    fn signatures_and_headers_detect_the_three_supported_images() {
        let image = Attachment::from_bytes("shot.png".into(), png(640, 480)).unwrap();
        assert_eq!(image.media_type, "image/png");
        assert_eq!((image.width, image.height), (640, 480));
        let jpeg = [
            vec![
                0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40,
            ],
            vec![0; 32],
        ]
        .concat();
        let image = Attachment::from_bytes("shot.jpg".into(), jpeg).unwrap();
        assert_eq!(image.media_type, "image/jpeg");
        assert_eq!((image.width, image.height), (64, 48));
        let mut webp = Vec::new();
        webp.extend_from_slice(b"RIFF");
        webp.extend_from_slice(&30u32.to_le_bytes());
        webp.extend_from_slice(b"WEBPVP8X");
        webp.extend_from_slice(&10u32.to_le_bytes());
        webp.extend_from_slice(&[0, 0, 0, 0]);
        webp.extend_from_slice(&[0x7F, 0x02, 0x00]);
        webp.extend_from_slice(&[0xDF, 0x01, 0x00]);
        let image = Attachment::from_bytes("shot.webp".into(), webp).unwrap();
        assert_eq!(image.media_type, "image/webp");
        assert_eq!((image.width, image.height), (640, 480));
    }

    // spec: TUIG-RUNTIME-R012.5.2.2
    #[test]
    fn unknown_signatures_and_corrupt_headers_refuse() {
        assert_eq!(
            Attachment::from_bytes("note.txt".into(), b"a pasted sentence".to_vec()),
            Err(AttachmentRefusal::UnsupportedType)
        );
        assert_eq!(
            Attachment::from_bytes("cut.png".into(), PNG_SIGNATURE.to_vec()),
            Err(AttachmentRefusal::CorruptHeader)
        );
        assert_eq!(
            Attachment::from_bytes("zero.png".into(), png(0, 480)),
            Err(AttachmentRefusal::CorruptHeader)
        );
    }

    // spec: TUIG-RUNTIME-R012.5.2.4
    #[test]
    fn placeholders_label_sizes_and_protocol_answers() {
        let image = Attachment {
            name: "sh\tot\u{1}.png".into(),
            media_type: "image/png",
            width: 640,
            height: 480,
            bytes: vec![0; 12_595],
        };
        assert_eq!(image.placeholder(), "[image: shot.png 640x480 12.3 KiB]");
        let tiny = Attachment {
            bytes: vec![0; 512],
            ..image.clone()
        };
        assert!(tiny.placeholder().ends_with("512 B]"));
        let large = Attachment {
            bytes: vec![0; 3 * 1024 * 1024 + 512 * 1024],
            ..image.clone()
        };
        assert!(large.placeholder().ends_with("3.5 MiB]"));
        let long = Attachment {
            name: "n".repeat(60),
            ..image.clone()
        };
        assert_eq!(long.label().chars().count(), MAX_LABEL_CHARS);
        assert!(graphics_protocol_supported(Some("OK")));
        assert!(graphics_protocol_supported(Some("OK\r\n")));
        assert!(!graphics_protocol_supported(None));
        assert!(!graphics_protocol_supported(Some("")));
        assert!(!graphics_protocol_supported(Some("NG")));
        assert!(!graphics_protocol_supported(Some("garbage\u{0}")));
    }

    // spec: TUIG-RUNTIME-R012.5.2.3
    #[test]
    fn served_limits_gate_every_send_and_fail_closed() {
        let limits = AttachmentLimits {
            media_types: vec!["image/png".to_owned()],
            max_part_bytes: 1024,
            max_request_bytes: 4096,
            max_images: 2,
        };
        let image = Attachment::from_bytes("shot.png".into(), png(64, 48)).unwrap();
        assert!(image.check(Some(&limits)).is_ok());
        let oversized = Attachment {
            bytes: vec![0; 1025],
            ..image.clone()
        };
        assert_eq!(
            oversized.check(Some(&limits)),
            Err(AttachmentRefusal::OverPartLimit)
        );
        assert!(
            oversized
                .check(Some(&limits))
                .err()
                .unwrap()
                .notice()
                .contains("per-part")
        );
        assert_eq!(image.check(None), Err(AttachmentRefusal::LimitsUnavailable));
        assert_eq!(
            check_group(
                &[image.clone(), image.clone(), image.clone()],
                Some(&limits),
            ),
            Err(AttachmentRefusal::OverCountLimit)
        );
        let pair = [
            Attachment {
                bytes: vec![0; 2049],
                ..image.clone()
            },
            Attachment {
                bytes: vec![0; 2049],
                ..image.clone()
            },
        ];
        assert_eq!(
            check_group(&pair, Some(&limits)),
            Err(AttachmentRefusal::OverRequestLimit)
        );
        let jpeg = Attachment {
            media_type: "image/jpeg",
            ..image.clone()
        };
        assert_eq!(
            jpeg.check(Some(&limits)),
            Err(AttachmentRefusal::UnsupportedType)
        );
        let card = json!({"capabilities": {"fileParts": {
            "mediaTypes": ["image/png"], "maxPartBytes": 1024,
            "maxRequestBytes": 4096, "maxImages": 2}}});
        assert_eq!(AttachmentLimits::from_card(&card), Some(limits));
        assert_eq!(AttachmentLimits::from_card(&json!({})), None);
        assert_eq!(
            AttachmentLimits::from_card(&json!({"capabilities": {"fileParts": {
                "mediaTypes": [], "maxPartBytes": 1,
                "maxRequestBytes": 1, "maxImages": 1}}})),
            None
        );
        assert_eq!(
            AttachmentLimits::from_card(&json!({"capabilities": {"fileParts": {
                "mediaTypes": ["image/png"], "maxPartBytes": 0,
                "maxRequestBytes": 1, "maxImages": 1}}})),
            None
        );
    }

    // spec: TUIG-RUNTIME-R012.5.2.5
    #[test]
    fn file_parts_carry_the_label_media_type_and_inline_bytes() {
        let image = Attachment::from_bytes("shot.png".into(), png(8, 8)).unwrap();
        let part = image.file_part();
        assert_eq!(part["kind"], "file");
        assert_eq!(part["file"]["mimeType"], "image/png");
        assert_eq!(part["file"]["name"], "shot.png");
        assert!(
            part["file"]["bytes"]
                .as_str()
                .unwrap()
                .starts_with("iVBORw0KGgo")
        );
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"qu"), "cXU=");
        assert_eq!(encode_base64(b"qui"), "cXVp");
        assert_eq!(encode_base64(b"quiv"), "cXVpdg==");
        assert_eq!(encode_base64(&[0xDE, 0xAD, 0xBE, 0xEF]), "3q2+7w==");
    }

    /// One RIFF WebP chunk: fourcc at 12..16, chunk size, then the payload.
    fn webp(fourcc: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(12 + payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(b"WEBP");
        bytes.extend_from_slice(fourcc);
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    // spec: TUIG-RUNTIME-R012.5.2.1
    #[test]
    fn webp_lossless_and_lossy_frames_read_their_true_dimensions() {
        // VP8L: signature 0x2F, then width-1 and height-1 in 14-bit fields.
        let lossless = webp(b"VP8L", &[0x2F, 0x7F, 0xC2, 0x77, 0x00]);
        let image = Attachment::from_bytes("shot.webp".into(), lossless).unwrap();
        assert_eq!(image.media_type, "image/webp");
        assert_eq!((image.width, image.height), (640, 480));
        // VP8: frame tag, sync code 9D 01 2A, then the true dimensions.
        let lossy = webp(
            b"VP8 ",
            &[0x30, 0x00, 0x00, 0x9D, 0x01, 0x2A, 0x80, 0x02, 0xE0, 0x01],
        );
        let image = Attachment::from_bytes("shot.webp".into(), lossy).unwrap();
        assert_eq!((image.width, image.height), (640, 480));
        // A zero dimension, an unknown fourcc and a short RIFF all refuse.
        let zero = webp(
            b"VP8 ",
            &[0x00, 0x00, 0x00, 0x9D, 0x01, 0x2A, 0x00, 0x00, 0x00, 0x00],
        );
        assert_eq!(
            Attachment::from_bytes("zero.webp".into(), zero),
            Err(AttachmentRefusal::CorruptHeader)
        );
        assert_eq!(
            Attachment::from_bytes("anim.webp".into(), webp(b"ANIM", &[0; 10])),
            Err(AttachmentRefusal::CorruptHeader)
        );
        assert_eq!(
            Attachment::from_bytes("short.riff".into(), b"RIFFshort".to_vec()),
            Err(AttachmentRefusal::UnsupportedType)
        );
    }

    // spec: TUIG-RUNTIME-R012.5.2.1
    #[test]
    fn jpeg_marker_walks_skip_standalone_segments_and_refuse_broken_ones() {
        // A stream without any SOF never yields dimensions.
        assert_eq!(
            Attachment::from_bytes("eoi.jpg".into(), vec![0xFF, 0xD8, 0xFF, 0xD9]),
            Err(AttachmentRefusal::CorruptHeader)
        );
        // A byte that is not a marker prefix refuses.
        assert_eq!(
            Attachment::from_bytes(
                "broken.jpg".into(),
                vec![
                    0xFF, 0xD8, 0x00, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40, 0x00
                ]
            ),
            Err(AttachmentRefusal::CorruptHeader)
        );
        // Standalone markers (TEM, RSTn) carry no payload and are skipped.
        let mut standalone = vec![0xFF, 0xD8, 0xFF, 0x01];
        standalone.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40]);
        while standalone.len() < 23 {
            standalone.push(0);
        }
        let image = Attachment::from_bytes("shot.jpg".into(), standalone).unwrap();
        assert_eq!((image.width, image.height), (64, 48));
        // A duplicated 0xFF pad byte before the marker is consumed.
        let mut padded = vec![0xFF, 0xD8, 0xFF, 0xFF];
        padded.extend_from_slice(&[0xC0, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40]);
        while padded.len() < 22 {
            padded.push(0);
        }
        let image = Attachment::from_bytes("shot.jpg".into(), padded).unwrap();
        assert_eq!((image.width, image.height), (64, 48));
        // A segment length below two and a truncated segment both refuse.
        assert_eq!(
            Attachment::from_bytes(
                "tiny.jpg".into(),
                vec![
                    0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x01, 0x08, 0x00, 0x30, 0x00, 0x40, 0x00
                ]
            ),
            Err(AttachmentRefusal::CorruptHeader)
        );
        assert_eq!(
            Attachment::from_bytes(
                "cut.jpg".into(),
                vec![
                    0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40, 0x00
                ]
            ),
            Err(AttachmentRefusal::CorruptHeader)
        );
    }

    // spec: TUIG-RUNTIME-R012.5.2.1
    #[test]
    fn png_zero_height_refuses_and_malformed_served_limits_fail_closed() {
        assert_eq!(
            Attachment::from_bytes("zero.png".into(), png(640, 0)),
            Err(AttachmentRefusal::CorruptHeader)
        );
        assert_eq!(
            AttachmentLimits::from_card(&json!({"capabilities": {"fileParts": {
                "mediaTypes": "image/png", "maxPartBytes": 1,
                "maxRequestBytes": 1, "maxImages": 1}}})),
            None
        );
        // An empty pending group passes the served group checks.
        assert!(
            check_group(
                &[],
                Some(&AttachmentLimits {
                    media_types: vec!["image/png".to_owned()],
                    max_part_bytes: 1,
                    max_request_bytes: 1,
                    max_images: 1,
                })
            )
            .is_ok()
        );
    }
}
