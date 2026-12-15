//! Dynamic shell completion.
//!
//! The shell calls `jtime` itself (with the `COMPLETE` env var set) on every
//! <TAB>, and the functions below produce the candidates. They must never
//! prompt, print or fail: any error simply results in no candidates.

use crate::api::nager::DEFAULT_NAGER_URL;
use crate::api::{Jira, Nager};
use crate::cache::Cache;
use crate::config::Config;
use chrono::{Datelike, Duration, Local, NaiveDate};
use clap_complete::engine::CompletionCandidate;
use std::ffi::OsStr;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn candidate(value: impl Into<String>, help: impl Into<String>) -> CompletionCandidate {
    CompletionCandidate::new(value.into()).help(Some(help.into().into()))
}

fn config() -> Option<Config> {
    Config::load_existing().ok().flatten()
}

fn jira() -> Option<Jira> {
    let config = config()?;
    if config.jira_url.is_empty() || config.jira_token.is_empty() {
        return None;
    }
    Some(Jira::new(config.jira_url, config.jira_token))
}

// ---------------------------------------------------------------- tasks

/// Tasks assigned to the user plus tasks they logged time on recently.
/// Cached, so only the first <TAB> after the cache expires hits Jira.
pub fn tasks() -> Vec<CompletionCandidate> {
    load_tasks()
        .into_iter()
        .map(|(id, summary)| candidate(id, summary))
        .collect()
}

fn load_tasks() -> Vec<(String, String)> {
    let cache = Cache::new("completion_tasks".to_string());
    if let Some(tasks) = cache
        .load()
        .ok()
        .flatten()
        .and_then(|data| serde_json::from_str(&data).ok())
    {
        return tasks;
    }

    let Some(api) = jira() else {
        return Vec::new();
    };
    let mut tasks: Vec<(String, String)> = api
        .actually_works()
        .map(|tasks| tasks.into_iter().map(|t| (t.id, t.name)).collect())
        .unwrap_or_default();

    let today = Local::now().date_naive();
    let range = crate::models::DateRange {
        from: today - Duration::days(45),
        to: today,
    };
    if let Ok(logs) = api.fetch_worklogs(range) {
        for log in logs.into_iter().rev() {
            if !tasks.iter().any(|(id, _)| *id == log.task) {
                tasks.push((log.task, "recently logged".to_string()));
            }
        }
    }

    if !tasks.is_empty() {
        if let Ok(data) = serde_json::to_string(&tasks) {
            let _ = cache.save(&data);
        }
    }
    tasks
}

// ---------------------------------------------------------------- days

/// Days of the current month, `today`/`yesterday`, and day ranges (`2-5`).
pub fn days(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(current) = current.to_str() else {
        return Vec::new();
    };
    day_candidates(Local::now().date_naive(), current)
        .into_iter()
        .map(|(value, help)| candidate(value, help))
        .collect()
}

fn day_candidates(today: NaiveDate, current: &str) -> Vec<(String, String)> {
    let first = today.with_day(1).expect("day 1 always exists");
    let month_days: Vec<NaiveDate> = first
        .iter_days()
        .take_while(|d| d.month() == today.month())
        .collect();
    let describe = |d: &NaiveDate| {
        let mut help = d.format("%a %d.%m").to_string();
        if *d == today {
            help.push_str(" (today)");
        }
        help
    };

    // Range: "<start>-<end>" – complete the end day.
    if let Some((start, end)) = current.split_once('-') {
        let Ok(start) = start.parse::<u32>() else {
            return Vec::new();
        };
        return month_days
            .iter()
            .filter(|d| d.day() > start)
            .map(|d| (format!("{}-{}", start, d.day()), describe(d)))
            .filter(|(value, _)| value[value.find('-').unwrap() + 1..].starts_with(end))
            .collect();
    }

    let mut out = vec![
        ("today".to_string(), describe(&today)),
        (
            "yesterday".to_string(),
            (today - Duration::days(1)).format("%a %d.%m").to_string(),
        ),
    ];
    out.extend(
        month_days
            .iter()
            .map(|d| (d.day().to_string(), describe(d))),
    );
    out.retain(|(value, _)| value.starts_with(current));
    out
}

// ---------------------------------------------------------------- time

pub fn times() -> Vec<CompletionCandidate> {
    let hours_per_day = config().map(|c| c.work_hours_per_day).unwrap_or(8.0);
    time_candidates(hours_per_day)
        .into_iter()
        .map(|(value, help)| candidate(value, help))
        .collect()
}

fn format_hours(hours: f32) -> String {
    let minutes = (hours * 60.0).round() as u32;
    match (minutes / 60, minutes % 60) {
        (h, 0) => format!("{}h", h),
        (0, m) => format!("{}m", m),
        (h, m) => format!("{}h{}m", h, m),
    }
}

