use crate::{
    api::Jira,
    cache::Cache,
    config::Config,
    view::{helper::Helper, Calendar, Render},
};
use anyhow::Result;

use crate::api::Nager;
use chrono::Utc;

pub fn execute(
    config: &Config,
    api: &Jira,
    nager: &Nager,
    prev: &bool,
    use_cache: &bool,
) -> Result<()> {
    let today = Utc::now().date_naive();
    let date = if *prev {
        today - chrono::Duration::days(7)
    } else {
        today
    };

    let range = Calendar::range_days_for_week(date)?;
    let cache = Cache::for_date_range("week", &range);
    if *use_cache {
        if let Some(data) = cache.load()? {
            println!("{}", data);
            return Ok(());
        }
    }

    let tasks = api.fetch_worklogs(range.clone())?;
    let holidays = nager.get_holidays_for_range(&range)?;

    let actually_works = api.actually_works()?;
    let output = format!(
        "{}{}",
        Calendar::render(range, tasks, config, Some(holidays))?,
        Calendar::works_on(actually_works)
    );

    println!("{}", output);
    cache.save(&output)?;

    Ok(())
}
