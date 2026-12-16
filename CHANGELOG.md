# Changelog

What each version of `ltr8-uuid` changed. Its `MAJOR.MINOR` is the project's, the same in every
port; its patch is this port's own.

## Unreleased

- Changed: the enum of a refusal is `UuidParserError`, the base of a parse's two kinds, `Syntax` and
  `Constraint`, and was `UuidError` (Refs ltr8-io/ltr8-uuid#45). It stays `#[non_exhaustive]`, so a
  later kind breaks no caller that keeps an arm for the rest.
- Changed: a refusal holds nothing of the input (Refs ltr8-io/ltr8-uuid#35). `UuidParserError::Constraint`
  has no `uuid` field: it names the option alone. A caller who wants the UUID reads the text with
  `parse`.
- Changed: the message of a refusal for a text longer than 36 bytes states its index, `at byte 36`.

- Added: the text of a UUID read strictly, RFC 9562's one form of 36 bytes, with a refusal that
  gives a reason and an index, as `parse` and as a `UuidParser`. A parser may admit some variants
  and versions alone, in a `static` if the program likes. A UUID is the `uuid` crate's `Uuid`.
  Refs ltr8-io/ltr8-uuid#26
- Added: a UUID's variant, its version in the variant RFC 9562 defines, and the time of a version 1,
  6 or 7 as the timestamp field, in whole milliseconds and exactly.
