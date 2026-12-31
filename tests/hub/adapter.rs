//! What ltr8-uuid states to the shared reader of case format version 3: its three formats, each the
//! one format type of a form, how each is made from a case's options, every entry point of it, its
//! values both ways, its refusals, and the figures of a run of the hub's suite. This is the one
//! file of the suite's reader that names the library.

use std::collections::BTreeMap;
use std::fmt::Write;

use ltr8_uuid::{
    BuildError, Constraint, Form, Reason, Uuid, UuidFormat, UuidParserError, Variant,
    timestamp_field, unix_millis, unix_nanos, variant, version,
};
use serde_json::json;

#[path = "counts.rs"]
mod counts;

use crate::asks;
use crate::reader::adapter::{
    Adapter, Handed, Kind, Listing, Made, MadeRefusal, Options, Pin, PortError, Refusal, Said,
    Section, Unstated, WriteEntry, WriteText,
};
use crate::reader::json::Json;
use crate::reader::judge::{Asks, Format};
use crate::reader::suite::Case;

// Each format's constant is a `const` item, which these compile only where it is.
const _: UuidFormat = UuidFormat::STANDARD;
const _: UuidFormat = UuidFormat::COMPACT;
const _: UuidFormat = UuidFormat::BRACED;

/// The adapter of the port.
pub fn adapter() -> Adapter {
    Adapter {
        hub: "ltr8-uuid",
        source: &["src"],
        crate_name: "ltr8_uuid",
        variable: "LTR8_HUB_UUID",
        pin: Pin {
            script: "scripts/fetch-references.sh",
            name: "HUB_PIN",
        },
        formats: vec![
            uuid(
                "uuid",
                make_hyphenated,
                ("STANDARD", UuidFormat::STANDARD),
                SEPARATED,
            ),
            // Every place of the 32 digits holds a digit, so no text of them is refused for a
            // separator.
            uuid(
                "uuid-compact",
                make_compact,
                ("COMPACT", UuidFormat::COMPACT),
                &["DIGIT", "LENGTH"],
            ),
            uuid(
                "uuid-braced",
                make_braced,
                ("BRACED", UuidFormat::BRACED),
                SEPARATED,
            ),
        ],
        declared: vec![(
            "lone_surrogates",
            "a Rust string is UTF-8, which holds no lone surrogate",
        )],
        own: vec![],
        sections: vec![
            (
                "The formats",
                Section::Asked(&[
                    ("uuid: read(octets)", 3457),
                    ("uuid: read back", 688),
                    ("uuid-compact: read(octets)", 2467),
                    ("uuid-compact: read back", 413),
                    ("uuid-braced: read(octets)", 2703),
                    ("uuid-braced: read back", 413),
                ]),
            ),
            (
                "The reasons",
                Section::Nothing(
                    "its table is read as a table of names and held to the listing both ways; \
                     the index of each reason is the cases' answers",
                ),
            ),
            (
                "The value",
                Section::Nothing(
                    "its table names the members of `accepted`, which the adapter's fields give \
                     of every value read and the reader compares; the order of UUIDs and a UUID \
                     of 15 or 17 octets, which no case states, are held by the port's own tests",
                ),
            ),
            (
                "The options",
                Section::Asked(&[
                    ("uuid: make", 2053),
                    ("uuid: rebuilt from its accessors", 2041),
                    ("uuid: write(String)", 1557),
                    ("uuid: write(String) again", 70),
                    ("uuid-compact: make", 1546),
                    ("uuid-compact: rebuilt from its accessors", 1546),
                    ("uuid-compact: write(String)", 1007),
                    ("uuid-compact: write(String) again", 70),
                    ("uuid-braced: make", 1664),
                    ("uuid-braced: rebuilt from its accessors", 1664),
                    ("uuid-braced: write(String)", 1007),
                    ("uuid-braced: write(String) again", 70),
                ]),
            ),
            (
                "Disputed cases",
                Section::Nothing(
                    "it states that the directory of the cases a port disputes is absent, and is \
                     no part of the suite",
                ),
            ),
            (
                "The tools",
                Section::Nothing("it states how the hub writes and checks its suite"),
            ),
        ],
        differences: vec![],
        counts: counts::COUNTS,
        untabled: vec![],
        uncased: vec![],
        set_aside: vec![
            ("variant", OF_THE_VALUE),
            ("version", OF_THE_VALUE),
            ("timestamp_field", OF_THE_VALUE),
            ("unix_millis", OF_THE_VALUE),
            ("unix_nanos", OF_THE_VALUE),
        ],
        debug_by_hand: vec![],
        debug_in_macro: vec![],
        port_tests: vec![
            (
                "the order of UUIDs over the accepted values of the suite",
                "the_values_of_the_suite_are_in_the_order_of_their_octets",
            ),
            (
                "a UUID of 15 or 17 octets",
                "octets_of_another_number_than_16_make_no_uuid",
            ),
        ],
        value_members: vec![],
    }
}

