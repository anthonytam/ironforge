//! Manual only. Keep large snapshots out of scheduled jobs and never
//! retain the first in memory while downloading the second.
#[path = "retail/auctions.rs"]
mod auctions;
#[cfg(any(feature = "wow-classic", feature = "wow-forever"))]
#[path = "editions/auctions.rs"]
mod editions;
mod support;

#[path = "editions/conditional.rs"]
mod conditional;
