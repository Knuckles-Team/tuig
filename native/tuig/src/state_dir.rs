//! The small files that this program keeps for itself, readable by its person only.
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// Where they are by the environment, or `None` when the person has no home here.
pub fn state_dir(variable: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let named = |name: &str| variable(name).map(PathBuf::from);
    let base = named("XDG_STATE_HOME")
        .filter(|path| path.is_absolute())
        .or_else(|| Some(named("HOME")?.join(".local/state")))?;
    Some(base.join("tuig"))
}

/// Where an arbora without a sign-in on this machine puts the secrets of its person.
pub fn access_dir(variable: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let named = |name: &str| variable(name).map(PathBuf::from);
    let base = named("XDG_DATA_HOME")
        .filter(|path| path.is_absolute())
        .or_else(|| Some(named("HOME")?.join(".local/share")))?;
    Some(base.join("arbora/access"))
}

/// The secret there for the arbora at `port`, when only this person can read it.
pub fn local_secret(access: &Path, port: u16) -> Option<String> {
    let file = access.join(format!("secret-{port}"));
    let about = std::fs::symlink_metadata(&file).ok()?;
    let own = about.is_file()
        && about.uid() == rustix::process::getuid().as_raw()
        && about.mode() & 0o077 == 0;
    let text = own.then(|| std::fs::read_to_string(&file).ok())??;
    Some(text.trim().to_owned()).filter(|secret| !secret.is_empty())
}

/// Put a file in place whole or not at all.
pub fn keep(path: &Path, text: &str) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let draft = path.with_extension(format!("{}.new", std::process::id()));
    let _ = std::fs::remove_file(&draft);
    let mut file = std::fs::File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&draft)?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| std::fs::rename(&draft, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&draft);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // spec: TUIG-RUNTIME-R032
    #[test]
    fn a_local_secret_counts_only_when_nobody_else_can_read_it() {
        let base = std::env::temp_dir().join(format!("tuig-secret-{}", std::process::id()));
        let file = base.join("arbora/access/secret-81");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "one\n").unwrap();
        let variable =
            |name: &str| (name == "XDG_DATA_HOME").then(|| base.clone().into_os_string());
        let access = access_dir(variable).unwrap();
        let with = |mode| {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
            local_secret(&access, 81)
        };
        assert_eq!(with(0o600).as_deref(), Some("one"));
        assert_eq!(with(0o644), None);
        assert_eq!(local_secret(&access, 82), None);
        std::fs::remove_dir_all(&base).unwrap();
    }
}
