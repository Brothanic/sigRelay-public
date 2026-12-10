//! Local PROTO diagnostics only. Fixed stages, no header-time or skew buckets.
use super::*;

pub(crate) fn event(stage: u32, error: E) -> Result<Zeroizing<Vec<u8>>, E> {
    let mut event = Event::simple(EventKind::LoginDiagnostic, Outcome::Rejected);
    // Fixed status/stage in numeric position slots; id and text stay zero/empty.
    event.flags = 8;
    event.position.seq = u64::from(stage);
    event.position.ordinal = u64::from(error as u32);
    event.encode()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "fixed public diagnostic record")]
    use super::*;
    #[test]
    fn network_app_login_diagnostic_is_fixed_and_empty() {
        let bytes = event(10, E::Rejected).unwrap();
        assert!(bytes.len() == 64);
        assert!(bytes.get(8..40).is_some_and(|b| b.iter().all(|v| *v == 0)));
        assert!(bytes.get(40..48) == Some(10u64.to_le_bytes().as_slice()));
        assert!(bytes.get(48..56) == Some(8u64.to_le_bytes().as_slice()));
        assert!(bytes.get(56..60) == Some(0u32.to_le_bytes().as_slice()));
        assert!(bytes.get(60..64) == Some(8u32.to_le_bytes().as_slice()));
    }
}
