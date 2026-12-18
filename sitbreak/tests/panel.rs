use std::time::{Duration, Instant};

use sitbreak::config::Config;
use sitbreak::i18n::Language;
use sitbreak::panel::{self, BREAK, IDLE, OFF, PAUSED, WARN};
use sitbreak::session::Session;

fn config(work: u64, warn: u64, countdown: bool) -> Config {
    Config {
        work: Duration::from_secs(work),
        break_len: Duration::from_secs(900),
        idle_pause: Duration::from_secs(60),
        panel_countdown: countdown,
        panel_warn: Duration::from_secs(warn),
        language: Language::En,
    }
}

fn working(config: &Config, work: u64) -> Session {
    let mut session = Session::new(config);
    session.work = Duration::from_secs(work);
    session
}

#[test]
fn hidden_until_the_warn_window() {
    let cfg = config(3600, 300, true);
    let now = Instant::now();

    let early = working(&cfg, 1000);
    let info = panel::info(&cfg, &early, Duration::ZERO, now);
    assert_eq!(info.state, OFF);
    assert_eq!(info.text, "");

    let late = working(&cfg, 3200);
    let info = panel::info(&cfg, &late, Duration::ZERO, now);
    assert_eq!(info.state, OFF);

    let late = working(&cfg, 3400);
    let info = panel::info(&cfg, &late, Duration::ZERO, now);
    assert_eq!(info.state, WARN);
    assert_eq!(info.text, "Break in 03:20");
    assert!(!info.urgent);
}

#[test]
fn warn_of_zero_always_shows_the_countdown() {
    let cfg = config(3600, 0, true);
    let session = working(&cfg, 10);
    let info = panel::info(&cfg, &session, Duration::ZERO, Instant::now());
    assert_eq!(info.state, WARN);
    assert_eq!(info.text, "Break in 59:50");
}

#[test]
fn last_minute_is_urgent() {
    let cfg = config(3600, 300, true);
    let now = Instant::now();

    let soon = working(&cfg, 3540);
    assert!(panel::info(&cfg, &soon, Duration::ZERO, now).urgent);

    let later = working(&cfg, 3500);
    assert!(!panel::info(&cfg, &later, Duration::ZERO, now).urgent);
}

#[test]
fn paused_and_idle_stay_visible_but_dim() {
    let cfg = config(3600, 300, true);
    let now = Instant::now();

    let mut paused = working(&cfg, 3400);
    paused.paused = true;
    let info = panel::info(&cfg, &paused, Duration::ZERO, now);
    assert_eq!(info.state, PAUSED);
    assert_eq!(info.text, "Paused 03:20");

    let idle = working(&cfg, 3400);
    let info = panel::info(&cfg, &idle, Duration::from_secs(60), now);
    assert_eq!(info.state, IDLE);
    assert_eq!(info.text, "Break in 03:20");

    let mut paused_but_early = working(&cfg, 1000);
    paused_but_early.paused = true;
    assert_eq!(
        panel::info(&cfg, &paused_but_early, Duration::ZERO, now).state,
        OFF
    );
}

#[test]
fn a_break_is_always_counted_down() {
    let cfg = config(3600, 300, true);
    let now = Instant::now();

    let mut session = working(&cfg, 3599);
    session.tick(Duration::from_secs(5), Duration::ZERO, now);
    let info = panel::info(&cfg, &session, Duration::ZERO, now);
    assert_eq!(info.state, BREAK);
    assert_eq!(info.text, "Break 15:00");
    assert_eq!(info.status, "On break");

    let middle = now + Duration::from_secs(300);
    let info = panel::info(&cfg, &session, Duration::ZERO, middle);
    assert_eq!(info.text, "Break 10:00");
}

#[test]
fn panel_countdown_false_hides_the_break_too() {
    let cfg = config(3600, 300, false);
    let now = Instant::now();

    let mut session = working(&cfg, 3599);
    session.tick(Duration::from_secs(5), Duration::ZERO, now);
    let info = panel::info(&cfg, &session, Duration::ZERO, now);
    assert_eq!(info.state, OFF);
    assert_eq!(info.text, "");
    assert!(!info.details.is_empty());
}

#[test]
fn details_and_labels_follow_the_language() {
    let mut cfg = config(3600, 300, true);
    cfg.language = Language::Zh;
    let session = working(&cfg, 3400);
    let info = panel::info(&cfg, &session, Duration::ZERO, Instant::now());

    assert_eq!(info.text, "03:20 后休息");
    assert_eq!(info.status, "工作中");
    assert_eq!(info.details[1], "距离休息：3分20秒");
    assert_eq!(info.labels.pause, "暂停计时");
    assert_eq!(info.labels.resume, "继续计时");
}

#[test]
fn snapshot_round_trips_through_json() {
    let cfg = config(3600, 300, true);
    let session = working(&cfg, 3200);
    let info = panel::info(&cfg, &session, Duration::ZERO, Instant::now());
    let text = serde_json::to_string(&info).unwrap();
    let back: panel::Info = serde_json::from_str(&text).unwrap();
    assert_eq!(back, info);
}
