#![forbid(unsafe_code)]
//! Bounded public-only U10 setup, not enrollment or generation-one authority.
//! Operational input only: callers must not retain these records as evidence.
#[cfg(all(feature = "v2-dev-2-proto", not(debug_assertions)))]
compile_error!("PROTO session setup is release-excluded");
#[cfg(feature = "v2-dev-2-proto")]
mod public;
#[cfg(feature = "v2-dev-2-proto")]
pub use public::*;

pub use sigrelay_crypto::login::{AuthPin, SharePin};
