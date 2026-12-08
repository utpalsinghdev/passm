use std::process::ExitCode;

#[cfg(target_os = "linux")]
const HOLDER_ENV: &str = "PASSM_CLIPBOARD_HOLDER";

#[cfg(target_os = "linux")]
pub fn is_holder_process() -> bool {
    std::env::var_os(HOLDER_ENV).is_some_and(|value| value == "1")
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
const ACK: &str = "owned";

#[cfg(target_os = "linux")]
const ACK_DEADLINE: std::time::Duration = std::time::Duration::from_secs(3);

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
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|error| format!("Could not start the clipboard helper: {error}"))?;
    let handed_over = holder
        .stdin
        .take()
        .ok_or_else(|| "The clipboard helper has no input.".to_string())
        .and_then(|mut pipe| {
            pipe.write_all(text.as_bytes()).map_err(|error| {
                format!("Could not hand the password to the clipboard helper: {error}")
            })
        })
        .and_then(|()| wait_for_ownership(&mut holder));
    if handed_over.is_err() {
        let _ = holder.kill();
        let _ = holder.wait();
    }
    handed_over
}

#[cfg(target_os = "linux")]
fn wait_for_ownership(holder: &mut std::process::Child) -> Result<(), String> {
    use std::io::BufRead;

    let output = holder
        .stdout
        .take()
        .ok_or("The clipboard helper has no output.")?;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let read = std::io::BufReader::new(output).read_line(&mut line);
        let _ = sender.send(read.map(|_| line));
    });
    match receiver.recv_timeout(ACK_DEADLINE) {
        Ok(Ok(line)) if line.trim_end() == ACK => Ok(()),
        Ok(_) => Err("The system clipboard is not available.".to_string()),
        Err(_) => Err("The clipboard did not accept the password in time.".to_string()),
    }
}

#[cfg(target_os = "linux")]
pub fn hold_from_stdin() -> ExitCode {
    use arboard::SetExtLinux;
    use std::io::{Read, Write};

    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        return ExitCode::FAILURE;
    }
    let Ok(mut clipboard) = arboard::Clipboard::new() else {
        return ExitCode::FAILURE;
    };
    if clipboard
        .set()
        .exclude_from_history()
        .text(text.as_str())
        .is_err()
        || !still_holds(&mut clipboard, &text)
    {
        return ExitCode::FAILURE;
    }
    let mut stdout = std::io::stdout();
    if writeln!(stdout, "{ACK}")
        .and_then(|()| stdout.flush())
        .is_err()
    {
        return ExitCode::FAILURE;
    }
    while still_holds(&mut clipboard, &text) {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    ExitCode::SUCCESS
}

#[cfg(target_os = "linux")]
fn still_holds(clipboard: &mut arboard::Clipboard, text: &str) -> bool {
    clipboard.get_text().is_ok_and(|current| current == text)
}
