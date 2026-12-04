# External Integrations

RustyCord message and command handlers are ordinary Rust async code, so they can safely call databases and external HTTP services with any compatible client.

## External API pattern

```rust,no_run
#[async_trait]
impl MessageHandler for WeatherHandler {
    async fn on_message_create(
        &self,
        message: &ChannelMessage,
        client: &Client,
    ) -> MessageHandlerResult {
        if !message.content.starts_with("!weather") {
            return Ok(());
        }

        let location = message.content.trim_start_matches("!weather").trim();
        let report = match fetch_weather(location).await {
            Ok(report) => report,
            Err(error) => {
                log::error!("Weather API failed: {}", error);
                return Ok(());
            }
        };

        client.send_text_message(&message.channel_id, &report).await?;
        Ok(())
    }
}
```

## Database pattern

```rust,no_run
#[async_trait]
impl MessageHandler for CountHandler {
    async fn on_message_create(
        &self,
        message: &ChannelMessage,
        client: &Client,
    ) -> MessageHandlerResult {
        let count = database.increment_for_user(&message.author.id).await?;
        client
            .send_text_message(
                &message.channel_id,
                &format!("Your count is {}", count + 1),
            )
            .await?;
        Ok(())
    }
}
```

Keep integration clients in shared application state, log errors with enough context, and never include secrets or database credentials in handler responses.
