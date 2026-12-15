# Changelog

What each version of `ltr8-uuid` changed. The versions are the project's, the same in every port.

## Unreleased

- Changed: a refusal holds nothing of the input (Refs ltr8-io/ltr8-uuid#35). `UuidError::Constraint`
  has no `uuid` field: it names the option alone. A caller who wants the UUID reads the text with
  `parse`.
- The crate does not depend on `ltr8-unicode-units` (Refs ltr8-io/ltr8-uuid#32): it counts no text
  and quotes none. Its limits and its refusals state bytes, as the form's every byte before a
  refusal's index is ASCII.

- Added: the text of a UUID read strictly, RFC 9562's one form of 36 bytes, with a refusal that
  gives a reason and an index, as `parse` and as a `UuidParser`. A parser may admit some variants
  and versions alone, in a `static` if the program likes. A UUID is the `uuid` crate's `Uuid`.
  Refs ltr8-io/ltr8-uuid#26
- Added: a UUID's variant, its version in the variant RFC 9562 defines, and the time of a version 1,
  6 or 7 as the timestamp field, in whole milliseconds and exactly.
