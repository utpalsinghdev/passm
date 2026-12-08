use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use super::name::printable_path;

#[derive(Debug, PartialEq, Eq)]
pub enum DiscoveryError {
    NoHomeDirectory,
    Missing(PathBuf),
    NotInitialized(PathBuf),
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiscoveryError::NoHomeDirectory => write!(
                formatter,
                "could not find your home directory. Set PASSWORD_STORE_DIR to your password store, or run `pass init <gpg-id>` to create one."
            ),
            DiscoveryError::Missing(path) => write!(
                formatter,
                "no password store found at {}. Run `pass init <gpg-id>` to create one, then start passm again.",
                printable_path(path)
            ),
            DiscoveryError::NotInitialized(path) => write!(
                formatter,
                "{} has no .gpg-id file, so it is not an initialized password store. Run `pass init <gpg-id>` to set it up, then start passm again.",
                printable_path(path)
            ),
        }
    }
}

pub fn resolve_dir(env_value: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    match env_value {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => home.map(|home| home.join(".password-store")),
    }
}

pub fn find_initialized(
    env_value: Option<OsString>,
    home: Option<PathBuf>,
) -> Result<PathBuf, DiscoveryError> {
    let root = resolve_dir(env_value, home).ok_or(DiscoveryError::NoHomeDirectory)?;
    if !root.is_dir() {
        return Err(DiscoveryError::Missing(root));
    }
    if !root.join(".gpg-id").is_file() {
        return Err(DiscoveryError::NotInitialized(root));
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_password_store_dir_when_set() {
        let resolved = resolve_dir(
            Some(OsString::from("/srv/store")),
            Some(PathBuf::from("/home/me")),
        );
        assert_eq!(resolved, Some(PathBuf::from("/srv/store")));
    }

    #[test]
    fn falls_back_to_home_when_unset_or_empty() {
        let expected = Some(PathBuf::from("/home/me/.password-store"));
        assert_eq!(resolve_dir(None, Some(PathBuf::from("/home/me"))), expected);
        assert_eq!(
            resolve_dir(Some(OsString::new()), Some(PathBuf::from("/home/me"))),
            expected
        );
        assert_eq!(resolve_dir(None, None), None);
    }

    #[test]
    fn reports_missing_and_uninitialized_stores_without_creating_them() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        assert_eq!(
            find_initialized(Some(missing.clone().into()), None),
            Err(DiscoveryError::Missing(missing.clone()))
        );
        assert!(!missing.exists());
        assert_eq!(
            find_initialized(Some(dir.path().into()), None),
            Err(DiscoveryError::NotInitialized(dir.path().to_path_buf()))
        );
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn accepts_a_store_with_a_gpg_id() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".gpg-id"), "key\n").unwrap();
        assert_eq!(
            find_initialized(None, Some(dir.path().to_path_buf())),
            Err(DiscoveryError::Missing(dir.path().join(".password-store")))
        );
        assert_eq!(
            find_initialized(Some(dir.path().into()), None),
            Ok(dir.path().to_path_buf())
        );
    }

    #[test]
    fn messages_escape_control_characters_in_the_path() {
        let path = PathBuf::from("/tmp/st\u{1b}]0;x\u{7}ore");
        for error in [
            DiscoveryError::Missing(path.clone()),
            DiscoveryError::NotInitialized(path),
        ] {
            let message = error.to_string();
            assert!(message.contains("/tmp/st\\x1b]0;x\\x07ore"));
            assert!(!message.chars().any(char::is_control));
        }
    }

    #[test]
    fn messages_name_the_path_and_the_init_command() {
        let message = DiscoveryError::Missing(PathBuf::from("/tmp/x")).to_string();
        assert!(message.contains("/tmp/x") && message.contains("pass init <gpg-id>"));
        let message = DiscoveryError::NotInitialized(PathBuf::from("/tmp/y")).to_string();
        assert!(message.contains("/tmp/y") && message.contains("pass init <gpg-id>"));
    }
}
