// V2-SCOPE-010: build-time profile, no legacy fallback.
#[cfg(all(feature = "v2-dev-2", feature = "v2-dev-2-proto"))]
compile_error!("wire profiles v2-dev-2 and v2-dev-2-proto are mutually exclusive");
#[cfg(not(any(feature = "v2-dev-2", feature = "v2-dev-2-proto")))]
compile_error!("select exactly one wire profile: v2-dev-2 or v2-dev-2-proto");
mod selected;
pub use selected::{ProfileError, SelectedWireProfile};
