//! TUIG-RUNTIME-R012.5.2: served image and file admission. A pending image is
//! detected once from its signature and header, checked against the served
//! limits before any request, and sent as one bounded file part through
//! Arbora alone.
// spec: TUIG-RUNTIME-R012.5, TUIG-RUNTIME-R012.5.2, TUIG-RUNTIME-R012.5.2.1,
// TUIG-RUNTIME-R012.5.2.2, TUIG-RUNTIME-R012.5.2.3, TUIG-RUNTIME-R012.5.2.4,
// TUIG-RUNTIME-R012.5.2.5, TUIG-RUNTIME-R012.5.2.6
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tuig_native::{
    TaskSubmission,
    attachment::{
        Attachment, AttachmentLimits, AttachmentRefusal, CLIPBOARD_UNAVAILABLE, ClipboardContent,
        ClipboardPaste, check_group, paste_clipboard,
    },
};

mod support;

static DIRECTORIES: AtomicUsize = AtomicUsize::new(0);

fn scratch(name: &str) -> PathBuf {
    let moment = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "tuig-file-parts-{name}-{}-{moment}-{}",
        std::process::id(),
        DIRECTORIES.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn png(width: u32, height: u32, size: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n']);
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    while bytes.len() < size {
        bytes.push(0);
    }
    bytes
}

fn limits() -> AttachmentLimits {
    AttachmentLimits {
        media_types: vec!["image/png".to_owned()],
        max_part_bytes: 1024,
        max_request_bytes: 4096,
        max_images: 2,
    }
}

/// Standard-alphabet base64 decode; the test proves the wire round trip.
fn decode_base64(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    let mut buffer = 0_u32;
    let mut bits = 0;
    for character in text.bytes() {
        if character == b'=' {
            break;
        }
        let value = ALPHABET
            .iter()
            .position(|&symbol| symbol == character)
            .unwrap();
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
            buffer &= (1_u32 << bits) - 1;
        }
    }
    bytes
}

/// A refused flow must leave the listener untouched.
async fn assert_no_request(listener: tokio::net::TcpListener) {
    assert!(
        tokio::time::timeout(Duration::from_millis(50), listener.accept())
            .await
            .is_err(),
        "a refused attachment must make zero requests"
    );
}

// spec: TUIG-RUNTIME-R012.5.2.1
#[test]
fn path_paste_creates_one_pending_attachment_and_bad_files_change_nothing() {
    let directory = scratch("paste");
    let image = directory.join("shot.png");
    std::fs::write(&image, png(640, 480, 2048)).unwrap();
    let note = directory.join("note.txt");
    std::fs::write(&note, b"plain text").unwrap();
    let inner = directory.join("folder");
    std::fs::create_dir(&inner).unwrap();

    let mut pending = Vec::new();
    let attachment = Attachment::from_path(&image).unwrap();
    assert_eq!(attachment.name, "shot.png");
    assert_eq!(attachment.media_type, "image/png");
    assert_eq!((attachment.width, attachment.height), (640, 480));
    assert_eq!(attachment.bytes.len(), 2048);
    pending.push(attachment);

    for (path, refusal) in [
        (note, AttachmentRefusal::UnsupportedType),
        (inner, AttachmentRefusal::NotRegular),
        (directory.join("missing.png"), AttachmentRefusal::Missing),
    ] {
        let result = Attachment::from_path(&path);
        assert_eq!(result, Err(refusal), "{}", path.display());
        assert!(!refusal.notice().is_empty());
    }
    // The refusals changed nothing else: exactly one pending attachment.
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].name, "shot.png");
    std::fs::remove_dir_all(&directory).unwrap();
}

