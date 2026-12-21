//! Local persistence under `$XDG_DATA_HOME/pomodoru/`. Every file is written to a temp file and renamed,
//! so a crash mid-write leaves the previous version intact.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::model::{FocusSessionInput, Id, Project, Stats, TimerSettings, User};
use crate::timer::TimerState;

/// `POMODORU_API_URL` at build time, so a packaged build talks to production without any setup.
pub const DEFAULT_API_URL: &str = match option_env!("POMODORU_API_URL") {
    Some(url) => url,
    None => "http://localhost:8787",
};

/// Everything cached from the server, plus local choices that survive restarts.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Cache {
    pub user: Option<User>,
    pub projects: Vec<Project>,
    /// Keyed by [`stats_key`].
    pub stats: BTreeMap<String, Stats>,
    /// Used before sign-in and while offline; replaced by the user's settings when they load.
    pub settings: TimerSettings,
    pub selected_project_id: Option<Id>,
    pub api_url: Option<String>,
}

pub fn stats_key(year: i32, project_id: Option<&str>) -> String {
    format!("{year}:{}", project_id.unwrap_or("all"))
}

#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// `POMODORU_DATA_DIR`, else `$XDG_DATA_HOME/pomodoru`, else `~/.local/share/pomodoru`.
    pub fn from_env() -> Self {
        let dir = std::env::var_os("POMODORU_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("XDG_DATA_HOME")
                    .filter(|v| !v.is_empty())
                    .map(|d| PathBuf::from(d).join("pomodoru"))
            })
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME").unwrap_or_default();
                PathBuf::from(home).join(".local/share/pomodoru")
            });
        Self::new(dir)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn load_timer(&self) -> Option<TimerState> {
        self.read("timer.json")
    }

    pub fn save_timer(&self, state: &TimerState) -> Result<()> {
        self.write("timer.json", state)
    }

    pub fn load_outbox(&self) -> Vec<FocusSessionInput> {
        self.read("outbox.json").unwrap_or_default()
    }

    pub fn save_outbox(&self, outbox: &[FocusSessionInput]) -> Result<()> {
        self.write("outbox.json", &outbox)
    }

    pub fn load_rejected(&self) -> Vec<FocusSessionInput> {
        self.read("rejected.json").unwrap_or_default()
    }

    pub fn save_rejected(&self, rejected: &[FocusSessionInput]) -> Result<()> {
        self.write("rejected.json", &rejected)
    }

    pub fn load_cache(&self) -> Cache {
        self.read("cache.json").unwrap_or_default()
    }

    pub fn save_cache(&self, cache: &Cache) -> Result<()> {
        self.write("cache.json", cache)
    }

    pub fn token_path(&self) -> PathBuf {
        self.dir.join("token")
    }

    fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let path = self.dir.join(name);
        let bytes = fs::read(&path).ok()?;
        match serde_json::from_slice(&bytes) {
            Ok(value) => Some(value),
            Err(err) => {
                eprintln!("pomodoru: ignoring unreadable {}: {err}", path.display());
                None
            }
        }
    }

    fn write<T: Serialize + ?Sized>(&self, name: &str, value: &T) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(value)?;
        write_atomic(&self.dir.join(name), &bytes, None)
    }
}

pub fn api_url(cache: &Cache) -> String {
    std::env::var("POMODORU_API_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| cache.api_url.clone())
        .unwrap_or_else(|| DEFAULT_API_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

/// Adds or replaces by id: a re-emitted session (new description) overwrites the queued one.
pub fn upsert_outbox(outbox: &mut Vec<FocusSessionInput>, session: FocusSessionInput) {
    match outbox.iter_mut().find(|s| s.id == session.id) {
        Some(existing) => *existing = session,
        None => outbox.push(session),
    }
}

/// Applies a 200 sync response: synced ids leave the outbox, and ids that were sent but not synced
/// (another user's project or id) leave it too and are returned, since resending never helps.
pub fn settle_sync(
    outbox: &mut Vec<FocusSessionInput>,
    sent: &[Id],
    synced: &[Id],
) -> Vec<FocusSessionInput> {
    let mut rejected = vec![];
    outbox.retain(|s| {
        if !sent.contains(&s.id) {
            return true;
        }
        if !synced.contains(&s.id) {
            rejected.push(s.clone());
        }
        false
    });
    rejected
}

pub fn write_atomic(path: &Path, bytes: &[u8], mode: Option<u32>) -> Result<()> {
    let dir = path.parent().context("path has no parent")?;
    fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    if let Some(mode) = mode {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode);
    }
    let mut file = options
        .open(&tmp)
        .with_context(|| format!("open {}", tmp.display()))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&tmp, path).with_context(|| format!("rename to {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SessionStatus;
    use crate::timer::{reduce, Phase, TimerEvent};

    fn temp_store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("pomodoru-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    fn session(id: &str, description: Option<&str>) -> FocusSessionInput {
        FocusSessionInput {
            id: id.into(),
            project_id: "p".into(),
            started_at: 1,
            ended_at: 2,
            planned_seconds: 1500,
            focused_seconds: 1500,
            status: SessionStatus::Completed,
            description: description.map(Into::into),
        }
    }

    #[test]
    fn timer_outbox_and_cache_round_trip() {
        let store = temp_store("roundtrip");
        assert_eq!(store.load_timer(), None);
        assert!(store.load_outbox().is_empty());
        assert_eq!(store.load_cache(), Cache::default());

        let running = reduce(
            &TimerState::initial(10),
            TimerEvent::Start {
                at: 20,
                id: "r".into(),
                phase: Phase::Focus,
                project_id: Some("p".into()),
                planned_seconds: 60,
            },
        )
        .state;
        store.save_timer(&running).unwrap();
        assert_eq!(store.load_timer(), Some(running));

        let outbox = vec![session("a", None), session("b", Some("note"))];
        store.save_outbox(&outbox).unwrap();
        assert_eq!(store.load_outbox(), outbox);

        let mut cache = Cache::default();
        cache.selected_project_id = Some("p".into());
        cache.api_url = Some("http://example.test".into());
        store.save_cache(&cache).unwrap();
        assert_eq!(store.load_cache(), cache);

        let leftovers: Vec<_> = fs::read_dir(store.dir())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn corrupt_file_reads_as_missing() {
        let store = temp_store("corrupt");
        fs::create_dir_all(store.dir()).unwrap();
        fs::write(store.dir().join("timer.json"), b"{not json").unwrap();
        assert_eq!(store.load_timer(), None);
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn outbox_upsert_replaces_by_id() {
        let mut outbox = vec![session("a", None)];
        upsert_outbox(&mut outbox, session("b", None));
        upsert_outbox(&mut outbox, session("a", Some("edited")));
        assert_eq!(outbox, vec![session("a", Some("edited")), session("b", None)]);
    }

    #[test]
    fn settle_sync_moves_unsynced_sent_ids_to_rejected() {
        let mut outbox = vec![session("a", None), session("b", None), session("c", None)];
        let rejected = settle_sync(&mut outbox, &["a".into(), "b".into()], &["a".into()]);
        assert_eq!(rejected, vec![session("b", None)]);
        assert_eq!(outbox, vec![session("c", None)], "unsent sessions stay queued");
    }

    #[test]
    fn private_file_mode() {
        use std::os::unix::fs::PermissionsExt;
        let store = temp_store("mode");
        write_atomic(&store.token_path(), b"secret", Some(0o600)).unwrap();
        let mode = fs::metadata(store.token_path()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::remove_dir_all(store.dir()).unwrap();
    }
}
