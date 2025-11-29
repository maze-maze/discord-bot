# Stateless Architecture Guide

## Overview

This Discord bot uses a **stateless architecture** where all meeting attendance data is stored directly in Discord message embeds rather than in memory or a database.

## Key Concepts

### User Mentions as Data Storage

Instead of storing usernames as plain text, we use Discord's user mention format:
- Format: `<@userid>`
- Example: `<@123456789012345678>`

### Benefits

1. **Clickable**: Mentions appear as clickable Discord user tags
2. **Persistent**: User IDs stored in the message survive bot restarts
3. **Accurate**: User IDs are immutable (unlike display names)
4. **No Database**: All state lives in Discord messages

## Notification Types

### Reminder Notification (⏰ 事前通知)
- Sent `notification_hours_before` hours before the meeting
- **Interactive**: Has buttons for members to accept/decline
- **Stateful in Discord**: Responses stored in the embed fields
- Members can change their response at any time

### Start Notification (🔔 開始通知)
- Sent when the meeting actually starts
- **Read-only**: No buttons, just informational
- **Reads from Reminder**: Fetches the reminder message to get accepted users
- Mentions all attendees who accepted in the reminder
- Serves as final roll-call and meeting start announcement

## How It Works

### 1. Reminder Notification Sent

When a reminder is sent:
```
参加予定: なし
不参加: なし
```

### 2. User Clicks Button

User with ID `123456789012345678` clicks "参加":
- Bot reads current embed fields
- Parses existing user mentions
- Adds `<@123456789012345678>` to accepted list
- Updates embed

```
参加予定: <@123456789012345678>
不参加: なし
```

### 3. Another User Responds

User with ID `987654321098765432` clicks "不参加":
```
参加予定: <@123456789012345678>
不参加: <@987654321098765432>
```

### 4. User Changes Mind

Original user clicks "不参加":
- Bot removes `<@123456789012345678>` from accepted
- Bot adds `<@123456789012345678>` to declined

```
参加予定: なし
不参加: <@123456789012345678>
<@987654321098765432>
```

### 5. Start Notification

When the meeting starts:
- Bot looks up the reminder message ID from the responses HashMap
- Fetches the reminder message from Discord
- Parses the "参加予定" field to get accepted users
- Creates a new message mentioning all attendees

```
🔔 定例ミーティング - 開始通知

ただいま開始です！

参加予定メンバー: <@123456789012345678> <@987654321098765432>
```

**No buttons** - this is read-only. All the state came from the reminder message.

## Implementation Details

### Parsing User Mentions

```rust
fn parse_user_mentions(field_value: &str) -> Vec<String> {
    if field_value.trim() == "なし" || field_value.trim().is_empty() {
        return Vec::new();
    }

    field_value
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && line.starts_with("<@") && line.ends_with(">"))
        .map(|line| line.to_string())
        .collect()
}
```

### Button Interaction Handler

```rust
async fn handle_button_interaction(
    ctx: &Context,
    interaction: &ComponentInteraction,
    _responses: &MeetingResponses,
) {
    let user_id = interaction.user.id;
    let user_mention = format!("<@{}>", user_id);

    // Get current state from embed (stateless!)
    let original_embed = &interaction.message.embeds[0];
    let fields = &original_embed.fields;

    // Parse current lists
    let mut accepted_users = parse_user_mentions(&fields[2].value);
    let mut declined_users = parse_user_mentions(&fields[3].value);

    // Update lists
    accepted_users.retain(|id| id != &user_mention);
    declined_users.retain(|id| id != &user_mention);

    match interaction.data.custom_id.as_str() {
        "accept" => accepted_users.push(user_mention.clone()),
        "decline" => declined_users.push(user_mention.clone()),
        _ => {}
    }

    // Update embed with new state
    update_message_embed(ctx, interaction, &accepted_users, &declined_users).await?;
}
```

## Advantages

### 1. Crash Resistant
```
Bot starts → Sends notification → Crash → Restart → Still works!
```
Even after restart, button clicks work because state is in the message.

### 2. No Database Setup
No PostgreSQL, SQLite, or any database needed. Discord is the database.

### 3. Portable
Deploy to multiple servers without shared state or migrations.

### 4. Transparent
Users can see attendance directly in the message. No hidden state.

### 5. Audit Trail
Discord message history serves as an audit log of all changes.

## Limitations

### 1. Message Limits
Discord embeds have field value limits (1024 characters). For large teams:
- ~50 users per field (at ~20 chars per mention)
- Consider pagination or limiting responses if needed

### 2. Message Dependency
If the Discord message is deleted, attendance data is lost. However:
- This is intentional - old meetings should be cleaned up
- Each notification is independent

### 3. No Historical Analytics
Since state is distributed across messages:
- Hard to query "who attended most meetings"
- Would need to scan all messages
- Consider a separate analytics bot if needed

## Testing Statelessness

1. Send a test notification:
   ```
   !debug test 0 reminder
   ```

2. Have users click buttons to respond

3. Restart the bot:
   ```
   ctrl+c
   cargo run --release
   ```

4. Click buttons again - they still work!

5. Check the embed - user mentions are preserved

## Migration Notes

### From Previous Version

If upgrading from a version that used usernames:
- Old messages will show usernames (e.g., "shion")
- New messages will show mentions (e.g., "<@123...>")
- Button clicks on old messages will create new-format entries
- Consider this a soft migration

### Database-backed Versions

If you previously used a database:
- No migration needed
- Simply stop writing to database
- All new state goes to Discord messages
- Old database data can be archived

## Best Practices

1. **Keep messages**: Don't auto-delete notification messages until meeting is over
2. **Monitor limits**: Watch for field size limits on large teams
3. **Test restarts**: Periodically verify stateless behavior works
4. **Document format**: If extending, maintain `<@userid>` format consistency

## Conclusion

The stateless architecture makes this bot simple, reliable, and portable. By leveraging Discord's message storage, we eliminate the need for external databases while providing a better user experience through clickable mentions.
