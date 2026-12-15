# ltr8-uuid

`ltr8-uuid` is a Rust library that reads the text of a UUID strictly, the Universally Unique
Identifier of [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562), and answers what its bits mean:
its variant, its version, and the time that a version 1, 6 or 7 carries. It makes no UUID. It has
no clock, no source of random numbers and no hash.

It is the Rust port of the ltr8-uuid project, one library in several languages, whose hub is
[ltr8-io/ltr8-uuid](https://github.com/ltr8-io/ltr8-uuid). The documentation of the ltr8 libraries
is published at https://ltr8.io.

Nothing is released yet.

## Use

```rust
use ltr8_uuid::{Uuid, Variant, parse, timestamp_field, unix_millis, unix_nanos, variant, version};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id: Uuid = parse("017F22E2-79B0-7CC3-98C4-DC0C0C07398F")?;
    assert_eq!(id.to_string(), "017f22e2-79b0-7cc3-98c4-dc0c0c07398f"); // lower case
    assert_eq!(id.as_bytes()[0], 0x01); // the octets, the first the most significant

    assert_eq!(variant(id), Variant::Ietf);
    assert_eq!(version(id), Some(7));
    assert_eq!(timestamp_field(id), Some(1_645_557_742_000)); // as the RFC lays it out
    assert_eq!(unix_millis(id), Some(1_645_557_742_000)); // from 1970-01-01T00:00:00Z
    assert_eq!(unix_nanos(id), Some(1_645_557_742_000_000_000));

    assert!(parse("{017f22e2-79b0-7cc3-98c4-dc0c0c07398f}").is_err());
    Ok(())
}
```

A UUID is the [`uuid`](https://crates.io/crates/uuid) crate's `Uuid`, which holds any 128 bits and
is exported as `ltr8_uuid::Uuid`. The library defines no type for one. It reads the text itself,
since the crate's own reads take forms that RFC 9562 does not: braces, `urn:uuid:`, and the digits
with no hyphens. Those reads are `Uuid::parse_str`, `str::parse::<Uuid>()`, `Uuid::try_from` of a
`&str`, and `Deserialize` with the crate's `serde` feature, which this library does not enable.
Each was run, and each takes all three. A program that wants RFC 9562's form alone reads with
`ltr8_uuid::parse` and not with those.

What the crate answers rightly it keeps: the text is its `Display`, in lower case, the octets are
`as_bytes`, and a UUID from octets is `Uuid::from_bytes` or `Uuid::from_slice`, which refuses any
number but 16. Equality, the hash and the order are the crate's, and the order is that of the 16
octets as unsigned numbers, the first the most significant, which is the order of the lower-case
text.

## The public surface

| Name | What it does |
|---|---|
| `Uuid` | The `uuid` crate's type, exported |
| `parse(text)` | Reads the text of a UUID, or refuses it with a `UuidError` |
| `UuidParser::ANY` | The parser of every UUID, which `parse` reads with |
| `UuidParser::builder()` | Begins a parser that admits some variants and versions alone |
| `UuidParserBuilder::variants(&[..])`, `versions(&[..])`, `build()` | The options, each a `const fn`, and the parser or a `BuildError` |
| `UuidParser::parse(text)` | Reads the text, and refuses a UUID the options leave out |
| `variant(id)` | The `Variant`: `NcsCompatible`, `Ietf`, `MicrosoftCompatible` or `ReservedFuture` |
| `version(id)` | The version, 0 to 15, in the `Ietf` variant alone, and `None` in any other |
| `timestamp_field(id)` | The timestamp as RFC 9562 lays it out, for versions 1, 6 and 7 |
| `unix_millis(id)` | The time in whole milliseconds from 1970-01-01T00:00:00Z, as an `i64` |
| `unix_nanos(id)` | The time exactly, in nanoseconds from the same instant, as an `i128` |

A text is anything that gives its bytes, borrowed: a `str`, a `String`, a slice of either, or bytes
that may not be UTF-8. A UUID within a larger text is read from a slice of it, and nothing is
copied. An index counts bytes from the start of what is given.

The text is 36 bytes: groups of 8, 4, 4, 4 and 12 hexadecimal digits in either case, separated by
single hyphens. No other form is read. At most 37 bytes of a text are judged. A text refused for
its length is counted in code points, which is linear and allocates nothing, and no option limits
its length.

The `uuid` crate's `Variant` is not the library's: its names are RFC 4122's, and the library's four
are RFC 9562's. A version says how a UUID was made only in the `Ietf` variant, so `version` answers
nothing for the Nil and the Max UUIDs, where the crate's own `get_version_num` answers a number for
any variant. In the `Ietf` variant the field is answered as it is, 0 to 15, also where the RFC
gives it no meaning.

## The time

The time is answered for versions 1, 6 and 7 of the `Ietf` variant, and for no other UUID. It is
read as UTC. Versions 1 and 6 count intervals of 100 nanoseconds from 1582-10-15T00:00:00Z, and
version 7 counts milliseconds from 1970-01-01T00:00:00Z. Version 7 is read to the millisecond: a
finer fraction its maker may have put in the bits after the version is not read.

`timestamp_field` is the field as the RFC lays it out, in its own unit. `unix_nanos` is the time
exactly, and `unix_millis` is that in whole milliseconds. Versions 1 and 6 are finer than a
millisecond, so their milliseconds are rounded toward the past, down for a time after 1970 and away
from zero for one before it, so that a time and its milliseconds fall in the same millisecond. The
RFC does not speak of milliseconds for them: this is the library's choice. A version 1 is read with
its `time_hi` as the highest 12 bits of the timestamp, as the test vector of Appendix A.1 has it and
as its field's name says, though section 5.1 calls it the least significant.

## What it refuses

A read that refuses gives a `UuidError`, which is one of two:

| | What it holds |
|---|---|
| `Syntax` | a `reason`, an `index` in bytes and, for `Length`, the `length` in code points |
| `Constraint` | the `constraint`, which is the option broken, and nothing of the UUID |

| `Reason` | What is wrong | `index` |
|---|---|---|
| `Digit` | a byte other than a hexadecimal digit where a digit belongs, a hyphen among them | that byte |
| `Separator` | a byte other than a hyphen at the 9th, 14th, 19th or 24th place | that byte |
| `Length` | every byte up to the 36th is in place, and there are fewer than 36 or more | the end of a short text, and 36 for a long one |

The bytes are judged before the length, from the first, and a text is refused at the first one out
of place. So `1-2-3-4-5` is refused for a digit at 1, and a text with a brace or `urn:uuid:` before
it for a digit at 0. Every byte before the index is ASCII, so the index is the same in every
language of the project, whatever unit it counts. A byte beyond ASCII is never a digit nor a hyphen.

The reason and the index are the same in every port, and the message is this port's own. A refusal
holds nothing of the input, so it is safe to log: its message states the reason, the index and the
length, and no byte of the text. A caller who shows its text quotes it itself, and one who wants the
UUID that a parser refused reads the text with `parse`. The `length` of a `Length` refusal counts
each ill-formed subpart of UTF-8 as one code point. A minor version may add a reason or a
constraint; a caller that matches every one keeps a default arm. To ask only whether a text is a
UUID, `.is_ok()` answers.

## A parser of some variants and versions

```rust
use ltr8_uuid::{Constraint, UuidError, UuidParser, Variant};

// A parser with options is built where the program is compiled, and held in a `static`.
static RANDOM: UuidParser =
    match UuidParser::builder().variants(&[Variant::Ietf]).versions(&[4, 7]).build() {
        Ok(parser) => parser,
        Err(_) => panic!("no such parser"),
    };

fn main() {
    assert!(RANDOM.parse("919108f7-52d1-4320-9bac-f847db4148a8").is_ok()); // version 4

    // A UUID of another version is refused for the option, and names the UUID.
    let refusal = RANDOM.parse("c232ab00-9414-11ec-b3c8-9f6bdeced846").unwrap_err();
    assert!(matches!(refusal, UuidError::Constraint { constraint: Constraint::Versions, .. }));

    // The Nil UUID has no version, so `versions` refuses it. `variants` is judged first.
    assert!(RANDOM.parse("00000000-0000-0000-0000-000000000000").is_err());

    // A list admits what it holds, so an empty one admits nothing and makes no parser.
    assert!(UuidParser::builder().versions(&[]).build().is_err());
}
```

An option that is not given admits every UUID. A list is a set: one that names a version twice
admits what it would named once. A list given twice to a builder is replaced by the second. These
make no parser, and `build` refuses them with a `BuildError`:

- a list that is empty;
- a version above 15;
- `versions` given while `variants` is given without `Ietf`, the only variant that has a version.

A `variants` refuses a UUID of a variant it leaves out, and is judged first. A `versions` refuses
a UUID of a variant that has no version, and one whose version it leaves out. Two parsers are equal
when they admit the same UUIDs. `UuidParser::ANY` and the builder are constants, so a program can
hold either in a `static`, as the example above does.

## Requirements

- Rust 1.85 or later. The library needs neither the standard library nor `alloc`.
- [`ltr8-unicode-units`](https://crates.io/crates/ltr8-unicode-units) 1.0, which counts the code
  points of a refusal's length. It needs neither the standard library nor `alloc`.
- [`uuid`](https://crates.io/crates/uuid), at 1.6.0 or later, with none of its
  features. The 1.6.0 is the first whose `Uuid::max` needs no feature. The newest that builds on
  Rust 1.85 is 1.26.1. A program of edition 2021 on Rust 1.85 may be given a newer one, which
  needs a newer Rust, since that edition's resolver does not read `rust-version`. Running
  `cargo update uuid --precise 1.26.1` holds it back.

## Building

```sh
./scripts/fetch-references.sh    # the conformance suite the tests read, from the hub
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo build --locked --target thumbv7m-none-eabi
./scripts/test-lowest.sh    # the tests, on the oldest dependencies that Cargo.toml admits
./scripts/test-newest.sh    # the tests, on the newest uuid; Rust 1.85 cannot build it
```

The build is for a target that has no standard library. `rustup target add thumbv7m-none-eabi`
installs it.

## Issues and contributions

Every port of the project answers the same questions, and the same version number means the same
answers in each, but for the
[differences the hub lists](https://github.com/ltr8-io/ltr8-uuid/blob/main/docs/differences.md).

A problem with this library, or with the project, is reported at the hub's
[issues](https://github.com/ltr8-io/ltr8-uuid/issues), whichever port it concerns. Pull requests
are not accepted here: the ports must answer alike, so a change is made by the project across
every port at once, from an issue at the hub, which a pull request to one port cannot do. The
hub's [CONTRIBUTING.md](https://github.com/ltr8-io/ltr8-uuid/blob/main/CONTRIBUTING.md) gives the
policy in full.

## Origin

`ltr8-uuid` is written for [TSON](https://tson.io) (Typed Schema Object Notation), whose values
include UUIDs. It knows nothing of TSON and is useful without it. This port was written from the
hub's documents and its conformance suite, and from RFC 9562.

## Licence

Copyright (c) 2026, [Litterat Pty Ltd](https://litterat.io).

Apache License 2.0; see [LICENSE](LICENSE).
