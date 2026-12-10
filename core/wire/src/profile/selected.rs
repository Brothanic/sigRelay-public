//! Strict V2-VER-001/002 boundary for new codecs. No negotiation or legacy fallback.
//! Development environment literals: manager technical decision in docs/decisions.md
//! (2026-11-10, OQ-1 delegation); no deployment or registry authority.

/// A mismatch at the profile boundary. All inputs here are public wire metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileError {
    Tuple,
    Environment,
    RelayNamespace,
}

/// The one profile selected at compile time (V2-SCOPE-010/011/015).
///
/// Environment and namespace values below are local development defaults, not
/// additional spec registry assignments or production deployment identities.
/// No runtime constructor can create the other profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectedWireProfile(());

impl SelectedWireProfile {
    pub const SELECTED: Self = Self(());

    #[cfg(feature = "v2-dev-2-proto")]
    pub const NAME: &'static str = "V2_DEV_2_PROTO";
    #[cfg(not(feature = "v2-dev-2-proto"))]
    pub const NAME: &'static str = "V2_DEV_2";

    #[cfg(feature = "v2-dev-2-proto")]
    pub const TUPLE: [u8; 8] = [0x00, 0x01, 0x80, 0x04, 0x80, 0x03, 0x00, 0x01];
    #[cfg(not(feature = "v2-dev-2-proto"))]
    pub const TUPLE: [u8; 8] = [0x00, 0x01, 0x00, 0x03, 0x80, 0x03, 0x00, 0x01];

    #[cfg(feature = "v2-dev-2-proto")]
    pub const ENVIRONMENT_ID: [u8; 32] = *b"sigrelay-dev-2-proto------------";
    #[cfg(not(feature = "v2-dev-2-proto"))]
    pub const ENVIRONMENT_ID: [u8; 32] = *b"sigrelay-dev-2-main-------------";

    #[cfg(feature = "v2-dev-2-proto")]
    pub const RELAY_NAMESPACE: &'static str = "sigrelay-local-v2-dev-2-proto";
    #[cfg(not(feature = "v2-dev-2-proto"))]
    pub const RELAY_NAMESPACE: &'static str = "sigrelay-local-v2-dev-2";

    pub fn parse_tuple(input: &[u8]) -> Result<Self, ProfileError> {
        if input != Self::TUPLE {
            return Err(ProfileError::Tuple);
        }
        Ok(Self::SELECTED)
    }

    /// Validate public profile metadata before any session/container processing.
    /// Namespace comparison is exact: no prefix, case or path normalization.
    pub fn validate_boundary(
        tuple: &[u8],
        environment_id: &[u8],
        relay_namespace: &str,
    ) -> Result<Self, ProfileError> {
        let selected = Self::parse_tuple(tuple)?;
        if environment_id != Self::ENVIRONMENT_ID {
            return Err(ProfileError::Environment);
        }
        if relay_namespace != Self::RELAY_NAMESPACE {
            return Err(ProfileError::RelayNamespace);
        }
        Ok(selected)
    }
}

#[cfg(test)]
mod tests;
