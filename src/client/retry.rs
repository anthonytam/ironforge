use super::{BlizzardAPIClient, BlizzardAPIClientError};
use reqwest::{RequestBuilder, Response, StatusCode, header::RETRY_AFTER};
use std::time::{Duration, SystemTime};

/// Retries are disabled by default. Each additional API GET consumes quota.
/// The budget includes at most one token refresh following a 401.
#[derive(Clone, Copy, Debug, Default)]
pub struct RetryPolicy {
    retries: u32,
    initial: Duration,
    maximum: Duration,
}

impl RetryPolicy {
    /// Three retries with full jitter starting at 500 ms and capped at 15 s.
    pub fn exponential() -> Self {
        Self {
            retries: 3,
            initial: Duration::from_millis(500),
            maximum: Duration::from_secs(15),
        }
    }

    pub fn max_retries(mut self, count: u32) -> Self {
        self.retries = count;
        self
    }
    pub fn initial_delay(mut self, delay: Duration) -> Self {
        self.initial = delay;
        self
    }
    pub fn max_delay(mut self, delay: Duration) -> Self {
        self.maximum = delay;
        self
    }

    fn delay(&self, attempt: u32, retry_after: Option<&str>) -> Option<Duration> {
        // Never retry sooner than requested. If the server asks for more than
        // the configured maximum, return the response to the caller.
        if let Some(delay) = retry_after.and_then(parse_retry_after) {
            return (delay <= self.maximum).then_some(delay);
        }
        let upper = self
            .initial
            .saturating_mul(1 << attempt.min(31))
            .min(self.maximum);
        Some(upper.mul_f64(fastrand::f64()))
    }
}

pub(super) fn parse_retry_after(value: &str) -> Option<Duration> {
    if let Ok(seconds) = value.trim().parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    httpdate::parse_http_date(value)
        .ok()
        .map(|date| date.duration_since(SystemTime::now()).unwrap_or_default())
}

impl BlizzardAPIClient {
    pub(super) async fn send_attempts(
        &self,
        request: RequestBuilder,
        user: Option<&super::UserToken>,
    ) -> Result<reqwest::Result<Response>, BlizzardAPIClientError> {
        let mut attempt = 0;
        let mut refreshed = false;
        loop {
            let next = request.try_clone().ok_or_else(|| {
                BlizzardAPIClientError::ConfigurationError("Invalid API GET request".into())
            })?;
            let token = self.admit_request(user).await?;
            let result = next.bearer_auth(&token).send().await;
            if attempt >= self.retry_policy.retries {
                return Ok(result);
            }
            let delay = match &result {
                Ok(r) if r.status() == StatusCode::UNAUTHORIZED && user.is_none() && !refreshed => {
                    self.invalidate_token(&token).await;
                    refreshed = true;
                    Some(Duration::ZERO)
                }
                Ok(r)
                    if r.status() == StatusCode::TOO_MANY_REQUESTS
                        || r.status().is_server_error() =>
                {
                    self.retry_policy.delay(
                        attempt,
                        r.headers().get(RETRY_AFTER).and_then(|v| v.to_str().ok()),
                    )
                }
                Err(e) if e.is_connect() || e.is_timeout() => {
                    self.retry_policy.delay(attempt, None)
                }
                _ => None,
            };
            let Some(delay) = delay else {
                return Ok(result);
            };
            drop(result);
            attempt += 1;
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn respects_server_delays_and_caps_backoff() {
        let policy = RetryPolicy::exponential();
        assert_eq!(policy.delay(0, Some("12")), Some(Duration::from_secs(12)));
        assert_eq!(policy.delay(0, Some("16")), None);
        assert_eq!(
            policy.delay(0, Some("Wed, 21 Oct 2015 07:28:00 GMT")),
            Some(Duration::ZERO)
        );
        assert!(policy.delay(90, None).unwrap() <= Duration::from_secs(15));
    }
}
