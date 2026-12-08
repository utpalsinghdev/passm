use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const HOLD_FLAG: &str = "--hold-clipboard";
const DEFAULT_CLEAR_SECONDS: u64 = 45;

pub fn clear_after() -> Duration {
    let seconds = std::env::var("PASSWORD_STORE_CLIP_TIME")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_CLEAR_SECONDS);
    Duration::from_secs(seconds)
}

pub fn copy_secret(text: &str) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut holder = Command::new(program)
        .arg(HOLD_FLAG)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("could not start the clipboard helper: {error}"))?;
    let mut pipe = holder.stdin.take().ok_or("clipboard helper has no input")?;
    pipe.write_all(text.as_bytes())
        .map_err(|error| format!("could not hand the secret to the clipboard helper: {error}"))?;
    drop(pipe);
    wait_until_copied(&mut holder, text)
}

pub fn read_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

pub fn hold_from_stdin() -> std::process::ExitCode {
    let mut secret = String::new();
    if std::io::stdin().read_to_string(&mut secret).is_err() {
        return std::process::ExitCode::FAILURE;
    }
    match hold(&secret, clear_after()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    }
}

fn wait_until_copied(holder: &mut std::process::Child, text: &str) -> Result<(), String> {
    for _ in 0..40 {
        if let Ok(Some(status)) = holder.try_wait() {
            if !status.success() {
                return Err("the system clipboard is not available".to_string());
            }
        }
        if read_text().as_deref() == Some(text) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("the clipboard did not accept the value".to_string())
}

#[cfg(target_os = "linux")]
fn hold(secret: &str, duration: Duration) -> Result<(), arboard::Error> {
    use arboard::SetExtLinux;
    let owned = secret.to_string();
    let (finished, outcome) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set().wait().text(owned));
        let _ = finished.send(result);
    });
    match outcome.recv_timeout(duration) {
        Ok(result) => result,
        Err(_) => Ok(()),
    }
}

#[cfg(not(target_os = "linux"))]
fn hold(secret: &str, duration: Duration) -> Result<(), arboard::Error> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(secret)?;
    std::thread::sleep(duration);
    if clipboard.get_text().ok().as_deref() == Some(secret) {
        clipboard.clear()?;
    }
    Ok(())
}
