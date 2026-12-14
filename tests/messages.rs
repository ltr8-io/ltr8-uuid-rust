//! The messages and the `Debug` of the refusals, whole. A message is each port's own and is for
//! reading, but it holds nothing of the text, and a test that compared less would let a refused
//! byte into it.

use ltr8_uuid::{BuildError, UuidParser, Variant, parse};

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
            "the text is longer than 36 bytes",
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
        let refusal = parse(text).expect_err(text);
        assert_eq!(refusal.to_string(), message, "{text:?}");
        assert_eq!(format!("{refusal:?}"), debug, "{text:?}");
    }
}

/// A refusal for an option holds the UUID that was read, and says which option refused it.
#[test]
fn a_refusal_of_an_option_names_the_option_and_holds_the_uuid() {
    let versions = UuidParser::builder()
        .versions(&[4])
        .build()
        .expect("a parser");
    let refusal = versions.parse(TEXT).expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "the version is not one of the parser's versions"
    );
    let id = parse(TEXT).expect("a UUID");
    assert_eq!(
        format!("{refusal:?}"),
        format!("Constraint {{ constraint: Versions, uuid: {id:?} }}")
    );
    let variants = UuidParser::builder()
        .variants(&[Variant::Ietf])
        .build()
        .expect("a parser");
    let refusal = variants
        .parse("00000000-0000-0000-0000-000000000000")
        .expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "the variant is not one of the parser's variants"
    );
}

/// Each reason that options make no parser, in words.
#[test]
fn a_build_refusal_says_why() {
    let built = |builder: ltr8_uuid::UuidParserBuilder| builder.build().expect_err("refused");
    let messages = [
        (
            built(UuidParser::builder().variants(&[])),
            "variants is empty, so it admits nothing",
        ),
        (
            built(UuidParser::builder().versions(&[])),
            "versions is empty, so it admits nothing",
        ),
        (
            built(UuidParser::builder().versions(&[4, 16])),
            "a version is above 15, and no UUID has one",
        ),
        (
            built(
                UuidParser::builder()
                    .variants(&[Variant::MicrosoftCompatible])
                    .versions(&[4]),
            ),
            "versions is given and variants is without Ietf, the only variant with a version",
        ),
    ];
    for (refusal, message) in messages {
        assert_eq!(refusal.to_string(), message);
    }
    let refusal: BuildError = built(UuidParser::builder().variants(&[]));
    assert_eq!(
        format!("{refusal:?}"),
        "BuildError(\"variants is empty, so it admits nothing\")"
    );
}

/// A parser and a builder show the lists they were made from, and not the bits that hold them.
#[test]
fn a_parser_shows_its_lists() {
    assert_eq!(
        format!("{:?}", UuidParser::ANY),
        "UuidParser { variants: [NcsCompatible, Ietf, MicrosoftCompatible, ReservedFuture], \
         versions: None }"
    );
    let parser = UuidParser::builder()
        .variants(&[Variant::ReservedFuture, Variant::Ietf])
        .versions(&[7, 4, 4])
        .build()
        .expect("a parser");
    assert_eq!(
        format!("{parser:?}"),
        "UuidParser { variants: [Ietf, ReservedFuture], versions: Some([4, 7]) }"
    );
    assert_eq!(
        format!("{:?}", UuidParser::builder().versions(&[16])),
        "UuidParserBuilder { variants: None, versions: Some([]), out_of_range: true }"
    );
    let pretty = format!("{:#?}", UuidParser::builder().variants(&[Variant::Ietf]));
    assert_eq!(
        pretty.lines().collect::<Vec<_>>(),
        [
            "UuidParserBuilder {",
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
