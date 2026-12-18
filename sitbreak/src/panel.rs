use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::i18n::{self, Language};
use crate::session::{Phase, Session};

/// Nothing to show in the desktop panel.
pub const OFF: &str = "off";
/// Working and the break is close: show the countdown.
pub const WARN: &str = "warn";
/// The work timer is stopped because there is no input: show the countdown dimmed.
pub const IDLE: &str = "idle";
/// The work timer is paused by the user: show the countdown dimmed.
pub const PAUSED: &str = "paused";
/// On break: show how much of the break is left.
pub const BREAK: &str = "break";

/// Inside this many seconds the countdown is highlighted.
const URGENT_SECONDS: u64 = 60;

/// Everything a desktop panel needs to draw the countdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Info {
    pub state: String,
    /// Text for the panel. Empty when `state` is `off`.
    pub text: String,
    /// Translated state name for the panel menu header.
    pub status: String,
    pub urgent: bool,
    /// Detail lines for the panel menu.
    pub details: Vec<String>,
    pub labels: Labels,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Labels {
    pub pause: String,
    pub resume: String,
    pub reload: String,
}

pub fn info(config: &Config, session: &Session, idle: Duration, now: Instant) -> Info {
    let language = config.language;
    let (state, secs) = match session.phase {
        _ if !config.panel_countdown => (OFF, 0),
        Phase::Breaking => (
            BREAK,
            session
                .break_remaining(now)
                .unwrap_or(Duration::ZERO)
                .as_secs(),
        ),
        Phase::Working => {
            let until = session.until_break();
            if session.paused {
                (PAUSED, until.as_secs())
            } else if idle >= config.idle_pause {
                (IDLE, until.as_secs())
            } else {
                (WARN, until.as_secs())
            }
        }
    };

    // A break countdown is always worth showing. The work countdown only shows
    // once the break is within panel_warn, and panel_warn = 0 means always.
    let shown = state == BREAK
        || (state != OFF
            && (config.panel_warn.is_zero() || Duration::from_secs(secs) <= config.panel_warn));
    let state = if shown { state } else { OFF };
    let text = if state == OFF {
        String::new()
    } else {
        i18n::panel_text(language, state, secs)
    };

    let phase = match session.phase {
        Phase::Working => "working",
        Phase::Breaking => "breaking",
    };
    Info {
        state: state.to_string(),
        text,
        status: status_text(
            language,
            session.phase,
            session.paused,
            idle >= config.idle_pause,
        ),
        urgent: state == WARN && secs <= URGENT_SECONDS,
        details: i18n::status_lines(
            language,
            phase,
            session.work.as_secs(),
            session.work_limit.as_secs(),
            session
                .break_remaining(now)
                .unwrap_or(Duration::ZERO)
                .as_secs(),
            session.break_len.as_secs(),
            idle.as_secs(),
        ),
        labels: Labels {
            pause: i18n::user_message(language, "menu-pause"),
            resume: i18n::user_message(language, "menu-resume"),
            reload: i18n::user_message(language, "menu-reload"),
        },
    }
}

fn status_text(language: Language, phase: Phase, paused: bool, idle_paused: bool) -> String {
    if phase == Phase::Breaking {
        return i18n::state_label(language, "breaking", false);
    }
    if paused {
        return i18n::state_label(language, "working", true);
    }
    if idle_paused {
        return i18n::user_message(language, "panel-idle");
    }
    i18n::user_message(language, "panel-working")
}
