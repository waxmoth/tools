use std::time::Duration;

use sitbreak::config::Config;
use sitbreak::i18n::Language;

#[test]
fn defaults_when_empty() {
    let cfg = Config::parse("").unwrap();
    assert_eq!(cfg.work, Duration::from_secs(3600));
    assert_eq!(cfg.break_len, Duration::from_secs(900));
    assert_eq!(cfg.idle_pause, Duration::from_secs(60));
    assert!(cfg.panel_countdown);
    assert_eq!(cfg.panel_warn, Duration::from_secs(300));
}

#[test]
fn seconds_override_minutes() {
    let cfg = Config::parse("work_seconds = 12\nbreak_seconds = 5\n").unwrap();
    assert_eq!(cfg.work, Duration::from_secs(12));
    assert_eq!(cfg.break_len, Duration::from_secs(5));
}

#[test]
fn rejects_zero() {
    assert!(Config::parse("work_minutes = 0\n").is_err());
}

#[test]
fn language_setting() {
    let cfg = Config::parse("language = \"zh\"\n").unwrap();
    assert_eq!(cfg.language, Language::Zh);
    assert!(Config::parse("language = \"fr\"\n").is_err());
}

#[test]
fn panel_countdown_options() {
    let cfg = Config::parse("panel_countdown = false\npanel_warn_minutes = 10\n").unwrap();
    assert!(!cfg.panel_countdown);
    assert_eq!(cfg.panel_warn, Duration::from_secs(600));

    let cfg = Config::parse("panel_warn_seconds = 20\n").unwrap();
    assert_eq!(cfg.panel_warn, Duration::from_secs(20));
}

#[test]
fn panel_warn_may_be_zero_but_not_negative() {
    let cfg = Config::parse("panel_warn_minutes = 0\n").unwrap();
    assert_eq!(cfg.panel_warn, Duration::ZERO);
    assert!(Config::parse("panel_warn_minutes = 721\n").is_err());
}
