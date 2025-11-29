# MazeMaze Discord Bot

A Discord bot for NewGradSalary.jp team that sends scheduled meeting notifications with interactive buttons for member responses.

## Features

- Scheduled meeting notifications in JST timezone
- Rich embed messages with interactive buttons
- Members can accept or decline meetings
- Real-time response tracking displayed on the notification
- Fully configurable via YAML file
- Japanese language support

## Prerequisites

- Rust 1.70 or higher
- A Discord bot token
- Discord channel ID where notifications should be sent

## Setup

### 1. Create a Discord Bot

1. Go to [Discord Developer Portal](https://discord.com/developers/applications)
2. Create a new application
3. Go to the "Bot" section and create a bot
4. Copy the bot token
5. Enable the following Privileged Gateway Intents:
   - Message Content Intent
   - Server Members Intent (optional)
6. Go to OAuth2 > URL Generator and select:
   - Scopes: `bot`
   - Bot Permissions: `Send Messages`, `Embed Links`, `Read Message History`, `Use Slash Commands`
7. Use the generated URL to invite the bot to your server

### 2. Get Channel ID

1. Enable Developer Mode in Discord (User Settings > Advanced > Developer Mode)
2. Right-click on the channel where you want notifications
3. Click "Copy ID"

### 3. Configure the Bot

1. Copy the example configuration:
   ```bash
   cp config.example.yaml config.yaml
   ```

2. Edit `config.yaml` with your settings:
   ```yaml
   discord:
     token: "YOUR_DISCORD_BOT_TOKEN_HERE"
     channel_id: "YOUR_CHANNEL_ID_HERE"

   team:
     name: "NewGradSalary.jp"

   meetings:
     - name: "定例ミーティング"
       description: "週次の定例ミーティングです。参加可否をリアクションしてください。"
       time: "20:30"  # JST time (HH:MM format)
       days:
         - "Wednesday"
         - "Thursday"
         - "Saturday"
       notification_hours_before: 12  # Send notification 12 hours before
       color: 0x5865F2  # Discord Blurple color for embed
   ```

### 4. Build and Run

```bash
# Build the project
cargo build --release

# Run the bot
cargo run --release
```

## Configuration

The bot is configured via `config.yaml`:

### Discord Settings
- `token`: Your Discord bot token
- `channel_id`: The Discord channel ID for notifications

### Team Settings
- `name`: Your team name

### Meeting Settings
Each meeting can have:
- `name`: Meeting name (Japanese supported)
- `description`: Meeting description (Japanese supported)
- `time`: Meeting time in JST (HH:MM format, 24-hour)
- `days`: Array of weekdays (Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday)
- `notification_hours_before`: How many hours before the meeting to send notification
- `color`: Embed color in hex format (e.g., 0x5865F2)

### Adding Multiple Meetings

You can add multiple meetings by adding more entries to the `meetings` array:

```yaml
meetings:
  - name: "定例ミーティング"
    description: "週次の定例ミーティングです。"
    time: "20:30"
    days:
      - "Wednesday"
      - "Thursday"
      - "Saturday"
    notification_hours_before: 12
    color: 0x5865F2

  - name: "スプリント計画会"
    description: "次週のスプリント計画を立てます。"
    time: "10:00"
    days:
      - "Monday"
    notification_hours_before: 24
    color: 0x57F287
```

## How It Works

1. The bot reads `config.yaml` on startup
2. It creates scheduled jobs for each meeting based on the configured days and times
3. At the scheduled notification time (meeting time - notification_hours_before):
   - The bot sends a rich embed message to the configured channel
   - The message includes two buttons: "✅ 参加" (Accept) and "❌ 不参加" (Decline)
4. When members click the buttons:
   - Their response is recorded
   - The embed is updated in real-time to show all responses
   - Members can change their response by clicking a different button

## Timezone

All times are in JST (Japan Standard Time, UTC+9). The scheduler automatically handles timezone conversions.

## Development

### Project Structure

```
src/
├── main.rs        # Bot initialization and event handling
├── config.rs      # Configuration loading and structures
└── scheduler.rs   # Scheduled notification system
```

### Dependencies

- `serenity`: Discord bot framework
- `tokio`: Async runtime
- `tokio-cron-scheduler`: Cron-based job scheduler
- `chrono` & `chrono-tz`: Date/time handling with JST support
- `serde` & `serde_yaml`: Configuration parsing

## Troubleshooting

### Bot doesn't connect
- Check that your bot token is correct in `config.yaml`
- Ensure the bot has been invited to your server with proper permissions

### Notifications not sending
- Verify the channel ID is correct
- Check that the bot has permission to send messages in that channel
- Review the bot logs for any error messages

### Time is incorrect
- The bot uses JST timezone - ensure your meeting times are set in JST
- Notification time is calculated as: meeting_time - notification_hours_before

## License

MIT

---

# 日本語ドキュメント

NewGradSalary.jpチーム向けのDiscordボットです。スケジュールされたミーティングの通知を、メンバーの参加可否を収集できるインタラクティブなボタン付きで送信します。

## 機能

- JST（日本標準時）でのスケジュール通知
- インタラクティブなボタン付きのリッチエンベッドメッセージ
- メンバーはミーティングへの参加/不参加を選択可能
- 通知にリアルタイムで反応が表示される
- YAMLファイルで完全に設定可能
- 日本語対応

## セットアップ手順

詳細な手順は上記の英語ドキュメントを参照してください。

簡単な手順:
1. Discord Developer Portalでボットを作成
2. チャンネルIDを取得
3. `config.example.yaml`を`config.yaml`にコピーして編集
4. `cargo run --release`で実行
