//! What a program that uses the library sees: the types, the errors and the format.
#![deny(unreachable_patterns)]

use std::collections::HashSet;
use std::error::Error;
use std::panic::{RefUnwindSafe, UnwindSafe};

use ltr8_uuid::{
    BuildError, Constraint, Form, Reason, Sink, Uuid, UuidFormat, UuidFormatBuilder,
    UuidParserError, Variant,
};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

fn parse(text: &str) -> Result<Uuid, UuidParserError> {
    UuidFormat::STANDARD.read(text)
}

/// Every public type is sent between threads, shared, and unwound through, is `Copy`, and has
/// `Debug`: a field that is not would take one away in silence. The assertion is made when the
/// tests are compiled, and a type that loses one does not compile.
const _: () = {
    const fn all<
        T: Send + Sync + UnwindSafe + RefUnwindSafe + std::fmt::Debug + Clone + Copy + 'static,
    >() {
    }
    all::<UuidFormat>();
    all::<UuidFormatBuilder>();
    all::<UuidParserError>();
    all::<BuildError>();
    all::<Reason>();
    all::<Constraint>();
    all::<Variant>();
    all::<Form>();
};

/// The two sinks are the host's types, each sent and shared as the host's type is.
#[test]
fn the_sinks_are_a_string_and_octets() {
    fn sink<T: Sink + Send + Sync + UnwindSafe + RefUnwindSafe + Default>() -> T {
        T::default()
    }
    let mut text: String = sink();
    let mut octets: Vec<u8> = sink();
    UuidFormat::STANDARD.write(&mut text, Uuid::nil()).unwrap();
    UuidFormat::STANDARD
        .write(&mut octets, Uuid::nil())
        .unwrap();
    assert_eq!(text.as_bytes(), octets);
}

/// The format of no option is a constant, so a program holds one in a `static`, and it is the
/// default and what a builder given nothing makes.
const ANY: UuidFormat = UuidFormat::STANDARD;
static BUILDER: UuidFormatBuilder = UuidFormat::builder();
/// The formats of the other forms are constants too, and so is the accessor of the form.
const COMPACT: UuidFormat = UuidFormat::COMPACT;
static BRACED: UuidFormat = UuidFormat::BRACED;
const BRACED_FORM: Form = UuidFormat::BRACED.form();

#[test]
fn a_format_and_a_builder_can_be_constants() {
    assert_eq!(ANY.read(TEXT), parse(TEXT));
    assert_eq!(BUILDER.build(), Ok(ANY));
    assert_eq!(UuidFormatBuilder::default(), BUILDER);
    assert_eq!(UuidFormat::default(), ANY);
    assert_eq!(BUILDER.form(Form::Compact).build(), Ok(COMPACT));
    assert_eq!(BUILDER.form(BRACED_FORM).build(), Ok(BRACED));
}

/// A format built again from what its accessors answer is equal to the first, and reads and writes
/// as it does. `variants` answers nothing where every variant is admitted, as where it is not
/// given, and `versions` answers a list where one is given, every version among them.
#[test]
fn a_format_built_again_from_its_accessors_is_equal() {
    let all = [
        Variant::NcsCompatible,
        Variant::Ietf,
        Variant::MicrosoftCompatible,
        Variant::ReservedFuture,
    ];
    let every: Vec<u8> = (0..16).collect();
    let formats = [
        UuidFormat::STANDARD,
        UuidFormat::builder().variants(&all).build().unwrap(),
        UuidFormat::builder().versions(&every).build().unwrap(),
        UuidFormat::builder()
            .variants(&[Variant::ReservedFuture, Variant::Ietf])
            .versions(&[7, 0, 7, 15])
            .build()
            .unwrap(),
        UuidFormat::builder()
            .variants(&[Variant::NcsCompatible])
            .build()
            .unwrap(),
        UuidFormat::COMPACT,
        UuidFormat::builder()
            .form(Form::Braced)
            .versions(&[4])
            .build()
            .unwrap(),
    ];
    let answers = [
        (None, None),
        (None, None),
        (None, Some(every.clone())),
        (
            Some(vec![Variant::Ietf, Variant::ReservedFuture]),
            Some(vec![0, 7, 15]),
        ),
        (Some(vec![Variant::NcsCompatible]), None),
        (None, None),
        (None, Some(vec![4])),
    ];
    for (format, (variants, versions)) in formats.into_iter().zip(answers) {
        assert_eq!(format.variants().map(<[_]>::to_vec), variants, "{format:?}");
        assert_eq!(format.versions().map(<[_]>::to_vec), versions, "{format:?}");
        let mut builder = UuidFormat::builder().form(format.form());
        if let Some(variants) = format.variants() {
            builder = builder.variants(variants);
        }
        if let Some(versions) = format.versions() {
            builder = builder.versions(versions);
        }
        assert_eq!(builder.build(), Ok(format));
    }
    // The accessors are constants too.
    const LISTED: Option<&[u8]> = ANY.versions();
    assert_eq!(LISTED, None);
}

/// The errors, their enums and the form may gain a member, so a `match` has an arm for the rest.
/// With `unreachable_patterns` denied, the arm is a fault where the enum is not
/// `#[non_exhaustive]`.
#[test]
fn the_errors_and_their_enums_may_gain_a_member() {
    let refusal = parse("").expect_err("refused");
    let named = match refusal {
        UuidParserError::Syntax { reason, .. } => match reason {
            Reason::Digit | Reason::Separator => "other",
            Reason::Length => "length",
            _ => "a reason to come",
        },
        UuidParserError::Constraint { constraint, .. } => match constraint {
            Constraint::Variants | Constraint::Versions => "constraint",
            _ => "an option to come",
        },
        _ => "a refusal to come",
    };
    assert_eq!(named, "length");
    let form = match UuidFormat::STANDARD.form() {
        Form::Hyphenated => "hyphenated",
        Form::Compact | Form::Braced => "other",
        _ => "a form to come",
    };
    assert_eq!(form, "hyphenated");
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
    let format = UuidFormat::builder()
        .versions(&[4])
        .build()
        .expect("a format");
    let refusal = format.read(TEXT).expect_err("refused");
    assert!(refusal.source().is_none());
    let built = UuidFormat::builder()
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

/// The one runtime dependency is the `uuid` crate, with none of its features, at the oldest version
/// that works, which `scripts/test-lowest.sh` runs the tests on; and the library's one feature is
/// `alloc`.
#[test]
fn the_one_dependency_is_the_uuid_crate_with_no_feature() {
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
        ["uuid = { version = \"1.6.0\", default-features = false }"]
    );
    assert_eq!(section("dev-dependencies"), ["serde_json = \"1.0.30\""]);
    // The one feature, on by default, is the writes into a `String` or a `Vec<u8>`.
    assert_eq!(section("features"), ["default = [\"alloc\"]", "alloc = []"]);
    let lowest = include_str!("../scripts/test-lowest.sh");
    assert!(
        lowest.contains("uuid --precise 1.6.0") && lowest.contains("serde_json --precise 1.0.30")
    );
}
