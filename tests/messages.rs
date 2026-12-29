//! The messages and the `Debug` of the refusals, whole. A message is each port's own and is for
//! reading, but it holds nothing of the text, and a test that compared less would let a refused
//! byte into it.

use ltr8_uuid::{BuildError, UuidFormat, Variant};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// Each refusal, by the text refused: its message, and its `Debug`.
#[test]
fn a_refusal_of_the_syntax_says_what_and_where_and_nothing_of_the_text() {
    let long = format!("{TEXT}0");
    let bad_digit = TEXT.replace("a765", "a7z5");
    let bad_hyphen = TEXT.replace("7dec-11d0", "7dec+11d0");
    let cases: [(&str, &str, &str); 12] = [
        (
            "",
            "the text ends at byte 0, and a UUID has 36",
            "Syntax { reason: Length, index: 0 }",
        ),
        (
            &TEXT[..13],
            "the text ends at byte 13, and a UUID has 36",
            "Syntax { reason: Length, index: 13 }",
        ),
        (
            &TEXT[..35],
            "the text ends at byte 35, and a UUID has 36",
            "Syntax { reason: Length, index: 35 }",
        ),
        (
            &long,
            "the text is longer than 36 bytes, at byte 36",
            "Syntax { reason: Length, index: 36 }",
        ),
        (
            &bad_digit,
            "no hexadecimal digit at byte 21",
            "Syntax { reason: Digit, index: 21 }",
        ),
        (
            &bad_hyphen,
            "no hyphen at byte 13",
            "Syntax { reason: Separator, index: 13 }",
        ),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}",
            "no hexadecimal digit at byte 0",
            "Syntax { reason: Digit, index: 0 }",
        ),
        (
            "1-2-3-4-5",
            "no hexadecimal digit at byte 1",
            "Syntax { reason: Digit, index: 1 }",
        ),
        (
            "f81d4fae\u{e9}",
            "no hyphen at byte 8",
            "Syntax { reason: Separator, index: 8 }",
        ),
        (
            &TEXT[..8],
            "the text ends at byte 8, and a UUID has 36",
            "Syntax { reason: Length, index: 8 }",
        ),
        (
            &TEXT[..9],
            "the text ends at byte 9, and a UUID has 36",
            "Syntax { reason: Length, index: 9 }",
        ),
        (
            "f81d4fae-7dec-11d0-a765-00a0c91e6bfz",
            "no hexadecimal digit at byte 35",
            "Syntax { reason: Digit, index: 35 }",
        ),
    ];
    for (text, message, debug) in cases {
        let refusal = UuidFormat::STANDARD.read(text).expect_err(text);
        assert_eq!(refusal.to_string(), message, "{text:?}");
        assert_eq!(format!("{refusal:?}"), debug, "{text:?}");
    }
}

/// A refusal for an option says which option refused it, and holds nothing of the UUID.
#[test]
fn a_refusal_of_an_option_names_the_option_and_holds_nothing_of_the_uuid() {
    let versions = UuidFormat::builder()
        .versions(&[4])
        .build()
        .expect("a format");
    let refusal = versions.read(TEXT).expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "the version is not one of the format's versions"
    );
    assert_eq!(
        format!("{refusal:?}"),
        "Constraint { constraint: Versions, variant: Ietf, version_bits: 1 }"
    );
    let variants = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .expect("a format");
    let refusal = variants
        .read("00000000-0000-0000-0000-000000000000")
        .expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "the variant is not one of the format's variants"
    );
    assert_eq!(
        format!("{refusal:?}"),
        "Constraint { constraint: Variants, variant: NcsCompatible, version_bits: 0 }"
    );
    // A write's refusal is the read's, word for word.
    let mut sink = String::new();
    let written = variants
        .write(&mut sink, ltr8_uuid::Uuid::max())
        .expect_err("refused");
    assert_eq!(
        (written.to_string(), format!("{written:?}")),
        (
            "the variant is not one of the format's variants".into(),
            "Constraint { constraint: Variants, variant: ReservedFuture, version_bits: 15 }".into()
        )
    );
}

/// Each reason that options make no format, in words.
#[test]
fn a_build_refusal_says_why() {
    let built = |builder: ltr8_uuid::UuidFormatBuilder| builder.build().expect_err("refused");
    let messages = [
        (
            built(UuidFormat::builder().variants(&[])),
            "variants is empty, so it admits nothing",
        ),
        (
            built(UuidFormat::builder().versions(&[])),
            "versions is empty, so it admits nothing",
        ),
        (
            built(UuidFormat::builder().versions(&[4, 16])),
            "a version is above 15, and no UUID has one",
        ),
        (
            built(
                UuidFormat::builder()
                    .variants(&[Variant::MicrosoftCompatible])
                    .versions(&[4]),
            ),
            "versions is given and variants is without Ietf, the only variant with a version",
        ),
    ];
    for (refusal, message) in messages {
        assert_eq!(refusal.to_string(), message);
    }
    let refusal: BuildError = built(UuidFormat::builder().variants(&[]));
    assert_eq!(
        format!("{refusal:?}"),
        "BuildError(\"variants is empty, so it admits nothing\")"
    );
}

/// A format and a builder show the lists they were made from, and not the bits that hold them.
#[test]
fn a_format_shows_its_lists() {
    assert_eq!(
        format!("{:?}", UuidFormat::STANDARD),
        "UuidFormat { variants: [NcsCompatible, Ietf, MicrosoftCompatible, ReservedFuture], \
         versions: None }"
    );
    let format = UuidFormat::builder()
        .variants(&[Variant::ReservedFuture, Variant::Ietf])
        .versions(&[7, 4, 4])
        .build()
        .expect("a format");
    assert_eq!(
        format!("{format:?}"),
        "UuidFormat { variants: [Ietf, ReservedFuture], versions: Some([4, 7]) }"
    );
    assert_eq!(
        format!("{:?}", UuidFormat::builder().versions(&[16])),
        "UuidFormatBuilder { variants: None, versions: Some([]), out_of_range: true }"
    );
    let pretty = format!("{:#?}", UuidFormat::builder().variants(&[Variant::Ietf]));
    assert_eq!(
        pretty.lines().collect::<Vec<_>>(),
        [
            "UuidFormatBuilder {",
            "    variants: Some(",
            "        [",
            "            Ietf,",
            "        ],",
            "    ),",
            "    versions: None,",
            "    out_of_range: false,",
            "}",
        ]
    );
}
