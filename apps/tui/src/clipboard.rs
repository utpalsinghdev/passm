use std::process::ExitCode;

#[cfg(target_os = "linux")]
const HOLDER_ENV: &str = "PASSM_CLIPBOARD_HOLDER";

#[cfg(target_os = "linux")]
pub fn is_holder_process() -> bool {
    std::env::var_os(HOLDER_ENV).is_some()
}

#[cfg(not(target_os = "linux"))]
pub fn is_holder_process() -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn copy(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|error| format!("The system clipboard is not available: {error}"))
}

#[cfg(not(target_os = "linux"))]
pub fn hold_from_stdin() -> ExitCode {
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
pub fn copy(text: &str) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    let program = std::env::current_exe()
        .map_err(|error| format!("Could not find the passm program: {error}"))?;
    let mut holder = Command::new(program)
        .env(HOLDER_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|error| format!("Could not start the clipboard helper: {error}"))?;
    let mut pipe = holder
        .stdin
        .take()
        .ok_or("The clipboard helper has no input.")?;
    pipe.write_all(text.as_bytes())
        .map_err(|error| format!("Could not hand the password to the clipboard helper: {error}"))?;
    drop(pipe);
    wait_until_copied(&mut holder, text)
}

#[cfg(target_os = "linux")]
fn wait_until_copied(holder: &mut std::process::Child, text: &str) -> Result<(), String> {
    for _ in 0..60 {
        if let Ok(Some(status)) = holder.try_wait() {
            if !status.success() {
                return Err("The system clipboard is not available.".to_string());
            }
        }
        let current = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text());
        if current.is_ok_and(|current| current == text) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = holder.kill();
    Err("The clipboard did not accept the password.".to_string())
}

#[cfg(target_os = "linux")]
pub fn hold_from_stdin() -> ExitCode {
    use arboard::SetExtLinux;
    use std::io::Read;

    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        return ExitCode::FAILURE;
    }
    match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set().wait().text(text)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
