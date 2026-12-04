use async_trait::async_trait;
use log::{debug, error, info, warn};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::message::ChannelMessage;
use crate::utils::{
    restrictions::{CommandInvocationContext, CommandRestrictions},
    Args,
};

pub type PrefixCommandResult = Result<Option<String>, Box<dyn std::error::Error + Send + Sync>>;

fn normalize_name(name: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        name.to_string()
    } else {
        name.to_lowercase()
    }
}

/// A command that can be executed when a message matches a prefix.
#[async_trait]
pub trait PrefixCommand: Send + Sync {
    /// Legacy whitespace-separated argument interface.
    async fn execute(&self, message: &ChannelMessage, args: Vec<&str>) -> PrefixCommandResult;

    /// Quote-aware argument interface used by the command framework.
    async fn execute_with_args(&self, message: &ChannelMessage, args: Args) -> PrefixCommandResult {
        let legacy_args: Vec<&str> = args.as_ref().iter().map(String::as_str).collect();
        self.execute(message, legacy_args).await
    }

    fn description(&self) -> &str;

    fn aliases(&self) -> Vec<&str> {
        vec![]
    }

    fn restrictions(&self) -> CommandRestrictions {
        CommandRestrictions::unrestricted()
    }
}

/// Registry and dispatcher for prefix commands.
pub struct PrefixListener {
    prefix: String,
    commands: Arc<RwLock<HashMap<String, Box<dyn PrefixCommand>>>>,
    aliases: Arc<RwLock<HashMap<String, String>>>,
    case_sensitive: bool,
}

impl PrefixListener {
    pub fn new(prefix: &str) -> Self {
        info!("Creating PrefixListener with prefix: '{}'", prefix);
        Self {
            prefix: prefix.to_string(),
            commands: Arc::new(RwLock::new(HashMap::new())),
            aliases: Arc::new(RwLock::new(HashMap::new())),
            case_sensitive: false,
        }
    }

    pub fn new_case_sensitive(prefix: &str) -> Self {
        info!(
            "Creating case-sensitive PrefixListener with prefix: '{}'",
            prefix
        );
        Self {
            prefix: prefix.to_string(),
            commands: Arc::new(RwLock::new(HashMap::new())),
            aliases: Arc::new(RwLock::new(HashMap::new())),
            case_sensitive: true,
        }
    }

    async fn resolved_command_name(&self, name: &str) -> String {
        let normalized_name = normalize_name(name, self.case_sensitive);
        self.aliases
            .read()
            .await
            .get(&normalized_name)
            .cloned()
            .unwrap_or(normalized_name)
    }

    pub async fn register_command(&self, name: &str, command: Box<dyn PrefixCommand>) {
        let normalized_name = normalize_name(name, self.case_sensitive);
        let command_aliases: Vec<String> =
            command.aliases().into_iter().map(str::to_owned).collect();
        self.commands
            .write()
            .await
            .insert(normalized_name.clone(), command);
        info!(
            "Registered command '{}' with prefix '{}'",
            name, self.prefix
        );

        let mut aliases = self.aliases.write().await;
        for alias in command_aliases {
            let normalized_alias = normalize_name(&alias, self.case_sensitive);
            aliases.insert(normalized_alias, normalized_name.clone());
        }
    }

    pub async fn unregister_command(&self, name: &str) {
        let normalized_name = normalize_name(name, self.case_sensitive);
        let mut commands = self.commands.write().await;
        if let Some(command) = commands.remove(&normalized_name) {
            let mut aliases = self.aliases.write().await;
            for alias in command.aliases() {
                aliases.remove(&normalize_name(alias, self.case_sensitive));
            }
            info!("Unregistered command '{}'", name);
        } else {
            warn!("Attempted to unregister non-existent command '{}'", name);
        }
    }

