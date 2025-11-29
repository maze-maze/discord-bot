# Debug Commands Quick Reference

## Enable Debug Mode

Edit `config.yaml` and add:

```yaml
debug:
  enabled: true
  command_prefix: "!debug"
```

## Available Commands

### Help
```
!debug help
!debug h
```
Shows all available debug commands with usage examples.

### List Meetings
```
!debug list
!debug l
```
Displays all configured meetings with their:
- Index number (for use in test commands)
- Meeting name
- Scheduled time (JST)
- Days of week
- Notification hours before

Example output:
```
**登録されているミーティング:**

**[0]** 定例ミーティング
  時間: 20:30 JST
  曜日: Wednesday, Thursday, Saturday
  通知: 12時間前
```

### Test Single Meeting

#### Test Reminder Notification
```
!debug test <index> reminder
!debug t <index> reminder
!debug t <index> r
```
Sends a reminder notification for the meeting at the specified index.

Example:
```
!debug test 0 reminder
```

#### Test Start Notification
```
!debug test <index> start
!debug t <index> start
!debug t <index> s
```
Sends a start notification for the meeting at the specified index.

Example:
```
!debug test 0 start
```

### Test All Meetings
```
!debug test all
!debug t all
```
Sends reminder notifications for ALL configured meetings at once.

## Usage Tips

1. **Find meeting index**: Use `!debug list` to see all meetings and their indices
2. **Test both types**: Test both `reminder` and `start` notifications to see the difference
3. **Disable in production**: Set `debug.enabled: false` when deploying to production
4. **Custom prefix**: You can change `command_prefix` to any string you prefer

## Security Notes

- Debug mode is disabled by default (`enabled: false`)
- Commands only work when debug mode is explicitly enabled in config
- Anyone in the Discord server can use debug commands when enabled
- Consider using a separate test server for debugging

## Troubleshooting

**Commands not working?**
- Check that `debug.enabled: true` in `config.yaml`
- Restart the bot after changing the config
- Verify you're using the correct command prefix

**Notifications not sending?**
- Check bot has permission to send messages in the channel
- Verify `channel_id` is correct in config
- Check bot logs for error messages
