//! The messages and the `Debug` of the refusals, whole. A message is each port's own and is for
//! reading, but it holds nothing of the text, and a test that compared less would let a refused
//! byte into it.

use ltr8_uuid::{BuildError, Reason, UuidError, UuidParser, Variant, parse};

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
            "the text of 0 code points ends at byte 0, and a UUID has 36",
            "Syntax { reason: Length, index: 0, length: 0 }",
        ),
        (
            &TEXT[..13],
            "the text of 13 code points ends at byte 13, and a UUID has 36",
            "Syntax { reason: Length, index: 13, length: 13 }",
        ),
        (
            &TEXT[..35],
            "the text of 35 code points ends at byte 35, and a UUID has 36",
            "Syntax { reason: Length, index: 35, length: 35 }",
        ),
        (
            &long,
            "the text of 37 code points goes past the 36 of a UUID, at byte 36",
            "Syntax { reason: Length, index: 36, length: 37 }",
        ),
        (
            &bad_digit,
            "no hexadecimal digit at byte 21",
            "Syntax { reason: Digit, index: 21, length: 0 }",
        ),
        (
            &bad_hyphen,
            "no hyphen at byte 13",
            "Syntax { reason: Separator, index: 13, length: 0 }",
        ),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}",
            "no hexadecimal digit at byte 0",
            "Syntax { reason: Digit, index: 0, length: 0 }",
        ),
        (
            "1-2-3-4-5",
            "no hexadecimal digit at byte 1",
            "Syntax { reason: Digit, index: 1, length: 0 }",
        ),
        (
            "f81d4fae\u{e9}",
            "no hyphen at byte 8",
            "Syntax { reason: Separator, index: 8, length: 0 }",
        ),
        (
            &TEXT[..8],
            "the text of 8 code points ends at byte 8, and a UUID has 36",
            "Syntax { reason: Length, index: 8, length: 8 }",
        ),
        (
            &TEXT[..9],
            "the text of 9 code points ends at byte 9, and a UUID has 36",
            "Syntax { reason: Length, index: 9, length: 9 }",
        ),
        (
            "f81d4fae-7dec-11d0-a765-00a0c91e6bfz",
            "no hexadecimal digit at byte 35",
            "Syntax { reason: Digit, index: 35, length: 0 }",
        ),
    ];
    for (text, message, debug) in cases {
        let refusal = parse(text).expect_err(text);
        assert_eq!(refusal.to_string(), message, "{text:?}");
        assert_eq!(format!("{refusal:?}"), debug, "{text:?}");
    }
}

/// A refusal for an option says which option refused it, and holds nothing of the UUID.
#[test]
fn a_refusal_of_an_option_names_the_option_and_holds_nothing_of_the_uuid() {
    let versions = UuidParser::builder()
        .versions(&[4])
        .build()
        .expect("a parser");
    let refusal = versions.parse(TEXT).expect_err("refused");
    assert_eq!(
        refusal.to_string(),
        "the version is not one of the parser's versions"
    );
    assert_eq!(
        format!("{refusal:?}"),
        "Constraint { constraint: Versions }"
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

/// A text's length is counted in code points: a character of 1, 2, 3 and 4 octets of UTF-8 counts
/// one, and so does each maximal subpart of octets that are no UTF-8 (Unicode section 3.9). The
/// 37th byte on is not judged, so any of them is counted.
#[test]
fn the_length_is_counted_in_code_points() {
    let counted = |tail: &[u8]| {
        let mut text = TEXT.as_bytes().to_vec();
        text.extend_from_slice(tail);
        match parse(&text).expect_err("refused") {
            UuidError::Syntax {
                reason: Reason::Length,
                index: 36,
                length,
                ..
            } => length,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(counted(b"0"), 37);
    assert_eq!(counted("\u{e9}".as_bytes()), 37);
    assert_eq!(counted("\u{20ac}".as_bytes()), 37);
    assert_eq!(counted("\u{1f600}".as_bytes()), 37);
    assert_eq!(counted("\u{e9}\u{20ac}\u{1f600}".as_bytes()), 39);
    assert_eq!(counted("\u{e9}".repeat(1000).as_bytes()), 1036);
    // Each ill-formed subpart is one: 0xff; 0xc3 before a byte that is no continuation; the
    // truncated 0xe2 0x82 at the end.
    assert_eq!(counted(&[0xff, 0xc3, 0xe2, 0x82]), 39);
    assert_eq!(counted(&[0xed, 0xa0, 0x80]), 39); // An encoded surrogate: three subparts.
    // A short text is its own count, and a refusal for a digit states none.
    for end in 0..36 {
        let Err(UuidError::Syntax { length, .. }) = parse(&TEXT[..end]) else {
            panic!("{end}")
        };
        assert_eq!(length, end);
    }
    let Err(UuidError::Syntax { length, .. }) = parse("{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}")
    else {
        panic!("a brace")
    };
    assert_eq!(length, 0);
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
