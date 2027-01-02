//! `cua-driver`, a program of its own that works a browser and other programs for this one.

use std::io::{ErrorKind, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::Value;

/// Opening a browser for the first time takes a few seconds.
const WAIT: Duration = Duration::from_secs(40);

#[derive(Debug, PartialEq)]
pub enum Trouble {
    /// It is not on this computer.
    Missing,
    /// It would not do it, and why if it said so.
    Refused(String),
}

/// What carries out a step: the driver, or in tests a page that is made up.
pub trait Driver {
    fn call(&self, tool: &str, arguments: &Value) -> Result<Value, Trouble>;
    /// Gives a page or a program time to follow.
    fn wait(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

pub struct Cua;

impl Driver for Cua {
    fn call(&self, tool: &str, arguments: &Value) -> Result<Value, Trouble> {
        let refused = |_| Trouble::Refused(String::new());
        // The arguments go by the input, where other users of the computer do not see them.
        let child = Command::new("cua-driver")
            .args(["call", tool])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match child {
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Trouble::Missing),
            child => child.map_err(refused)?,
        };
        if let Some(mut input) = child.stdin.take() {
            input.write_all(arguments.to_string().as_bytes()).map_err(refused)?;
        }
        let mut output = child.stdout.take().expect("piped");
        let (done, said) = mpsc::channel();
        std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = output.read_to_end(&mut text);
            let _ = done.send(text);
        });
        let Ok(text) = said.recv_timeout(WAIT) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Trouble::Refused("timeout".into()));
        };
        let ended = child.wait().map_err(refused)?;
        let answer: Value = serde_json::from_slice(&text).unwrap_or_default();
        let why = answer["refusal"]["message"].as_str().or(answer["error"].as_str());
        match why {
            Some(why) => Err(Trouble::Refused(why.into())),
            None if !ended.success() => Err(Trouble::Refused(String::new())),
            None => Ok(answer),
        }
    }
}
