use crate::models::DateRange;
use anyhow::{Context, Result};
pub struct Cache {
    cache_file: String,
}

const CACHE_DURATION: u64 = 60 * 60 * 6; // 6 hours

impl Cache {
    pub fn new(name: String) -> Cache {
        Cache {
            cache_file: std::env::temp_dir()
                .join(format!("jira-cli-cache-{}.json", name))
                .to_string_lossy()
                .to_string(),
        }
    }
    pub fn for_date_range(name: &str, range: &DateRange) -> Self {
        Self::new(format!("{}-{}-{}", name, range.from, range.to))
    }

    pub fn save(&self, data: &str) -> Result<()> {
        std::fs::write(&self.cache_file, data)?;
        Ok(())
    }

    pub fn load(&self) -> Result<Option<String>> {
        if !self.exists() || !self.is_valid()? {
            self.clear();
            return Ok(None);
        }

        Ok(std::fs::read_to_string(&self.cache_file).ok())
    }

    pub fn exists(&self) -> bool {
        std::path::Path::new(&self.cache_file).exists()
    }

    pub fn is_valid(&self) -> Result<bool> {
        let metadata =
            std::fs::metadata(&self.cache_file).context("Failed to read cache metadata")?;
        let created = metadata
            .created()
            .context("Failed to read cache creation time")?;
        let now = std::time::SystemTime::now();
        let duration = now
            .duration_since(created)
            .context("Failed to calculate duration")?;
        Ok(duration.as_secs() < CACHE_DURATION)
    }

    pub fn clear(&self) {
        if self.exists() {
            std::fs::remove_file(&self.cache_file).expect("Failed to remove cache file");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{helper::Helper, Calendar};
    use chrono::NaiveDate;

    #[test]
    fn report_cache_is_scoped_to_the_actual_period() {
        let december = Calendar::range_days_for_month(2026, 12).unwrap();
        let january = Calendar::range_days_for_month(2027, 1).unwrap();
        let next_december = Calendar::range_days_for_month(2027, 12).unwrap();
        assert_ne!(
            Cache::for_date_range("month", &december).cache_file,
            Cache::for_date_range("month", &january).cache_file
        );
        assert_ne!(
            Cache::for_date_range("month", &december).cache_file,
            Cache::for_date_range("month", &next_december).cache_file
        );
        let sunday =
            Calendar::range_days_for_week(NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()).unwrap();
        let monday =
            Calendar::range_days_for_week(NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()).unwrap();
        assert_ne!(
            Cache::for_date_range("week", &sunday).cache_file,
            Cache::for_date_range("week", &monday).cache_file
        );
        let tuesday =
            Calendar::range_days_for_week(NaiveDate::from_ymd_opt(2026, 12, 29).unwrap()).unwrap();
        assert_eq!(
            Cache::for_date_range("week", &monday).cache_file,
            Cache::for_date_range("week", &tuesday).cache_file
        );
    }
}
