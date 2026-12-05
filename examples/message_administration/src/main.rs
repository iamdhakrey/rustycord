use rustycord::prelude::{BulkDeleteMessagesRequest, Client, MessageHistoryQuery};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN")?;
    let channel_id = std::env::var("DISCORD_CHANNEL_ID")?;

    let mut client = Client::new();
    let bot_user = client.login(token).await;
    println!("Logged in as {}", bot_user.username);

    let mut disposable_ids = Vec::new();
    for index in 1..=2 {
        let message = client
            .send_text_message(&channel_id, &format!("Administration test {index}"))
            .await?;
        disposable_ids.push(message.id);
    }

    let history = client
        .get_channel_messages(&channel_id, &MessageHistoryQuery::new().limit(10)?)
        .await?;
    let fetched_count = history
        .iter()
        .filter(|message| disposable_ids.contains(&message.id))
        .count();
    println!("History returned {fetched_count} disposable test messages");

    let bulk_delete = BulkDeleteMessagesRequest::new(disposable_ids)?;
    client
        .bulk_delete_messages(&channel_id, &bulk_delete)
        .await?;

    Ok(())
}
