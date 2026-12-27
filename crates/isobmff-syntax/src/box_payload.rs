//! The payload of a box whose type is checked.

use isobmff_core::{AnyBox, BoxType, Error};

/// The payload of `any_box`, which must be a box of type `box_type`.
pub(crate) fn box_payload(any_box: AnyBox<'_>, box_type: BoxType) -> Result<&[u8], Error> {
    if any_box.header.box_type != box_type {
        return Err(Error::UnexpectedBoxType {
            box_type: any_box.header.box_type,
        });
    }
    Ok(any_box.payload)
}
