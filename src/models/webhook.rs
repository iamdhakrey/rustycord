use serde::{Deserialize, Serialize};

use crate::embeds::Embed;
use crate::models::advanced_messaging::MessagingValidationError;
use crate::models::user::User;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Webhook {
    pub id: String,
    #[serde(rename = "type")]
    pub webhook_type: i64,
    #[serde(default)]
    pub guild_id: Option<String>,
    #[serde(default)]
    pub channel_id: Option<String>,
    #[serde(default)]
    pub user: Option<User>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default, rename = "application_id")]
    pub application_id: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CreateWebhookRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

impl CreateWebhookRequest {
    pub fn new(name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        let name = name.into();
        let length = name.trim().chars().count();
        if !(1..=80).contains(&length) {
            return Err(MessagingValidationError::InvalidWebhookName { length });
        }
        Ok(Self { name, avatar: None })
    }

    pub fn avatar_data(mut self, avatar: impl Into<String>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        let length = self.name.trim().chars().count();
        if !(1..=80).contains(&length) {
            return Err(MessagingValidationError::InvalidWebhookName { length });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ModifyWebhookRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

impl ModifyWebhookRequest {
    pub fn name(mut self, name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        let name = name.into();
        let length = name.trim().chars().count();
        if !(1..=80).contains(&length) {
            return Err(MessagingValidationError::InvalidWebhookName { length });
        }
        self.name = Some(name);
        Ok(self)
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecuteWebhookRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<Embed>>,
}

impl ExecuteWebhookRequest {
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn embeds(mut self, embeds: Vec<Embed>) -> Self {
        self.embeds = Some(embeds);
        self
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }

    pub fn avatar_url(mut self, avatar_url: impl Into<String>) -> Self {
        self.avatar_url = Some(avatar_url.into());
        self
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        let has_content = self
            .content
            .as_deref()
            .is_some_and(|content| !content.trim().is_empty());
        let has_embeds = self
            .embeds
            .as_ref()
            .is_some_and(|embeds| !embeds.is_empty());
        if !has_content && !has_embeds {
            return Err(MessagingValidationError::EmptyWebhookExecution);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ExecuteWebhookQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{CreateWebhookRequest, ExecuteWebhookQuery, ExecuteWebhookRequest, Webhook};
    use crate::models::advanced_messaging::MessagingValidationError;

    #[test]
    fn webhook_model_deserializes_channel_webhook_payload() {
        let webhook: Webhook = serde_json::from_value(serde_json::json!({
            "id":"100",
            "type":1,
            "guild_id":"200",
            "channel_id":"300",
            "name":"Release notices",
            "avatar":"hash",
            "token":"webhook-secret",
            "application_id": null,
            "url":"https://discord.com/api/webhooks/100/..."
        }))
        .unwrap();
        assert_eq!(webhook.id, "100");
        assert_eq!(webhook.webhook_type, 1);
        assert_eq!(webhook.name.as_deref(), Some("Release notices"));
    }

    #[test]
    fn webhook_requests_validate_and_serialize() {
        assert!(CreateWebhookRequest::new("").is_err());
        let create = CreateWebhookRequest::new("Release notices")
            .unwrap()
            .avatar_data("data:image/png;base64,abc");
        let value = serde_json::to_value(&create).unwrap();
        assert_eq!(value["name"], "Release notices");
        assert!(value["avatar"].is_string());

        assert!(ExecuteWebhookRequest::default().validate().is_err());
        assert!(ExecuteWebhookRequest::default()
            .content(" ")
            .validate()
            .is_err());
        let execute = ExecuteWebhookRequest::default()
            .content("Deployment complete")
            .username("RustyCord");
        let value = serde_json::to_value(execute).unwrap();
        assert_eq!(value["content"], "Deployment complete");
        assert!(value.get("embeds").is_none());
    }

    #[test]
    fn execution_query_supports_wait_and_thread_targeting() {
        let query = ExecuteWebhookQuery {
            wait: Some(true),
            thread_id: Some("thread-1".to_string()),
        };
        let value = serde_json::to_value(query).unwrap();
        assert_eq!(value["wait"], true);
        assert_eq!(value["thread_id"], "thread-1");
        let empty = ExecuteWebhookQuery::default();
        assert_eq!(serde_json::to_value(empty).unwrap(), serde_json::json!({}));
    }

    #[test]
    fn webhook_name_uses_80_character_limit() {
        assert!(CreateWebhookRequest::new("n".repeat(80)).is_ok());
        assert!(matches!(
            CreateWebhookRequest::new("n".repeat(81)),
            Err(MessagingValidationError::InvalidWebhookName { length: 81 })
        ));
    }
}
