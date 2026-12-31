use core::error::Error;
use core::fmt;

use crate::format::Form;
use crate::inspect::Variant;

/// Why a text is refused as no UUID of the format's form.
///
/// A minor version may add a reason; a caller that matches every reason keeps a default arm.
///
/// A reason and its index are the same in every port of the project. Each place of a form's text
/// holds a digit or one character of the form's own, so a reason names a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// A character other than a hexadecimal digit where a digit belongs, a hyphen or a brace among
    /// them.
    Digit,
    /// A character other than the form's own in a place that holds no digit: other than a hyphen
    /// at the 9th, 14th, 19th or 24th place of [`Form::Hyphenated`]; other than `{` at the first
    /// place of [`Form::Braced`], a hyphen at its 10th, 15th, 20th or 25th, or `}` at its 38th.
    /// [`Form::Compact`] has no such place, and never gives it.
    ///
    Separator,
    /// Every character up to the form's last is in place, and there are fewer than the form's
    /// length, 36, 32 or 38, or more. The index is the end of a shorter text, and the form's length
    /// of a longer one.
    Length,
}

/// The option that a UUID breaks.
///
/// A minor version may add a constraint; a caller that matches every one keeps a default arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Constraint {
    /// The UUID's variant is not one of the format's `variants`.
    Variants,
    /// The UUID is not of the IETF variant, or its version is not one of the format's `versions`.
    Versions,
}

/// A text refused, or a UUID that a format's options refuse, of a read or of a write.
///
/// A refusal holds nothing of the text, so it is safe to log: a reason and an index; or the option
/// that refused a UUID, with the two things of the UUID that the options judge, its variant and
/// the four bits of its version field. Those are six of its 128 bits, and the error holds no other:
/// no byte of the text and not the UUID. A caller who shows its text quotes it itself, and one who
/// wants the UUID that a format refused reads the text with [`UuidFormat::STANDARD`].
///
/// [`UuidFormat::STANDARD`]: crate::UuidFormat::STANDARD
///
/// Both variants are `#[non_exhaustive]`, so that a member can be added to either, and a program
/// cannot make one:
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Form, Reason, UuidParserError};
/// let _ = UuidParserError::Syntax { reason: Reason::Length, index: 0, form: Form::Compact };
/// ```
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Constraint, UuidParserError, Variant};
/// let _ = UuidParserError::Constraint {
///     constraint: Constraint::Variants,
///     variant: Variant::Ietf,
///     version_bits: 4,
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UuidParserError {
    /// The text is no UUID of the format's form. A write of a text gives it too, and a write of a
    /// UUID never does.
    #[non_exhaustive]
    Syntax {
        /// What is wrong.
        reason: Reason,
        /// Where, in bytes from the start of the text given. Every byte before it is ASCII.
        index: usize,
        /// The form of the format that refused the text. The format takes no refusal of a
        /// caller's, so a caller who maps the error learns from it the form the text was judged
        /// by, and the message names the form's length and its hyphen or brace.
        form: Form,
    },
    /// The text is a UUID that the format's options refuse, or a write is of one.
    #[non_exhaustive]
    Constraint {
        /// The option that refuses it.
        constraint: Constraint,
        /// The UUID's variant, which `variants` judges.
        variant: Variant,
        /// The four bits of the UUID's version field, 0 to 15, as they stand whatever the variant:
        /// a version only in [`Variant::Ietf`], where `versions` judges them.
        version_bits: u8,
    },
}

impl fmt::Display for UuidParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                reason,
                index,
                form,
            } => {
                let length = form.length();
                match reason {
                    Reason::Digit => write!(f, "no hexadecimal digit at byte {index}"),
                    // The braces stand at the first and the last place of the braced text alone.
                    Reason::Separator if *form == Form::Braced && *index == 0 => {
                        f.write_str("no opening brace at byte 0")
                    }
                    Reason::Separator if *form == Form::Braced && *index == length - 1 => {
                        write!(f, "no closing brace at byte {index}")
                    }
                    Reason::Separator => write!(f, "no hyphen at byte {index}"),
                    Reason::Length if *index < length => {
                        write!(f, "the text ends at byte {index}, and a UUID has {length}")
                    }
                    Reason::Length => {
                        write!(f, "the text is longer than {length} bytes, at byte {index}")
                    }
                }
            }
            Self::Constraint { constraint, .. } => f.write_str(match constraint {
                Constraint::Variants => "the variant is not one of the format's variants",
                Constraint::Versions => "the version is not one of the format's versions",
            }),
        }
    }
}

impl Error for UuidParserError {}

/// Options that make no format. Its message says why.
///
/// Its field is private, so that a program cannot make one, and a reason can be added:
///
/// ```compile_fail,E0423
/// let _ = ltr8_uuid::BuildError("no reason");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BuildError(pub(crate) &'static str);

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl Error for BuildError {}
