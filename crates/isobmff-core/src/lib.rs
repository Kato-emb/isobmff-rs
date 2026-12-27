//! The foundation for reading the ISO base media file format (ISO/IEC 14496-12).

#![no_std]

mod codec;

pub use codec::{Decode, Reader, UnexpectedEnd};
