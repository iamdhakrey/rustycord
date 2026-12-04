use async_trait::async_trait;
use rustycord::{
    client::Client,
    gateway::intents,
    interactions::{
        ApplicationCommandOptionType, Interaction, SlashCommand, SlashCommandOption,
        SlashCommandResult,
    },
    utils::restrictions::CommandRestrictions,
};

struct DeploymentStatus;

#[async_trait]
impl SlashCommand for DeploymentStatus {
    fn name(&self) -> &str {
        "deploy-status"
    }

    fn description(&self) -> &str {
        "Check the current deployment status"
    }

    fn restrictions(&self) -> CommandRestrictions {
        CommandRestrictions::builder()
            .guild_only()
            .require_permissions(0x8) // Administrator
    }

    async fn execute(&self, _interaction: &Interaction, _client: &Client) -> SlashCommandResult {
        Ok(Some(
            "Deployment status: all systems operational".to_string(),
        ))
    }
}

struct Greet;

#[async_trait]
impl SlashCommand for Greet {
    fn name(&self) -> &str {
        "greet"
    }

    fn description(&self) -> &str {
        "Greet someone"
    }

    fn options(&self) -> Vec<SlashCommandOption> {
        vec![SlashCommandOption::new(
            "name",
            "Who should be greeted?",
            ApplicationCommandOptionType::String,
        )
        .required(true)]
    }

    async fn execute(&self, interaction: &Interaction, _client: &Client) -> SlashCommandResult {
        let name = interaction
            .option("name")
            .and_then(|option| option.value.as_ref())
            .and_then(|value| value.as_str())
            .unwrap_or("world");
        Ok(Some(format!("Hello, {}!", name)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN")?;

    let mut client = Client::new();
    let user = client.login(token).await;
    println!("Logged in as {}", user.username);

    let application_id = client
        .application_id()
        .ok_or("Failed to load application metadata")?;

    let registry = client.get_slash_command_registry();
    registry.register(Greet).await;
    registry.register(DeploymentStatus).await;

    if let Ok(guild_id) = std::env::var("DISCORD_GUILD_ID") {
        registry
            .register_guild(&client, &application_id, &guild_id)
            .await?;
    } else {
        registry.register_global(&client, &application_id).await?;
    }

    client.initialize_shards(1).await;
    client.start_shards(Some(intents::GUILDS), None).await;
    client.wait_for_shutdown().await;
    Ok(())
}
