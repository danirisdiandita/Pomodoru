//! Writes demo projects, a year of stats, a running focus run and two unsynced sessions into a
//! data dir, for screenshots and manual testing without a backend:
//! `cargo run --example seed_demo -- /tmp/pomodoru-demo && POMODORU_DATA_DIR=/tmp/pomodoru-demo cargo run`

use pomodoru::dates::{year_grid, Day};
use pomodoru::model::{
    FocusSessionInput, MonthStats, Project, SessionStatus, Stats, StatsDay, TimerSettings,
};
use pomodoru::store::{stats_key, Cache, Store};
use pomodoru::timer::{reduce, Phase, TimerEvent, TimerState};

fn main() -> anyhow::Result<()> {
    let dir = std::env::args().nth(1).expect("usage: seed_demo <data dir>");
    let store = Store::new(dir.into());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64;
    let today = Day::today();

    let project = |id: &str, name: &str, description: &str, target: u32, weekdays: Vec<u8>| Project {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        target_minutes: target,
        weekdays,
        archived_at: None,
        created_at: now,
        updated_at: now,
    };
    let projects = vec![
        project("8c1d2e3f-0000-4000-8000-000000000001", "Thesis", "Chapter drafts and edits", 120, vec![1, 2, 3, 4, 5]),
        project("8c1d2e3f-0000-4000-8000-000000000002", "Rust practice", "", 45, vec![1, 3, 5, 6]),
        project("8c1d2e3f-0000-4000-8000-000000000003", "Reading", "Papers and books", 30, vec![0, 6]),
    ];

    let mut seed: u64 = 42;
    let mut rand = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as u32
    };
    let mut cache = Cache {
        projects: projects.clone(),
        settings: TimerSettings::default(),
        selected_project_id: Some(projects[0].id.clone()),
        ..Default::default()
    };
    let mut per_project: Vec<Vec<StatsDay>> = vec![vec![]; projects.len()];
    let mut all = vec![];
    for cell in year_grid(today.year).into_iter().filter(|c| c.date <= today) {
        let weekday = cell.date.weekday() as u8;
        let (mut minutes_all, mut target_all) = (0, 0);
        for (i, p) in projects.iter().enumerate() {
            let target = if p.weekdays.contains(&weekday) { p.target_minutes } else { 0 };
            let roll = rand() % 100;
            let minutes = if target == 0 {
                if roll < 8 { 25 } else { 0 }
            } else if roll < 18 {
                0
            } else {
                (target * (40 + rand() % 90) / 100) / 5 * 5
            };
            per_project[i].push(day(&cell.date.iso(), minutes, target));
            minutes_all += minutes;
            target_all += target;
        }
        all.push(day(&cell.date.iso(), minutes_all, target_all));
    }
    cache.stats.insert(stats_key(today.year, None), stats(today, all));
    for (p, days) in projects.iter().zip(per_project) {
        cache.stats.insert(stats_key(today.year, Some(&p.id)), stats(today, days));
    }
    store.save_cache(&cache)?;

    let started = now - 7 * 60_000 - 23_000;
    let running = reduce(
        &TimerState::Idle { completed_focus_count: 2, last_phase: Some(Phase::ShortBreak), updated_at: started },
        TimerEvent::Start {
            at: started,
            id: "5b0c6a1e-1111-4aaa-8bbb-000000000001".into(),
            phase: Phase::Focus,
            project_id: Some(projects[0].id.clone()),
            planned_seconds: 25 * 60,
        },
    )
    .state;
    store.save_timer(&running)?;

    let session = |n: i64| FocusSessionInput {
        id: format!("5b0c6a1e-2222-4aaa-8bbb-00000000000{n}"),
        project_id: projects[0].id.clone(),
        started_at: now - n * 3_600_000,
        ended_at: now - n * 3_600_000 + 1_500_000,
        planned_seconds: 1500,
        focused_seconds: 1500,
        status: SessionStatus::Completed,
        description: None,
    };
    store.save_outbox(&[session(1), session(2)])?;
    println!("seeded {}", store.dir().display());
    Ok(())
}

fn day(date: &str, minutes: u32, target: u32) -> StatsDay {
    let level = if target > 0 { (minutes * 4 / target).min(4) as u8 } else { (minutes > 0) as u8 };
    StatsDay { date: date.into(), minutes, target, level }
}

fn stats(today: Day, days: Vec<StatsDay>) -> Stats {
    let hit = |d: &StatsDay| d.target > 0 && d.minutes >= d.target;
    let (mut longest, mut run) = (0, 0);
    for d in days.iter().filter(|d| d.target > 0) {
        run = if hit(d) { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let mut current = 0;
    for (i, d) in days.iter().rev().filter(|d| d.target > 0).enumerate() {
        if hit(d) {
            current += 1;
        } else if !(i == 0 && d.date == today.iso()) {
            break;
        }
    }
    let month_prefix = format!("{:04}-{:02}", today.year, today.month);
    let month: Vec<_> = days.iter().filter(|d| d.date.starts_with(&month_prefix) && d.target > 0).collect();
    Stats {
        year: today.year,
        total_minutes: days.iter().map(|d| d.minutes).sum(),
        current_streak: current,
        longest_streak: longest,
        month: MonthStats {
            hit_days: month.iter().filter(|d| hit(d)).count() as u32,
            scheduled_days: month.len() as u32,
        },
        days,
    }
}