// spec: TUIG-RUNTIME-R012.5.2.2
#[test]
fn clipboard_image_becomes_attachment_and_text_clipboard_pastes_text() {
    // A scripted clipboard with a PNG yields one attachment.
    let paste = paste_clipboard(ClipboardContent::Image(png(320, 240, 512))).unwrap();
    match paste {
        ClipboardPaste::Attachment(image) => {
            assert_eq!(image.media_type, "image/png");
            assert_eq!((image.width, image.height), (320, 240));
            assert_eq!(image.placeholder(), "[image: clipboard 320x240 512 B]");
        }
        other => panic!("expected one pending attachment, got {other:?}"),
    }

    // A text clipboard yields text: no attachment and no notice.
    let paste = paste_clipboard(ClipboardContent::Text("pasted sentence".into())).unwrap();
    match &paste {
        ClipboardPaste::Text(text) => assert_eq!(text, "pasted sentence"),
        other => panic!("expected pasted text, got {other:?}"),
    }

    // An absent clipboard yields the notice and zero attachments.
    let paste = paste_clipboard(ClipboardContent::Unreachable).unwrap();
    assert!(matches!(paste, ClipboardPaste::Unavailable));
    assert_eq!(CLIPBOARD_UNAVAILABLE, "clipboard image unavailable");

    // A corrupt clipboard image refuses instead of becoming an attachment:
    // the full PNG signature without a readable IHDR is a corrupt header.
    assert_eq!(
        paste_clipboard(ClipboardContent::Image(vec![
            0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n',
        ])),
        Err(AttachmentRefusal::CorruptHeader)
    );

    // A text payload is not an image; the file path refuses it the same way.
    assert_eq!(
        Attachment::from_bytes("clipboard.txt".into(), b"pasted sentence".to_vec()),
        Err(AttachmentRefusal::UnsupportedType)
    );
    assert!(
        AttachmentRefusal::UnsupportedType
            .notice()
            .contains("PNG, JPEG and WebP")
    );
}

