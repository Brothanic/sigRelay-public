#![deny(unsafe_op_in_unsafe_fn)]
pub mod bootstrap;
mod exports;
#[cfg(unix)]
pub mod file_lock;
pub mod host;
pub use exports::*;

use std::{
    panic::{catch_unwind, AssertUnwindSafe, UnwindSafe},
    ptr,
};

use zeroize::Zeroizing;

/// Stable coarse call statuses; event outcomes are a separate namespace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AbiStatus {
    Ok = 0,
    InvalidArgument = 1,
    InvalidCanonicalInput = 2,
    OutputTooSmall = 3,
    InternalFailure = 4,
    InvalidHandle = 5,
    Busy = 6,
    Unavailable = 7,
    Rejected = 8,
    Disconnected = 9,
    StreamEnded = 10,
    Unsupported = 11,
    KeyMissing = 12,
    StorageFull = 13,
    Indeterminate = 15,
    KeyRecovery = 16,
    /// A recognized local account format this build cannot open; only explicit Reset
    /// discards it. 14 stays reserved and 17 is the NotPending event outcome.
    FormatResetRequired = 18,
}

impl AbiStatus {
    const fn code(self) -> u32 {
        self as u32
    }
}

#[derive(Clone, Copy)]
struct PointerRange {
    start: usize,
    end: usize,
}

impl PointerRange {
    fn new(pointer: usize, length: usize) -> Option<Self> {
        if length > isize::MAX as usize || (length > 0 && pointer == 0) {
            return None;
        }
        Some(Self {
            start: pointer,
            end: pointer.checked_add(length)?,
        })
    }

    const fn overlaps(self, other: Self) -> bool {
        self.start != self.end
            && other.start != other.end
            && self.start < other.end
            && other.start < self.end
    }
}

#[derive(Clone, Copy)]
struct TypedOperationLimits {
    maximum_input_length: usize,
    required_output_capacity: usize,
}

/// Shared preflight for complete typed native-host operations.
///
/// `required_output_capacity` is the operation-specific maximum selected by
/// the typed export. It is checked before `operation` executes so an output
/// sizing call never runs a random or stateful operation. The input cap is
/// likewise specific to that assigned type.
///
/// Native hosts own crypto composition; this boundary never interprets SRBE.
///
/// # Safety
///
/// The caller must provide readable/writable memory for every non-empty range.
/// This function validates nulls, alignment, checked address arithmetic, and
/// pairwise range overlap before constructing any Rust slice or copying bytes.
unsafe fn invoke_typed_operation<F>(
    input_pointer: *const u8,
    input_length: usize,
    output_pointer: *mut u8,
    output_capacity: usize,
    output_length_pointer: *mut usize,
    limits: TypedOperationLimits,
    operation: F,
) -> u32
where
    F: FnOnce(&[u8]) -> Result<Zeroizing<Vec<u8>>, AbiStatus> + UnwindSafe,
{
    let Some(output_length_range) = checked_output_length_range(output_length_pointer) else {
        return AbiStatus::InvalidArgument.code();
    };
    let input_range = match PointerRange::new(input_pointer as usize, input_length) {
        Some(range) => range,
        None => return AbiStatus::InvalidArgument.code(),
    };
    let output_range = match PointerRange::new(output_pointer as usize, output_capacity) {
        Some(range) => range,
        None => return AbiStatus::InvalidArgument.code(),
    };

    if input_range.overlaps(output_range)
        || input_range.overlaps(output_length_range)
        || output_range.overlaps(output_length_range)
    {
        // An aliased length slot cannot be zeroed without mutating either the
        // foreign input or the caller's output buffer. Reject before touching
        // any region or constructing a Rust reference.
        return AbiStatus::InvalidArgument.code();
    }

    // The length slot is now known to be independently writable according to
    // the caller's contract, and all later failures keep it at zero unless the
    // status is OUTPUT_TOO_SMALL.
    unsafe {
        output_length_pointer.write(0);
    }

    if input_length > limits.maximum_input_length {
        return AbiStatus::InvalidCanonicalInput.code();
    }

    if output_capacity < limits.required_output_capacity {
        unsafe {
            output_length_pointer.write(limits.required_output_capacity);
        }
        return AbiStatus::OutputTooSmall.code();
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        let owned_input = if input_length == 0 {
            Zeroizing::new(Vec::new())
        } else {
            // This is the sole read and sole foreign-to-Rust copy.
            Zeroizing::new(
                unsafe { std::slice::from_raw_parts(input_pointer, input_length) }.to_vec(),
            )
        };
        operation(&owned_input)
    }));

    let output = match result {
        Ok(Ok(output)) => output,
        Ok(Err(status)) => return status.code(),
        Err(_) => return AbiStatus::InternalFailure.code(),
    };

    if output.len() > limits.required_output_capacity {
        return AbiStatus::InternalFailure.code();
    }

    if !output.is_empty() {
        unsafe {
            ptr::copy_nonoverlapping(output.as_ptr(), output_pointer, output.len());
        }
    }
    unsafe {
        output_length_pointer.write(output.len());
    }
    AbiStatus::Ok.code()
}

fn checked_output_length_range(pointer: *mut usize) -> Option<PointerRange> {
    let address = pointer as usize;
    if address == 0 || !pointer.is_aligned() {
        return None;
    }
    PointerRange::new(address, std::mem::size_of::<usize>())
}

#[cfg(test)]
mod tests;
