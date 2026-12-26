//! `--help` and `--version` report a failed write, as a solve does.

#![cfg(unix)]

use std::process::{Command, Stdio};

const OPERATIONAL: i32 = 5;

fn status_writing_to(flag: &str, stdout: Stdio) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .arg(flag)
        .stdout(stdout)
        .stderr(Stdio::null())
        .status()
        .expect("the real `loeres` binary must run")
        .code()
}

/// The write end of a pipe nothing reads: the reader has already exited.
fn closed_pipe() -> Stdio {
    let mut reader = Command::new("true")
        .stdin(Stdio::piped())
        .spawn()
        .expect("`true` must run");
    let writer = reader.stdin.take().expect("piped");
    reader.wait().expect("`true` must exit");
    writer.into()
}

const FLAGS: [&str; 4] = ["--help", "-h", "--version", "-V"];

#[test]
fn a_written_help_or_version_is_status_0() {
    for flag in FLAGS {
        assert_eq!(status_writing_to(flag, Stdio::null()), Some(0), "{flag}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_device_is_an_operational_failure() {
    for flag in FLAGS {
        let full = std::fs::File::create("/dev/full").expect("Linux has /dev/full");
        assert_eq!(
            status_writing_to(flag, full.into()),
            Some(OPERATIONAL),
            "{flag}"
        );
    }
}

#[test]
fn a_closed_pipe_is_an_operational_failure() {
    for flag in FLAGS {
        assert_eq!(
            status_writing_to(flag, closed_pipe()),
            Some(OPERATIONAL),
            "{flag}"
        );
    }
}
