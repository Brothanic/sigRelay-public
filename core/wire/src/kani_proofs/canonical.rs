use super::{bounded_input, cover_widths, prove_wrong_width, MAX_INPUT};
use crate::{Digest, Generation, Id, Nonce, TimestampMs, XWingPublicKeyBytes};

macro_rules! nonzero_bytes_proof {
    ($proof:ident, $value:ident, $width:literal, $unwind:literal) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        fn $proof() {
            let bytes: [u8; MAX_INPUT] = kani::any();
            let input = bounded_input(&bytes);
            let result = $value::<()>::parse_exact(input);
            assert_eq!(
                result.is_ok(),
                input.len() == $width && input != [0; $width]
            );
            if let Ok(value) = result {
                assert!(value.as_bytes().as_slice() == input);
            }
            let accepted = result.is_ok();
            cover_widths::<$width>(input.len(), accepted);
            kani::cover!(accepted, "nonzero exact width accepted");
            kani::cover!(
                input == [0; $width] && !accepted,
                "all-zero exact width rejected"
            );

            let valid_bytes: [u8; $width] = kani::any();
            if valid_bytes != [0; $width] {
                assert!(matches!($value::<()>::new(valid_bytes), Ok(value)
                    if value.into_bytes() == valid_bytes
                        && $value::<()>::parse_exact(&value.into_bytes()) == Ok(value)));
            }
        }
    };
}

nonzero_bytes_proof!(id, Id, 32, 33);
nonzero_bytes_proof!(nonce, Nonce, 32, 33);
nonzero_bytes_proof!(digest, Digest, 48, 49);

#[kani::proof]
#[kani::unwind(2)]
fn xwing_public_key_bytes_wrong_width() {
    prove_wrong_width::<1216>(|input| XWingPublicKeyBytes::parse_exact(input).is_ok());
}

#[kani::proof]
#[kani::unwind(2)]
fn xwing_public_key_bytes() {
    const WIDTH: usize = 1216;
    let input: [u8; WIDTH] = kani::any();
    let result = XWingPublicKeyBytes::parse_exact(&input);
    assert!(result.is_ok());
    let index = usize::from(kani::any::<u16>());
    if let Ok(value) = result {
        if index < WIDTH {
            assert_eq!(value.as_bytes()[index], input[index]);
        }
    }
    kani::cover!(result.is_ok(), "exact width accepted");
    kani::cover!(
        XWingPublicKeyBytes::parse_exact(&[0; WIDTH]).is_ok(),
        "opaque zero bytes accepted"
    );

    let valid_bytes: [u8; WIDTH] = kani::any();
    let value = XWingPublicKeyBytes::from_unvalidated_bytes(valid_bytes);
    let encoded = value.into_bytes();
    let decoded = XWingPublicKeyBytes::parse_exact(&encoded);
    assert!(decoded.is_ok());
    if index < WIDTH {
        assert_eq!(encoded[index], valid_bytes[index]);
        if let Ok(decoded) = decoded {
            assert_eq!(decoded.into_bytes()[index], valid_bytes[index]);
        }
    }
}

#[kani::proof]
#[kani::unwind(9)]
fn generation() {
    let bytes: [u8; MAX_INPUT] = kani::any();
    let input = bounded_input(&bytes);
    let result = Generation::<()>::parse_exact(input);
    assert_eq!(result.is_ok(), input.len() == 8 && input != [0; 8]);
    if let Ok(value) = result {
        assert!(value.encode().as_slice() == input);
        assert!(value.get().to_be_bytes().as_slice() == input);
    }
    cover_widths::<8>(input.len(), result.is_ok());
    kani::cover!(
        input == 0u64.to_be_bytes() && result.is_err(),
        "zero rejected"
    );
    kani::cover!(
        input == 1u64.to_be_bytes() && result.is_ok(),
        "minimum generation accepted"
    );
    kani::cover!(
        input == u64::MAX.to_be_bytes() && result.is_ok(),
        "maximum generation accepted"
    );

    let valid: u64 = kani::any();
    if valid != 0 {
        assert!(matches!(Generation::<()>::new(valid), Ok(value)
            if value.get() == valid
                && value.encode() == valid.to_be_bytes()
                && Generation::<()>::parse_exact(&value.encode()) == Ok(value)));
    }
}

#[kani::proof]
#[kani::unwind(9)]
fn timestamp_ms() {
    let bytes: [u8; MAX_INPUT] = kani::any();
    let input = bounded_input(&bytes);
    let result = TimestampMs::<()>::parse_exact(input);
    assert_eq!(result.is_ok(), input.len() == 8);
    if let Ok(value) = result {
        assert!(value.encode().as_slice() == input);
        assert!(value.get().to_be_bytes().as_slice() == input);
    }
    cover_widths::<8>(input.len(), result.is_ok());
    kani::cover!(
        input == 0u64.to_be_bytes() && result.is_ok(),
        "zero timestamp accepted"
    );
    kani::cover!(
        input == u64::MAX.to_be_bytes() && result.is_ok(),
        "maximum timestamp accepted"
    );

    let valid: u64 = kani::any();
    let value = TimestampMs::<()>::new(valid);
    assert_eq!(value.get(), valid);
    assert_eq!(value.encode(), valid.to_be_bytes());
    assert!(TimestampMs::<()>::parse_exact(&value.encode()) == Ok(value));
}
