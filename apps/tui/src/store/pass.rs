use std::ffi::OsStr;
use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug)]
pub enum DecryptError {
    CouldNotRun(String),
    Failed { name: String, status: String },
    EmptyPassword(String),
    NotText(String),
}

impl fmt::Display for DecryptError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecryptError::CouldNotRun(reason) => {
                write!(formatter, "Could not run `pass`: {reason}")
            }
            DecryptError::Failed { name, status } => write!(
                formatter,
                "Could not decrypt {name}: `pass show` exited with {status}.\n\nOpen this entry with `pass show` in a terminal to see why."
            ),
            DecryptError::EmptyPassword(name) => {
                write!(
                    formatter,
                    "The first line of {name} is empty, so there is no password to copy."
                )
            }
            DecryptError::NotText(name) => {
                write!(formatter, "The first line of {name} is not valid text.")
            }
        }
    }
}

pub fn show_password(
    store_root: &Path,
    name: &str,
    native_name: &OsStr,
) -> Result<String, DecryptError> {
    let output = Command::new("pass")
        .arg("show")
        .arg("--")
        .arg(native_name)
        .env("PASSWORD_STORE_DIR", store_root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .map_err(|error| DecryptError::CouldNotRun(error.to_string()))?;
    if !output.status.success() {
        return Err(DecryptError::Failed {
            name: name.to_string(),
            status: output
                .status
                .code()
                .map_or("a signal".to_string(), |code| format!("status {code}")),
        });
    }
    first_line(&output.stdout, name)
}

fn first_line(stdout: &[u8], name: &str) -> Result<String, DecryptError> {
    let line = stdout
        .split(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if line.is_empty() {
        return Err(DecryptError::EmptyPassword(name.to_string()));
    }
    String::from_utf8(line.to_vec()).map_err(|_| DecryptError::NotText(name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_line_without_its_newline() {
        assert_eq!(first_line(b"hunter2\nuser: me\n", "a").unwrap(), "hunter2");
        assert_eq!(first_line(b"hunter2\r\n", "a").unwrap(), "hunter2");
        assert_eq!(first_line(b"hunter2", "a").unwrap(), "hunter2");
    }

    #[test]
    fn failure_message_names_the_entry_and_status_only() {
        let message = DecryptError::Failed {
            name: "work/github".to_string(),
            status: "status 2".to_string(),
        }
        .to_string();
        assert!(message.contains("work/github") && message.contains("status 2"));
    }

    #[test]
    fn failure_message_never_builds_a_command_from_the_name() {
        let message = DecryptError::Failed {
            name: "work/team email; rm -rf ~".to_string(),
            status: "status 2".to_string(),
        }
        .to_string();
        assert!(message.contains("work/team email; rm -rf ~"));
        assert!(!message.contains("pass show work"));
    }

    #[test]
    fn rejects_an_empty_first_line() {
        assert!(matches!(
            first_line(b"\nuser: me\n", "a"),
            Err(DecryptError::EmptyPassword(_))
        ));
        assert!(matches!(
            first_line(b"", "a"),
            Err(DecryptError::EmptyPassword(_))
        ));
    }
}
