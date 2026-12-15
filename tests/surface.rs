//! What a program that uses the library sees: the types, the errors and the parser.
#![deny(unreachable_patterns)]

use std::collections::HashSet;
use std::error::Error;
use std::panic::{RefUnwindSafe, UnwindSafe};

use ltr8_uuid::{
    BuildError, Constraint, Reason, Uuid, UuidError, UuidParser, UuidParserBuilder, Variant, parse,
};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// Every public type is sent between threads, shared, and unwound through, and has `Debug`: a
/// field that is not would take one away in silence.
#[test]
fn the_types_are_send_sync_unwind_safe_and_debug() {
    fn all<
        T: Send + Sync + UnwindSafe + RefUnwindSafe + std::fmt::Debug + Clone + Copy + 'static,
    >() {
    }
    all::<UuidParser>();
    all::<UuidParserBuilder>();
    all::<UuidError>();
    all::<BuildError>();
    all::<Reason>();
    all::<Constraint>();
    all::<Variant>();
}

/// A parser of every UUID is a constant, so a program holds one in a `static`.
const ANY: UuidParser = UuidParser::ANY;
static BUILDER: UuidParserBuilder = UuidParser::builder();

#[test]
fn a_parser_and_a_builder_can_be_constants() {
    assert_eq!(ANY.parse(TEXT), parse(TEXT));
    assert_eq!(BUILDER.build(), Ok(ANY));
    assert_eq!(UuidParserBuilder::default(), BUILDER);
}

/// The errors and their enums may gain a member, so a `match` has an arm for the rest. With
/// `unreachable_patterns` denied, the arm is a fault where the enum is not `#[non_exhaustive]`.
#[test]
fn the_errors_and_their_enums_may_gain_a_member() {
    let refusal = parse("").expect_err("refused");
    let named = match refusal {
        UuidError::Syntax { reason, .. } => match reason {
            Reason::Digit | Reason::Separator => "other",
            Reason::Length => "length",
            _ => "a reason to come",
        },
        UuidError::Constraint { constraint, .. } => match constraint {
            Constraint::Variants | Constraint::Versions => "constraint",
            _ => "an option to come",
        },
        _ => "a refusal to come",
    };
    assert_eq!(named, "length");
}

/// The variants are the four there can be, so a `match` on one needs no arm for more.
#[test]
fn the_variants_are_the_four_there_are() {
    let named = |variant| match variant {
        Variant::NcsCompatible => 0,
        Variant::Ietf => 1,
        Variant::MicrosoftCompatible => 2,
        Variant::ReservedFuture => 3,
    };
    let all = [
        Variant::NcsCompatible,
        Variant::Ietf,
        Variant::MicrosoftCompatible,
        Variant::ReservedFuture,
    ];
    assert_eq!(all.map(named), [0, 1, 2, 3]);
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), 4);
}

/// A refusal shows what it is once, and has no other error under it, so a walk of the chain does
/// not print it twice. The messages are held whole in `tests/messages.rs`.
#[test]
fn a_refusal_is_one_error_with_no_source() {
    let refusal = parse("f81d4fae-7dec").expect_err("refused");
    assert!(refusal.source().is_none());
    let parser = UuidParser::builder()
        .versions(&[4])
        .build()
        .expect("a parser");
    let refusal = parser.parse(TEXT).expect_err("refused");
    assert!(refusal.source().is_none());
    let built = UuidParser::builder()
        .variants(&[])
        .build()
        .expect_err("refused");
    assert!(built.source().is_none());
}

/// The library's `Uuid` is the `uuid` crate's, whose type it exports, so a program names one type.
#[test]
fn the_uuid_is_the_crates() {
    let id: uuid::Uuid = parse(TEXT).expect("a UUID");
    let same: Uuid = id;
    assert_eq!(same, id);
    assert_eq!(std::mem::size_of::<Uuid>(), 16);
}

/// The runtime dependencies are the `uuid` crate, with none of its features, at the oldest version
/// that works, and ltr8-unicode-units, which counts a refusal's length in code points.
/// `scripts/test-lowest.sh` runs the tests on the oldest of each.
#[test]
fn the_dependencies_are_the_uuid_crate_with_no_feature_and_ltr8_unicode_units() {
    let manifest = include_str!("../Cargo.toml");
    let section = |name: &str| -> Vec<&str> {
        let after = manifest
            .split(&format!("[{name}]\n"))
            .nth(1)
            .expect("a section");
        let lines = after.lines().take_while(|line| !line.starts_with('['));
        lines
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect()
    };
    assert_eq!(
        section("dependencies"),
        [
            "uuid = { version = \"1.6.0\", default-features = false }",
            "ltr8-unicode-units = \"1.0\""
        ]
    );
    assert_eq!(section("dev-dependencies"), ["serde_json = \"1.0.30\""]);
    let lowest = include_str!("../scripts/test-lowest.sh");
    assert!(
        lowest.contains("uuid --precise 1.6.0")
            && lowest.contains("ltr8-unicode-units --precise 1.0.0")
            && lowest.contains("serde_json --precise 1.0.30")
    );
}
