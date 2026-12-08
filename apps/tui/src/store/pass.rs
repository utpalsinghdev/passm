use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug)]
pub enum DecryptError {
    CouldNotRun(String),
    Failed { name: String, detail: String },
    EmptyPassword(String),
    NotText(String),
}

impl fmt::Display for DecryptError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecryptError::CouldNotRun(reason) => {
                write!(formatter, "Could not run `pass`: {reason}")
            }
            DecryptError::Failed { name, detail } if detail.is_empty() => {
                write!(formatter, "`pass show` could not decrypt {name}.")
            }
            DecryptError::Failed { name, detail } => {
                write!(formatter, "`pass show` could not decrypt {name}:\n{detail}")
            }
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

pub fn show_password(store_root: &Path, name: &str) -> Result<String, DecryptError> {
    let output = Command::new("pass")
        .arg("show")
        .arg("--")
        .arg(name)
        .env("PASSWORD_STORE_DIR", store_root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| DecryptError::CouldNotRun(error.to_string()))?;
    if !output.status.success() {
        return Err(DecryptError::Failed {
            name: name.to_string(),
            detail: String::from_utf8_lossy(&output.stderr).trim().to_string(),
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
