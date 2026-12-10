use core::marker::PhantomData;

use crate::Error;

macro_rules! fixed_nonzero_bytes {
    ($name:ident, $length:expr) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub struct $name<K> {
            bytes: [u8; $length],
            namespace: PhantomData<fn() -> K>,
        }

        impl<K> $name<K> {
            pub const ENCODED_LEN: usize = $length;

            pub fn new(bytes: [u8; $length]) -> Result<Self, Error> {
                if bytes.iter().all(|byte| *byte == 0) {
                    return Err(Error::AllZeroValue);
                }

                Ok(Self {
                    bytes,
                    namespace: PhantomData,
                })
            }

            pub fn parse_exact(input: &[u8]) -> Result<Self, Error> {
                let bytes: [u8; $length] = input.try_into().map_err(|_| Error::WrongLength {
                    expected: $length,
                    actual: input.len(),
                })?;
                Self::new(bytes)
            }

            pub const fn as_bytes(&self) -> &[u8; $length] {
                &self.bytes
            }

            pub const fn into_bytes(self) -> [u8; $length] {
                self.bytes
            }
        }
    };
}

fixed_nonzero_bytes!(Id, 32);
fixed_nonzero_bytes!(Nonce, 32);
fixed_nonzero_bytes!(Digest, 48);

/// Exact-width X-Wing public-key octets at the canonical-codec boundary.
///
/// This type deliberately proves only byte width and preservation. Mathematical
/// and component validation belongs to the separately reviewed provider layer;
/// constructing this value does not claim that the octets are a valid X-Wing
/// public key.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct XWingPublicKeyBytes {
    bytes: [u8; Self::ENCODED_LEN],
}

impl XWingPublicKeyBytes {
    pub const ENCODED_LEN: usize = 1216;

    pub const fn from_unvalidated_bytes(bytes: [u8; Self::ENCODED_LEN]) -> Self {
        Self { bytes }
    }

    pub fn parse_exact(input: &[u8]) -> Result<Self, Error> {
        let bytes = input.try_into().map_err(|_| Error::WrongLength {
            expected: Self::ENCODED_LEN,
            actual: input.len(),
        })?;
        Ok(Self::from_unvalidated_bytes(bytes))
    }

    pub const fn as_bytes(&self) -> &[u8; Self::ENCODED_LEN] {
        &self.bytes
    }

    pub const fn into_bytes(self) -> [u8; Self::ENCODED_LEN] {
        self.bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Generation<K> {
    value: u64,
    namespace: PhantomData<fn() -> K>,
}

impl<K> Generation<K> {
    pub const ENCODED_LEN: usize = 8;

    pub fn new(value: u64) -> Result<Self, Error> {
        if value == 0 {
            return Err(Error::AllZeroValue);
        }

        Ok(Self {
            value,
            namespace: PhantomData,
        })
    }

    pub const fn initial() -> Self {
        Self {
            value: 1,
            namespace: PhantomData,
        }
    }

    pub const fn get(self) -> u64 {
        self.value
    }

    pub const fn encode(self) -> [u8; 8] {
        self.value.to_be_bytes()
    }

    pub fn parse_exact(input: &[u8]) -> Result<Self, Error> {
        let bytes: [u8; 8] = input.try_into().map_err(|_| Error::WrongLength {
            expected: Self::ENCODED_LEN,
            actual: input.len(),
        })?;
        Self::new(u64::from_be_bytes(bytes))
    }

    pub fn checked_successor(self) -> Result<Self, Error> {
        self.value
            .checked_add(1)
            .ok_or(Error::GenerationExhausted)
            .and_then(Self::new)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TimestampMs<K> {
    value: u64,
    namespace: PhantomData<fn() -> K>,
}

impl<K> TimestampMs<K> {
    pub const ENCODED_LEN: usize = 8;

    pub const fn new(value: u64) -> Self {
        Self {
            value,
            namespace: PhantomData,
        }
    }

    pub const fn get(&self) -> u64 {
        self.value
    }

    pub const fn encode(&self) -> [u8; 8] {
        self.value.to_be_bytes()
    }

    pub fn parse_exact(input: &[u8]) -> Result<Self, Error> {
        let bytes: [u8; 8] = input.try_into().map_err(|_| Error::WrongLength {
            expected: Self::ENCODED_LEN,
            actual: input.len(),
        })?;
        Ok(Self::new(u64::from_be_bytes(bytes)))
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::string_slice,
        clippy::arithmetic_side_effects,
        reason = "production panic restrictions do not apply to tests"
    )]
    use super::*;

    #[derive(Debug, Eq, PartialEq)]
    enum AccountIdNamespace {}
    #[derive(Debug, Eq, PartialEq)]
    enum RelationshipIdNamespace {}
    #[derive(Debug, Eq, PartialEq)]
    enum EpochGenerationNamespace {}
    #[derive(Debug, Eq, PartialEq)]
    enum IssuedAtNamespace {}
    #[derive(Debug, Eq, PartialEq)]
    enum ExpiresAtNamespace {}

    #[test]
    fn typed_values_require_exact_nonzero_bytes() {
        assert_eq!(
            Id::<AccountIdNamespace>::parse_exact(&[7; 31]),
            Err(Error::WrongLength {
                expected: 32,
                actual: 31
            })
        );
        assert_eq!(
            Id::<AccountIdNamespace>::new([0; 32]),
            Err(Error::AllZeroValue)
        );
        assert_eq!(
            Digest::<AccountIdNamespace>::new([0; 48]),
            Err(Error::AllZeroValue)
        );
        assert_eq!(
            Nonce::<AccountIdNamespace>::new([0; 32]),
            Err(Error::AllZeroValue)
        );
    }

    #[test]
    fn namespaces_remain_distinct_rust_types() {
        let account = Id::<AccountIdNamespace>::new([1; 32]).unwrap();
        let relationship = Id::<RelationshipIdNamespace>::parse_exact(account.as_bytes()).unwrap();

        assert_eq!(account.as_bytes(), relationship.as_bytes());
        assert_ne!(
            core::any::TypeId::of::<Id<AccountIdNamespace>>(),
            core::any::TypeId::of::<Id<RelationshipIdNamespace>>()
        );
    }

    #[test]
    fn generation_rejects_zero_and_wrap() {
        assert_eq!(
            Generation::<EpochGenerationNamespace>::new(0),
            Err(Error::AllZeroValue)
        );
        assert_eq!(
            Generation::<EpochGenerationNamespace>::new(u64::MAX)
                .unwrap()
                .checked_successor(),
            Err(Error::GenerationExhausted)
        );
        assert_eq!(
            Generation::<EpochGenerationNamespace>::initial()
                .checked_successor()
                .unwrap()
                .get(),
            2
        );
    }

    #[test]
    fn timestamp_namespaces_remain_distinct_and_round_trip_u64() {
        let issued = TimestampMs::<IssuedAtNamespace>::new(1_900_000_000_000);
        let expires = TimestampMs::<ExpiresAtNamespace>::parse_exact(&issued.encode()).unwrap();

        assert_eq!(issued.get(), expires.get());
        assert_ne!(
            core::any::TypeId::of::<TimestampMs<IssuedAtNamespace>>(),
            core::any::TypeId::of::<TimestampMs<ExpiresAtNamespace>>()
        );
        assert_eq!(
            TimestampMs::<IssuedAtNamespace>::parse_exact(&[0; 7]),
            Err(Error::WrongLength {
                expected: 8,
                actual: 7,
            })
        );
    }
}
