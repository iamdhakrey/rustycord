use serde::{Deserialize, Serialize};

/// Represent an embed in a message
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Embed {
    /// title of embed
    pub title: Option<String>,

    /// type of embed
    /// (always "rich" for webhook embeds)
    pub r#type: EmbedType,

    /// description of embed
    pub description: Option<String>,

    /// url of embed
    pub url: Option<String>,

    /// timestamp of embed content
    pub timestamp: Option<String>,

    /// color code of the embed
    pub color: Option<i32>,

    /// footer information
    pub footer: Option<EmbedFooter>,

    /// image information
    pub image: Option<EmbedImage>,

    /// thumbnail information
    pub thumbnail: Option<EmbedThumbnail>,

    /// video information
    pub video: Option<EmbedVideo>,

    /// provider information
    pub provider: Option<EmbedProvider>,

    /// author information
    pub author: Option<EmbedAuthor>,

    /// fields information
    pub fields: Option<Vec<EmbedField>>,
}

/// Embed Types
/// Embed types are "loosely defined" and, for the most part,
/// are not used by our clients for rendering. Embed attributes
/// power what is rendered. Embed types should be considered
/// deprecated and might be removed in a future API version.
#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum EmbedType {
    /// generic embed rendered from embed attributes
    rich,

    /// image embed
    image,

    /// video embed
    video,

    /// animated gif image embed rendered as a video embed
    gifv,

    /// article embed
    article,

    /// link embed
    link,
}

/// Represent an embed footer
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-footer-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedFooter {
    /// footer text
    pub text: String,

    /// url of footer icon (only supports http(s) and attachments)
    pub icon_url: Option<String>,

    /// a proxied url of footer icon
    pub proxy_icon_url: Option<String>,
}

/// Represent an embed image
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-image-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]

pub struct EmbedImage {
    /// source url of image (only supports http(s) and attachments)
    pub url: Option<String>,

    /// a proxied url of the image
    pub proxy_url: Option<String>,

    /// height of image
    pub height: Option<i32>,

    /// width of image
    pub width: Option<i32>,
}

/// Represent an embed thumbnail
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-thumbnail-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedThumbnail {
    /// source url of thumbnail (only supports http(s) and attachments)
    pub url: Option<String>,

    /// a proxied url of the thumbnail
    pub proxy_url: Option<String>,

    /// height of thumbnail
    pub height: Option<i32>,

    /// width of thumbnail
    pub width: Option<i32>,
}

/// Represent an embed video
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-video-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedVideo {
    /// source url of video
    pub url: Option<String>,

    /// a proxied url of the video
    pub proxy_url: Option<String>,

    /// height of video
    pub height: Option<i32>,

    /// width of video
    pub width: Option<i32>,
}

/// Represent an embed provider
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-provider-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedProvider {
    /// name of provider
    pub name: Option<String>,

    /// url of provider
    pub url: Option<String>,
}

/// Represent an embed author
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-author-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedAuthor {
    /// name of author
    pub name: Option<String>,

    /// url of author
    pub url: Option<String>,

    /// url of author icon (only supports http(s) and attachments)
    pub icon_url: Option<String>,

    /// a proxied url of author icon
    pub proxy_icon_url: Option<String>,
}

/// Represent an embed field
///
/// More: <https://discord.com/developers/docs/resources/message#embed-object-embed-field-structure>
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbedField {
    /// name of the field
    pub name: String,

    /// value of the field
    pub value: String,

    /// whether or not this field should display inline
    pub inline: Option<bool>,
}

/// Fluent alias retained for consumers building an embed through chained methods.
pub type EmbedBuilder = Embed;

impl Embed {
    /// Create a new embed with default values
    pub fn new() -> Self {
        Self {
            title: None,
            r#type: EmbedType::rich,
            description: None,
            url: None,
            timestamp: None,
            color: None,
            footer: None,
            image: None,
            thumbnail: None,
            video: None,
            provider: None,
            author: None,
            fields: None,
        }
    }

    /// Finish a fluent builder chain.
    pub fn build(self) -> Self {
        self
    }

