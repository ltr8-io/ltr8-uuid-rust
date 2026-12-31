//! Random texts, read by the library and by a second reading written another way: from the layout
//! of the text, and from the 128 bits as one number, with none of the library's code. They must
//! agree on every verdict, reason, index and answer.

mod random;

use ltr8_uuid::{
    Constraint, Form, Reason, Uuid, UuidFormat, UuidParserError, Variant, timestamp_field,
    unix_millis, unix_nanos, variant, version,
};
use random::Random;

/// The layout of the text, an `x` for a digit.
const LAYOUT: &[u8; 36] = b"xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx";

/// The layouts of the other forms.
const COMPACT: &[u8; 32] = b"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
const BRACED: &[u8; 38] = b"{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}";

/// The second reading of a text: each byte against the layout, and the digits as one number.
fn reference(text: &[u8]) -> Result<u128, (Reason, usize)> {
    reference_of(LAYOUT, text)
}

/// The second reading of a text of any layout, whose places other than a digit's each take their
/// one byte.
fn reference_of(layout: &[u8], text: &[u8]) -> Result<u128, (Reason, usize)> {
    for (place, (&wanted, &byte)) in layout.iter().zip(text).enumerate() {
        match wanted {
            b'x' if !byte.is_ascii_hexdigit() => return Err((Reason::Digit, place)),
            b'x' => {}
            other if byte != other => return Err((Reason::Separator, place)),
            _ => {}
        }
    }
    if text.len() != layout.len() {
        return Err((Reason::Length, text.len().min(layout.len())));
    }
    let digits = text.iter().filter(|byte| byte.is_ascii_hexdigit());
    Ok(digits.fold(0u128, |all, &byte| {
        (all << 4) | u128::from((byte as char).to_digit(16).expect("a digit"))
    }))
}

/// What the bits say, by shifting one number, and not by the octets in turn.
struct Meaning {
    variant: Variant,
    version: Option<u8>,
    field: Option<u64>,
    nanos: Option<i128>,
    millis: Option<i64>,
}

fn meaning(bits: u128) -> Meaning {
    let variant = match (bits >> 61) & 0b111 {
        0b000..=0b011 => Variant::NcsCompatible,
        0b100 | 0b101 => Variant::Ietf,
        0b110 => Variant::MicrosoftCompatible,
        _ => Variant::ReservedFuture,
    };
    let version = (variant == Variant::Ietf).then_some(((bits >> 76) & 0xF) as u8);
    let low32 = (bits >> 96) as u64;
    let mid16 = ((bits >> 80) & 0xFFFF) as u64;
    let twelve = ((bits >> 64) & 0xFFF) as u64;
    let field = match version {
        Some(1) => Some(low32 + (mid16 << 32) + (twelve << 48)),
        Some(6) => Some((low32 << 28) + (mid16 << 12) + twelve),
        Some(7) => Some((bits >> 80) as u64),
        _ => None,
    };
    // 1582-10-15 to 1970-01-01 is 141,427 days, and a day is 864,000,000,000 intervals of 100 ns.
    let before_1970: i128 = 141_427 * 864_000_000_000;
    let nanos = field.map(|field| match version {
        Some(7) => i128::from(field) * 1_000_000,
        _ => (i128::from(field) - before_1970) * 100,
    });
    let millis = nanos.map(|nanos| nanos.div_euclid(1_000_000) as i64);
    Meaning {
        variant,
        version,
        field,
        nanos,
        millis,
    }
}

const POOL: &[&str] = &[
    "0",
    "9",
    "a",
    "f",
    "A",
    "F",
    "g",
    "G",
    "-",
    "-",
    " ",
    "{",
    "}",
    "x",
    "_",
    "+",
    "\0",
    "\u{7f}",
    "\u{e9}",
    "\u{663}",
    "\u{ff10}",
    "\u{2010}",
    "\u{1f600}",
    "\u{10ffff}",
];

