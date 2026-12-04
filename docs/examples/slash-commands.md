# Slash Commands Example

This example shows how RustyCord registers application commands, handles typed options, applies permissions, and responds to interactions over the Discord gateway.

The project lives at `examples/slash_commands/`.

## What it demonstrates

- Registering `/greet` and `/deploy-status`
- Using a required string option
- Handling interactions with `SlashCommand`
- Enforcing guild-only and Administrator permission restrictions
- Registering commands to `DISCORD_GUILD_ID` for fast iteration, or globally when no guild ID is provided

## Configuration

Create an `.env` beside the example package:

```text
DISCORD_TOKEN=your-bot-token
DISCORD_GUILD_ID=your-test-guild-id
```

Use `applications.commands` and `bot` in the OAuth2 scope. Then run:

```bash
cargo run --manifest-path examples/slash_commands/Cargo.toml
```

## Try commands

- `/greet name:RustyCord`
- `/deploy-status`

`/deploy-status` is designed to show the slash-command restriction flow. It requires the Administrator permission bit; users without it receive an ephemeral denied response.

## Scope notes

Guild commands become available quickly and are best for testing. Global registration can take longer to propagate. The example automatically uses guild registration when `DISCORD_GUILD_ID` is set.
