//! The foundation for reading the ISO base media file format (ISO/IEC 14496-12).

#![no_std]

mod any_box;
mod box_header;
mod box_type;
mod boxes;
mod codec;
mod error;
mod four_cc;
mod full_box_header;

pub use any_box::AnyBox;
pub use box_header::{BoxHeader, BoxSize};
pub use box_type::BoxType;
pub use boxes::{Boxes, BoxesIter};
pub use codec::{Decode, Reader, UnexpectedEof};
pub use error::Error;
pub use four_cc::FourCc;
pub use full_box_header::{FullBoxFlags, FullBoxHeader};
