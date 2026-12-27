//! The box header.

use crate::box_type::BoxType;

/// The header of a box: its size and its type.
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
        let size = match self.size {
            BoxSize::Compact(size) => size as u64,
            BoxSize::Extended(size) => size,
            BoxSize::ToEndOfFile => return None,
        };
        Some(size.saturating_sub(self.header_len() as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::four_cc::FourCc;

    const COMPACT: BoxType = BoxType::Compact(FourCc::new(*b"mdat"));
    const EXTENDED: BoxType = BoxType::Extended([0x11; 16]);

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
}
