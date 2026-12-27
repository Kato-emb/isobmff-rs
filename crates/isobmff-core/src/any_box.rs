//! A box of any type.

use crate::box_header::BoxHeader;
use crate::codec::{Decode, Reader};
use crate::error::Error;

/// A box of any type: its header and its payload.
///
/// Decoding a box of [`BoxSize::ToEndOfFile`](crate::BoxSize::ToEndOfFile) takes all the
/// bytes left as its payload, so the bytes handed in must reach the end of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnyBox<'a> {
    /// The header.
    pub header: BoxHeader,
    /// The bytes after the header.
    pub payload: &'a [u8],
}

impl<'a> Decode<'a> for AnyBox<'a> {
    type Error = Error;

    fn decode(r: &mut Reader<'a>) -> Result<Self, Error> {
        let header = BoxHeader::decode(r)?;
        let remaining = r.remaining();
        let payload_len = match header.payload_len() {
            Some(needed) => {
                usize::try_from(needed).map_err(|_| Error::UnexpectedEof { needed, remaining })?
            }
            None => remaining,
        };
        let payload = r.read_slice(payload_len).map_err(Error::unexpected_eof)?;
        Ok(Self { header, payload })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::box_header::BoxSize;
    use crate::box_type::BoxType;
    use crate::four_cc::FourCc;

    const COMPACT: BoxType = BoxType::Compact(FourCc::new(*b"mdat"));
    const EXTENDED: BoxType = BoxType::Extended(*b"an extended type");

    #[test]
    fn decodes_every_form_and_leaves_the_bytes_after_the_box() {
        for (bytes, box_type, size, payload) in [
            (
                b"\x00\x00\x00\x08mdat\xff\xfe".as_slice(),
                COMPACT,
                BoxSize::Compact(8),
                [].as_slice(),
            ),
            (
                b"\x00\x00\x00\x0bmdat\x01\x02\x03\xff\xfe",
                COMPACT,
                BoxSize::Compact(11),
                &[0x01, 0x02, 0x03],
            ),
            (
                b"\x00\x00\x00\x01mdat\x00\x00\x00\x00\x00\x00\x00\x13\x01\x02\x03\xff\xfe",
                COMPACT,
                BoxSize::Extended(19),
                &[0x01, 0x02, 0x03],
            ),
            (
                b"\x00\x00\x00\x1buuidan extended type\x01\x02\x03\xff\xfe",
                EXTENDED,
                BoxSize::Compact(27),
                &[0x01, 0x02, 0x03],
            ),
            (
                b"\x00\x00\x00\x01uuid\x00\x00\x00\x00\x00\x00\x00\x23an extended type\x01\x02\x03\xff\xfe",
                EXTENDED,
                BoxSize::Extended(35),
                &[0x01, 0x02, 0x03],
            ),
        ] {
            assert_eq!(
                AnyBox::decode_prefix(bytes),
                Ok((
                    AnyBox {
                        header: BoxHeader { box_type, size },
                        payload,
                    },
                    [0xff, 0xfe].as_slice()
                ))
            );
        }
    }

    #[test]
    fn a_box_to_the_end_of_the_file_takes_all_the_bytes_left() {
        for (bytes, box_type, payload) in [
            (
                b"\x00\x00\x00\x00mdat\x01\x02\x03".as_slice(),
                COMPACT,
                [0x01, 0x02, 0x03].as_slice(),
            ),
            (b"\x00\x00\x00\x00mdat", COMPACT, &[]),
            (
                b"\x00\x00\x00\x00uuidan extended type\x01",
                EXTENDED,
                &[0x01],
            ),
        ] {
            let header = BoxHeader {
                box_type,
                size: BoxSize::ToEndOfFile,
            };
            assert_eq!(
                AnyBox::decode_prefix(bytes),
                Ok((AnyBox { header, payload }, [].as_slice()))
            );
        }
    }

    #[test]
    fn rejects_a_box_longer_than_the_bytes_left() {
        for (bytes, needed, remaining) in [
            (
                b"\x00\x00\x00\x14mdat\x01\x02\x03\x04\x05\x06\x07\x08".as_slice(),
                12,
                8,
            ),
            (
                b"\x00\x00\x00\x01mdat\x00\x00\x00\x01\x40\x00\x00\x00",
                0x1_3fff_fff0,
                0,
            ),
        ] {
            assert_eq!(
                AnyBox::decode_prefix(bytes),
                Err(Error::UnexpectedEof { needed, remaining })
            );
        }
    }

    #[test]
    fn rejects_what_the_header_rejects() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x08mda".as_slice(),
                Error::UnexpectedEof {
                    needed: 4,
                    remaining: 3,
                },
            ),
            (
                b"\x00\x00\x00\x07mdat",
                Error::SizeSmallerThanHeader {
                    size: 7,
                    header_len: 8,
                },
            ),
        ] {
            assert_eq!(AnyBox::decode_prefix(bytes), Err(error));
        }
    }
}
