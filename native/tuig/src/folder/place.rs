//! Paths inside of the folder, and reads and writes that can not leave it.
use aws_lc_rs::digest::{SHA256, digest};
use std::fmt::Write as _;
use std::io::{ErrorKind, Write as _};
use std::path::{Component, Path, PathBuf};

/// The largest text file that is read or written in one step.
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// Why the folder refused a step, in the words that Arbora knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    OutsideFolder,
    NotFound,
    NotText,
    TooLarge,
    FileChanged,
    Denied,
    NotGranted,
    OutcomeUnknown,
}

impl Refused {
    pub fn reason(self) -> &'static str {
        match self {
            Self::OutsideFolder => "PATH_OUTSIDE_ROOT",
            Self::NotFound => "NOT_FOUND",
            Self::NotText => "NOT_TEXT",
            Self::TooLarge => "REQUEST_LIMIT",
            Self::FileChanged => "FILE_CHANGED",
            Self::Denied => "APPROVAL_DENIED",
            Self::NotGranted => "CAPABILITY_NOT_GRANTED",
            Self::OutcomeUnknown => "OUTCOME_UNKNOWN",
        }
    }
}

/// The digest by which Arbora names the text that a change starts from.
pub fn text_digest(text: &str) -> String {
    let mut name = String::from("sha256:");
    for byte in digest(&SHA256, text.as_bytes()).as_ref() {
        let _ = write!(name, "{byte:02x}");
    }
    name
}

/// One folder, with every link in its own path resolved.
#[derive(Clone, Debug)]
pub struct Place {
    root: PathBuf,
}

impl Place {
    pub fn new(root: &Path) -> Result<Self, Refused> {
        let root = root.canonicalize().map_err(|_| Refused::NotFound)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where `path` really is, also when it does not exist yet.
    ///
    /// The deepest part that exists is resolved with its links and has to be inside; the
    /// rest is plain names. A link that leads to nothing is refused.
    pub fn target(&self, path: &str) -> Result<PathBuf, Refused> {
        if path.is_empty() || path.chars().any(char::is_control) {
            return Err(Refused::OutsideFolder);
        }
        let wanted = self.root.join(path);
        let mut there = wanted.as_path();
        let mut rest = Vec::new();
        while there.symlink_metadata().is_err() {
            rest.push(there.file_name().ok_or(Refused::OutsideFolder)?);
            there = there.parent().ok_or(Refused::OutsideFolder)?;
        }
        let mut real = there.canonicalize().map_err(|_| Refused::OutsideFolder)?;
        real.extend(rest.iter().rev());
        let plain = real.components().all(|part| part != Component::ParentDir);
        if plain && real.starts_with(&self.root) {
            Ok(real)
        } else {
            Err(Refused::OutsideFolder)
        }
    }

    /// The name of a path as a person reads it: relative to the folder.
    pub fn name(&self, path: &Path) -> String {
        let inside = path.strip_prefix(&self.root).unwrap_or(path);
        inside.to_string_lossy().into_owned()
    }

    /// The text of a file, or `None` when there is no such file.
    pub fn text(&self, target: &Path) -> Result<Option<String>, Refused> {
        let about = match std::fs::metadata(target) {
            Ok(about) => about,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Refused::OutsideFolder),
        };
        if !about.is_file() {
            return Err(Refused::NotText);
        }
        if about.len() > MAX_FILE_BYTES {
            return Err(Refused::TooLarge);
        }
        let bytes = std::fs::read(target).map_err(|_| Refused::OutsideFolder)?;
        let text = String::from_utf8(bytes).map_err(|_| Refused::NotText)?;
        if text.contains('\0') {
            return Err(Refused::NotText);
        }
        Ok(Some(text))
    }

    /// Put `text` in the place of `before`, whole or not at all.
    ///
    /// `before` is what the person saw. Any other present text refuses the write.
    pub fn replace(&self, target: &Path, before: Option<&str>, text: &str) -> Result<(), Refused> {
        // The way to the file can have changed while the person was reading.
        let again = self.target(&target.to_string_lossy())?;
        if again != target {
            return Err(Refused::OutsideFolder);
        }
        if self.text(target)?.as_deref() != before {
            return Err(Refused::FileChanged);
        }
        let parent = target.parent().ok_or(Refused::OutsideFolder)?;
        std::fs::create_dir_all(parent).map_err(|_| Refused::Denied)?;
        self.swap(parent, target, text)
            .map_err(|_| Refused::OutcomeUnknown)
    }

    fn swap(&self, parent: &Path, target: &Path, text: &str) -> std::io::Result<()> {
        let mut name = target.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".tuig-{}", std::process::id()));
        let draft = parent.join(name);
        let written = (|| {
            let mut file = std::fs::File::create_new(&draft)?;
            file.write_all(text.as_bytes())?;
            if let Ok(about) = std::fs::metadata(target) {
                file.set_permissions(about.permissions())?;
            }
            file.sync_all()?;
            std::fs::rename(&draft, target)
        })();
        if written.is_err() {
            let _ = std::fs::remove_file(&draft);
        }
        written
    }
}