    /// Set the title of the embed
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Set the description of the embed
    pub fn description(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    /// Set the color of the embed
    pub fn color(mut self, color: i32) -> Self {
        self.color = Some(color);
        self
    }

    /// Set the URL of the embed
    pub fn url(mut self, url: &str) -> Self {
        self.url = Some(url.to_string());
        self
    }

    /// Set the timestamp of the embed
    pub fn timestamp(mut self, timestamp: &str) -> Self {
        self.timestamp = Some(timestamp.to_string());
        self
    }

    /// Set the footer of the embed
    pub fn footer(mut self, text: &str, icon_url: Option<&str>) -> Self {
        self.footer = Some(EmbedFooter {
            text: text.to_string(),
            icon_url: icon_url.map(|s| s.to_string()),
            proxy_icon_url: None,
        });
        self
    }

    /// Set the author of the embed
    pub fn author(mut self, name: &str, url: Option<&str>, icon_url: Option<&str>) -> Self {
        self.author = Some(EmbedAuthor {
            name: Some(name.to_string()),
            url: url.map(|s| s.to_string()),
            icon_url: icon_url.map(|s| s.to_string()),
            proxy_icon_url: None,
        });
        self
    }

    /// Add a field to the embed
    pub fn field(mut self, name: &str, value: &str, inline: bool) -> Self {
        let field = EmbedField {
            name: name.to_string(),
            value: value.to_string(),
            inline: Some(inline),
        };

        match self.fields {
            Some(ref mut fields) => fields.push(field),
            None => self.fields = Some(vec![field]),
        }
        self
    }

    /// Add multiple fields while preserving builder fluency.
    pub fn fields(mut self, fields: impl IntoIterator<Item = EmbedField>) -> Self {
        let target = self.fields.get_or_insert_with(Vec::new);
        target.extend(fields);
        self
    }

    /// Add a typed field using string conversion.
    pub fn parsed_field(self, name: &str, value: impl std::fmt::Display, inline: bool) -> Self {
        self.field(name, &value.to_string(), inline)
    }

    /// Set the image of the embed
    pub fn image(mut self, url: &str) -> Self {
        self.image = Some(EmbedImage {
            url: Some(url.to_string()),
            proxy_url: None,
            height: None,
            width: None,
        });
        self
    }

    /// Set an image with an optional proxy URL and explicit size.
    pub fn sized_image(
        mut self,
        url: &str,
        proxy_url: Option<&str>,
        height: Option<i32>,
        width: Option<i32>,
    ) -> Self {
        self.image = Some(EmbedImage {
            url: Some(url.to_string()),
            proxy_url: proxy_url.map(ToOwned::to_owned),
            height,
            width,
        });
        self
    }

    /// Set the thumbnail of the embed
    pub fn thumbnail(mut self, url: &str) -> Self {
        self.thumbnail = Some(EmbedThumbnail {
            url: Some(url.to_string()),
            proxy_url: None,
            height: None,
            width: None,
        });
        self
    }

    /// Set a thumbnail with an optional proxy URL and explicit size.
    pub fn sized_thumbnail(
        mut self,
        url: &str,
        proxy_url: Option<&str>,
        height: Option<i32>,
        width: Option<i32>,
    ) -> Self {
        self.thumbnail = Some(EmbedThumbnail {
            url: Some(url.to_string()),
            proxy_url: proxy_url.map(ToOwned::to_owned),
            height,
            width,
        });
        self
    }
}

impl Default for Embed {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{Embed, EmbedBuilder, EmbedField};

    #[test]
    fn builder_supports_fields_and_sized_media() {
        let embed = EmbedBuilder::new()
            .title("Deployment")
            .description("API is online")
            .fields(vec![
                EmbedField {
                    name: "Version".to_string(),
                    value: "1.2".to_string(),
                    inline: Some(true),
                },
                EmbedField {
                    name: "Region".to_string(),
                    value: "us-east".to_string(),
                    inline: Some(true),
                },
            ])
            .parsed_field("Attempts", 2, false)
            .sized_image(
                "https://example.com/image.png",
                Some("https://proxy.example.com/image.png"),
                Some(128),
                Some(256),
            )
            .sized_thumbnail("https://example.com/thumb.png", None, Some(32), Some(32))
            .build();

        assert_eq!(embed.fields.as_ref().unwrap().len(), 3);
        assert_eq!(embed.image.unwrap().width, Some(256));
        assert_eq!(embed.thumbnail.unwrap().height, Some(32));
    }

    #[test]
    fn embeds_are_cloneable_for_retryable_sends() {
        let embed = Embed::new().field("Status", "ok", false);
        let cloned = embed.clone();
        let value = serde_json::to_value(cloned).unwrap();
        assert_eq!(value["fields"][0]["name"], "Status");
    }
}
