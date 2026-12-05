//! The Melodílna data folder: finding it and its layout.

use std::path::{Path, PathBuf};

/// Shared settings file; its presence marks the data folder.
pub const SETTINGS_FILE: &str = "melodilna.toml";
/// Per-machine settings file.
pub const LOCAL_FILE: &str = "mistni.toml";
/// Environment variable that points to the data folder.
pub const HOME_VAR: &str = "MELODILNA_HOME";

/// How the data folder was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundBy {
    /// `melodilna.toml` in the current directory or a parent.
    SettingsFile,
    /// The `MELODILNA_HOME` environment variable.
    EnvVar,
    /// The default `~/melodilna`.
    HomeDefault,
}

/// Finds the data folder: `melodilna.toml` in `cwd` or its parents, then
/// `MELODILNA_HOME`, then `~/melodilna`. The returned folder may not exist yet.
pub fn find_root(
    cwd: &Path,
    env_home: Option<PathBuf>,
    user_home: Option<PathBuf>,
) -> Option<(PathBuf, FoundBy)> {
    for dir in cwd.ancestors() {
        if dir.join(SETTINGS_FILE).is_file() {
            return Some((dir.to_path_buf(), FoundBy::SettingsFile));
        }
    }
    if let Some(path) = env_home.filter(|p| !p.as_os_str().is_empty()) {
        return Some((path, FoundBy::EnvVar));
    }
    user_home.map(|home| (home.join("melodilna"), FoundBy::HomeDefault))
}

/// Finds the data folder using the real environment.
pub fn find_root_from_env() -> Option<(PathBuf, FoundBy)> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let env_home = std::env::var_os(HOME_VAR).map(PathBuf::from);
    find_root(&cwd, env_home, user_home_dir())
}

/// The user's home directory from `HOME` (or `USERPROFILE` on Windows).
pub fn user_home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_file_in_parent_wins() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(SETTINGS_FILE), "").unwrap();
        let nested = dir.path().join("pisne/neco");
        std::fs::create_dir_all(&nested).unwrap();
        let (root, by) = find_root(&nested, Some("/jinde".into()), Some("/home/x".into())).unwrap();
        assert_eq!(root, dir.path());
        assert_eq!(by, FoundBy::SettingsFile);
    }

    #[test]
    fn env_var_then_home() {
        let dir = tempfile::tempdir().unwrap();
        let (root, by) =
            find_root(dir.path(), Some("/jinde".into()), Some("/home/x".into())).unwrap();
        assert_eq!((root, by), (PathBuf::from("/jinde"), FoundBy::EnvVar));
        let (root, by) = find_root(dir.path(), None, Some("/home/x".into())).unwrap();
        assert_eq!(
            (root, by),
            (PathBuf::from("/home/x/melodilna"), FoundBy::HomeDefault)
        );
        assert!(find_root(dir.path(), None, None).is_none());
    }
}
