//! Manual only. Keep both large snapshots out of scheduled jobs and never
//! retain the first in memory while downloading the second.
#[path = "retail/auctions.rs"]
mod auctions;
mod support;
