//! The forms of the text, which the suite cannot hold: the accessor and the constants, the format
//! of no option, the value's own text, a range of a larger text, each place of each form, and the
//! agreement of every read and write of each form.

mod random;

use ltr8_uuid::{Form, Reason, Uuid, UuidFormat, UuidParserError, Variant};
use random::Random;

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
const COMPACT: &str = "f81d4fae7dec11d0a76500a0c91e6bf6";
const BRACED: &str = "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}";
const FORMS: [Form; 3] = [Form::Hyphenated, Form::Compact, Form::Braced];

/// The places of each form, an `x` for a digit, as the hub's README tables them.
fn layout(form: Form) -> &'static str {
    match form {
        Form::Hyphenated => "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx",
        Form::Compact => "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        Form::Braced => "{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}",
        _ => unreachable!("a form this test does not know"),
    }
}

/// The text of the UUID in the form, in lower case, from its 32 digits and the layout.
fn spelled(form: Form, id: Uuid) -> String {
    let mut digits = format!("{:032x}", id.as_u128()).into_bytes().into_iter();
    layout(form)
        .bytes()
        .map(|place| match place {
            b'x' => char::from(digits.next().expect("32 digits")),
            other => char::from(other),
        })
        .collect()
}

/// A refusal of the syntax as its reason and index, or none.
type Refused = Option<(Reason, usize)>;

fn syntax<T>(answer: Result<T, UuidParserError>) -> Refused {
    match answer {
        Err(UuidParserError::Syntax { reason, index, .. }) => Some((reason, index)),
        _ => None,
    }
}

/// The accessor answers the form in force: each constant's, the builder's where none is given,
/// and the last given to the setter, beside the other options.
#[test]
fn the_accessor_answers_the_form_in_force() {
    assert_eq!(UuidFormat::STANDARD.form(), Form::Hyphenated);
    assert_eq!(UuidFormat::COMPACT.form(), Form::Compact);
    assert_eq!(UuidFormat::BRACED.form(), Form::Braced);
    assert_eq!(UuidFormat::default().form(), Form::Hyphenated);
    assert_eq!(
        UuidFormat::builder().build().unwrap().form(),
        Form::Hyphenated
    );
    for form in FORMS {
        let format = UuidFormat::builder()
            .versions(&[4])
            .form(form)
            .variants(&[Variant::Ietf])
            .build()
            .unwrap();
        assert_eq!(format.form(), form);
        assert_eq!(format.versions(), Some(&[4u8][..]));
        assert_eq!(format.variants(), Some(&[Variant::Ietf][..]));
        for first in FORMS {
            let twice = UuidFormat::builder()
                .form(first)
                .form(form)
                .build()
                .unwrap();
            assert_eq!(twice.form(), form, "{first:?} then {form:?}");
        }
    }
}

/// The format of no option is the hyphenated one, by each way of making it, and a format of
/// another form is another format. Each constant is the builder's format of its form. A form is an
/// enum, so no value that is no form can be given to the builder, and none is refused there.
#[test]
fn the_format_of_no_option_is_the_hyphenated_one() {
    assert_eq!(Form::default(), Form::Hyphenated);
    let hyphenated = UuidFormat::builder()
        .form(Form::Hyphenated)
        .build()
        .unwrap();
    for same in [
        UuidFormat::builder().build().unwrap(),
        hyphenated,
        UuidFormat::default(),
    ] {
        assert_eq!(same, UuidFormat::STANDARD);
    }
    let compact = UuidFormat::builder().form(Form::Compact).build().unwrap();
    let braced = UuidFormat::builder().form(Form::Braced).build().unwrap();
    assert_eq!(compact, UuidFormat::COMPACT);
    assert_eq!(braced, UuidFormat::BRACED);
    assert_ne!(UuidFormat::STANDARD, UuidFormat::COMPACT);
    assert_ne!(UuidFormat::STANDARD, UuidFormat::BRACED);
    assert_ne!(UuidFormat::COMPACT, UuidFormat::BRACED);
    // The same options of another form are another format.
    let ietf = |form| {
        UuidFormat::builder()
            .form(form)
            .variants(&[Variant::Ietf])
            .build()
            .unwrap()
    };
    assert_ne!(ietf(Form::Hyphenated), ietf(Form::Braced));
    assert_eq!(ietf(Form::Braced), ietf(Form::Braced));
}

