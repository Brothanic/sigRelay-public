//! OS key wrapping for protected stores. There is no fallback key.
pub use sigrelay_store::keys::{KeyError, PlatformKeys};
#[cfg(target_os = "android")]
pub mod android;
