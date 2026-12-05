use std::collections::HashSet;
use std::fmt::{Display, Formatter};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessagingValidationError {
    InvalidHistoryLimit { actual: u32 },
    InvalidBulkMessageCount { count: usize },
    DuplicateMessageId { message_id: String },
    EmptyMessageId { index: usize },
    InvalidThreadName { length: usize },
    InvalidArchiveDuration { duration: u16 },
    InvalidWebhookName { length: usize },
    EmptyWebhookExecution,
}

impl Display for MessagingValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHistoryLimit { actual } => write!(
                formatter,
                "message history limit must be between 1 and 100; received {actual}"
            ),
            Self::InvalidBulkMessageCount { count } => write!(
                formatter,
                "bulk deletion requires 2 to 100 messages; received {count}"
            ),
            Self::DuplicateMessageId { message_id } => {
                write!(formatter, "duplicate message id supplied: {message_id}")
            }
            Self::EmptyMessageId { index } => {
                write!(formatter, "message id at index {index} must not be empty")
            }
            Self::InvalidThreadName { length } => write!(
                formatter,
                "thread names must contain between 1 and 100 characters; received {length}"
            ),
            Self::InvalidArchiveDuration { duration } => write!(
                formatter,
                "allowed archive durations are 60, 1440, 4320, and 10080 minutes; received {duration}"
            ),
            Self::InvalidWebhookName { length } => write!(
                formatter,
                "webhook names must contain between 1 and 80 characters; received {length}"
            ),
            Self::EmptyWebhookExecution => formatter
                .write_str("webhook execution requires non-empty content or at least one embed"),
        }
    }
}

impl std::error::Error for MessagingValidationError {}

/// Query parameters for `GET /channels/{channel.id}/messages`.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct MessageHistoryQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub around: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl MessageHistoryQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn limit(mut self, limit: u32) -> Result<Self, MessagingValidationError> {
        Self::validate_limit(limit)?;
        self.limit = Some(limit);
        Ok(self)
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        if let Some(limit) = self.limit {
            Self::validate_limit(limit)?;
        }
        Ok(())
    }

    fn validate_limit(limit: u32) -> Result<(), MessagingValidationError> {
        if !(1..=100).contains(&limit) {
            return Err(MessagingValidationError::InvalidHistoryLimit { actual: limit });
        }
        Ok(())
    }

    pub fn around(mut self, message_id: impl Into<String>) -> Self {
        self.around = Some(message_id.into());
        self
    }

    pub fn before(mut self, message_id: impl Into<String>) -> Self {
        self.before = Some(message_id.into());
        self
    }

    pub fn after(mut self, message_id: impl Into<String>) -> Self {
        self.after = Some(message_id.into());
        self
    }
}

/// Request body for `POST /channels/{channel.id}/messages/bulk-delete`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BulkDeleteMessagesRequest {
    #[serde(rename = "messages")]
    pub message_ids: Vec<String>,
}

impl BulkDeleteMessagesRequest {
    pub fn new(
        message_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, MessagingValidationError> {
        let message_ids = message_ids.into_iter().map(Into::into).collect::<Vec<_>>();
        Self::validate_ids(&message_ids)?;
        Ok(Self { message_ids })
    }

    pub fn validate(&self) -> Result<(), MessagingValidationError> {
        Self::validate_ids(&self.message_ids)
    }

    fn validate_ids(message_ids: &[String]) -> Result<(), MessagingValidationError> {
        if !(2..=100).contains(&message_ids.len()) {
            return Err(MessagingValidationError::InvalidBulkMessageCount {
                count: message_ids.len(),
            });
        }
        let mut seen = HashSet::new();
        for (index, message_id) in message_ids.iter().enumerate() {
            if message_id.trim().is_empty() {
                return Err(MessagingValidationError::EmptyMessageId { index });
            }
            if !seen.insert(message_id.clone()) {
                return Err(MessagingValidationError::DuplicateMessageId {
                    message_id: message_id.clone(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{BulkDeleteMessagesRequest, MessageHistoryQuery, MessagingValidationError};

    #[test]
    fn bulk_delete_rejects_invalid_counts_duplicates_and_empty_ids() {
        assert!(matches!(
            BulkDeleteMessagesRequest::new(Vec::<String>::new()),
            Err(MessagingValidationError::InvalidBulkMessageCount { count: 0 })
        ));
        assert!(matches!(
            BulkDeleteMessagesRequest::new(["one"]),
            Err(MessagingValidationError::InvalidBulkMessageCount { count: 1 })
        ));
        assert!(matches!(
            BulkDeleteMessagesRequest::new(["100", "100"]),
            Err(MessagingValidationError::DuplicateMessageId { .. })
        ));
        assert!(matches!(
            BulkDeleteMessagesRequest::new(["100", " "]),
            Err(MessagingValidationError::EmptyMessageId { index: 1 })
        ));
        assert!(BulkDeleteMessagesRequest::new((1..=101).map(|id| id.to_string())).is_err());
        assert!(BulkDeleteMessagesRequest::new((1..=100).map(|id| id.to_string())).is_ok());
    }

    #[test]
    fn requests_serialize_discord_fields() {
        let bulk = BulkDeleteMessagesRequest::new(["10", "11"]).unwrap();
        let value = serde_json::to_value(bulk).unwrap();
        assert_eq!(value["messages"][0], "10");

        let history = MessageHistoryQuery::new()
            .limit(100)
            .unwrap()
            .before("200")
            .around("150");
        let value = serde_json::to_value(history).unwrap();
        assert_eq!(value["limit"], 100);
        assert_eq!(value["before"], "200");
        assert_eq!(value["around"], "150");
    }

    #[test]
    fn history_limit_rejects_out_of_range_values() {
        assert_eq!(
            MessageHistoryQuery::new().limit(0).unwrap_err(),
            MessagingValidationError::InvalidHistoryLimit { actual: 0 }
        );
        assert_eq!(
            MessageHistoryQuery::new().limit(101).unwrap_err(),
            MessagingValidationError::InvalidHistoryLimit { actual: 101 }
        );
    }
}
