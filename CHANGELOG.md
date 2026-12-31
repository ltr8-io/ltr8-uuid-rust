# Changelog

What each version of `ltr8-uuid` changed. Its `MAJOR.MINOR` is the project's, the same in every
port; its patch is this port's own.

## 1.1.0 - YYYY-MM-DD

The parser is replaced by a format, one value that reads a UUID's text and writes it under the
same options (Refs ltr8-io/ltr8-io-standards#99). Each break below is against 1.0.0.

The tests read the hub's suite at version 3 of the case format, through the reader the Rust ports
share. The published crate is unchanged by it.

Removed:

- `parse`, the read of every UUID. `UuidFormat::STANDARD.read` is it.
- `UuidParser` and `UuidParserBuilder`, with `UuidParser::ANY`, `builder()` and `parse`.

Added:

- `UuidFormat`, `Copy` and `const`: `STANDARD`, the format of no option, which is also its
  `Default`, and `builder()`, a `UuidFormatBuilder` with `variants`, `versions` and `build()`, the
  same options and the same `BuildError` as the parser's. `variants()` and `versions()` answer the
  lists in force, `None` where an option admits every UUID, and a format built again from them is
  equal to the first.
- The reads `read`, `read_str`, the text as given and borrowed, and `read_value`, which hands a
  function the UUID's two halves as `u64`s; `try_read`, `try_read_str` and `try_read_value`, which
  answer `None` and make no error; and `is_valid`. Each takes a `str` or octets, and a range is a
  slice.
- The writes `write`, of a `Uuid`, `write_parts`, of its two halves, and `write_str`, of a text as
  given, into a `String` or a `Vec<u8>`, and `is_writable`, `is_writable_parts` and
  `is_writable_str`. A write of a UUID gives its text in lower case under every option, and refuses
  a UUID the options refuse as the read of its text does, `variants` first. A refused write appends
  nothing. `Sink` is the sealed trait of the two sinks.
- The feature `alloc`, on by default, of the writes and `Sink`.
- The option `form`, which picks the text a format reads and writes: a `Form`,
  `#[non_exhaustive]`, of `Hyphenated`, RFC 9562's 36 characters, which is the form where none is
  given; `Compact`, the same 32 digits with no hyphen; or `Braced`, the 36 characters inside `{`
  and `}`. `UuidFormatBuilder::form` sets it, `UuidFormat::form` answers it, and
  `UuidFormat::COMPACT` and `UuidFormat::BRACED` are the formats of the two new forms and no other
  option. A format reads its own form alone, a digit in either case, and writes it in lower case;
  every read, check and write takes the form. A UUID and its `Display` are the same whichever form
  it was read from (Refs ltr8-io/ltr8-uuid#62).

Changed:

- `UuidParserError::Constraint` holds the UUID's `variant` and its `version_bits`, the four bits of
  its version field, beside the `constraint`, so that a caller who maps the error has what the
  options judged. Its `Debug` shows them. Its message says "the format's" where it said "the
  parser's".
- `Reason::Separator` is a byte other than the form's own in a place that holds no digit, a brace's
  as well as a hyphen's, and `Reason::Length` is of the form's length.
- `UuidParserError::Syntax` holds the `form` of the format that refused the text, so that a caller
  who maps the error learns the form from it. Its `Debug` shows it, and its `PartialEq` and `Hash`
  tell apart two refusals of one reason and index under different forms. Its message names the
  form's length, and a brace where a brace belongs: "no opening brace at byte 0", "no closing brace
  at byte 37" and "the text ends at byte 37, and a UUID has 38" of a braced text. Under the form
  where none is given every syntax message is 1.0.0's.
- The library uses `alloc` by default, for its writes. With the default features a program with no
  global allocator no longer links at all, even one that only reads or checks. With
  `default-features = false` every read, check and accessor and the builder link with no allocator,
  and only the writes into a `String` or a `Vec<u8>`, and `Sink`, are absent.

No answer of a read changed: under the form where none is given, every text and every octet is
read or refused as 1.0.0 read or refused it, for the same reason at the same index, or for the same
option.

## 1.0.0 - 2026-12-17

The first release. It reads the text of a UUID strictly, RFC 9562's one form of 36 bytes, and
answers what its bits mean. It makes no UUID
([ltr8-io/ltr8-uuid#26](https://github.com/ltr8-io/ltr8-uuid/issues/26)).

- A UUID is the `uuid` crate's `Uuid`, exported. `parse` reads a `str` or bytes, and refuses any
  other form: braces, `urn:uuid:` and the digits without hyphens.
- `UuidParser::builder()` makes a parser that admits some variants and versions alone. The builder
  and `build` are `const`, so a parser with options can be a `static`. Options that admit nothing
  make no parser, and `build` refuses them with a `BuildError`.
- `variant` answers the variant, `version` the version in the variant RFC 9562 defines, and
  `timestamp_field`, `unix_millis` and `unix_nanos` the time of a version 1, 6 or 7.
- A refusal is a `UuidParserError`, `#[non_exhaustive]`: `Syntax`, with a `reason` and an `index`
  in bytes, the same in every port of the project, or `Constraint`, which names the option. A later
  kind breaks no caller that keeps an arm for the rest
  ([ltr8-io/ltr8-uuid#45](https://github.com/ltr8-io/ltr8-uuid/issues/45)).
- A refusal holds nothing of the input, and is safe to log: no byte of the text and no UUID read
  from it ([ltr8-io/ltr8-uuid#35](https://github.com/ltr8-io/ltr8-uuid/issues/35)).

It needs Rust 1.85, and neither the standard library nor `alloc`. Its one dependency is the `uuid`
crate, 1.6.0 or later, with none of its features.
