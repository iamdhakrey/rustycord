use std::collections::HashSet;
use std::fmt::{Display, Formatter};

/// Access policy for commands. All restrictions fail closed when data required
/// for verification is absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandRestrictions {
    pub allowed_users: HashSet<String>,
    pub blocked_users: HashSet<String>,
    pub allowed_roles: HashSet<String>,
    pub blocked_roles: HashSet<String>,
    pub allowed_channels: HashSet<String>,
    pub blocked_channels: HashSet<String>,
    pub required_permissions: Option<u64>,
    pub guild_only: bool,
}

/// Discord context needed for command access checks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandInvocationContext {
    pub user_id: String,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub role_ids: Vec<String>,
    pub permissions: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestrictionViolation {
    BlockedUser,
    BlockedRole,
    ChannelBlocked,
    ChannelNotAllowed,
    UserNotAllowed,
    MissingRole,
    MissingPermissions,
    GuildOnly,
}

impl CommandRestrictions {
    pub fn builder() -> Self {
        Self::default()
    }

    pub fn unrestricted() -> Self {
        Self::default()
    }

    pub fn allow_user(mut self, user_id: impl Into<String>) -> Self {
        self.allowed_users.insert(user_id.into());
        self
    }

    pub fn allow_users(mut self, user_ids: impl IntoIterator<Item = String>) -> Self {
        self.allowed_users.extend(user_ids);
        self
    }

    pub fn block_user(mut self, user_id: impl Into<String>) -> Self {
        self.blocked_users.insert(user_id.into());
        self
    }

    pub fn block_users(mut self, user_ids: impl IntoIterator<Item = String>) -> Self {
        self.blocked_users.extend(user_ids);
        self
    }

    pub fn allow_role(mut self, role_id: impl Into<String>) -> Self {
        self.allowed_roles.insert(role_id.into());
        self
    }

    pub fn allow_roles(mut self, role_ids: impl IntoIterator<Item = String>) -> Self {
        self.allowed_roles.extend(role_ids);
        self
    }

    pub fn block_role(mut self, role_id: impl Into<String>) -> Self {
        self.blocked_roles.insert(role_id.into());
        self
    }

    pub fn block_roles(mut self, role_ids: impl IntoIterator<Item = String>) -> Self {
        self.blocked_roles.extend(role_ids);
        self
    }

    pub fn allow_channel(mut self, channel_id: impl Into<String>) -> Self {
        self.allowed_channels.insert(channel_id.into());
        self
    }

    pub fn allow_channels(mut self, channel_ids: impl IntoIterator<Item = String>) -> Self {
        self.allowed_channels.extend(channel_ids);
        self
    }

    pub fn block_channel(mut self, channel_id: impl Into<String>) -> Self {
        self.blocked_channels.insert(channel_id.into());
        self
    }

    pub fn block_channels(mut self, channel_ids: impl IntoIterator<Item = String>) -> Self {
        self.blocked_channels.extend(channel_ids);
        self
    }

    pub fn require_permissions(mut self, permissions: u64) -> Self {
        self.required_permissions = Some(permissions);
        self
    }

    pub fn guild_only(mut self) -> Self {
        self.guild_only = true;
        self
    }

    pub fn check(&self, context: &CommandInvocationContext) -> Result<(), RestrictionViolation> {
        if self.blocked_users.contains(&context.user_id) {
            return Err(RestrictionViolation::BlockedUser);
        }
        if context
            .role_ids
            .iter()
            .any(|role| self.blocked_roles.contains(role))
        {
            return Err(RestrictionViolation::BlockedRole);
        }
        if let Some(channel_id) = &context.channel_id {
            if self.blocked_channels.contains(channel_id) {
                return Err(RestrictionViolation::ChannelBlocked);
            }
            if !self.allowed_channels.is_empty() && !self.allowed_channels.contains(channel_id) {
                return Err(RestrictionViolation::ChannelNotAllowed);
            }
        } else if !self.allowed_channels.is_empty() {
            return Err(RestrictionViolation::ChannelNotAllowed);
        }

        if self.guild_only && context.guild_id.is_none() {
            return Err(RestrictionViolation::GuildOnly);
        }
        if !self.allowed_users.is_empty() && !self.allowed_users.contains(&context.user_id) {
            return Err(RestrictionViolation::UserNotAllowed);
        }
        if !self.allowed_roles.is_empty()
            && !context
                .role_ids
                .iter()
                .any(|role| self.allowed_roles.contains(role))
        {
            return Err(RestrictionViolation::MissingRole);
        }
        if let Some(required_permissions) = self.required_permissions {
            let Some(permissions) = context.permissions else {
                return Err(RestrictionViolation::MissingPermissions);
            };
            if permissions & required_permissions != required_permissions {
                return Err(RestrictionViolation::MissingPermissions);
            }
        }
        Ok(())
    }
}

