mod config;
mod scheduler;

use crate::config::Config;
use crate::scheduler::{setup_scheduler, MeetingResponses};
use serenity::all::{
    ButtonStyle, ComponentInteraction, CreateActionRow, CreateButton, CreateEmbed,
    CreateInteractionResponse, CreateInteractionResponseMessage, EditMessage, GatewayIntents,
    Interaction, Ready,
};
use serenity::async_trait;
use serenity::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info};

struct Handler {
    responses: MeetingResponses,
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        info!("{} is connected!", ready.user.name);
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Component(component) = interaction {
            handle_button_interaction(&ctx, &component, &self.responses).await;
        }
    }
}

async fn handle_button_interaction(
    ctx: &Context,
    interaction: &ComponentInteraction,
    responses: &MeetingResponses,
) {
    let user_name = interaction.user.name.clone();
    let message_id = interaction.message.id.to_string();

    // Find the meeting response by message_id
    let mut responses_lock = responses.lock().await;
    let meeting_response = responses_lock
        .iter_mut()
        .find(|(_, response)| response.message_id == message_id);

    if let Some((_, response)) = meeting_response {
        // Remove user from both lists first
        response.accepted.retain(|name| name != &user_name);
        response.declined.retain(|name| name != &user_name);

        // Add to appropriate list based on button clicked
        match interaction.data.custom_id.as_str() {
            "accept" => {
                response.accepted.push(user_name.clone());
                info!("User {} accepted the meeting", user_name);
            }
            "decline" => {
                response.declined.push(user_name.clone());
                info!("User {} declined the meeting", user_name);
            }
            _ => {}
        }

        // Update the embed with new responses
        if let Err(e) = update_message_embed(ctx, interaction, response).await {
            error!("Failed to update message: {}", e);
        }

        // Acknowledge the interaction
        if let Err(e) = interaction
            .create_response(
                &ctx.http,
                CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new()
                        .content(format!("回答を記録しました: {}", user_name))
                        .ephemeral(true),
                ),
            )
            .await
        {
            error!("Failed to acknowledge interaction: {}", e);
        }
    } else {
        error!("Could not find meeting response for message {}", message_id);
    }
}

async fn update_message_embed(
    ctx: &Context,
    interaction: &ComponentInteraction,
    response: &scheduler::MeetingResponse,
) -> anyhow::Result<()> {
    // Get the original embed
    let original_embed = &interaction.message.embeds[0];

    // Format accepted and declined lists
    let accepted_text = if response.accepted.is_empty() {
        "なし".to_string()
    } else {
        response.accepted.join("\n")
    };

    let declined_text = if response.declined.is_empty() {
        "なし".to_string()
    } else {
        response.declined.join("\n")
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

    // Add updated response fields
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
    let config = Config::load("config.yaml")?;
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
        })
        .await?;

    // Get HTTP client for scheduler
    let http = client.http.clone();

    // Setup scheduler
    let _scheduler = setup_scheduler(config.clone(), http, responses.clone()).await?;

    info!("Starting Discord bot...");

    // Start the bot
    client.start().await?;

    Ok(())
}
