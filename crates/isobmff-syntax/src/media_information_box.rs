//! The media information box.

use isobmff_core::{AnyBox, BoxType, Boxes, Error, FourCc};

use crate::child_boxes::{child_boxes, exactly_one};
use crate::data_information_box::DataInformationBox;
use crate::sample_table_box::SampleTableBox;

/// The media information box: the characteristics of the media in a track
/// (ISO/IEC 14496-12:2026, 8.4.4).
#[doc(alias = "minf")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediaInformationBox<'a> {
    /// The child boxes, in the order of the file.
    pub boxes: &'a Boxes,
}

impl<'a> MediaInformationBox<'a> {
    /// The type of this box: `minf`.
    pub const BOX_TYPE: BoxType = BoxType::Compact(FourCc::new(*b"minf"));

    /// The data information box.
    ///
    /// # Errors
    ///
    /// - [`Error::MissingBox`] if there is no data information box.
    /// - [`Error::TooManyBoxes`] if there is more than one.
    /// - The errors of [`DataInformationBox::try_from`] if it rejects the data information box.
    #[doc(alias = "dinf")]
    pub fn data_information_box(&self) -> Result<DataInformationBox<'a>, Error> {
        exactly_one(self.boxes, DataInformationBox::BOX_TYPE)?.try_into()
    }

    /// The sample table box.
    ///
    /// # Errors
    ///
    /// - [`Error::MissingBox`] if there is no sample table box.
    /// - [`Error::TooManyBoxes`] if there is more than one.
    /// - The errors of [`SampleTableBox::try_from`] if it rejects the sample table box.
    #[doc(alias = "stbl")]
    pub fn sample_table_box(&self) -> Result<SampleTableBox<'a>, Error> {
        exactly_one(self.boxes, SampleTableBox::BOX_TYPE)?.try_into()
    }
}

impl<'a> TryFrom<AnyBox<'a>> for MediaInformationBox<'a> {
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

    fn media_information_box(bytes: &[u8]) -> Result<MediaInformationBox<'_>, Error> {
        AnyBox::decode_prefix(bytes)?.0.try_into()
    }

    #[test]
    fn gives_the_child_boxes() {
        let media_information_box =
            media_information_box(b"\x00\x00\x00\x11minf\x00\x00\x00\x09vmhd\x01").unwrap();
        assert_eq!(
            media_information_box.boxes.as_bytes(),
            b"\x00\x00\x00\x09vmhd\x01".as_slice()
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
                b"\x00\x00\x00\x0bminf\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(media_information_box(bytes), Err(error));
        }
    }

    #[test]
    fn gives_the_data_information_box_and_the_sample_table_box() {
        let bytes = b"\x00\x00\x00\x30minf\
            \x00\x00\x00\x08vmhd\
            \x00\x00\x00\x10stbl\x00\x00\x00\x08stsd\
            \x00\x00\x00\x10dinf\x00\x00\x00\x08dref";
        let media_information_box = media_information_box(bytes).unwrap();
        let data_information_box = media_information_box.data_information_box().unwrap();
        assert_eq!(
            data_information_box.boxes.as_bytes(),
            b"\x00\x00\x00\x08dref".as_slice()
        );
        let sample_table_box = media_information_box.sample_table_box().unwrap();
        assert_eq!(
            sample_table_box.boxes.as_bytes(),
            b"\x00\x00\x00\x08stsd".as_slice()
        );
    }

    #[test]
    fn a_missing_data_information_box_or_sample_table_box_is_an_error() {
        let bytes = b"\x00\x00\x00\x10minf\x00\x00\x00\x08vmhd";
        let media_information_box = media_information_box(bytes).unwrap();
        assert_eq!(
            media_information_box.data_information_box(),
            Err(Error::MissingBox {
                box_type: BoxType::Compact(FourCc::new(*b"dinf"))
            })
        );
        assert_eq!(
            media_information_box.sample_table_box(),
            Err(Error::MissingBox {
                box_type: BoxType::Compact(FourCc::new(*b"stbl"))
            })
        );
    }
}
