use crate::{
    api::{Jira, Nager},
    config::Config,
    view::{helper::selected_month_range, Calendar, Render},
};
use anyhow::Result;
use chrono::Utc;
use colored::Colorize;

pub fn execute(
    config: &Config,
    api: &Jira,
    nager: &Nager,
    user: &str,
    month: &Option<u32>,
    year: &Option<i32>,
) -> Result<()> {
    let range = selected_month_range(Utc::now().date_naive(), *month, *year)?;
    let tasks = api.fetch_worklogs_for(range.clone(), api.get_user_key(user)?)?;
    let holidays = nager.get_holidays_for_range(&range)?;

    println!(
        "{}",
        format!("👀 Peeking at {}'s worklogs", user).yellow().bold()
    );
    println!(
        "{}",
        Calendar::render(range, tasks, config, Some(holidays))?
    );
    Ok(())
}
