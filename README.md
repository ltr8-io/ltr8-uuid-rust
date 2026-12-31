# ltr8-uuid

`ltr8-uuid` is a Rust library that reads and writes the text of a UUID strictly, the Universally
Unique Identifier of [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562), and answers what its bits
mean: its variant, its version, and the time that a version 1, 6 or 7 carries. It makes no UUID. It
has no clock, no source of random numbers and no hash.

It is the Rust port of the ltr8-uuid project, one library in several languages, whose hub is
[ltr8-io/ltr8-uuid](https://github.com/ltr8-io/ltr8-uuid). The documentation of the ltr8 libraries
is published at https://ltr8.io.

## Install

```sh
cargo add ltr8-uuid
```

Or in `Cargo.toml`:

```toml
[dependencies]
ltr8-uuid = "1.0"
```

## Use

```rust
use ltr8_uuid::{
    Uuid, UuidFormat, Variant, timestamp_field, unix_millis, unix_nanos, variant, version,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let format = UuidFormat::STANDARD;
    let id: Uuid = format.read("017F22E2-79B0-7CC3-98C4-DC0C0C07398F")?;
    let mut text = String::new();
    format.write(&mut text, id)?;
    assert_eq!(text, "017f22e2-79b0-7cc3-98c4-dc0c0c07398f"); // lower case
    assert_eq!(id.as_bytes()[0], 0x01); // the octets, the first the most significant

    assert_eq!(variant(id), Variant::Ietf);
    assert_eq!(version(id), Some(7));
    assert_eq!(timestamp_field(id), Some(1_645_557_742_000)); // as the RFC lays it out
    assert_eq!(unix_millis(id), Some(1_645_557_742_000)); // from 1970-01-01T00:00:00Z
    assert_eq!(unix_nanos(id), Some(1_645_557_742_000_000_000));

    assert!(!format.is_valid("{017f22e2-79b0-7cc3-98c4-dc0c0c07398f}"));
    Ok(())
}
```

A UUID is the [`uuid`](https://crates.io/crates/uuid) crate's `Uuid`, which holds any 128 bits and
is exported as `ltr8_uuid::Uuid`. The library defines no type for one. It reads the text itself,
since the crate's own reads take every form at once, and one that RFC 9562 does not: braces,
`urn:uuid:`, and the digits with no hyphens. Those reads are `Uuid::parse_str`,
`str::parse::<Uuid>()`, `Uuid::try_from` of a `&str`, and `Deserialize` with the crate's `serde`
feature, which this library does not enable. Each was run, and each takes all three. A program that
wants one form alone reads with a `UuidFormat` of that form and not with those.

What the crate answers rightly it keeps: the text is its `Display`, in lower case, which is what a
format of the 36 characters writes, whatever form the UUID was read from; the octets are `as_bytes`,
and a UUID from octets is `Uuid::from_bytes` or `Uuid::from_slice`, which refuses any number but 16.
Equality, the hash and the order are the crate's, and the order is that of the 16 octets as unsigned
numbers, the first the most significant, which is the order of the lower-case text.

## The forms

A format reads and writes one form of the text, which its option `form` picks. Each is a `Form`:

| `Form` | The text | Length | Example |
|---|---|---:|---|
| `Hyphenated` | RFC 9562's: groups of 8, 4, 4, 4 and 12 hexadecimal digits, separated by hyphens. The form where none is given | 36 | `f81d4fae-7dec-11d0-a765-00a0c91e6bf6` |
| `Compact` | the same 32 digits with no hyphen | 32 | `f81d4fae7dec11d0a76500a0c91e6bf6` |
| `Braced` | the 36 characters inside `{` and `}`, the curly braced GUID string of Microsoft's [MS-DTYP](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-dtyp/222af2d3-5c00-4899-bc87-ed4c6515e80d) section 2.3.4.3 | 38 | `{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}` |

```rust
use ltr8_uuid::{Form, UuidFormat, Variant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The three texts of one UUID, each read by the format of its form, in either case.
    let id = UuidFormat::STANDARD.read("f81d4fae-7dec-11d0-a765-00a0c91e6bf6")?;
    assert_eq!(UuidFormat::COMPACT.read("F81D4FAE7DEC11D0A76500A0C91E6BF6")?, id);
    assert_eq!(UuidFormat::BRACED.read("{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}")?, id);

    // Each writes its own form, in lower case.
    let mut text = String::new();
    UuidFormat::COMPACT.write(&mut text, id)?;
    assert_eq!(text, "f81d4fae7dec11d0a76500a0c91e6bf6");
    text.clear();
    UuidFormat::BRACED.write(&mut text, id)?;
    assert_eq!(text, "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}");

    // A form is an option beside the others, and the format answers it.
    let braced = UuidFormat::builder().form(Form::Braced).variants(&[Variant::Ietf]).build()?;
    assert_eq!(braced.form(), Form::Braced);

    // A format reads its own form alone, and none reads a URN.
    assert!(!UuidFormat::BRACED.is_valid("f81d4fae-7dec-11d0-a765-00a0c91e6bf6"));
    assert!(!UuidFormat::COMPACT.is_valid("f81d4fae-7dec-11d0-a765-00a0c91e6bf6"));
    assert!(!UuidFormat::STANDARD.is_valid("f81d4fae7dec11d0a76500a0c91e6bf6"));
    assert!(!UuidFormat::STANDARD.is_valid("urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6"));

    // The UUID is the same whichever form it was read from, and so is its own text.
    assert_eq!(id.to_string(), "f81d4fae-7dec-11d0-a765-00a0c91e6bf6");
    Ok(())
}
```

A form is of the text alone. The 16 octets are RFC 9562's, the first the most significant, under
every form: a braced text does not make them the little-endian fields of MS-DTYP section 2.3.4.2.
A caller with a text of a form it does not know picks the format by the text's length, 36, 32 or
38 bytes. `Form` is `#[non_exhaustive]`, so a caller that matches every form keeps a default arm.

## The public surface

| Name | What it does |
|---|---|
| `Uuid` | The `uuid` crate's type, exported |
| `UuidFormat::STANDARD` | The format of no option, which reads and writes the 36 characters of every UUID; `UuidFormat::default()` is it |
| `UuidFormat::COMPACT`, `UuidFormat::BRACED` | The formats of the other two forms, and no other option |
| `UuidFormat::builder()` | Begins a format of a form that admits some variants and versions alone |
| `UuidFormatBuilder::form(Form)`, `variants(&[..])`, `versions(&[..])`, `build()` | The options, each a `const fn`, and the format or a `BuildError` |
| `Form` | `Hyphenated`, the default, `Compact` or `Braced` |
| `format.form()` | The form in force: `Form::Hyphenated` where none was given |
| `format.variants()`, `format.versions()` | The lists in force, or `None` where the option admits every UUID |
| `format.read(text)`, `try_read(text)` | The UUID, or a `UuidParserError`; or `None`, with no error made |
| `format.read_str(text)`, `try_read_str(text)` | The text as given, borrowed, judged as `read` judges it |
| `format.read_value(text, f)`, `try_read_value(text, f)` | What `f` makes of the UUID's two halves, each a `u64` |
| `format.is_valid(text)` | Whether `read` reads the text |
| `format.write(sink, id)`, `write_parts(sink, most, least)` | Appends the UUID's text in the form, in lower case, or refuses one the options refuse |
| `format.write_str(sink, text)` | Appends the text as given, where `read_str` reads it |
| `format.is_writable(id)`, `is_writable_parts(most, least)`, `is_writable_str(text)` | Whether the write would succeed |
| `Sink` | What a write appends to: a `String` or a `Vec<u8>`, and no other type |
| `variant(id)` | The `Variant`: `NcsCompatible`, `Ietf`, `MicrosoftCompatible` or `ReservedFuture` |
| `version(id)` | The version, 0 to 15, in the `Ietf` variant alone, and `None` in any other |
| `timestamp_field(id)` | The timestamp as RFC 9562 lays it out, for versions 1, 6 and 7 |
| `unix_millis(id)` | The time in whole milliseconds from 1970-01-01T00:00:00Z, as an `i64` |
| `unix_nanos(id)` | The time exactly, in nanoseconds from the same instant, as an `i128` |

A format is a small value of its options: `Copy`, `Send` and `Sync`, made by `const` functions so
that a `static` holds one, and holding nothing of what it read. Its reads, `read`, `read_str`,
`read_value`, each `try_` form and `is_valid`, read the same texts and refuse each with the same
error.

A text is anything that gives its bytes, borrowed: a `str`, a `String`, a slice of either, or bytes
that may not be UTF-8. A UUID within a larger text is read from a slice of it, and nothing is
copied. An index counts bytes from the start of what is given.

The text is of the format's form, its digits in either case. No other form is read or written. No
text longer than its form is read past the form's length and one byte more, its 37th byte of the 36
characters, its 33rd of the 32 digits and its 39th of the braced text, so a read costs the same
whatever the size of the text, and no option limits its length.

The two halves that `read_value` hands and `write_parts` takes are `most`, the first 8 octets, and
`least`, the last 8, each one unsigned number, the first octet the most significant: the crate's
`as_u64_pair` and `from_u64_pair`. Every two halves are a UUID.

The `uuid` crate's `Variant` is not the library's: its names are RFC 4122's, and the library's four
are RFC 9562's. A version says how a UUID was made only in the `Ietf` variant, so `version` answers
nothing for the Nil and the Max UUIDs, where the crate's own `get_version_num` answers a number for
any variant. In the `Ietf` variant the field is answered as it is, 0 to 15, also where the RFC
gives it no meaning.

## What is written

A write gives the format's form in lower case, each hyphen and brace in place: one spelling of the
form's length, the same under every option. The read takes a digit in either case, and no option
admits another spelling, so a text read in upper case is written in lower case. The format's read
of what it writes answers the same UUID, the same 128 bits.

A write of a UUID, or of its halves, is judged as the format's read of the text it would write: it
refuses a UUID that the options refuse, `variants` first, with the read's `Constraint`, and refuses
nothing else, since every 128 bits have a text. `write_str` appends the text as it was given, its
case kept, where `read_str` reads it, and refuses it with the read's error, its index into the text
given, where it does not. So a text read with `read_str` and written with `write_str` goes both ways
unchanged under every option.

A write appends to a `String`, or to a `Vec<u8>` the text's octets. Neither can fail, so a refused
write appends nothing, and the sink is as it was given; one that is not refused appends all the
bytes of the form, and changes nothing the sink held before. `is_writable`, `is_writable_parts` and
`is_writable_str` answer true exactly where the write succeeds, and spell nothing.

What a format reads and every check allocate nothing, nor does a write that is refused. A write
allocates what the sink grows by, and nothing where it has room.

A caller whose sink is a `core::fmt::Write` writes to a `String` first, or uses the UUID's
`Display`, which is the text of the 36 characters and is held to no option. The writes need the
feature `alloc`, on by default. A program with no allocator depends on the library with
`default-features = false`, and has every read and every check: it asks `is_writable` and writes
the crate's own spelling of the form, `id.hyphenated()`, `id.simple()` or `id.braced()`, with
`encode_lower(&mut buffer)`, which is the same text.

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

A read that refuses gives a `UuidParserError`, and so does a write. It is one of two:

| | What it holds |
|---|---|
| `Syntax` | a `reason`, an `index` in bytes, and the `form` of the format that refused the text; of a read, and of a write of a text |
| `Constraint` | the `constraint`, which is the option broken; the UUID's `variant`; and its `version_bits`, the four bits of its version field, 0 to 15, whatever the variant |

| `Reason` | What is wrong | `index` |
|---|---|---|
| `Digit` | a byte other than a hexadecimal digit where a digit belongs, a hyphen or a brace among them | that byte |
| `Separator` | a byte other than the form's own in a place that holds no digit: a hyphen's or a brace's | that byte |
| `Length` | every byte up to the form's last is in place, and there are fewer than the form's length or more | the end of a short text, and the form's length for a long one |

Where each occurs under each form, the index counted from 0:

| `Form` | `Digit` | `Separator` | `Length` of a shorter text | `Length` of a longer text |
|---|---|---|---|---|
| `Hyphenated` | at a digit's place | at 8, 13, 18 or 23 | at its end | at 36 |
| `Compact` | at any place, 0 to 31 | never: every place holds a digit | at its end | at 32 |
| `Braced` | at a digit's place, from 1 to 36 | at 0, 9, 14, 19, 24 or 37 | at its end | at 38 |

The bytes are judged before the length, from the first, and a text is refused at the first one out
of place. So under `Hyphenated` `1-2-3-4-5` is refused for a digit at 1, and a text with a brace or
`urn:uuid:` before it for a digit at 0; under `Compact` the 36 characters are refused for a digit
at 8; and under `Braced` a text with no braces is refused for a separator at 0. A braced text
whose closing brace is missing is refused for its length at 37, and one with another character in
that place, a 13th digit among them, for a separator at 37. Every byte before the index is ASCII,
so the index is the same in every language of the project, whatever unit it counts. A byte beyond
ASCII is never a digit, a hyphen nor a brace. The index counts from the start of the text given,
under every form.

The reason, the index and the constraint are the same in every port, and the message is this port's
own. A refusal of the syntax holds the form of the format that refused the text, and its message
names the form's length, and a brace where a brace belongs. A refusal holds nothing of the text, so
it is safe to log: its message states the reason and the index, or the option, and no byte of the
text. A refusal of an option holds the two things of the UUID that the options judged, the variant
and the four version bits, six of its 128 bits, so that a caller who maps it to an error of its own
has what the options found; it holds no other bit of the UUID. A caller who shows its text quotes it
itself, and one who wants the UUID that a format refused reads the text with `UuidFormat::STANDARD`.
A minor version may add a reason or a constraint; a caller that matches every one keeps a default
arm.

A caller's own error is made at the call, from the library's, with `map_err`, or with `?` and a
`From` of its own. The caller holds the text it gave, and the format:

```rust
use ltr8_uuid::{UuidFormat, UuidParserError};

#[derive(Debug)]
struct FieldError {
    text: String,
    refusal: UuidParserError,
}

fn field(format: &UuidFormat, text: &str) -> Result<ltr8_uuid::Uuid, FieldError> {
    format.read(text).map_err(|refusal| FieldError { text: text.to_owned(), refusal })
}

fn main() {
    let refused = field(&UuidFormat::STANDARD, "{f81d4fae}").unwrap_err();
    assert_eq!(refused.text, "{f81d4fae}");
    assert_eq!(refused.refusal.to_string(), "no hexadecimal digit at byte 0");
}
```

## A format of some variants and versions

```rust
use ltr8_uuid::{Constraint, UuidFormat, UuidParserError, Variant};

// A format with options is built where the program is compiled, and held in a `static`.
static RANDOM: UuidFormat =
    match UuidFormat::builder().variants(&[Variant::Ietf]).versions(&[4, 7]).build() {
        Ok(format) => format,
        Err(_) => panic!("no such format"),
    };

fn main() {
    assert!(RANDOM.is_valid("919108f7-52d1-4320-9bac-f847db4148a8")); // version 4

    // A UUID of another version is refused for the option, which names the option, and the
    // variant and the version bits that it judged.
    let refusal = RANDOM.read("c232ab00-9414-11ec-b3c8-9f6bdeced846").unwrap_err();
    assert!(matches!(
        refusal,
        UuidParserError::Constraint {
            constraint: Constraint::Versions,
            variant: Variant::Ietf,
            version_bits: 1,
            ..
        }
    ));

    // The Nil UUID has no version, so `versions` refuses it. `variants` is judged first, and a
    // write is refused as the read of its text is.
    assert!(RANDOM.read("00000000-0000-0000-0000-000000000000").is_err());
    let mut text = String::new();
    assert!(RANDOM.write(&mut text, ltr8_uuid::Uuid::nil()).is_err());
    assert!(text.is_empty());

    // A list admits what it holds, so an empty one admits nothing and makes no format.
    assert!(UuidFormat::builder().versions(&[]).build().is_err());
    assert_eq!(RANDOM.versions(), Some(&[4, 7][..]));
}
```

An option that is not given admits every UUID. A list is a set: one that names a version twice
admits what it would named once. A list given twice to a builder is replaced by the second. These
make no format, and `build` refuses them with a `BuildError`:

- a list that is empty;
- a version above 15;
- `versions` given while `variants` is given without `Ietf`, the only variant that has a version.

A `variants` refuses a UUID of a variant it leaves out, and is judged first. A `versions` refuses
a UUID of a variant that has no version, and one whose version it leaves out.

Two formats are equal when their options in force are: the same set of variants, all four being the
same as none given, and the same set of versions or none, whatever order or repetition their lists
had. So two formats may answer every UUID alike and be unequal: `variants(&[Variant::Ietf])`, and
the same with every version from 0 to 15 listed. `variants()` answers the variants admitted, in
Table 1's order, and `None` where all four are, as where the option is not given; `versions()`
answers the versions listed, in ascending order, and `None` where the option is not given. A format
built again from them is equal to the first. The form is an option in force like the others: two
formats of different forms are unequal, and `form()` answers it. `UuidFormat::STANDARD`, `COMPACT`,
`BRACED` and the builder are constants, so a program can hold any of them in a `static`, as the
example above does.

## From 1.0

The parser and the plain read are gone; each is a call on a format.

| 1.0 | Now |
|---|---|
| `parse(text)` | `UuidFormat::STANDARD.read(text)` |
| `.is_ok()` and `.ok()` of a read | `is_valid(text)` and `try_read(text)`, which make no error |
| `UuidParser`, `UuidParserBuilder` | `UuidFormat`, `UuidFormatBuilder` |
| `UuidParser::ANY` | `UuidFormat::STANDARD` |
| `UuidParser::builder()` | `UuidFormat::builder()`, with the same `variants`, `versions` and `build` |
| `parser.parse(text)` | `format.read(text)` |
| `id.to_string()`, the crate's | the same, held to no option; `format.write(sink, id)` is held to the format's |
| `UuidParserError::Constraint { constraint, .. }` | the same, which holds the `variant` and the `version_bits` too |

## Requirements

- Rust 1.85 or later. The library needs no standard library. Its writes need `alloc`, by the
  feature `alloc`, which is on by default; with `default-features = false` it needs no `alloc`
  either, and has every read and every check.
- One dependency, [`uuid`](https://crates.io/crates/uuid), at 1.6.0 or later, with none of its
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
cargo build --locked --target thumbv7m-none-eabi --no-default-features
cargo clippy --locked --lib --no-default-features -- -D warnings
./scripts/test-lowest.sh    # the tests, on the oldest dependencies that Cargo.toml admits
./scripts/test-newest.sh    # the tests, on the newest uuid; Rust 1.85 cannot build it
```

The builds are for a target that has no standard library, with `alloc` and without it. `rustup
target add thumbv7m-none-eabi` installs it. The suite is read from the hub at the commit the script
pins, by the reader of case format version 3 that the Rust ports share (`tests/reader/`), which
needs git, and Python 3.13 or later for the hub's tool: `python3`, or the one
`LTR8_HUB_TOOLS_PYTHON` names. The tests build with the default features, which the writes need.

## Issues and contributions

Every port of the project answers the same questions. The ports agree on `MAJOR.MINOR`, and the
patch is each port's own, so every port at `1.0.x` gives the answers of the suite at `1.0`, but for
the [differences the hub lists](https://github.com/ltr8-io/ltr8-uuid/blob/main/docs/differences.md).

A problem with this library, or with the project, is reported at the hub's
[issues](https://github.com/ltr8-io/ltr8-uuid/issues), whichever port it concerns. Pull requests
are not accepted here: the ports must answer alike, so a change is made by the project across
every port at once, from an issue at the hub, which a pull request to one port cannot do. The
hub's [CONTRIBUTING.md](https://github.com/ltr8-io/ltr8-uuid/blob/main/CONTRIBUTING.md) gives the
policy in full.

## Origin

`ltr8-uuid` is written for [TSON](https://tson.io) (Typed Schema Object Notation), whose values
include UUIDs. It knows nothing of TSON and is useful without it. This port is written from
[RFC 9562](https://www.rfc-editor.org/rfc/rfc9562) and from the hub's documents: its
[`docs/surface.md`](https://github.com/ltr8-io/ltr8-uuid/blob/main/docs/surface.md),
[`docs/answers.md`](https://github.com/ltr8-io/ltr8-uuid/blob/main/docs/answers.md) and
[`docs/differences.md`](https://github.com/ltr8-io/ltr8-uuid/blob/main/docs/differences.md), and its
conformance suite,
[`conformance/cases/`](https://github.com/ltr8-io/ltr8-uuid/tree/main/conformance/cases), whose
cases its tests ask but the two of a lone surrogate, which no Rust text holds.

## Licence

Copyright (c) 2026, [Litterat Pty Ltd](https://litterat.io).

Apache License 2.0; see [LICENSE](https://github.com/ltr8-io/ltr8-uuid-rust/blob/main/LICENSE).