/// Each form reads its own text alone, in either case, and refuses the others' and a URN's where
/// they first part from it, as the hub's README states.
#[test]
fn each_form_reads_its_own_text_alone() {
    let id = UuidFormat::STANDARD.read(TEXT).unwrap();
    let urn = format!("urn:uuid:{TEXT}");
    let digit = |at| Some((Reason::Digit, at));
    let separator = |at| Some((Reason::Separator, at));
    let table: [(&str, [Refused; 3]); 5] = [
        (TEXT, [None, digit(8), separator(0)]),
        (COMPACT, [separator(8), None, separator(0)]),
        (BRACED, [digit(0), digit(0), None]),
        (&urn, [digit(0), digit(0), separator(0)]),
        ("", [Some((Reason::Length, 0)); 3]),
    ];
    for (text, answers) in table {
        for (form, wanted) in FORMS.into_iter().zip(answers) {
            let format = UuidFormat::builder().form(form).build().unwrap();
            for text in [text.to_string(), text.to_uppercase()] {
                let read = format.read(&text);
                match wanted {
                    None => assert_eq!(read, Ok(id), "{form:?} {text}"),
                    Some(_) => assert_eq!(syntax(read), wanted, "{form:?} {text}"),
                }
            }
        }
    }
}

/// The rows of the hub's README for a brace: a missing closing brace is the length's, and a
/// character in a brace's place is a separator's, a 13th digit among them.
#[test]
fn a_brace_out_of_place_is_a_separator_and_a_missing_one_the_length() {
    let rows = [
        ("{f81d4fae-7dec-11d0-a765-00a0c91e6bf6", Reason::Length, 37),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6)",
            Reason::Separator,
            37,
        ),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf60}",
            Reason::Separator,
            37,
        ),
        ("{f81d4fae-7dec-11d0-a765-00a0c91e6bf}", Reason::Digit, 36),
        ("{f81d{fae-7dec-11d0-a765-00a0c91e6bf6}", Reason::Digit, 5),
        (
            "{f81d4fae{7dec-11d0-a765-00a0c91e6bf6}",
            Reason::Separator,
            9,
        ),
        (
            "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}}",
            Reason::Length,
            38,
        ),
        (
            "(f81d4fae-7dec-11d0-a765-00a0c91e6bf6)",
            Reason::Separator,
            0,
        ),
        ("{", Reason::Length, 1),
    ];
    for (text, reason, index) in rows {
        assert_eq!(
            syntax(UuidFormat::BRACED.read(text)),
            Some((reason, index)),
            "{text}"
        );
    }
    // Under the other forms a brace is where a digit belongs, wherever it stands.
    let rows = [
        (UuidFormat::STANDARD, "f81d4fae-7dec-11d0-a765-00a0c91e6bf{"),
        (UuidFormat::STANDARD, "f81d}"),
        (UuidFormat::STANDARD, "{"),
        (UuidFormat::COMPACT, "f81d4fae7dec11d0a76500a0c91e6bf}"),
        (UuidFormat::COMPACT, "f81d4fae{"),
        (UuidFormat::COMPACT, "{"),
    ];
    for (format, text) in rows {
        let at = text.find(['{', '}']).unwrap();
        assert_eq!(
            syntax(format.read(text)),
            Some((Reason::Digit, at)),
            "{text}"
        );
    }
}

