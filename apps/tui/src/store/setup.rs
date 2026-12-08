use super::{
    operations::{run, safe_path},
    Store,
};
use std::process::Command;

impl Store {
    pub fn initialize(&mut self, fingerprint: &str, git: bool) -> Result<(), String> {
        safe_path(&self.root)?;
        if self.is_initialized() {
            return Err("The store is already initialized.".into());
        }
        if !matches!(fingerprint.len(), 40 | 64)
            || !fingerprint.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Select a full GPG key fingerprint.".into());
        }
        safe_path(&self.root.join(".gpg-id"))?;
        safe_path(&self.root.join(".gpg-id.sig"))?;
        run(self.pass_command().args(["init", "--", fingerprint]), None)?;
        if git {
            run(self.pass_command().args(["git", "init"]), None).map_err(|_| {
                "Store initialized, but Git history could not be initialized.".to_string()
            })?;
        }
        Ok(())
    }
}

pub fn list_secret_keys() -> Result<Vec<super::SecretKey>, String> {
    let bytes = run(
        Command::new("gpg").args(["--batch", "--with-colons", "--list-secret-keys"]),
        None,
    )?;
    let mut keys: Vec<super::SecretKey> = Vec::new();
    let mut primary = false;
    for line in String::from_utf8_lossy(&bytes).lines() {
        let fields: Vec<_> = line.split(':').collect();
        match fields.first().copied() {
            Some("sec") => primary = true,
            Some("ssb") => primary = false,
            Some("fpr") if primary => {
                if let Some(fingerprint) = fields.get(9) {
                    keys.push(super::SecretKey {
                        fingerprint: fingerprint.to_string(),
                        user_id: String::new(),
                    });
                    primary = false;
                }
            }
            Some("uid") => {
                if let (Some(key), Some(uid)) = (keys.last_mut(), fields.get(9)) {
                    if key.user_id.is_empty() {
                        key.user_id = uid.chars().filter(|c| !c.is_control()).collect();
                    }
                }
            }
            _ => (),
        }
    }
    Ok(keys)
}
