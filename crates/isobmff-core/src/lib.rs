//! The foundation for reading the ISO base media file format (ISO/IEC 14496-12).

#![no_std]

mod box_header;
mod box_type;
mod codec;
mod error;
mod four_cc;

pub use box_header::{BoxHeader, BoxSize};
pub use box_type::BoxType;
pub use codec::{Decode, Reader, UnexpectedEof};
pub use error::Error;
pub use four_cc::FourCc;