/// The value is the same UUID whichever form it was read from, and its own text, the crate's
/// `Display`, is the 36 characters in lower case under every form.
#[test]
fn the_value_s_own_text_is_the_crate_s_under_every_form() {
    let mut random = Random(0x5eed_0101);
    for _ in 0..5_000 {
        let id = Uuid::from_u64_pair(random.next(), random.next());
        let hyphenated = id.hyphenated().to_string();
        for form in FORMS {
            let format = UuidFormat::builder().form(form).build().unwrap();
            let text = spelled(form, id);
            for text in [text.clone(), text.to_uppercase()] {
                let read = format.read(&text).unwrap();
                assert_eq!(read, id);
                assert_eq!(read.to_string(), hyphenated);
                assert_eq!(format!("{read:?}"), format!("{id:?}"));
                assert_eq!(
                    format.read_value(&text, |most, least| (most, least)),
                    Ok(id.as_u64_pair())
                );
            }
        }
    }
}

/// Each write of each form gives the form in lower case, the digits of the octets in order, and
/// the form reads it back as the same UUID; a write of a text gives it as given.
#[test]
fn each_write_gives_its_form_in_lower_case() {
    let mut random = Random(0x5eed_0102);
    for _ in 0..20_000 {
        let id = Uuid::from_u64_pair(random.next(), random.next());
        let (most, least) = id.as_u64_pair();
        for form in FORMS {
            let format = UuidFormat::builder().form(form).build().unwrap();
            let wanted = spelled(form, id);
            let (mut text, mut octets, mut parts) = (String::new(), Vec::new(), String::new());
            format.write(&mut text, id).unwrap();
            format.write(&mut octets, id).unwrap();
            format.write_parts(&mut parts, most, least).unwrap();
            assert_eq!(text, wanted);
            assert_eq!(octets, wanted.as_bytes());
            assert_eq!(parts, wanted);
            assert_eq!(format.read(&text), Ok(id));
            let upper = wanted.to_uppercase();
            let mut given = String::new();
            format.write_str(&mut given, &upper).unwrap();
            assert_eq!(given, upper);
        }
    }
}

/// A slice of a larger text is read as if it were alone, under each form, and an index counts from
/// the slice's start: a slice one byte short at its end, one byte long at the form's length, and a
/// fault inside at its place in the slice.
#[test]
fn a_range_of_a_larger_text_is_read_as_if_it_were_alone_in_every_form() {
    let id = UuidFormat::STANDARD.read(TEXT).unwrap();
    for form in FORMS {
        let format = UuidFormat::builder().form(form).build().unwrap();
        let own = spelled(form, id);
        let n = own.len();
        for (before, after) in [
            ("", ""),
            ("urn:uuid:", ""),
            ("{", "}"),
            ("0123456789", "-0123"),
            ("\u{1f600}", "\u{e9}"),
        ] {
            let larger = format!("{before}{own}{after}");
            let at = before.len();
            assert_eq!(
                format.read(&larger[at..at + n]),
                Ok(id),
                "{form:?} {larger}"
            );
            assert_eq!(format.read(&larger.as_bytes()[at..at + n]), Ok(id));
            let mut sink = String::new();
            format.write_str(&mut sink, &larger[at..at + n]).unwrap();
            assert_eq!(sink, own);
            assert_eq!(
                syntax(format.read(&larger[at..at + n - 1])),
                Some((Reason::Length, n - 1)),
                "{form:?} {larger}"
            );
            if after.starts_with(|c: char| c.is_ascii()) {
                assert_eq!(
                    syntax(format.read(&larger[at..=at + n])),
                    Some((Reason::Length, n)),
                    "{form:?} {larger}"
                );
            }
        }
        // A fault inside the range is at its place from the range's start, and not the text's.
        let faulty = own.replace("a765", "a7g5");
        let place = faulty.find('g').unwrap();
        let larger = format!("0123456789{faulty}");
        assert_eq!(
            syntax(format.read(&larger[10..])),
            Some((Reason::Digit, place))
        );
        let mut sink = String::new();
        assert_eq!(
            syntax(format.write_str(&mut sink, &larger[10..])),
            Some((Reason::Digit, place))
        );
        assert!(sink.is_empty());
    }
}

