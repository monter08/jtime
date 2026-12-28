use crate::api::{Jira, Nager};
use crate::cli::{Cli, Commands};
use crate::commands;
use crate::config::Config;
use anyhow::Result;
use colored::Colorize;

pub struct App {
    api: Jira,
    nager: Nager,
    config: Config,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let api = Jira::new(config.jira_url.clone(), config.jira_token.clone());
        let nager = Nager::new(config.nager_url.clone(), config.nager_country_code.clone());
        Ok(Self { api, nager, config })
    }

    pub fn run(&self, cli: &Cli) -> Result<()> {
        match &cli.command {
            Commands::Log {
                task,
                time,
                day,
                comment,
                yes,
                option_time,
                option_day,
                option_comment,
            } => {
                let time = match option_time {
                    None => time,
                    Some(v) => &Some(v.to_string()),
                };
                let day = match option_day {
                    None => day,
                    Some(v) => &Some(v.to_string()),
                };
                let comment = match option_comment {
                    None => comment,
                    Some(v) => &Some(v.to_string()),
                };

                let logged =
                    commands::log::execute(&self.api, &self.nager, task, time, day, comment, yes)?;
                if logged {
                    commands::month::execute(
                        &self.config,
                        &self.api,
                        &self.nager,
                        &false,
                        &None,
                        &None,
                    )?;
                }
            }
            Commands::Month { cache, month, year } => {
                commands::month::execute(&self.config, &self.api, &self.nager, cache, month, year)?
            }
            Commands::Peek { user, month, year } => {
                commands::peek::execute(&self.config, &self.api, &self.nager, user, month, year)?
            }

            Commands::Week { cache, prev } => {
                commands::week::execute(&self.config, &self.api, &self.nager, prev, cache)?
            }
            Commands::Config {
                url,
                token,
                nager_url,
                nager_country_code,
                show_weekends,
                work_hours_per_day,
                show_remaining_per_day,
            } => commands::config::execute(
                self.config.clone(),
                commands::config::ConfigArgs {
                    url,
                    token,
                    nager_url,
                    nager_country_code,
                    show_weekends,
                    work_hours_per_day,
                    show_remaining_per_day,
                },
            )?,
            Commands::Update => commands::update::execute()?,
        }
        self.check_for_updates()
    }

    pub fn check_for_updates(&self) -> Result<()> {
        let latest_version = commands::update::get_latest_version()?;
        if commands::update::current_version() != latest_version {
            println!(
                "{}",
                format!(
                    "A new version is available: {} (current: {})",
                    latest_version.trim().green(),
                    commands::update::current_version().red()
                )
                .yellow(),
            );
            println!("Run `{}` to update.", "jtime update".green());
        }
        Ok(())
    }
}
