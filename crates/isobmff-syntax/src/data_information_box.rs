//! The data information box.

use isobmff_core::{AnyBox, BoxType, Boxes, Error, FourCc};

use crate::child_boxes::container_boxes;

/// The data information box: the location of the media information in a track
/// (ISO/IEC 14496-12:2026, 8.7.1).
#[doc(alias = "dinf")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataInformationBox<'a> {
    /// The child boxes, in the order of the file.
    pub boxes: &'a Boxes,
}

impl DataInformationBox<'_> {
    /// The type of this box: `dinf`.
    pub const BOX_TYPE: BoxType = BoxType::Compact(FourCc::new(*b"dinf"));
}

impl<'a> TryFrom<AnyBox<'a>> for DataInformationBox<'a> {
    type Error = Error;

    #[doc = include_str!("container_try_from.md")]
    fn try_from(any_box: AnyBox<'a>) -> Result<Self, Error> {
        Ok(Self {
            boxes: container_boxes(any_box, Self::BOX_TYPE)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use isobmff_core::Decode as _;

    use super::*;

    fn data_information_box(bytes: &[u8]) -> Result<DataInformationBox<'_>, Error> {
        AnyBox::decode_prefix(bytes)?.0.try_into()
    }

    #[test]
    fn gives_the_child_boxes() {
        let data_information_box =
            data_information_box(b"\x00\x00\x00\x11dinf\x00\x00\x00\x09dref\x01").unwrap();
        assert_eq!(
            data_information_box.boxes.as_bytes(),
            b"\x00\x00\x00\x09dref\x01".as_slice()
        );
    }

    #[test]
    fn rejects_another_type_and_a_payload_that_is_not_child_boxes() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x0btrak\x01\x02\x03".as_slice(),
                Error::UnexpectedBoxType {
                    box_type: BoxType::Compact(FourCc::new(*b"trak")),
                },
            ),
            (
                b"\x00\x00\x00\x0bdinf\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(data_information_box(bytes), Err(error));
        }
    }
}
