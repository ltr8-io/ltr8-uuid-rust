use core::error::Error;
use core::fmt;

/// Why a text is refused as no UUID.
///
/// A minor version may add a reason; a caller that matches every reason keeps a default arm.
///
/// A reason and its index are the same in every port of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// A character other than a hexadecimal digit where a digit belongs, a hyphen among them.
    Digit,
    /// A character other than a hyphen at the 9th, 14th, 19th or 24th place.
    Separator,
    /// Every character up to the 36th is in place, and there are fewer than 36 or more.
    Length,
}

/// The option that a UUID breaks.
///
/// A minor version may add a constraint; a caller that matches every one keeps a default arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Constraint {
    /// The UUID's variant is not one of the parser's `variants`.
    Variants,
    /// The UUID is not of the IETF variant, or its version is not one of the parser's `versions`.
    Versions,
}

/// A text refused, or a UUID that a parser's options refuse.
///
/// A refusal holds nothing of the input, so it is safe to log: a reason, an index and a length, or
/// the option that refused a UUID, and no byte of the text and no UUID read from it. A caller who
/// shows its text quotes it itself.
///
/// Both variants are `#[non_exhaustive]`, so that a member can be added to either, and a program
/// cannot make one:
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Reason, UuidError};
/// let _ = UuidError::Syntax { reason: Reason::Length, index: 0, length: 0 };
/// ```
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Constraint, UuidError};
/// let _ = UuidError::Constraint { constraint: Constraint::Variants };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UuidError {
    /// The text is no UUID.
    #[non_exhaustive]
    Syntax {
        /// What is wrong.
        reason: Reason,
        /// Where, in bytes from the start of the text. Every byte before it is ASCII.
        index: usize,
        /// The text's length in code points, where the reason is [`Reason::Length`], and 0 for
        /// any other. A part of the text that is no UTF-8 counts one code point for each
        /// maximal subpart of it, as ltr8-unicode-units counts it.
        length: usize,
    },
    /// The text is a UUID that the parser's options refuse.
    #[non_exhaustive]
    Constraint {
        /// The option that refuses it.
        constraint: Constraint,
    },
}

impl fmt::Display for UuidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                reason,
                index,
                length,
            } => match reason {
                Reason::Digit => write!(f, "no hexadecimal digit at byte {index}"),
                Reason::Separator => write!(f, "no hyphen at byte {index}"),
                Reason::Length if *index < 36 => write!(
                    f,
                    "the text of {length} code points ends at byte {index}, and a UUID has 36"
                ),
                Reason::Length => write!(
                    f,
                    "the text of {length} code points goes past the 36 of a UUID, at byte {index}"
                ),
            },
            Self::Constraint { constraint, .. } => f.write_str(match constraint {
                Constraint::Variants => "the variant is not one of the parser's variants",
                Constraint::Versions => "the version is not one of the parser's versions",
            }),
        }
    }
}

impl Error for UuidError {}

impl UuidError {
    /// The refusal of the text, with its length where that is the reason. A read is given 37 bytes
    /// at most, and the length is of the whole text, which ltr8-unicode-units counts.
    pub(crate) fn counted(self, text: &[u8]) -> Self {
        match self {
            Self::Syntax {
                reason: Reason::Length,
                index,
                ..
            } => Self::Syntax {
                reason: Reason::Length,
                index,
                length: ltr8_unicode_units::code_point_length(text),
            },
            other => other,
        }
    }
}

/// Options that make no parser. Its message says why.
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
