// client.rs

use std::sync::Arc;
use tokio::{signal, sync::Mutex};

use crate::{
    application::Application,
    embeds::Embed,
    gateway::{gateway::PresenceUpdate, shard_manager::ShardManager},
    handlers::event_dispatcher::EventDispatcher,
    http::{FileAttachment, HTTPClient, MessageResponse},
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

#[derive(Clone)]
pub struct Client {
    pub token: Option<String>,
    pub http: HTTPClient,
    pub shard_manager: Option<Arc<Mutex<ShardManager>>>, // Add ShardManager
    pub user: Option<UserResponse>,
    pub application: Option<Application>,
    pub event_dispatcher: Arc<EventDispatcher>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Self {
        Client {
            token: None,
            http: HTTPClient::new(),
            shard_manager: None,
            user: None,
            application: None,
            event_dispatcher: Arc::new(EventDispatcher::new()),
        }
    }

    pub async fn login(&mut self, token: String) -> UserResponse {
        self.token = Some(token.clone());
        let res = self.http.login(token).await;
        match self.http.get_current_application().await {
            Ok(application) => self.application = Some(application),
            Err(error) => log::warn!(
                "Could not fetch the current application metadata: {}",
                error
            ),
        }
        self.user = Some(res.clone());
        res
    }

    pub async fn get_gateway(&self) -> String {
        self.http.get_gateway().await
    }

    /// Send a message to a channel
    pub async fn send_message(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http.send_message(channel_id, content, embeds).await
    }

    /// Send a simple text message to a channel
    pub async fn send_text_message(
        &self,
        channel_id: &str,
        content: &str,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.send_message(channel_id, content, None).await
    }

    /// Send a message with embeds to a channel
    pub async fn send_embed_message(
        &self,
        channel_id: &str,
        embeds: Vec<Embed>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.send_message(channel_id, "", Some(embeds)).await
    }

    /// Reply to an existing Discord message.
    pub async fn reply_to_message(
        &self,
        channel_id: &str,
        message_id: &str,
        content: &str,
        embeds: Option<Vec<Embed>>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .send_message_with_reference(
                channel_id,
                content,
                embeds,
                Some(MessageReference::reply(channel_id, message_id)),
            )
            .await
    }

    /// Patch an existing message. Pass `None` for fields that should not change.
    pub async fn edit_message(
        &self,
        channel_id: &str,
        message_id: &str,
        content: Option<String>,
        embeds: Option<Vec<Embed>>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .edit_message(channel_id, message_id, content, embeds)
            .await
    }

    pub async fn delete_message(
        &self,
        channel_id: &str,
        message_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.delete_message(channel_id, message_id).await
    }

    pub async fn send_file_message(
        &self,
        channel_id: &str,
        content: &str,
        files: Vec<FileAttachment>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .send_file_message(channel_id, content, files)
            .await
    }

    pub async fn send_embed_file_message(
        &self,
        channel_id: &str,
        content: &str,
        embeds: Vec<Embed>,
        files: Vec<FileAttachment>,
    ) -> Result<MessageResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .send_embed_file_message(channel_id, content, embeds, files)
            .await
    }

    pub async fn add_reaction(
        &self,
        channel_id: &str,
        message_id: &str,
        emoji: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.add_reaction(channel_id, message_id, emoji).await
    }

    pub async fn remove_reaction(
        &self,
        channel_id: &str,
        message_id: &str,
        emoji: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .remove_reaction(channel_id, message_id, emoji)
            .await
    }

    /// Retrieve channel messages using `before`, `after`, or `around`.
    pub async fn get_channel_messages(
        &self,
        channel_id: &str,
        query: &MessageHistoryQuery,
    ) -> Result<Vec<MessageResponse>, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_channel_messages(channel_id, query).await
    }

    pub async fn bulk_delete_messages(
        &self,
        channel_id: &str,
        request: &BulkDeleteMessagesRequest,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.bulk_delete_messages(channel_id, request).await
    }

    pub async fn create_thread_from_message(
        &self,
        channel_id: &str,
        message_id: &str,
        request: &CreateThreadFromMessageRequest,
    ) -> Result<ThreadChannel, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .create_thread_from_message(channel_id, message_id, request)
            .await
    }

    pub async fn create_thread(
        &self,
        channel_id: &str,
        request: &CreateThreadRequest,
    ) -> Result<ThreadChannel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.create_thread(channel_id, request).await
    }

    pub async fn get_thread(
        &self,
        thread_id: &str,
    ) -> Result<ThreadChannel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_thread(thread_id).await
    }

    pub async fn modify_thread(
        &self,
        thread_id: &str,
        request: &ModifyThreadRequest,
    ) -> Result<ThreadChannel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.modify_thread(thread_id, request).await
    }

    pub async fn delete_thread(
        &self,
        thread_id: &str,
    ) -> Result<ThreadChannel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.delete_thread(thread_id).await
    }

    pub async fn join_thread(
        &self,
        thread_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.join_thread(thread_id).await
    }

    pub async fn leave_thread(
        &self,
        thread_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.leave_thread(thread_id).await
    }

    pub async fn list_active_threads(
        &self,
        guild_id: &str,
    ) -> Result<ThreadListResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http.list_active_threads(guild_id).await
    }

    pub async fn list_public_archived_threads(
        &self,
        channel_id: &str,
    ) -> Result<ThreadListResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.http.list_public_archived_threads(channel_id).await
    }

    pub async fn create_webhook(
        &self,
        channel_id: &str,
        request: &CreateWebhookRequest,
    ) -> Result<Webhook, Box<dyn std::error::Error + Send + Sync>> {
        self.http.create_webhook(channel_id, request).await
    }

    pub async fn get_channel_webhooks(
        &self,
        channel_id: &str,
    ) -> Result<Vec<Webhook>, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_channel_webhooks(channel_id).await
    }

    pub async fn get_webhook(
        &self,
        webhook_id: &str,
    ) -> Result<Webhook, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_webhook(webhook_id).await
    }

    pub async fn modify_webhook(
        &self,
        webhook_id: &str,
        request: &ModifyWebhookRequest,
    ) -> Result<Webhook, Box<dyn std::error::Error + Send + Sync>> {
        self.http.modify_webhook(webhook_id, request).await
    }

    pub async fn delete_webhook(
        &self,
        webhook_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.delete_webhook(webhook_id).await
    }

    pub async fn get_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
    ) -> Result<Webhook, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .get_webhook_with_token(webhook_id, webhook_token)
            .await
    }

    pub async fn modify_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        request: &ModifyWebhookRequest,
    ) -> Result<Webhook, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .modify_webhook_with_token(webhook_id, webhook_token, request)
            .await
    }

    pub async fn delete_webhook_with_token(
        &self,
        webhook_id: &str,
        webhook_token: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .delete_webhook_with_token(webhook_id, webhook_token)
            .await
    }

    pub async fn execute_webhook(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        request: &ExecuteWebhookRequest,
        wait: Option<bool>,
        thread_id: Option<&str>,
    ) -> Result<Option<MessageResponse>, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .execute_webhook(webhook_id, webhook_token, request, wait, thread_id)
            .await
    }

    pub async fn delete_webhook_execute_message(
        &self,
        webhook_id: &str,
        webhook_token: &str,
        message_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .delete_webhook_execute_message(webhook_id, webhook_token, message_id)
            .await
    }

    pub async fn get_guild(
        &self,
        guild_id: &str,
    ) -> Result<Guild, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_guild(guild_id).await
    }

    pub async fn get_guild_channels(
        &self,
        guild_id: &str,
    ) -> Result<Vec<Channel>, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_guild_channels(guild_id).await
    }

    pub async fn create_channel(
        &self,
        guild_id: &str,
        request: CreateChannelRequest,
    ) -> Result<Channel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.create_channel(guild_id, &request).await
    }

    pub async fn modify_channel(
        &self,
        channel_id: &str,
        request: serde_json::Value,
    ) -> Result<Channel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.modify_channel(channel_id, &request).await
    }

    pub async fn delete_channel(
        &self,
        channel_id: &str,
    ) -> Result<Channel, Box<dyn std::error::Error + Send + Sync>> {
        self.http.delete_channel(channel_id).await
    }

    pub async fn create_role(
        &self,
        guild_id: &str,
        request: serde_json::Value,
    ) -> Result<Role, Box<dyn std::error::Error + Send + Sync>> {
        self.http.create_role(guild_id, &request).await
    }

    pub async fn modify_role(
        &self,
        guild_id: &str,
        role_id: &str,
        request: serde_json::Value,
    ) -> Result<Role, Box<dyn std::error::Error + Send + Sync>> {
        self.http.modify_role(guild_id, role_id, &request).await
    }

    pub async fn delete_role(
        &self,
        guild_id: &str,
        role_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.delete_role(guild_id, role_id).await
    }

    pub async fn get_guild_member(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> Result<Member, Box<dyn std::error::Error + Send + Sync>> {
        self.http.get_guild_member(guild_id, user_id).await
    }

    pub async fn kick_member(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.kick_member(guild_id, user_id).await
    }

    pub async fn ban_member(
        &self,
        guild_id: &str,
        user_id: &str,
        delete_message_days: Option<u8>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .ban_member(guild_id, user_id, delete_message_days)
            .await
    }

    pub async fn unban_member(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.unban_member(guild_id, user_id).await
    }

    pub async fn timeout_member(
        &self,
        guild_id: &str,
        user_id: &str,
        communication_disabled_until: Option<String>,
    ) -> Result<Member, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .timeout_member(guild_id, user_id, communication_disabled_until)
            .await
    }

    pub async fn add_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http.add_member_role(guild_id, user_id, role_id).await
    }

    pub async fn remove_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .remove_member_role(guild_id, user_id, role_id)
            .await
    }

    pub async fn overwrite_global_application_commands(
        &self,
        application_id: &str,
        commands: serde_json::Value,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .overwrite_global_application_commands(application_id, &commands)
            .await
    }

    pub async fn overwrite_guild_application_commands(
        &self,
        application_id: &str,
        guild_id: &str,
        commands: serde_json::Value,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .overwrite_guild_application_commands(application_id, guild_id, &commands)
            .await
    }

    pub async fn register_slash_commands_global(
        &self,
        application_id: &str,
        registry: &crate::interactions::slash_commands::SlashCommandRegistry,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        registry.register_global(self, application_id).await
    }

    pub async fn register_slash_commands_guild(
        &self,
        application_id: &str,
        guild_id: &str,
        registry: &crate::interactions::slash_commands::SlashCommandRegistry,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        registry
            .register_guild(self, application_id, guild_id)
            .await
    }

    /// Respond to an application command interaction.
    pub async fn respond_to_interaction(
        &self,
        interaction_id: &str,
        interaction_token: &str,
        response: serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.http
            .create_interaction_response(interaction_id, interaction_token, &response)
            .await
    }

    /// Get the event dispatcher for registering message handlers
    pub fn get_event_dispatcher(&self) -> Arc<EventDispatcher> {
        self.event_dispatcher.clone()
    }

    /// Get the slash command registry used by gateway interaction dispatch.
    pub fn get_slash_command_registry(&self) -> crate::interactions::SlashCommandRegistry {
        self.event_dispatcher.get_slash_command_handlers()
    }

    /// Return the Discord application ID used for slash-command registration.
    pub fn application_id(&self) -> Option<String> {
        self.application
            .as_ref()
            .map(|application| application.id.clone())
    }

    /// Initialize the Shard Manager with the desired number of shards
    pub async fn initialize_shards(&mut self, total_shards: usize) {
        let token = self
            .token
            .clone()
            .expect("Token must be set before initializing shards");
        let shard_manager = ShardManager::new(token, total_shards, self.clone());
        self.shard_manager = Some(Arc::new(Mutex::new(shard_manager)));
    }

    /// Start all shards managed by the ShardManager
    pub async fn start_shards(&self, intents: Option<i32>, presense: Option<PresenceUpdate>) {
        if let Some(manager) = &self.shard_manager {
            let manager = manager.clone();
            tokio::spawn(async move {
                manager.lock().await.start(intents, presense).await;
            });
        }
    }

    pub async fn wait_for_shutdown(&self) {
        // Listen for CTRL+C
        signal::ctrl_c().await.expect("Failed to listen for ctrl_c");
        log::info!("Shutdown signal received, shutting down shards...");

        if let Some(_manager) = &self.shard_manager {
            // Implement shard shutdown logic here
            // For example, send a shutdown signal to all shard tasks
            // This can be done using channels or other synchronization primitives
        }

        log::info!("All shards have been shut down.");
    }

    pub async fn ws_connect(
        &mut self,
        intents: Option<i32>,
        #[allow(unused_variables)] reconnect: Option<bool>,
        // compress: bool,
        // large_threshold: Option<i32>,
        // shard: usize,
        presence: Option<PresenceUpdate>,
    ) {
        self.initialize_shards(2).await;
        self.start_shards(intents, presence).await;
    }
}