fn fresh(random: &mut Random) -> String {
    let mut bits = (u128::from(random.next()) << 64) | u128::from(random.next());
    // A fresh UUID of a version and variant that the answers reach: the rest are as random.
    if random.below(2) == 0 {
        bits = (bits & !(0xF << 76)) | (u128::from(random.below(16) as u8) << 76);
        bits = (bits & !(0b11 << 62)) | (0b10 << 62);
    }
    let hex = format!("{bits:032x}");
    let hex = if random.below(2) == 0 {
        hex.to_uppercase()
    } else {
        hex
    };
    [
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32],
    ]
    .join("-")
}

fn mutated(random: &mut Random) -> Vec<u8> {
    let text = fresh(random);
    mutate(random, &text)
}

fn mutate(random: &mut Random, text: &str) -> Vec<u8> {
    let mut text: Vec<char> = text.chars().collect();
    for _ in 0..random.below(4) {
        let at = random.below(text.len() + 1);
        let other = random.one_of(POOL).chars().next().expect("a character");
        match random.below(6) {
            0 if at < text.len() => text[at] = other,
            1 if at < text.len() => drop(text.remove(at)),
            2 => text.insert(at, other),
            3 => text.truncate(at),
            4 => text.extend(random.one_of(POOL).chars()),
            _ => {
                let more = random.below(40);
                text.extend((0..more).map(|_| random.one_of(&['a', '-', '1'])));
            }
        }
    }
    let text: String = text.into_iter().collect();
    if random.below(10) == 0 {
        // Bytes that are no UTF-8 at a place in the text.
        let mut bytes = text.into_bytes();
        let at = random.below(bytes.len() + 1);
        bytes.insert(at, random.one_of(&[0x80, 0xC0, 0xED, 0xF5, 0xFF]));
        return bytes;
    }
    text.into_bytes()
}

#[test]
fn random_texts_are_read_as_a_second_reading_reads_them() {
    let mut random = Random(0x5eed_0001);
    let (mut accepted, mut refused) = (0, 0);
    for _ in 0..300_000 {
        let text = mutated(&mut random);
        let said = UuidFormat::STANDARD.read(&text);
        match (reference(&text), said) {
            (Ok(bits), Ok(id)) => {
                accepted += 1;
                assert_eq!(id.as_u128(), bits, "{text:?}");
                assert_eq!(id.to_string(), id.to_string().to_lowercase());
                let meant = meaning(bits);
                assert_eq!(variant(id), meant.variant, "{text:?}");
                assert_eq!(version(id), meant.version, "{text:?}");
                assert_eq!(timestamp_field(id), meant.field, "{text:?}");
                assert_eq!(unix_nanos(id), meant.nanos, "{text:?}");
                assert_eq!(unix_millis(id), meant.millis, "{text:?}");
            }
            (
                Err((reason, index)),
                Err(UuidParserError::Syntax {
                    reason: got,
                    index: at,
                    ..
                }),
            ) => {
                refused += 1;
                assert_eq!((got, at), (reason, index), "{text:?}");
                // Every byte before a refusal is ASCII, so the index is as good in any unit.
                assert!(text[..index].is_ascii(), "{text:?}");
            }
            (second, first) => panic!("{text:?}: {second:?} against {first:?}"),
        }
    }
    // Both kinds of text are met, and many.
    assert!(
        accepted > 50_000 && refused > 50_000,
        "{accepted} accepted, {refused} refused"
    );
}

