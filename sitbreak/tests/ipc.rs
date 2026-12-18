use std::time::Duration;

use sitbreak::config::Config;
use sitbreak::i18n::Language;
use sitbreak::ipc::{self, Reply, Shared};
use sitbreak::session::Session;

#[test]
fn panel_snapshot_is_written_for_the_desktop() {
    let dir = std::env::temp_dir().join(format!(
        "sitbreak-panel-test-{}-{}",
        std::process::id(),
        std::time::Instant::now().elapsed().as_nanos()
    ));
    let path = dir.join("run/sitbreak-panel.json");

    let config = Config {
        work: Duration::from_secs(3600),
        break_len: Duration::from_secs(900),
        idle_pause: Duration::from_secs(60),
        panel_countdown: true,
        panel_warn: Duration::from_secs(300),
        language: Language::Zh,
    };
    let mut session = Session::new(&config);
    session.work = Duration::from_secs(3400);
    let shared = Shared {
        config,
        session,
        idle: Duration::from_secs(3),
    };

    let reply = ipc::snapshot(&shared, true, String::new());
    assert_eq!(reply.panel.state, "warn");
    assert_eq!(reply.panel.text, "03:20 后休息");
    assert_eq!(reply.language, "zh");

    ipc::publish(&path, &reply).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let back: Reply = serde_json::from_str(&text).unwrap();
    assert_eq!(back.panel.text, reply.panel.text);
    assert_eq!(back.panel.labels.pause, "暂停计时");
    assert!(back.updated_at > 1_700_000_000);
    assert!(!dir.join("run/sitbreak-panel.json.tmp").exists());

    let _ = std::fs::remove_dir_all(&dir);
}
