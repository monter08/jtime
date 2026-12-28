// Exercise the real CLI and range-scoped cache without accessing Jira or Nager.
// Unix uses TMPDIR for std::env::temp_dir(); production CI runs on Linux.
#![cfg(unix)]

use std::{fs, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn month_cache_returns_only_the_requested_year_and_month() {
    let fixture = Fixture(std::env::temp_dir().join(format!(
        "jtime-calendar-cli-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos()
    )));
    let config_dir = fixture.0.join(".config/jtime");
    fs::create_dir_all(&config_dir).unwrap();
    fs::write(
        config_dir.join("config.json"),
        r#"{"jira_url":"127.0.0.1:1","jira_token":"test-only"}"#,
    )
    .unwrap();
    fs::write(
        fixture.0.join("jira-cli-cache-latest-version.json"),
        env!("CARGO_PKG_VERSION"),
    )
    .unwrap();
    for (name, value) in [
        ("jira-cli-cache-month.json", "stale generic cache"),
        (
            "jira-cli-cache-month-2026-11-30-2027-01-03.json",
            "December 2026",
        ),
        (
            "jira-cli-cache-month-2026-12-28-2027-01-31.json",
            "January 2027",
        ),
    ] {
        fs::write(fixture.0.join(name), value).unwrap();
    }
    for (month, year, expected) in [
        ("12", "2026", "December 2026"),
        ("1", "2027", "January 2027"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_jtime"))
            .args(["month", "-m", month, "--year", year, "--cache"])
            .env("HOME", &fixture.0)
            .env("TMPDIR", &fixture.0)
            .env_remove("COMPLETE")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    }
}
