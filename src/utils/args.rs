use crate::{client::Client, message::ChannelMessage};

/// Parsed command arguments with quote-aware tokenization.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args(Vec<String>);

impl Args {
    /// Parse shell-like arguments. Single and double quotes preserve whitespace,
    /// and backslash can escape the following character.
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut args = Vec::new();
        let mut current = String::new();
        let mut quote: Option<char> = None;
        let mut escaped = false;
        let mut in_token = false;

        for character in input.chars() {
            if escaped {
                current.push(character);
                escaped = false;
                in_token = true;
                continue;
            }
            if character == '\\' {
                escaped = true;
                in_token = true;
                continue;
            }
            if let Some(active_quote) = quote {
                if character == active_quote {
                    quote = None;
                } else {
                    current.push(character);
                }
                in_token = true;
                continue;
            }
            if character == '\'' || character == '"' {
                quote = Some(character);
                in_token = true;
                continue;
            }
            if character.is_whitespace() {
                if in_token {
                    args.push(std::mem::take(&mut current));
                    in_token = false;
                }
                continue;
            }
            current.push(character);
            in_token = true;
        }

        if escaped {
            current.push('\\');
        }
        if quote.is_some() {
            return Err("Unclosed quote in command arguments".to_string());
        }
        if in_token {
            args.push(current);
        }
        Ok(Self(args))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&str> {
        self.0.get(index).map(String::as_str)
    }

    pub fn rest(&self) -> &[String] {
        self.0.get(1..).unwrap_or(&[])
    }

    pub fn join(&self, separator: &str) -> String {
        self.0.join(separator)
    }

    pub fn parse_at<T>(&self, index: usize) -> Result<T, String>
    where
        T: std::str::FromStr,
        T::Err: std::fmt::Display,
    {
        self.get(index)
            .ok_or_else(|| format!("Missing argument at position {}", index + 1))?
            .parse()
            .map_err(|err| format!("Invalid argument at position {}: {}", index + 1, err))
    }

    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        self.0.iter()
    }
}

impl From<Vec<String>> for Args {
    fn from(args: Vec<String>) -> Self {
        Self(args)
    }
}

impl AsRef<[String]> for Args {
    fn as_ref(&self) -> &[String] {
        &self.0
    }
}

/// Complete context for command handlers that need parsed arguments and bot access.
pub struct CommandContext<'a> {
    pub message: &'a ChannelMessage,
    pub args: Args,
    pub client: &'a Client,
    pub prefix: &'a str,
}

#[cfg(test)]
mod tests {
    use super::Args;

    #[test]
    fn parses_plain_and_quoted_arguments() {
        let args = Args::parse("play \"hello world\" --volume 80").unwrap();
        assert_eq!(args.as_ref(), &["play", "hello world", "--volume", "80"]);
    }

    #[test]
    fn supports_single_quotes_and_escapes() {
        let args = Args::parse("say 'don\\'t' hello\\ there").unwrap();
        assert_eq!(args.as_ref(), &["say", "don't", "hello there"]);
    }

    #[test]
    fn rejects_an_unclosed_quote() {
        assert!(Args::parse("play \"never ends").is_err());
    }

    #[test]
    fn parses_typed_arguments() {
        let args = Args::parse("80").unwrap();
        assert_eq!(args.parse_at::<u8>(0).unwrap(), 80);
    }
}
