//! What the suite cannot hold of a read: a range of a larger text, a text of any size, and a text
//! that is not UTF-8.

use std::time::Instant;

use ltr8_uuid::{Reason, Uuid, UuidError, UuidParser};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// What a read gives, with a refusal as its reason and index.
type Read = Result<Uuid, (Reason, usize)>;

fn parse<T: AsRef<[u8]> + ?Sized>(text: &T) -> Read {
    ltr8_uuid::parse(text).map_err(|refusal| match refusal {
        UuidError::Syntax { reason, index, .. } => (reason, index),
        other => panic!("{other:?} is no syntax refusal"),
    })
}

fn parse_with(parser: &UuidParser, text: &[u8]) -> Read {
    parser.parse(text).map_err(|refusal| match refusal {
        UuidError::Syntax { reason, index, .. } => (reason, index),
        other => panic!("{other:?} is no syntax refusal"),
    })
}

fn syntax(reason: Reason, index: usize) -> Read {
    Err((reason, index))
}

/// What stands before and after a range changes no answer, and an index counts from the start of
/// the slice that is given.
#[test]
fn a_range_of_a_larger_text_is_read_as_if_it_were_alone() {
    let wanted = parse(TEXT);
    assert!(wanted.is_ok());
    for (before, after) in [
        ("", ""),
        ("urn:uuid:", ""),
        ("{", "}"),
        ("0123456789", "-0123"),
        ("\u{1f600}", "\u{e9}"),
    ] {
        let larger = format!("{before}{TEXT}{after}");
        let range = before.len()..before.len() + TEXT.len();
        assert_eq!(parse(&larger[range.clone()]), wanted, "{larger}");
        assert_eq!(parse(&larger.as_bytes()[range]), wanted, "{larger}");
        // The same range, one byte short, is refused at the end of the slice, and one byte long at
        // 36, whatever the larger text holds there.
        let short = &larger[before.len()..before.len() + TEXT.len() - 1];
        assert_eq!(parse(short), syntax(Reason::Length, 35), "{larger}");
        if after.starts_with(|c: char| c.is_ascii()) {
            let long = &larger[before.len()..before.len() + TEXT.len() + 1];
            assert_eq!(parse(long), syntax(Reason::Length, 36), "{larger}");
        }
    }
    // A fault inside the range is at its place from the range's start, and not the text's.
    let larger = format!("0123456789{}", TEXT.replace("a765", "a7g5"));
    assert_eq!(parse(&larger[10..]), syntax(Reason::Digit, 21));
    assert_eq!(parse(&larger), syntax(Reason::Separator, 8));
}

/// A text of any number of octets is judged by its first 37 at most, so the cost of a read does not
/// grow with the text. A text of 64 MiB is read a thousand times in a second, which a read of its
/// every byte would not manage even in a release build.
#[test]
fn the_cost_of_a_read_does_not_grow_with_the_text() {
    let mut huge = vec![b'0'; 64 << 20];
    huge[..TEXT.len()].copy_from_slice(TEXT.as_bytes());
    let parser = UuidParser::ANY;
    let began = Instant::now();
    for _ in 0..1000 {
        assert_eq!(parse_with(&parser, &huge), syntax(Reason::Length, 36));
        assert!(began.elapsed().as_secs_f64() < 1.0, "{:?}", began.elapsed());
    }
    // A fault early in a huge text is found at once too.
    huge[3] = b'z';
    assert_eq!(parse_with(&parser, &huge), syntax(Reason::Digit, 3));
}

/// The bytes of a text are read as they are, and every byte beyond ASCII is out of place. The three
/// that UTF-8 would give a surrogate are no lone surrogate, and are refused at the first.
#[test]
fn octets_that_are_no_text_are_refused_where_they_stand() {
    let mut octets = TEXT.as_bytes().to_vec();
    octets[10] = 0xff;
    assert_eq!(parse(&octets), syntax(Reason::Digit, 10));
    octets[10] = b'1';
    octets[13] = 0xed;
    octets.splice(14..14, [0xa0, 0x80]);
    assert_eq!(parse(&octets), syntax(Reason::Separator, 13));
    // A lone byte beyond ASCII after the 36th is the length, and is never looked at.
    let mut after = TEXT.as_bytes().to_vec();
    after.push(0xff);
    assert_eq!(parse(&after), syntax(Reason::Length, 36));
}

/// Every text of 0 to 40 bytes that is a prefix of a UUID or a UUID with a byte after it is refused
/// for its length alone, at the end of a short text and at 36 of a long one.
#[test]
fn the_length_is_refused_only_where_every_byte_is_in_place() {
    for end in 0..TEXT.len() {
        assert_eq!(parse(&TEXT[..end]), syntax(Reason::Length, end), "{end}");
    }
    for extra in ["0", "-", "\u{e9}", "00000000"] {
        assert_eq!(parse(&format!("{TEXT}{extra}")), syntax(Reason::Length, 36));
    }
    // 35 ASCII characters and one outside the Basic Multilingual Plane are 39 bytes, 37 UTF-16
    // units and 36 code points: the byte at 35 is the first out of place.
    let text = format!("{}{}", &TEXT[..35], '\u{1f600}');
    assert_eq!(parse(&text), syntax(Reason::Digit, 35));
    // A text that starts with a brace, or with `urn:uuid:`, is refused for a digit at 0.
    assert_eq!(
        parse("{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}"),
        syntax(Reason::Digit, 0)
    );
    assert_eq!(
        parse("urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6"),
        syntax(Reason::Digit, 0)
    );
    // `1-2-3-4-5` is refused for a digit at 1, a hyphen where a digit belongs.
    assert_eq!(parse("1-2-3-4-5"), syntax(Reason::Digit, 1));
}

/// A refusal's message is the library's own, and holds nothing of the text.
#[test]
fn a_refusal_holds_nothing_of_the_text() {
    let secret = "f81d4fae-7dec-11d0-a765-00a0c91e6bfz";
    let refusal = ltr8_uuid::parse(secret).expect_err("refused");
    let message = refusal.to_string();
    assert!(
        !message.contains("z") && !message.contains("f81d"),
        "{message}"
    );
    assert!(format!("{refusal:?}").len() < 80);
}