/// Random texts of each form, and of the others, are read by the format of the form as a second
/// reading of its layout reads them.
#[test]
fn random_texts_of_each_form_are_read_as_a_second_reading_reads_them() {
    let mut random = Random(0x5eed_0005);
    let forms: [(Form, &[u8]); 3] = [
        (Form::Hyphenated, LAYOUT),
        (Form::Compact, COMPACT),
        (Form::Braced, BRACED),
    ];
    let (mut accepted, mut refused) = (0, 0);
    for _ in 0..300_000 {
        let (form, layout) = forms[random.below(3)];
        let format = UuidFormat::builder().form(form).build().unwrap();
        let hyphenated = fresh(&mut random);
        let start = match random.below(4) {
            0 => hyphenated.replace('-', ""),
            1 => format!("{{{hyphenated}}}"),
            2 => hyphenated,
            _ => {
                let digits = hyphenated.replace('-', "");
                let mut digits = digits.chars();
                layout
                    .iter()
                    .map(|&place| match place {
                        b'x' => digits.next().expect("a digit"),
                        other => char::from(other),
                    })
                    .collect()
            }
        };
        let text = mutate(&mut random, &start);
        match (reference_of(layout, &text), format.read(&text)) {
            (Ok(bits), Ok(id)) => {
                accepted += 1;
                assert_eq!(id.as_u128(), bits, "{form:?} {text:?}");
            }
            (Err(wanted), Err(UuidParserError::Syntax { reason, index, .. })) => {
                refused += 1;
                assert_eq!((reason, index), wanted, "{form:?} {text:?}");
                assert!(text[..index].is_ascii(), "{text:?}");
            }
            (second, first) => panic!("{form:?} {text:?}: {second:?} against {first:?}"),
        }
    }
    assert!(
        accepted > 30_000 && refused > 100_000,
        "{accepted} accepted, {refused} refused"
    );
}

/// The options, as a second reading judges them: a list is a set, and a UUID is admitted when it is
/// in each set given.
#[test]
fn random_options_admit_what_a_second_reading_admits() {
    let mut random = Random(0x5eed_0002);
    let names = [
        Variant::NcsCompatible,
        Variant::Ietf,
        Variant::MicrosoftCompatible,
        Variant::ReservedFuture,
    ];
    let (mut built, mut unbuilt) = (0, 0);
    for _ in 0..20_000 {
        let variants: Option<Vec<Variant>> = (random.below(2) == 0).then(|| {
            let count = random.below(6);
            (0..count).map(|_| random.one_of(&names)).collect()
        });
        let versions: Option<Vec<u8>> = (random.below(2) == 0).then(|| {
            let count = random.below(6);
            (0..count).map(|_| random.below(18) as u8).collect()
        });
        let mut builder = UuidFormat::builder();
        if let Some(variants) = &variants {
            builder = builder.variants(variants);
        }
        if let Some(versions) = &versions {
            builder = builder.versions(versions);
        }
        let makes_none = variants.as_ref().is_some_and(Vec::is_empty)
            || versions
                .as_ref()
                .is_some_and(|v| v.is_empty() || v.iter().any(|&n| n > 15))
            || (versions.is_some()
                && variants
                    .as_ref()
                    .is_some_and(|v| !v.contains(&Variant::Ietf)));
        let Ok(format) = builder.build() else {
            assert!(makes_none, "{variants:?} {versions:?}");
            unbuilt += 1;
            continue;
        };
        assert!(!makes_none, "{variants:?} {versions:?}");
        built += 1;
        for _ in 0..20 {
            let text = fresh(&mut random);
            let id: Uuid = UuidFormat::STANDARD.read(&text).expect("a UUID");
            let own = variant(id);
            let wrong = if variants.as_ref().is_some_and(|v| !v.contains(&own)) {
                Some(Constraint::Variants)
            } else if versions
                .as_ref()
                .is_some_and(|v| version(id).is_none_or(|found| !v.contains(&found)))
            {
                Some(Constraint::Versions)
            } else {
                None
            };
            match (format.read(&text), wrong) {
                (Ok(read), None) => assert_eq!(read, id),
                (Err(UuidParserError::Constraint { constraint, .. }), Some(expected)) => {
                    assert_eq!(constraint, expected);
                }
                (said, wrong) => panic!("{text} {variants:?} {versions:?}: {said:?}, {wrong:?}"),
            }
        }
    }
    assert!(
        built > 1000 && unbuilt > 1000,
        "{built} built, {unbuilt} not"
    );
}
