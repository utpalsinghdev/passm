use super::{
    operations::{run, safe_path},
    Store,
};
use std::process::{Command, Stdio};

pub fn create_secret_key() -> Result<String, String> {
    let before = list_secret_keys()?;
    let mut command = Command::new("gpg");
    command.args([
        "--no-batch",
        "--pinentry-mode",
        "ask",
        "--full-generate-key",
    ]);
    if let Ok(tty) = Command::new("tty").stdin(Stdio::inherit()).output() {
        if tty.status.success() {
            let name = String::from_utf8_lossy(&tty.stdout);
            command.env("GPG_TTY", name.trim());
        }
    }
    #[cfg(unix)]
    let interrupt = {
        use std::sync::{atomic::AtomicBool, atomic::Ordering, Arc, OnceLock};

        static DEFAULT_INTERRUPT: OnceLock<Result<Arc<AtomicBool>, String>> = OnceLock::new();
        let flag = DEFAULT_INTERRUPT
            .get_or_init(|| {
                let flag = Arc::new(AtomicBool::new(true));
                signal_hook::flag::register_conditional_default(
                    signal_hook::consts::SIGINT,
                    Arc::clone(&flag),
                )
                .map_err(|_| "Could not prepare GnuPG terminal interaction.".to_string())?;
                Ok(flag)
            })
            .as_ref()
            .map_err(Clone::clone)?;
        flag.store(false, Ordering::SeqCst);
        Arc::clone(flag)
    };
    let status = command.status();
    #[cfg(unix)]
    interrupt.store(true, std::sync::atomic::Ordering::SeqCst);
    let status =
        status.map_err(|_| "Could not start GnuPG; install gpg and try again.".to_string())?;
    if !status.success() {
        return Err("GPG key creation was canceled or failed. Review the refreshed key list before trying again.".into());
    }
    list_secret_keys()?
        .into_iter()
        .find(|key| !before.iter().any(|old| old.fingerprint == key.fingerprint))
        .map(|key| key.fingerprint)
        .ok_or_else(|| {
            "No new GPG secret key was found. You can try again or choose an existing key.".into()
        })
}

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
