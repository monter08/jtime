use super::Calendar;
use crate::api::nager::HolidayMap;
use crate::config::Config;
use crate::models::{DateRange, Task, WorkLogList, WorkLogListExt};
use anyhow::Result;
use chrono::{Datelike, NaiveDate};
use cli_table::{format::Justify, Cell, CellStruct, Style, Table};
use colored::Colorize;

pub trait Render {
    fn render(
        range: DateRange,
        tasks: WorkLogList,
        config: &Config,
        holiday_map: Option<HolidayMap>,
    ) -> Result<String>;
    fn works_on(tasks: Vec<Task>) -> String;
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn parse_time_to_hours(time_spent: &str, work_hours_per_day: f32) -> f32 {
    time_spent.split_whitespace().fold(0.0f32, |acc, token| {
        let val = token[..token.len() - 1].parse::<f32>().unwrap_or(0.0);
        acc + match token.chars().last() {
            Some('d') => val * work_hours_per_day,
            Some('h') => val,
            Some('m') => val / 60.0,
            _ => 0.0,
        }
    })
}

fn style_day_number(day: NaiveDate, tasks: &WorkLogList, holiday: &Option<String>) -> String {
    let today = chrono::Local::now().naive_local().date();
    let num = day.day().to_string().yellow();
    let is_weekend = day.weekday().number_from_monday() >= 6;
    let is_empty_today = tasks.is_empty() && day == today;
    let is_today = day == today;

    match (holiday.is_some(), is_weekend, is_empty_today, is_today) {
        (true, ..) => num.cyan(),
        (_, true, ..) => num.dimmed(),
        (_, _, true, ..) => num.red(),
        (_, _, _, true) => num.blue(),
        _ => num,
    }
    .to_string()
}

fn format_tasks(tasks: &WorkLogList, holiday: &Option<String>) -> String {
    let mut task_text = tasks
        .iter()
        .map(|t| {
            let task_display = t.task.green();
            match t.time_spent.as_str() {
                "1d" => task_display.to_string(),
                _ => format!("{} ({})", task_display, t.time_spent.dimmed()),
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    if let Some(holiday_name) = holiday {
        task_text = format!(
            "{}{}",
            holiday_name.bold().cyan(),
            if task_text.is_empty() {
                String::new()
            } else {
                format!("\n{}", task_text)
            }
        );
    }

    if task_text.is_empty() {
        "-".to_string()
    } else {
        task_text
    }
}

fn format_hours_info(
    day: NaiveDate,
    tasks: &WorkLogList,
    total_hours: f32,
    holiday: &Option<String>,
    work_hours_per_day: f32,
    show_remaining_per_day: bool,
) -> String {
    let today = chrono::Local::now().naive_local().date();
    let is_past_or_today = day <= today;

    if !tasks.is_empty() {
        let total_text = format!("total: {}h", total_hours).on_bright_black().white();

        if total_hours > work_hours_per_day {
            let overflow = total_hours - work_hours_per_day;
            let overflow_text = format!("overtime: +{}h", overflow).on_purple().white();
            format!("---\n{}\n{}", total_text, overflow_text)
        } else if total_hours < work_hours_per_day {
            if show_remaining_per_day {
                let time_left = work_hours_per_day - total_hours;
                let time_left_text = format!("remaining: -{}h", time_left).on_red().white();
                format!("---\n{}\n{}", total_text, time_left_text)
            } else {
                format!("---\n{}", total_text)
            }
        } else {
            format!("---\n{}", total_text)
        }
    } else if is_past_or_today && holiday.is_none() {
        let is_weekend = day.weekday().number_from_monday() >= 6;
        if !is_weekend && show_remaining_per_day {
            format!(
                "---\n{}",
                format!("remaining: -{}h", work_hours_per_day)
                    .on_red()
                    .white()
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    }
}

impl Render for Calendar {
    fn render(
        range: DateRange,
        tasks: WorkLogList,
        config: &Config,
        holiday_map: Option<HolidayMap>,
    ) -> Result<String> {
        let show_weekends = config.show_weekends;
        let weekday_limit = if show_weekends { WEEKDAYS.len() } else { 5 };
        let holiday_map = holiday_map.unwrap_or_default();
        let table = range
            .days(show_weekends)
            .chunks(weekday_limit)
            .map(|week| {
                week.iter()
                    .map(|day| {
                        render_cell(
                            *day,
                            &tasks.get_by_day(*day),
                            holiday_map
                                .get(&day.format("%Y-%m-%d").to_string())
                                .cloned(),
                            config.work_hours_per_day,
                            config.show_remaining_per_day,
                        )
                    })
                    .collect()
            })
            .collect::<Vec<Vec<CellStruct>>>()
            .table()
            .title(
                WEEKDAYS[0..weekday_limit]
                    .iter()
                    .map(|&day| day.cell().justify(Justify::Center))
                    .collect::<Vec<_>>(),
            )
            .bold(true);

        Ok(table.display()?.to_string())
    }

    fn works_on(tasks: Vec<Task>) -> String {
        format!(
            "Actually you work on:\n{}",
            tasks
                .iter()
                .map(|f| format!("[{}] {}", f.id.green(), f.name))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

fn render_cell(
    day: NaiveDate,
    tasks: &WorkLogList,
    holiday: Option<String>,
    work_hours_per_day: f32,
    show_remaining_per_day: bool,
) -> CellStruct {
    let total_hours: f32 = tasks
        .iter()
        .map(|t| parse_time_to_hours(&t.time_spent, work_hours_per_day))
        .sum();

    let day_num = style_day_number(day, tasks, &holiday);
    let task_text = format_tasks(tasks, &holiday);
    let hours_info = format_hours_info(
        day,
        tasks,
        total_hours,
        &holiday,
        work_hours_per_day,
        show_remaining_per_day,
    );

    let combined_text = if hours_info.is_empty() {
        task_text
    } else {
        format!("{}\n{}", task_text, hours_info)
    };

    let ansi_regex = regex::Regex::new(r"\x1B\[[0-9;]*[mK]").unwrap();
    let width = combined_text
        .lines()
        .map(|line| ansi_regex.replace_all(line, "").len())
        .max()
        .unwrap_or(0);

    format!("{:^width$}\n{}", day_num, combined_text, width = width)
        .cell()
        .justify(Justify::Center)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::WorkLog;
    use chrono::{TimeZone, Utc};

    fn log(d: u32, task: &str, spent: &str) -> WorkLog {
        WorkLog {
            day: Utc.with_ymd_and_hms(2025, 3, d, 9, 0, 0).unwrap(),
            task: task.to_string(),
            time_spent: spent.to_string(),
        }
    }

    fn config(show_weekends: bool) -> Config {
        Config {
            jira_url: String::new(),
            jira_token: String::new(),
            nager_url: None,
            nager_country_code: None,
            show_weekends,
            work_hours_per_day: 8.0,
            show_remaining_per_day: true,
        }
    }

    fn render_week(show_weekends: bool) -> String {
        let tasks = vec![
            log(3, "PROJ-1", "1d"),
            log(4, "PROJ-2", "4h"),
            log(4, "PROJ-3", "2h 30m"),
            log(5, "LONGPROJECT-12345", "6h"),
            log(5, "X-1", "3h"),
            log(8, "WKND-1", "1h"),
        ];
        let mut holidays = HolidayMap::new();
        holidays.insert("2025-03-06".to_string(), "Some Holiday".to_string());
        let range = DateRange {
            from: NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(),
            to: NaiveDate::from_ymd_opt(2025, 3, 9).unwrap(),
        };
        let out = Calendar::render(range, tasks, &config(show_weekends), Some(holidays)).unwrap();
        regex::Regex::new(r"\x1B\[[0-9;]*m")
            .unwrap()
            .replace_all(&out, "")
            .into_owned()
    }

    #[test]
    fn renders_week_table_layout() {
        let expected = "\
+-----------+------------------+------------------------+--------------+----------------+
|    Mon    |       Tue        |          Wed           |     Thu      |      Fri       |
+-----------+------------------+------------------------+--------------+----------------+
|     3     |        4         |           5            |      6       |       7        |
| PROJ-1    | PROJ-2 (4h)      | LONGPROJECT-12345 (6h) | Some Holiday | -              |
| ---       | PROJ-3 (2h 30m)  | X-1 (3h)               |              | ---            |
| total: 8h | ---              | ---                    |              | remaining: -8h |
|           | total: 6.5h      | total: 9h              |              |                |
|           | remaining: -1.5h | overtime: +1h          |              |                |
+-----------+------------------+------------------------+--------------+----------------+
";
        assert_eq!(render_week(false), expected);
    }

    #[test]
    fn renders_week_table_layout_with_weekends() {
        let expected = "\
+-----------+------------------+------------------------+--------------+----------------+----------------+-----+
|    Mon    |       Tue        |          Wed           |     Thu      |      Fri       |      Sat       | Sun |
+-----------+------------------+------------------------+--------------+----------------+----------------+-----+
|     3     |        4         |           5            |      6       |       7        |       8        |  9  |
| PROJ-1    | PROJ-2 (4h)      | LONGPROJECT-12345 (6h) | Some Holiday | -              | WKND-1 (1h)    |  -  |
| ---       | PROJ-3 (2h 30m)  | X-1 (3h)               |              | ---            | ---            |     |
| total: 8h | ---              | ---                    |              | remaining: -8h | total: 1h      |     |
|           | total: 6.5h      | total: 9h              |              |                | remaining: -7h |     |
|           | remaining: -1.5h | overtime: +1h          |              |                |                |     |
+-----------+------------------+------------------------+--------------+----------------+----------------+-----+
";
        assert_eq!(render_week(true), expected);
    }
}
