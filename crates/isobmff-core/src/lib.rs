//! The foundation for reading the ISO base media file format (ISO/IEC 14496-12).

#![no_std]

mod codec;
mod four_cc;

pub use codec::{Decode, Reader, UnexpectedEnd};
pub use four_cc::FourCc;
