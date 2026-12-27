//! The media box.

use isobmff_core::{AnyBox, BoxType, Boxes, Error, FourCc};

use crate::child_boxes::{child_boxes, exactly_one};
use crate::media_information_box::MediaInformationBox;

/// The media box: what a track declares about its media data
/// (ISO/IEC 14496-12:2026, 8.4.1).
#[doc(alias = "mdia")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediaBox<'a> {
    /// The child boxes, in the order of the file.
    pub boxes: &'a Boxes,
}

impl<'a> MediaBox<'a> {
    /// The type of this box: `mdia`.
    pub const BOX_TYPE: BoxType = BoxType::Compact(FourCc::new(*b"mdia"));

    /// The media information box.
    ///
    /// # Errors
    ///
    /// - [`Error::MissingBox`] if there is no media information box.
    /// - [`Error::TooManyBoxes`] if there is more than one.
    /// - The errors of [`MediaInformationBox::try_from`] if it rejects the media information box.
    #[doc(alias = "minf")]
    pub fn media_information_box(&self) -> Result<MediaInformationBox<'a>, Error> {
        exactly_one(self.boxes, MediaInformationBox::BOX_TYPE)?.try_into()
    }
}

impl<'a> TryFrom<AnyBox<'a>> for MediaBox<'a> {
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

    fn media_box(bytes: &[u8]) -> Result<MediaBox<'_>, Error> {
        AnyBox::decode_prefix(bytes)?.0.try_into()
    }

    #[test]
    fn gives_the_child_boxes() {
        let media_box = media_box(b"\x00\x00\x00\x11mdia\x00\x00\x00\x09mdhd\x01").unwrap();
        assert_eq!(
            media_box.boxes.as_bytes(),
            b"\x00\x00\x00\x09mdhd\x01".as_slice()
        );
    }

    #[test]
    fn rejects_another_type_and_a_payload_that_is_not_child_boxes() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x0bminf\x01\x02\x03".as_slice(),
                Error::UnexpectedBoxType {
                    box_type: BoxType::Compact(FourCc::new(*b"minf")),
                },
            ),
            (
                b"\x00\x00\x00\x0bmdia\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(media_box(bytes), Err(error));
        }
    }

    #[test]
    fn gives_the_media_information_box() {
        let bytes = b"\x00\x00\x00\x20mdia\
            \x00\x00\x00\x08mdhd\
            \x00\x00\x00\x10minf\x00\x00\x00\x08vmhd";
        let media_information_box = media_box(bytes).unwrap().media_information_box().unwrap();
        assert_eq!(
            media_information_box.boxes.as_bytes(),
            b"\x00\x00\x00\x08vmhd".as_slice()
        );

        let missing = media_box(b"\x00\x00\x00\x10mdia\x00\x00\x00\x08mdhd").unwrap();
        assert_eq!(
            missing.media_information_box(),
            Err(Error::MissingBox {
                box_type: BoxType::Compact(FourCc::new(*b"minf"))
            })
        );
    }
}
