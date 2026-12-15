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
            Ok(file) => Ok(Some(serde_json::from_reader(file)?)),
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
            "{}\nEnter Jira URL:",
            "Hello! :) Let's set up your Jira CLI configuration.".green()
        );

        let mut jira_url = String::new();
        std::io::stdin().read_line(&mut jira_url)?;
        jira_url = jira_url.trim().to_string();

        println!("Enter Jira token (Get from: {}/secure/ViewProfile.jspa?selectedTab=com.atlassian.pats.pats-plugin:jira-user-personal-access-tokens):", jira_url);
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
