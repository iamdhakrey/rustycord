use rustycord::prelude::{Client, CreateWebhookRequest, ExecuteWebhookRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN")?;
    let channel_id = std::env::var("DISCORD_CHANNEL_ID")?;

    let mut client = Client::new();
    let bot_user = client.login(token).await;
    println!("Logged in as {}", bot_user.username);

    let webhook = client
        .create_webhook(
            &channel_id,
            &CreateWebhookRequest::new("RustyCord example")?,
        )
        .await?;
    let webhook_token = webhook
        .token
        .as_deref()
        .ok_or("Discord did not return a webhook token")?;

    let request = ExecuteWebhookRequest::default()
        .content("Hello from a managed RustyCord webhook")
        .username("RustyCord");
    let sent = client
        .execute_webhook(&webhook.id, webhook_token, &request, Some(true), None)
        .await?;

    if let Some(message) = sent {
        client
            .delete_webhook_execute_message(&webhook.id, webhook_token, &message.id)
            .await?;
    }
    client.delete_webhook(&webhook.id).await?;

    Ok(())
}
