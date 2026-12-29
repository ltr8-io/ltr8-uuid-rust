//! A caller that binds a field's type to one read and one write of a configured format, as a
//! schema's serializer does: the facets of a type make one format, and each type the field may be
//! is bound to a read of the shape `(&str) -> Result<V, E>` and a write of the shape
//! `(&mut String, &V) -> Result<(), E>`, found by the type and by no name. A caller's own type is
//! bound through the read by a value function and the write by parts. It uses the public surface
//! alone.

use ltr8_uuid::{BuildError, Constraint, Uuid, UuidFormat, UuidParserError, Variant};

/// The facets a schema gives a UUID's type, as a serializer holds them.
#[derive(Clone)]
struct Facets {
    variants: Option<Vec<Variant>>,
    versions: Option<Vec<u8>>,
}

impl Facets {
    fn format(&self) -> Result<UuidFormat, BuildError> {
        let mut builder = UuidFormat::builder();
        if let Some(variants) = &self.variants {
            builder = builder.variants(variants);
        }
        if let Some(versions) = &self.versions {
            builder = builder.versions(versions);
        }
        builder.build()
    }
}

/// A caller's error, made at the call from the library's and the text the caller gave.
#[derive(Debug, PartialEq)]
struct FieldError {
    text: Option<String>,
    error: UuidParserError,
}

type Read<V> = Box<dyn Fn(&str) -> Result<V, FieldError>>;
type Write<V> = Box<dyn Fn(&mut String, &V) -> Result<(), FieldError>>;

/// A field's read and write of one type.
struct Binding<V> {
    read: Read<V>,
    write: Write<V>,
}

/// What a field's type is bound by: the one read and the one write of a format for that type.
trait Bound: Sized + 'static {
    fn bind(format: UuidFormat) -> Binding<Self>;
}

impl Bound for Uuid {
    fn bind(format: UuidFormat) -> Binding<Self> {
        Binding {
            read: Box::new(move |text| {
                format.read(text).map_err(|error| FieldError {
                    text: Some(text.to_owned()),
                    error,
                })
            }),
            write: Box::new(move |sink, id| {
                format
                    .write(sink, *id)
                    .map_err(|error| FieldError { text: None, error })
            }),
        }
    }
}

impl Bound for String {
    fn bind(format: UuidFormat) -> Binding<Self> {
        Binding {
            read: Box::new(move |text| {
                format
                    .read_str(text)
                    .map(str::to_owned)
                    .map_err(|error| FieldError {
                        text: Some(text.to_owned()),
                        error,
                    })
            }),
            write: Box::new(move |sink, text| {
                format.write_str(sink, text).map_err(|error| FieldError {
                    text: Some(text.clone()),
                    error,
                })
            }),
        }
    }
}

/// A caller's own type: a key of 128 bits, held as one number.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Key(u128);

impl Bound for Key {
    fn bind(format: UuidFormat) -> Binding<Self> {
        Binding {
            read: Box::new(move |text| {
                format
                    .read_value(text, |most, least| {
                        Key((u128::from(most) << 64) | u128::from(least))
                    })
                    .map_err(|error| FieldError {
                        text: Some(text.to_owned()),
                        error,
                    })
            }),
            write: Box::new(move |sink, key| {
                format
                    .write_parts(sink, (key.0 >> 64) as u64, key.0 as u64)
                    .map_err(|error| FieldError { text: None, error })
            }),
        }
    }
}

fn round_trip<V: Bound + PartialEq + core::fmt::Debug>(facets: &Facets, text: &str, value: &V) {
    let binding = V::bind(facets.format().unwrap());
    assert_eq!((binding.read)(text).as_ref(), Ok(value));
    let mut written = String::new();
    (binding.write)(&mut written, value).unwrap();
    assert_eq!((binding.read)(&written).as_ref(), Ok(value), "{written}");
}

#[test]
fn each_type_is_bound_to_one_read_and_one_write_of_a_format() {
    let none = Facets {
        variants: None,
        versions: None,
    };
    let random = Facets {
        variants: Some(vec![Variant::Ietf]),
        versions: Some(vec![4, 7]),
    };
    let text = "017F22E2-79B0-7CC3-98C4-DC0C0C07398F";
    let bits = 0x017f_22e2_79b0_7cc3_98c4_dc0c_0c07_398f;
    for facets in [&none, &random] {
        round_trip(facets, text, &Uuid::from_u128(bits));
        round_trip(facets, text, &String::from(text));
        round_trip(facets, text, &Key(bits));
    }
}

#[test]
fn a_bound_read_answers_the_callers_error_holding_its_text() {
    let binding = Key::bind(
        Facets {
            variants: None,
            versions: Some(vec![4]),
        }
        .format()
        .unwrap(),
    );
    let text = "017f22e2-79b0-7cc3-98c4-dc0c0c07398f";
    let refused = (binding.read)(text).unwrap_err();
    assert_eq!(refused.text.as_deref(), Some(text));
    assert!(matches!(
        refused.error,
        UuidParserError::Constraint {
            constraint: Constraint::Versions,
            variant: Variant::Ietf,
            version_bits: 7,
            ..
        }
    ));
    let mut sink = String::new();
    let refused = (binding.write)(&mut sink, &Key(0)).unwrap_err();
    assert_eq!(refused.text, None);
    assert!(sink.is_empty());
}
