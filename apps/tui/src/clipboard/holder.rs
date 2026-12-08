use std::io::{BufRead, Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::Duration;

use super::{wayland, x11};

const HOLDER_ENV: &str = "PASSM_CLIPBOARD_HOLDER";
const ACK: &str = "owned";
const ACK_DEADLINE: Duration = Duration::from_secs(3);

pub fn is_holder_process() -> bool {
    std::env::var_os(HOLDER_ENV).is_some_and(|value| value == "1")
}

pub fn copy(text: &str) -> Result<(), String> {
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

fn wait_for_ownership(holder: &mut Child) -> Result<(), String> {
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

pub fn hold_from_stdin() -> ExitCode {
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        return ExitCode::FAILURE;
    }
    let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    if on_wayland && wayland::hold(&text, acknowledge).is_ok() {
        return ExitCode::SUCCESS;
    }
    match x11::hold(&text, acknowledge) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn acknowledge() -> bool {
    let mut stdout = std::io::stdout();
    writeln!(stdout, "{ACK}")
        .and_then(|()| stdout.flush())
        .is_ok()
}
