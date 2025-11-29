# MazeMaze Discord Bot

A Discord bot for NewGradSalary.jp team that sends scheduled meeting notifications with interactive buttons for member responses.

## Features

- **Dual notifications**: Sends reminder 12h before AND when meeting starts
- **Stateless architecture**: Attendance data stored in Discord messages - bot can restart without data loss
- Scheduled meeting notifications in JST timezone
- Rich embed messages with interactive buttons
- Members can accept or decline meetings (using Discord user mentions)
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

Using [just](https://github.com/casey/just) (recommended):
```bash
# Setup config (first time only)
just setup-config

# Run the bot
just start

# Or run in development mode with logging
just run
```

Or using cargo directly:
```bash
# Build the project
cargo build --release

# Run the bot
cargo run --release
```

**Available just commands:**
- `just` - List all available commands
- `just start` - Run bot in release mode with config validation
- `just dev` - Run development workflow (format, lint, test, build)
- `just test` - Run all tests
- `just setup-config` - Create config.yaml from example

See `justfile` for all available commands.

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
- `notification_hours_before`: How many hours before the meeting to send the reminder notification (e.g., 12 means reminder at 08:30 for a 20:30 meeting)
- `color`: Embed color in hex format (e.g., 0x5865F2)

**Note**: For each meeting, TWO notifications are sent:
1. **Reminder notification** - Sent `notification_hours_before` hours before the meeting (e.g., 08:30 for a 20:30 meeting with 12 hours notice)
2. **Start notification** - Sent when the meeting actually starts (e.g., 20:30)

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
2. It creates **two** scheduled jobs for each meeting day:
   - **Reminder job**: Runs `notification_hours_before` hours before the meeting
   - **Start job**: Runs when the meeting actually starts

### Reminder Notification (⏰ 事前通知)
Sent 12 hours before the meeting:
- Includes interactive buttons: "✅ 参加" (Accept) and "❌ 不参加" (Decline)
- Members can click buttons to indicate attendance
- The embed updates in real-time to show all responses
- Members can change their response by clicking a different button
- Uses Discord user mentions (`<@userid>`) to track responses

### Start Notification (🔔 開始通知)
Sent when the meeting starts:
- **No interactive buttons** - read-only notification
- Automatically mentions all members who accepted in the reminder
- Serves as a final roll-call and meeting start announcement
- Example: "参加予定メンバー: <@123456> <@789012> <@345678>"

## Stateless Architecture

This bot is designed to be **stateless** - all attendance data is stored directly in the Discord message embeds using user mentions (`<@userid>`).

### Benefits

- **No database required**: All state is stored in Discord messages
- **Crash-resistant**: Bot can restart without losing any attendance data
- **Portable**: Works across multiple servers without shared state
- **Transparent**: You can see all responses directly in the message
- **Clickable mentions**: User responses appear as clickable Discord mentions

### How It Works

When a user clicks a button:
1. The bot reads the current attendance list from the embed fields
2. Parses user mentions (e.g., `<@123456789>`) from the "参加予定" and "不参加" fields
3. Updates the lists based on the button clicked
4. Saves the updated lists back to the embed

This means the message itself is the source of truth. Even if the bot restarts, it can still handle button clicks because it reads the current state from the message.

### Example Embed Fields

```
参加予定
<@123456789>
<@987654321>

不参加
<@111222333>
```

These mentions are clickable in Discord and contain the user ID, making the system fully stateless.

## Debug Mode

Debug mode allows you to test notifications without waiting for scheduled times.

### Enabling Debug Mode

Add to your `config.yaml`:

```yaml
debug:
  enabled: true
  command_prefix: "!debug"
```

### Debug Commands

Once enabled, you can use these commands in Discord:

- `!debug help` - Show all available debug commands
- `!debug list` - List all configured meetings with their indices
- `!debug test <index> reminder` - Send a test reminder notification for a specific meeting
- `!debug test <index> start` - Send a test start notification for a specific meeting
- `!debug test all` - Send reminder notifications for all meetings

### Examples

```
!debug list
```
Shows:
```
**登録されているミーティング:**

**[0]** 定例ミーティング
  時間: 20:30 JST
  曜日: Wednesday, Thursday, Saturday
  通知: 12時間前
```

```
!debug test 0 reminder
```
Sends a test reminder notification for the first meeting (index 0)

```
!debug test 0 start
```
Sends a test start notification for the first meeting

```
!debug test all
```
Sends reminder notifications for all configured meetings

**Note**: Debug commands only work when `debug.enabled: true` in your config file. This prevents accidental command execution in production.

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

### Development Workflow

This project includes a `justfile` for common development tasks:

```bash
# Install just if you don't have it
cargo install just

# List all available commands
just

# Development workflow (format, lint, test, build)
just dev

# Run tests
just test

# Run with live reload (requires cargo-watch)
just install-watch
just watch

# Check code formatting
just fmt-check

# Run linter
just lint

# Complete setup for new developers
just setup
```

### Running Tests

```bash
# Run all tests
just test

# Run tests with output
just test-verbose

# Run a specific test
just test-one test_parse_user_mentions_empty
```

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
- TWO notifications are sent:
  - Reminder: meeting_time - notification_hours_before
  - Start: meeting_time (when the meeting begins)

## License

MIT

---

# 日本語ドキュメント

NewGradSalary.jpチーム向けのDiscordボットです。スケジュールされたミーティングの通知を、メンバーの参加可否を収集できるインタラクティブなボタン付きで送信します。

## 機能

- **2回の通知**: ミーティングの12時間前と開始時に通知を送信
- **ステートレス設計**: 参加情報はDiscordメッセージ内に保存 - ボット再起動時もデータ消失なし
- JST（日本標準時）でのスケジュール通知
- インタラクティブなボタン付きのリッチエンベッドメッセージ
- メンバーはミーティングへの参加/不参加を選択可能（Discordメンション形式）
- 通知にリアルタイムで反応が表示される
- YAMLファイルで完全に設定可能
- 日本語対応
- **デバッグモード**: スケジュールを待たずに通知をテスト送信可能

## セットアップ手順

詳細な手順は上記の英語ドキュメントを参照してください。

簡単な手順:
1. Discord Developer Portalでボットを作成
2. チャンネルIDを取得
3. `config.example.yaml`を`config.yaml`にコピーして編集
4. `cargo run --release`で実行

## デバッグモード

通知のテスト送信が可能です。`config.yaml`に以下を追加:

```yaml
debug:
  enabled: true
  command_prefix: "!debug"
```

### 利用可能なコマンド

- `!debug help` - ヘルプを表示
- `!debug list` - ミーティング一覧を表示
- `!debug test <番号> reminder` - リマインダー通知をテスト送信
- `!debug test <番号> start` - 開始通知をテスト送信
- `!debug test all` - 全てのリマインダー通知をテスト送信

詳細は上記の英語ドキュメントを参照してください。