/// A function of a UUID that answers a member of `accepted`, which no entry point is.
const OF_THE_VALUE: &str = "a function of a UUID that answers a member of `accepted`: the adapter's \
                            fields of a value call it of every value read, handed or written \
                            back, and the reader compares what it answers with each case";

fn reason_name(reason: Reason) -> &'static str {
    match reason {
        Reason::Digit => "DIGIT",
        Reason::Separator => "SEPARATOR",
        Reason::Length => "LENGTH",
        _ => "a reason this adapter does not know",
    }
}

fn constraint_name(constraint: Constraint) -> &'static str {
    match constraint {
        Constraint::Variants => "variants",
        Constraint::Versions => "versions",
        _ => "a constraint this adapter does not know",
    }
}

fn variant_name(variant: Variant) -> &'static str {
    match variant {
        Variant::NcsCompatible => "NCS_COMPATIBLE",
        Variant::Ietf => "IETF",
        Variant::MicrosoftCompatible => "MICROSOFT_COMPATIBLE",
        Variant::ReservedFuture => "RESERVED_FUTURE",
    }
}

fn variant_of(name: &str) -> Variant {
    match name {
        "NCS_COMPATIBLE" => Variant::NcsCompatible,
        "IETF" => Variant::Ietf,
        "MICROSOFT_COMPATIBLE" => Variant::MicrosoftCompatible,
        "RESERVED_FUTURE" => Variant::ReservedFuture,
        other => panic!("the variant {other} is none of the four"),
    }
}

impl PortError for UuidParserError {
    fn said(&self) -> Said {
        match *self {
            UuidParserError::Syntax { reason, index, .. } => {
                Said::new(Kind::Syntax, reason_name(reason)).index(index)
            }
            UuidParserError::Constraint {
                constraint,
                variant,
                version_bits,
                ..
            } => Said::new(Kind::Constraint, constraint_name(constraint))
                .figure("variant", json!(variant_name(variant)))
                .figure("version_bits", json!(version_bits)),
            _ => Said::new(Kind::Syntax, "a refusal this adapter does not know"),
        }
    }
}

/// The variant and the four version bits of the UUID a case's refusal for an option is of, as the
/// hub's README states them: the variant by the first digit of the fourth group, and the version
/// bits by the first digit of the third, whatever the variant. They are of the case's text, or of
/// its value's octets, and of no refusal but one for an option.
fn value_figures(case: &Case) -> BTreeMap<String, Json> {
    let mut out = BTreeMap::new();
    if case
        .refused
        .as_ref()
        .and_then(|r| r.get("constraint"))
        .is_none()
    {
        return out;
    }
    // A text refused for an option is of its form, so its digits are its 32 hexadecimal digits,
    // whichever the form.
    let digits: Vec<u8> = match (case.input_str(), &case.value) {
        (Some(text), _) => text.bytes().filter(u8::is_ascii_hexdigit).collect(),
        (None, Some(value)) => value["octets"]
            .as_str()
            .expect("a value's octets")
            .bytes()
            .collect(),
        _ => return out,
    };
    let digit = |at: usize| {
        char::from(digits[at]).to_digit(16).unwrap_or_else(|| {
            panic!("no hexadecimal digit at {at} of a UUID refused for an option")
        })
    };
    // The 32 digits: the third group begins at 12, the fourth at 16.
    let version_bits = digit(12);
    let variant = match digit(16) {
        0..=7 => "NCS_COMPATIBLE",
        8..=11 => "IETF",
        12 | 13 => "MICROSOFT_COMPATIBLE",
        _ => "RESERVED_FUTURE",
    };
    out.insert("variant".to_string(), json!(variant));
    out.insert("version_bits".to_string(), json!(version_bits));
    out
}

