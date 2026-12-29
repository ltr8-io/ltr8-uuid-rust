//! What the suite cannot hold of the options: a list that names a thing twice, a version no whole
//! number of 0 to 15 is, when two formats are equal, and which option refuses first.

use ltr8_uuid::{Constraint, UuidFormat, UuidParserError, Variant};

/// A UUID of each variant and several versions, as the suite's cases are.
const V4: &str = "919108f7-52d1-4320-9bac-f847db4148a8";
const V7: &str = "017f22e2-79b0-7cc3-98c4-dc0c0c07398f";
const NIL: &str = "00000000-0000-0000-0000-000000000000";
const MAX: &str = "ffffffff-ffff-ffff-ffff-ffffffffffff";
const ALL_VERSIONS: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const MICROSOFT: &str = "f81d4fae-7dec-11d0-c765-00a0c91e6bf6";

fn constraint(format: &UuidFormat, text: &str) -> Option<Constraint> {
    match format.read(text) {
        Ok(_) => None,
        Err(UuidParserError::Constraint { constraint, .. }) => Some(constraint),
        Err(other) => panic!("{other:?}"),
    }
}

/// A list is a set: naming a thing twice admits what naming it once does.
#[test]
fn a_list_that_names_a_thing_twice_admits_what_it_would_named_once() {
    let once = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .versions(&[4])
        .build()
        .expect("a format");
    let twice = UuidFormat::builder()
        .variants(&[Variant::Ietf, Variant::Ietf])
        .versions(&[4, 4, 4])
        .build()
        .expect("a format");
    assert_eq!(once, twice);
    for text in [V4, V7, NIL, MAX, MICROSOFT] {
        assert_eq!(once.read(text), twice.read(text), "{text}");
    }
    assert!(twice.read(V4).is_ok());
    assert_eq!(constraint(&twice, V7), Some(Constraint::Versions));
}

/// A version is 0 to 15: 16 and 255 are refused where the format is built, as is a list holding one
/// among others that are right.
#[test]
fn a_version_that_is_no_version_makes_no_format() {
    for versions in [
        vec![16],
        vec![255],
        vec![4, 16],
        vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
    ] {
        assert!(
            UuidFormat::builder().versions(&versions).build().is_err(),
            "{versions:?}"
        );
    }
    let every = UuidFormat::builder()
        .versions(&ALL_VERSIONS)
        .build()
        .expect("a format");
    assert!(every.read(V4).is_ok() && every.read(V7).is_ok());
    // 0 and 15 are versions, though the RFC gives them no meaning.
    assert!(UuidFormat::builder().versions(&[0, 15]).build().is_ok());
    // A list given again replaces the first, and the last version it had out of range is not kept.
    let replaced = UuidFormat::builder().versions(&[16]).versions(&[4]).build();
    assert_eq!(replaced.map(|format| format.read(V4).is_ok()), Ok(true));
}

/// An empty list admits nothing, and is refused where the format is built, whichever it is and
/// whatever stands beside it.
#[test]
fn an_empty_list_makes_no_format() {
    assert!(UuidFormat::builder().variants(&[]).build().is_err());
    assert!(UuidFormat::builder().versions(&[]).build().is_err());
    assert!(
        UuidFormat::builder()
            .variants(&[])
            .versions(&[4])
            .build()
            .is_err()
    );
    assert!(
        UuidFormat::builder()
            .variants(&[Variant::Ietf])
            .versions(&[])
            .build()
            .is_err()
    );
    // Not given is no list.
    assert_eq!(UuidFormat::builder().build(), Ok(UuidFormat::STANDARD));
}

/// `versions` with a `variants` that leaves out the IETF variant would admit nothing.
#[test]
fn versions_beside_variants_without_the_ietf_make_no_format() {
    for variants in [
        vec![Variant::NcsCompatible],
        vec![Variant::MicrosoftCompatible, Variant::ReservedFuture],
    ] {
        let built = UuidFormat::builder()
            .variants(&variants)
            .versions(&[4])
            .build();
        assert!(built.is_err(), "{variants:?}");
    }
    let built = UuidFormat::builder()
        .variants(&[Variant::Ietf, Variant::ReservedFuture])
        .versions(&[4])
        .build();
    assert!(built.is_ok());
}

/// `variants` is judged before `versions`, and `versions` refuses a UUID of a variant with no
/// version, the Nil and the Max UUIDs among them.
#[test]
fn the_variants_are_judged_before_the_versions() {
    let both = UuidFormat::builder()
        .variants(&[Variant::Ietf, Variant::NcsCompatible])
        .versions(&[4])
        .build()
        .expect("a format");
    assert_eq!(constraint(&both, V4), None);
    assert_eq!(constraint(&both, V7), Some(Constraint::Versions));
    assert_eq!(constraint(&both, NIL), Some(Constraint::Versions));
    assert_eq!(constraint(&both, MAX), Some(Constraint::Variants));
    assert_eq!(constraint(&both, MICROSOFT), Some(Constraint::Variants));
    let only = UuidFormat::builder()
        .versions(&[4])
        .build()
        .expect("a format");
    assert_eq!(constraint(&only, MAX), Some(Constraint::Versions));
    // A text that is no UUID is refused for that first.
    assert!(matches!(
        both.read("x"),
        Err(UuidParserError::Syntax { .. })
    ));
}

