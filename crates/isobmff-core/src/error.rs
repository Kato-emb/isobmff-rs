//! Why bytes were rejected.

use core::fmt;

use crate::box_type::BoxType;
use crate::codec::UnexpectedEnd;

/// Why bytes were rejected as a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes end before a field does.
    UnexpectedEnd(UnexpectedEnd),
    /// The size of a box is smaller than its header.
    SizeSmallerThanHeader {
        /// The value of the `size` field, or of `largesize` if the header has one.
        size: u64,
        /// The number of bytes of the header.
        header_len: usize,
    },
    /// The extended type of a `uuid` box ends in the ISO reserved value.
    ReservedExtendedType {
        /// The value of the `usertype` field.
        usertype: [u8; 16],
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEnd(error) => write!(f, "{error}"),
            Self::SizeSmallerThanHeader { size, header_len } => write!(
                f,
                "a box size of {size} is smaller than the header of {header_len} bytes"
            ),
            Self::ReservedExtendedType { usertype } => write!(
                f,
                "the usertype {} ends in the ISO reserved value",
                BoxType::Extended(*usertype)
            ),
        }
    }
}

impl core::error::Error for Error {}

impl From<UnexpectedEnd> for Error {
    fn from(error: UnexpectedEnd) -> Self {
        Self::UnexpectedEnd(error)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::string::ToString as _;

    use super::*;

    #[test]
    fn says_what_was_rejected() {
        let usertype = *b"moov\x00\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71";
        for (error, text) in [
            (
                Error::from(UnexpectedEnd {
                    needed: 8,
                    remaining: 3,
                }),
                "a field of 8 bytes does not fit in the 3 bytes left",
            ),
            (
                Error::SizeSmallerThanHeader {
                    size: 7,
                    header_len: 8,
                },
                "a box size of 7 is smaller than the header of 8 bytes",
            ),
            (
                Error::ReservedExtendedType { usertype },
                "the usertype 6d6f6f76-0011-0010-8000-00aa00389b71 ends in the ISO reserved value",
            ),
        ] {
            assert_eq!(error.to_string(), text);
        }
    }
}
