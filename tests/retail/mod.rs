//! Bounded live probes. Preserve endpoint labels while keeping player details,
//! URLs, response bodies and grant information out of test failures.
use super::support::{ENDPOINT, send};
use ironforge::Error;
use std::collections::BTreeSet;

mod game_data;
mod profiles;

#[derive(Default)]
struct Report {
    attempted: BTreeSet<&'static str>,
    failures: Vec<String>,
    missing: Vec<&'static str>,
}

impl Report {
    async fn read<T>(
        &mut self,
        label: &'static str,
        call: impl Future<Output = ironforge::Result<T>>,
    ) -> Option<T> {
        self.sample(label, call, false).await
    }

    // Some character documents exist only when that character has matching progress.
    async fn sample<T>(
        &mut self,
        label: &'static str,
        call: impl Future<Output = ironforge::Result<T>>,
        allow_missing: bool,
    ) -> Option<T> {
        assert!(self.attempted.insert(label), "duplicate route {label}");
        match ENDPOINT.scope(label, send(call)).await {
            Ok(value) => Some(value),
            Err(Error::EndpointNotFoundError(_)) if allow_missing => {
                self.missing.push(label);
                None
            }
            Err(err) => {
                let reason = match err.http() {
                    Some(details) => format!("HTTP {}", details.status),
                    None if matches!(err, Error::DeserializationError(_)) => {
                        "response schema".into()
                    }
                    None => "transport or authentication".into(),
                };
                self.failures.push(format!("{label} ({reason})"));
                None
            }
        }
    }

    fn finish(self, expected: usize) {
        assert!(
            self.failures.is_empty() && self.attempted.len() == expected,
            "attempted {} of {expected} routes, failures {:?}. Check empty discovery indexes for unattempted routes.",
            self.attempted.len(),
            self.failures
        );
        eprintln!(
            "Verified {} of {expected} live routes, unavailable on sample (404) {:?}",
            expected - self.missing.len(),
            self.missing
        );
    }
}

#[tokio::test]
async fn optional_profiles_only_tolerate_missing_records() {
    let missing = || async {
        Err::<(), _>(Error::EndpointNotFoundError(ironforge::HttpError {
            status: 404,
            endpoint: ironforge::Endpoint::Api("/private-example".into()),
            retry_after: None,
        }))
    };
    let mut report = Report::default();
    report.sample("optional", missing(), true).await;
    report.read("required", missing()).await;
    report
        .sample(
            "invalid",
            async { Err::<(), _>(Error::DeserializationError("private-example".into())) },
            true,
        )
        .await;
    assert_eq!(report.missing, ["optional"]);
    assert_eq!(
        report.failures,
        ["required (HTTP 404)", "invalid (response schema)"]
    );
}
