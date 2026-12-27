//! Reads the movie box of a conformance file.

#[cfg(test)]
mod tests {
    use std::fs;

    use isobmff_core::Boxes;
    use isobmff_syntax::MovieBox;

    #[test]
    fn gives_the_track_boxes_of_a_file() {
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
            .map(|track_box| track_box.unwrap().boxes.as_bytes().len())
            .collect();
        // Not from the output of this crate: the sizes in the GPAC dump of the file, less the 8
        // bytes of each header.
        assert_eq!(payload_lens, [420, 446, 3103, 1438]);
    }
}
