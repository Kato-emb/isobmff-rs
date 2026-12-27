//! The box header.

use crate::box_type::BoxType;
use crate::codec::{Decode, Reader};
use crate::error::Error;
use crate::four_cc::FourCc;

/// The `type` field of a box whose type is a UUID.
const UUID: FourCc = FourCc::new(*b"uuid");

/// The last twelve bytes of a UUID that stands for a compact type
/// (ISO/IEC 14496-12:2026, 4.2.3).
const ISO_RESERVED_VALUE: [u8; 12] = [
    0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
];

/// The header of a box: its size and its type.
///
/// It takes 8, 16, 24 or 32 bytes, so 32 bytes are always enough to decode one.
///
/// Decoding does not check that a box of [`BoxSize::ToEndOfFile`] is the last
/// top-level box, because the header does not say where the box stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoxHeader {
    /// The type of the box.
    pub box_type: BoxType,
    /// The size of the box.
    pub size: BoxSize,
}

/// The size of a box, counting its header, in the form the header gives it.
///
/// A size smaller than the header is not valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoxSize {
    /// The `size` field: 32 bits.
    ///
    /// The values 0 and 1 are not valid here: in a file they announce the other
    /// two forms.
    Compact(u32),
    /// The `largesize` field, in a box whose `size` field is 1: 64 bits.
    Extended(u64),
    /// A `size` field of 0: the box extends to the end of the file.
    ///
    /// Only the last top-level box of a file may have this size
    /// (ISO/IEC 14496-12:2026, 4.2.2).
    ToEndOfFile,
}

impl BoxSize {
    /// The number of bytes the header gives, or `None` if it gives none.
    ///
    /// `None` stands for [`BoxSize::ToEndOfFile`]. The size of the box is then the length
    /// of the file minus the position of the box, which only the caller knows.
    pub const fn get(self) -> Option<u64> {
        match self {
            Self::Compact(size) => Some(size as u64),
            Self::Extended(size) => Some(size),
            Self::ToEndOfFile => None,
        }
    }
}

impl BoxHeader {
    /// The number of bytes of the header.
    pub const fn header_len(&self) -> usize {
        match (self.size, self.box_type) {
            (BoxSize::Compact(_) | BoxSize::ToEndOfFile, BoxType::Compact(_)) => 8,
            (BoxSize::Extended(_), BoxType::Compact(_)) => 16,
            (BoxSize::Compact(_) | BoxSize::ToEndOfFile, BoxType::Extended(_)) => 24,
            (BoxSize::Extended(_), BoxType::Extended(_)) => 32,
        }
    }

    /// The number of bytes after the header, or `None` for a box that extends to the end of the file.
    ///
    /// It is 0 if the size is smaller than the header.
    pub const fn payload_len(&self) -> Option<u64> {
        match self.size.get() {
            Some(size) => Some(size.saturating_sub(self.header_len() as u64)),
            None => None,
        }
    }
}

