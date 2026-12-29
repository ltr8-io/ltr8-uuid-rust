//! The format's writes and the agreement of its reads, which the suite at the port's pin does not
//! hold: a write under options, what a refused write leaves, what a refusal of an option carries,
//! and the checks against the reads and writes they stand for.

mod random;

use ltr8_uuid::{Constraint, Reason, Uuid, UuidFormat, UuidParserError, Variant, variant, version};
use random::Random;

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
const ALL: [Variant; 4] = [
    Variant::NcsCompatible,
    Variant::Ietf,
    Variant::MicrosoftCompatible,
    Variant::ReservedFuture,
];

/// The first digit of the fourth group at each bound of a variant and past it, as the hub's
/// `writing-options` family has them.
const VARIANT_DIGITS: [u8; 8] = [0x0, 0x7, 0x8, 0xb, 0xc, 0xd, 0xe, 0xf];

/// A UUID of this first digit of the third group, the version's, and of the fourth, the variant's.
fn uuid_of_digits(version_digit: u8, variant_digit: u8) -> Uuid {
    let text = format!("f81d4fae-7dec-{version_digit:x}1d0-{variant_digit:x}765-00a0c91e6bf6");
    UuidFormat::STANDARD.read(&text).expect("a UUID")
}

/// The UUIDs the writes are asked of: every version digit with every variant digit, and the Nil and
/// the Max.
fn grid() -> Vec<Uuid> {
    let mut all = Vec::new();
    for version_digit in 0..16 {
        for variant_digit in VARIANT_DIGITS {
            all.push(uuid_of_digits(version_digit, variant_digit));
        }
    }
    all.extend([Uuid::nil(), Uuid::max()]);
    all
}

/// The options the writes are asked under: no option, each set of variants, sets of versions, and
/// both together, as the hub's `writing-options` family has them, a member named twice among them.
fn formats() -> Vec<UuidFormat> {
    let mut variants: Vec<Option<Vec<Variant>>> = vec![None];
    for bits in 1u8..16 {
        let set: Vec<Variant> = ALL
            .iter()
            .enumerate()
            .filter(|(at, _)| bits & (1 << at) != 0)
            .map(|(_, &variant)| variant)
            .collect();
        variants.push(Some(set));
    }
    variants.push(Some(vec![Variant::ReservedFuture, Variant::NcsCompatible]));
    variants.push(Some(vec![Variant::Ietf, Variant::Ietf]));
    let every: Vec<u8> = (0..16).collect();
    let versions: [Option<Vec<u8>>; 8] = [
        None,
        Some(vec![4]),
        Some(vec![1, 7]),
        Some(vec![0]),
        Some(vec![15]),
        Some(every),
        Some(vec![7, 7]),
        Some(vec![8, 6, 1]),
    ];
    let mut formats = Vec::new();
    for variants in &variants {
        for versions in &versions {
            let mut builder = UuidFormat::builder();
            if let Some(variants) = variants {
                builder = builder.variants(variants);
            }
            if let Some(versions) = versions {
                builder = builder.versions(versions);
            }
            if let Ok(format) = builder.build() {
                formats.push(format);
            }
        }
    }
    formats
}

/// A write of a UUID under any options is judged as the format's read of the text it would write,
/// in upper case or lower: it writes where the read reads, the lower-case text, and refuses where
/// the read refuses, with the same error. Each of the four writes and the two checks agree.
#[test]
fn a_write_under_options_is_judged_as_the_read_of_its_text() {
    let (mut written, mut refused) = (0, 0);
    for format in formats() {
        for id in grid() {
            let text = id.to_string();
            let read = format.read(&text);
            assert_eq!(format.read(&text.to_uppercase()), read, "{format:?} {text}");
            let wanted = read.map(|_| text.clone());
            let (most, least) = id.as_u64_pair();
            let mut sinks = (String::new(), Vec::new(), String::new(), Vec::new());
            let answers = [
                format.write(&mut sinks.0, id),
                format.write(&mut sinks.1, id),
                format.write_parts(&mut sinks.2, most, least),
                format.write_parts(&mut sinks.3, most, least),
            ];
            let held = [sinks.0.into_bytes(), sinks.1, sinks.2.into_bytes(), sinks.3];
            for (answer, held) in answers.into_iter().zip(held) {
                let held = String::from_utf8(held).expect("UTF-8");
                assert_eq!(answer.map(|()| held), wanted, "{format:?} {text}");
            }
            assert_eq!(format.is_writable(id), read.is_ok());
            assert_eq!(format.is_writable_parts(most, least), read.is_ok());
            if read.is_ok() {
                written += 1;
            } else {
                refused += 1;
            }
        }
    }
    // Both answers are met, and many: 88 formats, each of 130 UUIDs.
    assert_eq!((written, refused), (1768, 9672));
}

