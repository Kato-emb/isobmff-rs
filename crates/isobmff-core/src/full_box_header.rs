//! The version and the flags of a `FullBox`.

use crate::codec::{Decode, Reader, UnexpectedEof};

/// The version and the flags that start the payload of a `FullBox`
/// (ISO/IEC 14496-12:2026, 4.2.2).
///
/// Decoding accepts every version: which ones are known depends on the type of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FullBoxHeader {
    /// The version of the format of the box.
    pub version: u8,
    /// The flags.
    pub flags: FullBoxFlags,
}

/// The flags of a `FullBox`: 24 bits, the most significant byte first.
///
/// The specification writes flags as a number. Its `0x000001` is
/// `FullBoxFlags::new([0x00, 0x00, 0x01])`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FullBoxFlags([u8; 3]);

impl FullBoxFlags {
    /// Creates flags from their bytes, in the order they have in the file.
    pub const fn new(flags: [u8; 3]) -> Self {
        Self(flags)
    }

    /// The bytes, in the order they have in the file.
    pub const fn get(self) -> [u8; 3] {
        self.0
    }

    /// Whether every bit set in `flags` is set here too.
    pub const fn contains(self, flags: Self) -> bool {
        let [a, b, c] = self.0;
        let [x, y, z] = flags.0;
        a & x == x && b & y == y && c & z == z
    }
}

impl Decode<'_> for FullBoxHeader {
    type Error = UnexpectedEof;

    fn decode(r: &mut Reader<'_>) -> Result<Self, UnexpectedEof> {
        Ok(Self {
            version: r.read_u8()?,
            flags: FullBoxFlags(*r.read_array()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_version_and_the_flags() {
        let flags = FullBoxFlags::new([0x02, 0x03, 0x04]);
        assert_eq!(
            FullBoxHeader::decode_prefix(&[0x01, 0x02, 0x03, 0x04, 0xff]),
            Ok((FullBoxHeader { version: 1, flags }, [0xff].as_slice()))
        );
        assert_eq!(flags.get(), [0x02, 0x03, 0x04]);
    }

    #[test]
    fn three_bytes_are_too_few() {
        assert_eq!(
            FullBoxHeader::decode_prefix(&[0x00, 0x00, 0x00]),
            Err(UnexpectedEof {
                needed: 3,
                remaining: 2
            })
        );
    }

    #[test]
    fn contains_flags_whose_bits_are_all_set() {
        let flags = FullBoxFlags::new([0x80, 0x01, 0x03]);
        for (other, contained) in [
            ([0x00, 0x00, 0x01], true),
            ([0x80, 0x01, 0x02], true),
            ([0x80, 0x01, 0x03], true),
            ([0x00, 0x00, 0x00], true),
            ([0x00, 0x00, 0x05], false),
            ([0x00, 0x02, 0x00], false),
            ([0x01, 0x00, 0x00], false),
        ] {
            assert_eq!(
                flags.contains(FullBoxFlags::new(other)),
                contained,
                "{other:?}"
            );
        }
    }
}
