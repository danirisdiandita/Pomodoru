//! Blocking client for the Worker's HTTP API. Callers run it on gpui's background executor.

use std::time::Duration;

use serde::{de::DeserializeOwned, Serialize};
use ureq::http;

use crate::model::{
    ErrorResponse, FocusSessionInput, Id, Project, ProjectInput, SessionsSyncBody,
    SessionsSyncResponse, Stats, TimerBody, TimerResponse, User, UserPatch,
};
use crate::timer::TimerState;

#[derive(Debug, Clone, PartialEq)]
pub enum ApiError {
    /// No connection, DNS failure or timeout. The app keeps working from local state.
    Offline(String),
    /// Missing, expired or rejected token. Cloudflare Access answers those with a redirect to its
    /// sign-in page, so a redirect means this too.
    Unauthorized,
    Status(u16, String),
    Decode(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Offline(e) => write!(f, "offline ({e})"),
            ApiError::Unauthorized => write!(f, "signed out"),
            ApiError::Status(code, e) => write!(f, "server error {code}: {e}"),
            ApiError::Decode(e) => write!(f, "unexpected response: {e}"),
        }
    }
}

impl std::error::Error for ApiError {}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Clone)]
pub struct Api {
    base: String,
    token: Option<String>,
    agent: ureq::Agent,
}

impl Api {
    pub fn new(base: impl Into<String>, token: Option<String>) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(15)))
            .build()
            .into();
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            token,
            agent,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn login_url(&self, redirect: &str) -> String {
        format!("{}/auth/login?redirect={}", self.base, percent_encode(redirect))
    }

    pub fn me(&self) -> ApiResult<User> {
        self.send(http::Method::GET, "/api/me", None::<&()>)
    }

    pub fn patch_me(&self, patch: &UserPatch) -> ApiResult<User> {
        self.send(http::Method::PATCH, "/api/me", Some(patch))
    }

    pub fn projects(&self) -> ApiResult<Vec<Project>> {
        self.send(http::Method::GET, "/api/projects?includeArchived=1", None::<&()>)
    }

    pub fn put_project(&self, id: &Id, input: &ProjectInput) -> ApiResult<Project> {
        self.send(http::Method::PUT, &format!("/api/projects/{id}"), Some(input))
    }

    pub fn archive_project(&self, id: &Id) -> ApiResult<Project> {
        self.send(http::Method::DELETE, &format!("/api/projects/{id}"), None::<&()>)
    }

    pub fn sync_sessions(&self, sessions: &[FocusSessionInput]) -> ApiResult<Vec<Id>> {
        let body = SessionsSyncBody {
            sessions: sessions.to_vec(),
        };
        let response: SessionsSyncResponse =
            self.send(http::Method::POST, "/api/sessions/sync", Some(&body))?;
        Ok(response.synced_ids)
    }

    pub fn timer(&self) -> ApiResult<Option<TimerState>> {
        let response: TimerResponse = self.send(http::Method::GET, "/api/timer", None::<&()>)?;
        Ok(response.state)
    }

    /// Returns the state the server kept, which is newer than ours when another device won.
    pub fn put_timer(&self, state: &TimerState) -> ApiResult<TimerState> {
        let body = TimerBody {
            state: state.clone(),
        };
        let response: TimerBody = self.send(http::Method::PUT, "/api/timer", Some(&body))?;
        Ok(response.state)
    }

    pub fn stats(&self, year: i32, project_id: Option<&str>) -> ApiResult<Stats> {
        let mut path = format!("/api/stats?year={year}");
        if let Some(id) = project_id {
            path.push_str(&format!("&projectId={}", percent_encode(id)));
        }
        self.send(http::Method::GET, &path, None::<&()>)
    }

    fn send<B: Serialize, T: DeserializeOwned>(
        &self,
        method: http::Method,
        path: &str,
        body: Option<&B>,
    ) -> ApiResult<T> {
        let token = self.token.as_deref().ok_or(ApiError::Unauthorized)?;
        let bytes = match body {
            Some(body) => serde_json::to_vec(body).map_err(|e| ApiError::Decode(e.to_string()))?,
            None => Vec::new(),
        };
        let mut request = http::Request::builder()
            .method(method)
            .uri(format!("{}{path}", self.base))
            .header("cf-access-token", token)
            .header("accept", "application/json");
        if body.is_some() {
            request = request.header("content-type", "application/json");
        }
        let request = request
            .body(bytes)
            .map_err(|e| ApiError::Decode(e.to_string()))?;
        let mut response = self
            .agent
            .run(request)
            .map_err(|e| ApiError::Offline(e.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| ApiError::Offline(e.to_string()))?;
        match status {
            200..=299 => serde_json::from_str(&text).map_err(|e| ApiError::Decode(e.to_string())),
            300..=399 | 401 | 403 => Err(ApiError::Unauthorized),
            _ => Err(ApiError::Status(
                status,
                serde_json::from_str::<ErrorResponse>(&text)
                    .map(|e| e.error)
                    .unwrap_or(text),
            )),
        }
    }
}

