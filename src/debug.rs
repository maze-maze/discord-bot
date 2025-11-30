use std::sync::Arc;
use serenity::all::{Context, Message};
use tracing::error;
use crate::config::Config;
use crate::scheduler;
use crate::scheduler::{MeetingResponses, NotificationType};

pub(crate) async fn handle_debug_command(
    ctx: &Context,
    msg: &Message,
    config: &Config,
    http: &Arc<serenity::http::Http>,
    responses: &MeetingResponses,
) {
    let content = msg.content.trim();
    let prefix = &config.debug.command_prefix;

    // Parse command and arguments
    let command_str = content.strip_prefix(prefix).unwrap_or("").trim();
    let parts: Vec<&str> = command_str.split_whitespace().collect();

    if parts.is_empty() {
        return;
    }

    let response = match parts[0] {
        "help" | "h" => {
            format!(
                "**デバッグコマンド一覧:**\n\
                `{} help` - このヘルプを表示\n\
                `{} list` - スケジュール一覧を表示\n\
                `{} test <meeting_index> reminder` - リマインダー通知をテスト送信\n\
                `{} test <meeting_index> start` - 開始通知をテスト送信\n\
                `{} test all` - 全てのミーティングのリマインダー通知をテスト送信\n\n\
                例: `{} test 0 reminder` - 最初のミーティングのリマインダーを送信",
                prefix, prefix, prefix, prefix, prefix, prefix
            )
        }
        "list" | "l" => {
            let mut response = "**登録されているミーティング:**\n".to_string();
            for (i, meeting) in config.meetings.iter().enumerate() {
                response.push_str(&format!(
                    "\n**[{}]** {}\n  時間: {} JST\n  曜日: {}\n  通知: {}時間前\n",
                    i,
                    meeting.name,
                    meeting.time,
                    meeting.days.join(", "),
                    meeting.notification_hours_before
                ));
            }
            response
        }
        "test" | "t" => {
            if parts.len() < 2 {
                format!("使い方: `{} test <meeting_index> [reminder|start]` または `{} test all`", prefix, prefix)
            } else if parts[1] == "all" {
                // Send test notifications for all meetings (reminder only)
                let mut sent = 0;
                for meeting in &config.meetings {
                    match scheduler::send_test_notification(
                        meeting,
                        config,
                        http.clone(),
                        responses.clone(),
                        NotificationType::Reminder,
                    )
                        .await
                    {
                        Ok(_) => sent += 1,
                        Err(e) => error!("Failed to send test notification: {}", e),
                    }
                }
                format!("✅ {}個のミーティングのリマインダー通知を送信しました", sent)
            } else {
                // Parse meeting index
                match parts[1].parse::<usize>() {
                    Ok(index) if index < config.meetings.len() => {
                        let notification_type = if parts.len() > 2 {
                            match parts[2] {
                                "start" | "s" => NotificationType::Start,
                                _ => NotificationType::Reminder,
                            }
                        } else {
                            NotificationType::Reminder
                        };

                        let meeting = &config.meetings[index];
                        match scheduler::send_test_notification(
                            meeting,
                            config,
                            http.clone(),
                            responses.clone(),
                            notification_type,
                        )
                            .await
                        {
                            Ok(_) => {
                                let type_str = match notification_type {
                                    NotificationType::Reminder => "リマインダー",
                                    NotificationType::Start => "開始",
                                };
                                format!("✅ {} の{}通知を送信しました", meeting.name, type_str)
                            }
                            Err(e) => format!("❌ 通知の送信に失敗しました: {}", e),
                        }
                    }
                    Ok(_) => format!("❌ ミーティングインデックスが範囲外です (0-{})", config.meetings.len() - 1),
                    Err(_) => format!("❌ 無効なインデックスです。`{} list` でミーティング一覧を確認してください", prefix),
                }
            }
        }
        _ => format!("❌ 不明なコマンドです。`{} help` でヘルプを表示", prefix),
    };

    if let Err(e) = msg.reply(&ctx.http, response).await {
        error!("Failed to send debug command response: {}", e);
    }
}
