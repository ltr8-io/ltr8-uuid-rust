# Changelog

What each version of `ltr8-uuid` changed. Its `MAJOR.MINOR` is the project's, the same in every
port; its patch is this port's own.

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
