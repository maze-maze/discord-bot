use crate::config::{Config, MeetingConfig};
use chrono::{NaiveTime, Timelike, Weekday};
use chrono_tz::Asia::Tokyo;
use serenity::all::{ChannelId, CreateActionRow, CreateButton, CreateEmbed, CreateMessage};
use serenity::http::Http;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

// Note: We keep this type for backward compatibility, but responses are now stored
// statefully in Discord message embeds using user mentions (<@userid>)
// This makes the bot stateless - it can restart without losing attendance data
pub type MeetingResponses = Arc<Mutex<HashMap<String, MeetingResponse>>>;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MeetingResponse {
    pub message_id: String,
    // Note: accepted/declined are no longer used - data is in the Discord embed
    pub accepted: Vec<String>,
    pub declined: Vec<String>,
}

impl MeetingResponse {
    pub fn new(message_id: String) -> Self {
        Self {
            message_id,
            accepted: Vec::new(),
            declined: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum NotificationType {
    Reminder,  // 12 hours before
    Start,     // When meeting starts
}

pub async fn setup_scheduler(
    config: Config,
    http: Arc<Http>,
    responses: MeetingResponses,
) -> anyhow::Result<JobScheduler> {
    let scheduler = JobScheduler::new().await?;

    for meeting in &config.meetings {
        for day in &meeting.days {
            if let Ok(weekday) = parse_weekday(day) {
                let meeting_time = NaiveTime::from_str(&meeting.time)?;
                let notification_hours = meeting.notification_hours_before as i64;

                // ===== Job 1: Reminder notification (12 hours before) =====
                {
                    let meeting_clone = meeting.clone();
                    let http_clone = http.clone();
                    let config_clone = config.clone();
                    let responses_clone = responses.clone();

                    // Calculate reminder notification time (meeting time - notification_hours_before)
                    let reminder_hour = (meeting_time.hour() as i64 - notification_hours) % 24;
                    let reminder_hour = if reminder_hour < 0 {
                        (24 + reminder_hour) as u32
                    } else {
                        reminder_hour as u32
                    };
                    let reminder_minute = meeting_time.minute();

                    // Get the day of week for reminder (might be different if notification is on previous day)
                    let reminder_weekday = if meeting_time.hour() as i64 - notification_hours < 0 {
                        weekday.pred()
                    } else {
                        weekday
                    };

                    // Create cron expression for reminder
                    let reminder_cron_weekday = reminder_weekday.num_days_from_sunday();
                    let reminder_cron_expr = format!(
                        "0 {} {} * * {}",
                        reminder_minute, reminder_hour, reminder_cron_weekday
                    );

                    info!(
                        "Setting up REMINDER for {} on {} at {}:{:02} (cron: {})",
                        meeting_clone.name, day, reminder_hour, reminder_minute, reminder_cron_expr
                    );

                    let reminder_job = Job::new_async(reminder_cron_expr.as_str(), move |_uuid, _lock| {
                        let meeting = meeting_clone.clone();
                        let http = http_clone.clone();
                        let config = config_clone.clone();
                        let responses = responses_clone.clone();

                        Box::pin(async move {
                            if let Err(e) = send_meeting_notification(
                                &meeting,
                                &config,
                                http,
                                responses,
                                NotificationType::Reminder,
                            )
                            .await
                            {
                                error!("Failed to send reminder notification: {}", e);
                            }
                        })
                    })?;

                    scheduler.add(reminder_job).await?;
                }

                // ===== Job 2: Start notification (when meeting starts) =====
                {
                    let meeting_clone = meeting.clone();
                    let http_clone = http.clone();
                    let config_clone = config.clone();
                    let responses_clone = responses.clone();

                    let start_hour = meeting_time.hour();
                    let start_minute = meeting_time.minute();
                    let start_cron_weekday = weekday.num_days_from_sunday();

                    let start_cron_expr = format!(
                        "0 {} {} * * {}",
                        start_minute, start_hour, start_cron_weekday
                    );

                    info!(
                        "Setting up START notification for {} on {} at {}:{:02} (cron: {})",
                        meeting_clone.name, day, start_hour, start_minute, start_cron_expr
                    );

                    let start_job = Job::new_async(start_cron_expr.as_str(), move |_uuid, _lock| {
                        let meeting = meeting_clone.clone();
                        let http = http_clone.clone();
                        let config = config_clone.clone();
                        let responses = responses_clone.clone();

                        Box::pin(async move {
                            if let Err(e) = send_meeting_notification(
                                &meeting,
                                &config,
                                http,
                                responses,
                                NotificationType::Start,
                            )
                            .await
                            {
                                error!("Failed to send start notification: {}", e);
                            }
                        })
                    })?;

                    scheduler.add(start_job).await?;
                }
            } else {
                error!("Invalid weekday: {}", day);
            }
        }
    }

    scheduler.start().await?;
    info!("Scheduler started successfully");

    Ok(scheduler)
}

async fn send_meeting_notification(
    meeting: &MeetingConfig,
    config: &Config,
    http: Arc<Http>,
    responses: MeetingResponses,
    notification_type: NotificationType,
) -> anyhow::Result<()> {
    info!("Sending {:?} notification for {}", notification_type, meeting.name);

    let channel_id = ChannelId::new(config.discord.channel_id.parse()?);

    // Get current JST time
    let now = chrono::Utc::now().with_timezone(&Tokyo);

    // Calculate meeting datetime based on notification type
    let meeting_datetime = match notification_type {
        NotificationType::Reminder => {
            // For reminder, meeting is in notification_hours_before hours
            now.checked_add_signed(chrono::Duration::hours(
                meeting.notification_hours_before as i64,
            ))
            .unwrap()
        }
        NotificationType::Start => {
            // For start, meeting is now
            now
        }
    };

    // Customize title and description based on notification type
    let (title_icon, title_suffix, description_prefix) = match notification_type {
        NotificationType::Reminder => (
            "⏰",
            "事前通知",
            format!("{}時間後に開催されます。\n\n", meeting.notification_hours_before),
        ),
        NotificationType::Start => ("🔔", "開始通知", "ただいま開始です！\n\n".to_string()),
    };

    let full_description = format!("{}{}", description_prefix, meeting.description);

    let embed = CreateEmbed::new()
        .title(format!("{} {} - {}", title_icon, meeting.name, title_suffix))
        .description(full_description)
        .field("チーム", &config.team.name, false)
        .field(
            "開催日時",
            format!(
                "{} {}",
                meeting_datetime.format("%Y年%m月%d日 (%a)"),
                meeting.time
            ),
            false,
        )
        .field("参加予定", "なし", true)
        .field("不参加", "なし", true)
        .color(meeting.color)
        .footer(serenity::all::CreateEmbedFooter::new(
            "ボタンをクリックして参加可否を回答してください",
        ))
        .timestamp(serenity::all::Timestamp::now());

    let buttons = CreateActionRow::Buttons(vec![
        CreateButton::new("accept")
            .label("✅ 参加")
            .style(serenity::all::ButtonStyle::Success),
        CreateButton::new("decline")
            .label("❌ 不参加")
            .style(serenity::all::ButtonStyle::Danger),
    ]);

    let builder = CreateMessage::new().embed(embed).components(vec![buttons]);

    let message = channel_id.send_message(&http, builder).await?;

    // Store the message ID for tracking responses
    let notification_type_str = match notification_type {
        NotificationType::Reminder => "reminder",
        NotificationType::Start => "start",
    };
    let meeting_key = format!(
        "{}-{}-{}",
        meeting.name,
        meeting_datetime.format("%Y%m%d"),
        notification_type_str
    );
    responses.lock().await.insert(
        meeting_key.clone(),
        MeetingResponse::new(message.id.to_string()),
    );

    info!(
        "Sent {} notification for {} (message_id: {}, key: {})",
        notification_type_str, meeting.name, message.id, meeting_key
    );

    Ok(())
}

fn parse_weekday(day: &str) -> Result<Weekday, String> {
    match day.to_lowercase().as_str() {
        "monday" => Ok(Weekday::Mon),
        "tuesday" => Ok(Weekday::Tue),
        "wednesday" => Ok(Weekday::Wed),
        "thursday" => Ok(Weekday::Thu),
        "friday" => Ok(Weekday::Fri),
        "saturday" => Ok(Weekday::Sat),
        "sunday" => Ok(Weekday::Sun),
        _ => Err(format!("Invalid weekday: {}", day)),
    }
}

/// Send a test notification (for debug mode)
pub async fn send_test_notification(
    meeting: &MeetingConfig,
    config: &Config,
    http: Arc<Http>,
    responses: MeetingResponses,
    notification_type: NotificationType,
) -> anyhow::Result<()> {
    send_meeting_notification(meeting, config, http, responses, notification_type).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_weekday_valid() {
        assert_eq!(parse_weekday("Monday").unwrap(), Weekday::Mon);
        assert_eq!(parse_weekday("Tuesday").unwrap(), Weekday::Tue);
        assert_eq!(parse_weekday("Wednesday").unwrap(), Weekday::Wed);
        assert_eq!(parse_weekday("Thursday").unwrap(), Weekday::Thu);
        assert_eq!(parse_weekday("Friday").unwrap(), Weekday::Fri);
        assert_eq!(parse_weekday("Saturday").unwrap(), Weekday::Sat);
        assert_eq!(parse_weekday("Sunday").unwrap(), Weekday::Sun);
    }

    #[test]
    fn test_parse_weekday_case_insensitive() {
        assert_eq!(parse_weekday("monday").unwrap(), Weekday::Mon);
        assert_eq!(parse_weekday("MONDAY").unwrap(), Weekday::Mon);
        assert_eq!(parse_weekday("MoNdAy").unwrap(), Weekday::Mon);
        assert_eq!(parse_weekday("wednesday").unwrap(), Weekday::Wed);
        assert_eq!(parse_weekday("WEDNESDAY").unwrap(), Weekday::Wed);
    }

    #[test]
    fn test_parse_weekday_invalid() {
        assert!(parse_weekday("invalid").is_err());
        assert!(parse_weekday("").is_err());
        assert!(parse_weekday("Mon").is_err());
        assert!(parse_weekday("Tue").is_err());
        assert!(parse_weekday("2024-01-01").is_err());
    }

    #[test]
    fn test_notification_type_debug() {
        // Test that NotificationType can be cloned and copied
        let reminder = NotificationType::Reminder;
        let start = NotificationType::Start;

        let reminder_copy = reminder;
        let start_copy = start;

        // Using the copies to ensure Copy trait works
        match reminder_copy {
            NotificationType::Reminder => assert!(true),
            NotificationType::Start => panic!("Expected Reminder"),
        }

        match start_copy {
            NotificationType::Start => assert!(true),
            NotificationType::Reminder => panic!("Expected Start"),
        }
    }

    #[test]
    fn test_meeting_response_new() {
        let response = MeetingResponse::new("msg123".to_string());
        assert_eq!(response.message_id, "msg123");
        assert_eq!(response.accepted.len(), 0);
        assert_eq!(response.declined.len(), 0);
    }

    #[test]
    fn test_meeting_response_clone() {
        let response = MeetingResponse::new("msg123".to_string());
        let cloned = response.clone();

        assert_eq!(cloned.message_id, response.message_id);
        assert_eq!(cloned.accepted.len(), response.accepted.len());
        assert_eq!(cloned.declined.len(), response.declined.len());
    }
}
