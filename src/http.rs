use std::{path::PathBuf, time::Duration};

use reqwest::{multipart, Client, Method, StatusCode};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use urlencoding::encode;

use crate::{
    embeds::Embed,
    http_rate_limit::RateLimiter,
    message::MessageReference,
    models::advanced_messaging::{BulkDeleteMessagesRequest, MessageHistoryQuery},
    models::guild::{Channel, CreateChannelRequest, Guild, Member, Role},
    models::thread::{
        CreateThreadFromMessageRequest, CreateThreadRequest, ModifyThreadRequest, ThreadChannel,
        ThreadListResponse,
    },
    models::webhook::{CreateWebhookRequest, ExecuteWebhookRequest, ModifyWebhookRequest, Webhook},
    response::UserResponse,
};

type HttpResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Convert Unicode or Discord custom emoji notation into Discord's route format.
fn reaction_emoji_path(emoji: &str) -> String {
    let normalized = if let Some(custom) = emoji
        .strip_prefix("<:")
        .and_then(|value| value.strip_suffix('>'))
        .or_else(|| {
            emoji
                .strip_prefix("<a:")
                .and_then(|value| value.strip_suffix('>'))
        }) {
        custom
    } else {
        emoji
    };
    encode(normalized).into_owned()
}

fn safe_endpoint_for_logs(endpoint: &str) -> String {
    let (path, query) = endpoint
        .split_once('?')
        .map(|(path, query)| (path, format!("?{query}")))
        .unwrap_or((endpoint, String::new()));
    let segments = path.split('/').collect::<Vec<_>>();
    if segments.first() == Some(&"webhooks") && segments.len() >= 3 {
        return format!("webhooks/{}/<token>{}", segments[1], query);
    }
    if segments.first() == Some(&"interactions") && segments.len() >= 4 {
        return format!(
            "interactions/{}/<token>/{}",
            segments[1],
            segments[3..].join("/")
        );
    }
    endpoint.to_string()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GatewayResponse {
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MessageResponse {
    pub id: String,
    pub channel_id: String,
    pub content: String,
    pub timestamp: String,
    pub author: serde_json::Value,
}

/// A local file that should be uploaded with a Discord message.
#[derive(Debug, Clone)]
pub struct FileAttachment {
    pub path: PathBuf,
    pub filename: Option<String>,
    pub description: Option<String>,
}

impl FileAttachment {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            filename: None,
            description: None,
        }
    }

    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentMetadata {
    pub id: usize,
    pub filename: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagePayload {
    pub content: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentMetadata>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowedMentions {
    pub parse: Option<Vec<String>>,
    pub roles: Option<Vec<String>>,
    pub users: Option<Vec<String>>,
    pub replied_user: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct EditMessageRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
}

#[derive(Debug, Clone)]
pub struct HTTPClient {
    client: Client,
    token: String,
    rate_limiter: RateLimiter,
}

impl Default for HTTPClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HTTPClient {
    const USER_AGENT: &'static str = "rustycord dev";
    const API_URL: &'static str = "https://discord.com/api";
    const MAX_RATE_LIMIT_RETRIES: usize = 5;

    pub fn new() -> Self {
        Self {
            client: Client::new(),
            token: String::new(),
            rate_limiter: RateLimiter::default(),
        }
    }

    fn builder(&self, method: Method, endpoint: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, format!("{}/{}", Self::API_URL, endpoint))
            .header("Authorization", format!("Bot {}", self.token))
            .header("User-Agent", Self::USER_AGENT)
    }

    fn unauthenticated_builder(&self, method: Method, endpoint: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, format!("{}/{}", Self::API_URL, endpoint))
    }

    async fn send_request<T>(
        &self,
        endpoint: &str,
        build: impl Fn() -> reqwest::RequestBuilder,
    ) -> HttpResult<T>
    where
        T: DeserializeOwned,
    {
        let safe_endpoint = safe_endpoint_for_logs(endpoint);
        for attempt in 0..=Self::MAX_RATE_LIMIT_RETRIES {
            if let Some(wait) = self.rate_limiter.should_wait_before_send(&safe_endpoint) {
                log::warn!(
                    "⏸️ Pre-emptively waiting {:.3}s for Discord bucket: {}",
                    wait.as_secs_f64(),
                    RateLimiter::bucket_key(&safe_endpoint)
                );
                tokio::time::sleep(wait).await;
            }

            let response = build().send().await?;
            let status = response.status();
            let headers = response.headers().clone();
            self.rate_limiter
                .update_from_headers(&safe_endpoint, &headers);
            let body = response.bytes().await.unwrap_or_default();

            if status == StatusCode::TOO_MANY_REQUESTS {
                let body_text = String::from_utf8_lossy(&body).to_string();
                let retry_after = RateLimiter::retry_delay(&headers, Some(&body));
                self.rate_limiter.record_retry(&safe_endpoint, retry_after);

                if attempt == Self::MAX_RATE_LIMIT_RETRIES {
                    return Err(crate::http_rate_limit::RateLimitError {
                        bucket: RateLimiter::bucket_key(&safe_endpoint),
                        status,
                        retry_after,
                        body: Some(body_text),
                    }
                    .into());
                }

                let wait = retry_after
                    .unwrap_or_else(|| Duration::from_millis(250 * (attempt as u64 + 1)));
                log::warn!(
                    "⏳ Discord returned 429 for {}; retrying in {:.3}s (attempt {}/{})",
                    safe_endpoint,
                    wait.as_secs_f64(),
                    attempt + 1,
                    Self::MAX_RATE_LIMIT_RETRIES
                );
                tokio::time::sleep(wait + Duration::from_millis(25)).await;
                continue;
            }

            if !status.is_success() {
                let error = String::from_utf8_lossy(&body).to_string();
                log::error!("❌ HTTP {} {} failed: {}", status, safe_endpoint, error);
                return Err(format!(
                    "Discord API request failed ({} {}): {}",
                    status, safe_endpoint, error
                )
                .into());
            }

            if body.is_empty() {
                return Ok(serde_json::from_value(serde_json::Value::Null)?);
            }
            return Ok(serde_json::from_slice(&body)?);
        }

        Err("Discord rate-limit retry loop exhausted".into())
    }

    async fn get_json<T: DeserializeOwned>(&self, endpoint: &str) -> HttpResult<T> {
        self.send_request(endpoint, || self.builder(Method::GET, endpoint))
            .await
    }

    async fn post_json<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        payload: &impl Serialize,
    ) -> HttpResult<T> {
        self.send_request(endpoint, || {
            self.builder(Method::POST, endpoint).json(payload)
        })
        .await
    }

    async fn put_json<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        payload: &impl Serialize,
    ) -> HttpResult<T> {
        self.send_request(endpoint, || {
            self.builder(Method::PUT, endpoint).json(payload)
        })
        .await
    }

    async fn patch_json<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        payload: &impl Serialize,
    ) -> HttpResult<T> {
        self.send_request(endpoint, || {
            self.builder(Method::PATCH, endpoint).json(payload)
        })
        .await
    }

    async fn delete_empty(&self, endpoint: &str) -> HttpResult<()> {
        self.send_request(endpoint, || self.builder(Method::DELETE, endpoint))
            .await
    }

    pub async fn login(&mut self, token: String) -> UserResponse {
        log::info!("🔑 Attempting to login with provided token");
        let _ = std::mem::replace(&mut self.token, token);
        let endpoint = "users/@me";
        let result: HttpResult<UserResponse> = self
            .send_request(endpoint, || self.builder(Method::GET, endpoint))
            .await;

        match result {
            Ok(user) => {
                log::info!("✅ Successfully authenticated as: {}", user.username);
                user
            }
            Err(err) => {
                log::error!("❌ Authentication failed - Invalid token: {}", err);
                panic!("🔴 Invalid token")
            }
        }
    }

    pub async fn get_current_application(&self) -> HttpResult<crate::application::Application> {
        self.get_json("applications/@me").await
    }

    pub async fn get_gateway(&self) -> String {
        log::debug!("🚪 Fetching gateway URL");
        let endpoint = "gateway/bot";
        let result: HttpResult<GatewayResponse> = self
            .send_request(endpoint, || self.builder(Method::GET, endpoint))
            .await;

        match result {
            Ok(gateway) => gateway.url,
            Err(err) => {
                log::error!("❌ Failed to get gateway URL: {}", err);
                panic!("🔴 Invalid token or Discord API is unavailable")
            }
        }
    }

    fn message_payload(
        content: Option<String>,
        embeds: Option<Vec<Embed>>,
        message_reference: Option<MessageReference>,
        attachments: Option<Vec<AttachmentMetadata>>,
    ) -> MessagePayload {
        MessagePayload {
            content,
            embeds,
            tts: Some(false),
            nonce: None,
            allowed_mentions: None,
            message_reference,
            attachments,
        }
    }

    pub async fn send_message(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
    ) -> HttpResult<MessageResponse> {
        self.send_message_with_reference(channel_id, content, embeds, None)
            .await
    }

    pub async fn send_message_with_reference(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
        message_reference: Option<MessageReference>,
    ) -> HttpResult<MessageResponse> {
        let endpoint = format!("channels/{}/messages", channel_id);
        let payload =
            Self::message_payload(Some(content.to_string()), embeds, message_reference, None);
        self.post_json(&endpoint, &payload).await
    }

    pub async fn reply_message(
        &self,
        channel_id: &str,
        message_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
    ) -> HttpResult<MessageResponse> {
        self.send_message_with_reference(
            channel_id,
            content,
            embeds,
            Some(MessageReference::reply(channel_id, message_id)),
        )
        .await
    }

    pub async fn edit_message(
        &self,
        channel_id: &str,
        message_id: &str,
        content: Option<String>,
        embeds: Option<Vec<Embed>>,
    ) -> HttpResult<MessageResponse> {
        let endpoint = format!("channels/{}/messages/{}", channel_id, message_id);
        let payload = EditMessageRequest { content, embeds };
        self.patch_json(&endpoint, &payload).await
    }

    pub async fn delete_message(&self, channel_id: &str, message_id: &str) -> HttpResult<()> {
        let endpoint = format!("channels/{}/messages/{}", channel_id, message_id);
        self.delete_empty(&endpoint).await
    }

    /// Retrieve message history using `before`, `after`, or `around` pagination.
    pub async fn get_channel_messages(
        &self,
        channel_id: &str,
        query: &MessageHistoryQuery,
    ) -> HttpResult<Vec<MessageResponse>> {
        query.validate()?;
        let endpoint = format!("channels/{}/messages", channel_id);
        self.send_request(&endpoint, || {
            let builder = self.builder(Method::GET, &endpoint);
            let builder = if let Some(limit) = query.limit {
                builder.query(&[("limit", limit)])
            } else {
                builder
            };
            let builder = if let Some(around) = &query.around {
                builder.query(&[("around", around)])
            } else {
                builder
            };
            let builder = if let Some(before) = &query.before {
                builder.query(&[("before", before)])
            } else {
                builder
            };
            if let Some(after) = &query.after {
                builder.query(&[("after", after)])
            } else {
                builder
            }
        })
        .await
    }

    /// Bulk delete up to 100 messages with duplicate/amount validation.
    pub async fn bulk_delete_messages(
        &self,
        channel_id: &str,
        request: &BulkDeleteMessagesRequest,
    ) -> HttpResult<()> {
        request.validate()?;
        self.post_json(
            &format!("channels/{}/messages/bulk-delete", channel_id),
            request,
        )
        .await
    }

    /// Create a reply thread anchored to an existing message.
    pub async fn create_thread_from_message(
        &self,
        channel_id: &str,
        message_id: &str,
        request: &CreateThreadFromMessageRequest,
    ) -> HttpResult<ThreadChannel> {
        request.validate()?;
        self.post_json(
            &format!("channels/{}/messages/{}/threads", channel_id, message_id),
            request,
        )
        .await
    }

    /// Create an unanchored channel thread.
    pub async fn create_thread(
        &self,
        channel_id: &str,
        request: &CreateThreadRequest,
    ) -> HttpResult<ThreadChannel> {
        request.validate()?;
        self.post_json(&format!("channels/{}/threads", channel_id), request)
            .await
    }

    pub async fn get_thread(&self, thread_id: &str) -> HttpResult<ThreadChannel> {
        self.get_json(&format!("channels/{}", thread_id)).await
    }

    pub async fn modify_thread(
        &self,
        thread_id: &str,
        request: &ModifyThreadRequest,
    ) -> HttpResult<ThreadChannel> {
        request.validate()?;
        self.patch_json(&format!("channels/{}", thread_id), request)
            .await
    }

    pub async fn delete_thread(&self, thread_id: &str) -> HttpResult<ThreadChannel> {
        self.send_request(&format!("channels/{}", thread_id), || {
            self.builder(Method::DELETE, &format!("channels/{}", thread_id))
        })
        .await
    }

    pub async fn join_thread(&self, thread_id: &str) -> HttpResult<()> {
        self.send_request(
            &format!("channels/{}/thread-members/@me", thread_id),
            || {
                self.builder(
                    Method::PUT,
                    &format!("channels/{}/thread-members/@me", thread_id),
                )
            },
        )
        .await
    }

    pub async fn leave_thread(&self, thread_id: &str) -> HttpResult<()> {
        self.delete_empty(&format!("channels/{}/thread-members/@me", thread_id))
            .await
    }

    pub async fn list_active_threads(&self, guild_id: &str) -> HttpResult<ThreadListResponse> {
        self.get_json(&format!("guilds/{}/threads/active", guild_id))
            .await
    }

    pub async fn list_public_archived_threads(
        &self,
        channel_id: &str,
    ) -> HttpResult<ThreadListResponse> {
        self.get_json(&format!("channels/{}/threads/archived/public", channel_id))
            .await
    }

    pub async fn list_private_archived_threads(
        &self,
        channel_id: &str,
    ) -> HttpResult<ThreadListResponse> {
        self.get_json(&format!(
            "channels/{}/users/@me/threads/archived/private",
            channel_id
        ))
        .await
    }

    pub async fn create_webhook(
        &self,
        channel_id: &str,
        request: &CreateWebhookRequest,
    ) -> HttpResult<Webhook> {
        request.validate()?;
        self.post_json(&format!("channels/{}/webhooks", channel_id), request)
            .await
    }

    pub async fn get_channel_webhooks(&self, channel_id: &str) -> HttpResult<Vec<Webhook>> {
        self.get_json(&format!("channels/{}/webhooks", channel_id))
            .await
    }

    pub async fn get_guild_webhooks(&self, guild_id: &str) -> HttpResult<Vec<Webhook>> {
        self.get_json(&format!("guilds/{}/webhooks", guild_id))
            .await
    }

    pub async fn get_webhook(&self, webhook_id: &str) -> HttpResult<Webhook> {
        self.get_json(&format!("webhooks/{}", webhook_id)).await
    }

    pub async fn get_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
    ) -> HttpResult<Webhook> {
        let endpoint = format!("webhooks/{}/{}", webhook_id, webhook_token);
        self.send_request(&endpoint, || {
            self.unauthenticated_builder(Method::GET, &endpoint)
        })
        .await
    }

    pub async fn modify_webhook(
        &self,
        webhook_id: &str,
        request: &ModifyWebhookRequest,
    ) -> HttpResult<Webhook> {
        self.patch_json(&format!("webhooks/{}", webhook_id), request)
            .await
    }

    pub async fn modify_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        request: &ModifyWebhookRequest,
    ) -> HttpResult<Webhook> {
        let endpoint = format!("webhooks/{}/{}", webhook_id, webhook_token);
        self.send_request(&endpoint, || {
            self.unauthenticated_builder(Method::PATCH, &endpoint)
                .json(request)
        })
        .await
    }

    pub async fn delete_webhook(&self, webhook_id: &str) -> HttpResult<()> {
        self.delete_empty(&format!("webhooks/{}", webhook_id)).await
    }

    pub async fn delete_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
    ) -> HttpResult<()> {
        let endpoint = format!("webhooks/{}/{}", webhook_id, webhook_token);
        self.send_request(&endpoint, || {
            self.unauthenticated_builder(Method::DELETE, &endpoint)
        })
        .await
    }

    pub async fn execute_webhook(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        request: &ExecuteWebhookRequest,
        wait: Option<bool>,
        thread_id: Option<&str>,
    ) -> HttpResult<Option<MessageResponse>> {
        request.validate()?;
        let endpoint = format!("webhooks/{}/{}", webhook_id, webhook_token);
        self.send_request(&endpoint, || {
            let mut builder = self
                .unauthenticated_builder(Method::POST, &endpoint)
                .json(request);
            if let Some(wait) = wait {
                builder = builder.query(&[("wait", wait)]);
            }
            if let Some(thread_id) = thread_id {
                builder = builder.query(&[("thread_id", thread_id)]);
            }
            builder
        })
        .await
    }

    pub async fn delete_webhook_execute_message(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        message_id: &str,
    ) -> HttpResult<()> {
        let endpoint = format!(
            "webhooks/{}/{}/messages/{}",
            webhook_id, webhook_token, message_id
        );
        self.send_request(&endpoint, || {
            self.unauthenticated_builder(Method::DELETE, &endpoint)
        })
        .await
    }

    /// Send files using Discord's multipart message upload format.
    pub async fn send_message_with_attachments(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
        files: Vec<FileAttachment>,
        message_reference: Option<MessageReference>,
    ) -> HttpResult<MessageResponse> {
        const MAX_ATTACHMENT_BYTES: usize = 8 * 1024 * 1024;
        let endpoint = format!("channels/{}/messages", channel_id);
        let mut uploaded_files = Vec::with_capacity(files.len());
        let mut metadata = Vec::with_capacity(files.len());

        for (index, attachment) in files.into_iter().enumerate() {
            let path = attachment.path;
            let bytes = tokio::fs::read(&path).await.map_err(|err| {
                format!("Failed to read attachment '{}': {}", path.display(), err)
            })?;
            if bytes.len() > MAX_ATTACHMENT_BYTES {
                return Err(format!(
                    "Attachment '{}' exceeds Discord's 8 MiB bot upload limit",
                    path.display()
                )
                .into());
            }

            let filename = attachment.filename.unwrap_or_else(|| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| format!("file-{}", index + 1))
            });
            let mime = mime_guess::from_path(&filename).first_or_octet_stream();
            metadata.push(AttachmentMetadata {
                id: index,
                filename: filename.clone(),
                description: attachment.description,
            });
            uploaded_files.push((index, filename, mime.to_string(), bytes));
        }

        let payload = Self::message_payload(
            Some(content.to_string()),
            embeds,
            message_reference,
            Some(metadata),
        );
        let payload_json = serde_json::to_string(&payload)?;

        let result: HttpResult<MessageResponse> = self
            .send_request(&endpoint, || {
                let mut form = multipart::Form::new().text("payload_json", payload_json.clone());
                for (index, filename, mime, bytes) in uploaded_files.iter() {
                    let part = multipart::Part::bytes(bytes.clone())
                        .file_name(filename.clone())
                        .mime_str(mime)
                        .expect("attachment MIME types must be valid headers");
                    form = form.part(format!("files[{}]", index), part);
                }
                self.builder(Method::POST, &endpoint).multipart(form)
            })
            .await;
        result
    }

    pub async fn send_file_message(
        &self,
        channel_id: &str,
        content: &str,
        files: Vec<FileAttachment>,
    ) -> HttpResult<MessageResponse> {
        self.send_message_with_attachments(channel_id, content, None, files, None)
            .await
    }

    pub async fn send_embed_file_message(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Vec<Embed>,
        files: Vec<FileAttachment>,
    ) -> HttpResult<MessageResponse> {
        self.send_message_with_attachments(channel_id, content, Some(embeds), files, None)
            .await
    }

    /// Add the current bot user's reaction to a message.
    pub async fn add_reaction(
        &self,
        channel_id: &str,
        message_id: &str,
        emoji: &str,
    ) -> HttpResult<()> {
        let endpoint = format!(
            "channels/{}/messages/{}/reactions/{}/@me",
            channel_id,
            message_id,
            reaction_emoji_path(emoji)
        );
        self.send_request(&endpoint, || self.builder(Method::PUT, &endpoint))
            .await
    }

    /// Remove the current bot user's reaction from a message.
    pub async fn remove_reaction(
        &self,
        channel_id: &str,
        message_id: &str,
        emoji: &str,
    ) -> HttpResult<()> {
        let endpoint = format!(
            "channels/{}/messages/{}/reactions/{}/@me",
            channel_id,
            message_id,
            reaction_emoji_path(emoji)
        );
        self.delete_empty(&endpoint).await
    }

    pub async fn get_guild(&self, guild_id: &str) -> HttpResult<Guild> {
        self.get_json(&format!("guilds/{}", guild_id)).await
    }

    pub async fn get_guild_channels(&self, guild_id: &str) -> HttpResult<Vec<Channel>> {
        self.get_json(&format!("guilds/{}/channels", guild_id))
            .await
    }

    pub async fn create_channel(
        &self,
        guild_id: &str,
        request: &CreateChannelRequest,
    ) -> HttpResult<Channel> {
        self.post_json(&format!("guilds/{}/channels", guild_id), request)
            .await
    }

    pub async fn modify_channel(
        &self,
        channel_id: &str,
        request: &serde_json::Value,
    ) -> HttpResult<Channel> {
        self.patch_json(&format!("channels/{}", channel_id), request)
            .await
    }

    pub async fn delete_channel(&self, channel_id: &str) -> HttpResult<Channel> {
        self.send_request(&format!("channels/{}", channel_id), || {
            self.builder(Method::DELETE, &format!("channels/{}", channel_id))
        })
        .await
    }

    pub async fn create_role(
        &self,
        guild_id: &str,
        request: &serde_json::Value,
    ) -> HttpResult<Role> {
        self.post_json(&format!("guilds/{}/roles", guild_id), request)
            .await
    }

    pub async fn modify_role(
        &self,
        guild_id: &str,
        role_id: &str,
        request: &serde_json::Value,
    ) -> HttpResult<Role> {
        self.patch_json(&format!("guilds/{}/roles/{}", guild_id, role_id), request)
            .await
    }

    pub async fn delete_role(&self, guild_id: &str, role_id: &str) -> HttpResult<()> {
        self.delete_empty(&format!("guilds/{}/roles/{}", guild_id, role_id))
            .await
    }

    pub async fn get_guild_member(&self, guild_id: &str, user_id: &str) -> HttpResult<Member> {
        self.get_json(&format!("guilds/{}/members/{}", guild_id, user_id))
            .await
    }

    pub async fn kick_member(&self, guild_id: &str, user_id: &str) -> HttpResult<()> {
        self.delete_empty(&format!("guilds/{}/members/{}", guild_id, user_id))
            .await
    }

    pub async fn ban_member(
        &self,
        guild_id: &str,
        user_id: &str,
        delete_message_days: Option<u8>,
    ) -> HttpResult<()> {
        let endpoint = format!("guilds/{}/bans/{}", guild_id, user_id);
        self.send_request(&endpoint, || {
            let builder = self.builder(Method::PUT, &endpoint).json(&json!({}));
            if let Some(days) = delete_message_days {
                builder.query(&[("delete_message_days", days)])
            } else {
                builder
            }
        })
        .await
    }

    pub async fn unban_member(&self, guild_id: &str, user_id: &str) -> HttpResult<()> {
        self.delete_empty(&format!("guilds/{}/bans/{}", guild_id, user_id))
            .await
    }

    /// Set `communication_disabled_until` to apply or clear a member timeout.
    pub async fn timeout_member(
        &self,
        guild_id: &str,
        user_id: &str,
        communication_disabled_until: Option<String>,
    ) -> HttpResult<Member> {
        let endpoint = format!("guilds/{}/members/{}", guild_id, user_id);
        let payload = json!({
            "communication_disabled_until": communication_disabled_until
        });
        self.patch_json(&endpoint, &payload).await
    }

    pub async fn add_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> HttpResult<()> {
        let endpoint = format!("guilds/{}/members/{}/roles/{}", guild_id, user_id, role_id);
        self.send_request(&endpoint, || self.builder(Method::PUT, &endpoint))
            .await
    }

    pub async fn remove_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> HttpResult<()> {
        self.delete_empty(&format!(
            "guilds/{}/members/{}/roles/{}",
            guild_id, user_id, role_id
        ))
        .await
    }

    pub async fn create_global_application_command(
        &self,
        application_id: &str,
        command: &serde_json::Value,
    ) -> HttpResult<serde_json::Value> {
        self.post_json(
            &format!("applications/{}/commands", application_id),
            command,
        )
        .await
    }

    pub async fn create_guild_application_command(
        &self,
        application_id: &str,
        guild_id: &str,
        command: &serde_json::Value,
    ) -> HttpResult<serde_json::Value> {
        self.post_json(
            &format!(
                "applications/{}/guilds/{}/commands",
                application_id, guild_id
            ),
            command,
        )
        .await
    }

    pub async fn overwrite_global_application_commands(
        &self,
        application_id: &str,
        commands: &serde_json::Value,
    ) -> HttpResult<serde_json::Value> {
        self.put_json(
            &format!("applications/{}/commands", application_id),
            commands,
        )
        .await
    }

    pub async fn overwrite_guild_application_commands(
        &self,
        application_id: &str,
        guild_id: &str,
        commands: &serde_json::Value,
    ) -> HttpResult<serde_json::Value> {
        self.put_json(
            &format!(
                "applications/{}/guilds/{}/commands",
                application_id, guild_id
            ),
            commands,
        )
        .await
    }

    pub async fn delete_global_application_command(
        &self,
        application_id: &str,
        command_id: &str,
    ) -> HttpResult<()> {
        self.delete_empty(&format!(
            "applications/{}/commands/{}",
            application_id, command_id
        ))
        .await
    }

    pub async fn delete_guild_application_command(
        &self,
        application_id: &str,
        guild_id: &str,
        command_id: &str,
    ) -> HttpResult<()> {
        self.delete_empty(&format!(
            "applications/{}/guilds/{}/commands/{}",
            application_id, guild_id, command_id
        ))
        .await
    }

    pub async fn create_interaction_response(
        &self,
        interaction_id: &str,
        interaction_token: &str,
        response: &serde_json::Value,
    ) -> HttpResult<()> {
        self.post_json(
            &format!(
                "interactions/{}/{}/callback",
                interaction_id, interaction_token
            ),
            response,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::{reaction_emoji_path, safe_endpoint_for_logs, EditMessageRequest, FileAttachment};
    use crate::message::MessageReference;

    #[test]
    fn edit_message_payload_serializes_requested_fields() {
        let payload = EditMessageRequest {
            content: Some("updated".to_string()),
            embeds: None,
        };
        let value = serde_json::to_value(payload).unwrap();
        assert_eq!(value["content"], "updated");
        assert!(value.get("embeds").is_none());
    }

    #[test]
    fn reaction_route_encodes_unicode_emoji() {
        assert_eq!(reaction_emoji_path("👍"), "%F0%9F%91%8D");
    }

    #[test]
    fn reaction_route_normalizes_static_and_animated_custom_emoji() {
        assert_eq!(
            reaction_emoji_path("<:party_parrot:12345>"),
            "party_parrot%3A12345"
        );
        assert_eq!(reaction_emoji_path("<a:wave:67890>"), "wave%3A67890");
    }

    #[test]
    fn file_attachment_builder_keeps_filename_and_description() {
        let attachment = FileAttachment::new("fixtures/report.txt")
            .filename("monthly-report.txt")
            .description("Monthly report");
        assert_eq!(attachment.filename.as_deref(), Some("monthly-report.txt"));
        assert_eq!(attachment.description.as_deref(), Some("Monthly report"));
    }

    #[test]
    fn webhook_endpoints_redact_tokens_from_logging_and_rate_limit_context() {
        assert_eq!(
            safe_endpoint_for_logs("webhooks/123/secret-token/messages/555?wait=true"),
            "webhooks/123/<token>?wait=true"
        );
        assert_eq!(
            safe_endpoint_for_logs("interactions/123/secret-token/callback"),
            "interactions/123/<token>/callback"
        );
    }

    #[test]
    fn message_reference_serializes_reply_fields() {
        let reference = MessageReference::reply("channel-1", "message-2");
        let json = serde_json::to_value(reference).unwrap();
        assert_eq!(json["message_id"], "message-2");
        assert_eq!(json["channel_id"], "channel-1");
        assert_eq!(json["fail_if_not_exists"], false);
    }
}
