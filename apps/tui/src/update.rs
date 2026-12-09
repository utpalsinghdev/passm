use semver::Version;
use serde::Deserialize;
use std::io::Write;
use std::process::{Command, ExitCode};

const RELEASE_URL: &str = "https://api.github.com/repos/utpalsinghdev/passm/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

pub fn run(check_only: bool) -> ExitCode {
    match perform(check_only) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("passm update: {error}");
            ExitCode::FAILURE
        }
    }
}

fn perform(check_only: bool) -> Result<(), String> {
    if cfg!(windows) && !check_only {
        return Err("native Windows self-update is unsupported. Download a release manually, or use passm inside WSL.".into());
    }
    println!("Checking the latest stable passm release…");
    let response = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
    let status = Command::new("curl")
        .args([
            "--disable",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "--max-filesize",
            "1048576",
            "--user-agent",
            concat!("passm/", env!("CARGO_PKG_VERSION")),
            "--output",
        ])
        .arg(response.path())
        .arg(RELEASE_URL)
        .status()
        .map_err(|e| format!("could not run curl: {e}. Install curl and retry."))?;
    if !status.success() {
        return Err("release check failed; retry later. No executable was changed.".into());
    }
    let release: Release = serde_json::from_reader(response.as_file())
        .map_err(|e| format!("invalid release response: {e}"))?;
    let tag = &release.tag_name;
    if !tag
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err("invalid release tag".into());
    }
    let latest = Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|e| format!("invalid release version: {e}"))?;
    if release.draft || release.prerelease || !latest.pre.is_empty() {
        return Err("GitHub did not return a stable published release; refusing to update.".into());
    }
    let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    if latest.cmp_precedence(&current).is_le() {
        println!("passm {current} is up to date (latest stable: {latest}).");
        return Ok(());
    }
    println!("passm {latest} is available (installed: {current}).");
    if check_only {
        println!("Run passm --update to install it.");
        return Ok(());
    }
    install(tag)?;
    println!("Updated to passm {latest}. Restart passm to use the new version.");
    Ok(())
}

fn install(tag: &str) -> Result<(), String> {
    let executable = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|e| format!("could not resolve the running executable: {e}"))?;
    if executable.file_name().and_then(|name| name.to_str()) != Some("passm") {
        return Err(
            "the executable must be named passm to update it safely; reinstall manually.".into(),
        );
    }
    let directory = executable.parent().ok_or("executable has no directory")?;
    let mut script = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
    script
        .write_all(include_bytes!("../../../install.sh"))
        .map_err(|e| format!("could not prepare the installer: {e}"))?;
    let status = Command::new("sh")
        .arg(script.path())
        .args(["--update-only", "--version", tag, "--install-dir"])
        .arg(directory)
        .status()
        .map_err(|e| format!("could not run the installer: {e}"))?;
    if !status.success() {
        return Err("installation failed. The existing executable was preserved; check the installer output. No sudo was attempted.".into());
    }
    Ok(())
}
