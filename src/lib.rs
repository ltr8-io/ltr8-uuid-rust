//! Reads the text of a UUID strictly, RFC 9562's, and answers its variant, its version and the time
//! a version 1, 6 or 7 carries. It makes no UUID.
//!
//! - [`Uuid`] is the `uuid` crate's, and the library defines no type beside it.
//! - [`parse`] reads the one text form, and [`UuidParser`] reads it and admits some variants and
//!   versions alone.
//! - [`variant`], [`version`], [`timestamp_field`], [`unix_millis`] and [`unix_nanos`] say what a
//!   UUID's bits mean.
//! - [`UuidParserError`] says why a text is refused, and where.
//!
//! ```
//! use ltr8_uuid::{Variant, parse, unix_millis, variant, version};
//!
//! let id = parse("017f22e2-79b0-7cc3-98c4-dc0c0c07398f")?;
//! assert_eq!(variant(id), Variant::Ietf);
//! assert_eq!(version(id), Some(7));
//! assert_eq!(unix_millis(id), Some(1_645_557_742_000));
//! assert_eq!(id.to_string(), "017f22e2-79b0-7cc3-98c4-dc0c0c07398f");
//! # Ok::<(), ltr8_uuid::UuidParserError>(())
//! ```

#![no_std]

mod error;
mod inspect;
mod parser;
mod read;

/// The `uuid` crate's UUID, which this library answers with.
pub use uuid::Uuid;

pub use error::{BuildError, Constraint, Reason, UuidParserError};
pub use inspect::{Variant, timestamp_field, unix_millis, unix_nanos, variant, version};
pub use parser::{UuidParser, UuidParserBuilder};

/// Reads the text of a UUID: a parser of every UUID, [`UuidParser::ANY`], reads it.
///
/// # Errors
///
/// The text is no UUID, as [`UuidParser::parse`] says.
pub fn parse<T: AsRef<[u8]> + ?Sized>(text: &T) -> Result<Uuid, UuidParserError> {
    UuidParser::ANY.parse(text)
}

/// Runs the examples of the README as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
