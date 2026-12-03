// Workflow engine – sequences of actions that run together.

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ── Action types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowAction {
    LaunchApp { path: String },
    OpenUrl { url: String },
    OpenFolder { path: String },
    RunCommand { command: String, args: Vec<String> },
    Delay { ms: u64 },
}

impl WorkflowAction {
    pub fn description(&self) -> String {
        match self {
            Self::LaunchApp { path } => format!("Launch: {}", path),
            Self::OpenUrl { url } => format!("Open URL: {}", url),
            Self::OpenFolder { path } => format!("Open folder: {}", path),
            Self::RunCommand { command, args } => {
                format!("Run: {} {}", command, args.join(" "))
            }
            Self::Delay { ms } => format!("Wait {}ms", ms),
        }
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            Self::LaunchApp { path } => {
                if path.is_empty() {
                    bail!("LaunchApp requires a non-empty path");
                }
            }
            Self::OpenUrl { url } => {
                if !url.starts_with("http://") && !url.starts_with("https://") {
                    bail!("OpenUrl requires an http:// or https:// URL");
                }
            }
            Self::OpenFolder { path } => {
                if path.is_empty() {
                    bail!("OpenFolder requires a non-empty path");
                }
            }
            Self::RunCommand { command, .. } => {
                if command.is_empty() {
                    bail!("RunCommand requires a non-empty command");
                }
            }
            Self::Delay { ms } => {
                if *ms > 30_000 {
                    bail!("Delay cannot exceed 30 seconds");
                }
            }
        }
        Ok(())
    }

    pub fn execute(&self) -> Result<()> {
        match self {
            Self::LaunchApp { path } => {
                open::that(path)
                    .map_err(|e| anyhow::anyhow!("Failed to launch {}: {}", path, e))?;
            }
            Self::OpenUrl { url } => {
                open::that(url)
                    .map_err(|e| anyhow::anyhow!("Failed to open URL {}: {}", url, e))?;
            }
            Self::OpenFolder { path } => {
                open::that(path)
                    .map_err(|e| anyhow::anyhow!("Failed to open folder {}: {}", path, e))?;
            }
            Self::RunCommand { command, args } => {
                std::process::Command::new(command)
                    .args(args)
                    .spawn()
                    .map_err(|e| anyhow::anyhow!("Failed to run {}: {}", command, e))?;
            }
            Self::Delay { ms } => {
                std::thread::sleep(std::time::Duration::from_millis(*ms));
            }
        }
        Ok(())
    }
}

// ── Workflow definition ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub actions: Vec<WorkflowAction>,
}

impl Workflow {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            id: 0,
            name: name.to_string(),
            description: description.to_string(),
            actions: vec![],
        }
    }

    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.name.is_empty() {
            errors.push("Workflow name is required".to_string());
        }
        if self.actions.is_empty() {
            errors.push("Workflow must have at least one action".to_string());
        }
        for (i, action) in self.actions.iter().enumerate() {
            if let Err(e) = action.validate() {
                errors.push(format!("Action {}: {}", i + 1, e));
            }
        }
        errors
    }

    /// Execute all actions in sequence.
    pub fn run(&self) -> Vec<(usize, String)> {
        let mut errors = Vec::new();
        for (i, action) in self.actions.iter().enumerate() {
            if let Err(e) = action.execute() {
                errors.push((i, e.to_string()));
            }
        }
        errors
    }
}

// ── Persistence ───────────────────────────────────────────────────────────────

pub fn load_workflows_from_db(conn: &rusqlite::Connection) -> Vec<Workflow> {
    let mut stmt = match conn.prepare(
        "SELECT id, name, description, steps FROM workflows ORDER BY name",
    ) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map([], |row| {
        let steps_json: String = row.get(3)?;
        let actions: Vec<WorkflowAction> =
            serde_json::from_str(&steps_json).unwrap_or_default();
        Ok(Workflow {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2).unwrap_or_default(),
            actions,
        })
    });
    match rows {
        Ok(mapped) => mapped.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    }
}

pub fn save_workflow(conn: &rusqlite::Connection, wf: &Workflow) -> anyhow::Result<i64> {
    let steps = serde_json::to_string(&wf.actions)?;
    let now = chrono::Local::now().to_rfc3339();
    if wf.id == 0 {
        conn.execute(
            "INSERT INTO workflows (name, description, steps, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![wf.name, wf.description, steps, now],
        )?;
        Ok(conn.last_insert_rowid())
    } else {
        conn.execute(
            "UPDATE workflows SET name=?1, description=?2, steps=?3 WHERE id=?4",
            rusqlite::params![wf.name, wf.description, steps, wf.id],
        )?;
        Ok(wf.id)
    }
}

pub fn delete_workflow(conn: &rusqlite::Connection, id: i64) -> anyhow::Result<()> {
    conn.execute("DELETE FROM workflows WHERE id=?1", rusqlite::params![id])?;
    Ok(())
}
