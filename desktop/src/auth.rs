//! Desktop sign-in: a one-shot loopback listener receives `?token=` from `/auth/login`'s redirect.
//! The token lives in the Secret Service keyring, or in a 0600 file when no keyring is reachable.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};

use crate::store::{write_atomic, Store};

pub struct Loopback {
    listener: TcpListener,
    port: u16,
}

impl Loopback {
    pub fn bind() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        Ok(Self { listener, port })
    }

    pub fn redirect_uri(&self) -> String {
        format!("http://127.0.0.1:{}/callback", self.port)
    }

    /// Blocks until the browser hits `/callback?token=...` or the timeout passes.
    pub fn wait_for_token(self, timeout: Duration) -> Result<String> {
        self.listener.set_nonblocking(true)?;
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Some(token) = handle(stream)? {
                        return Ok(token);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100))
                }
                Err(e) => return Err(e.into()),
            }
        }
        bail!("sign-in timed out")
    }
}

fn handle(mut stream: TcpStream) -> Result<Option<String>> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut line = String::new();
    BufReader::new(stream.try_clone()?).read_line(&mut line)?;
    let target = line.split_whitespace().nth(1).unwrap_or("");
    let token = target
        .strip_prefix("/callback?")
        .and_then(|query| query_param(query, "token"));
    let (status, body) = match &token {
        Some(_) => ("200 OK", "<h1>Signed in to Pomodoru</h1><p>You can close this tab.</p>"),
        None => ("404 Not Found", "not found"),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )?;
    Ok(token)
}

fn query_param(query: &str, name: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name && !value.is_empty()).then(|| percent_decode(value))
    })
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Where the token is kept. One entry per API base URL, so dev and production tokens don't collide.
pub struct TokenStore {
    store: Store,
    account: String,
}

impl TokenStore {
    pub fn new(store: Store, api_base: &str) -> Self {
        Self {
            store,
            account: api_base.to_string(),
        }
    }

    fn entry(&self) -> Option<keyring::Entry> {
        keyring::Entry::new("pomodoru", &self.account).ok()
    }

    pub fn load(&self) -> Option<String> {
        if let Some(token) = self.entry().and_then(|e| e.get_password().ok()) {
            return Some(token);
        }
        let file = std::fs::read_to_string(self.store.token_path()).ok()?;
        let (account, token) = file.split_once('\n')?;
        (account == self.account && !token.trim().is_empty()).then(|| token.trim().to_string())
    }

    /// Returns where the token went, for the Settings screen.
    pub fn save(&self, token: &str) -> Result<&'static str> {
        if let Some(entry) = self.entry() {
            if entry.set_password(token).is_ok() {
                let _ = std::fs::remove_file(self.store.token_path());
                return Ok("keyring");
            }
        }
        write_atomic(
            &self.store.token_path(),
            format!("{}\n{token}", self.account).as_bytes(),
            Some(0o600),
        )
        .map_err(|e| anyhow!("could not store token: {e}"))?;
        Ok("file")
    }

    pub fn clear(&self) {
        if let Some(entry) = self.entry() {
            let _ = entry.delete_credential();
        }
        let _ = std::fs::remove_file(self.store.token_path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn loopback_receives_token_and_ignores_other_paths() {
        let loopback = Loopback::bind().unwrap();
        let redirect = loopback.redirect_uri();
        assert!(redirect.starts_with("http://127.0.0.1:"));
        let addr = redirect
            .trim_start_matches("http://")
            .trim_end_matches("/callback")
            .to_string();
        let client = std::thread::spawn(move || {
            let get = |path: &str| {
                let mut s = TcpStream::connect(&addr).unwrap();
                write!(s, "GET {path} HTTP/1.1\r\nhost: x\r\n\r\n").unwrap();
                let mut response = String::new();
                s.read_to_string(&mut response).unwrap();
                response
            };
            assert!(get("/favicon.ico").starts_with("HTTP/1.1 404"));
            assert!(get("/callback?token=a.b%2Bc&x=1").starts_with("HTTP/1.1 200"));
        });
        let token = loopback.wait_for_token(Duration::from_secs(5)).unwrap();
        client.join().unwrap();
        assert_eq!(token, "a.b+c");
    }

    #[test]
    fn percent_decoding() {
        assert_eq!(percent_decode("a%2Fb%3d"), "a/b=");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(query_param("x=1&token=abc", "token").as_deref(), Some("abc"));
        assert_eq!(query_param("token=", "token"), None);
    }
}
