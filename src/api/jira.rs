use crate::models::{DateRange, Task, WorkLog, WorkLogList};
use anyhow::Result;
use chrono::{NaiveDate, TimeZone, Utc};
use reqwest::blocking::Client;
use serde::Serialize;
use serde_json::Value;

pub struct Jira {
    client: Client,
    url: String,
    user_id: Option<String>,
    token: String,
}

#[derive(Serialize)]
pub struct WorklogBody {
    started: String,
    #[serde(rename = "timeSpentSeconds")]
    time_spent_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
}

impl Jira {
    pub fn new(url: String, token: String) -> Self {
        Jira {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to build client"),
            url,
            user_id: None,
            token,
        }
    }

    fn build_url(&self, path: &str) -> String {
        format!("https://{}/rest{}", self.url, path)
    }

    pub fn get_user_id(&self) -> Result<String> {
        if let Some(user_id) = &self.user_id {
            return Ok(user_id.clone());
        }

        let response = self
            .client
            .get(self.build_url("/api/2/myself"))
            .bearer_auth(&self.token)
            .send()?;

        if response.status().is_success() {
            let users: Value = response.json()?;
            Ok(users["key"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| anyhow::anyhow!("User key not found in response"))?)
        } else {
            Err(anyhow::anyhow!("Failed to fetch user ID"))
        }
    }

    pub fn log_worktime(
        &self,
        task: &str,
        time_spent: u64,
        date: &NaiveDate,
        comment: Option<String>,
    ) -> Result<bool> {
        let worklog_body = WorklogBody {
            started: format!("{}T08:00:00.000+0000", date.format("%Y-%m-%d")),
            time_spent_seconds: time_spent,
            comment,
        };

        let json_body = serde_json::json!(worklog_body);
        let url = self.build_url(format!("/api/2/issue/{}/worklog", task).as_str());

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .json(&json_body)
            .send()?;

        if response.status().is_success() {
            Ok(true)
        } else {
            Err(anyhow::anyhow!("Failed to log time: {}", response.text()?))
        }
    }

    pub fn fetch_worklogs(&self, range: DateRange) -> Result<WorkLogList> {
        self.fetch_worklogs_for(range, self.get_user_id()?)
    }

    /// Resolve a Jira username (e.g. jan.kowalski) to the user key used by worklog search.
    pub fn get_user_key(&self, username: &str) -> Result<String> {
        let mut url = reqwest::Url::parse(&self.build_url("/api/2/user"))?;
        url.query_pairs_mut().append_pair("username", username);
        let response = self.client.get(url).bearer_auth(&self.token).send()?;

        if !response.status().is_success() {
            anyhow::bail!("User '{}' not found: {}", username, response.status());
        }
        let user: Value = response.json()?;
        user["key"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow::anyhow!("User key not found in response"))
    }

    /// Search Jira users whose username, name or e-mail starts with `query`.
    /// Returns `(username, display name)` pairs.
    pub fn search_users(&self, query: &str) -> Result<Vec<(String, String)>> {
        let mut url = reqwest::Url::parse(&self.build_url("/api/2/user/search"))?;
        url.query_pairs_mut()
            .append_pair("username", query)
            .append_pair("maxResults", "20");
        let response = self.client.get(url).bearer_auth(&self.token).send()?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to search users: {}", response.status());
        }
        let users: Value = response.json()?;
        Ok(users
            .as_array()
            .map(|users| {
                users
                    .iter()
                    .filter_map(|user| {
                        let name = user["name"].as_str()?.to_string();
                        let display = user["displayName"].as_str().unwrap_or("").to_string();
                        Some((name, display))
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn fetch_worklogs_for(&self, range: DateRange, user_id: String) -> Result<WorkLogList> {
        let url = self.build_url("/actonic-tb/1.0/api/worklogs/search-issues");

        let request_body = serde_json::json!({
            "startDate": range.from.format("%Y/%m/%d").to_string(),
            "endDate":range.to.format("%Y/%m/%d").to_string(),
            "worklogAuthorId": user_id,
        });

        let response = self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .json(&request_body)
            .send()?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch worklogs: {}", response.status());
        }

        let data: Value = response.json()?;
        let mut entires: WorkLogList = Vec::new();
        if let Some(issues) = data.get("issues").and_then(|i| i.as_array()) {
            for issue in issues {
                if let Some(worklogs) = issue
                    .get("worklog")
                    .and_then(|w| w.get("worklogs"))
                    .and_then(|w| w.as_array())
                {
                    for log in worklogs {
                        if let Some(author_key) = log
                            .get("author")
                            .and_then(|a| a.get("key"))
                            .and_then(|k| k.as_str())
                        {
                            if author_key != user_id {
                                continue;
                            }

                            let day = log
                                .get("started")
                                .and_then(|timestamp| timestamp.as_i64())
                                .and_then(|ts| Utc.timestamp_millis_opt(ts).single())
                                .map(|time| time.to_utc());

                            if let Some(day) = day {
                                let time_spent = log
                                    .get("timeSpent")
                                    .and_then(|t| t.as_str())
                                    .unwrap_or("")
                                    .to_string();

                                let task = log
                                    .get("issueKey")
                                    .and_then(|k| k.as_str())
                                    .unwrap_or("")
                                    .to_string();

                                entires.push(WorkLog {
                                    day,
                                    task,
                                    time_spent,
                                });
                            }
                        }
                    }
                }
            }
        }
        Ok(entires)
    }

    pub fn actually_works(&self) -> Result<Vec<Task>> {
        let url = self.build_url(
            "/api/2/search?jql=assignee=currentUser()%20AND%20statusCategory!=Done&maxResults=50",
        );

        let response = self.client.get(&url).bearer_auth(&self.token).send()?;
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch issues: {}", response.status());
        }

        let json: Value = response.json().expect("Failed to parse JSON");

        let issues = json
            .get("issues")
            .ok_or_else(|| anyhow::anyhow!("No issues field in response"))?
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Issues is not an array"))?;
        issues
            .iter()
            .map(|issue| -> Result<Task, anyhow::Error> {
                let id = issue
                    .get("key")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .ok_or_else(|| anyhow::anyhow!("Issue key not found"))?;
                let name = issue
                    .get("fields")
                    .and_then(|f| f.get("summary"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .ok_or_else(|| anyhow::anyhow!("Summary not found"))?;
                Ok(Task { id, name })
            })
            .collect()
    }
}
