# Threads Example

The runnable project in `examples/threads/` demonstrates creating a thread from a message, joining the thread, sending a threaded reply, and cleaning up both resources.

Set `DISCORD_TOKEN` and `DISCORD_CHANNEL_ID` in the example package's `.env`, then run:

```bash
cargo run --manifest-path examples/threads/Cargo.toml
```

The example uses:

- `CreateThreadFromMessageRequest`
- `Client::create_thread_from_message`
- `Client::join_thread`
- `Client::send_text_message`
- `Client::delete_thread`

The documentation source is `examples/threads/src/main.rs`.
