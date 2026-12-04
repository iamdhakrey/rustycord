use async_trait::async_trait;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::json;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

use crate::client::Client;
use crate::utils::restrictions::{CommandInvocationContext, CommandRestrictions};

pub type SlashCommandResult = Result<Option<String>, Box<dyn std::error::Error + Send + Sync>>;

/// Discord application command option types.
/// <https://discord.com/developers/docs/interactions/application-commands#application-command-object-application-command-option-structure>
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationCommandOptionType {
    SubCommand = 1,
    SubCommandGroup = 2,
    String = 3,
    Integer = 4,
    Boolean = 5,
    User = 6,
    Channel = 7,
    Role = 8,
    Mentionable = 9,
    Number = 10,
}

impl Serialize for ApplicationCommandOptionType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u8(*self as u8)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SlashCommandOption {
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub option_type: ApplicationCommandOptionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<SlashCommandOption>>,
}

impl SlashCommandOption {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        option_type: ApplicationCommandOptionType,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            option_type,
            required: None,
            options: None,
        }
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    pub fn options(mut self, options: Vec<SlashCommandOption>) -> Self {
        self.options = Some(options);
        self
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SlashCommandDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub command_type: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SlashCommandOption>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ApplicationCommandDataOption {
    pub name: String,
    #[serde(rename = "type")]
    pub option_type: u8,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    #[serde(default)]
    pub options: Vec<ApplicationCommandDataOption>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InteractionData {
    pub id: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub options: Vec<ApplicationCommandDataOption>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Interaction {
    pub id: String,
    pub application_id: String,
    #[serde(rename = "type")]
    pub interaction_type: u8,
    pub data: Option<InteractionData>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub member: Option<serde_json::Value>,
    pub user: Option<serde_json::Value>,
    pub token: String,
}

impl Interaction {
    pub fn command_name(&self) -> Option<&str> {
        self.data.as_ref()?.name.as_deref()
    }

    pub fn option(&self, name: &str) -> Option<&ApplicationCommandDataOption> {
        self.data
            .as_ref()?
            .options
            .iter()
            .find(|option| option.name == name)
    }
}

#[async_trait]
pub trait SlashCommand: Send + Sync {
    fn name(&self) -> &str;

    fn description(&self) -> &str {
        "No description provided"
    }

    fn options(&self) -> Vec<SlashCommandOption> {
        Vec::new()
    }

    fn restrictions(&self) -> CommandRestrictions {
        CommandRestrictions::unrestricted()
    }

    async fn execute(&self, interaction: &Interaction, client: &Client) -> SlashCommandResult;

    fn definition(&self) -> SlashCommandDefinition {
        SlashCommandDefinition {
            name: self.name().to_string(),
            description: self.description().to_string(),
            command_type: 1,
            options: self.options(),
        }
    }
}

pub struct SlashCommandBuilder {
    name: String,
    description: String,
    options: Vec<SlashCommandOption>,
}

impl SlashCommandBuilder {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            options: Vec::new(),
        }
    }

    pub fn option(mut self, option: SlashCommandOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn build(self) -> SlashCommandDefinition {
        SlashCommandDefinition {
            name: self.name,
            description: self.description,
            command_type: 1,
            options: self.options,
        }
    }
}

#[derive(Clone, Default)]
pub struct SlashCommandRegistry {
    commands: Arc<RwLock<HashMap<String, Arc<dyn SlashCommand>>>>,
}

impl SlashCommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn register<H>(&self, command: H)
    where
        H: SlashCommand + 'static,
    {
        let name = command.name().to_ascii_lowercase();
        self.commands.write().await.insert(name, Arc::new(command));
    }

    pub async fn definitions(&self) -> Vec<SlashCommandDefinition> {
        self.commands
            .read()
            .await
            .values()
            .map(|command| command.definition())
            .collect()
    }

    pub async fn register_global(
        &self,
        client: &Client,
        application_id: &str,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        let definitions = self.definitions().await;
        let body = serde_json::to_value(definitions)?;
        client
            .overwrite_global_application_commands(application_id, body)
            .await
    }

    pub async fn register_guild(
        &self,
        client: &Client,
        application_id: &str,
        guild_id: &str,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        let definitions = self.definitions().await;
        let body = serde_json::to_value(definitions)?;
        client
            .overwrite_guild_application_commands(application_id, guild_id, body)
            .await
    }

    pub async fn handle_interaction(
        &self,
        interaction: &Interaction,
        client: &Client,
    ) -> SlashCommandResult {
        if interaction.interaction_type != 2 {
            return Ok(None);
        }

        let name = match interaction.command_name() {
            Some(name) => name.to_ascii_lowercase(),
            None => return Ok(None),
        };

        let command = self.commands.read().await.get(&name).map(Arc::clone);
        let command = match command {
            Some(command) => command,
            None => {
                let response = json!({
                    "type": 4,
                    "data": {
                        "content": format!("Unknown slash command: /{}", name),
                        "flags": 64
                    }
                });
                client
                    .respond_to_interaction(&interaction.id, &interaction.token, response)
                    .await?;
                return Ok(None);
            }
        };

        let access_context = CommandInvocationContext::from_interaction(interaction);
        if let Err(violation) = command.restrictions().check(&access_context) {
            let response = json!({
                "type": 4,
                "data": {
                    "content": violation.to_string(),
                    "flags": 64
                }
            });
            client
                .respond_to_interaction(&interaction.id, &interaction.token, response)
                .await?;
            return Ok(None);
        }

        let response = command.execute(interaction, client).await;
        match response {
            Ok(Some(content)) => {
                let body = json!({
                    "type": 4,
                    "data": { "content": content }
                });
                client
                    .respond_to_interaction(&interaction.id, &interaction.token, body)
                    .await?;
                Ok(None)
            }
            Ok(None) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    use super::{
        ApplicationCommandDataOption, ApplicationCommandOptionType, Interaction, InteractionData,
        SlashCommand, SlashCommandBuilder, SlashCommandOption, SlashCommandRegistry,
        SlashCommandResult,
    };

    #[test]
    fn command_definition_serializes_supported_option_types() {
        let definition = SlashCommandBuilder::new("deploy", "Deploy the app")
            .option(
                SlashCommandOption::new(
                    "service",
                    "Subcommand group",
                    ApplicationCommandOptionType::SubCommandGroup,
                )
                .options(vec![SlashCommandOption::new(
                    "api",
                    "Deploy the API",
                    ApplicationCommandOptionType::SubCommand,
                )
                .options(vec![
                    SlashCommandOption::new(
                        "name",
                        "Service name",
                        ApplicationCommandOptionType::String,
                    )
                    .required(true),
                    SlashCommandOption::new(
                        "confirm",
                        "Confirm deployment",
                        ApplicationCommandOptionType::Boolean,
                    ),
                ])]),
            )
            .build();
        let value = serde_json::to_value(definition).unwrap();
        assert_eq!(value["type"], 1);
        assert_eq!(value["options"][0]["type"], 2);
        assert_eq!(value["options"][0]["options"][0]["type"], 1);
        assert_eq!(value["options"][0]["options"][0]["options"][0]["type"], 3);
        assert_eq!(value["options"][0]["options"][0]["options"][1]["type"], 5);
    }

    #[test]
    fn interaction_deserializes_options_and_looks_them_up() {
        let interaction: Interaction = serde_json::from_value(serde_json::json!({
            "id": "interaction-1",
            "application_id": "application-1",
            "type": 2,
            "token": "interaction-token",
            "data": {
                "id": "command-1",
                "name": "deploy",
                "options": [{"name":"service","type":3,"value":"api"}]
            }
        }))
        .unwrap();
        assert_eq!(interaction.command_name(), Some("deploy"));
        assert_eq!(
            interaction
                .option("service")
                .and_then(|option| option.value.as_ref()),
            Some(&serde_json::json!("api"))
        );
    }

    #[test]
    fn typed_option_data_defaults_are_empty() {
        let _options: Vec<ApplicationCommandDataOption> = Vec::new();
        let data = InteractionData::default();
        assert!(data.options.is_empty());
    }

    struct CountingCommand {
        executions: Arc<AtomicUsize>,
    }

    #[async_trait::async_trait]
    impl SlashCommand for CountingCommand {
        fn name(&self) -> &str {
            "deploy"
        }

        fn description(&self) -> &str {
            "Deploy"
        }

        async fn execute(
            &self,
            _interaction: &Interaction,
            _client: &crate::client::Client,
        ) -> SlashCommandResult {
            self.executions.fetch_add(1, Ordering::SeqCst);
            Ok(None)
        }
    }

    #[tokio::test]
    async fn registry_dispatches_known_application_command_without_duplicate_response() {
        let executions = Arc::new(AtomicUsize::new(0));
        let registry = SlashCommandRegistry::new();
        registry
            .register(CountingCommand {
                executions: executions.clone(),
            })
            .await;
        let interaction: Interaction = serde_json::from_value(serde_json::json!({
            "id": "interaction-1",
            "application_id": "application-1",
            "type": 2,
            "token": "interaction-token",
            "data": {"id":"command-1","name":"deploy","options":[]}
        }))
        .unwrap();

        registry
            .handle_interaction(&interaction, &crate::client::Client::new())
            .await
            .unwrap();

        assert_eq!(executions.load(Ordering::SeqCst), 1);
    }
}
