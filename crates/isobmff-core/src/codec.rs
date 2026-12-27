//! Reading of integers, byte arrays and the values made of them.

#![expect(
    clippy::big_endian_bytes,
    reason = "the one place that converts between integers and bytes"
)]

use core::fmt;

/// A cursor that reads from a slice. A failed read does not move it.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    rest: &'a [u8],
    len: usize,
}

impl<'a> Reader<'a> {
    /// Creates a reader at the start of `bytes`.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            rest: bytes,
            len: bytes.len(),
        }
    }

    /// Reads a big-endian `u32`.
    ///
    /// # Errors
    ///
    /// Fewer than 4 bytes are left.
    pub fn read_u32(&mut self) -> Result<u32, UnexpectedEnd> {
        self.read_array().copied().map(u32::from_be_bytes)
    }

    /// Reads a big-endian `u64`.
    ///
    /// # Errors
    ///
    /// Fewer than 8 bytes are left.
    pub fn read_u64(&mut self) -> Result<u64, UnexpectedEnd> {
        self.read_array().copied().map(u64::from_be_bytes)
    }

    /// Reads `N` bytes.
    ///
    /// # Errors
    ///
    /// Fewer than `N` bytes are left.
    pub fn read_array<const N: usize>(&mut self) -> Result<&'a [u8; N], UnexpectedEnd> {
        let (array, rest) = self.rest.split_first_chunk().ok_or(UnexpectedEnd {
            needed: N,
            remaining: self.rest.len(),
        })?;
        self.rest = rest;
        Ok(array)
    }

    /// The number of bytes not yet read.
    pub const fn remaining(&self) -> usize {
        self.rest.len()
    }

    /// The number of bytes read.
    pub const fn position(&self) -> usize {
        self.len.saturating_sub(self.rest.len())
    }
}

/// The bytes end before the field does.
///
/// It counts one field. With `needed - remaining` more bytes that field fits, but
/// a value of several fields may need more still.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnexpectedEnd {
    /// The number of bytes the field takes.
    pub needed: usize,
    /// The number of bytes left.
    pub remaining: usize,
}

impl fmt::Display for UnexpectedEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a field of {} bytes does not fit in the {} bytes left",
            self.needed, self.remaining
        )
    }
}

impl core::error::Error for UnexpectedEnd {}

/// A value read from bytes.
pub trait Decode<'a>: Sized {
    /// Why reading fails.
    type Error;

    /// Reads a value from `r` and leaves `r` right after it.
    ///
    /// # Errors
    ///
    /// The bytes left do not start with a value of this type. `r` may then have
    /// moved past some of them.
    fn decode(r: &mut Reader<'a>) -> Result<Self, Self::Error>;

    /// Reads a value from the start of `bytes` and returns the bytes after it.
    ///
    /// # Errors
    ///
    /// `bytes` does not start with a value of this type.
    fn decode_prefix(bytes: &'a [u8]) -> Result<(Self, &'a [u8]), Self::Error> {
        let mut r = Reader::new(bytes);
        let value = Self::decode(&mut r)?;
        Ok((value, r.rest))
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::string::ToString as _;

    use super::*;

    #[test]
    fn reads_in_order_and_big_endian() {
        let mut r = Reader::new(&[
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
            0x0f, 0x10,
        ]);
        assert_eq!((r.position(), r.remaining()), (0, 16));
        assert_eq!(r.read_u32(), Ok(0x0102_0304));
        assert_eq!((r.position(), r.remaining()), (4, 12));
        assert_eq!(r.read_u64(), Ok(0x0506_0708_090a_0b0c));
        assert_eq!((r.position(), r.remaining()), (12, 4));
        assert_eq!(r.read_array(), Ok(&[0x0d, 0x0e, 0x0f]));
        assert_eq!((r.position(), r.remaining()), (15, 1));
    }

    #[test]
    fn failed_read_does_not_move() {
        let mut r = Reader::new(&[0xff, 0x01, 0x02, 0x03, 0x04]);
        assert_eq!(r.read_array(), Ok(&[0xff]));

        assert_eq!(
            r.read_u64(),
            Err(UnexpectedEnd {
                needed: 8,
                remaining: 4
            })
        );
        assert_eq!((r.position(), r.remaining()), (1, 4));
        assert_eq!(
            r.read_array::<5>(),
            Err(UnexpectedEnd {
                needed: 5,
                remaining: 4
            })
        );
        assert_eq!((r.position(), r.remaining()), (1, 4));

        assert_eq!(r.read_u32(), Ok(0x0102_0304));
        assert_eq!(
            r.read_u32(),
            Err(UnexpectedEnd {
                needed: 4,
                remaining: 0
            })
        );
        assert_eq!((r.position(), r.remaining()), (5, 0));
    }

    #[test]
    fn array_outlives_the_reader() {
        let bytes = [0x01, 0x02];
        let array: Result<&[u8; 2], UnexpectedEnd> = Reader::new(&bytes).read_array();
        assert_eq!(array, Ok(&bytes));
    }

    #[test]
    fn unexpected_end_says_what_is_missing() {
        let error: &dyn core::error::Error = &UnexpectedEnd {
            needed: 8,
            remaining: 4,
        };
        assert_eq!(
            error.to_string(),
            "a field of 8 bytes does not fit in the 4 bytes left"
        );
    }

    /// The box header in its shortest form (ISO/IEC 14496-12:2026, 4.2.2).
    #[derive(Debug, PartialEq, Eq)]
    struct ShortHeader<'a> {
        size: u32,
        boxtype: &'a [u8; 4],
    }

    impl<'a> Decode<'a> for ShortHeader<'a> {
        type Error = UnexpectedEnd;

        fn decode(r: &mut Reader<'a>) -> Result<Self, UnexpectedEnd> {
            Ok(Self {
                size: r.read_u32()?,
                boxtype: r.read_array()?,
            })
        }
    }

    #[test]
    fn decode_prefix_returns_the_value_and_the_bytes_after_it() {
        let header = ShortHeader {
            size: 10,
            boxtype: b"free",
        };
        assert_eq!(
            ShortHeader::decode_prefix(b"\x00\x00\x00\x0afree\x01\x02"),
            Ok((header, [0x01, 0x02].as_slice()))
        );
    }

    #[test]
    fn decode_prefix_fails_when_the_bytes_end_early() {
        assert_eq!(
            ShortHeader::decode_prefix(b"\x00\x00\x00\x0afre"),
            Err(UnexpectedEnd {
                needed: 4,
                remaining: 3
            })
        );
    }
}
