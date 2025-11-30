mod config;
mod scheduler;
mod debug;

use crate::config::Config;
use crate::scheduler::{setup_scheduler, MeetingResponses, NotificationType};
use serenity::all::{
    ButtonStyle, ComponentInteraction, CreateActionRow, CreateButton, CreateEmbed,
    CreateInteractionResponse, CreateInteractionResponseMessage, EditMessage, GatewayIntents,
    Interaction, Message, Ready,
};
use serenity::async_trait;
use serenity::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info};

struct Handler {
    responses: MeetingResponses,
    config: Arc<Config>,
    http: Arc<serenity::http::Http>,
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        info!("{} is connected!", ready.user.name);
        if self.config.debug.enabled {
            info!("Debug mode is ENABLED. Use '{}' prefix for debug commands.", self.config.debug.command_prefix);
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Component(component) = interaction {
            handle_button_interaction(&ctx, &component, &self.responses).await;
        }
    }

    async fn message(&self, ctx: Context, msg: Message) {
        // Only process debug commands if debug mode is enabled
        if !self.config.debug.enabled {
            return;
        }

        // Ignore bot's own messages
        if msg.author.bot {
            return;
        }

        // Check if message starts with debug command prefix
        if msg.content.starts_with(&self.config.debug.command_prefix) {
            debug::handle_debug_command(&ctx, &msg, &self.config, &self.http, &self.responses).await;
        }
    }
}

async fn handle_button_interaction(
    ctx: &Context,
    interaction: &ComponentInteraction,
    _responses: &MeetingResponses,
) {
    let user_id = interaction.user.id;
    let user_mention = format!("<@{}>", user_id);

    // Get current state from the embed (stateless!)
    let original_embed = &interaction.message.embeds[0];
    let fields = &original_embed.fields;

    // Parse current accepted and declined lists from embed
    // Fields are: [0] = Team, [1] = DateTime, [2] = Accepted, [3] = Declined
    let mut accepted_users = if fields.len() > 2 {
        parse_user_mentions(&fields[2].value)
    } else {
        Vec::new()
    };

    let mut declined_users = if fields.len() > 3 {
        parse_user_mentions(&fields[3].value)
    } else {
        Vec::new()
    };

    // Remove user from both lists first
    accepted_users.retain(|id| id != &user_mention);
    declined_users.retain(|id| id != &user_mention);

    // Add to appropriate list based on button clicked
    match interaction.data.custom_id.as_str() {
        "accept" => {
            accepted_users.push(user_mention.clone());
            info!("User {} accepted the meeting", user_id);
        }
        "decline" => {
            declined_users.push(user_mention.clone());
            info!("User {} declined the meeting", user_id);
        }
        _ => {}
    }

    // Update the embed with new responses
    if let Err(e) = update_message_embed(ctx, interaction, &accepted_users, &declined_users).await
    {
        error!("Failed to update message: {}", e);
    }

    // Acknowledge the interaction
    if let Err(e) = interaction
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .content("回答を記録しました")
                    .ephemeral(true),
            ),
        )
        .await
    {
        error!("Failed to acknowledge interaction: {}", e);
    }
}

/// Parse user mentions from embed field value
/// Input: "<@123>\n<@456>" or "なし"
/// Output: vec!["<@123>", "<@456>"]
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

