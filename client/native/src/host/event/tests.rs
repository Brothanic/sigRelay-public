#![allow(clippy::unwrap_used, reason = "fixed public C ABI fixture")]
use super::{EventKind, Outcome};

fn header_values(tag: &str) -> Vec<(&'static str, u32)> {
    let header = include_str!("../../../../../core/ffi/include/sigrelay.h");
    let (_, tail) = header.split_once(tag).unwrap();
    let (_, tail) = tail.split_once('{').unwrap();
    let (body, _) = tail.split_once('}').unwrap();
    body.split(',')
        .map(|entry| {
            let (name, value) = entry.split_once('=').unwrap();
            (name.trim(), value.trim().parse().unwrap())
        })
        .collect()
}

// Generate the checked entries from the same arms that enforce exhaustiveness.
macro_rules! enum_values {
    ($kind:ident { $($(#[$attr:meta])* $variant:ident => $name:literal),+ $(,)? }) => {{
        let header_name = |value| match value {
            $($(#[$attr])* $kind::$variant => $name,)+
        };
        [
            $($(#[$attr])* (header_name($kind::$variant), $kind::$variant as u32),)+
        ]
    }};
}

#[test]
fn c_header_event_enums_match_rust() {
    let event_kinds = enum_values!(EventKind {
        State => "SR_STATE",
        Send => "SR_SEND",
        Message => "SR_MESSAGE",
        Receive => "SR_RECEIVE",
        Idle => "SR_IDLE",
        Invitation => "SR_INVITATION",
        Gap => "SR_GAP",
        #[cfg(feature = "proto-network-app")]
        LoginDiagnostic => "SR_LOGIN_DIAGNOSTIC",
    });
    let header_only_kinds = [
        // The header includes the feature-specific kind in every build.
        #[cfg(not(feature = "proto-network-app"))]
        ("SR_LOGIN_DIAGNOSTIC", 8),
    ];
    assert_eq!(
        header_values("enum sigrelay_event_kind"),
        event_kinds
            .into_iter()
            .chain(header_only_kinds)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        header_values("enum sigrelay_outcome"),
        enum_values!(Outcome {
            None => "SR_NONE",
            Pending => "SR_PENDING",
            Admitted => "SR_ADMITTED",
            StaleRefresh => "SR_STALE_REFRESH",
            TryLater => "SR_TRY_LATER",
            Rejected => "SR_OUTCOME_REJECTED",
            Processed => "SR_PROCESSED",
            Duplicate => "SR_DUPLICATE",
            Conflict => "SR_CONFLICT",
            Expired => "SR_EXPIRED",
            InvitationValid => "SR_INVITATION_VALID",
            InvitationMiss => "SR_INVITATION_MISS",
            Integrity => "SR_INTEGRITY",
            NotPending => "SR_NOT_PENDING",
        })
    );
}