/// The refusal names the option and what the options judged, the variant and the four version
/// bits, and holds nothing else of the UUID that was read.
#[test]
fn the_refusal_of_an_option_holds_nothing_of_the_uuid_but_what_was_judged() {
    let format = UuidFormat::builder()
        .versions(&[4])
        .build()
        .expect("a format");
    let Err(refusal @ UuidParserError::Constraint { constraint, .. }) = format.read(V7) else {
        panic!("admitted")
    };
    assert_eq!(constraint, Constraint::Versions);
    // The whole of the error is the option and six bits: its Debug and its message hold no digit
    // of the UUID.
    assert_eq!(
        format!("{refusal:?}"),
        "Constraint { constraint: Versions, variant: Ietf, version_bits: 7 }"
    );
    let shown = format!("{refusal:?} {refusal}").to_lowercase();
    assert!(!shown.contains("017f") && !shown.contains("79b0"));
}

/// Two formats are equal when their options in force are: the same set of variants, all four being
/// the same as none given, and the same set of versions or none, whatever order or repetition their
/// lists had. Unset `versions` is not every version: it admits the Nil UUID, which every version
/// refuses. Two formats that answer every UUID alike may be unequal.
#[test]
fn two_formats_are_equal_when_their_options_in_force_are() {
    let a = UuidFormat::builder()
        .variants(&[Variant::Ietf, Variant::NcsCompatible])
        .versions(&[4, 7])
        .build();
    let b = UuidFormat::builder()
        .variants(&[Variant::NcsCompatible, Variant::Ietf])
        .versions(&[7, 4, 7])
        .build();
    assert_eq!(a, b);
    let every_variant = UuidFormat::builder()
        .variants(&[
            Variant::NcsCompatible,
            Variant::Ietf,
            Variant::MicrosoftCompatible,
            Variant::ReservedFuture,
        ])
        .build();
    assert_eq!(every_variant, Ok(UuidFormat::STANDARD));
    let every_version = UuidFormat::builder()
        .versions(&ALL_VERSIONS)
        .build()
        .expect("a format");
    assert_ne!(every_version, UuidFormat::STANDARD);
    assert!(UuidFormat::STANDARD.read(NIL).is_ok() && every_version.read(NIL).is_err());
    assert_ne!(
        a,
        UuidFormat::builder()
            .variants(&[Variant::Ietf])
            .versions(&[4, 7])
            .build()
    );
    assert_ne!(
        a,
        UuidFormat::builder()
            .variants(&[Variant::Ietf, Variant::NcsCompatible])
            .versions(&[4])
            .build()
    );

    // `Ietf` alone, and `Ietf` with every version listed, answer every UUID alike, and are unequal:
    // their options in force differ.
    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .expect("a format");
    let ietf_every_version = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .versions(&ALL_VERSIONS)
        .build()
        .expect("a format");
    assert_ne!(ietf, ietf_every_version);
    let mut asked = 0;
    for variant in 0..16u8 {
        for version in 0..16u8 {
            let mut octets = *ltr8_uuid::Uuid::parse_str(V4).expect("a UUID").as_bytes();
            octets[6] = (version << 4) | (octets[6] & 15);
            octets[8] = (variant << 4) | (octets[8] & 15);
            let uuid = ltr8_uuid::Uuid::from_bytes(octets);
            let text = uuid.hyphenated().to_string();
            assert_eq!(ietf.read(&text), ietf_every_version.read(&text), "{text}");
            assert_eq!(ietf.is_writable(uuid), ietf_every_version.is_writable(uuid));
            asked += 1;
        }
    }
    assert_eq!(asked, 256);
}

/// A list given twice replaces the first, for each setter, by two lists that are valid and differ.
#[test]
fn a_list_given_twice_replaces_the_first() {
    let variants = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .variants(&[Variant::NcsCompatible])
        .build()
        .expect("a format");
    assert_eq!(constraint(&variants, V4), Some(Constraint::Variants));
    assert_eq!(constraint(&variants, NIL), None);
    assert_eq!(
        Ok(variants),
        UuidFormat::builder()
            .variants(&[Variant::NcsCompatible])
            .build()
    );
    let versions = UuidFormat::builder()
        .versions(&[4])
        .versions(&[7])
        .build()
        .expect("a format");
    assert_eq!(constraint(&versions, V4), Some(Constraint::Versions));
    assert_eq!(constraint(&versions, V7), None);
    assert_eq!(Ok(versions), UuidFormat::builder().versions(&[7]).build());
}

/// A format with options is built where the program is compiled, and held in a `static`.
static RANDOM: UuidFormat = match UuidFormat::builder()
    .variants(&[Variant::Ietf])
    .versions(&[4, 7])
    .build()
{
    Ok(format) => format,
    Err(_) => panic!("no such format"),
};

#[test]
fn a_format_with_options_can_be_a_static() {
    assert!(RANDOM.read(V4).is_ok() && RANDOM.read(V7).is_ok());
    assert_eq!(constraint(&RANDOM, NIL), Some(Constraint::Variants));
    assert_eq!(
        Ok(RANDOM),
        UuidFormat::builder()
            .variants(&[Variant::Ietf])
            .versions(&[7, 4])
            .build()
    );
    // The same options that no format has are refused in a constant too.
    const REFUSED: Result<UuidFormat, ltr8_uuid::BuildError> =
        UuidFormat::builder().versions(&[16]).build();
    assert!(REFUSED.is_err());
}