    /// Parse and execute a matching command.
    pub async fn handle_message(&self, message: &ChannelMessage) -> PrefixCommandResult {
        if !message.content.starts_with(&self.prefix) {
            return Ok(None);
        }

        let content = &message.content[self.prefix.len()..];
        let parts = Args::parse(content)
            .map_err(|parse_error| format!("Failed to parse command arguments: {}", parse_error))?;
        if parts.is_empty() {
            debug!("No command specified after prefix");
            return Ok(None);
        }

        let command_name = parts.get(0).expect("argument presence was checked");
        let args = Args::from(parts.rest().to_vec());
        let resolved_name = self.resolved_command_name(command_name).await;
        let commands = self.commands.read().await;

        match commands.get(&resolved_name) {
            Some(command) => {
                let restrictions = command.restrictions();
                let access_context = CommandInvocationContext::from_channel_message(message);
                if let Err(violation) = restrictions.check(&access_context) {
                    warn!(
                        "Denied command '{}' for user {}: {}",
                        command_name, message.author.id, violation
                    );
                    return Ok(Some(violation.to_string()));
                }
                debug!(
                    "Executing command '{}' for user {} with args: {:?}",
                    command_name, message.author.id, args
                );
                command
                    .execute_with_args(message, args)
                    .await
                    .map_err(|command_error| {
                        error!(
                            "Error executing command '{}': {}",
                            command_name, command_error
                        );
                        command_error
                    })
            }
            None => {
                debug!(
                    "Unknown command '{}' with prefix '{}'",
                    command_name, self.prefix
                );
                Ok(None)
            }
        }
    }

    pub async fn list_commands(&self) -> Vec<String> {
        self.commands.read().await.keys().cloned().collect()
    }

    pub async fn get_command_help(&self, command_name: &str) -> Option<String> {
        let resolved_name = self.resolved_command_name(command_name).await;
        self.commands
            .read()
            .await
            .get(&resolved_name)
            .map(|command| command.description().to_string())
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }
}

impl Default for PrefixListener {
    fn default() -> Self {
        Self::new("!")
    }
}

/// Built-in help command.
pub struct HelpCommand {
    listener: Arc<PrefixListener>,
}

impl HelpCommand {
    pub fn new(listener: Arc<PrefixListener>) -> Self {
        Self { listener }
    }
}

#[async_trait]
impl PrefixCommand for HelpCommand {
    async fn execute(&self, _message: &ChannelMessage, args: Vec<&str>) -> PrefixCommandResult {
        if args.is_empty() {
            let mut commands = self.listener.list_commands().await;
            commands.sort();
            if commands.is_empty() {
                return Ok(Some("No commands available.".to_string()));
            }
            let mut response = format!(
                "Available commands (prefix: `{}`):\n",
                self.listener.prefix()
            );
            for command in commands {
                response.push_str(&format!("• `{}{}`\n", self.listener.prefix(), command));
            }
            response.push_str(&format!(
                "\nUse `{}help <command>` for detailed help.",
                self.listener.prefix()
            ));
            Ok(Some(response))
        } else {
            let command_name = args[0];
            match self.listener.get_command_help(command_name).await {
                Some(help) => Ok(Some(format!(
                    "**{}{}**: {}",
                    self.listener.prefix(),
                    command_name,
                    help
                ))),
                None => Ok(Some(format!(
                    "Command `{}{}` not found.",
                    self.listener.prefix(),
                    command_name
                ))),
            }
        }
    }

    fn description(&self) -> &str {
        "Show available commands or get help for a specific command"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["h", "?"]
    }
}

pub struct PingCommand;

#[async_trait]
impl PrefixCommand for PingCommand {
    async fn execute(&self, _message: &ChannelMessage, _args: Vec<&str>) -> PrefixCommandResult {
        Ok(Some("Pong! 🏓".to_string()))
    }

    fn description(&self) -> &str {
        "Test if the bot is responding"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["pong"]
    }
}

pub struct EchoPrefixCommand;

#[async_trait]
impl PrefixCommand for EchoPrefixCommand {
    async fn execute(&self, _message: &ChannelMessage, args: Vec<&str>) -> PrefixCommandResult {
        if args.is_empty() {
            Ok(Some("Please provide text to echo!".to_string()))
        } else {
            Ok(Some(args.join(" ")))
        }
    }

