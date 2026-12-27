//! Compares the top-level boxes of a file with the dump that GPAC made of it.

#[cfg(test)]
mod tests {
    use std::fs;

    use isobmff_core::{BoxHeader, Boxes, Decode as _};
    use serde_json::Value;

    /// The type and the size of a box.
    type TypeAndSize = (String, usize);

    fn fixture(name: &str) -> Vec<u8> {
        let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/conformance");
        fs::read(format!("{directory}/{name}")).expect("run `cargo xtask fetch-fixtures` first")
    }

    /// The top-level boxes in the order of the dump.
    fn boxes_of_dump(dump: &[u8]) -> Vec<TypeAndSize> {
        let dump: Value = serde_json::from_slice(dump).unwrap();
        let file = dump.get("IsoMediaFile").and_then(Value::as_object).unwrap();
        let boxes: Vec<_> = file
            .iter()
            .filter(|(key, _)| !key.starts_with('@'))
            .map(|(_, value)| {
                let fields = value
                    .as_object()
                    .expect("the dump groups boxes of one type, which loses their order");
                let field = |name| fields.get(name).and_then(Value::as_str).unwrap();
                (field("@Type").to_owned(), field("@Size").parse().unwrap())
            })
            .collect();
        assert!(!boxes.is_empty(), "the dump has no box to compare");
        boxes
    }

    /// The top-level boxes from the first byte of the file to exactly the last.
    fn boxes_of_file(file: &[u8]) -> Vec<TypeAndSize> {
        let mut boxes = Vec::new();
        let mut rest = file;
        while !rest.is_empty() {
            let (header, after_header) = BoxHeader::decode_prefix(rest).unwrap();
            let payload_len = header
                .payload_len()
                .map_or(after_header.len(), |len| len.try_into().unwrap());
            let size = header.header_len().checked_add(payload_len).unwrap();
            boxes.push((header.box_type.to_string(), size));
            rest = rest.get(size..).expect("the box ends after the file does");
        }
        boxes
    }

    #[test]
    fn top_level_boxes_match_the_dump() {
        assert_eq!(
            boxes_of_file(&fixture("01_simple.mp4")),
            boxes_of_dump(&fixture("01_simple_gpac.json"))
        );
    }

    #[test]
    fn boxes_match_the_dump() {
        let file = fixture("01_simple.mp4");
        let boxes: Vec<TypeAndSize> = Boxes::from_bytes(&file)
            .unwrap()
            .iter()
            .map(|any_box| {
                let header_len = any_box.header.header_len();
                let size = header_len.checked_add(any_box.payload.len()).unwrap();
                (any_box.header.box_type.to_string(), size)
            })
            .collect();
        assert_eq!(boxes, boxes_of_dump(&fixture("01_simple_gpac.json")));
    }

    #[test]
    #[should_panic(expected = "the dump has no box to compare")]
    fn a_dump_without_boxes_fails() {
        boxes_of_dump(br#"{ "IsoMediaFile": { "@Name": "empty.mp4" } }"#);
    }

    #[test]
    #[should_panic(expected = "the dump groups boxes of one type")]
    fn a_dump_that_groups_boxes_fails() {
        boxes_of_dump(
            br#"{ "IsoMediaFile": { "MovieFragmentBox": [
                { "@Size": "8", "@Type": "moof" },
                { "@Size": "8", "@Type": "moof" }
            ] } }"#,
        );
    }
}
