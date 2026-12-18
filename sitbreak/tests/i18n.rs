use sitbreak::i18n::{self, Language};

#[test]
fn formats_durations() {
    assert_eq!(i18n::format_duration(Language::En, 3661), "1h 01m 01s");
    assert_eq!(i18n::format_duration(Language::Zh, 3661), "1小时01分01秒");
    assert_eq!(i18n::format_duration(Language::En, 5), "5s");
}

#[test]
fn formats_panel_clock() {
    assert_eq!(i18n::format_clock(400), "06:40");
    assert_eq!(i18n::format_clock(3723), "1:02:03");
    assert_eq!(
        i18n::panel_text(Language::En, "warn", 400),
        "Break in 06:40"
    );
    assert_eq!(i18n::panel_text(Language::Zh, "warn", 400), "06:40 后休息");
    assert_eq!(i18n::panel_text(Language::Zh, "break", 900), "休息中 15:00");
    assert_eq!(
        i18n::panel_text(Language::En, "paused", 400),
        "Paused 06:40"
    );
}

#[test]
fn status_lines_are_shared_with_the_panel() {
    let lines = i18n::status_lines(Language::En, "working", 60, 3600, 0, 900, 5);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[1], "Until break: 59m 00s");

    let lines = i18n::status_lines(Language::Zh, "breaking", 0, 3600, 300, 900, 5);
    assert_eq!(lines[1], "剩余休息：5分00秒 / 15分00秒");
}

#[test]
fn translates_message_codes() {
    assert_eq!(
        i18n::user_message(Language::En, "paused"),
        "Work timer paused"
    );
    assert_eq!(i18n::user_message(Language::Zh, "paused"), "已暂停计时");
    assert_eq!(
        i18n::user_message(Language::En, "unknown:foo"),
        "Unknown command foo"
    );
}
