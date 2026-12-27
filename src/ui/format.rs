use crate::github::Error;
use crate::library::{CATEGORIES, Repository, UNCATEGORIZED};
use chrono::{DateTime, Local, Utc};
use cpui::{i18n, t};

pub(super) fn category_name(id: &str) -> String {
    if id == UNCATEGORIZED {
        t!("category-uncategorized").to_string()
    } else if CATEGORIES.iter().any(|&(key, _)| key == id) {
        t!(&format!("category-{id}")).to_string()
    } else {
        t!("auto").to_string()
    }
}

pub(super) fn description(repo: &Repository) -> String {
    repo.description_text
        .as_ref()
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| t!("no-description").to_string())
}

pub(super) fn language(repo: &Repository) -> String {
    repo.language
        .as_ref()
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| t!("unknown").to_string())
}

pub(super) fn date(time: DateTime<Utc>, with_time: bool) -> String {
    let local = time.with_timezone(&Local);
    let chinese = i18n::language().as_deref() == Some("zh-CN");
    let pattern = match (chinese, with_time) {
        (true, false) => "%Y/%-m/%-d",
        (true, true) => "%Y/%-m/%-d %H:%M",
        (false, false) => "%-m/%-d/%Y",
        (false, true) => "%-m/%-d/%Y, %-I:%M %p",
    };
    local.format(pattern).to_string()
}

pub(super) fn count(number: i64) -> String {
    let mut text = number.to_string();
    let mut end = text.len();
    while end > 3 + usize::from(number < 0) {
        end -= 3;
        text.insert(end, ',');
    }
    text
}

pub(super) fn message(error: &Error) -> String {
    match error {
        Error::Keychain(code) => t!("error-keychain", code = code.to_string().as_str()).to_string(),
        Error::InvalidCredential => t!("error-credential").to_string(),
        Error::MissingToken => t!("error-missing").to_string(),
        Error::InvalidToken => t!("error-token").to_string(),
        Error::WrongAccount => t!("error-wrong-account").to_string(),
        Error::InvalidName => t!("error-name").to_string(),
        Error::InvalidResponse => t!("error-response").to_string(),
        Error::Network => t!("error-network").to_string(),
        Error::RateLimit(Some(time)) => {
            t!("error-reset", time = date(*time, true).as_str()).to_string()
        }
        Error::RateLimit(None) => t!("error-rate").to_string(),
        Error::Permission(details) => {
            let mut text = t!("error-permission").to_string();
            if !details.is_empty() {
                text.push('\n');
                text.push_str(details);
            }
            text
        }
        Error::Http(code) => t!("error-http", code = code.to_string().as_str()).to_string(),
        Error::Interrupted => t!("error-task").to_string(),
        #[cfg(not(target_os = "macos"))]
        Error::Unsupported => t!("error-platform").to_string(),
    }
}
