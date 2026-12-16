//! Asks the library every case of the hub's conformance suite but those of a lone surrogate.

mod suite;

use std::collections::BTreeMap;
use std::path::Path;

use ltr8_uuid::{
    Constraint, Reason, Uuid, UuidParser, UuidParserError, Variant, parse, timestamp_field,
    unix_millis, unix_nanos, variant, version,
};
use serde_json::{Map, Value, json};
use suite::{Answer, Asked, Case};

/// What a read answers, in the suite's terms.
#[derive(Debug, PartialEq)]
enum Said {
    Accepted(Value, String),
    Reason(&'static str, usize),
    Constraint(&'static str),
}

/// How a case's options come out.
enum Made {
    Parser(UuidParser),
    Refused,
    /// A version that a `u8` holds no value for, so that no program can ask it.
    Unspeakable,
}

/// The families of the suite and the cases of each, as the hub's README states them.
const FAMILIES: [(&str, usize); 17] = [
    ("beyond-ascii", 141),
    ("choice-rfc-contradictions", 12),
    ("choice-times", 12),
    ("choice-versions", 38),
    ("digit-case", 115),
    ("first-fault", 31),
    ("grammar", 452),
    ("lengths", 47),
    ("module-tables", 24),
    ("octets", 165),
    ("options", 114),
    ("rfc-examples", 16),
    ("sampled", 400),
    ("times", 91),
    ("variants", 75),
    ("versions", 48),
    ("writes", 32),
];

#[test]
fn the_port_answers_every_case() {
    let suite = suite::read(&suite::directory("ltr8-uuid", "LTR8_HUB_UUID"));
    let mut failures = Vec::new();
    let mut skipped = 0;
    let mut unspeakable = 0;
    let mut octets = 0;
    let mut families: BTreeMap<&str, usize> = BTreeMap::new();
    let mut accepted = Vec::new();
    for case in &suite.cases {
        let family = case.id.split('.').next().expect("a family");
        *families.entry(family).or_default() += 1;
        if matches!(case.asked, Asked::LoneSurrogates) {
            skipped += 1;
            continue;
        }
        if matches!(case.asked, Asked::Octets(_)) {
            octets += 1;
        }
        match judge(case) {
            Ok(Asking::Asked) => {}
            Ok(Asking::Unspeakable) => unspeakable += 1,
            Err(what) => failures.push(format!("{}: {what}", case.id)),
        }
        if let (Answer::Accepted(value, _), Asked::Text(_) | Asked::Octets(_)) =
            (&case.answer, &case.asked)
        {
            accepted.push(value["octets"].as_str().expect("octets").to_owned());
        }
    }
    let ran = suite.cases.len() - skipped;
    println!(
        "{} files, {ran} cases run, {} passed, {skipped} skipped for lone_surrogates, {} faults; \
         {unspeakable} of those run list a version that a u8 cannot hold",
        suite.files,
        ran - failures.len(),
        suite.faults.len()
    );
    assert!(suite.faults.is_empty(), "{:#?}", suite.faults);
    assert!(
        failures.is_empty(),
        "{} failed: {failures:#?}",
        failures.len()
    );
    // The counts are of the commit that the suite is pinned to, so that none goes unasked unseen.
    assert_eq!(families, BTreeMap::from(FAMILIES));
    assert_eq!(
        (suite.files, suite.cases.len(), ran, skipped),
        (17, 1813, 1811, 2)
    );
    // The README's table of capabilities is held to the cases that mark each.
    let marked = BTreeMap::from([
        ("octets".to_owned(), octets),
        ("lone_surrogates".to_owned(), 2),
    ]);
    assert_eq!(suite.capabilities, marked);
    assert_eq!(
        octets, 165,
        "the cases of octets are run, and none is skipped"
    );
    assert_eq!(
        unspeakable, 3,
        "the cases of a version below 0 and one of 2^53 - 1"
    );
    order_is_by_octets(&accepted);
}

/// The order of UUIDs is by their octets as unsigned numbers, which is the order of their
/// lower-case text. No case states a pair, so the accepted values of the suite are put in order
/// and compared.
fn order_is_by_octets(octets: &[String]) {
    let mut by_type: Vec<Uuid> = octets.iter().map(|hex| uuid_of(hex)).collect();
    by_type.sort();
    let mut by_text: Vec<String> = octets.to_vec();
    by_text.sort();
    let sorted: Vec<String> = by_type.iter().map(|id| hex(id.as_bytes())).collect();
    assert_eq!(sorted, by_text);
    let texts: Vec<String> = by_type.iter().map(Uuid::to_string).collect();
    assert!(texts.windows(2).all(|pair| pair[0] <= pair[1]));
    for pair in by_type.windows(2) {
        assert_eq!(
            pair[0].cmp(&pair[1]),
            pair[0].as_bytes().cmp(pair[1].as_bytes())
        );
    }
}

/// A suite of another version of the case format is refused, and the message names the one found.
#[test]
fn a_suite_of_another_version_is_refused_by_name() {
    let readme = |line: &str| format!("# The suite\n\n{line}\n\n## The version\n");
    assert_eq!(
        suite::check_version(&readme(
            "The cases are written to version 2 of the case format."
        )),
        Ok(())
    );
    assert_eq!(
        suite::check_version(&readme(
            "The cases are written to version 3 of the case format."
        )),
        Err("the suite is of version 3 of the case format, and this reader reads 2".into())
    );
    assert_eq!(
        suite::check_version(&readme(
            "The cases are written to version 10 of the case format."
        )),
        Err("the suite is of version 10 of the case format, and this reader reads 2".into())
    );
    assert_eq!(
        suite::check_version("# The suite\n"),
        Err("the suite's README states no version of the case format".into())
    );
}

/// A suite that is not fetched fails the tests, and is never skipped.
#[test]
#[should_panic(expected = "run scripts/fetch-references.sh")]
fn a_suite_that_is_not_fetched_fails() {
    suite::cases_in(Path::new("/nonexistent/hub"));
}

/// An option the reader passed over would leave a case that passes for another reason.
#[test]
fn a_case_of_an_option_not_known_fails() {
    let judged = |options: Value| {
        judge(&Case {
            id: "a-case".into(),
            format: "uuid".into(),
            options: options.as_object().expect("an object").clone(),
            asked: Asked::Options,
            answer: Answer::Options,
        })
        .map(|_| ())
    };
    assert_eq!(judged(json!({ "versions": [16] })), Ok(()));
    let refusal = judged(json!({ "versions": [16], "allow_braces": true })).expect_err("a fault");
    assert!(refusal.contains("does not know"), "{refusal}");
    let refusal = judged(json!({ "variants": ["PRIVATE"] })).expect_err("a fault");
    assert!(refusal.contains("is no variant"), "{refusal}");
}

/// A wrong answer in a case, of each kind, is found by the reader. `ltr8cases.py plant` does the
/// same to a copy of the whole suite, which CI does not run.
#[test]
fn a_wrong_answer_fails() {
    let text = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
    let short = &text[..35];
    let id = uuid_of("f81d4fae7dec11d0a76500a0c91e6bf6");
    let case = |input: &str, answer: Answer, options: Value| Case {
        id: "a-case".into(),
        format: "uuid".into(),
        options: options.as_object().expect("an object").clone(),
        asked: Asked::Text(input.into()),
        answer,
    };
    let reason = |reason: &str, index| Answer::Reason(reason.into(), index);
    let constraint = |name: &str| Answer::Constraint(name.into());
    let none = || json!({});

    // The right answers, so that each wrong one below fails for what it plants.
    assert!(judge(&case(short, reason("LENGTH", 35), none())).is_ok());
    assert!(judge(&case(&format!("{text}0"), reason("LENGTH", 36), none())).is_ok());
    assert!(
        judge(&case(
            text,
            constraint("versions"),
            json!({ "versions": [2] })
        ))
        .is_ok()
    );
    assert!(
        judge(&case(
            text,
            constraint("variants"),
            json!({ "variants": ["RESERVED_FUTURE"] })
        ))
        .is_ok()
    );
    let stated = |change: &Change, written: &str| {
        let Value::Object(mut value) = facts_of(id) else {
            unreachable!()
        };
        change(&mut value);
        Answer::Accepted(Value::Object(value), Some(written.into()))
    };
    assert!(judge(&case(text, stated(&|_| {}, text), none())).is_ok());

    // The reason, the index, the constraint and the verdict, each wrong.
    let refusals = [
        (text, reason("LENGTH", 36), none()),
        (short, reason("DIGIT", 35), none()),
        (short, reason("LENGTH", 34), none()),
        (short, reason("LENGTH", 36), none()),
        (
            text,
            constraint("versions"),
            json!({ "variants": ["IETF"] }),
        ),
        (text, constraint("variants"), json!({ "versions": [1] })),
        (text, constraint("variants"), json!({ "versions": [2] })),
        (text, Answer::Options, none()),
    ];
    for (input, answer, options) in refusals {
        assert!(judge(&case(input, answer, options)).is_err(), "{input}");
    }

    // Each member of what an accepted case states, wrong in turn, and one missing, and one more.
    let changes: [&Change; 8] = [
        &|v| drop(v.insert("version".into(), json!(2))),
        &|v| drop(v.insert("variant".into(), json!("MICROSOFT_COMPATIBLE"))),
        &|v| drop(v.insert("timestamp".into(), json!("1"))),
        &|v| drop(v.insert("unix_millis".into(), json!(1))),
        &|v| drop(v.insert("instant".into(), json!("1"))),
        &|v| drop(v.insert("octets".into(), json!("00"))),
        &|v| drop(v.remove("version")),
        &|v| drop(v.insert("extra".into(), json!(1))),
    ];
    for change in changes {
        assert!(judge(&case(text, stated(change, text), none())).is_err());
    }
    assert!(judge(&case(text, stated(&|_| {}, &text.to_uppercase()), none())).is_err());
}

/// A change to the members a case states.
type Change = dyn Fn(&mut Map<String, Value>);

enum Asking {
    Asked,
    Unspeakable,
}

fn judge(case: &Case) -> Result<Asking, String> {
    if case.format != "uuid" {
        return Err(format!(
            "is of the format {}, which this reader does not know",
            case.format
        ));
    }
    if let Asked::Value(value) = &case.asked {
        return judge_write(case, value);
    }
    let made = make(&case.options)?;
    let parser = match (made, &case.answer) {
        (Made::Parser(_), Answer::Options) => return Err("the options are not refused".into()),
        (Made::Parser(parser), _) => parser,
        (Made::Refused, Answer::Options) => return Ok(Asking::Asked),
        (Made::Unspeakable, Answer::Options) => return Ok(Asking::Unspeakable),
        _ => return Err("the options are refused".into()),
    };
    let (octets, units): (Vec<u8>, Option<&str>) = match &case.asked {
        Asked::Text(text) => (text.as_bytes().to_vec(), Some(text)),
        Asked::Octets(octets) => (octets.clone(), None),
        _ => return Err("asks nothing".into()),
    };
    let expected = match &case.answer {
        Answer::Accepted(value, written) => Said::Accepted(
            value.clone(),
            written.clone().ok_or("states no written text")?,
        ),
        Answer::Reason(reason, index) => {
            Said::Reason(reason_named(reason)?, byte_index(units, &octets, *index)?)
        }
        Answer::Constraint(constraint) => Said::Constraint(constraint_named(constraint)?),
        Answer::Options | Answer::Written(_) => return Err("states no answer to a read".into()),
    };
    // A UUID inside a larger text is read from a slice of it, as if it were all there is.
    let mut larger = vec![b'9'];
    larger.extend(&octets);
    larger.push(b'9');
    let slice = &larger[1..=octets.len()];
    let mut said = vec![
        ("bytes", ask(&parser, &octets)),
        ("slice of bytes", ask(&parser, slice)),
    ];
    if let Some(text) = units {
        let larger = format!("9{text}9");
        said.push(("text", ask(&parser, text)));
        said.push(("slice of text", ask(&parser, &larger[1..=text.len()])));
    }
    if case.options.is_empty() {
        let plain = UuidParser::builder().build().map_err(|e| e.to_string())?;
        let free = parse(&octets);
        said.push(("parse", said_of(free)));
        said.push(("ANY", said_of(UuidParser::ANY.parse(&octets))));
        said.push(("a parser built with no option", ask(&plain, &octets)));
        if parser != UuidParser::ANY || plain != UuidParser::ANY {
            return Err("a parser of no option is not ANY".into());
        }
    }
    for (entry, said) in said {
        if said != expected {
            return Err(format!("{entry}: expected {expected:?}, answered {said:?}"));
        }
    }
    Ok(Asking::Asked)
}

/// The suite counts code points, and the library counts the bytes of a text's UTF-8, which are the
/// octets of a case that states some.
fn byte_index(text: Option<&str>, octets: &[u8], index: usize) -> Result<usize, String> {
    match text {
        Some(text) => {
            if index > text.chars().count() {
                return Err(format!(
                    "states the index {index}, past the end of its text"
                ));
            }
            Ok(text.chars().take(index).map(char::len_utf8).sum())
        }
        None if index > octets.len() => Err(format!(
            "states the index {index}, past the end of its octets"
        )),
        None => Ok(index),
    }
}

fn judge_write(case: &Case, value: &Value) -> Result<Asking, String> {
    let Answer::Written(written) = &case.answer else {
        return Err("is no write that this port has".into());
    };
    let octets = value["octets"].as_str().ok_or("no octets")?;
    let id = uuid_of(octets);
    let text = id.to_string();
    if text != *written {
        return Err(format!("expected {written}, wrote {text}"));
    }
    if hex(id.as_bytes()) != octets {
        return Err("the octets are not kept".into());
    }
    Ok(Asking::Asked)
}

fn make(options: &Map<String, Value>) -> Result<Made, String> {
    let mut builder = UuidParser::builder();
    for (name, value) in options {
        let list = || value.as_array().ok_or(format!("{name} is no list"));
        builder = match name.as_str() {
            "variants" => {
                let variants: Result<Vec<Variant>, String> = list()?
                    .iter()
                    .map(|item| variant_named(item.as_str().ok_or("is no variant")?))
                    .collect();
                builder.variants(&variants?)
            }
            "versions" => {
                let versions: Option<Vec<u8>> = list()?
                    .iter()
                    .map(|item| item.as_i64().ok_or(format!("{item} is no whole number")))
                    .map(|item| item.map(|n| u8::try_from(n).ok()))
                    .collect::<Result<_, _>>()?;
                match versions {
                    Some(versions) => builder.versions(&versions),
                    None => return Ok(Made::Unspeakable),
                }
            }
            _ => {
                return Err(format!(
                    "has the option {name}, which this reader does not know"
                ));
            }
        };
    }
    Ok(builder.build().map_or(Made::Refused, Made::Parser))
}

fn variant_named(name: &str) -> Result<Variant, String> {
    Ok(match name {
        "NCS_COMPATIBLE" => Variant::NcsCompatible,
        "IETF" => Variant::Ietf,
        "MICROSOFT_COMPATIBLE" => Variant::MicrosoftCompatible,
        "RESERVED_FUTURE" => Variant::ReservedFuture,
        other => return Err(format!("{other} is no variant")),
    })
}

fn ask<T: AsRef<[u8]> + ?Sized>(parser: &UuidParser, text: &T) -> Said {
    said_of(parser.parse(text))
}

fn said_of(answer: Result<Uuid, UuidParserError>) -> Said {
    match answer {
        Ok(id) => Said::Accepted(facts_of(id), id.to_string()),
        Err(UuidParserError::Syntax { reason, index, .. }) => Said::Reason(
            match reason {
                Reason::Digit => "DIGIT",
                Reason::Separator => "SEPARATOR",
                Reason::Length => "LENGTH",
                other => panic!("{other:?} is no reason of the suite"),
            },
            index,
        ),
        Err(UuidParserError::Constraint { constraint, .. }) => Said::Constraint(match constraint {
            Constraint::Variants => "variants",
            Constraint::Versions => "versions",
            other => panic!("{other:?} is no option of the suite"),
        }),
        Err(other) => panic!("{other:?} is no refusal of the suite"),
    }
}

fn reason_named(name: &str) -> Result<&'static str, String> {
    let known = ["DIGIT", "SEPARATOR", "LENGTH"];
    let found = known.into_iter().find(|known| *known == name);
    found.ok_or(format!(
        "has the reason {name}, which this reader does not know"
    ))
}

fn constraint_named(name: &str) -> Result<&'static str, String> {
    let known = ["variants", "versions"];
    let found = known.into_iter().find(|known| *known == name);
    found.ok_or(format!(
        "has the constraint {name}, which this reader does not know"
    ))
}

