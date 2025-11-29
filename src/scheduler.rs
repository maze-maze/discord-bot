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

pub type MeetingResponses = Arc<Mutex<HashMap<String, MeetingResponse>>>;

#[derive(Debug, Clone)]
pub struct MeetingResponse {
    pub message_id: String,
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

pub async fn setup_scheduler(
    config: Config,
    http: Arc<Http>,
    responses: MeetingResponses,
) -> anyhow::Result<JobScheduler> {
    let scheduler = JobScheduler::new().await?;

    for meeting in &config.meetings {
        for day in &meeting.days {
            if let Ok(weekday) = parse_weekday(day) {
                let meeting_clone = meeting.clone();
                let http_clone = http.clone();
                let config_clone = config.clone();
                let responses_clone = responses.clone();

                // Calculate notification time (meeting time - notification_hours_before)
                let meeting_time = NaiveTime::from_str(&meeting.time)?;
                let notification_hours = meeting.notification_hours_before as i64;

                // Calculate notification hour (might be previous day if < 0)
                let notification_hour = (meeting_time.hour() as i64 - notification_hours) % 24;
                let notification_hour = if notification_hour < 0 {
                    (24 + notification_hour) as u32
                } else {
                    notification_hour as u32
                };
                let notification_minute = meeting_time.minute();

                // Get the day of week for notification (might be different if notification is on previous day)
                let notification_weekday = if meeting_time.hour() as i64 - notification_hours < 0 {
                    weekday.pred()
                } else {
                    weekday
                };

                // Create cron expression: "0 minute hour * * weekday"
                // In cron, Sunday = 0, Monday = 1, ..., Saturday = 6
                let cron_weekday = notification_weekday.num_days_from_sunday();
                let cron_expr = format!(
                    "0 {} {} * * {}",
                    notification_minute, notification_hour, cron_weekday
                );

                info!(
                    "Setting up notification for {} on {} at {}:{:02} (cron: {})",
                    meeting_clone.name, day, notification_hour, notification_minute, cron_expr
                );

                let job = Job::new_async(cron_expr.as_str(), move |_uuid, _lock| {
                    let meeting = meeting_clone.clone();
                    let http = http_clone.clone();
                    let config = config_clone.clone();
                    let responses = responses_clone.clone();

                    Box::pin(async move {
                        if let Err(e) =
                            send_meeting_notification(&meeting, &config, http, responses).await
                        {
                            error!("Failed to send notification: {}", e);
                        }
                    })
                })?;

                scheduler.add(job).await?;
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
) -> anyhow::Result<()> {
    let channel_id = ChannelId::new(config.discord.channel_id.parse()?);

    // Get current JST time
    let now = chrono::Utc::now().with_timezone(&Tokyo);

    // Calculate meeting datetime (add notification_hours_before to current time)
    let meeting_datetime = now
        .checked_add_signed(chrono::Duration::hours(meeting.notification_hours_before as i64))
        .unwrap();

    let embed = CreateEmbed::new()
        .title(format!("📅 {} - ミーティング通知", meeting.name))
        .description(meeting.description.clone())
        .field(
            "チーム",
            &config.team.name,
            false,
        )
        .field(
            "開催日時",
            format!(
                "{} {}",
                meeting_datetime.format("%Y年%m月%d日 (%a)"),
                meeting.time
            ),
            false,
        )
        .field(
            "参加予定",
            "なし",
            true,
        )
        .field(
            "不参加",
            "なし",
            true,
        )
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
    let meeting_key = format!("{}-{}", meeting.name, meeting_datetime.format("%Y%m%d"));
    responses.lock().await.insert(
        meeting_key.clone(),
        MeetingResponse::new(message.id.to_string()),
    );

    info!(
        "Sent notification for {} (message_id: {}, key: {})",
        meeting.name,
        message.id,
        meeting_key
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
