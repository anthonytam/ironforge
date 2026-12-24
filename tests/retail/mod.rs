//! Bounded live probes. Preserve endpoint labels while keeping player details,
//! URLs, response bodies and grant information out of test failures.
use crate::support::send;
use ironforge::Error;
use std::collections::BTreeSet;

mod game_data;

#[derive(Default)]
struct Report {
    attempted: BTreeSet<&'static str>,
    failures: Vec<String>,
}

impl Report {
    async fn read<T>(
        &mut self,
        label: &'static str,
        call: impl Future<Output = ironforge::Result<T>>,
    ) -> Option<T> {
        assert!(self.attempted.insert(label), "duplicate route {label}");
        match send(call).await {
            Ok(value) => Some(value),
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
        eprintln!("Verified {expected} live routes");
    }
}
