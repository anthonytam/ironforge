//! Shared by ignored live tests. Every future passed to send must issue at most
//! one API GET. Keep automatic retries disabled and count each page separately.
use ironforge::{BlizzardAPIClient, Error, Locale, RateLimiter, Region, WorldOfWarcraftClient};
use std::{env, sync::LazyLock, time::Duration};
use tokio::{
    sync::Mutex,
    time::{Instant, sleep_until},
};

// Only labeled requests participate in the library test binary's audit.
tokio::task_local! { pub(crate) static ENDPOINT: &'static str; }

static LIMITER: LazyLock<RateLimiter> = LazyLock::new(RateLimiter::default);
static BUDGET: Mutex<Budget> = Mutex::const_new(Budget::new(240));

pub fn client(region: Region, locale: Locale) -> WorldOfWarcraftClient {
    application(region, locale).world_of_warcraft()
}

pub fn application(region: Region, locale: Locale) -> BlizzardAPIClient {
    let required = |name| {
        env::var(name)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| panic!("Set {name} before running live tests"))
    };
    BlizzardAPIClient::builder()
        .client_id(required("BLIZZARD_CLIENT_ID"))
        .client_secret(required("BLIZZARD_CLIENT_SECRET"))
        .region(region)
        .locale(locale)
        .rate_limiter(LIMITER.clone())
        .timeout(Duration::from_secs(60))
        .build()
        .unwrap_or_else(|_| panic!("Live client setup failed"))
}

pub struct Budget {
    remaining: usize,
    next: Option<Instant>,
    stopped: bool,
}

impl Budget {
    pub const fn new(remaining: usize) -> Self {
        Self {
            remaining,
            next: None,
            stopped: false,
        }
    }

    pub async fn run<T>(
        &mut self,
        call: impl Future<Output = ironforge::Result<T>>,
    ) -> ironforge::Result<T> {
        assert!(
            !self.stopped,
            "Live run stopped after a quota or authentication failure"
        );
        assert!(self.remaining > 0, "Live request budget exhausted");
        if let Some(next) = self.next {
            sleep_until(next).await;
        }
        self.remaining -= 1;
        let result = call.await;
        self.next = Some(Instant::now() + Duration::from_millis(200));
        self.stopped = matches!(
            &result,
            Err(Error::RateLimitError(_)
                | Error::AuthenticationError(_)
                | Error::AccessTokenFetchError(_)
                | Error::AccessTokenDeserializationError(_)
                | Error::AccessTokenExpiredError(_))
        ) || result.as_ref().is_err_and(|err| {
            err.http()
                .is_some_and(|h| matches!(h.endpoint, ironforge::Endpoint::OAuth))
        });
        result
    }
}

pub async fn send<T>(call: impl Future<Output = ironforge::Result<T>>) -> ironforge::Result<T> {
    // Serializing across tests prevents concurrent bursts and ensures no other
    // request can slip through after a 429.
    BUDGET.lock().await.run(call).await
}

// Keep OAuth response bodies, request URLs and credentials out of public CI logs.
#[allow(dead_code)]
pub async fn checked<T>(endpoint: &str, request: impl Future<Output = ironforge::Result<T>>) -> T {
    let result = send(request).await;
    result.unwrap_or_else(|err| {
        use Error::*;
        let reason = match err {
            AuthenticationError(_) => "authentication rejected",
            AccessTokenFetchError(_)
            | AccessTokenDeserializationError(_)
            | AccessTokenExpiredError(_) => "OAuth token failure",
            DeserializationError(_) => "unexpected response schema",
            RateLimitError(_) => "rate limited",
            NetworkError(_) | RequestTimeoutError(_) => "connection or timeout",
            HttpRequestError(details) => panic!("{endpoint} returned HTTP {}", details.status),
            _ => "API request failed",
        };
        panic!("{endpoint}: {reason}")
    })
}