/// The refusals of the format, each variant with its kind.
fn refusals() -> Vec<Refusal> {
    let row = |kind, variant| Refusal {
        kind,
        type_name: "UuidParserError",
        variant,
        names: &[],
        stands: false,
    };
    vec![
        row(Kind::Syntax, "Syntax"),
        row(Kind::Constraint, "Constraint"),
    ]
}

fn list_shape(value: &Json) -> bool {
    value.is_array()
}

fn object_shape(value: &Json) -> bool {
    value.is_object()
}

/// The format of a form made from a case's options, its refusal of them, or none where a version
/// listed is outside the `u8` a version is.
fn make(form: Form, options: Option<&Options>) -> Made<UuidFormat> {
    let mut b = UuidFormat::builder().form(form);
    for (name, value) in options.into_iter().flatten() {
        let list = value
            .as_array()
            .unwrap_or_else(|| panic!("{name} is {value}, no list"));
        match name.as_str() {
            "variants" => {
                let variants: Vec<Variant> = list
                    .iter()
                    .map(|v| variant_of(v.as_str().expect("a variant's name")))
                    .collect();
                b = b.variants(&variants);
            }
            "versions" => {
                let mut versions = Vec::new();
                for v in list {
                    let n = v
                        .as_i64()
                        .unwrap_or_else(|| panic!("the version {v} is no integer"));
                    match u8::try_from(n) {
                        Ok(n) => versions.push(n),
                        Err(_) if n < 0 => return Made::Unstated(Unstated::BelowZero { ty: "u8" }),
                        Err(_) => {
                            return Made::Unstated(Unstated::Outside {
                                option: "versions",
                                ty: "u8",
                                min: 0,
                                max: 255,
                            });
                        }
                    }
                }
                b = b.versions(&versions);
            }
            other => panic!("the option {other} is none this adapter knows"),
        }
    }
    made(b.build())
}

fn make_hyphenated(options: Option<&Options>) -> Made<UuidFormat> {
    make(Form::Hyphenated, options)
}

fn make_compact(options: Option<&Options>) -> Made<UuidFormat> {
    make(Form::Compact, options)
}

fn make_braced(options: Option<&Options>) -> Made<UuidFormat> {
    make(Form::Braced, options)
}

fn made(built: Result<UuidFormat, BuildError>) -> Made<UuidFormat> {
    match built {
        Ok(format) => Made::Format(format),
        Err(error) => Made::Refused(MadeRefusal::of(&error)),
    }
}

/// The 32 lower-case digits of 16 octets.
fn hex(octets: &[u8]) -> String {
    octets.iter().fold(String::new(), |mut text, b| {
        let _ = write!(text, "{b:02x}");
        text
    })
}

/// A UUID as the hub states a value: its octets, its variant, and its version and time where it
/// has them.
fn uuid_fields(id: &Uuid) -> Json {
    let id = *id;
    let mut fields = json!({
        "octets": hex(id.as_bytes()),
        "variant": variant_name(variant(id)),
    });
    if let Some(v) = version(id) {
        fields["version"] = json!(v);
    }
    if let Some(t) = timestamp_field(id) {
        fields["timestamp"] = json!(t.to_string());
    }
    if let Some(m) = unix_millis(id) {
        fields["unix_millis"] = json!(m);
    }
    if let Some(n) = unix_nanos(id) {
        fields["instant"] = json!(n.to_string());
    }
    fields
}

/// The host's UUID of a value as the hub states it: its 16 octets.
fn uuid_of(value: &Json) -> Result<Uuid, &'static str> {
    let digits = value
        .get("octets")
        .and_then(Json::as_str)
        .ok_or("a value with no octets")?;
    if digits.len() != 32 {
        return Err("octets of another number than 16");
    }
    let mut octets = [0u8; 16];
    for (at, octet) in octets.iter_mut().enumerate() {
        *octet = u8::from_str_radix(&digits[2 * at..2 * at + 2], 16)
            .map_err(|_| "octets that are no hexadecimal digits")?;
    }
    Ok(Uuid::from_bytes(octets))
}

/// The value a value function is handed, the two halves, as the hub states the UUID they make.
fn halves(most: u64, least: u64) -> Json {
    uuid_fields(&Uuid::from_u64_pair(most, least))
}

/// The reasons of a form with a place that holds no digit.
const SEPARATED: &[&str] = &["DIGIT", "SEPARATOR", "LENGTH"];

