//! The messages and the `Debug` of the refusals, whole. A message is each port's own and is for
//! reading, but it holds nothing of the text, and a test that compared less would let a refused
//! byte into it.

use ltr8_uuid::{BuildError, Form, UuidFormat, Variant};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// Each refusal of the 36 characters, by the text refused: its message, and its `Debug`.
#[test]
fn a_refusal_of_the_syntax_says_what_and_where_and_nothing_of_the_text() {
    let long = format!("{TEXT}0");
    let bad_digit = TEXT.replace("a765", "a7z5");
    let bad_hyphen = TEXT.replace("7dec-11d0", "7dec+11d0");
    let cases: [(&str, &str, &str); 12] = [
        (
            "",
            "the text ends at byte 0, and a UUID has 36",
            "Syntax { reason: Length, index: 0, form: Hyphenated }",
        ),
        (
            &TEXT[..13],
            "the text ends at byte 13, and a UUID has 36",
            "Syntax { reason: Length, index: 13, form: Hyphenated }",
        ),
        (
            &TEXT[..35],
            "the text ends at byte 35, and a UUID has 36",
            "Syntax { reason: Length, index: 35, form: Hyphenated }",
        ),
        (
            &long,
            "the text is longer than 36 bytes, at byte 36",
            "Syntax { reason: Length, index: 36, form: Hyphenated }",
        ),
        (
            &bad_digit,
            "no hexadecimal digit at byte 21",
            "Syntax { reason: Digit, index: 21, form: Hyphenated }",
        ),
        (
            &bad_hyphen,
            "no hyphen at byte 13",
            "Syntax { reason: Separator, index: 13, form: Hyphenated }",
        ),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}",
            "no hexadecimal digit at byte 0",
            "Syntax { reason: Digit, index: 0, form: Hyphenated }",
        ),
        (
            "1-2-3-4-5",
            "no hexadecimal digit at byte 1",
            "Syntax { reason: Digit, index: 1, form: Hyphenated }",
        ),
        (
            "f81d4fae\u{e9}",
            "no hyphen at byte 8",
            "Syntax { reason: Separator, index: 8, form: Hyphenated }",
        ),
        (
            &TEXT[..8],
            "the text ends at byte 8, and a UUID has 36",
            "Syntax { reason: Length, index: 8, form: Hyphenated }",
        ),
        (
            &TEXT[..9],
            "the text ends at byte 9, and a UUID has 36",
            "Syntax { reason: Length, index: 9, form: Hyphenated }",
        ),
        (
            "f81d4fae-7dec-11d0-a765-00a0c91e6bfz",
            "no hexadecimal digit at byte 35",
            "Syntax { reason: Digit, index: 35, form: Hyphenated }",
        ),
    ];
    for (text, message, debug) in cases {
        let refusal = UuidFormat::STANDARD.read(text).expect_err(text);
        assert_eq!(refusal.to_string(), message, "{text:?}");
        assert_eq!(format!("{refusal:?}"), debug, "{text:?}");
    }
}

/// Each refusal of the other forms: the same words as the 36 characters', with the form's length,
/// and a brace's own where a brace belongs.
#[test]
fn a_refusal_of_another_form_says_what_and_where_and_nothing_of_the_text() {
    let compact = TEXT.replace('-', "");
    let braced = format!("{{{TEXT}}}");
    let (c, b) = (UuidFormat::COMPACT, UuidFormat::BRACED);
    let long_compact = format!("{compact}0");
    let long_braced = format!("{braced}}}");
    let braced_digit = braced.replace("a765", "a7z5");
    let braced_hyphen = braced.replace("7dec-11d0", "7dec+11d0");
    let cases: [(UuidFormat, &str, &str, &str); 12] = [
        (
            c,
            "",
            "the text ends at byte 0, and a UUID has 32",
            "Syntax { reason: Length, index: 0, form: Compact }",
        ),
        (
            c,
            &compact[..31],
            "the text ends at byte 31, and a UUID has 32",
            "Syntax { reason: Length, index: 31, form: Compact }",
        ),
        (
            c,
            &long_compact,
            "the text is longer than 32 bytes, at byte 32",
            "Syntax { reason: Length, index: 32, form: Compact }",
        ),
        (
            c,
            TEXT,
            "no hexadecimal digit at byte 8",
            "Syntax { reason: Digit, index: 8, form: Compact }",
        ),
        (
            b,
            "",
            "the text ends at byte 0, and a UUID has 38",
            "Syntax { reason: Length, index: 0, form: Braced }",
        ),
        (
            b,
            &braced[..37],
            "the text ends at byte 37, and a UUID has 38",
            "Syntax { reason: Length, index: 37, form: Braced }",
        ),
        (
            b,
            &long_braced,
            "the text is longer than 38 bytes, at byte 38",
            "Syntax { reason: Length, index: 38, form: Braced }",
        ),
        (
            b,
            TEXT,
            "no opening brace at byte 0",
            "Syntax { reason: Separator, index: 0, form: Braced }",
        ),
        (
            b,
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf60}",
            "no closing brace at byte 37",
            "Syntax { reason: Separator, index: 37, form: Braced }",
        ),
        (
            b,
            &braced_hyphen,
            "no hyphen at byte 14",
            "Syntax { reason: Separator, index: 14, form: Braced }",
        ),
        (
            b,
            &braced_digit,
            "no hexadecimal digit at byte 22",
            "Syntax { reason: Digit, index: 22, form: Braced }",
        ),
        (
            b,
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf}",
            "no hexadecimal digit at byte 36",
            "Syntax { reason: Digit, index: 36, form: Braced }",
        ),
    ];
    for (format, text, message, debug) in cases {
        let refusal = format.read(text).expect_err(text);
        assert_eq!(refusal.to_string(), message, "{format:?} {text:?}");
        assert_eq!(format!("{refusal:?}"), debug, "{format:?} {text:?}");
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
        "UuidFormat { form: Hyphenated, variants: [NcsCompatible, Ietf, MicrosoftCompatible, \
         ReservedFuture], versions: None }"
    );
    let format = UuidFormat::builder()
        .form(Form::Braced)
        .variants(&[Variant::ReservedFuture, Variant::Ietf])
        .versions(&[7, 4, 4])
        .build()
        .expect("a format");
    assert_eq!(
        format!("{format:?}"),
        "UuidFormat { form: Braced, variants: [Ietf, ReservedFuture], versions: Some([4, 7]) }"
    );
    assert_eq!(
        format!("{:?}", UuidFormat::builder().versions(&[16])),
        "UuidFormatBuilder { form: Hyphenated, variants: None, versions: Some([]), \
         out_of_range: true }"
    );
    let pretty = format!(
        "{:#?}",
        UuidFormat::builder()
            .form(Form::Compact)
            .variants(&[Variant::Ietf])
    );
    assert_eq!(
        pretty.lines().collect::<Vec<_>>(),
        [
            "UuidFormatBuilder {",
            "    form: Compact,",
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
