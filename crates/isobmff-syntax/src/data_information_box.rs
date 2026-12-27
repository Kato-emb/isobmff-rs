//! The data information box.

use isobmff_core::{AnyBox, BoxType, Boxes, Error, FourCc};

use crate::child_boxes::child_boxes;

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

    /// Reads the payload as child boxes. Their payloads are not checked.
    ///
    /// # Errors
    ///
    /// The type is checked first, then the child boxes one after another, then whether one of
    /// them has a size of 0:
    ///
    /// - [`Error::UnexpectedBoxType`] if the type of the box is not [`Self::BOX_TYPE`].
    /// - [`Error::PayloadTooShort`] if a child box ends after the payload does, or if bytes
    ///   that are not a box follow the last one.
    /// - [`Error::SizeSmallerThanHeader`] or [`Error::ReservedExtendedType`] if the header of
    ///   a child box is rejected.
    /// - [`Error::ChildBoxToEndOfFile`] if a child box has a size of 0.
    fn try_from(any_box: AnyBox<'a>) -> Result<Self, Error> {
        let box_type = any_box.header.box_type;
        if box_type != Self::BOX_TYPE {
            return Err(Error::UnexpectedBoxType { box_type });
        }
        Ok(Self {
            boxes: child_boxes(any_box.payload)?,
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
