//! The check of the child boxes of a container box.

use isobmff_core::{BoxSize, Boxes, Error};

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

#[cfg(test)]
mod tests {
    use isobmff_core::{BoxType, FourCc};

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
}
