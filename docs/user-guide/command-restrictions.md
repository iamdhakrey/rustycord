# Command Permissions and Restrictions

RustyCord provides `CommandRestrictions`, a shared policy model for prefix commands and slash commands. Restrictions are checked **before** command logic runs. A denied prefix command returns an explanatory message, and a denied slash command returns an ephemeral interaction response.

## Build a policy

Use builder methods to compose a policy:

```rust,no_run
use rustycord::utils::restrictions::CommandRestrictions;

let policy = CommandRestrictions::builder()
    .guild_only()
    .allow_role("moderator-role-id")
    .allow_channel("bot-commands-channel-id")
    .block_user("blocked-user-id")
    .require_permissions(0x8); // Administrator
```

## Supported restrictions

- Allowed and blocked users
- Allowed and blocked roles
- Allowed and blocked channels
- Required Discord permission bits
- Guild-only commands

The check is intentionally **fail closed**: if a command asks for role, channel, guild, or permission data that Discord did not provide, the command does not run. Sending messages with full member data requires gateway intents; slash interactions include the member payload and permissions directly.

## Prefix command example

Implement the `restrictions` method on `PrefixCommand`:

```rust,no_run
use async_trait::async_trait;
use rustycord::{
    message::ChannelMessage,
    prefix::{PrefixCommand, PrefixCommandResult},
    utils::restrictions::CommandRestrictions,
};

struct AdminOnly;

#[async_trait]
impl PrefixCommand for AdminOnly {
    async fn execute(
        &self,
        _message: &ChannelMessage,
        _args: Vec<&str>,
    ) -> PrefixCommandResult {
        Ok(Some("Admin command executed".to_string()))
    }

    fn description(&self) -> &str {
        "Demonstrate command restrictions"
    }

    fn restrictions(&self) -> CommandRestrictions {
        CommandRestrictions::builder()
            .guild_only()
            .allow_role("moderator-role-id")
    }
}
```

A denied invocation is returned as a normal command response, so the usual response-sending path can display the reason without logging it as an execution error.

## Slash command example

Slash commands use the same model:

```rust,no_run
use async_trait::async_trait;
use rustycord::{
    client::Client,
    interactions::{Interaction, SlashCommand, SlashCommandResult},
    utils::restrictions::CommandRestrictions,
};

struct DeployStatus;

#[async_trait]
impl SlashCommand for DeployStatus {
    fn name(&self) -> &str {
        "deploy-status"
    }

    fn description(&self) -> &str {
        "Restricted deployment status"
    }

    fn restrictions(&self) -> CommandRestrictions {
        CommandRestrictions::builder()
            .guild_only()
            .require_permissions(0x8)
    }

    async fn execute(
        &self,
        _interaction: &Interaction,
        _client: &Client,
    ) -> SlashCommandResult {
        Ok(Some("Deployment is healthy".to_string()))
    }
}
```

The registry does not execute the command and sends an ephemeral response when restrictions fail.
