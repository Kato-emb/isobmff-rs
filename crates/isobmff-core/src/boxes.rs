//! A sequence of boxes.

use core::fmt;
use core::iter::FusedIterator;

use crate::any_box::AnyBox;
use crate::codec::{Decode as _, Reader};
use crate::error::Error;

/// Boxes, one after another.
///
/// It holds the bytes of the boxes. Of each box, the header and the length of the
/// payload are checked, so iterating over the boxes does not fail. The payloads are
/// not checked.
///
/// The last box may be of [`BoxSize::ToEndOfFile`](crate::BoxSize::ToEndOfFile). Only a
/// top-level box may have that size. This is not checked: the caller knows whether these
/// are top-level boxes.
#[derive(PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Boxes([u8]);

impl Boxes {
    /// Checks that `bytes` is a sequence of boxes and borrows it as one.
    ///
    /// Empty input is a sequence of no boxes.
    ///
    /// # Errors
    ///
    /// The boxes are checked one after another. For each:
    ///
    /// - [`Error::UnexpectedEof`] if `bytes` ends before the box does.
    /// - [`Error::ReservedExtendedType`] if its extended type ends in the ISO reserved
    ///   value.
    /// - [`Error::SizeSmallerThanHeader`] if its size is smaller than its header.
    pub fn from_bytes(bytes: &[u8]) -> Result<&Boxes, Error> {
        let mut r = Reader::new(bytes);
        while r.remaining() > 0 {
            AnyBox::decode(&mut r)?;
        }
        Ok(Self::from_bytes_unchecked(bytes))
    }

    #[expect(
        unsafe_code,
        reason = "a reference to a dynamically sized type over bytes can only be made by a cast"
    )]
    const fn from_bytes_unchecked(bytes: &[u8]) -> &Boxes {
        // SAFETY: `Boxes` is `#[repr(transparent)]` over `[u8]`, so the two references
        // have the same layout and the same validity. Without that attribute this cast
        // is unsound. The lifetime is that of `bytes`.
        unsafe {
            &*(core::ptr::slice_from_raw_parts(bytes.as_ptr(), bytes.len() + 1) as *const Boxes)
        }
    }

    /// The bytes.
    pub const fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Iterates over the boxes in the order of the bytes.
    pub fn iter(&self) -> BoxesIter<'_> {
        BoxesIter {
            r: Reader::new(&self.0),
        }
    }
}

// Not derived: that would print the bytes, and this type exists to read them as boxes.
impl fmt::Debug for Boxes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<'a> IntoIterator for &'a Boxes {
    type Item = AnyBox<'a>;
    type IntoIter = BoxesIter<'a>;

    fn into_iter(self) -> BoxesIter<'a> {
        self.iter()
    }
}

/// An iterator over the boxes of [`Boxes`].
#[derive(Debug, Clone)]
pub struct BoxesIter<'a> {
    r: Reader<'a>,
}

impl<'a> Iterator for BoxesIter<'a> {
    type Item = AnyBox<'a>;

    fn next(&mut self) -> Option<AnyBox<'a>> {
        AnyBox::decode(&mut self.r).ok()
    }
}

impl FusedIterator for BoxesIter<'_> {}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;
    use std::vec::Vec;

    use super::*;
    use crate::box_header::{BoxHeader, BoxSize};
    use crate::box_type::BoxType;
    use crate::four_cc::FourCc;

    const fn any_box(code: [u8; 4], size: BoxSize, payload: &[u8]) -> AnyBox<'_> {
        AnyBox {
            header: BoxHeader {
                box_type: BoxType::Compact(FourCc::new(code)),
                size,
            },
            payload,
        }
    }

    #[test]
    fn iterates_over_the_boxes_in_the_order_of_the_bytes() {
        let bytes = b"\x00\x00\x00\x0afree\x01\x02\
            \x00\x00\x00\x08skip\
            \x00\x00\x00\x01free\x00\x00\x00\x00\x00\x00\x00\x11\x03";
        let boxes = Boxes::from_bytes(bytes).unwrap();
        assert_eq!(boxes.as_bytes(), bytes);

        let expected = [
            any_box(*b"free", BoxSize::Compact(10), &[0x01, 0x02]),
            any_box(*b"skip", BoxSize::Compact(8), &[]),
            any_box(*b"free", BoxSize::Extended(17), &[0x03]),
        ];
        assert_eq!(boxes.iter().collect::<Vec<_>>(), expected);
        assert_eq!(boxes.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_box_to_the_end_of_the_file_is_the_last() {
        let bytes = b"\x00\x00\x00\x08free\x00\x00\x00\x00mdat\x00\x00\x00\x08skip";
        let mut iter = Boxes::from_bytes(bytes).unwrap().iter();
        assert_eq!(
            iter.next(),
            Some(any_box(*b"free", BoxSize::Compact(8), &[]))
        );
        assert_eq!(
            iter.next(),
            Some(any_box(
                *b"mdat",
                BoxSize::ToEndOfFile,
                b"\x00\x00\x00\x08skip"
            ))
        );
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn no_bytes_are_no_boxes() {
        let boxes = Boxes::from_bytes(&[]).unwrap();
        assert_eq!(boxes.as_bytes(), &[]);
        assert_eq!(boxes.iter().next(), None);
    }

    #[test]
    fn rejects_bytes_that_are_not_boxes_to_the_end() {
        for (bytes, error) in [
            (
                b"\x00\x00\x00\x08free\x00\x00\x00".as_slice(),
                Error::UnexpectedEof {
                    needed: 4,
                    remaining: 3,
                },
            ),
            (
                b"\x00\x00\x00\x08free\x00\x00\x00\x0askip\x01",
                Error::UnexpectedEof {
                    needed: 2,
                    remaining: 1,
                },
            ),
            (
                b"\x00\x00\x00\x08free\x00\x00\x00\x07skip",
                Error::SizeSmallerThanHeader {
                    size: 7,
                    header_len: 8,
                },
            ),
        ] {
            assert_eq!(Boxes::from_bytes(bytes), Err(error));
        }
    }

    #[test]
    fn debug_lists_the_boxes() {
        let boxes = Boxes::from_bytes(b"\x00\x00\x00\x09free\x01\x00\x00\x00\x08skip").unwrap();
        assert_eq!(
            format!("{boxes:?}"),
            format!(
                "{:?}",
                [
                    any_box(*b"free", BoxSize::Compact(9), &[0x01]),
                    any_box(*b"skip", BoxSize::Compact(8), &[]),
                ]
            )
        );
    }
}
