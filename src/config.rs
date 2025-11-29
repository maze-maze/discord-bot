use serde::{Deserialize, Serialize};
use std::fs;
use anyhow::Result;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub discord: DiscordConfig,
    pub team: TeamConfig,
    pub meetings: Vec<MeetingConfig>,
    #[serde(default)]
    pub debug: DebugConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DebugConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_command_prefix")]
    pub command_prefix: String,
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            command_prefix: "!debug".to_string(),
        }
    }
}

fn default_command_prefix() -> String {
    "!debug".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DiscordConfig {
    pub token: String,
    pub channel_id: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TeamConfig {
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MeetingConfig {
    pub name: String,
    pub description: String,
    pub time: String,  // HH:MM format
    pub days: Vec<String>,  // e.g., ["Wednesday", "Thursday", "Saturday"]
    pub notification_hours_before: u32,
    pub color: u32,  // Hex color for embed
}

impl Config {
    pub fn load(path: &str) -> Result<Self> {
        let contents = fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&contents)?;
        Ok(config)
    }
}
