//! The four-character code.

use core::fmt;

use crate::codec::{Decode, Reader, UnexpectedEof};

/// A four-character code: four bytes that name a box type, a brand, a handler type and the like.
///
/// Any four bytes make a code. `Display` and `Debug` write them the way
/// [`escape_ascii`](slice::escape_ascii) escapes them.
#[doc(alias = "4CC")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct FourCc([u8; 4]);

impl FourCc {
    /// Creates a four-character code from its bytes, in the order they have in the file.
    pub const fn new(code: [u8; 4]) -> Self {
        Self(code)
    }

    /// The bytes, in the order they have in the file.
    pub const fn get(self) -> [u8; 4] {
        self.0
    }
}

impl fmt::Display for FourCc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.escape_ascii())
    }
}

impl fmt::Debug for FourCc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FourCc(\"{self}\")")
    }
}

impl Decode<'_> for FourCc {
    type Error = UnexpectedEof;

    fn decode(r: &mut Reader<'_>) -> Result<Self, UnexpectedEof> {
        r.read_array().copied().map(Self)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use super::*;

    const MOOV: FourCc = FourCc::new(*b"moov");

    #[test]
    fn decodes_the_bytes_in_file_order() {
        assert_eq!(
            FourCc::decode_prefix(&[0x6d, 0x6f, 0x6f, 0x76, 0x00]),
            Ok((MOOV, [0x00].as_slice()))
        );
        assert_eq!(MOOV.get(), [0x6d, 0x6f, 0x6f, 0x76]);
    }

    #[test]
    fn three_bytes_are_too_few() {
        assert_eq!(
            FourCc::decode_prefix(b"moo"),
            Err(UnexpectedEof {
                needed: 4,
                remaining: 3
            })
        );
    }

    #[test]
    fn formats_the_code_and_escapes_what_is_not_printable() {
        for (code, display, debug) in [
            (*b"moov", "moov", r#"FourCc("moov")"#),
            (*b"url ", "url ", r#"FourCc("url ")"#),
            (*b"\xa9nam", r"\xa9nam", r#"FourCc("\xa9nam")"#),
            ([0; 4], r"\x00\x00\x00\x00", r#"FourCc("\x00\x00\x00\x00")"#),
        ] {
            assert_eq!(format!("{}", FourCc::new(code)), display);
            assert_eq!(format!("{:?}", FourCc::new(code)), debug);
        }
    }
}
