//! The one place app state changes. Views read `AppModel` and call its methods; network work runs
//! on gpui's background executor and lands back here.

use std::time::{Duration, Instant};

use gpui::{AnyWindowHandle, AppContext, Context, Task};
use pomodoru::api::{Api, ApiError};
use pomodoru::auth::{Loopback, TokenStore};
use pomodoru::dates::{system_time_zone, Day};
use pomodoru::model::{
    FocusSessionInput, Id, Project, ProjectInput, Stats, TimerSettings, User, UserPatch,
};
use pomodoru::store::{self, stats_key, Cache, Store};
use pomodoru::timer::{
    self, next_phase, planned_seconds, reduce, remaining_seconds, Phase, TimerEvent, TimerState,
};

use crate::platform::{self, Backend};

const SYNC_BATCH: usize = 200;

pub struct AppModel {
    pub store: Store,
    pub cache: Cache,
    pub timer: TimerState,
    pub outbox: Vec<FocusSessionInput>,
    /// Sessions the server will never accept (malformed, or not this user's project). Kept for the record.
    pub rejected: Vec<FocusSessionInput>,
    pub token: Option<String>,
    pub api_url: String,
    pub backend: Backend,
    /// Why the server is not reachable or a request failed; `None` when the last call worked.
    pub notice: Option<String>,
    pub syncing: bool,
    pub signing_in: bool,
    pub stats_year: i32,
    pub stats_project: Option<Id>,
    pub mini: Option<AnyWindowHandle>,
    pub main_window: Option<AnyWindowHandle>,
    end_task: Option<Task<()>>,
    last_refresh: Option<Instant>,
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl AppModel {
    pub fn new(store: Store, backend: Backend, cx: &mut Context<Self>) -> Self {
        let cache = store.load_cache();
        let api_url = store::api_url(&cache);
        let token = TokenStore::new(store.clone(), &api_url).load();
        let mut this = Self {
            timer: store.load_timer().unwrap_or_else(|| TimerState::initial(now_ms())),
            outbox: store.load_outbox(),
            rejected: store.load_rejected(),
            stats_year: Day::today().year,
            stats_project: None,
            store,
            cache,
            token,
            api_url,
            backend,
            notice: None,
            syncing: false,
            signing_in: false,
            mini: None,
            main_window: None,
            end_task: None,
            last_refresh: None,
        };
        this.dispatch(TimerEvent::Tick { at: now_ms() }, cx);
        this.schedule_end(cx);
        this
    }

    fn api(&self) -> Api {
        Api::new(&self.api_url, self.token.clone())
    }

    pub fn signed_in(&self) -> bool {
        self.token.is_some()
    }

    pub fn settings(&self) -> TimerSettings {
        self.cache.settings
    }

    pub fn active_projects(&self) -> impl Iterator<Item = &Project> {
        self.cache.projects.iter().filter(|p| p.archived_at.is_none())
    }

    pub fn project(&self, id: &str) -> Option<&Project> {
        self.cache.projects.iter().find(|p| p.id == id)
    }

    pub fn selected_project(&self) -> Option<&Project> {
        let selected = self.cache.selected_project_id.as_deref();
        self.active_projects()
            .find(|p| Some(p.id.as_str()) == selected)
            .or_else(|| self.active_projects().next())
    }

    pub fn select_project(&mut self, id: Id, cx: &mut Context<Self>) {
        self.cache.selected_project_id = Some(id);
        self.save_cache();
        cx.notify();
    }

    pub fn suggested_phase(&self) -> Phase {
        next_phase(&self.timer, &self.settings())
    }

    pub fn current_stats(&self) -> Option<&Stats> {
        self.cache
            .stats
            .get(&stats_key(self.stats_year, self.stats_project.as_deref()))
    }

    // Timer

    pub fn dispatch(&mut self, event: TimerEvent, cx: &mut Context<Self>) {
        let result = reduce(&self.timer, event);
        if result.state == self.timer && result.session.is_none() {
            return;
        }
        let finished_now = matches!(result.state, TimerState::Finished { .. })
            && !matches!(self.timer, TimerState::Finished { .. });
        self.timer = result.state;
        if let Err(err) = self.store.save_timer(&self.timer) {
            eprintln!("pomodoru: could not save timer: {err:#}");
        }
        if let Some(session) = result.session {
            match session.validate() {
                Ok(()) => {
                    store::upsert_outbox(&mut self.outbox, session);
                    self.save_outbox();
                    self.sync_outbox(cx);
                }
                Err(err) => {
                    eprintln!("pomodoru: session {} rejected locally: {err}", session.id);
                    self.reject(vec![session]);
                }
            }
        }
        if finished_now {
            self.announce_finished(cx);
        }
        self.schedule_end(cx);
        self.push_timer(cx);
        cx.notify();
    }

    pub fn start(&mut self, phase: Phase, cx: &mut Context<Self>) {
        let project_id = match phase {
            Phase::Focus => match self.selected_project() {
                Some(p) => Some(p.id.clone()),
                None => {
                    self.notice = Some("Create a project before starting a focus session.".into());
                    cx.notify();
                    return;
                }
            },
            _ => None,
        };
        self.dispatch(
            TimerEvent::Start {
                at: now_ms(),
                id: uuid::Uuid::new_v4().to_string(),
                phase,
                project_id,
                planned_seconds: planned_seconds(phase, &self.settings()),
            },
            cx,
        );
    }

    /// From finished: acknowledge, then start what comes next.
    pub fn start_next(&mut self, cx: &mut Context<Self>) {
        self.dispatch(TimerEvent::Acknowledge { at: now_ms() }, cx);
        let phase = self.suggested_phase();
        self.start(phase, cx);
    }

    pub fn pause(&mut self, cx: &mut Context<Self>) {
        self.dispatch(TimerEvent::Pause { at: now_ms() }, cx);
    }

    pub fn resume(&mut self, cx: &mut Context<Self>) {
        self.dispatch(TimerEvent::Resume { at: now_ms() }, cx);
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        // An overrun run must finish rather than be abandoned.
        self.dispatch(TimerEvent::Tick { at: now_ms() }, cx);
        self.dispatch(TimerEvent::Stop { at: now_ms() }, cx);
    }

    pub fn acknowledge(&mut self, cx: &mut Context<Self>) {
        self.dispatch(TimerEvent::Acknowledge { at: now_ms() }, cx);
    }

    pub fn describe(&mut self, text: String, cx: &mut Context<Self>) {
        let text = text.trim();
        let text = (!text.is_empty()).then(|| text.chars().take(500).collect());
        self.dispatch(TimerEvent::Describe { at: now_ms(), text }, cx);
    }

    /// Wakes exactly when the running phase ends, so the notification fires with every window hidden.
    fn schedule_end(&mut self, cx: &mut Context<Self>) {
        self.end_task = None;
        if !self.timer.is_running() {
            return;
        }
        let remaining = remaining_seconds(&self.timer, now_ms()).max(0.0);
        let wait = Duration::from_millis((remaining * 1000.0) as u64 + 50);
        self.end_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                this.dispatch(TimerEvent::Tick { at: now_ms() }, cx);
                if this.timer.is_running() {
                    this.schedule_end(cx);
                }
            })
            .ok();
        }));
    }

    fn announce_finished(&self, cx: &mut Context<Self>) {
        let Some(run) = self.timer.run() else { return };
        let phase = run.phase;
        let project = run
            .project_id
            .as_deref()
            .and_then(|id| self.project(id))
            .map(|p| p.name.clone());
        cx.background_spawn(async move { crate::notify::run_finished(phase, project) })
            .detach();
    }

    fn push_timer(&mut self, cx: &mut Context<Self>) {
        if !self.signed_in() {
            return;
        }
        let state = self.timer.clone();
        self.call(cx, move |api| api.put_timer(&state), |this, stored, cx| {
            // The server answers with what it stored. A different state at least as new as ours
            // means another device won; an older one means our own later transition is in flight.
            if stored != this.timer && stored.updated_at() >= this.timer.updated_at() {
                this.adopt(stored, cx)
            }
        });
    }

    fn adopt(&mut self, server: TimerState, cx: &mut Context<Self>) {
        self.timer = server;
        if let Err(err) = self.store.save_timer(&self.timer) {
            eprintln!("pomodoru: could not save timer: {err:#}");
        }
        self.schedule_end(cx);
        cx.notify();
    }

    // Sync

    /// Runs when a window becomes active. Refetches everything; never polls.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.dispatch(TimerEvent::Tick { at: now_ms() }, cx);
        if self.last_refresh.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return;
        }
        self.last_refresh = Some(Instant::now());
        if !self.signed_in() {
            return;
        }
        let (year, project) = (self.stats_year, self.stats_project.clone());
        self.call(
            cx,
            move |api| -> Result<_, ApiError> {
                let user = api.me()?;
                let projects = api.projects()?;
                let timer = api.timer()?;
                let stats = api.stats(year, project.as_deref())?;
                Ok((user, projects, timer, stats))
            },
            move |this, (user, projects, server_timer, stats), cx| {
                this.apply_user(user, cx);
                this.cache.projects = projects;
                let project = this.stats_project.clone();
                this.cache
                    .stats
                    .insert(stats_key(stats.year, project.as_deref()), stats);
                this.save_cache();
                match server_timer {
                    Some(server) if server.updated_at() > this.timer.updated_at() => {
                        this.adopt(server, cx)
                    }
                    Some(server) if server.updated_at() == this.timer.updated_at() => {}
                    _ => this.push_timer(cx),
                }
                this.sync_outbox(cx);
            },
        );
    }

    fn apply_user(&mut self, user: User, cx: &mut Context<Self>) {
        let zone = system_time_zone();
        if user.time_zone != zone {
            let patch = UserPatch {
                time_zone: Some(zone),
                ..Default::default()
            };
            self.call(cx, move |api| api.patch_me(&patch), |this, user, cx| {
                this.cache.user = Some(user);
                this.save_cache();
                cx.notify();
            });
        }
        self.cache.settings = TimerSettings::from(&user);
        self.cache.user = Some(user);
    }

    pub fn sync_outbox(&mut self, cx: &mut Context<Self>) {
        if self.outbox.is_empty() || !self.signed_in() || self.syncing {
            return;
        }
        self.syncing = true;
        let batch: Vec<_> = self.outbox.iter().take(SYNC_BATCH).cloned().collect();
        let sent: Vec<Id> = batch.iter().map(|s| s.id.clone()).collect();
        let task = {
            let api = self.api();
            cx.background_spawn(async move { api.sync_sessions(&batch) })
        };
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.syncing = false;
                match result {
                    Ok(ids) => {
                        let rejected = store::settle_sync(&mut this.outbox, &sent, &ids);
                        this.save_outbox();
                        this.reject(rejected);
                        this.notice = None;
                        this.load_stats(cx);
                        if !this.outbox.is_empty() {
                            this.sync_outbox(cx);
                        }
                    }
                    Err(err) => this.on_error(err, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn load_stats(&mut self, cx: &mut Context<Self>) {
        if !self.signed_in() {
            return;
        }
        let (year, project) = (self.stats_year, self.stats_project.clone());
        self.call(
            cx,
            move |api| api.stats(year, project.as_deref()),
            move |this, stats, cx| {
                let key = stats_key(year, this.stats_project.as_deref());
                if key == stats_key(stats.year, this.stats_project.as_deref()) {
                    this.cache.stats.insert(key, stats);
                    this.save_cache();
                }
                cx.notify();
            },
        );
    }

    pub fn set_stats_project(&mut self, project: Option<Id>, cx: &mut Context<Self>) {
        self.stats_project = project;
        self.load_stats(cx);
        cx.notify();
    }

    // Projects and settings (online only)

    pub fn save_project(
        &mut self,
        id: Option<Id>,
        input: ProjectInput,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), String>> {
        let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        self.write_project(cx, move |api| api.put_project(&id, &input))
    }

    pub fn archive_project(&mut self, id: Id, cx: &mut Context<Self>) -> Task<Result<(), String>> {
        self.write_project(cx, move |api| api.archive_project(&id))
    }

    fn write_project(
        &mut self,
        cx: &mut Context<Self>,
        request: impl FnOnce(Api) -> Result<Project, ApiError> + Send + 'static,
    ) -> Task<Result<(), String>> {
        if !self.signed_in() {
            return Task::ready(Err("Sign in to edit projects.".into()));
        }
        let api = self.api();
        let task = cx.background_spawn(async move { request(api) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| match result {
                Ok(project) => {
                    match this.cache.projects.iter_mut().find(|p| p.id == project.id) {
                        Some(existing) => *existing = project,
                        None => this.cache.projects.push(project),
                    }
                    this.save_cache();
                    this.notice = None;
                    this.load_stats(cx);
                    cx.notify();
                    Ok(())
                }
                Err(err) => {
                    let message = err.to_string();
                    this.on_error(err, cx);
                    cx.notify();
                    Err(message)
                }
            })
            .unwrap_or(Err("window closed".into()))
        })
    }

    pub fn save_settings(&mut self, settings: TimerSettings, cx: &mut Context<Self>) {
        self.cache.settings = settings;
        self.save_cache();
        cx.notify();
        if !self.signed_in() {
            return;
        }
        let patch = UserPatch::from(settings);
        self.call(cx, move |api| api.patch_me(&patch), |this, user, cx| {
            this.cache.user = Some(user);
            this.save_cache();
            cx.notify();
        });
    }

    // Auth

    pub fn sign_in(&mut self, cx: &mut Context<Self>) {
        if self.signing_in {
            return;
        }
        let loopback = match Loopback::bind() {
            Ok(l) => l,
            Err(err) => {
                self.notice = Some(format!("Could not start sign-in: {err}"));
                cx.notify();
                return;
            }
        };
        let url = self.api().login_url(&loopback.redirect_uri());
        platform::open_url(&url);
        self.signing_in = true;
        let tokens = TokenStore::new(self.store.clone(), &self.api_url);
        let task = cx.background_spawn(async move {
            let token = loopback.wait_for_token(Duration::from_secs(300))?;
            tokens.save(&token)?;
            anyhow::Ok(token)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.signing_in = false;
                match result {
                    Ok(token) => {
                        this.token = Some(token);
                        this.notice = None;
                        this.last_refresh = None;
                        this.refresh(cx);
                    }
                    Err(err) => this.notice = Some(format!("Sign-in failed: {err}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        let tokens = TokenStore::new(self.store.clone(), &self.api_url);
        cx.background_spawn(async move { tokens.clear() }).detach();
        self.token = None;
        self.cache.user = None;
        self.save_cache();
        cx.notify();
    }

    // Plumbing

    /// Runs a blocking API call off the UI thread and applies a success on the UI thread.
    fn call<R: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        request: impl FnOnce(Api) -> Result<R, ApiError> + Send + 'static,
        apply: impl FnOnce(&mut Self, R, &mut Context<Self>) + 'static,
    ) {
        let api = self.api();
        let task = cx.background_spawn(async move { request(api) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(value) => {
                        this.notice = None;
                        apply(this, value, cx);
                    }
                    Err(err) => this.on_error(err, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_error(&mut self, err: ApiError, cx: &mut Context<Self>) {
        self.notice = Some(match err {
            ApiError::Offline(_) => "Offline. Your timer keeps working; sessions sync later.".into(),
            ApiError::Unauthorized => {
                // Requests made together all fail; only the first one still sees the token.
                if self.token.take().is_some() {
                    let tokens = TokenStore::new(self.store.clone(), &self.api_url);
                    cx.background_spawn(async move {
                        tokens.clear();
                        crate::notify::session_expired();
                    })
                    .detach();
                }
                "Your session expired. Sign in again to sync.".into()
            }
            other => other.to_string(),
        });
    }

    fn reject(&mut self, sessions: Vec<FocusSessionInput>) {
        if sessions.is_empty() {
            return;
        }
        self.rejected.extend(sessions);
        if let Err(err) = self.store.save_rejected(&self.rejected) {
            eprintln!("pomodoru: could not save rejected sessions: {err:#}");
        }
    }

    fn save_cache(&self) {
        if let Err(err) = self.store.save_cache(&self.cache) {
            eprintln!("pomodoru: could not save cache: {err:#}");
        }
    }

    fn save_outbox(&self) {
        if let Err(err) = self.store.save_outbox(&self.outbox) {
            eprintln!("pomodoru: could not save outbox: {err:#}");
        }
    }
}

pub fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Focus => "Focus",
        Phase::ShortBreak => "Short break",
        Phase::LongBreak => "Long break",
    }
}

pub fn countdown(seconds: f64) -> String {
    let total = seconds.max(0.0).ceil() as i64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

pub fn remaining_now(state: &TimerState, settings: &TimerSettings, phase: Phase) -> f64 {
    match state {
        TimerState::Idle { .. } => planned_seconds(phase, settings) as f64,
        _ => timer::remaining_seconds(state, now_ms()),
    }
}