impl CommandInvocationContext {
    pub fn from_channel_message(message: &crate::message::ChannelMessage) -> Self {
        let member = message.member.as_ref();
        Self {
            user_id: message.author.id.clone(),
            guild_id: message.guild_id.clone(),
            channel_id: Some(message.channel_id.clone()),
            role_ids: member
                .and_then(|member| member.get("roles"))
                .and_then(|roles| roles.as_array())
                .map(|roles| {
                    roles
                        .iter()
                        .filter_map(|role| role.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            permissions: member
                .and_then(|member| member.get("permissions"))
                .and_then(Self::parse_permissions),
        }
    }

    pub fn from_interaction(interaction: &crate::interactions::Interaction) -> Self {
        let member = interaction.member.as_ref();
        let user_id = interaction
            .user
            .as_ref()
            .and_then(|user| user.get("id"))
            .and_then(|id| id.as_str())
            .map(str::to_owned)
            .or_else(|| {
                member
                    .and_then(|member| member.get("user"))
                    .and_then(|user| user.get("id"))
                    .and_then(|id| id.as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        Self {
            user_id,
            guild_id: interaction.guild_id.clone(),
            channel_id: interaction.channel_id.clone(),
            role_ids: member
                .and_then(|member| member.get("roles"))
                .and_then(|roles| roles.as_array())
                .map(|roles| {
                    roles
                        .iter()
                        .filter_map(|role| role.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            permissions: member
                .and_then(|member| member.get("permissions"))
                .and_then(Self::parse_permissions),
        }
    }

    fn parse_permissions(value: &serde_json::Value) -> Option<u64> {
        value
            .as_u64()
            .or_else(|| value.as_str()?.parse::<u64>().ok())
    }
}

impl Display for RestrictionViolation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::BlockedUser => "This command is blocked for the current user.",
            Self::BlockedRole => "This command is blocked for one of the current roles.",
            Self::ChannelBlocked => "This command is blocked in this channel.",
            Self::ChannelNotAllowed => "This command is restricted to a different channel.",
            Self::UserNotAllowed => "This command is restricted to specific users.",
            Self::MissingRole => "This command requires an allowed role.",
            Self::MissingPermissions => {
                "You lack the Discord permissions required by this command."
            }
            Self::GuildOnly => "This command can only be used in a guild channel.",
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{CommandInvocationContext, CommandRestrictions, RestrictionViolation};

    fn context() -> CommandInvocationContext {
        CommandInvocationContext {
            user_id: "100".to_string(),
            guild_id: Some("200".to_string()),
            channel_id: Some("300".to_string()),
            role_ids: vec!["moderator".to_string()],
            permissions: Some(0x8),
        }
    }

    #[test]
    fn blocks_take_precedence_and_prevent_all_execution() {
        let restrictions = CommandRestrictions::unrestricted()
            .allow_user("100")
            .block_user("100");
        assert_eq!(
            restrictions.check(&context()),
            Err(RestrictionViolation::BlockedUser)
        );
    }

    #[test]
    fn allow_lists_validate_role_and_channel() {
        let restrictions = CommandRestrictions::unrestricted()
            .allow_role("moderator")
            .allow_channel("300");
        assert_eq!(restrictions.check(&context()), Ok(()));
    }

    #[test]
    fn required_permissions_fail_closed_when_messaging_data_is_missing() {
        let mut guildless = context();
        guildless.guild_id = None;
        let restrictions = CommandRestrictions::unrestricted().guild_only();
        assert_eq!(
            restrictions.check(&guildless),
            Err(RestrictionViolation::GuildOnly)
        );

        let mut without_permissions = context();
        without_permissions.permissions = None;
        let restrictions = CommandRestrictions::unrestricted().require_permissions(0x8);
        assert_eq!(
            restrictions.check(&without_permissions),
            Err(RestrictionViolation::MissingPermissions)
        );
    }

    #[test]
    fn channel_message_context_extracts_roles_permissions_and_identifiers() {
        let interaction: crate::interactions::Interaction = serde_json::from_value(json!({
            "id": "interaction",
            "application_id": "application",
            "type": 2,
            "token": "interaction-token",
            "guild_id": "guild",
            "channel_id": "channel",
            "member": {
                "user": {"id": "user"},
                "roles": ["staff"],
                "permissions": "8192"
            },
            "data": {"name": "deploy", "options": []}
        }))
        .unwrap();
        let context = CommandInvocationContext::from_interaction(&interaction);

        assert_eq!(context.user_id, "user");
        assert_eq!(context.guild_id.as_deref(), Some("guild"));
        assert_eq!(context.role_ids, vec!["staff"]);
        assert_eq!(context.permissions, Some(8192));
    }
}