async fn update_message_embed(
    ctx: &Context,
    interaction: &ComponentInteraction,
    accepted_users: &[String],
    declined_users: &[String],
) -> anyhow::Result<()> {
    // Get the original embed
    let original_embed = &interaction.message.embeds[0];

    // Format accepted and declined lists with user mentions
    let accepted_text = if accepted_users.is_empty() {
        "なし".to_string()
    } else {
        accepted_users.join("\n")
    };

    let declined_text = if declined_users.is_empty() {
        "なし".to_string()
    } else {
        declined_users.join("\n")
    };

    // Create updated embed preserving original fields
    let mut new_embed = CreateEmbed::new()
        .title(original_embed.title.clone().unwrap_or_default())
        .description(original_embed.description.clone().unwrap_or_default())
        .color(original_embed.colour.unwrap_or(serenity::all::Colour::BLURPLE));

    // Add original fields (team, datetime)
    let fields = &original_embed.fields;
    if fields.len() >= 2 {
        new_embed = new_embed
            .field(&fields[0].name, &fields[0].value, fields[0].inline)
            .field(&fields[1].name, &fields[1].value, fields[1].inline);
    }

    // Add updated response fields with user mentions
    new_embed = new_embed
        .field("参加予定", accepted_text, true)
        .field("不参加", declined_text, true);

    // Preserve footer and timestamp
    if let Some(footer) = &original_embed.footer {
        new_embed = new_embed.footer(serenity::all::CreateEmbedFooter::new(&footer.text));
    }
    if let Some(timestamp) = &original_embed.timestamp {
        new_embed = new_embed.timestamp(timestamp.clone());
    }

    // Recreate buttons
    let buttons = CreateActionRow::Buttons(vec![
        CreateButton::new("accept")
            .label("✅ 参加")
            .style(ButtonStyle::Success),
        CreateButton::new("decline")
            .label("❌ 不参加")
            .style(ButtonStyle::Danger),
    ]);

    // Update the message
    interaction
        .message
        .clone()
        .edit(
            &ctx.http,
            EditMessage::new().embed(new_embed).components(vec![buttons]),
        )
        .await?;

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = Arc::new(Config::load("config.yaml")?);
    info!("Configuration loaded successfully");

    // Create shared state for meeting responses
    let responses: MeetingResponses = Arc::new(Mutex::new(HashMap::new()));

    // Configure Discord intents
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILDS;

    // Create Discord client
    let mut client = Client::builder(&config.discord.token, intents)
        .event_handler(Handler {
            responses: responses.clone(),
            config: config.clone(),
            http: Arc::new(serenity::http::Http::new(&config.discord.token)),
        })
        .await?;

    // Get HTTP client for scheduler
    let http = client.http.clone();

    // Setup scheduler
    let _scheduler = setup_scheduler((*config).clone(), http, responses.clone()).await?;

    info!("Starting Discord bot...");

    // Start the bot
    client.start().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_user_mentions_empty() {
        assert_eq!(parse_user_mentions("なし"), Vec::<String>::new());
        assert_eq!(parse_user_mentions(""), Vec::<String>::new());
        assert_eq!(parse_user_mentions("   "), Vec::<String>::new());
    }

    #[test]
    fn test_parse_user_mentions_single() {
        let result = parse_user_mentions("<@123456789>");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "<@123456789>");
    }

    #[test]
    fn test_parse_user_mentions_multiple() {
        let input = "<@123456789>\n<@987654321>\n<@111222333>";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], "<@123456789>");
        assert_eq!(result[1], "<@987654321>");
        assert_eq!(result[2], "<@111222333>");
    }

    #[test]
    fn test_parse_user_mentions_with_whitespace() {
        let input = "  <@123456789>  \n  <@987654321>  ";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "<@123456789>");
        assert_eq!(result[1], "<@987654321>");
    }

    #[test]
    fn test_parse_user_mentions_filters_invalid() {
        let input = "<@123456789>\ninvalid line\n<@987654321>\nmore text";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "<@123456789>");
        assert_eq!(result[1], "<@987654321>");
    }

    #[test]
    fn test_parse_user_mentions_filters_incomplete() {
        let input = "<@123456789>\n<@incomplete\n@987654321>\n<@111222333>";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "<@123456789>");
        assert_eq!(result[1], "<@111222333>");
    }

    #[test]
    fn test_parse_user_mentions_empty_lines() {
        let input = "<@123456789>\n\n\n<@987654321>";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "<@123456789>");
        assert_eq!(result[1], "<@987654321>");
    }

    #[test]
    fn test_parse_user_mentions_real_discord_ids() {
        let input = "<@123456789012345678>\n<@987654321098765432>";
        let result = parse_user_mentions(input);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "<@123456789012345678>");
        assert_eq!(result[1], "<@987654321098765432>");
    }
}
