use async_trait::async_trait;
use rustycord::{
    bot::BotBase,
    client::Client,
    gateway::intents,
    handlers::message_handler::MessageHandler,
    logger,
    message::ChannelMessage,
    prefix::{PrefixCommand, PrefixCommandResult, PrefixListener},
    utils::restrictions::CommandRestrictions,
};
use std::sync::Arc;

/// Only users with the configured role can run this command.
struct RestrictedPing;

#[async_trait]
impl PrefixCommand for RestrictedPing {
    async fn execute(&self, message: &ChannelMessage, _args: Vec<&str>) -> PrefixCommandResult {
        Ok(Some(format!(
            "<@{}> Restricted ping succeeded!",
            message.author.id
        )))
    }

    fn description(&self) -> &str {
        "Respond only to users with ADMIN_ROLE_ID"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["admin-ping"]
    }

    fn restrictions(&self) -> CommandRestrictions {
        let role_id = std::env::var("ADMIN_ROLE_ID")
            .expect("Set ADMIN_ROLE_ID before running the restricted prefix example");
        CommandRestrictions::builder()
            .allow_role(role_id)
            .guild_only()
    }
}

struct PrefixHandler {
    listener: Arc<PrefixListener>,
}

#[async_trait]
impl MessageHandler for PrefixHandler {
    async fn on_message_create(
        &self,
        message: &ChannelMessage,
        client: &Client,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if message.author.bot.unwrap_or(false) {
            return Ok(());
        }

        if let Some(response) = self.listener.handle_message(message).await? {
            client
                .send_text_message(&message.channel_id, &response)
                .await?;
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    logger::setup_logger("info".to_string())?;

    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN must be set");
    let intents = intents::GUILDS | intents::GUILD_MESSAGES | intents::MESSAGE_CONTENT;

    let mut bot = BotBase::new(Some(intents)).await;
    let user = bot.login(token).await;
    println!("Logged in as {}", user.username);

    let listener = Arc::new(PrefixListener::new("!"));
    listener
        .register_command("restricted-ping", Box::new(RestrictedPing))
        .await;

    if let Some(client) = &bot.client {
        let dispatcher = client.get_event_dispatcher();
        dispatcher
            .get_message_handlers()
            .add_handler(PrefixHandler { listener })
            .await;
    }

    println!("Watching for !restricted-ping");
    bot.connect(bot.intents, Some(true)).await;
    Ok(())
}
