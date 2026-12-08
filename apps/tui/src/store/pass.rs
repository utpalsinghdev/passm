use std::fmt;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug)]
pub struct PassError(pub String);

impl fmt::Display for PassError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PassError {}

pub struct PassCli {
    program: String,
    store_dir: PathBuf,
}

impl PassCli {
    pub fn new(store_dir: PathBuf) -> Self {
        let program = std::env::var("PASSM_PASS_BIN").unwrap_or_else(|_| "pass".to_string());
        Self { program, store_dir }
    }

    pub fn show(&self, name: &str) -> Result<Vec<u8>, PassError> {
        self.run(&["show", "--", name], None)
    }

    pub fn insert(&self, name: &str, contents: &[u8]) -> Result<(), PassError> {
        self.run(&["insert", "--multiline", "--force", "--", name], Some(contents))
            .map(drop)
    }

    pub fn mv(&self, from: &str, to: &str) -> Result<(), PassError> {
        self.run(&["mv", "--force", "--", from, to], None).map(drop)
    }

    pub fn rm(&self, name: &str) -> Result<(), PassError> {
        self.run(&["rm", "--force", "--", name], None).map(drop)
    }

    pub fn init(&self, key_id: &str) -> Result<(), PassError> {
        self.run(&["init", key_id], None).map(drop)
    }

    pub fn git(&self, args: &[&str]) -> Result<Vec<u8>, PassError> {
        let mut full = vec!["git"];
        full.extend_from_slice(args);
        self.run(&full, None)
    }

    fn run(&self, args: &[&str], stdin: Option<&[u8]>) -> Result<Vec<u8>, PassError> {
        let mut child = Command::new(&self.program)
            .args(args)
            .env("PASSWORD_STORE_DIR", &self.store_dir)
            .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| PassError(format!("could not run `{}`: {error}", self.program)))?;
        if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
            pipe.write_all(bytes)
                .map_err(|error| PassError(format!("could not send data to pass: {error}")))?;
        }
        let output = child
            .wait_with_output()
            .map_err(|error| PassError(format!("pass did not finish: {error}")))?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(PassError(if message.is_empty() {
                format!("pass {} failed", args[0])
            } else {
                message
            }))
        }
    }
}
