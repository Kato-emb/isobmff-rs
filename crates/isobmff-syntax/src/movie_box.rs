//! The movie box.

use core::iter::FusedIterator;

use isobmff_core::{AnyBox, BoxType, Boxes, BoxesIter, Error, FourCc};

use crate::child_boxes::child_boxes;
use crate::track_box::TrackBox;

/// The movie box: the structure-data of a presentation
/// (ISO/IEC 14496-12:2026, 8.2.1).
#[doc(alias = "moov")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MovieBox<'a> {
    /// The child boxes, in the order of the file.
    pub boxes: &'a Boxes,
}

impl<'a> MovieBox<'a> {
    /// The type of this box: `moov`.
    pub const BOX_TYPE: BoxType = BoxType::Compact(FourCc::new(*b"moov"));

    /// The track boxes, in the order of the file.
    ///
    /// The specification requires one or more, which is not checked.
    #[doc(alias = "trak")]
    pub fn track_boxes(&self) -> TrackBoxes<'a> {
        TrackBoxes {
            boxes: self.boxes.iter(),
        }
    }
}

impl<'a> TryFrom<AnyBox<'a>> for MovieBox<'a> {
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

/// An iterator over the track boxes of a [`MovieBox`].
///
/// A track box that [`TrackBox::try_from`] rejects gives its error, and the iterator goes
/// on to the next track box.
#[derive(Debug, Clone)]
pub struct TrackBoxes<'a> {
    boxes: BoxesIter<'a>,
}

impl<'a> Iterator for TrackBoxes<'a> {
    type Item = Result<TrackBox<'a>, Error>;

    fn next(&mut self) -> Option<Result<TrackBox<'a>, Error>> {
        self.boxes
            .find(|child| child.header.box_type == TrackBox::BOX_TYPE)
            .map(TrackBox::try_from)
    }
}

impl FusedIterator for TrackBoxes<'_> {}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec::Vec;

    use isobmff_core::Decode as _;

    use super::*;

    const MVHD: BoxType = BoxType::Compact(FourCc::new(*b"mvhd"));
    const TRAK: BoxType = BoxType::Compact(FourCc::new(*b"trak"));

    fn movie_box(bytes: &[u8]) -> Result<MovieBox<'_>, Error> {
        AnyBox::decode_prefix(bytes)?.0.try_into()
    }

    #[test]
    fn gives_the_child_boxes_in_the_order_of_the_file() {
        let bytes = b"\x00\x00\x00\x1bmoov\
            \x00\x00\x00\x0btrak\x01\x02\x03\
            \x00\x00\x00\x08mvhd";
        let children: Vec<_> = movie_box(bytes)
            .unwrap()
            .boxes
            .iter()
            .map(|child| (child.header.box_type, child.payload))
            .collect();
        assert_eq!(
            children,
            [(TRAK, [0x01, 0x02, 0x03].as_slice()), (MVHD, &[])]
        );
    }

    #[test]
    fn may_have_no_child_box() {
        let movie_box = movie_box(b"\x00\x00\x00\x08moov").unwrap();
        assert_eq!(movie_box.boxes.iter().next(), None);
    }

    #[test]
    fn rejects_another_type_before_its_payload() {
        assert_eq!(
            movie_box(b"\x00\x00\x00\x0btrak\x01\x02\x03"),
            Err(Error::UnexpectedBoxType { box_type: TRAK })
        );
    }

    #[test]
    fn rejects_a_payload_that_is_not_child_boxes() {
        assert_eq!(
            movie_box(b"\x00\x00\x00\x13moov\x00\x00\x00\x08mvhd\x01\x02\x03"),
            Err(Error::PayloadTooShort {
                needed: 4,
                remaining: 3
            })
        );
    }

    /// The payloads of the track boxes of a movie box, or why one was rejected.
    fn tracks(bytes: &[u8]) -> Vec<Result<&[u8], Error>> {
        let track_boxes = movie_box(bytes).unwrap().track_boxes();
        track_boxes
            .map(|track_box| track_box.map(|track_box| track_box.boxes.as_bytes()))
            .collect()
    }

    #[test]
    fn gives_the_track_boxes_in_the_order_of_the_file() {
        let none = b"\x00\x00\x00\x10moov\x00\x00\x00\x08mvhd";
        assert_eq!(tracks(none), []);

        let one = b"\x00\x00\x00\x18moov\x00\x00\x00\x08mvhd\x00\x00\x00\x08trak";
        assert_eq!(tracks(one), [Ok([].as_slice())]);

        let two = b"\x00\x00\x00\x38moov\
            \x00\x00\x00\x10trak\x00\x00\x00\x08tkhd\
            \x00\x00\x00\x08udta\
            \x00\x00\x00\x10trak\x00\x00\x00\x08mdia\
            \x00\x00\x00\x08free";
        assert_eq!(
            tracks(two),
            [
                Ok(b"\x00\x00\x00\x08tkhd".as_slice()),
                Ok(b"\x00\x00\x00\x08mdia")
            ]
        );
    }

    #[test]
    fn a_rejected_track_box_does_not_hide_the_next() {
        let bytes = b"\x00\x00\x00\x1bmoov\
            \x00\x00\x00\x0btrak\x01\x02\x03\
            \x00\x00\x00\x08trak";
        assert_eq!(
            tracks(bytes),
            [
                Err(Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3
                }),
                Ok([].as_slice())
            ]
        );
    }
}
