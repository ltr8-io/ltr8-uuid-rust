//! Reads and writes the text of a UUID strictly, RFC 9562's, and answers its variant, its version
//! and the time a version 1, 6 or 7 carries. It makes no UUID.
//!
//! - [`Uuid`] is the `uuid` crate's, and the library defines no type beside it.
//! - [`UuidFormat`] reads one [`Form`] of the text and writes it, under options that admit some
//!   variants and versions alone: [`UuidFormat::STANDARD`] reads RFC 9562's 36 characters of every
//!   UUID, [`UuidFormat::COMPACT`] the 32 digits and [`UuidFormat::BRACED`] the 36 characters
//!   inside braces, and [`UuidFormat::builder`] makes another.
//! - [`variant`], [`version`], [`timestamp_field`], [`unix_millis`] and [`unix_nanos`] say what a
//!   UUID's bits mean.
//! - [`UuidParserError`] says why a text is refused, and where, or why a write is.
//!
//! ```
//! use ltr8_uuid::{UuidFormat, Variant, unix_millis, variant, version};
//!
//! let id = UuidFormat::STANDARD.read("017F22E2-79B0-7CC3-98C4-DC0C0C07398F")?;
//! assert_eq!(variant(id), Variant::Ietf);
//! assert_eq!(version(id), Some(7));
//! assert_eq!(unix_millis(id), Some(1_645_557_742_000));
//!
//! let mut text = String::new();
//! UuidFormat::STANDARD.write(&mut text, id)?;
//! assert_eq!(text, "017f22e2-79b0-7cc3-98c4-dc0c0c07398f");
//! # Ok::<(), ltr8_uuid::UuidParserError>(())
//! ```
//!
//! The library is `no_std`. Its writes append to a `String` or a `Vec<u8>`, which need `alloc`,
//! through the feature `alloc`, on by default. Without it, by `default-features = false`, the
//! library needs neither the standard library nor `alloc`, and has every read and every check.

#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod error;
mod format;
mod inspect;
mod read;
#[cfg(feature = "alloc")]
mod sink;

/// The `uuid` crate's UUID, which this library answers with.
pub use uuid::Uuid;

pub use error::{BuildError, Constraint, Reason, UuidParserError};
pub use format::{Form, UuidFormat, UuidFormatBuilder};
pub use inspect::{Variant, timestamp_field, unix_millis, unix_nanos, variant, version};
#[cfg(feature = "alloc")]
pub use sink::Sink;

/// Runs the examples of the README as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
