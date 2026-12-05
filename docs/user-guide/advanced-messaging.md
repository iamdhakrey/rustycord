# Advanced Messaging

RustyCord provides Discord's higher-level messaging operations for threaded discussions, moderation, analysis, and integrations.

## Threads

Create a public thread from a message:

```rust,no_run
use rustycord::prelude::CreateThreadFromMessageRequest;

let request = CreateThreadFromMessageRequest::new("Release discussion")?
    .auto_archive_duration(1440)?;
let thread = client
    .create_thread_from_message(&channel_id, &message_id, &request)
    .await?;
client.join_thread(&thread.id).await?;
client.send_text_message(&thread.id, "Thread reply").await?;
client.modify_thread(&thread.id, &rustycord::prelude::ModifyThreadRequest::default().archived(true)).await?;
```

`CreateThreadRequest::public`, `CreateThreadRequest::private`, `create_thread`, `get_thread`, `delete_thread`, `join_thread`, and thread-list helpers are also available.

## Message history

Retrieve messages with `before`, `after`, `around`, and a validated `1..=100` limit:

```rust,no_run
use rustycord::prelude::MessageHistoryQuery;

let query = MessageHistoryQuery::new().limit(50)?.before(&cursor);
let messages = client.get_channel_messages(&channel_id, &query).await?;
```

## Bulk message deletion

Delete two to one hundred message IDs:

```rust,no_run
use rustycord::prelude::BulkDeleteMessagesRequest;

let request = BulkDeleteMessagesRequest::new(message_ids)?;
client.bulk_delete_messages(&channel_id, &request).await?;
```

The client rejects invalid counts, duplicate IDs, and empty IDs before the request. Discord still requires messages to be fewer than 14 days old and returns a server-side error for older messages.

## Webhooks

Create and manage channel webhooks:

```rust,no_run
use rustycord::prelude::{CreateWebhookRequest, ExecuteWebhookRequest};

let webhook = client
    .create_webhook(&channel_id, &CreateWebhookRequest::new("Release notices")?)
    .await?;
if let Some(token) = webhook.token.as_deref() {
    let request = ExecuteWebhookRequest::default()
        .content("v0.3.1 is ready");
    let message = client
        .execute_webhook(&webhook.id, token, &request, Some(true), None)
        .await?;
    if let Some(message) = message {
        client.delete_webhook_execute_message(&webhook.id, token, &message.id).await?;
    }
}
client.delete_webhook(&webhook.id).await?;
```

Webhook tokens are credentials. Keep them in `.env` or a secrets manager, never commit them to Git, and prefer `wait: true` when you need the returned message ID for cleanup or follow-up edits.

## Runnable examples

- [Threads](../examples/threads.md)
- [Webhooks](../examples/webhooks.md)
- [Message administration](../examples/message-administration.md)