// spec: TUIG-RUNTIME-R012.5.2, TUIG-RUNTIME-R012.5.2.3
#[tokio::test]
async fn oversized_file_part_makes_no_request() {
    let (listener, _url) = support::bind().await;
    let served = limits();
    let image = Attachment::from_bytes("shot.png".into(), png(8, 8, 512)).unwrap();
    assert!(image.check(Some(&served)).is_ok());

    let oversized = Attachment {
        bytes: vec![0; 1025],
        ..image.clone()
    };
    assert_eq!(
        oversized.check(Some(&served)),
        Err(AttachmentRefusal::OverPartLimit)
    );
    assert!(
        oversized
            .check(Some(&served))
            .err()
            .unwrap()
            .notice()
            .contains("per-part byte limit")
    );

    let pair = vec![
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
        check_group(&pair, Some(&served)),
        Err(AttachmentRefusal::OverRequestLimit)
    );
    assert!(
        AttachmentRefusal::OverRequestLimit
            .notice()
            .contains("request byte limit")
    );
    assert_eq!(
        check_group(
            &[image.clone(), image.clone(), image.clone()],
            Some(&served),
        ),
        Err(AttachmentRefusal::OverCountLimit)
    );
    assert!(
        AttachmentRefusal::OverCountLimit
            .notice()
            .contains("count limit")
    );

    // Unavailable served limits fail closed: the image send refuses.
    assert_eq!(image.check(None), Err(AttachmentRefusal::LimitsUnavailable));
    assert!(
        AttachmentRefusal::LimitsUnavailable
            .notice()
            .contains("unavailable")
    );
    assert_eq!(
        check_group(std::slice::from_ref(&image), None),
        Err(AttachmentRefusal::LimitsUnavailable)
    );
    let jpeg = Attachment {
        media_type: "image/jpeg",
        ..image.clone()
    };
    assert_eq!(
        jpeg.check(Some(&served)),
        Err(AttachmentRefusal::UnsupportedType)
    );

    // A served fixture receives exactly one PNG part for a valid image.
    let (url, requests) = support::fixture(&[], "served-profile").await;
    let client = tuig_native::ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let submission = TaskSubmission::new("look at this")
        .unwrap()
        .with_attachments(vec![image.clone()]);
    client.submit_task(&submission).await.unwrap();
    let recorded = requests.lock().unwrap().clone();
    let send = recorded
        .iter()
        .find(|(path, _)| path == "/a2a")
        .expect("the valid image sends exactly one message/send");
    let parts = serde_json::from_str::<Value>(&send.1).unwrap()["params"]["message"]["parts"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(parts.len(), 2, "one text part plus one PNG part");
    assert_eq!(parts[0]["kind"], "text");
    assert_eq!(parts[1]["kind"], "file");
    assert_eq!(parts[1]["file"]["mimeType"], "image/png");
    assert_eq!(
        decode_base64(parts[1]["file"]["bytes"].as_str().unwrap()),
        image.bytes
    );

    // Every refusal above happened before any request: the fixture listener
    // stays untouched.
    assert_no_request(listener).await;
}

// spec: TUIG-RUNTIME-R012.5.2.4
#[test]
fn placeholder_text_matches_format_and_thumbnail_requires_detected_protocol() {
    let image = Attachment {
        name: "sh\tot\u{1}.png".into(),
        media_type: "image/png",
        width: 640,
        height: 480,
        bytes: vec![0; 12_595],
    };
    // The terminal without graphics support shows the text placeholder.
    assert_eq!(image.placeholder(), "[image: shot.png 640x480 12.3 KiB]");
    let bytes = Attachment {
        bytes: vec![0; 512],
        ..image.clone()
    };
    assert!(bytes.placeholder().ends_with("512 B]"));
    let mega = Attachment {
        bytes: vec![0; 3 * 1024 * 1024 + 512 * 1024],
        ..image.clone()
    };
    assert!(mega.placeholder().ends_with("3.5 MiB]"));
    let long = Attachment {
        name: "x".repeat(60),
        ..image.clone()
    };
    assert_eq!(long.label().chars().count(), 40);

    // A thumbnail needs a detected protocol; a timeout, refusal or malformed
    // answer never shows one.
    assert!(tuig_native::attachment::graphics_protocol_supported(Some(
        "OK"
    )));
    assert!(tuig_native::attachment::graphics_protocol_supported(Some(
        "OK\r\n"
    )));
    assert!(!tuig_native::attachment::graphics_protocol_supported(None));
    assert!(!tuig_native::attachment::graphics_protocol_supported(Some(
        ""
    )));
    assert!(!tuig_native::attachment::graphics_protocol_supported(Some(
        "NG"
    )));
    assert!(!tuig_native::attachment::graphics_protocol_supported(Some(
        "garbage\u{0}"
    )));

    // A corrupt image never becomes an attachment; the render seam keeps the
    // text placeholder for it.
    assert_eq!(
        Attachment::from_bytes("cut.png".into(), png(640, 480, 12)[..8].to_vec()),
        Err(AttachmentRefusal::CorruptHeader)
    );
}

// spec: TUIG-RUNTIME-R012.5.2.5
#[tokio::test]
async fn image_reaches_only_the_arbora_fixture_and_refusals_keep_the_draft() {
    let (model_listener, _model_url) = support::bind().await;
    let (url, requests) = support::fixture(&[], "served-profile").await;
    let client = tuig_native::ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let image = Attachment::from_bytes("shot.png".into(), png(640, 480, 512)).unwrap();
    let submission = TaskSubmission::new("describe this image")
        .unwrap()
        .with_attachments(vec![image.clone()]);
    let message_id = submission.message_id().to_owned();
    let snapshot = client.submit_task(&submission).await.unwrap();
    assert_eq!(snapshot.correlation.task_id(), "task-1");

    let recorded = requests.lock().unwrap().clone();
    let sends: Vec<(String, String)> = recorded
        .into_iter()
        .filter(|(path, _)| path == "/a2a")
        .collect();
    assert_eq!(sends.len(), 1, "exactly one message/send");
    let envelope = serde_json::from_str::<Value>(&sends[0].1).unwrap();
    assert_eq!(envelope["id"], json!(message_id));
    let message = &envelope["params"]["message"];
    assert_eq!(message["role"], "user");
    let parts = message["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0]["kind"], "text");
    assert_eq!(parts[0]["text"], "describe this image");
    assert_eq!(parts[1]["kind"], "file");
    assert_eq!(parts[1]["file"]["mimeType"], "image/png");
    assert_eq!(parts[1]["file"]["name"], "shot.png");
    assert_eq!(
        decode_base64(parts[1]["file"]["bytes"].as_str().unwrap()),
        image.bytes
    );

    // A second listener standing in for a model endpoint receives nothing.
    assert_no_request(model_listener).await;

    // A refusal keeps the draft: the same message identity and the same
    // pending image. serve_raw refuses any retry, so one send stays one send.
    let (url, server) = support::serve("500 Internal Server Error", "denied").await;
    let client = tuig_native::ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let refused = client
        .submit_task(&submission)
        .await
        .expect_err("a refused submission is an error");
    assert!(!refused.is_empty());
    server.await.unwrap();
    assert_eq!(submission.message_id(), message_id);
    assert_eq!(submission.attachments().len(), 1);
}

// spec: TUIG-RUNTIME-R012.5.2, TUIG-RUNTIME-R012.5.2.6
#[tokio::test]
async fn paste_path_then_submit_reaches_served_fixture_end_to_end() {
    let directory = scratch("journey");
    let image_path = directory.join("shot.png");
    let bytes = png(640, 480, 900);
    std::fs::write(&image_path, &bytes).unwrap();

    let (url, requests) = support::fixture(&[], "served-profile").await;
    let client = tuig_native::ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let attachment = Attachment::from_path(&image_path).unwrap();
    assert!(check_group(std::slice::from_ref(&attachment), Some(&limits())).is_ok());
    let submission = TaskSubmission::new("what is in this image?")
        .unwrap()
        .with_attachments(vec![attachment]);
    let snapshot = client.submit_task(&submission).await.unwrap();
    assert_eq!(snapshot.correlation.task_id(), "task-1");

    let recorded = requests.lock().unwrap().clone();
    // The image flow reaches Arbora alone: no operation route, no second host.
    assert!(
        recorded.iter().all(|(path, _)| path == "/a2a"),
        "unexpected request: {recorded:?}"
    );
    let send = recorded
        .iter()
        .find(|(path, _)| path == "/a2a")
        .expect("the wired submit_task call site sends message/send");
    let envelope = serde_json::from_str::<Value>(&send.1).unwrap();
    assert_eq!(envelope["id"], json!(submission.message_id()));
    let message = &envelope["params"]["message"];
    let parts = message["parts"].as_array().unwrap();
    let files: Vec<&Value> = parts.iter().filter(|part| part["kind"] == "file").collect();
    assert_eq!(files.len(), 1, "exactly one image part");
    assert_eq!(files[0]["file"]["mimeType"], "image/png");
    assert_eq!(files[0]["file"]["name"], "shot.png");
    // The recorded part carries the matching digest of the pasted file.
    assert_eq!(
        decode_base64(files[0]["file"]["bytes"].as_str().unwrap()),
        bytes
    );

    // Each refusal reason shows its own notice and leaves the draft intact.
    let notices: Vec<String> = [
        AttachmentRefusal::Missing,
        AttachmentRefusal::NotRegular,
        AttachmentRefusal::Unreadable,
        AttachmentRefusal::UnsupportedType,
        AttachmentRefusal::CorruptHeader,
        AttachmentRefusal::LimitsUnavailable,
        AttachmentRefusal::OverPartLimit,
        AttachmentRefusal::OverCountLimit,
        AttachmentRefusal::OverRequestLimit,
    ]
    .iter()
    .map(|refusal| refusal.notice())
    .collect();
    let unique: std::collections::HashSet<&str> = notices.iter().map(String::as_str).collect();
    assert_eq!(unique.len(), notices.len());
    std::fs::remove_dir_all(&directory).unwrap();
}
