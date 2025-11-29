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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debug_config_default() {
        let debug = DebugConfig::default();
        assert!(!debug.enabled);
        assert_eq!(debug.command_prefix, "!debug");
    }

    #[test]
    fn test_config_from_yaml() {
        let yaml = r#"
discord:
  token: "test_token"
  channel_id: "123456789"

team:
  name: "Test Team"

meetings:
  - name: "定例ミーティング"
    description: "テスト"
    time: "20:30"
    days:
      - "Wednesday"
      - "Thursday"
    notification_hours_before: 12
    color: 0x5865F2
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();

        assert_eq!(config.discord.token, "test_token");
        assert_eq!(config.discord.channel_id, "123456789");
        assert_eq!(config.team.name, "Test Team");
        assert_eq!(config.meetings.len(), 1);
        assert_eq!(config.meetings[0].name, "定例ミーティング");
        assert_eq!(config.meetings[0].time, "20:30");
        assert_eq!(config.meetings[0].days.len(), 2);
        assert_eq!(config.meetings[0].notification_hours_before, 12);

        // Debug should use default
        assert!(!config.debug.enabled);
        assert_eq!(config.debug.command_prefix, "!debug");
    }

    #[test]
    fn test_config_with_debug() {
        let yaml = r#"
discord:
  token: "test_token"
  channel_id: "123456789"

team:
  name: "Test Team"

meetings: []

debug:
  enabled: true
  command_prefix: "!test"
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();

        assert!(config.debug.enabled);
        assert_eq!(config.debug.command_prefix, "!test");
    }

    #[test]
    fn test_meeting_config_validation() {
        let yaml = r#"
discord:
  token: "test_token"
  channel_id: "123456789"

team:
  name: "Test Team"

meetings:
  - name: "Meeting1"
    description: "Description1"
    time: "10:00"
    days:
      - "Monday"
      - "Friday"
    notification_hours_before: 24
    color: 0xFF0000
"#;
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        let meeting = &config.meetings[0];

        assert_eq!(meeting.name, "Meeting1");
        assert_eq!(meeting.time, "10:00");
        assert_eq!(meeting.notification_hours_before, 24);
        assert_eq!(meeting.color, 0xFF0000);
        assert!(meeting.days.contains(&"Monday".to_string()));
        assert!(meeting.days.contains(&"Friday".to_string()));
    }
}