/// Each place of each form is judged where it stands, by every read and by the write of a text: a
/// character beyond U+FFFF or an octet that is no UTF-8 there is the reason of the place, a digit's
/// or a separator's, at that index into the text given, and every byte before it is ASCII.
#[test]
fn each_place_of_each_form_is_judged_where_it_stands() {
    let id = UuidFormat::STANDARD.read(TEXT).unwrap();
    for form in FORMS {
        let format = UuidFormat::builder().form(form).build().unwrap();
        let own = spelled(form, id);
        for (place, kind) in layout(form).bytes().enumerate() {
            let wanted = if kind == b'x' {
                Reason::Digit
            } else {
                Reason::Separator
            };
            let mut astral = own.clone();
            astral.replace_range(place..=place, "\u{1f600}");
            let mut octets = own.as_bytes().to_vec();
            octets[place] = 0xff;
            let larger = format!("\u{1f600}\u{e9}{astral}\u{1f600}");
            let range = &larger[6..6 + astral.len()];
            let mut sink = String::new();
            let answers = [
                syntax(format.read(&astral)),
                syntax(format.read(&octets)),
                syntax(format.read(range)),
                syntax(format.read_str(&octets)),
                syntax(format.read_value(&octets, |_, _| ())),
                syntax(format.write_str(&mut sink, &astral)),
                syntax(format.write_str(&mut sink, range)),
            ];
            assert_eq!(answers, [Some((wanted, place)); 7], "{form:?} {place}");
            assert!(sink.is_empty());
            assert!(!format.is_valid(&octets) && format.try_read(&octets).is_none());
        }
    }
}

/// Every read of each form agrees with its `read`, the checks answer exactly where the read or the
/// write succeeds, a write is judged as the read of the text it writes, and a refused write leaves
/// the sink as it was, over generated texts of each form under generated options.
#[test]
fn the_reads_and_writes_of_each_form_agree() {
    let mut random = Random(0x5eed_0103);
    let pieces = ["-", "0", "a", "F", "g", "\u{e9}", "\u{1f600}", "{", "}", ""];
    let options: [(&[Variant], Option<&[u8]>); 4] = [
        (
            &[
                Variant::NcsCompatible,
                Variant::Ietf,
                Variant::MicrosoftCompatible,
                Variant::ReservedFuture,
            ],
            None,
        ),
        (&[Variant::Ietf], Some(&[4, 7])),
        (&[Variant::Ietf, Variant::ReservedFuture], None),
        (&[Variant::Ietf, Variant::NcsCompatible], Some(&[1])),
    ];
    let mut formats = Vec::new();
    for form in FORMS {
        for (variants, versions) in options {
            let mut b = UuidFormat::builder().form(form).variants(variants);
            if let Some(versions) = versions {
                b = b.versions(versions);
            }
            formats.push(b.build().unwrap());
        }
    }
    let (mut read_ok, mut refused) = (0, 0);
    for _ in 0..200_000 {
        let format = formats[random.below(formats.len())];
        let id = Uuid::from_u64_pair(random.next(), random.next());
        let own = spelled(format.form(), id);
        let other = spelled(FORMS[random.below(3)], id);
        let mut text = if random.below(4) == 0 {
            other
        } else {
            own.clone()
        };
        if random.below(2) == 0 {
            text = text.to_uppercase();
        }
        match random.below(4) {
            0 => {
                let at = random.below(text.len());
                if text.is_char_boundary(at) && text.is_char_boundary(at + 1) {
                    text.replace_range(at..=at, random.one_of(&pieces));
                }
            }
            1 => text.truncate(random.below(text.len() + 1)),
            2 => text.push_str(random.one_of(&pieces)),
            _ => {}
        }
        let read = format.read(&text);
        if read.is_ok() {
            read_ok += 1;
        } else {
            refused += 1;
        }
        assert_eq!(format.is_valid(&text), read.is_ok(), "{text}");
        assert_eq!(format.try_read(&text), read.ok(), "{text}");
        assert_eq!(format.read(text.as_bytes()), read, "{text}");
        assert_eq!(
            format.read_str(&text).map(str::to_owned),
            read.map(|_| text.clone())
        );
        assert_eq!(format.try_read_str(&text), read.ok().map(|_| text.as_str()));
        assert_eq!(format.read_value(&text, Uuid::from_u64_pair), read);
        assert_eq!(format.try_read_value(&text, Uuid::from_u64_pair), read.ok());
        let mut sink = String::from("held");
        let given = format.write_str(&mut sink, &text);
        assert_eq!(given, read.map(|_| ()), "{text}");
        assert_eq!(format.is_writable_str(&text), given.is_ok());
        assert_eq!(
            sink,
            if given.is_ok() {
                format!("held{text}")
            } else {
                "held".into()
            }
        );

        let (most, least) = id.as_u64_pair();
        let mut sinks = (String::from("held"), Vec::from(*b"held"));
        let written = format.write(&mut sinks.0, id);
        let parted = format.write_parts(&mut sinks.1, most, least);
        assert_eq!(written, format.read(&own).map(|_| ()));
        assert_eq!(parted, written);
        assert_eq!(format.is_writable(id), written.is_ok());
        assert_eq!(format.is_writable_parts(most, least), written.is_ok());
        let wanted = if written.is_ok() {
            format!("held{own}")
        } else {
            "held".into()
        };
        assert_eq!(
            (sinks.0.as_str(), sinks.1.as_slice()),
            (wanted.as_str(), wanted.as_bytes())
        );
    }
    assert!(
        read_ok > 20_000 && refused > 20_000,
        "{read_ok} read, {refused} refused"
    );
}

