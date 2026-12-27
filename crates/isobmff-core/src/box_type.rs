//! The type of a box.

use core::fmt;

use crate::four_cc::FourCc;

/// The type of a box: compact, or extended for user extensions.
///
/// `Display` writes `moov` for a compact type and
/// `6ba7b810-9dad-11d1-80b4-00c04fd430c8` for an extended one. `Debug` writes
/// `Compact(FourCc("moov"))` and `Extended(6ba7b810-9dad-11d1-80b4-00c04fd430c8)`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoxType {
    /// A four-character code.
    ///
    /// The code `uuid` is not valid here: in a file it announces an extended type.
    Compact(FourCc),
    /// A UUID, in a box whose `type` field is `uuid`.
    ///
    /// A UUID that ends in the ISO reserved value, `0011-0010-8000-00AA00389B71`,
    /// is not valid here (ISO/IEC 14496-12:2026, 4.2.3).
    Extended([u8; 16]),
}

impl fmt::Display for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compact(code) => write!(f, "{code}"),
            Self::Extended(uuid) => {
                for (i, byte) in uuid.iter().enumerate() {
                    if matches!(i, 4 | 6 | 8 | 10) {
                        f.write_str("-")?;
                    }
                    write!(f, "{byte:02x}")?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Debug for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compact(code) => write!(f, "Compact({code:?})"),
            Self::Extended(_) => write!(f, "Extended({self})"),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use super::*;

    const MOOV: BoxType = BoxType::Compact(FourCc::new(*b"moov"));
    const USER: BoxType = BoxType::Extended([
        0x6b, 0xa7, 0xb8, 0x10, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30,
        0xc8,
    ]);

    #[test]
    fn formats_a_compact_type_as_its_code() {
        assert_eq!(format!("{MOOV}"), "moov");
        assert_eq!(format!("{MOOV:?}"), r#"Compact(FourCc("moov"))"#);
    }

    #[test]
    fn formats_an_extended_type_as_a_uuid() {
        assert_eq!(format!("{USER}"), "6ba7b810-9dad-11d1-80b4-00c04fd430c8");
        assert_eq!(
            format!("{USER:?}"),
            "Extended(6ba7b810-9dad-11d1-80b4-00c04fd430c8)"
        );
    }
}
