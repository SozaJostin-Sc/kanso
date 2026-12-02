use chrono::{DateTime, Utc};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Es,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum Status {
    Todo,
    Doing,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum Priority {
    Low,
    Med,
    High,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Todo => write!(f, "TODO"),
            Status::Doing => write!(f, "DOING"),
            Status::Done => write!(f, "DONE"),
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "LOW"),
            Priority::Med => write!(f, "MED"),
            Priority::High => write!(f, "HIGH"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: u32,
    pub text: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueSnapshot {
    pub version: u32,
    pub changed_at: DateTime<Utc>,
    #[serde(default)]
    pub change_summary: String,
    pub title: String,
    pub description: Option<String>,
    pub status: Status,
    pub priority: Priority,
    #[serde(default)]
    pub estimated_minutes: Option<u32>,
    #[serde(default)]
    pub spent_minutes: Option<u32>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: u32,
    pub project: String,
    #[serde(default)]
    pub parent_id: Option<u32>,
    pub title: String,
    pub description: Option<String>,
    pub status: Status,
    pub priority: Priority,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub estimated_minutes: Option<u32>,
    #[serde(default)]
    pub spent_minutes: Option<u32>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub history: Vec<IssueSnapshot>,
}

impl Issue {
    /// Records a snapshot of the current state before applying a mutation.
    pub fn record_snapshot(&mut self, summary: String) {
        let version = self.history.len() as u32 + 1;
        self.history.push(IssueSnapshot {
            version,
            changed_at: Utc::now(),
            change_summary: summary,
            title: self.title.clone(),
            description: self.description.clone(),
            status: self.status,
            priority: self.priority,
            estimated_minutes: self.estimated_minutes,
            spent_minutes: self.spent_minutes,
            started_at: self.started_at,
            finished_at: self.finished_at,
        });
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct GlobalConfig {
    #[serde(default)]
    pub lang: Lang,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Database {
    pub next_id: u32,
    pub projects: Vec<String>,
    pub issues: Vec<Issue>,
}

impl Default for Database {
    fn default() -> Self {
        Self {
            next_id: 1,
            projects: vec!["general".to_string()],
            issues: Vec::new(),
        }
    }
}
