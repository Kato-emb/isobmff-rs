//! Reads the movie box of a conformance file.

#[cfg(test)]
mod tests {
    use std::fs;

    use isobmff_core::Boxes;
    use isobmff_syntax::MovieBox;

    #[test]
    fn leads_to_the_sample_table_box_of_each_track() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/conformance/01_simple.mp4"
        );
        let file = fs::read(path).expect("run `cargo xtask fetch-fixtures` first");
        let movie_box = Boxes::from_bytes(&file)
            .unwrap()
            .iter()
            .find(|any_box| any_box.header.box_type == MovieBox::BOX_TYPE)
            .unwrap();
        let payload_lens: Vec<_> = MovieBox::try_from(movie_box)
            .unwrap()
            .track_boxes()
            .map(|track_box| {
                let track_box = track_box.unwrap();
                let media_information_box = track_box
                    .media_box()
                    .unwrap()
                    .media_information_box()
                    .unwrap();
                let sample_table_box = media_information_box.sample_table_box().unwrap();
                (
                    track_box.boxes.as_bytes().len(),
                    sample_table_box.boxes.as_bytes().len(),
                )
            })
            .collect();
        // Not from the output of this crate: the sizes in the GPAC dump of the file, less the 8
        // bytes of each header.
        assert_eq!(
            payload_lens,
            [(420, 167), (446, 159), (3103, 2824), (1438, 1163)]
        );
    }
}
