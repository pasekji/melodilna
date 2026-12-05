//! Offering a git commit after a session. Nothing is forced: no repository
//! or no git means no question.

use std::path::Path;
use std::process::Command;

/// Is `root` the top of a git repository (or inside one)?
pub fn is_repository(root: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|out| out.status.success())
}

/// Files with changes, as `git status --porcelain` lines.
pub fn changes(root: &Path) -> Vec<String> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain", "--", "."])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// Adds everything in the data folder and commits it. Only the data folder
/// is committed, even when it lies inside a bigger repository with other
/// staged changes.
pub fn commit_all(root: &Path, message: &str) -> Result<(), String> {
    let add = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["add", "-A", "--", "."])
        .output()
        .map_err(|e| trf!("git nejde spustit: {e}", "git can't be started: {e}"))?;
    if !add.status.success() {
        return Err(String::from_utf8_lossy(&add.stderr).trim().to_string());
    }
    let commit = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["commit", "-q", "-m", message, "--", "."])
        .output()
        .map_err(|e| trf!("git nejde spustit: {e}", "git can't be started: {e}"))?;
    if commit.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&commit.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&commit.stdout).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(root: &Path, args: &[&str]) -> bool {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .is_ok_and(|o| o.status.success())
    }

    #[test]
    fn commit_in_a_fresh_repository() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(!is_repository(root) || root.join(".git").exists());
        if !git(root, &["init", "-q"]) {
            // No git on this machine: nothing to test.
            return;
        }
        git(root, &["config", "user.email", "test@example.com"]);
        git(root, &["config", "user.name", "Test"]);
        assert!(is_repository(root));
        assert!(changes(root).is_empty());
        std::fs::write(root.join("a.txt"), "x").unwrap();
        assert_eq!(changes(root).len(), 1);
        commit_all(root, "Melodílna: test").unwrap();
        assert!(changes(root).is_empty());
    }

    #[test]
    fn commit_stays_inside_the_data_folder() {
        let dir = tempfile::tempdir().unwrap();
        let outer = dir.path();
        if !git(outer, &["init", "-q"]) {
            return;
        }
        git(outer, &["config", "user.email", "test@example.com"]);
        git(outer, &["config", "user.name", "Test"]);
        // Something else in the bigger repository is staged, but not ours to commit.
        std::fs::write(outer.join("other.txt"), "x").unwrap();
        git(outer, &["add", "other.txt"]);
        let data = outer.join("melodilna");
        std::fs::create_dir(&data).unwrap();
        std::fs::write(data.join("song.cho"), "x").unwrap();
        commit_all(&data, "Melodílna: test").unwrap();
        assert!(changes(&data).is_empty());
        let still_staged = Command::new("git")
            .arg("-C")
            .arg(outer)
            .args(["diff", "--cached", "--name-only"])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&still_staged.stdout).trim(),
            "other.txt"
        );
    }
}
