#![cfg(feature = "v2-dev-2-proto")]

use sigrelay_wire::{ProfileError, SelectedWireProfile};

// Reuse the same public acceptance cases; the distinct test target lets the
// gate reconcile results from two feature builds without duplicate test IDs.
#[path = "../src/profile/selected/tests.rs"]
mod tests;
