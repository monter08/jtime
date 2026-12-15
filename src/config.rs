use anyhow::{Context, Result};
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub jira_url: String,
    pub jira_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nager_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nager_country_code: Option<String>,
    #[serde(default)]
    pub show_weekends: bool,
    #[serde(default = "default_work_hours_per_day")]
    pub work_hours_per_day: f32,
    #[serde(default = "default_show_remaining_per_day")]
    pub show_remaining_per_day: bool,
}

fn default_work_hours_per_day() -> f32 {
    8.0
}

fn default_show_remaining_per_day() -> bool {
    true
}

/// Normalize a Jira address to the bare host (and optional path) the API client expects:
/// trims whitespace, the `https://`/`http://` scheme and trailing slashes.
pub fn normalize_jira_host(raw: &str) -> String {
    let raw = raw.trim();
    let without_scheme = ["https://", "http://"]
        .iter()
        .find_map(|scheme| {
            raw.get(..scheme.len())
                .filter(|prefix| prefix.eq_ignore_ascii_case(scheme))
                .map(|_| &raw[scheme.len()..])
        })
        .unwrap_or(raw);
    without_scheme.trim_end_matches('/').to_string()
}

impl Config {
    fn file_path() -> Result<String> {
        let home = std::env::var("HOME").context("Failed to get home directory")?;
        Ok(format!("{}/.config/jtime/config.json", home))
    }

    /// Load the saved configuration without ever prompting.
    /// Returns `Ok(None)` when no configuration file exists yet.
    pub fn load_existing() -> Result<Option<Self>> {
        let path = Self::file_path()?;
        match std::fs::File::open(&path) {
            Ok(file) => {
                let mut config: Config = serde_json::from_reader(file)?;
                // Accept a hand-edited config with a full URL.
                config.jira_url = normalize_jira_host(&config.jira_url);
                Ok(Some(config))
            }
            Err(_) => Ok(None),
        }
    }

    pub fn load() -> Result<Self> {
        if let Some(config) = Self::load_existing()? {
            return Ok(config);
        }

        let config = Config::prompt()?;
        config.save()?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::file_path()?;
        if let Some(parent) = std::path::Path::new(&path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = std::fs::File::create(&path)?;
        serde_json::to_writer(file, self)?;
        Ok(())
    }

    pub fn prompt() -> Result<Self> {
        println!(
            "{}\nEnter Jira host (e.g. jira.your-company.com):",
            "Hello! :) Let's set up your Jira CLI configuration.".green()
        );

        let mut jira_url = String::new();
        std::io::stdin().read_line(&mut jira_url)?;
        let jira_url = normalize_jira_host(&jira_url);

        println!("Enter Jira token (Get from: https://{}/secure/ViewProfile.jspa?selectedTab=com.atlassian.pats.pats-plugin:jira-user-personal-access-tokens):", jira_url);
        let mut jira_token = String::new();
        std::io::stdin().read_line(&mut jira_token)?;
        jira_token = jira_token.trim().to_string();

        Ok(Config {
            jira_url,
            jira_token,
            nager_url: None,
            nager_country_code: None,
            show_weekends: false,
            work_hours_per_day: default_work_hours_per_day(),
            show_remaining_per_day: default_show_remaining_per_day(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_jira_host;

    #[test]
    fn normalize_jira_host_strips_scheme_and_slashes() {
        for input in [
            "jira.example.com",
            "https://jira.example.com",
            "http://jira.example.com/",
            "  HTTPS://jira.example.com//\n",
        ] {
            assert_eq!(normalize_jira_host(input), "jira.example.com", "{input:?}");
        }
        assert_eq!(
            normalize_jira_host("https://example.com/jira/"),
            "example.com/jira"
        );
    }
}
