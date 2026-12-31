# ltr8-uuid — RFC 9562 UUIDs

A Rust library that reads and writes the text of a UUID strictly and answers what its bits mean. It
makes no UUID.

`src/read.rs` reads the text of each form, `src/inspect.rs` answers the variant, the version and the
time, and `src/format.rs` holds the form, the format, its options, its reads and its writes.
`src/sink.rs` holds the sealed trait of what a write appends to, `src/error.rs` the refusals, and
`src/lib.rs` the exports.

`README.md` is the account a consumer reads.

This repository is the Rust port of the ltr8-uuid project, one library in several languages,
managed from its hub, `../ltr8-uuid` ([ltr8-io/ltr8-uuid](https://github.com/ltr8-io/ltr8-uuid)).
The hub holds what every port shares:

- the issues, for every port: this repository takes none and keeps no list of outstanding work;
- `conformance/` — the suite that says the ports agree;
- `docs/surface.md` — each question's name in each language;
- `docs/answers.md` — the answers a port could give differently and still seem right;
- `docs/differences.md` — the differences that are deliberate;
- `docs/releasing.md` — the rules every release keeps.

Five rules are the project's:

- **No port is the reference.** RFC 9562 is. Where two ports differ is settled by reading the RFC,
  and never by what another port answers. What the hub does not answer is asked there.
- **The value's type is the language's, where it has one.** Rust has none, so the value is the
  `uuid` crate's `Uuid`, which the library exports and defines no type beside. The library reads the
  text itself, and adds what the type lacks as functions over it.
- **A read and a write refuse with a typed error** that carries a stable reason and an index, or the
  option broken. They are the contract between ports; the message is this port's own. No read or
  write panics.
- **A change starts from an issue at the hub**, which a commit and a pull request name as
  `Refs ltr8-io/ltr8-uuid#N` and never close: an issue that names ports is closed at the hub, when
  its fix is released in every port it names. No issue is opened here, and no pull request is
  taken from outside the project (`CONTRIBUTING.md`): a change is made in every port at once.
- **The ports agree on `MAJOR.MINOR`, and the patch is this port's own.** `Cargo.toml` holds the
  version last agreed for release; publishing is the owner's act (Releasing).

## Build

**This list is the CI job, in order** (`.github/workflows/ci.yml`).

```bash
./scripts/fetch-references.sh    # the hub's suite, at its pinned commit
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo build --locked --target thumbv7m-none-eabi    # a target with no standard library
cargo build --locked --target thumbv7m-none-eabi --no-default-features    # and no alloc
cargo clippy --locked --lib --no-default-features -- -D warnings
./scripts/test-lowest.sh    # the tests, on the oldest dependencies that Cargo.toml admits
./scripts/test-newest.sh    # on the newest uuid, in the job of stable Rust alone
```

The last step needs a Rust that the newest `uuid` builds on, so it is not run on 1.85. CI runs the
job on Rust 1.85, the oldest `Cargo.toml` admits, and on the newest released. The
toolchains come from the `rustup` on the runner. The actions used are the checkout, and
`actions/setup-python` for the Python 3.13 the hub's tool needs. A toolchain is named on the
command line to run another than the default: `cargo +1.85 test`.

The suite is pinned by its commit in `scripts/fetch-references.sh`, and moving it is a change like
any other. **A suite that is not fetched fails the tests**, and is never skipped.
`LTR8_HUB_UUID` names another checkout of the hub, so that the port is tested on a change to the
suite before the pin moves; a checkout at another commit than the pin, or changed from its commit,
is a fault and skips nothing.

The suite's reader is `tests/reader/`, the reader of case format version 3 that every Rust port
shares: its files are the same bytes in each, name no library, and are copied, never edited here
alone. `tests/hub/adapter.rs` is this port's adapter, the one file of the reader that names the
library, and `tests/hub/counts.rs` the figures of a run at the pin, which the run holds exactly;
`LTR8_WRITE_COUNTS=<file> cargo test --test hub` writes them after a change. The test `hub` has a
runner of its own, which runs every test or none: a filter, `--skip`, `--exact` and `--ignored` fail
the run. So `cargo test <filter>` fails, at the target `hub`, whatever the filter matches elsewhere;
a filter is given to one target, as `cargo test --lib <filter>` or `cargo test --test <name>
<filter>`, and `--shuffle` is taken. Its tests plant wrong answers in the port's answers, in the
README and, through the hub's own tool (`conformance/tools/ltr8cases.py plant`), in a copy of the
suite, and fail unless the reader fails; and each hold of the reader, turned off by its name, is
proved by a plant that passes only then (`each_hold_turned_off_lets_a_plant_pass`). The hub's tool
runs on the Python that `LTR8_HUB_TOOLS_PYTHON` names, or `python3`, which must be 3.13 or later; an
older one fails the tests that ask it. A copy is made under the temporary directory, which `TMPDIR`
names. The tests build at `opt-level = 1`, by `[profile.test]` in `Cargo.toml`, which changes no
build that a dependent of the crate makes; the test `hub` takes about 35 seconds on two threads.
The suite runs with the default features. Without `alloc` the writes are absent, so
`cargo test --no-default-features` does not compile: six test targets ask a write, `hub`,
`allocations`, `format`, `messages`, `surface` and `tie`, and so do the doctests. The library
without the feature is built and linted by the CI's own steps.

`Cargo.lock` is committed, so that a dependency's new version breaks no build here. A change moves
it. Those who use the library resolve their own.

## A change

All work goes through a pull request: a branch off `main`, a pull request against `main`, and
nothing committed to `main` directly. A commit to a branch waits for nothing. A pull request of code
is reviewed by someone who did not write it. Whoever writes a change does not merge it.

Before a pull request, run these and report the results:

1. **The CI job, every step and in its order** (Build), on both versions of Rust. Count the tests
   that ran, and the suite's cases.
2. **A fix's test fails without the fix.** Undo the change in the working tree, run the new test,
   watch it fail, restore.
3. **Comments in every edited file say why, never what** (Conventions).
4. **`README.md` and `CHANGELOG.md` say what the library now does**, where a caller can see the
   change.
5. **Each invariant below still names the test that holds it**, and each is broken once to see
   that test fail.
6. **A change to the surface** is a change to the hub's `docs/surface.md` too.

A commit ends with `Refs ltr8-io/ltr8-uuid#N`, where the hub has an issue, then the co-author line.
CI is matched to the head commit: `gh run list --commit "$(git rev-parse HEAD)"`.

## Releasing

A release waits for the owner's word, and publishing is the owner's own act. A published version is
permanent: crates.io makes a version public at once and holds nothing for a review, and a yank
stops new dependents and deletes nothing. So the owner approves before it is published. A minor or
major version is the project's, released in every port together under the rules of the hub's
`docs/releasing.md`; a patch is this port's own.

1. A pull request sets `version` in `Cargo.toml` and `Cargo.lock`, removes `publish = false`, gives
   the changelog's `## Unreleased` section the version and the day,
   `## <version> - <YYYY-MM-DD>`, and gives the README its install line in place of "Nothing is
   released yet". Once CI is green for its merge commit on `main`, matched by SHA, that commit is
   tagged `v<version>`.
2. The owner reviews `cargo package --list`, which names the files of the archive, and the archive
   itself in `target/package/`, which `cargo package --locked` writes.
3. From the tagged merge commit, the owner runs `cargo publish --locked` by hand with a token of
   their own. crates.io has no pending publisher, so the first version cannot be published by a
   workflow, and nothing but publishing takes the name. Where crates.io publishes on another day, a
   pull request corrects the changelog's day.
4. Trusted publishing and `release.yml`, on a pushed tag `v*`, follow for the second version, as
   `docs/port-setup.md` of ltr8-io-standards lists under Rust, Release.

## Conventions

- `uuid` is the only runtime dependency, with its default features off, and `serde_json` the only
  dev-dependency. The version of `uuid` is the oldest that works, 1.6.0, and that of `serde_json`
  the oldest that is tested, 1.0.30 (`scripts/test-lowest.sh`).
- No unsafe code, which `src/lib.rs` forbids; `Cargo.toml` denies it, so that the one test that
  counts allocations may allow it. `#![no_std]`, and `alloc` only by the feature `alloc`, on by
  default, which the writes into a `String` or a `Vec<u8>` need and nothing else.
- **A comment says why, never what.** Present tense, current contract: no dates, no "used to", no
  "no longer". An edit deletes the comments it makes untrue. The public surface is the one place a
  comment says what.
- A behaviour is pinned by a test that asserts results exactly.
- No literal control, BOM, NEL, LS or PS character in source or tests: an escape.
- Prose wraps at 100 columns, tables and URLs apart. `rustfmt` wraps no comment, so the length of
  one is checked by hand.
- Every public type has `Debug`, which `Cargo.toml`'s lint holds.

## Invariants

Each is easy to break silently; the test that holds it is named.

- **Every case of the hub's suite runs and passes, but the eight of `lone_surrogates`**, which the
  port declares it lacks: no `&str` of Rust's holds one (`the_suite_passes`). The suite's three
  formats, `uuid`, `uuid-compact` and `uuid-braced`, are the one format type made with the forms
  `Hyphenated`, `Compact` and `Braced`, each with the case's options. The cases judged,
  those each declaration skips, what the adapter leaves out by cause, and each question asked are
  held exactly to `tests/hub/counts.rs`, so a change of the pin changes them. The three cases that
  list a version below 0 or of 2^53 - 1 are held by no format, since a `u8` cannot hold one, and
  are counted so. Each plant of the hub's tool is found (`each_plant_of_the_hub_s_tool_fails`),
  and so is each hold of the reader turned off (`each_hold_turned_off_lets_a_plant_pass`).
- **The reader asks every read and write of the format**, which `tests/hub/adapter.rs` states and
  `tests/hub/counts.rs` counts: `read`, `try_read`, `is_valid`, `read_str`, `try_read_str`,
  `read_value` and `try_read_value` of a text's `str`, its octets and a range of each; every
  accepted value written by `write` and `write_parts` into a `String` and a `Vec<u8>`, empty and
  with room, held to `written` and read back, with `is_writable` and `is_writable_parts`; every
  text by `write_str`, with `is_writable_str`; and the value of a text refused for an option,
  written again and refused for the same option (`the_suite_passes`). A refusal for an option
  carries the variant and the version bits of its UUID, which the adapter computes from the case
  and the reader holds both ways, of a read and of every write.
- **The values of the suite are in the order of their octets**, by the crate's `Ord` and by their
  lower-case text (`the_values_of_the_suite_are_in_the_order_of_their_octets`).
- **The characters are judged before the length**: a text is refused at the first byte out of
  place, and for its length only where every byte up to the form's last is in place, at its end or
  at the form's length (`the_length_is_refused_only_where_every_byte_is_in_place`,
  `a_brace_out_of_place_is_a_separator_and_a_missing_one_the_length`, and the suite).
- **A format reads its own form alone**: no form reads another's text, a URN or the 36 characters
  in parentheses, though the crate's own read takes braces, `urn:uuid:` and the 32 digits
  (`each_form_reads_its_own_text_alone`, `the_crates_own_read_takes_what_this_one_refuses`). The
  library never calls the crate's `parse_str`, nor `from_str_radix`.
- **The format of no option is the hyphenated one**, by `STANDARD`, `default()`, a builder given
  nothing and one given `Form::Hyphenated`, and the accessor answers the form in force
  (`the_format_of_no_option_is_the_hyphenated_one`, `the_accessor_answers_the_form_in_force`).
- **Each place of each form is judged where it stands**, a digit's for `Digit` and a hyphen's or a
  brace's for `Separator`, at its index into the text given, in a read, a ranged read and a write of
  a text (`each_place_of_each_form_is_judged_where_it_stands`,
  `a_range_of_a_larger_text_is_read_as_if_it_were_alone_in_every_form`), and as a second reading
  of each form's layout reads it
  (`random_texts_of_each_form_are_read_as_a_second_reading_reads_them`).
- **A read costs the same whatever the length of the text**: `read` gives the reading of a form its
  length and one byte more at most, 37, 33 or 39 bytes, and the reading asserts that it has no
  more, so that a test builds with the assertion on
  (`a_text_of_any_size_is_judged_by_its_form_s_length_and_one_byte`).
- **The reads of a format agree, and the checks answer exactly where the read or write succeeds**,
  over generated texts and UUIDs under generated options
  (`the_checks_and_the_reads_agree_with_the_read_and_the_write`).
- **A write is judged as the read of the text it would write**, under every set of options of the
  hub's `writing-options` family, in upper case and lower, and writes the lower-case text
  (`a_write_under_options_is_judged_as_the_read_of_its_text`,
  `a_write_names_variants_before_versions`); what a caller hands it, the Nil, the default and the
  Max UUIDs among them, is judged so and panics nowhere
  (`what_a_caller_hands_a_write_is_judged_as_the_read_of_its_text`).
- **A write's spelling is the crate's `Display`**, the octets' digits in lower case, read back as
  the same UUID (`a_write_spells_the_octets_in_lower_case`); each form's is the layout of the form
  over the same digits in lower case (`each_write_gives_its_form_in_lower_case`), and the value and
  its `Display` are the same whichever form it was read from
  (`the_value_s_own_text_is_the_crate_s_under_every_form`).
- **The reads and writes of each form agree**, over generated texts of each form and of the others
  under options (`the_reads_and_writes_of_each_form_agree`).
- **A write appends, and a refused write leaves the sink as it was given**
  (`a_write_appends_and_a_refused_one_leaves_the_sink_as_it_was`); a write of a text is the read of
  it, its case kept (`a_write_of_a_text_is_the_read_of_it`).
- **A refusal of an option carries the UUID's variant and the four bits of its version field**,
  from a read and from each write, for every variant and version, listed and not
  (`a_refusal_of_an_option_carries_the_variant_and_the_version_bits_of_the_uuid`).
- **A value function is handed the two halves, and called once after the text is judged, never
  for a text refused**; `write_parts` takes the same halves
  (`a_value_function_is_handed_the_halves_and_the_parts_write_them`).
- **An index counts bytes, and every byte before it is ASCII**, of a character beyond U+FFFF and of
  an octet that is no UTF-8, in a read, a ranged read and a write of a text
  (`an_index_counts_bytes_and_every_byte_before_it_is_ascii`).
- **No read, check or refused write allocates, and a write allocates only what its sink grows by**
  (`tests/allocations.rs`).
- **A field's type binds to one read and one write of a format**, a caller's own type through
  `read_value` and `write_parts`, and a caller's own error is made with `map_err` (`tests/tie.rs`).
- **A refusal says what it says, and holds nothing of the text**: each message and each `Debug` is
  compared whole, and a format and a builder show their lists and not the bits that hold them
  (`a_refusal_of_the_syntax_says_what_and_where_and_nothing_of_the_text`,
  `a_refusal_of_another_form_says_what_and_where_and_nothing_of_the_text`,
  `a_refusal_of_an_option_names_the_option_and_holds_nothing_of_the_uuid`,
  `the_refusal_of_an_option_holds_nothing_of_the_uuid_but_what_was_judged`,
  `a_build_refusal_says_why`,
  `a_format_shows_its_lists`).
- **The syntax messages of the 36 characters are 1.0.0's, word for word**, and a refusal of the
  syntax holds the form of the format that refused the text, of every read and of a refused write of
  a text (`a_refusal_of_the_syntax_says_what_and_where_and_nothing_of_the_text`,
  `a_refusal_of_the_syntax_holds_the_form`).
- **The suite's reader refuses what the contract says it must fail**: an option it does not know,
  an unknown member of a case, a README whose tables part from the adapter's listing, and a
  checkout at another commit than the pin, each a fault of the run and never a skip
  (`tests/reader/`).
- **A UUID in a larger text is read from a slice of it**, and an index counts from the slice's start
  (`a_range_of_a_larger_text_is_read_as_if_it_were_alone`).
- **The version is answered in the `Ietf` variant alone**, and the Nil and Max UUIDs have none
  (`the_crates_own_version_answers_in_every_variant`, and the suite's `choice-versions`).
- **The time is answered for versions 1, 6 and 7 of the `Ietf` variant alone**, version 1's fields
  in the order of Appendix A.1, and milliseconds rounded toward the past
  (`random_texts_are_read_as_a_second_reading_reads_them`, and the suite's `times` and
  `choice-times`).
- **The order, the equality, the hash and the text are the crate's**, and the order is by the
  octets as unsigned numbers (`the_order_is_by_the_octets_as_unsigned_numbers`,
  `equality_and_the_hash_are_of_the_octets`, `the_text_is_lower_case_with_hyphens`).
- **15 octets and 17 are no UUID**, which the crate's `from_slice` refuses and drops none
  (`octets_of_another_number_than_16_make_no_uuid`).
- **A list of an option is a set**: one that names a thing twice admits what it would named once
  (`a_list_that_names_a_thing_twice_admits_what_it_would_named_once`).
- **Options that admit nothing make no format**: an empty list, a version above 15, and `versions`
  beside `variants` without `Ietf` (`an_empty_list_makes_no_format`,
  `a_version_that_is_no_version_makes_no_format`,
  `versions_beside_variants_without_the_ietf_make_no_format`).
- **`variants` is judged before `versions`**, and `versions` refuses a UUID of a variant that has
  none (`the_variants_are_judged_before_the_versions`).
- **Two formats are equal when their options in force are**: the same set of variants, all four
  being the same as none given, and the same set of versions or none, whatever order or repetition
  their lists had. Two that answer every UUID alike may be unequal, and an unset `versions` is not
  every version (`two_formats_are_equal_when_their_options_in_force_are`); a format built again from
  its accessors is equal to the first (`a_format_built_again_from_its_accessors_is_equal`).
- **Every read agrees with a second reading** of random texts, written from the layout of the text
  and from the 128 bits as one number, and no text panics (`tests/second_reading.rs`).
- **`UuidParserError`, `Reason`, `Constraint` and `Form` are `#[non_exhaustive]`**, so that a new
  reason breaks no caller, and so are the two variants of `UuidParserError`, which a `compile_fail`
  doctest on the type holds: a program cannot make one. `BuildError` is no enum, and its private
  field does the same work, held by a `compile_fail` doctest on it. `Variant` is the four there are,
  and is not (`the_errors_and_their_enums_may_gain_a_member`,
  `the_variants_are_the_four_there_are`).
- **Every public type is `Send`, `Sync`, `UnwindSafe`, `RefUnwindSafe`, `Copy` and `Debug`**, which
  `tests/surface.rs` asserts where it is compiled, and a refusal has no `source`
  (`a_refusal_is_one_error_with_no_source`).
- **`UuidFormat::STANDARD`, `COMPACT`, `BRACED`, the builder and its setters work in a constant**,
  so that a format with options is a `static` (`a_format_and_a_builder_can_be_constants`,
  `a_format_with_options_can_be_a_static`).
- **A list given twice to a setter replaces the first**, for each setter
  (`a_list_given_twice_replaces_the_first`).
- **`Cargo.toml` asks for the oldest `uuid` that works, and no feature of it**, and its one feature
  is `alloc`, on by default. `scripts/test-lowest.sh` runs the tests on that `uuid`
  (`the_one_dependency_is_the_uuid_crate_with_no_feature`). The library builds without `alloc`
  (the CI's build with `--no-default-features`).