/// The writer's own judgement, apart from the read's: `variants` first, then `versions`, which
/// refuses a UUID of a variant with no version, the Nil and the Max among them.
#[test]
fn a_write_names_variants_before_versions() {
    let constraint = |format: &UuidFormat, id: Uuid| match format.write(&mut String::new(), id) {
        Ok(()) => None,
        Err(UuidParserError::Constraint { constraint, .. }) => Some(constraint),
        Err(other) => panic!("{other:?}"),
    };
    let ietf_4 = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .versions(&[4])
        .build()
        .unwrap();
    let only_4 = UuidFormat::builder().versions(&[4]).build().unwrap();
    let microsoft = UuidFormat::builder()
        .variants(&[Variant::MicrosoftCompatible])
        .build()
        .unwrap();
    let table = [
        (ietf_4, uuid_of_digits(4, 0x8), None),
        (ietf_4, uuid_of_digits(4, 0xc), Some(Constraint::Variants)),
        (ietf_4, uuid_of_digits(7, 0xc), Some(Constraint::Variants)),
        (ietf_4, uuid_of_digits(7, 0xb), Some(Constraint::Versions)),
        (ietf_4, Uuid::nil(), Some(Constraint::Variants)),
        (only_4, Uuid::nil(), Some(Constraint::Versions)),
        (only_4, Uuid::max(), Some(Constraint::Versions)),
        (only_4, uuid_of_digits(4, 0x7), Some(Constraint::Versions)),
        (only_4, uuid_of_digits(4, 0xd), Some(Constraint::Versions)),
        (only_4, uuid_of_digits(4, 0xa), None),
        (microsoft, uuid_of_digits(4, 0xc), None),
        (microsoft, uuid_of_digits(4, 0xd), None),
        (
            microsoft,
            uuid_of_digits(4, 0xb),
            Some(Constraint::Variants),
        ),
        (
            microsoft,
            uuid_of_digits(4, 0xe),
            Some(Constraint::Variants),
        ),
        (UuidFormat::STANDARD, Uuid::max(), None),
    ];
    for (format, id, expected) in table {
        assert_eq!(constraint(&format, id), expected, "{format:?} {id}");
    }
}

/// What a caller hands a write is not trusted: the zero UUID, the default one, the Max, halves of
/// all zeros and all ones, are each written or refused as the read of their text is, and nothing
/// panics. Every 128 bits are a UUID, so no value is refused for want of a text.
#[test]
fn what_a_caller_hands_a_write_is_judged_as_the_read_of_its_text() {
    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .unwrap();
    let versions = UuidFormat::builder().versions(&[0]).build().unwrap();
    let values = [
        Uuid::nil(),
        Uuid::default(),
        Uuid::max(),
        Uuid::from_u64_pair(0, 0),
        Uuid::from_u64_pair(u64::MAX, u64::MAX),
        Uuid::from_u128(1),
        Uuid::from_u128(1 << 127),
    ];
    for format in [UuidFormat::STANDARD, UuidFormat::default(), ietf, versions] {
        for id in values {
            let mut sink = String::new();
            let answer = format.write(&mut sink, id);
            assert_eq!(
                answer.map(|()| sink.clone()),
                format.read(&id.to_string()).map(|_| id.to_string()),
                "{format:?} {id}"
            );
        }
    }
    let mut sink = String::new();
    UuidFormat::default()
        .write(&mut sink, Uuid::default())
        .unwrap();
    assert_eq!(sink, "00000000-0000-0000-0000-000000000000");
    assert!(ietf.write(&mut String::new(), Uuid::nil()).is_err());
    // The version bits of the Nil UUID are 0, but it is of no variant with a version.
    assert!(versions.write(&mut String::new(), Uuid::nil()).is_err());
}

