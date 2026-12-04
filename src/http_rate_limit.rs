use std::time::{Duration, Instant};

use dashmap::DashMap;
use reqwest::StatusCode;
use serde_json::Value;

/// Shared Discord rate-limit state for a route bucket.
#[derive(Debug, Clone, Default)]
struct RateLimitState {
    remaining: Option<u64>,
    reset_at: Option<Instant>,
}

/// Error returned when Discord rejects a request because of rate limiting.
#[derive(Debug)]
pub struct RateLimitError {
    pub bucket: String,
    pub status: StatusCode,
    pub retry_after: Option<Duration>,
    pub body: Option<String>,
}

impl std::fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.retry_after, self.body.as_deref()) {
            (Some(delay), Some(body)) => write!(
                f,
                "Discord rate limited '{}' for {:.3}s: {}",
                self.bucket,
                delay.as_secs_f64(),
                body
            ),
            (Some(delay), None) => write!(
                f,
                "Discord rate limited '{}' for {:.3}s",
                self.bucket,
                delay.as_secs_f64()
            ),
            _ => write!(f, "Discord rate limited '{}'", self.bucket),
        }
    }
}

impl std::error::Error for RateLimitError {}

/// Concurrent, per-bucket rate-limit tracker.
#[derive(Debug, Clone, Default)]
pub struct RateLimiter {
    buckets: std::sync::Arc<DashMap<String, RateLimitState>>,
}

impl RateLimiter {
    pub fn bucket_key(endpoint: &str) -> String {
        let mut parts = endpoint.split('/');
        match (parts.next(), parts.next()) {
            (Some(major), Some(id))
                if matches!(major, "channels" | "guilds" | "webhooks" | "interactions") =>
            {
                format!("{}/{}", major, id)
            }
            (Some(major), _) => major.to_string(),
            _ => endpoint.to_string(),
        }
    }

    pub async fn wait_for_bucket(&self, endpoint: &str) {
        let bucket = Self::bucket_key(endpoint);
        let reset_at = self.buckets.get(&bucket).and_then(|state| state.reset_at);
        if let Some(reset_at) = reset_at {
            let now = Instant::now();
            if reset_at > now {
                tokio::time::sleep(reset_at.duration_since(now)).await;
            }
        }
    }

    pub fn update_from_headers(&self, endpoint: &str, headers: &reqwest::header::HeaderMap) {
        let bucket = Self::bucket_key(endpoint);
        let mut state = self.buckets.entry(bucket).or_default();
        if let Some(remaining) = headers
            .get("x-ratelimit-remaining")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
        {
            state.remaining = Some(remaining);
        }
        if let Some(reset_after) = headers
            .get("x-ratelimit-reset-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<f64>().ok())
        {
            state.reset_at = Some(Instant::now() + Duration::from_secs_f64(reset_after.max(0.0)));
        }
    }

    /// Parse a Discord 429 retry delay from either headers or the JSON body.
    pub fn retry_delay(
        headers: &reqwest::header::HeaderMap,
        body: Option<&[u8]>,
    ) -> Option<Duration> {
        if let Some(retry_after) = headers
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<f64>().ok())
        {
            return Some(Duration::from_secs_f64(retry_after.max(0.0)));
        }

        body.and_then(|body| serde_json::from_slice::<Value>(body).ok())
            .and_then(|value| value.get("retry_after").cloned())
            .and_then(|value| value.as_f64())
            .map(|retry_after| Duration::from_secs_f64(retry_after.max(0.0)))
    }

    pub fn record_retry(&self, endpoint: &str, retry_after: Option<Duration>) {
        if let Some(retry_after) = retry_after {
            self.buckets
                .entry(Self::bucket_key(endpoint))
                .or_default()
                .reset_at = Some(Instant::now() + retry_after);
        }
    }

    pub fn should_wait_before_send(&self, endpoint: &str) -> Option<Duration> {
        let bucket = Self::bucket_key(endpoint);
        let state = self.buckets.get(&bucket)?;
        let remaining = state.remaining?;
        let reset_at = state.reset_at?;
        let now = Instant::now();
        if remaining == 0 && reset_at > now {
            Some(reset_at.duration_since(now))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use reqwest::header::{HeaderMap, HeaderValue};

    use super::{RateLimitError, RateLimiter};

    #[test]
    fn bucket_key_uses_supported_major_parameters() {
        assert_eq!(
            RateLimiter::bucket_key("channels/123/messages/456/reactions/%F0%9F%91%8D/@me"),
            "channels/123"
        );
        assert_eq!(
            RateLimiter::bucket_key("guilds/987/members/42"),
            "guilds/987"
        );
        assert_eq!(
            RateLimiter::bucket_key("applications/7/commands"),
            "applications"
        );
    }

    #[test]
    fn parses_retry_after_from_headers_and_json_body() {
        let mut headers = HeaderMap::new();
        headers.insert("retry-after", HeaderValue::from_static("0.5"));
        assert_eq!(
            RateLimiter::retry_delay(&headers, None),
            Some(Duration::from_millis(500))
        );

        let body = b"{\"message\":\"too many requests\",\"retry_after\":1.25}";
        assert_eq!(
            RateLimiter::retry_delay(&HeaderMap::new(), Some(body)),
            Some(Duration::from_millis(1250))
        );
    }

    #[test]
    fn pre_waits_only_when_bucket_is_exhausted_and_not_reset() {
        let mut headers = HeaderMap::new();
        headers.insert("x-ratelimit-remaining", HeaderValue::from_static("0"));
        headers.insert("x-ratelimit-reset-after", HeaderValue::from_static("0.05"));

        let limiter = RateLimiter::default();
        limiter.update_from_headers("channels/1/messages", &headers);

        assert!(limiter
            .should_wait_before_send("channels/1/messages")
            .is_some());
    }

    #[test]
    fn rate_limit_error_reports_delay_and_body() {
        let error = RateLimitError {
            bucket: "channels/1".to_string(),
            status: reqwest::StatusCode::TOO_MANY_REQUESTS,
            retry_after: Some(Duration::from_millis(25)),
            body: Some("too fast".to_string()),
        };
        let message = error.to_string();
        assert!(message.contains("channels/1"));
        assert!(message.contains("0.025s"));
        assert!(message.contains("too fast"));
    }
}
