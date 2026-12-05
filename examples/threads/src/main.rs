use rustycord::prelude::{Client, CreateThreadFromMessageRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN")?;
    let channel_id = std::env::var("DISCORD_CHANNEL_ID")?;

    let mut client = Client::new();
    let bot_user = client.login(token).await;
    println!("Logged in as {}", bot_user.username);

    let starter = client
        .send_text_message(&channel_id, "Thread starter from RustyCord")
        .await?;
    let thread = client
        .create_thread_from_message(
            &channel_id,
            &starter.id,
            &CreateThreadFromMessageRequest::new("RustyCord discussion")?,
        )
        .await?;

    client.join_thread(&thread.id).await?;
    client
        .send_text_message(&thread.id, "This message was sent inside the new thread")
        .await?;
    client.delete_thread(&thread.id).await?;
    client.delete_message(&channel_id, &starter.id).await?;

    Ok(())
}
