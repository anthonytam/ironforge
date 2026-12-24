use super::{BlizzardAPIClient, BlizzardAPIClientError};
use std::{collections::VecDeque, sync::Arc, time::Duration};
use tokio::{
    sync::Mutex,
    time::{Instant, sleep_until},
};

const SECOND: Duration = Duration::from_secs(1);
const HOUR: Duration = Duration::from_secs(3600);

/// Rolling limits of 100 API requests per second and 36,000 per hour.
/// Client clones share this queue. Pass clones of the same limiter to separate
/// builders when using one application across multiple regions in a process.
#[derive(Debug, Default, Clone)]
pub struct RateLimiter(Arc<Mutex<VecDeque<Instant>>>);

fn next_slot(history: &VecDeque<Instant>) -> Option<Instant> {
    [(100, SECOND), (36_000, HOUR)]
        .into_iter()
        .filter_map(|(limit, window)| {
            let index = history.len().checked_sub(limit)?;
            Some(history[index] + window)
        })
        .max()
}

impl BlizzardAPIClient {
    // Serialize admission only. Waiting in FIFO order prevents a thundering
    // herd, and cancellation while waiting consumes no quota.
    pub(super) async fn admit_request(
        &self,
        user: Option<&super::UserToken>,
    ) -> Result<String, BlizzardAPIClientError> {
        let mut history = self.rate_limiter.0.lock().await;
        if let Some(deadline) = next_slot(&history)
            && deadline > Instant::now()
        {
            sleep_until(deadline).await;
        }
        // OAuth uses a separate endpoint. Refresh after a potentially long wait.
        let token = match user {
            Some(grant) if grant.remaining().is_zero() => {
                return Err(BlizzardAPIClientError::AccessTokenExpiredError(
                    "User grant expired".into(),
                ));
            }
            Some(grant) => grant.secret().to_owned(),
            None => self.access_token().await?,
        };
        let now = Instant::now();
        while history
            .front()
            .is_some_and(|t| now.duration_since(*t) >= HOUR)
        {
            history.pop_front();
        }
        history.push_back(now);
        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolling_limits_allow_bursts_then_wait_for_the_oldest_slot() {
        let start = Instant::now();
        let mut history = VecDeque::new();
        for n in 0..36_000 {
            let now = start + SECOND * (n / 100);
            assert!(next_slot(&history).is_none_or(|slot| slot <= now));
            history.push_back(now);
            if n % 100 == 99 && n < 35_999 {
                assert_eq!(next_slot(&history), Some(now + SECOND));
            }
        }
        assert_eq!(next_slot(&history), Some(start + HOUR));
    }
}
