// Command palette entries – built-in QuickDeck commands and user-defined ones.

use crate::database::CustomCommand;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub enum CommandKind {
    OpenApp,
    OpenUrl,
    OpenFolder,
    RunCommand,
    OpenSettings,
    QuickDeckAction(QuickDeckAction),
    UserDefined(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum QuickDeckAction {
    ReloadConfig,
    ClearRecent,
    ToggleTheme,
    ShowAbout,
}

#[derive(Debug, Clone)]
pub struct Command {
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: CommandKind,
    pub keywords: Vec<String>,
}

impl Command {
    fn new(id: &str, name: &str, description: &str, kind: CommandKind, keywords: &[&str]) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            kind,
            keywords: keywords.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// Returns the built-in QuickDeck commands.
pub fn builtin_commands() -> Vec<Command> {
    vec![
        Command::new(
            "settings",
            "Open Settings",
            "Open QuickDeck settings",
            CommandKind::OpenSettings,
            &["preferences", "config", "options"],
        ),
        Command::new(
            "reload",
            "Reload Configuration",
            "Reload QuickDeck configuration from disk",
            CommandKind::QuickDeckAction(QuickDeckAction::ReloadConfig),
            &["refresh", "restart"],
        ),
        Command::new(
            "clear_recent",
            "Clear Recent Activity",
            "Clear recently launched applications",
            CommandKind::QuickDeckAction(QuickDeckAction::ClearRecent),
            &["history", "recent", "clean"],
        ),
        Command::new(
            "toggle_theme",
            "Toggle Theme",
            "Switch between dark and light theme",
            CommandKind::QuickDeckAction(QuickDeckAction::ToggleTheme),
            &["dark", "light", "appearance"],
        ),
        Command::new(
            "about",
            "About QuickDeck",
            "Show application information",
            CommandKind::QuickDeckAction(QuickDeckAction::ShowAbout),
            &["version", "info"],
        ),
    ]
}

pub fn user_commands_to_palette(cmds: &[CustomCommand]) -> Vec<Command> {
    cmds.iter()
        .map(|c| Command {
            id: format!("user_{}", c.id),
            name: c.name.clone(),
            description: c.description.clone().unwrap_or_default(),
            kind: CommandKind::UserDefined(c.id),
            keywords: vec![],
        })
        .collect()
}

/// Case-insensitive search over id/name/description/keywords.
pub fn search_commands<'a>(commands: &'a [Command], query: &str) -> Vec<&'a Command> {
    let q = query.to_lowercase();
    let mut results: Vec<(&'a Command, usize)> = commands
        .iter()
        .filter_map(|c| {
            let name_lc = c.name.to_lowercase();
            let desc_lc = c.description.to_lowercase();
            let kw_match = c.keywords.iter().any(|k| k.to_lowercase().contains(&q));
            if name_lc.starts_with(&q) {
                Some((c, 0))
            } else if name_lc.contains(&q) {
                Some((c, 1))
            } else if desc_lc.contains(&q) || kw_match {
                Some((c, 2))
            } else {
                None
            }
        })
        .collect();
    results.sort_by_key(|(_, s)| *s);
    results.into_iter().map(|(c, _)| c).collect()
}