fn time_candidates(hours_per_day: f32) -> Vec<(String, String)> {
    let full_day = format_hours(hours_per_day);
    let mut out = vec![(full_day.clone(), "full day".to_string())];
    out.extend(
        ["6h", "4h", "2h", "1h30m", "1h", "30m"]
            .iter()
            .filter(|t| **t != full_day)
            .map(|t| (t.to_string(), String::new())),
    );
    out
}

// ---------------------------------------------------------------- comment

pub fn comments() -> Vec<CompletionCandidate> {
    ["retro", "review, planning"]
        .iter()
        .map(CompletionCandidate::new)
        .collect()
}

// ---------------------------------------------------------------- month

pub fn months() -> Vec<CompletionCandidate> {
    let current = Local::now().month() as usize;
    MONTHS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let help = if i + 1 == current {
                format!("{} (current)", name)
            } else {
                name.to_string()
            };
            candidate((i + 1).to_string(), help)
        })
        .collect()
}

// ---------------------------------------------------------------- users

/// Jira users matching what was typed so far (needs at least one character).
pub fn users(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(current) = current.to_str().filter(|c| !c.is_empty()) else {
        return Vec::new();
    };
    let Some(api) = jira() else {
        return Vec::new();
    };
    api.search_users(current)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _)| name.starts_with(current))
        .map(|(name, display)| candidate(name, display))
        .collect()
}

// ---------------------------------------------------------------- config

pub fn jira_urls() -> Vec<CompletionCandidate> {
    config()
        .map(|c| c.jira_url)
        .filter(|url| !url.is_empty())
        .map(|url| vec![candidate(url, "current")])
        .unwrap_or_default()
}

pub fn nager_urls() -> Vec<CompletionCandidate> {
    let mut out = vec![candidate(DEFAULT_NAGER_URL, "default")];
    if let Some(url) = config().and_then(|c| c.nager_url) {
        if url != DEFAULT_NAGER_URL {
            out.push(candidate(url, "current"));
        }
    }
    out
}

pub fn country_codes() -> Vec<CompletionCandidate> {
    let config = config();
    let nager = Nager::new(
        config.as_ref().and_then(|c| c.nager_url.clone()),
        config.as_ref().and_then(|c| c.nager_country_code.clone()),
    );
    nager
        .available_countries()
        .unwrap_or_default()
        .into_iter()
        .map(|(code, name)| candidate(code, name))
        .collect()
}

pub fn work_hours() -> Vec<CompletionCandidate> {
    ["8", "7.5", "7", "6", "4"]
        .iter()
        .map(|h| candidate(*h, format_hours(h.parse().unwrap())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(c: Vec<(String, String)>) -> Vec<String> {
        c.into_iter().map(|(v, _)| v).collect()
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn day_candidates_cover_whole_month() {
        let all = values(day_candidates(date(2025, 2, 10), ""));
        assert_eq!(all[..2], ["today", "yesterday"]);
        assert_eq!(all.len(), 2 + 28);
        assert_eq!(all.last().unwrap(), "28");
    }

    #[test]
    fn day_candidates_filter_by_prefix() {
        let got = values(day_candidates(date(2025, 3, 10), "2"));
        assert_eq!(
            got,
            ["2", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29"]
        );
        assert_eq!(values(day_candidates(date(2025, 3, 10), "to")), ["today"]);
    }

    #[test]
    fn day_candidates_complete_range_end() {
        let got = values(day_candidates(date(2025, 4, 10), "28-"));
        assert_eq!(got, ["28-29", "28-30"]);
        let got = values(day_candidates(date(2025, 4, 10), "5-1"));
        assert_eq!(
            got,
            ["5-10", "5-11", "5-12", "5-13", "5-14", "5-15", "5-16", "5-17", "5-18", "5-19"]
        );
        assert!(day_candidates(date(2025, 4, 10), "x-").is_empty());
    }

    #[test]
    fn day_candidates_describe_weekday() {
        let got = day_candidates(date(2025, 3, 3), "3");
        assert_eq!(got[0], ("3".to_string(), "Mon 03.03 (today)".to_string()));
    }

    #[test]
    fn time_candidates_start_with_full_day() {
        assert_eq!(values(time_candidates(8.0))[0], "8h");
        let got = values(time_candidates(7.5));
        assert_eq!(got[0], "7h30m");
        assert_eq!(got.len(), 7);
        // the full day is not repeated
        assert_eq!(
            values(time_candidates(6.0))
                .iter()
                .filter(|t| *t == "6h")
                .count(),
            1
        );
    }

    #[test]
    fn format_hours_variants() {
        assert_eq!(format_hours(8.0), "8h");
        assert_eq!(format_hours(7.5), "7h30m");
        assert_eq!(format_hours(0.5), "30m");
    }
}
