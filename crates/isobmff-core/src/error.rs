//! Why bytes were rejected.

use core::fmt;

use crate::box_type::BoxType;
use crate::codec::UnexpectedEof;

/// Why bytes were rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes end before the box does.
    UnexpectedEof {
        /// The number of bytes the next part of the box takes.
        needed: u64,
        /// The number of bytes left.
        remaining: usize,
    },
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
    /// The payload of a box ends before its content does.
    PayloadTooShort {
        /// The number of bytes the next part of the content takes.
        needed: u64,
        /// The number of bytes left in the payload.
        remaining: usize,
    },
    /// A box is not of the type that was asked for.
    UnexpectedBoxType {
        /// The type of the box.
        box_type: BoxType,
    },
    /// A child box has a size of 0, which only a top-level box may have.
    ChildBoxToEndOfFile {
        /// The type of the child box.
        box_type: BoxType,
    },
    /// A box has no child box of a type that it must have.
    MissingBox {
        /// The type of the missing child box.
        box_type: BoxType,
    },
    /// A box has more child boxes of a type than it may have.
    TooManyBoxes {
        /// The type of the child boxes.
        box_type: BoxType,
    },
}

impl Error {
    /// The error for a read that fails while a box is split into its header and payload.
    // Not a `From`: inside the payload of a box the same failure means that the box
    // is shorter than its syntax, and `?` would hide which of the two is meant.
    pub(crate) const fn unexpected_eof(end: UnexpectedEof) -> Self {
        Self::UnexpectedEof {
            needed: end.needed,
            remaining: end.remaining,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { needed, remaining } => write!(
                f,
                "the box needs {needed} more bytes and {remaining} are left"
            ),
            Self::SizeSmallerThanHeader { size, header_len } => {
                // Not a field of the variant: only a header with `largesize`
                // takes 16 or 32 bytes.
                let field = if matches!(header_len, 16 | 32) {
                    "largesize"
                } else {
                    "size"
                };
                write!(
                    f,
                    "a {field} of {size} is smaller than the header of {header_len} bytes"
                )
            }
            Self::ReservedExtendedType { usertype } => write!(
                f,
                "the usertype {} ends in the ISO reserved value",
                BoxType::Extended(*usertype)
            ),
            Self::PayloadTooShort { needed, remaining } => write!(
                f,
                "the payload needs {needed} more bytes and {remaining} are left"
            ),
            Self::UnexpectedBoxType { box_type } => {
                write!(f, "unexpected box type {box_type}")
            }
            Self::ChildBoxToEndOfFile { box_type } => {
                write!(
                    f,
                    "the child box {box_type} has a size of 0, which only a top-level box may have"
                )
            }
            Self::MissingBox { box_type } => write!(f, "missing child box of type {box_type}"),
            Self::TooManyBoxes { box_type } => write!(f, "too many child boxes of type {box_type}"),
        }
    }
}

impl core::error::Error for Error {}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::string::ToString as _;

    use super::*;
    use crate::four_cc::FourCc;

    const TRAK: BoxType = BoxType::Compact(FourCc::new(*b"trak"));

    #[test]
    fn says_what_was_rejected() {
        let usertype = *b"moov\x00\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71";
        for (error, text) in [
            (
                Error::UnexpectedEof {
                    needed: 8,
                    remaining: 3,
                },
                "the box needs 8 more bytes and 3 are left",
            ),
            (
                Error::SizeSmallerThanHeader {
                    size: 7,
                    header_len: 8,
                },
                "a size of 7 is smaller than the header of 8 bytes",
            ),
            (
                Error::SizeSmallerThanHeader {
                    size: 7,
                    header_len: 16,
                },
                "a largesize of 7 is smaller than the header of 16 bytes",
            ),
            (
                Error::SizeSmallerThanHeader {
                    size: 23,
                    header_len: 24,
                },
                "a size of 23 is smaller than the header of 24 bytes",
            ),
            (
                Error::SizeSmallerThanHeader {
                    size: 31,
                    header_len: 32,
                },
                "a largesize of 31 is smaller than the header of 32 bytes",
            ),
            (
                Error::ReservedExtendedType { usertype },
                "the usertype 6d6f6f76-0011-0010-8000-00aa00389b71 ends in the ISO reserved value",
            ),
            (
                Error::PayloadTooShort {
                    needed: 8,
                    remaining: 3,
                },
                "the payload needs 8 more bytes and 3 are left",
            ),
            (
                Error::UnexpectedBoxType { box_type: TRAK },
                "unexpected box type trak",
            ),
            (
                Error::ChildBoxToEndOfFile { box_type: TRAK },
                "the child box trak has a size of 0, which only a top-level box may have",
            ),
            (
                Error::MissingBox { box_type: TRAK },
                "missing child box of type trak",
            ),
            (
                Error::TooManyBoxes { box_type: TRAK },
                "too many child boxes of type trak",
            ),
        ] {
            assert_eq!(error.to_string(), text);
        }
    }
}