/// A write changes nothing the sink held: it appends after it, into a sink with room or none. A
/// refused write leaves the sink as it was given, its length and every byte of it.
#[test]
fn a_write_appends_and_a_refused_one_leaves_the_sink_as_it_was() {
    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .unwrap();
    let id = UuidFormat::STANDARD.read(TEXT).unwrap();
    let (most, least) = id.as_u64_pair();
    for room in [0, 1, 64] {
        let mut text = String::with_capacity(room);
        text.push_str("held \u{1f600}");
        let mut octets: Vec<u8> = Vec::with_capacity(room);
        octets.extend_from_slice(&[0xff, 0x00, b'-']);
        let (text_before, octets_before) = (text.clone(), octets.clone());

        assert!(ietf.write(&mut text, Uuid::nil()).is_err());
        assert!(ietf.write_parts(&mut octets, 0, 0).is_err());
        assert!(ietf.write_str(&mut text, &Uuid::max().to_string()).is_err());
        assert!(ietf.write_str(&mut octets, "{f81d4fae}").is_err());
        assert_eq!((&text, &octets), (&text_before, &octets_before), "{room}");

        ietf.write(&mut text, id).unwrap();
        ietf.write_parts(&mut octets, most, least).unwrap();
        ietf.write_str(&mut text, &TEXT.to_uppercase()).unwrap();
        assert_eq!(text, format!("{text_before}{TEXT}{}", TEXT.to_uppercase()));
        assert_eq!(octets[..3], octets_before[..]);
        assert_eq!(&octets[3..], TEXT.as_bytes());
    }
}

/// The write of a text appends it as given, its case kept, where the read reads it, and refuses it
/// with the read's error, its index into the text given.
#[test]
fn a_write_of_a_text_is_the_read_of_it() {
    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .unwrap();
    let mixed = "F81d4FAE-7dec-11D0-a765-00A0c91e6Bf6";
    let texts = [
        TEXT,
        mixed,
        "",
        "f81d4fae",
        "f81d4fae-7dec-11d0-a765-00a0c91e6bf6-",
        "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}",
        "f81d4fae-7dec-11d0-a765-00a0c91e6bf\u{1f600}",
        "f81d4fae\u{2010}7dec-11d0-a765-00a0c91e6bf6",
        "00000000-0000-0000-0000-000000000000",
    ];
    for format in [UuidFormat::STANDARD, ietf] {
        for text in texts {
            let mut sink = String::new();
            let answer = format.write_str(&mut sink, text);
            assert_eq!(answer, format.read(text).map(|_| ()), "{text}");
            assert_eq!(format.is_writable_str(text), answer.is_ok());
            assert_eq!(sink, if answer.is_ok() { text } else { "" });
        }
    }
    let mut sink = Vec::new();
    UuidFormat::STANDARD.write_str(&mut sink, mixed).unwrap();
    assert_eq!(sink, mixed.as_bytes());
}

/// A write's spelling is the crate's `Display`, lower case with its four hyphens, and the digits
/// of the 16 octets in order, the first the most significant; the format reads it back as the same
/// UUID.
#[test]
fn a_write_spells_the_octets_in_lower_case() {
    let mut random = Random(0x5eed_0003);
    for _ in 0..20_000 {
        let bits = (u128::from(random.next()) << 64) | u128::from(random.next());
        let id = Uuid::from_u128(bits);
        let digits = format!("{bits:032x}");
        let wanted = [
            &digits[0..8],
            &digits[8..12],
            &digits[12..16],
            &digits[16..20],
            &digits[20..32],
        ]
        .join("-");
        let mut text = String::new();
        UuidFormat::STANDARD.write(&mut text, id).unwrap();
        assert_eq!(text, wanted);
        assert_eq!(id.to_string(), wanted);
        assert_eq!(UuidFormat::STANDARD.read(&text), Ok(id));
        let mut octets = Vec::new();
        UuidFormat::STANDARD
            .write_parts(&mut octets, (bits >> 64) as u64, bits as u64)
            .unwrap();
        assert_eq!(octets, wanted.as_bytes());
    }
}

