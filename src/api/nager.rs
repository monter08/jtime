use crate::{cache::Cache, models::DateRange};
use anyhow::Result;
use chrono::Datelike;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::string::ToString;

pub const DEFAULT_NAGER_URL: &str = "https://date.nager.at";
const DEFAULT_NAGER_COUNTRY_CODE: &str = "PL";

pub struct Nager {
    client: Client,
    url: String,
    country_code: String,
}

#[derive(Deserialize, Serialize)]
pub struct NagerHoliday {
    pub date: String,
    #[serde(rename = "localName")]
    pub local_name: String,
    // Api returns also this fields, but i don't see any use for therm
    // pub name: String,
    // #[serde(rename = "countryCode")]
    // pub country_code: String,
    // pub fixed: bool,
    // pub global: bool,
    // pub counties: Option<String>,
    // #[serde(rename = "launchYear")]
    // pub launch_year: Option<String>,
    // pub types: Vec<String>,
}
pub type HolidayMap = HashMap<String, String>;

impl Nager {
    pub fn new(url: Option<String>, country_code: Option<String>) -> Self {
        Nager {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to build client"),
            url: url.unwrap_or_else(|| DEFAULT_NAGER_URL.to_string()),
            country_code: country_code.unwrap_or_else(|| DEFAULT_NAGER_COUNTRY_CODE.to_string()),
        }
    }

    fn build_url<S: AsRef<str>>(&self, path: S) -> String {
        format!("{}{}", self.url, path.as_ref())
    }

    pub fn get_all_holidays(&self, year: String) -> Result<Vec<NagerHoliday>> {
        let cache = Cache::new(holiday_cache_name(&year, &self.country_code));
        if let Some(data) = cache.load()? {
            return Ok(serde_json::from_str(&data)?);
        }
        let response = self
            .client
            .get(self.build_url(format!(
                "/api/v3/PublicHolidays/{}/{}",
                year, self.country_code
            )))
            .send()?;

        if response.status().is_success() {
            let holidays: Vec<NagerHoliday> = response.json()?;
            cache.save(&serde_json::to_string(&holidays)?)?;
            Ok(holidays)
        } else {
            Err(anyhow::anyhow!("Failed to fetch holidays"))
        }
    }

    /// Countries supported by Nager, as `(country code, country name)` pairs.
    pub fn available_countries(&self) -> Result<Vec<(String, String)>> {
        #[derive(Deserialize, Serialize)]
        struct Country {
            #[serde(rename = "countryCode")]
            country_code: String,
            name: String,
        }

        let cache = Cache::new("nager_countries".to_string());
        let countries: Vec<Country> = match cache.load()? {
            Some(data) => serde_json::from_str(&data)?,
            None => {
                let response = self
                    .client
                    .get(self.build_url("/api/v3/AvailableCountries"))
                    .send()?;
                if !response.status().is_success() {
                    anyhow::bail!("Failed to fetch countries");
                }
                let countries: Vec<Country> = response.json()?;
                cache.save(&serde_json::to_string(&countries)?)?;
                countries
            }
        };
        Ok(countries
            .into_iter()
            .map(|c| (c.country_code, c.name))
            .collect())
    }

    fn get_all_holidays_map(&self, year: String) -> Result<HolidayMap> {
        let holidays = self.get_all_holidays(year)?;
        let mut holidays_map = HolidayMap::new();
        for holiday in holidays {
            holidays_map.insert(holiday.date.clone(), holiday.local_name);
        }
        Ok(holidays_map)
    }

    /// Include holidays in all calendar years spanned by the displayed range,
    /// including the leading/trailing days of adjacent months.
    pub fn get_holidays_for_range(&self, range: &DateRange) -> Result<HolidayMap> {
        holidays_for_range(range, |year| self.get_all_holidays_map(year.to_string()))
    }
}

// Encode the country code so a custom configuration cannot introduce a path separator.
fn holiday_cache_name(year: &str, country_code: &str) -> String {
    let country_key: String = country_code
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("nager_holidays_{year}_{country_key}")
}

fn holidays_for_range(
    range: &DateRange,
    mut fetch_year: impl FnMut(i32) -> Result<HolidayMap>,
) -> Result<HolidayMap> {
    let mut holidays = HolidayMap::new();
    for year in range.from.year()..=range.to.year() {
        holidays.extend(fetch_year(year)?);
    }
    Ok(holidays)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{helper::Helper, Calendar};
    use chrono::{Duration, NaiveDate};

    #[test]
    fn previous_week_in_january_requests_the_previous_year() {
        let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let range = Calendar::range_days_for_week(today - Duration::days(7)).unwrap();
        let mut years = vec![];
        let holidays = holidays_for_range(&range, |year| {
            years.push(year);
            Ok(HolidayMap::from([(
                "2026-12-24".into(),
                "Christmas Eve".into(),
            )]))
        })
        .unwrap();
        assert_eq!(years, [2026]);
        assert_eq!(
            holidays.get("2026-12-24").map(String::as_str),
            Some("Christmas Eve")
        );
    }

    #[test]
    fn cross_year_range_merges_holidays_from_both_years() {
        let range = Calendar::range_days_for_month(2026, 12).unwrap();
        let mut years = vec![];
        let holidays = holidays_for_range(&range, |year| {
            years.push(year);
            Ok(if year == 2026 {
                HolidayMap::from([("2026-12-25".into(), "Christmas".into())])
            } else {
                HolidayMap::from([("2027-01-01".into(), "New Year".into())])
            })
        })
        .unwrap();
        assert_eq!(years, [2026, 2027]);
        assert_eq!(holidays.len(), 2);
        assert!(holidays.contains_key("2026-12-25"));
        assert!(holidays.contains_key("2027-01-01"));
    }

    #[test]
    fn previous_year_holidays_are_visible_without_missing_work_hours() {
        use crate::{config::Config, view::Render};
        let today = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let range = Calendar::range_days_for_week(today - Duration::days(7)).unwrap();
        let holidays = holidays_for_range(&range, |year| {
            assert_eq!(year, 2025);
            Ok(HolidayMap::from([
                ("2025-12-24".into(), "Christmas Eve".into()),
                ("2025-12-25".into(), "Christmas".into()),
                ("2025-12-26".into(), "Boxing Day".into()),
            ]))
        })
        .unwrap();
        let config = Config {
            jira_url: String::new(),
            jira_token: String::new(),
            nager_url: None,
            nager_country_code: None,
            show_weekends: false,
            work_hours_per_day: 8.0,
            show_remaining_per_day: true,
        };
        let rendered = Calendar::render(range, vec![], &config, Some(holidays)).unwrap();
        assert!(rendered.contains("Christmas Eve"));
        assert!(rendered.contains("Boxing Day"));
        assert_eq!(rendered.matches("remaining: -8h").count(), 2);
    }

    #[test]
    fn holiday_fetch_failure_is_not_treated_as_no_holidays() {
        let range = Calendar::range_days_for_month(2026, 12).unwrap();
        assert!(holidays_for_range(&range, |year| {
            if year == 2027 {
                anyhow::bail!("unavailable");
            }
            Ok(HolidayMap::new())
        })
        .is_err());
    }

    #[test]
    fn holiday_cache_is_scoped_to_year_and_country() {
        assert_ne!(
            holiday_cache_name("2026", "PL"),
            holiday_cache_name("2027", "PL")
        );
        assert_ne!(
            holiday_cache_name("2026", "PL"),
            holiday_cache_name("2026", "DE")
        );
        assert!(!holiday_cache_name("2026", "../PL").contains('/'));
    }
}
