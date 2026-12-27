//! Types for the boxes of the ISO base media file format (ISO/IEC 14496-12): what one
//! box says, not what several say together.

#![no_std]

mod child_boxes;
mod media_box;
mod movie_box;
mod track_box;

pub use media_box::MediaBox;
pub use movie_box::{MovieBox, TrackBoxes};
pub use track_box::TrackBox;
