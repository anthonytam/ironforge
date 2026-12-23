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
    pub(super) async fn admit_request(&self) -> Result<String, BlizzardAPIClientError> {
        let mut history = self.rate_limiter.0.lock().await;
        if let Some(deadline) = next_slot(&history) {
            if deadline > Instant::now() {
                sleep_until(deadline).await;
            }
        }
        // OAuth uses a separate endpoint. Refresh after a potentially long wait.
        let token = self.access_token().await?;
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
