# Restricted Prefix Commands Example

This example shows how to protect a bot command with role and guild requirements using `CommandRestrictions`.

The project lives at `examples/restricted_prefix_commands/`.

## What it demonstrates

- Registering a prefixed command with `PrefixListener`
- Enforcing a required role with a guild-only policy
- Skipping bot messages
- Responding through the normal message handler

## Configuration

Create an `.env` beside the example package:

```text
DISCORD_TOKEN=your-bot-token
ADMIN_ROLE_ID=your-moderator-role-id
```

The token remains untracked because `.env` is ignored by Git. Enable the privileged message-content intent in the Discord Developer Portal, then run:

```bash
cargo run --manifest-path examples/restricted_prefix_commands/Cargo.toml
```

Invite the bot to a test guild and try:

```text
!restricted-ping
```

A member without the configured role receives the restriction message instead of running the command. A member outside a guild also cannot run it.

## Key API usage

The custom `RestrictedPing` command implements `PrefixCommand::restrictions`:

```rust,no_run
fn restrictions(&self) -> CommandRestrictions {
    CommandRestrictions::builder()
        .allow_role(std::env::var("ADMIN_ROLE_ID").unwrap())
        .guild_only()
}
```

The command's `execute` method runs only after the restriction policy succeeds.