/// A refusal of an option carries what the options judged of the UUID, its variant and the four
/// bits of its version field, whatever the variant, from a read and a write alike, for a UUID of
/// each variant and of each version, listed and not.
#[test]
fn a_refusal_of_an_option_carries_the_variant_and_the_version_bits_of_the_uuid() {
    let (mut variants_refused, mut versions_refused) = (0, 0);
    for format in formats() {
        for id in grid() {
            let text = id.to_string();
            let read = format.read(&text);
            let written = format.write(&mut String::new(), id);
            let parted = {
                let (most, least) = id.as_u64_pair();
                format.write_parts(&mut Vec::new(), most, least)
            };
            let given = format.write_str(&mut String::new(), &text);
            for answer in [read.map(|_| ()), written, parted, given] {
                let Err(UuidParserError::Constraint {
                    constraint,
                    variant: found,
                    version_bits,
                    ..
                }) = answer
                else {
                    assert!(answer.is_ok(), "{format:?} {text}: {answer:?}");
                    continue;
                };
                assert_eq!(found, variant(id), "{text}");
                assert_eq!(version_bits, id.as_bytes()[6] >> 4, "{text}");
                assert_eq!(
                    u32::from(version_bits),
                    text[14..15].chars().next().unwrap().to_digit(16).unwrap()
                );
                if found == Variant::Ietf {
                    assert_eq!(Some(version_bits), version(id));
                }
                match constraint {
                    Constraint::Variants => variants_refused += 1,
                    _ => versions_refused += 1,
                }
            }
        }
    }
    assert!(
        variants_refused > 1000 && versions_refused > 1000,
        "{variants_refused} for variants, {versions_refused} for versions"
    );
}

/// The read through a value function hands the UUID's two halves, the first 8 octets and the last
/// 8 as unsigned numbers, the first octet the most significant, and calls the function once after
/// the text is judged, and never for a text refused. A write by parts takes the same halves back.
#[test]
fn a_value_function_is_handed_the_halves_and_the_parts_write_them() {
    let halves = UuidFormat::STANDARD.read_value(TEXT, |most, least| (most, least));
    assert_eq!(halves, Ok((0xf81d_4fae_7dec_11d0, 0xa765_00a0_c91e_6bf6)));
    let ffff = "ffffffff-ffff-ffff-ffff-ffffffffffff";
    assert_eq!(
        UuidFormat::STANDARD.read_value(ffff, |most, least| (most, least)),
        Ok((u64::MAX, u64::MAX))
    );
    let mut text = String::new();
    UuidFormat::STANDARD
        .write_parts(&mut text, 0xf81d_4fae_7dec_11d0, 0xa765_00a0_c91e_6bf6)
        .unwrap();
    assert_eq!(text, TEXT);

    let ietf = UuidFormat::builder()
        .variants(&[Variant::Ietf])
        .build()
        .unwrap();
    for (format, text, called) in [
        (ietf, TEXT, 1),
        (ietf, "00000000-0000-0000-0000-000000000000", 0),
        (ietf, "f81d4fae", 0),
        (UuidFormat::STANDARD, "x", 0),
    ] {
        let mut calls = 0;
        let read = format.read_value(text, |_, _| calls += 1);
        assert_eq!(calls, called, "{text}");
        assert_eq!(read.is_ok(), called == 1);
        let mut calls = 0;
        let quiet = format.try_read_value(text, |_, _| calls += 1);
        assert_eq!((calls, quiet.is_some()), (called, called == 1), "{text}");
    }
}