pub fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    struct Seen {
        request_line: String,
        token: Option<String>,
        body: String,
    }

    /// Serves one canned response per expected request and reports what it received.
    fn fake_server(responses: Vec<(u16, &'static str)>) -> (String, mpsc::Receiver<Seen>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for (status, body) in responses {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request_line = String::new();
                reader.read_line(&mut request_line).unwrap();
                let mut token = None;
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let line = line.trim_end();
                    if line.is_empty() {
                        break;
                    }
                    let (name, value) = line.split_once(':').unwrap();
                    match name.to_ascii_lowercase().as_str() {
                        "cf-access-token" => token = Some(value.trim().to_string()),
                        "content-length" => length = value.trim().parse().unwrap(),
                        _ => {}
                    }
                }
                let mut payload = vec![0; length];
                reader.read_exact(&mut payload).unwrap();
                tx.send(Seen {
                    request_line: request_line.trim_end().to_string(),
                    token,
                    body: String::from_utf8(payload).unwrap(),
                })
                .unwrap();
                let mut stream = stream;
                write!(
                    stream,
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (base, rx)
    }

    #[test]
    fn sends_token_header_and_parses_responses() {
        let (base, seen) = fake_server(vec![
            (200, r#"{"syncedIds":["a"]}"#),
            (200, r#"{"state":null}"#),
            (
                200,
                r#"{"year":2026,"days":[],"totalMinutes":0,"currentStreak":0,"longestStreak":0,"month":{"hitDays":0,"scheduledDays":0}}"#,
            ),
        ]);
        let api = Api::new(&base, Some("jwt-1".into()));
        let session = FocusSessionInput {
            id: "a".into(),
            project_id: "p".into(),
            started_at: 1,
            ended_at: 2,
            planned_seconds: 60,
            focused_seconds: 60,
            status: crate::model::SessionStatus::Completed,
            description: None,
        };
        assert_eq!(api.sync_sessions(&[session]).unwrap(), ["a"]);
        let first = seen.recv().unwrap();
        assert_eq!(first.request_line, "POST /api/sessions/sync HTTP/1.1");
        assert_eq!(first.token.as_deref(), Some("jwt-1"));
        let body: serde_json::Value = serde_json::from_str(&first.body).unwrap();
        assert_eq!(body["sessions"][0]["projectId"], "p");

        assert_eq!(api.timer().unwrap(), None);
        assert_eq!(seen.recv().unwrap().request_line, "GET /api/timer HTTP/1.1");

        assert_eq!(api.stats(2026, Some("p-1")).unwrap().year, 2026);
        assert_eq!(
            seen.recv().unwrap().request_line,
            "GET /api/stats?year=2026&projectId=p-1 HTTP/1.1"
        );
    }

    #[test]
    fn maps_errors() {
        let (base, _seen) = fake_server(vec![
            (401, r#"{"error":"bad token"}"#),
            // Cloudflare Access answers an expired token with a redirect to its sign-in page.
            (302, ""),
            (409, r#"{"error":"conflict"}"#),
        ]);
        let api = Api::new(&base, Some("t".into()));
        assert_eq!(api.me(), Err(ApiError::Unauthorized));
        assert_eq!(api.me(), Err(ApiError::Unauthorized));
        assert_eq!(
            api.projects(),
            Err(ApiError::Status(409, "conflict".into()))
        );
        assert_eq!(Api::new(&base, None).me(), Err(ApiError::Unauthorized));
        let closed = Api::new("http://127.0.0.1:9", Some("t".into()));
        assert!(matches!(closed.me(), Err(ApiError::Offline(_))));
    }

    #[test]
    fn login_url_encodes_redirect() {
        let api = Api::new("http://localhost:8787/", None);
        assert_eq!(
            api.login_url("http://127.0.0.1:4567/callback"),
            "http://localhost:8787/auth/login?redirect=http%3A%2F%2F127.0.0.1%3A4567%2Fcallback"
        );
    }
}
