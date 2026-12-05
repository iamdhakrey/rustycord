use serde::{Deserialize, Serialize};

use crate::models::advanced_messaging::MessagingValidationError;
use crate::models::guild::Member;

pub const ANNOUNCEMENT_THREAD: i64 = 10;
pub const PUBLIC_THREAD: i64 = 11;
pub const PRIVATE_THREAD: i64 = 12;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThreadMetadata {
    #[serde(default)]
    pub archived: Option<bool>,
    #[serde(default)]
    pub auto_archive_duration: Option<u16>,
    #[serde(default)]
    pub archive_timestamp: Option<String>,
    #[serde(default)]
    pub locked: Option<bool>,
    #[serde(default)]
    pub invitable: Option<bool>,
    #[serde(default)]
    pub create_timestamp: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadMember {
    pub id: Option<String>,
    pub user_id: Option<String>,
    pub join_timestamp: Option<String>,
    pub flags: Option<i64>,
    pub member: Option<Member>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ThreadChannel {
    pub id: String,
    #[serde(rename = "type")]
    pub channel_type: i64,
    #[serde(default)]
    pub guild_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub owner_id: Option<String>,
    #[serde(default)]
    pub last_message_id: Option<String>,
    #[serde(default)]
    pub rate_limit_per_user: Option<u64>,
    #[serde(default)]
    pub message_count: Option<u64>,
    #[serde(default)]
    pub member_count: Option<u64>,
    #[serde(default)]
    pub thread_metadata: Option<ThreadMetadata>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CreateThreadFromMessageRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CreateThreadRequest {
    pub name: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub thread_type: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u64>,
}

impl CreateThreadFromMessageRequest {
    pub fn new(name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        let request = Self {
            name: name.into(),
            auto_archive_duration: None,
            rate_limit_per_user: None,
        };
        request.validate()?;
        Ok(request)
    }

    pub fn auto_archive_duration(
        mut self,
        duration: u16,
    ) -> Result<Self, MessagingValidationError> {
        Self::validate_duration(duration)?;
        self.auto_archive_duration = Some(duration);
        Ok(self)
    }

    pub fn rate_limit_per_user(mut self, seconds: u64) -> Self {
        self.rate_limit_per_user = Some(seconds);
        self
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        validate_thread_name(&self.name)?;
        if let Some(duration) = self.auto_archive_duration {
            Self::validate_duration(duration)?;
        }
        Ok(())
    }

    fn validate_duration(duration: u16) -> Result<(), MessagingValidationError> {
        if ![60, 1440, 4320, 10080].contains(&duration) {
            return Err(MessagingValidationError::InvalidArchiveDuration { duration });
        }
        Ok(())
    }
}

fn validate_thread_name(name: &str) -> Result<(), MessagingValidationError> {
    let length = name.trim().chars().count();
    if !(1..=100).contains(&length) {
        return Err(MessagingValidationError::InvalidThreadName { length });
    }
    Ok(())
}

impl CreateThreadRequest {
    pub fn public(name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        Self::new(name, PUBLIC_THREAD)
    }

    pub fn private(name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        Self::new(name, PRIVATE_THREAD)
    }

    pub fn new(
        name: impl Into<String>,
        thread_type: i64,
    ) -> Result<Self, MessagingValidationError> {
        let request = Self {
            name: name.into(),
            thread_type: Some(thread_type),
            auto_archive_duration: None,
            invitable: None,
            rate_limit_per_user: None,
        };
        request.validate()?;
        Ok(request)
    }

    pub fn auto_archive_duration(
        mut self,
        duration: u16,
    ) -> Result<Self, MessagingValidationError> {
        CreateThreadFromMessageRequest::validate_duration(duration)?;
        self.auto_archive_duration = Some(duration);
        Ok(self)
    }

    pub fn invitable(mut self, invitable: bool) -> Self {
        self.invitable = Some(invitable);
        self
    }

    pub fn rate_limit_per_user(mut self, seconds: u64) -> Self {
        self.rate_limit_per_user = Some(seconds);
        self
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        validate_thread_name(&self.name)?;
        if let Some(duration) = self.auto_archive_duration {
            CreateThreadFromMessageRequest::validate_duration(duration)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct ModifyThreadRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u64>,
}

impl ModifyThreadRequest {
    pub fn name(mut self, name: impl Into<String>) -> Result<Self, MessagingValidationError> {
        let name = name.into();
        validate_thread_name(&name)?;
        self.name = Some(name);
        Ok(self)
    }

    pub fn archived(mut self, archived: bool) -> Self {
        self.archived = Some(archived);
        self
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = Some(locked);
        self
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        if let Some(name) = &self.name {
            validate_thread_name(name)?;
        }
        if let Some(duration) = self.auto_archive_duration {
            CreateThreadFromMessageRequest::validate_duration(duration)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadListResponse {
    #[serde(default)]
    pub threads: Vec<ThreadChannel>,
    #[serde(default)]
    pub members: Vec<ThreadMember>,
    #[serde(default)]
    pub has_more: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::{
        CreateThreadFromMessageRequest, CreateThreadRequest, ModifyThreadRequest, ThreadChannel,
        ThreadListResponse, PRIVATE_THREAD, PUBLIC_THREAD,
    };
    use crate::models::advanced_messaging::MessagingValidationError;

    #[test]
    fn thread_models_deserialize_discord_payload() {
        let payload: ThreadChannel = serde_json::from_str(
            r#"{
                "id":"100","type":11,"guild_id":"200","name":"deploy-thread",
                "parent_id":"300","owner_id":"400","message_count":7,"member_count":2,
                "rate_limit_per_user":5,
                "thread_metadata":{"archived":false,"auto_archive_duration":60,
                  "archive_timestamp":"2026-12-04T00:00:00Z","locked":false}
            }"#,
        )
        .unwrap();
        assert_eq!(payload.channel_type, 11);
        assert_eq!(payload.name.as_deref(), Some("deploy-thread"));
        assert_eq!(
            payload
                .thread_metadata
                .as_ref()
                .map(|metadata| metadata.archive_timestamp.as_deref()),
            Some(Some("2026-12-04T00:00:00Z"))
        );
    }

    #[test]
    fn thread_requests_validate_and_serialize_without_optional_noise() {
        let from_message = CreateThreadFromMessageRequest::new("bug investigation")
            .unwrap()
            .auto_archive_duration(60)
            .unwrap()
            .rate_limit_per_user(5);
        let value = serde_json::to_value(&from_message).unwrap();
        assert_eq!(value["name"], "bug investigation");
        assert_eq!(value["auto_archive_duration"], 60);
        assert!(value.get("type").is_none());

        let standalone = CreateThreadRequest::new("moderators", PRIVATE_THREAD)
            .unwrap()
            .invitable(false);
        assert!(CreateThreadRequest::new("", PUBLIC_THREAD).is_err());
        assert!(matches!(
            ModifyThreadRequest::default().name(" "),
            Err(MessagingValidationError::InvalidThreadName { .. })
        ));
        let value = serde_json::to_value(standalone).unwrap();
        assert_eq!(value["type"], 12);
        assert_eq!(value["invitable"], false);
    }

    #[test]
    fn thread_list_response_supports_missing_fields() {
        let payload: ThreadListResponse =
            serde_json::from_str(r#"{"threads":[],"members":[],"has_more":true}"#).unwrap();
        assert!(payload.has_more.unwrap());
    }
}
