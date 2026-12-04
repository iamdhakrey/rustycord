use rustycord::client::Client;
use rustycord::http::FileAttachment;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

fn live_test_config() -> Option<(String, String, String)> {
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").ok()?;
    let guild_id = std::env::var("RUSTYCORD_TEST_GUILD_ID").ok()?;
    let channel_id = std::env::var("RUSTYCORD_TEST_CHANNEL_ID").ok()?;
    if token.trim().is_empty() || guild_id.trim().is_empty() || channel_id.trim().is_empty() {
        return None;
    }
    Some((token, guild_id, channel_id))
}

#[tokio::test]
async fn discord_test_guild_message_reaction_attachment_and_slash_command() {
    let Some((token, guild_id, channel_id)) = live_test_config() else {
        eprintln!("Skipping live Discord verification: test credentials are not configured");
        return;
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let attachment_path =
        std::path::PathBuf::from("target").join(format!("rustycord-live-{unique}.txt"));
    std::fs::write(&attachment_path, "RustyCord live attachment verification\n").unwrap();

    let mut message_ids = Vec::<String>::new();
    let (client, result) = async {
        let mut client = Client::new();
        let outcome: Result<Option<String>, String> = async {
            let _bot_user = client.login(token).await;
            let application_id = client
                .application_id()
                .ok_or_else(|| "application metadata unavailable".to_string())?;

            let guild = client
                .get_guild(&guild_id)
                .await
                .map_err(|e| e.to_string())?;
            if guild.id != guild_id {
                return Err("guild ID mismatch".to_string());
            }
            let channels = client
                .get_guild_channels(&guild_id)
                .await
                .map_err(|e| e.to_string())?;
            if !channels.iter().any(|channel| channel.id == channel_id) {
                return Err(
                    "configured test channel is not part of the configured guild".to_string(),
                );
            }

            let message = client
                .send_text_message(
                    &channel_id,
                    &format!("RustyCord live verification {unique}"),
                )
                .await
                .map_err(|e| e.to_string())?;
            message_ids.push(message.id.clone());
            let edited = client
                .edit_message(
                    &channel_id,
                    &message.id,
                    Some(format!("Edited verification {unique}")),
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;
            if edited.content != format!("Edited verification {unique}") {
                return Err("edited message content did not match".to_string());
            }

            let reply = client
                .reply_to_message(
                    &channel_id,
                    &message.id,
                    &format!("Reply verification {unique}"),
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;
            message_ids.push(reply.id.clone());
            client
                .add_reaction(&channel_id, &message.id, "👍")
                .await
                .map_err(|e| e.to_string())?;
            client
                .remove_reaction(&channel_id, &message.id, "👍")
                .await
                .map_err(|e| e.to_string())?;

            let attachment = FileAttachment::new(&attachment_path)
                .filename(format!("rustycord-live-{unique}.txt"))
                .description("RustyCord live attachment verification");
            let uploaded = client
                .send_file_message(
                    &channel_id,
                    &format!("Attachment verification {unique}"),
                    vec![attachment],
                )
                .await
                .map_err(|e| e.to_string())?;
            message_ids.push(uploaded.id.clone());

            let command_name = format!("rclive{unique:x}")
                .chars()
                .take(28)
                .collect::<String>();
            let created_command_id = client
                .http
                .create_guild_application_command(
                    &application_id,
                    &guild_id,
                    &json!({
                        "name": command_name,
                        "description": format!("RustyCord live verification {unique}"),
                        "type": 1
                    }),
                )
                .await
                .map_err(|e| e.to_string())?
                .get("id")
                .and_then(|id| id.as_str())
                .map(str::to_owned)
                .ok_or_else(|| "created slash command lacked an id".to_string())?;
            if created_command_id.is_empty() {
                return Err("created slash command id was empty".to_string());
            }
            Ok(Some(created_command_id))
        }
        .await;
        (client, outcome)
    }
    .await;

    let mut cleanup_error = None::<String>;
    if let Ok(Some(created_command_id)) = &result {
        if let Some(application_id) = client.application_id() {
            if let Err(e) = client
                .http
                .delete_guild_application_command(&application_id, &guild_id, created_command_id)
                .await
            {
                cleanup_error = Some(format!("slash command cleanup failed: {e}"));
            }
        }
    }
    for message_id in message_ids.iter().rev() {
        if let Err(e) = client.delete_message(&channel_id, message_id).await {
            cleanup_error = Some(format!("message cleanup failed for {message_id}: {e}"));
        }
    }
    tokio::fs::remove_file(&attachment_path).await.ok();

    match result {
        Ok(Some(_)) => assert!(cleanup_error.is_none(), "{cleanup_error:?}"),
        Ok(None) => panic!("slash command cleanup did not report a command ID"),
        Err(e) => match cleanup_error {
            Some(cleanup) => panic!("live verification failed: {e}; cleanup issue: {cleanup}"),
            None => panic!("live verification failed: {e}"),
        },
    }
}
