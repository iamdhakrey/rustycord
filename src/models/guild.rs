use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Guild {
    pub id: String,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub owner_id: Option<String>,
    pub member_count: Option<u64>,
    pub preferred_locale: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub r#type: i64,
    pub guild_id: Option<String>,
    pub name: Option<String>,
    pub topic: Option<String>,
    pub position: Option<i64>,
    pub parent_id: Option<String>,
    pub nsfw: Option<bool>,
    pub rate_limit_per_user: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub color: u32,
    pub hoist: bool,
    pub position: i64,
    pub permissions: String,
    pub managed: bool,
    pub mentionable: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Member {
    pub user: Option<crate::models::user::User>,
    pub nick: Option<String>,
    pub roles: Vec<String>,
    pub joined_at: Option<String>,
    pub communication_disabled_until: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateChannelRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::{Channel, CreateChannelRequest, Guild, Member};

    #[test]
    fn create_channel_request_omits_unspecified_fields() {
        let request = CreateChannelRequest {
            name: "announcements".to_string(),
            r#type: Some(0),
            topic: None,
            parent_id: Some("category-1".to_string()),
            nsfw: None,
            rate_limit_per_user: Some(5),
        };
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["name"], "announcements");
        assert_eq!(value["type"], 0);
        assert!(value.get("topic").is_none());
        assert_eq!(value["rate_limit_per_user"], 5);
    }

    #[test]
    fn server_management_models_deserialize_discord_payloads() {
        let guild: Guild = serde_json::from_value(serde_json::json!({
            "id":"100",
            "name":"Rustycord Test",
            "icon":null,
            "owner_id":"200",
            "member_count":12,
            "preferred_locale":"en-US"
        }))
        .unwrap();
        assert_eq!(guild.name.as_deref(), Some("Rustycord Test"));

        let channel: Channel = serde_json::from_value(serde_json::json!({
            "id":"300","type":0,"guild_id":"100","name":"general"
        }))
        .unwrap();
        assert_eq!(channel.r#type, 0);

        let member: Member = serde_json::from_value(serde_json::json!({
            "user":{"id":"400","username":"tester","discriminator":"0","avatar":"hash",
                    "bot":false,"system":false,"mfa_enabled":false,"banner":null,
                    "accent_color":null,"locale":null,"verified":false,"flags":0,
                    "premium_type":0,"public_flags":0},
            "roles":["900","901"],
            "joined_at":"2026-12-04T00:00:00Z",
            "communication_disabled_until":"2026-12-05T00:00:00Z"
        }))
        .unwrap();
        assert_eq!(member.roles.len(), 2);
        assert_eq!(
            member.communication_disabled_until.as_deref(),
            Some("2026-12-05T00:00:00Z")
        );
    }
}
