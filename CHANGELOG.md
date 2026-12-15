# Changelog

What each version of `ltr8-uuid` changed. The versions are the project's, the same in every port.

## Unreleased

- Changed: the crate depends on `ltr8-unicode-units` 1.0 (Refs ltr8-io/ltr8-uuid#32). A refusal of
  `UuidError::Syntax` for `Reason::Length` has a new field, `length`, the text's length in code
  points, each ill-formed subpart of UTF-8 one; it is 0 for any other reason. A text of any size
  costs a count to refuse for its length, where it cost the same as a short one.
- Changed: a refusal holds nothing of the input (Refs ltr8-io/ltr8-uuid#35). `UuidError::Constraint`
  has no `uuid` field: it names the option alone. A caller who wants the UUID reads the text with
  `parse`.

- Added: the text of a UUID read strictly, RFC 9562's one form of 36 bytes, with a refusal that
  gives a reason and an index, as `parse` and as a `UuidParser`. A parser may admit some variants
  and versions alone, in a `static` if the program likes. A UUID is the `uuid` crate's `Uuid`.
  Refs ltr8-io/ltr8-uuid#26
- Added: a UUID's variant, its version in the variant RFC 9562 defines, and the time of a version 1,
  6 or 7 as the timestamp field, in whole milliseconds and exactly.
