use super::{
    operations::{clear_git_context, run, safe_path},
    Revision, Store,
};
use std::ffi::OsString;
use std::process::Command;

impl Store {
    pub(super) fn git(&self) -> Result<Command, String> {
        self.ensure_initialized()?;
        safe_path(&self.root.join(".git"))?;
        if !self.root.join(".git").is_dir() {
            return Err("This store has no Git history.".into());
        }
        let mut command = Command::new("git");
        clear_git_context(&mut command);
        command
            .arg("--no-pager")
            .arg("-C")
            .arg(&self.root)
            .env("GIT_LITERAL_PATHSPECS", "1");
        Ok(command)
    }

    pub fn revisions(&self, text: &str) -> Result<Vec<Revision>, String> {
        let (mut native, _) = self.entry_path(text)?;
        native.push(".gpg");
        let output = run(
            self.git()?
                .args(["log", "--format=%H%x00%s", "--"])
                .arg(native),
            None,
        )?;
        Ok(String::from_utf8_lossy(&output)
            .lines()
            .filter_map(|line| {
                let (commit, summary) = line.split_once('\0')?;
                Some(Revision {
                    commit: commit.into(),
                    summary: summary.chars().filter(|c| !c.is_control()).collect(),
                })
            })
            .collect())
    }

    pub fn restore_revision(&mut self, text: &str, revision: &str) -> Result<(), String> {
        if !matches!(revision.len(), 40 | 64)
            || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("Invalid Git revision.".into());
        }
        if !self
            .revisions(text)?
            .iter()
            .any(|item| item.commit == revision)
        {
            return Err("Select a revision from this entry's history.".into());
        }
        let (native, _) = self.entry_path(text)?;
        let mut object = OsString::from(revision);
        object.push(":");
        object.push(native);
        object.push(".gpg");
        let encrypted = run(self.git()?.args(["cat-file", "blob"]).arg(object), None)?;
        let plaintext = run(
            Command::new("gpg").args(["--quiet", "--decrypt"]),
            Some(&encrypted),
        )?;
        self.replace(text, &plaintext)
    }
}
