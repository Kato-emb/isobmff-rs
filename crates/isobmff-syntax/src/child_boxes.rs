//! The child boxes of a container box: the check of them, and the search for one by its type.

use isobmff_core::{AnyBox, BoxSize, BoxType, Boxes, Error};

use crate::box_payload::box_payload;

/// Reads the payload of a container box as child boxes, none of which may have a size of 0.
pub(crate) fn child_boxes(payload: &[u8]) -> Result<&Boxes, Error> {
    let boxes = Boxes::from_bytes(payload).map_err(|error| {
        if let Error::UnexpectedEof { needed, remaining } = error {
            Error::PayloadTooShort { needed, remaining }
        } else {
            error
        }
    })?;
    for child in boxes {
        if child.header.size == BoxSize::ToEndOfFile {
            return Err(Error::ChildBoxToEndOfFile {
                box_type: child.header.box_type,
            });
        }
    }
    Ok(boxes)
}

/// The child boxes of `any_box`, which must be a container box of type `box_type`.
pub(crate) fn container_boxes(any_box: AnyBox<'_>, box_type: BoxType) -> Result<&Boxes, Error> {
    child_boxes(box_payload(any_box, box_type)?)
}

/// The child box of type `box_type`, or `None` if there is none. More than one is an error.
pub(crate) fn at_most_one(boxes: &Boxes, box_type: BoxType) -> Result<Option<AnyBox<'_>>, Error> {
    let mut children = boxes
        .iter()
        .filter(|child| child.header.box_type == box_type);
    let first = children.next();
    if children.next().is_some() {
        return Err(Error::TooManyBoxes { box_type });
    }
    Ok(first)
}

/// The child box of type `box_type`. None or more than one is an error.
pub(crate) fn exactly_one(boxes: &Boxes, box_type: BoxType) -> Result<AnyBox<'_>, Error> {
    at_most_one(boxes, box_type)?.ok_or(Error::MissingBox { box_type })
}

#[cfg(test)]
mod tests {
    use isobmff_core::FourCc;

    use super::*;

    #[test]
    fn rejects_a_payload_that_is_not_child_boxes() {
        for (payload, error) in [
            (
                b"\x00\x00\x00\x08mvhd\x01\x02\x03".as_slice(),
                Error::PayloadTooShort {
                    needed: 4,
                    remaining: 3,
                },
            ),
            (
                b"\x00\x00\x00\x14mvhd\x01\x02\x03\x04\x05\x06\x07\x08",
                Error::PayloadTooShort {
                    needed: 12,
                    remaining: 8,
                },
            ),
            (
                b"\x00\x00\x00\x05mvhd",
                Error::SizeSmallerThanHeader {
                    size: 5,
                    header_len: 8,
                },
            ),
            (
                b"\x00\x00\x00\x08trak\x00\x00\x00\x00mvhd",
                Error::ChildBoxToEndOfFile {
                    box_type: BoxType::Compact(FourCc::new(*b"mvhd")),
                },
            ),
        ] {
            assert_eq!(child_boxes(payload), Err(error));
        }
    }

    #[test]
    fn finds_a_child_box_by_its_type() {
        let mdia = BoxType::Compact(FourCc::new(*b"mdia"));
        let missing = Error::MissingBox { box_type: mdia };
        let too_many = Error::TooManyBoxes { box_type: mdia };
        for (bytes, at_most, exactly) in [
            (b"\x00\x00\x00\x08free".as_slice(), Ok(None), Err(missing)),
            (
                b"\x00\x00\x00\x08free\x00\x00\x00\x09mdia\x01\x00\x00\x00\x08free",
                Ok(Some([0x01].as_slice())),
                Ok([0x01].as_slice()),
            ),
            (
                b"\x00\x00\x00\x08mdia\x00\x00\x00\x08free\x00\x00\x00\x08mdia",
                Err(too_many),
                Err(too_many),
            ),
        ] {
            let boxes = Boxes::from_bytes(bytes).unwrap();
            let found = at_most_one(boxes, mdia).map(|child| child.map(|child| child.payload));
            assert_eq!(found, at_most);
            assert_eq!(exactly_one(boxes, mdia).map(|child| child.payload), exactly);
        }
    }
}