/// A refusal of the syntax holds the form of the format that refused the text: of a read of a str,
/// of octets and of a slice of a larger text, of a borrowed read, and of a refused write of a text,
/// which leaves the sink as it was. Two refusals of one reason and index under two forms are
/// unequal, and hash apart.
#[test]
fn a_refusal_of_the_syntax_holds_the_form() {
    let text = "f81d4fae-xyz";
    let larger = format!("0123{text}");
    for form in FORMS {
        let format = UuidFormat::builder().form(form).build().unwrap();
        let mut text_sink = String::from("held");
        let mut octet_sink = Vec::from(*b"held");
        let answers = [
            format.read(text).map(|_| ()),
            format.read(text.as_bytes()).map(|_| ()),
            format.read(&larger[4..]).map(|_| ()),
            format.read(&larger.as_bytes()[4..]).map(|_| ()),
            format.read_str(text).map(|_| ()),
            format.read_value(text, |_, _| ()),
            format.write_str(&mut text_sink, text),
            format.write_str(&mut octet_sink, &larger[4..]),
        ];
        for answer in answers {
            match answer {
                Err(UuidParserError::Syntax { form: found, .. }) => assert_eq!(found, form),
                other => panic!("{form:?}: {other:?}"),
            }
        }
        assert_eq!(
            (text_sink.as_str(), octet_sink.as_slice()),
            ("held", &b"held"[..])
        );
    }
    let empty: Vec<UuidParserError> = FORMS
        .iter()
        .map(|&form| {
            let format = UuidFormat::builder().form(form).build().unwrap();
            format.read("").unwrap_err()
        })
        .collect();
    assert_ne!(empty[0], empty[1]);
    assert_ne!(empty[1], empty[2]);
    let hashed: std::collections::HashSet<UuidParserError> = empty.into_iter().collect();
    assert_eq!(hashed.len(), 3);
}
