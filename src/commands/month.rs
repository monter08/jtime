use crate::{
    api::Jira,
    cache::Cache,
    config::Config,
    view::{helper::selected_month_range, Calendar, Render},
};
use anyhow::Result;

use crate::api::Nager;
use chrono::Utc;

pub fn execute(
    config: &Config,
    api: &Jira,
    nager: &Nager,
    use_cache: &bool,
    month: &Option<u32>,
    year: &Option<i32>,
) -> Result<()> {
    let range = selected_month_range(Utc::now().date_naive(), *month, *year)?;
    let cache = Cache::for_date_range("month", &range);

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
