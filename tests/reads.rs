//! What the suite cannot hold of a read: a range of a larger text, a text of any size, and a text
//! that is not UTF-8.

use ltr8_uuid::{Form, Reason, Uuid, UuidFormat, UuidParserError};

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";

/// What a read gives, with a refusal as its reason and index.
type Read = Result<Uuid, (Reason, usize)>;

fn parse<T: AsRef<[u8]> + ?Sized>(text: &T) -> Read {
    parse_with(&UuidFormat::STANDARD, text)
}

/// The read of the format, held to agree with each of its other reads.
fn parse_with<T: AsRef<[u8]> + ?Sized>(format: &UuidFormat, text: &T) -> Read {
    let read = format.read(text);
    assert_eq!(format.try_read(text), read.ok());
    assert_eq!(format.is_valid(text), read.is_ok());
    let given = format.read_str(text);
    assert_eq!(given.map(|_| ()), read.map(|_| ()));
    if let Ok(given) = given {
        assert_eq!(given.as_bytes(), text.as_ref());
    }
    read.map_err(|refusal| match refusal {
        UuidParserError::Syntax { reason, index, .. } => (reason, index),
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

/// A text of any size is judged by its form's length and one byte more at most, 37 bytes of the
/// 36 characters, 33 of the 32 digits and 39 of the braced text, so the cost of a read is not the
/// size of the text. The read is given no more, and asserts so in a build with assertions, which a
/// test is: a read that was given the whole text would fail here.
#[test]
fn a_text_of_any_size_is_judged_by_its_form_s_length_and_one_byte() {
    let braced = format!("{{{TEXT}}}");
    let forms = [
        (Form::Hyphenated, TEXT.to_string()),
        (Form::Compact, TEXT.replace('-', "")),
        (Form::Braced, braced),
    ];
    for (form, own) in forms {
        let format = UuidFormat::builder().form(form).build().unwrap();
        let n = own.len();
        for size in [n + 1, n + 2, 4096, 1 << 20, 64 << 20] {
            let mut text = vec![b'0'; size];
            text[..n].copy_from_slice(own.as_bytes());
            assert_eq!(
                parse_with(&format, &text),
                syntax(Reason::Length, n),
                "{form:?} {size}"
            );
            // A fault past the form's length and one byte is not looked for, and one before it is
            // found.
            text[(n + 4).min(size - 1)] = b'z';
            assert_eq!(
                parse_with(&format, &text),
                syntax(Reason::Length, n),
                "{form:?} {size}"
            );
            text[3] = b'z';
            assert_eq!(
                parse_with(&format, &text),
                syntax(Reason::Digit, 3),
                "{form:?} {size}"
            );
        }
    }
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
