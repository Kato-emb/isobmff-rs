//! The track box.

use isobmff_core::{AnyBox, BoxType, Boxes, Error, FourCc};

use crate::child_boxes::{at_most_one, child_boxes, exactly_one};
use crate::edit_box::EditBox;
use crate::media_box::MediaBox;

/// The track box: one track of a presentation (ISO/IEC 14496-12:2026, 8.3.1).
#[doc(alias = "trak")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrackBox<'a> {
    /// The child boxes, in the order of the file.
    pub boxes: &'a Boxes,
}

impl<'a> TrackBox<'a> {
    /// The type of this box: `trak`.
    pub const BOX_TYPE: BoxType = BoxType::Compact(FourCc::new(*b"trak"));

    /// The media box.
    ///
    /// # Errors
    ///
    /// - [`Error::MissingBox`] if there is no media box.
    /// - [`Error::TooManyBoxes`] if there is more than one.
    /// - The errors of [`MediaBox::try_from`] if it rejects the media box.
    #[doc(alias = "mdia")]
    pub fn media_box(&self) -> Result<MediaBox<'a>, Error> {
        exactly_one(self.boxes, MediaBox::BOX_TYPE)?.try_into()
    }

    /// The edit box, or `None` if there is none.
    ///
    /// # Errors
    ///
    /// - [`Error::TooManyBoxes`] if there is more than one edit box.
    /// - The errors of [`EditBox::try_from`] if it rejects the edit box.
    #[doc(alias = "edts")]
    pub fn edit_box(&self) -> Result<Option<EditBox<'a>>, Error> {
        at_most_one(self.boxes, EditBox::BOX_TYPE)?
            .map(EditBox::try_from)
            .transpose()
    }
}

impl<'a> TryFrom<AnyBox<'a>> for TrackBox<'a> {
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

    fn track_box(bytes: &[u8]) -> Result<TrackBox<'_>, Error> {
        AnyBox::decode_prefix(bytes)?.0.try_into()
    }

    #[test]
    fn gives_the_child_boxes() {
        let track_box = track_box(b"\x00\x00\x00\x11trak\x00\x00\x00\x09tkhd\x01").unwrap();
        assert_eq!(
            track_box.boxes.as_bytes(),
            b"\x00\x00\x00\x09tkhd\x01".as_slice()
        );
    }

    #[test]
    fn rejects_another_type_and_a_payload_that_is_not_child_boxes() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x0bmoov\x01\x02\x03".as_slice(),
                Error::UnexpectedBoxType {
                    box_type: BoxType::Compact(FourCc::new(*b"moov")),
                },
            ),
            (
                b"\x00\x00\x00\x0btrak\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(track_box(bytes), Err(error));
        }
    }

    #[test]
    fn gives_the_media_box() {
        let bytes = b"\x00\x00\x00\x20trak\
            \x00\x00\x00\x08free\
            \x00\x00\x00\x10mdia\x00\x00\x00\x08mdhd";
        let media_box = track_box(bytes).unwrap().media_box().unwrap();
        assert_eq!(
            media_box.boxes.as_bytes(),
            b"\x00\x00\x00\x08mdhd".as_slice()
        );
    }

    #[test]
    fn a_missing_repeated_or_broken_media_box_is_an_error_of_media_box_only() {
        let box_type = BoxType::Compact(FourCc::new(*b"mdia"));
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x10trak\x00\x00\x00\x08free".as_slice(),
                Error::MissingBox { box_type },
            ),
            (
                b"\x00\x00\x00\x18trak\x00\x00\x00\x08mdia\x00\x00\x00\x08mdia",
                Error::TooManyBoxes { box_type },
            ),
            (
                b"\x00\x00\x00\x13trak\x00\x00\x00\x0bmdia\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(track_box(bytes).unwrap().media_box(), Err(error));
        }
    }

    #[test]
    fn gives_the_edit_box_if_there_is_one() {
        let none = track_box(b"\x00\x00\x00\x10trak\x00\x00\x00\x08mdia").unwrap();
        assert_eq!(none.edit_box(), Ok(None));

        let one = b"\x00\x00\x00\x20trak\
            \x00\x00\x00\x08mdia\
            \x00\x00\x00\x10edts\x00\x00\x00\x08elst";
        let edit_box = track_box(one).unwrap().edit_box().unwrap().unwrap();
        assert_eq!(
            edit_box.boxes.as_bytes(),
            b"\x00\x00\x00\x08elst".as_slice()
        );
    }

    #[test]
    fn a_repeated_or_broken_edit_box_is_an_error_of_edit_box_only() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x18trak\x00\x00\x00\x08edts\x00\x00\x00\x08edts".as_slice(),
                Error::TooManyBoxes {
                    box_type: BoxType::Compact(FourCc::new(*b"edts")),
                },
            ),
            (
                b"\x00\x00\x00\x13trak\x00\x00\x00\x0bedts\x01\x02\x03",
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
        ] {
            assert_eq!(track_box(bytes).unwrap().edit_box(), Err(error));
        }
    }
}
