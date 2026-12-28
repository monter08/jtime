use super::Calendar;
use crate::models::DateRange;
use anyhow::{anyhow, Result};
use chrono::{Datelike, Duration, NaiveDate};

pub trait Helper {
    fn range_days_for_month(year: i32, month: u32) -> Result<DateRange>;
    fn range_days_for_week(date: NaiveDate) -> Result<DateRange>;
}

impl Helper for Calendar {
    fn range_days_for_month(year: i32, month: u32) -> Result<DateRange> {
        if !(1..=12).contains(&month) {
            return Err(anyhow!("Invalid month"));
        }

        let first_day =
            NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(|| anyhow!("Invalid date"))?;

        let last_day = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)
                .ok_or_else(|| anyhow!("Invalid date"))?
                .pred_opt()
                .ok_or_else(|| anyhow!("Failed to calculate last day of month"))?
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)
                .ok_or_else(|| anyhow!("Invalid date"))?
                .pred_opt()
                .ok_or_else(|| anyhow!("Failed to calculate last day of month"))?
        };

        let monday = first_day
            .checked_sub_signed(Duration::days(
                first_day.weekday().num_days_from_monday() as i64
            ))
            .ok_or_else(|| anyhow!("Failed to calculate Monday date"))?;

        let last_sunday = last_day
            .checked_add_signed(Duration::days(
                6 - last_day.weekday().num_days_from_monday() as i64,
            ))
            .ok_or_else(|| anyhow!("Failed to calculate Sunday date"))?;

        Ok(DateRange {
            from: monday,
            to: last_sunday,
        })
    }
    fn range_days_for_week(date: NaiveDate) -> Result<DateRange> {
        let monday = date
            .checked_sub_signed(Duration::days(date.weekday().num_days_from_monday() as i64))
            .ok_or_else(|| anyhow!("Failed to calculate Monday date"))?;

        let sunday = date
            .checked_add_signed(Duration::days(
                6 - date.weekday().num_days_from_monday() as i64,
            ))
            .ok_or_else(|| anyhow!("Failed to calculate Sunday date"))?;

        Ok(DateRange {
            from: monday,
            to: sunday,
        })
    }
}

/// Resolve the requested month using one reference date, including an explicit year.
pub fn selected_month_range(
    today: NaiveDate,
    month: Option<u32>,
    year: Option<i32>,
) -> Result<DateRange> {
    Calendar::range_days_for_month(year.unwrap_or(today.year()), month.unwrap_or(today.month()))
}

#[cfg(test)]
mod tests {
    use super::Helper;
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn sunday_does_not_add_an_extra_week() {
        let range = Calendar::range_days_for_week(date(2026, 12, 27)).unwrap();
        assert_eq!(range.from, date(2026, 12, 21));
        assert_eq!(range.to, date(2026, 12, 27));
        assert_eq!(range.days(true).len(), 7);
    }

    #[test]
    fn all_days_in_the_same_week_have_the_same_range() {
        for day in 28..=31 {
            let range = Calendar::range_days_for_week(date(2026, 12, day)).unwrap();
            assert_eq!(range.from, date(2026, 12, 28));
            assert_eq!(range.to, date(2027, 1, 3));
        }
        for day in 1..=3 {
            let range = Calendar::range_days_for_week(date(2027, 1, day)).unwrap();
            assert_eq!(range.from, date(2026, 12, 28));
            assert_eq!(range.to, date(2027, 1, 3));
        }
    }

    #[test]
    fn month_ending_on_sunday_does_not_add_a_row() {
        let range = Calendar::range_days_for_month(2027, 1).unwrap();
        assert_eq!(range.from, date(2026, 12, 28));
        assert_eq!(range.to, date(2027, 1, 31));
        assert_eq!(range.days(true).len(), 35);
    }

    #[test]
    fn explicit_year_selects_previous_december_from_january() {
        let today = date(2027, 1, 1);
        let range = selected_month_range(today, Some(12), Some(2026)).unwrap();
        assert_eq!(range.from, date(2026, 11, 30));
        assert_eq!(range.to, date(2027, 1, 3));
        assert_eq!(
            selected_month_range(today, None, None).unwrap(),
            Calendar::range_days_for_month(2027, 1).unwrap()
        );
        assert_eq!(
            selected_month_range(today, Some(12), None).unwrap(),
            Calendar::range_days_for_month(2027, 12).unwrap()
        );
    }

    #[test]
    fn test_range_days_for_month() {
        // Test for March 2025 (starts on Sunday)
        let result = Calendar::range_days_for_month(2025, 3).unwrap();
        assert_eq!(
            result,
            DateRange {
                from: NaiveDate::from_ymd_opt(2025, 2, 24).unwrap(),
                to: NaiveDate::from_ymd_opt(2025, 4, 6).unwrap(),
            }
        );
    }

    #[test]
    fn test_range_days_for_april_2025() {
        // Test for April 2025 (starts on Tuesday)
        let result = Calendar::range_days_for_month(2025, 4).unwrap();
        assert_eq!(
            result,
            DateRange {
                from: NaiveDate::from_ymd_opt(2025, 3, 31).unwrap(),
                to: NaiveDate::from_ymd_opt(2025, 5, 4).unwrap(),
            }
        );
    }

    #[test]
    fn test_range_days_for_week() {
        // Test for 2025-03-03 (Wednesday)
        let result =
            Calendar::range_days_for_week(NaiveDate::from_ymd_opt(2025, 3, 5).unwrap()).unwrap();
        assert_eq!(
            result,
            DateRange {
                from: NaiveDate::from_ymd_opt(2025, 3, 3).unwrap(),
                to: NaiveDate::from_ymd_opt(2025, 3, 9).unwrap(),
            }
        );
    }
}
