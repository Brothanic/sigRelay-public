use crate::{
    host::{self, Command, EVENT_CAPACITY},
    *,
};
#[derive(Clone, Copy)]
enum Operation {
    Login,
    Send,
    Retry,
    Refresh,
    AcknowledgeExpired,
    Fetch,
    Subscribe,
    Next,
    HighWater,
    Status,
    Cancel,
    Reconnect,
    Invitation,
    History,
    Pending,
}
impl Operation {
    fn limit(self) -> usize {
        match self {
            Self::Send => 16384,
            Self::History | Self::Pending => 8,
            Self::Retry | Self::Refresh | Self::AcknowledgeExpired => 32,
            Self::Invitation => 65536,
            _ => 0,
        }
    }
    fn command(self, bytes: &[u8]) -> Result<Command<'_>, AbiStatus> {
        let invalid = AbiStatus::InvalidCanonicalInput;
        Ok(match self {
            Self::Send if bytes.is_empty() => return Err(invalid),
            Self::Send => Command::Send(std::str::from_utf8(bytes).map_err(|_| invalid)?),
            Self::Retry => Command::Retry(bytes.try_into().map_err(|_| invalid)?),
            Self::Refresh => Command::Refresh(bytes.try_into().map_err(|_| invalid)?),
            Self::AcknowledgeExpired => {
                Command::AcknowledgeExpired(bytes.try_into().map_err(|_| invalid)?)
            }
            Self::Invitation => Command::Invitation(bytes),
            Self::History => {
                Command::History(u64::from_le_bytes(bytes.try_into().map_err(|_| invalid)?))
            }
            Self::Pending => {
                Command::Pending(u64::from_le_bytes(bytes.try_into().map_err(|_| invalid)?))
            }
            _ if !bytes.is_empty() => return Err(invalid),
            Self::Login => Command::Login,
            Self::Fetch => Command::Fetch,
            Self::Subscribe => Command::Subscribe,
            Self::Next => Command::Next,
            Self::HighWater => Command::HighWater,
            Self::Status => Command::Status,
            Self::Cancel => Command::Cancel,
            Self::Reconnect => Command::Reconnect,
        })
    }
}
macro_rules! export {
    ($name:ident, $op:ident) => {
        /// Execute one typed operation. See include/sigrelay.h for memory and threading rules.
        /// # Safety
        /// Each nonempty foreign range must be valid for its stated access for the call.
        #[no_mangle]
        pub unsafe extern "C" fn $name(
            handle: u64,
            input: *const u8,
            input_len: usize,
            output: *mut u8,
            capacity: usize,
            written: *mut usize,
        ) -> u32 {
            // SAFETY: the caller owns all foreign memory; invoke validates numeric ranges
            // and aliases before constructing slices. Only owned bytes reach Host.
            unsafe {
                invoke_typed_operation(
                    input,
                    input_len,
                    output,
                    capacity,
                    written,
                    TypedOperationLimits {
                        maximum_input_length: Operation::$op.limit(),
                        required_output_capacity: EVENT_CAPACITY,
                    },
                    |bytes| host::execute(handle, Operation::$op.command(bytes)?),
                )
            }
        }
    };
}
export!(sigrelay_v2dev_abi_v1_login, Login);
export!(sigrelay_v2dev_abi_v1_send, Send);
export!(sigrelay_v2dev_abi_v1_retry, Retry);
export!(sigrelay_v2dev_abi_v1_refresh, Refresh);
export!(
    sigrelay_v2dev_abi_v1_acknowledge_expired,
    AcknowledgeExpired
);
export!(sigrelay_v2dev_abi_v1_fetch, Fetch);
export!(sigrelay_v2dev_abi_v1_subscribe, Subscribe);
export!(sigrelay_v2dev_abi_v1_next, Next);
export!(sigrelay_v2dev_abi_v1_high_water, HighWater);
export!(sigrelay_v2dev_abi_v1_status, Status);
export!(sigrelay_v2dev_abi_v1_cancel, Cancel);
export!(sigrelay_v2dev_abi_v1_reconnect, Reconnect);
export!(sigrelay_v2dev_abi_v1_invitation, Invitation);
export!(sigrelay_v2dev_abi_v1_history, History);
export!(sigrelay_v2dev_abi_v1_pending, Pending);
#[no_mangle]
pub extern "C" fn sigrelay_v2dev_abi_v1_close(handle: u64) -> u32 {
    match catch_unwind(|| host::close(handle)) {
        Ok(Ok(())) => AbiStatus::Ok.code(),
        Ok(Err(e)) => e.code(),
        Err(_) => AbiStatus::InternalFailure.code(),
    }
}

/// Native-only factory: action 0=open, 1=create, 2=reset. Exact 8-byte LE handle.
/// # Safety
/// Same memory contract as the other byte-buffer exports, with capacity 8.
#[no_mangle]
pub unsafe extern "C" fn sigrelay_v2dev_abi_v1_provision(
    action: u64,
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    capacity: usize,
    written: *mut usize,
) -> u32 {
    // SAFETY: caller owns the foreign ranges; preflight validates ranges and aliases.
    unsafe {
        invoke_typed_operation(
            input,
            input_len,
            output,
            capacity,
            written,
            TypedOperationLimits {
                maximum_input_length: 0,
                required_output_capacity: 8,
            },
            |bytes| {
                if !bytes.is_empty() {
                    return Err(AbiStatus::InvalidCanonicalInput);
                }
                crate::bootstrap::run(action)
            },
        )
    }
}