/// An index counts bytes from the start of the text given, and every byte before it is ASCII, so
/// it is the suite's index in code points too. A character beyond U+FFFF, or an octet that is no
/// UTF-8, is refused where it stands, by every read and by the write of a text, and a range read
/// from a slice of a larger text counts from the slice's start.
#[test]
fn an_index_counts_bytes_and_every_byte_before_it_is_ascii() {
    let syntax = |answer: Result<(), UuidParserError>| match answer {
        Err(UuidParserError::Syntax { reason, index, .. }) => Some((reason, index)),
        _ => None,
    };
    for place in 0..36 {
        let wanted = if [8, 13, 18, 23].contains(&place) {
            Reason::Separator
        } else {
            Reason::Digit
        };
        let mut astral = String::from(TEXT);
        astral.replace_range(place..=place, "\u{1f600}");
        let mut octets = TEXT.as_bytes().to_vec();
        octets[place] = 0xff;
        let larger = format!("\u{1f600}\u{e9}{astral}\u{1f600}");
        let range = &larger[6..6 + astral.len()];
        let mut sink = String::new();
        let answers = [
            syntax(UuidFormat::STANDARD.read(&astral).map(|_| ())),
            syntax(UuidFormat::STANDARD.read(&octets).map(|_| ())),
            syntax(UuidFormat::STANDARD.read(range).map(|_| ())),
            syntax(UuidFormat::STANDARD.read_str(&octets).map(|_| ())),
            syntax(UuidFormat::STANDARD.write_str(&mut sink, &astral)),
            syntax(UuidFormat::STANDARD.write_str(&mut sink, range)),
        ];
        assert_eq!(answers, [Some((wanted, place)); 6], "{place}");
        assert!(astral.as_bytes()[..place].is_ascii());
        assert_eq!(astral[..place].chars().count(), place);
    }
    // The three octets of an encoded surrogate are refused at the first, as any octet beyond ASCII.
    let mut octets = TEXT.as_bytes()[..9].to_vec();
    octets.extend([0xed, 0xa0, 0x80]);
    assert_eq!(
        syntax(UuidFormat::STANDARD.read(&octets).map(|_| ())),
        Some((Reason::Digit, 9))
    );
}

/// The checks answer true exactly where the read or the write succeeds, and every read of a format
/// agrees with `read`, over generated texts and UUIDs under generated options.
#[test]
fn the_checks_and_the_reads_agree_with_the_read_and_the_write() {
    let mut random = Random(0x5eed_0004);
    let formats = formats();
    let pieces = ["-", "0", "a", "F", "g", "\u{e9}", "\u{1f600}", "{", ""];
    for _ in 0..200_000 {
        let format = formats[random.below(formats.len())];
        let bits = (u128::from(random.next()) << 64) | u128::from(random.next());
        let id = Uuid::from_u128(bits);
        let mut text = id.to_string();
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
        assert_eq!(format.is_valid(&text), read.is_ok(), "{text}");
        assert_eq!(format.try_read(&text), read.ok(), "{text}");
        assert_eq!(
            format.read_str(&text).map(str::to_owned),
            read.map(|_| text.clone())
        );
        assert_eq!(format.try_read_str(&text), read.ok().map(|_| text.as_str()));
        let halves = format.read_value(&text, Uuid::from_u64_pair);
        assert_eq!(halves, read, "{text}");
        assert_eq!(format.try_read_value(&text, Uuid::from_u64_pair), read.ok());
        let mut sink = String::new();
        let given = format.write_str(&mut sink, &text);
        assert_eq!(given, read.map(|_| ()), "{text}");
        assert_eq!(format.is_writable_str(&text), given.is_ok());

        let written = format.write(&mut String::new(), id);
        assert_eq!(format.is_writable(id), written.is_ok());
        let (most, least) = id.as_u64_pair();
        assert_eq!(format.is_writable_parts(most, least), written.is_ok());
        assert_eq!(written, format.read(&id.to_string()).map(|_| ()));
    }
}
