# Message Administration Example

The runnable project in `examples/message_administration/` demonstrates validated channel history retrieval and bulk deletion.

Set `DISCORD_TOKEN` and `DISCORD_CHANNEL_ID` in the example package's `.env`, then run:

```bash
cargo run --manifest-path examples/message_administration/Cargo.toml
```

The example sends two disposable messages, retrieves history with `MessageHistoryQuery`, and calls `Client::bulk_delete_messages` with a validated `BulkDeleteMessagesRequest`.

The client enforces two to one hundred unique non-empty IDs. Discord's server-side 14-day age restriction still applies.