/// What a UUID answers, as the suite's `accepted` states it.
fn facts_of(id: Uuid) -> Value {
    let mut facts = Map::new();
    facts.insert("octets".into(), json!(hex(id.as_bytes())));
    facts.insert(
        "variant".into(),
        json!(match variant(id) {
            Variant::NcsCompatible => "NCS_COMPATIBLE",
            Variant::Ietf => "IETF",
            Variant::MicrosoftCompatible => "MICROSOFT_COMPATIBLE",
            Variant::ReservedFuture => "RESERVED_FUTURE",
        }),
    );
    if let Some(version) = version(id) {
        facts.insert("version".into(), json!(version));
    }
    if let Some(field) = timestamp_field(id) {
        facts.insert("timestamp".into(), json!(field.to_string()));
        facts.insert("unix_millis".into(), json!(unix_millis(id)));
        facts.insert(
            "instant".into(),
            json!(unix_nanos(id).map(|nanos| nanos.to_string())),
        );
    }
    Value::Object(facts)
}

fn hex(octets: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::new();
    for octet in octets {
        text.push(char::from(DIGITS[usize::from(octet >> 4)]));
        text.push(char::from(DIGITS[usize::from(octet & 15)]));
    }
    text
}

fn uuid_of(octets: &str) -> Uuid {
    let bytes: Vec<u8> = (0..octets.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&octets[at..at + 2], 16).expect("base16"))
        .collect();
    Uuid::from_slice(&bytes).expect("16 octets")
}
