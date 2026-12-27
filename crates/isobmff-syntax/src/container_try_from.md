Reads the payload as child boxes. Their payloads are not checked.

# Errors

The type is checked first, then the child boxes one after another, then whether one of
them has a size of 0:

- [`Error::UnexpectedBoxType`] if the type of the box is not [`Self::BOX_TYPE`].
- [`Error::PayloadTooShort`] if a child box ends after the payload does, or if bytes
  that are not a box follow the last one.
- [`Error::SizeSmallerThanHeader`] or [`Error::ReservedExtendedType`] if the header of
  a child box is rejected.
- [`Error::ChildBoxToEndOfFile`] if a child box has a size of 0.
