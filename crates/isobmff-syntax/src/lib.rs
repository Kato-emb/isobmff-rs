//! Types for the boxes of the ISO base media file format (ISO/IEC 14496-12): what one
//! box says, not what several say together.

#![no_std]

mod box_payload;
mod child_boxes;
mod data_information_box;
mod edit_box;
mod media_box;
mod media_information_box;
mod movie_box;
mod sample_table_box;
mod track_box;

pub use data_information_box::DataInformationBox;
pub use edit_box::EditBox;
pub use media_box::MediaBox;
pub use media_information_box::MediaInformationBox;
pub use movie_box::{MovieBox, TrackBoxes};
pub use sample_table_box::SampleTableBox;
pub use track_box::TrackBox;
