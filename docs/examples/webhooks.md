# Webhooks Example

The runnable project in `examples/webhooks/` demonstrates creating a temporary webhook, executing it with `wait=true`, deleting the returned message, and removing the webhook afterward.

Set `DISCORD_TOKEN` and `DISCORD_CHANNEL_ID` in the example package's `.env`, then run:

```bash
cargo run --manifest-path examples/webhooks/Cargo.toml
```

The token returned by Discord is treated as a credential and is never printed or persisted by the example.

Key APIs:

- `CreateWebhookRequest`
- `ExecuteWebhookRequest`
- `Client::create_webhook`
- `Client::execute_webhook`
- `Client::delete_webhook_execute_message`
- `Client::delete_webhook`
