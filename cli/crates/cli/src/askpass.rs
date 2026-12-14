//! OpenSSH invokes the desktop SSH plugin's askpass helper with its prompt on the command line. The port selects the
//! requesting desktop process.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// The port when the process runs as the askpass helper.
pub fn port() -> Option<String> {
    std::env::var("MCODE_SSH_ASKPASS_PORT")
        .ok()
        .filter(|port| !port.is_empty())
}

/// Runs the helper from the process environment and returns its exit code.
pub fn run(port: &str) -> u8 {
    let request = Request {
        token: std::env::var("MCODE_SSH_ASKPASS_TOKEN").ok(),
        text: std::env::args_os()
            .skip(1)
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" "),
        confirm: std::env::var("SSH_ASKPASS_PROMPT").as_deref() == Ok("confirm"),
    };
    ask(port, &request, TIMEOUT, &mut std::io::stdout().lock())
}

pub struct Request {
    pub token: Option<String>,
    pub text: String,
    pub confirm: bool,
}

/// Sends `request` to the desktop on `port`, writes the answer and a newline to `out`, and returns 0.
/// A `null` answer, a bad port, a socket or decode error, or `timeout` returns 1.
pub fn ask(port: &str, request: &Request, timeout: Duration, out: &mut impl Write) -> u8 {
    let answer = parse_port(port).and_then(|port| exchange(port, request, timeout));
    let Some(value) = answer else { return 1 };
    let written = out
        .write_all(value.as_bytes())
        .and_then(|()| out.write_all(b"\n"))
        .and_then(|()| out.flush());
    u8::from(written.is_err())
}

fn exchange(port: u16, request: &Request, timeout: Duration) -> Option<String> {
    let deadline = Instant::now() + timeout;
    let mut socket =
        TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), timeout).ok()?;
    // Keys in TS's order; `JSON.stringify` drops an undefined token.
    let mut body = serde_json::Map::new();
    if let Some(token) = &request.token {
        body.insert("token".into(), token.as_str().into());
    }
    body.insert("text".into(), request.text.as_str().into());
    body.insert("confirm".into(), request.confirm.into());
    let mut line = serde_json::Value::Object(body).to_string();
    line.push('\n');
    socket.set_write_timeout(Some(remaining(deadline)?)).ok()?;
    socket.write_all(line.as_bytes()).ok()?;
    // Read to the end; a socket error ends the read as the peer closing would.
    let mut response = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        socket.set_read_timeout(Some(remaining(deadline)?)).ok()?;
        match socket.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => response.extend_from_slice(&chunk[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return None;
            }
            Err(_) => break,
        }
    }
    // The response is decoded as a whole, so a character split across reads stays intact.
    let value: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&response)).ok()?;
    match value.as_object()?.get("value")? {
        serde_json::Value::String(value) => Some(value.clone()),
        _ => None,
    }
}

fn remaining(deadline: Instant) -> Option<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())
}

/// `Schema.NumberFromString` with an integer in 1..=65535: JavaScript's `Number(text)`, which trims
/// whitespace and accepts `0x`, `0o`, `0b`, exponents, and fractions that are whole.
fn parse_port(text: &str) -> Option<u16> {
    let number = mcode_api::js::parse_number(text)?;
    (number.fract() == 0.0 && number > 0.0 && number <= 65535.0).then_some(number as u16)
}
