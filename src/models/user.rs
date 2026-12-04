use serde::{self, Deserialize, Serialize};

/// User model for the Discord API.
///
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct User {
    pub id: String,

    #[serde(rename = "username")]
    pub name: String,

    pub discriminator: String,

    pub global_name: Option<String>,

    pub avatar: String,

    pub avatar_description: Option<String>,

    #[serde(default)]
    pub bot: Option<bool>,
    #[serde(default)]
    pub system: bool,

    pub banner: Option<String>,

    pub accent_color: Option<u64>,

    #[serde(default)]
    pub mfa_enabled: bool,
    pub locale: Option<String>,

    pub verified: Option<bool>,

    pub email: Option<String>,
    #[serde(default)]
    pub flags: i32,
    #[serde(default)]
    pub premium_type: PremiumType,
    pub public_flags: i32,
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum PremiumType {
    #[default]
    None = 0,
    NitroClassic = 1,
    Nitro = 2,
    NitroBasic = 3,
}

impl Serialize for PremiumType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u8(*self as u8)
    }
}

impl<'de> Deserialize<'de> for PremiumType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = u8::deserialize(deserializer)?;
        Ok(match value {
            1 => Self::NitroClassic,
            2 => Self::Nitro,
            3 => Self::NitroBasic,
            _ => Self::None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::PremiumType;

    #[test]
    fn premium_type_accepts_discord_numeric_values() {
        assert_eq!(
            serde_json::from_value::<PremiumType>(serde_json::json!(2)).unwrap(),
            PremiumType::Nitro
        );
        assert_eq!(serde_json::to_value(PremiumType::NitroBasic).unwrap(), 3);
    }
}

// #[derive(Debug, Serialize, Deserialize, Clone, Default)]
// pub enum UserPublicFlags {
//     DiscordEmployee = 1 << 0,
//     PartneredServerOwner = 1 << 1,
//     HypeSquadEvents = 1 << 2,
//     BugHunterLevel1 = 1 << 3,
//     HouseBravery = 1 << 6,
//     HouseBrilliance = 1 << 7,
//     HouseBalance = 1 << 8,
//     EarlySupporter = 1 << 9,
//     TeamUser = 1 << 10,
//     System = 1 << 12,
//     BugHunterLevel2 = 1 << 14,
//     VerifiedBot = 1 << 16,
//     EarlyVerifiedBotDeveloper = 1 << 17,
// }
