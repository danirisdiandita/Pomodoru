//! Wire types of the HTTP API in docs/architecture.md. Field names are the contract's camelCase.

use serde::{Deserialize, Serialize};

pub type Id = String;
/// Unix epoch milliseconds.
pub type EpochMs = i64;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    pub time_zone: String,
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub long_break_every: u32,
}

/// Timer lengths. Mirrors the `User` fields so the timer works before sign-in.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TimerSettings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub long_break_every: u32,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            long_break_every: 4,
        }
    }
}

impl From<&User> for TimerSettings {
    fn from(user: &User) -> Self {
        Self {
            focus_minutes: user.focus_minutes,
            short_break_minutes: user.short_break_minutes,
            long_break_minutes: user.long_break_minutes,
            long_break_every: user.long_break_every,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct UserPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_break_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_break_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_break_every: Option<u32>,
}

impl From<TimerSettings> for UserPatch {
    fn from(s: TimerSettings) -> Self {
        Self {
            time_zone: None,
            focus_minutes: Some(s.focus_minutes),
            short_break_minutes: Some(s.short_break_minutes),
            long_break_minutes: Some(s.long_break_minutes),
            long_break_every: Some(s.long_break_every),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub target_minutes: u32,
    /// 0 = Sunday .. 6 = Saturday.
    pub weekdays: Vec<u8>,
    pub archived_at: Option<EpochMs>,
    pub created_at: EpochMs,
    pub updated_at: EpochMs,
}

/// Body of `PUT /api/projects/:id`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub name: String,
    pub description: String,
    pub target_minutes: u32,
    pub weekdays: Vec<u8>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    Completed,
    Abandoned,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FocusSessionInput {
    pub id: Id,
    pub project_id: Id,
    pub started_at: EpochMs,
    pub ended_at: EpochMs,
    pub planned_seconds: i64,
    pub focused_seconds: i64,
    pub status: SessionStatus,
    pub description: Option<String>,
}

impl FocusSessionInput {
    /// The checks of the shared zod `FocusSessionInput`. One malformed session fails a whole sync
    /// batch with 400, so sessions are checked before they enter the outbox.
    pub fn validate(&self) -> Result<(), String> {
        if !is_uuid(&self.id) || !is_uuid(&self.project_id) {
            return Err("id and projectId must be UUIDs".into());
        }
        if self.started_at < 0 || self.ended_at < self.started_at {
            return Err("endedAt is before startedAt".into());
        }
        if self.planned_seconds <= 0 || self.focused_seconds < 0 {
            return Err("durations out of range".into());
        }
        if self.focused_seconds > self.planned_seconds {
            return Err("focusedSeconds exceeds plannedSeconds".into());
        }
        if self.description.as_ref().is_some_and(|d| d.chars().count() > 500) {
            return Err("description is longer than 500 characters".into());
        }
        Ok(())
    }
}

pub fn is_uuid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FocusSession {
    #[serde(flatten)]
    pub input: FocusSessionInput,
    pub local_date: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatsDay {
    pub date: String,
    pub minutes: u32,
    pub target: u32,
    pub level: u8,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MonthStats {
    pub hit_days: u32,
    pub scheduled_days: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub year: i32,
    pub days: Vec<StatsDay>,
    pub total_minutes: u32,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub month: MonthStats,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionsSyncBody {
    pub sessions: Vec<FocusSessionInput>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionsSyncResponse {
    pub synced_ids: Vec<Id>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionsListResponse {
    pub items: Vec<FocusSession>,
    pub next_before: Option<EpochMs>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimerBody {
    pub state: crate::timer::TimerState,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimerResponse {
    pub state: Option<crate::timer::TimerState>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ErrorResponse {
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn keys(v: &Value) -> Vec<String> {
        let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k
    }

    #[test]
    fn user_uses_contract_field_names() {
        let wire = json!({
            "id": "dev:a@b.c", "email": "a@b.c", "name": null, "timeZone": "Asia/Jakarta",
            "focusMinutes": 25, "shortBreakMinutes": 5, "longBreakMinutes": 15, "longBreakEvery": 4
        });
        let user: User = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(&user).unwrap(), wire);
    }

    #[test]
    fn project_round_trips() {
        let wire = json!({
            "id": "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f", "name": "Thesis", "description": "",
            "targetMinutes": 120, "weekdays": [1, 2, 3, 4, 5], "archivedAt": null,
            "createdAt": 1700000000000i64, "updatedAt": 1700000000001i64
        });
        let project: Project = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(&project).unwrap(), wire);
        let input = ProjectInput {
            name: "x".into(),
            description: "".into(),
            target_minutes: 60,
            weekdays: vec![0],
        };
        assert_eq!(
            keys(&serde_json::to_value(input).unwrap()),
            ["description", "name", "targetMinutes", "weekdays"]
        );
    }

    #[test]
    fn focus_session_flattens_input_and_local_date() {
        let wire = json!({
            "id": "0b5e0a52-7f43-4c3e-9b7a-3f1f6d1c2a10",
            "projectId": "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f",
            "startedAt": 1700000000000i64, "endedAt": 1700001500000i64,
            "plannedSeconds": 1500, "focusedSeconds": 1500, "status": "completed",
            "description": null, "localDate": "2023-11-14"
        });
        let session: FocusSession = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(session.input.status, SessionStatus::Completed);
        assert_eq!(serde_json::to_value(&session).unwrap(), wire);
        let abandoned = serde_json::to_value(SessionStatus::Abandoned).unwrap();
        assert_eq!(abandoned, json!("abandoned"));
    }

    #[test]
    fn stats_and_sync_shapes() {
        let wire = json!({
            "year": 2026, "days": [{ "date": "2026-01-01", "minutes": 30, "target": 120, "level": 1 }],
            "totalMinutes": 30, "currentStreak": 0, "longestStreak": 2,
            "month": { "hitDays": 1, "scheduledDays": 15 }
        });
        let stats: Stats = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(&stats).unwrap(), wire);
        let synced: SessionsSyncResponse =
            serde_json::from_value(json!({ "syncedIds": ["a"] })).unwrap();
        assert_eq!(synced.synced_ids, ["a"]);
        let list: SessionsListResponse =
            serde_json::from_value(json!({ "items": [], "nextBefore": null })).unwrap();
        assert!(list.items.is_empty());
    }

    #[test]
    fn session_validation_mirrors_the_zod_schema() {
        let ok = FocusSessionInput {
            id: "0b5e0a52-7f43-4c3e-9b7a-3f1f6d1c2a10".into(),
            project_id: "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f".into(),
            started_at: 10,
            ended_at: 20,
            planned_seconds: 1500,
            focused_seconds: 1500,
            status: SessionStatus::Completed,
            description: None,
        };
        assert_eq!(ok.validate(), Ok(()));
        let bad = |f: fn(&mut FocusSessionInput)| {
            let mut s = ok.clone();
            f(&mut s);
            s.validate().is_err()
        };
        assert!(bad(|s| s.project_id = "p".into()));
        assert!(bad(|s| s.ended_at = 5));
        assert!(bad(|s| s.focused_seconds = 1501));
        assert!(bad(|s| s.planned_seconds = 0));
        assert!(bad(|s| s.description = Some("x".repeat(501))));
    }

    #[test]
    fn user_patch_omits_unset_fields() {
        let patch = UserPatch {
            time_zone: Some("UTC".into()),
            ..Default::default()
        };
        assert_eq!(serde_json::to_value(patch).unwrap(), json!({ "timeZone": "UTC" }));
        assert_eq!(
            keys(&serde_json::to_value(UserPatch::from(TimerSettings::default())).unwrap()),
            ["focusMinutes", "longBreakEvery", "longBreakMinutes", "shortBreakMinutes"]
        );
    }
}