/// A format of the suite: the format type made with the form, its constant, the reasons its cases
/// state, and the value's own text, which is of the 36 characters and so asked of `uuid` alone.
fn uuid(
    name: &'static str,
    make: fn(Option<&Options>) -> Made<UuidFormat>,
    standard: (&'static str, UuidFormat),
    reasons: &[&'static str],
) -> Box<dyn Asks> {
    let l = Listing {
        options: vec![("variants", list_shape), ("versions", list_shape)],
        reasons: reasons.iter().map(|r| (*r, true)).collect(),
        constraints: vec!["variants", "versions"],
        value: Some(object_shape),
        writes: true,
        writes_value: true,
        reads_text: true,
        ..Listing::default()
    };
    let mut f = Format::new(name, l, make, uuid_of, uuid_fields);
    f.options_refusal = "BuildError";
    f.standard = Some(standard);
    f.rebuilt = Some(|f| {
        let mut b = UuidFormat::builder().form(f.form());
        if let Some(v) = f.variants() {
            b = b.variants(v);
        }
        if let Some(v) = f.versions() {
            b = b.versions(v);
        }
        b.build().expect("the options of a format make it again")
    });
    f.reads = vec![
        asks!(read_str, uuid_fields => |f, t| f.read(t)),
        asks!(read_octets, uuid_fields => |f, t| f.read(t)),
        asks!(quiet_str, uuid_fields => |f, t| f.try_read(t)),
        asks!(quiet_octets, uuid_fields => |f, t| f.try_read(t)),
        asks!(check_str => |f, t| f.is_valid(t)),
        asks!(check_octets => |f, t| f.is_valid(t)),
        asks!(borrowed_str => |f, t| f.read_str(t)),
        asks!(borrowed_octets => |f, t| f.read_str(t).map(str::as_bytes)),
        asks!(quiet_borrowed_str => |f, t| f.try_read_str(t)),
        asks!(quiet_borrowed_octets => |f, t| f.try_read_str(t).map(str::as_bytes)),
    ];
    f.reads.push(
        asks!(by_value_str(Handed::ValueAlone) => |f, t, k| f.read_value(t, |most, least| {
            k(halves(most, least))
        })),
    );
    f.reads.push(
        asks!(by_value_octets(Handed::ValueAlone) => |f, t, k| f.read_value(t, |most, least| {
            k(halves(most, least))
        })),
    );
    f.reads.push(
        asks!(quiet_by_value_str(Handed::ValueAlone) => |f, t, k| f.try_read_value(t, |most, least| {
            k(halves(most, least))
        })),
    );
    f.reads.push(
        asks!(quiet_by_value_octets(Handed::ValueAlone) => |f, t, k| f.try_read_value(t, |most, least| {
            k(halves(most, least))
        })),
    );
    let write: WriteEntry<UuidFormat, Uuid> = asks!(write | f, v, s | f.write(s, *v));
    f.writes
        .push(asks!(check write, value => |f, v| f.is_writable(*v)));
    let parts: fn(&Uuid) -> Option<(u64, u64)> = |v| Some(v.as_u64_pair());
    let write: WriteEntry<UuidFormat, Uuid> =
        asks!(parts parts => |f, p, s| f.write_parts(s, p.0, p.1));
    f.writes
        .push(asks!(check write, parts parts => |f, p| f.is_writable_parts(p.0, p.1)));
    if standard.1.form() == Form::Hyphenated {
        f.writes.push(asks!(shown => |v| v.to_string()));
    }
    let text: WriteText<UuidFormat> = asks!(text | f, t, s | f.write_str(s, t));
    f.write_text = Some(asks!(check text, text => |f, t| f.is_writable_str(t)));
    f.refusals = refusals();
    f.value_figures = Some(value_figures);
    f.unasked = vec![
        ("builder", MADE_BY),
        ("form", MADE_BY),
        ("variants", MADE_BY),
        ("versions", MADE_BY),
    ];
    f.reaches = vec![
        "UuidFormatBuilder",
        "BuildError",
        "Sink",
        "Reason",
        "Constraint",
        "Variant",
        "Form",
    ];
    Box::new(f)
}

/// The accessors and the builder of the format, which make and rebuilt ask, and no entry point.
const MADE_BY: &str = "made by the builder, and read back by rebuilt from its accessors";
