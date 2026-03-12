use std::io::Read;
use std::process::{Command, Stdio};

use crate::model::{AppError, AppResult};

pub fn read_stdin() -> AppResult<String> {
    let mut buffer = String::new();
    std::io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|err| AppError::new(format!("failed to read stdin: {err}"), 2))?;

    if buffer.is_empty() {
        return Err(AppError::new("stdin is empty", 1));
    }

    Ok(buffer)
}

pub fn read_clipboard() -> AppResult<String> {
    match std::env::consts::OS {
        "macos" => run_command("pbpaste", &[]),
        "windows" => run_command(
            "powershell",
            &["-NoProfile", "-Command", "Get-Clipboard -Raw"],
        ),
        "linux" => read_linux_clipboard(),
        other => Err(AppError::new(
            format!("clipboard access is not implemented for platform: {other}"),
            2,
        )),
    }
}

fn read_linux_clipboard() -> AppResult<String> {
    let candidates: [(&str, &[&str]); 3] = [
        ("wl-paste", &["--no-newline"]),
        ("xclip", &["-selection", "clipboard", "-o"]),
        ("xsel", &["--clipboard", "--output"]),
    ];

    for (cmd, args) in candidates {
        if let Ok(output) = run_command(cmd, args) {
            if !output.trim().is_empty() {
                return Ok(output);
            }
        }
    }

    Err(AppError::new(
        "could not read clipboard on Linux; install wl-clipboard, xclip, or xsel",
        2,
    ))
}

fn run_command(program: &str, args: &[&str]) -> AppResult<String> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| AppError::new(format!("failed to run {program}: {err}"), 2))?;

    if !output.status.success() {
        return Err(AppError::new(
            format!("{program} exited with status {}", output.status),
            2,
        ));
    }

    String::from_utf8(output.stdout)
        .map_err(|err| AppError::new(format!("{program} returned non-utf8 output: {err}"), 2))
}