impl Decode<'_> for BoxHeader {
    type Error = Error;

    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        let size = r.read_u32().map_err(Error::unexpected_eof)?;
        let code = FourCc::decode(r).map_err(Error::unexpected_eof)?;
        let size = match size {
            0 => BoxSize::ToEndOfFile,
            1 => BoxSize::Extended(r.read_u64().map_err(Error::unexpected_eof)?),
            _ => BoxSize::Compact(size),
        };
        let box_type = if code == UUID {
            let usertype = *r.read_array().map_err(Error::unexpected_eof)?;
            if usertype.ends_with(&ISO_RESERVED_VALUE) {
                return Err(Error::ReservedExtendedType { usertype });
            }
            BoxType::Extended(usertype)
        } else {
            BoxType::Compact(code)
        };

        let header = Self { box_type, size };
        let header_len = header.header_len();
        if let Some(size) = size.get()
            && size < header_len as u64
        {
            return Err(Error::SizeSmallerThanHeader { size, header_len });
        }
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPACT: BoxType = BoxType::Compact(FourCc::new(*b"mdat"));
    const EXTENDED: BoxType = BoxType::Extended(*b"an extended type");

    fn decode(bytes: &[u8]) -> Result<BoxHeader, Error> {
        BoxHeader::decode_prefix(bytes).map(|(header, _)| header)
    }

    #[test]
    fn a_size_gives_its_number_of_bytes_unless_the_box_extends_to_the_end_of_the_file() {
        for (size, len) in [
            (BoxSize::Compact(u32::MAX), Some(0xffff_ffff)),
            (BoxSize::Extended(0x1_0000_0000), Some(0x1_0000_0000)),
            (BoxSize::ToEndOfFile, None),
        ] {
            assert_eq!(size.get(), len);
        }
    }

    #[test]
    fn derives_the_lengths_from_the_size_and_the_type() {
        for (size, box_type, header_len, payload_len) in [
            (BoxSize::Compact(24), COMPACT, 8, Some(16)),
            (BoxSize::Extended(24), COMPACT, 16, Some(8)),
            (BoxSize::Compact(40), EXTENDED, 24, Some(16)),
            (BoxSize::Extended(40), EXTENDED, 32, Some(8)),
            (BoxSize::ToEndOfFile, COMPACT, 8, None),
            (BoxSize::Compact(5), COMPACT, 8, Some(0)),
        ] {
            let header = BoxHeader { box_type, size };
            assert_eq!(header.header_len(), header_len, "{header:?}");
            assert_eq!(header.payload_len(), payload_len, "{header:?}");
        }
    }

    #[test]
    fn a_header_can_be_a_constant() {
        const HEADER: BoxHeader = BoxHeader {
            box_type: COMPACT,
            size: BoxSize::Extended(u64::MAX),
        };
        const PAYLOAD_LEN: Option<u64> = HEADER.payload_len();
        assert_eq!(PAYLOAD_LEN, Some(u64::MAX - 16));
    }

    #[test]
    fn decodes_every_form() {
        for (bytes, box_type, size) in [
            (
                b"\x00\x00\x00\x08mdat".as_slice(),
                COMPACT,
                BoxSize::Compact(8),
            ),
            (
                b"\x00\x00\x00\x01mdat\x00\x00\x00\x00\x00\x00\x00\x10",
                COMPACT,
                BoxSize::Extended(16),
            ),
            (
                b"\x00\x00\x00\x01mdat\x01\x02\x03\x04\x05\x06\x07\x08",
                COMPACT,
                BoxSize::Extended(0x0102_0304_0506_0708),
            ),
            (
                b"\x00\x00\x00\x18uuidan extended type",
                EXTENDED,
                BoxSize::Compact(24),
            ),
            (
                b"\x00\x00\x00\x01uuid\x00\x00\x00\x00\x00\x00\x00\x20an extended type",
                EXTENDED,
                BoxSize::Extended(32),
            ),
            (b"\x00\x00\x00\x00mdat", COMPACT, BoxSize::ToEndOfFile),
            (
                b"\x00\x00\x00\x00uuidan extended type",
                EXTENDED,
                BoxSize::ToEndOfFile,
            ),
        ] {
            let header = BoxHeader { box_type, size };
            assert_eq!(BoxHeader::decode_prefix(bytes), Ok((header, [].as_slice())));
            assert_eq!(header.header_len(), bytes.len());
        }
    }

    #[test]
    fn says_how_many_bytes_a_longer_header_is_missing() {
        for (bytes, needed) in [
            (b"\x00\x00\x00\x01mdat".as_slice(), 8),
            (b"\x00\x00\x00\x28uuid", 16),
            (b"\x00\x00\x00\x01uuid", 8),
            (b"\x00\x00\x00\x01uuid\x00\x00\x00\x00\x00\x00\x00\x28", 16),
        ] {
            assert_eq!(
                decode(bytes),
                Err(Error::UnexpectedEof {
                    needed,
                    remaining: 0
                })
            );
        }
    }

    #[test]
    fn rejects_a_size_smaller_than_the_header() {
        let too_small = |size: u8, header_len| {
            Err(Error::SizeSmallerThanHeader {
                size: size.into(),
                header_len,
            })
        };

        let mut bytes = *b"\x00\x00\x00\x00mdat";
        for size in 2..=7 {
            bytes[3] = size;
            assert_eq!(decode(&bytes), too_small(size, 8));
        }
        let mut bytes = *b"\x00\x00\x00\x01mdat\x00\x00\x00\x00\x00\x00\x00\x00";
        for size in 0..=15 {
            bytes[15] = size;
            assert_eq!(decode(&bytes), too_small(size, 16));
        }
        let mut bytes = *b"\x00\x00\x00\x00uuidan extended type";
        for size in 2..=23 {
            bytes[3] = size;
            assert_eq!(decode(&bytes), too_small(size, 24));
        }
        let mut bytes = *b"\x00\x00\x00\x01uuid\x00\x00\x00\x00\x00\x00\x00\x00an extended type";
        for size in 0..=31 {
            bytes[15] = size;
            assert_eq!(decode(&bytes), too_small(size, 32));
        }
    }

    #[test]
    fn rejects_a_usertype_that_ends_in_the_iso_reserved_value() {
        let usertype = *b"moov\x00\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71";
        assert_eq!(
            decode(b"\x00\x00\x00\x28uuidmoov\x00\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71"),
            Err(Error::ReservedExtendedType { usertype })
        );
    }

    #[test]
    fn accepts_a_usertype_that_differs_from_the_iso_reserved_value_in_one_byte() {
        let usertype = *b"moov\x01\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71";
        assert_eq!(
            decode(b"\x00\x00\x00\x28uuidmoov\x01\x11\x00\x10\x80\x00\x00\xaa\x00\x38\x9b\x71"),
            Ok(BoxHeader {
                box_type: BoxType::Extended(usertype),
                size: BoxSize::Compact(40),
            })
        );
    }
}