    fn description(&self) -> &str {
        "Echo back the provided text"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["repeat", "say"]
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    use serde_json::json;

    use super::{PrefixCommand, PrefixCommandResult, PrefixListener};
    use crate::message::ChannelMessage;
    use crate::utils::restrictions::CommandRestrictions;

    fn guild_message(content: &str, roles: &[&str]) -> ChannelMessage {
        serde_json::from_value(json!({
            "id": "100",
            "channel_id": "200",
            "guild_id": "300",
            "member": {
                "roles": roles,
                "permissions": "8"
            },
            "author": {
                "id": "10",
                "username": "tester",
                "discriminator": "0",
                "avatar": "hash",
                "public_flags": 0
            },
            "content": content,
            "timestamp": "2026-12-04T00:00:00Z",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mentions": [],
            "mention_roles": [],
            "attachments": [],
            "embeds": [],
            "reactions": null,
            "nonce": null,
            "pinned": false,
            "webhook_id": null,
            "type": 0,
            "activity": null,
            "application": null
        }))
        .unwrap()
    }

    struct DummyCommand;

    #[async_trait::async_trait]
    impl PrefixCommand for DummyCommand {
        async fn execute(
            &self,
            _message: &ChannelMessage,
            _args: Vec<&str>,
        ) -> PrefixCommandResult {
            Ok(None)
        }

        fn description(&self) -> &str {
            "Dummy command"
        }

        fn aliases(&self) -> Vec<&str> {
            vec!["Dummy-Alias"]
        }
    }

    #[tokio::test]
    async fn aliases_resolve_to_canonical_commands_case_insensitively() {
        let listener = PrefixListener::new("!");
        listener
            .register_command("Dummy", Box::new(DummyCommand))
            .await;

        assert_eq!(listener.resolved_command_name("dummy-alias").await, "dummy");
        assert_eq!(listener.resolved_command_name("DUMMY").await, "dummy");
        assert!(listener.get_command_help("DUMMY-ALIAS").await.is_some());
    }

    #[tokio::test]
    async fn unregister_removes_command_and_alias() {
        let listener = PrefixListener::new("!");
        listener
            .register_command("Dummy", Box::new(DummyCommand))
            .await;
        listener.unregister_command("dummy").await;

        assert!(listener.list_commands().await.is_empty());
        assert!(listener.get_command_help("dummy-alias").await.is_none());
    }

    struct RestrictedCommand {
        executions: Arc<AtomicUsize>,
    }

    #[async_trait::async_trait]
    impl PrefixCommand for RestrictedCommand {
        async fn execute(
            &self,
            _message: &ChannelMessage,
            _args: Vec<&str>,
        ) -> PrefixCommandResult {
            self.executions.fetch_add(1, Ordering::SeqCst);
            Ok(Some("executed".to_string()))
        }

        fn description(&self) -> &str {
            "Restricted command"
        }

        fn restrictions(&self) -> CommandRestrictions {
            CommandRestrictions::builder().allow_role("staff")
        }
    }

    #[tokio::test]
    async fn restricted_commands_do_not_execute_when_access_fails() {
        let executions = Arc::new(AtomicUsize::new(0));
        let listener = PrefixListener::new("!");
        listener
            .register_command(
                "secure",
                Box::new(RestrictedCommand {
                    executions: executions.clone(),
                }),
            )
            .await;
        let message = guild_message("!secure", &[]);

        let result = listener.handle_message(&message).await.unwrap();

        assert_eq!(
            result.as_deref(),
            Some("This command requires an allowed role.")
        );
        assert_eq!(executions.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn restricted_commands_execute_when_access_succeeds() {
        let executions = Arc::new(AtomicUsize::new(0));
        let listener = PrefixListener::new("!");
        listener
            .register_command(
                "secure-allowed",
                Box::new(RestrictedCommand {
                    executions: executions.clone(),
                }),
            )
            .await;
        let message = guild_message("!secure-allowed", &["staff"]);

        let result = listener.handle_message(&message).await.unwrap();

        assert_eq!(result.as_deref(), Some("executed"));
        assert_eq!(executions.load(Ordering::SeqCst), 1);
    }
}
