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
/// A refusal holds nothing of the input, so it is safe to log: a reason and an index, or the
/// option that refused a UUID, and no byte of the text and no UUID read from it. A caller who shows
/// its text quotes it itself.
///
/// Both variants are `#[non_exhaustive]`, so that a member can be added to either, and a program
/// cannot make one:
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Reason, UuidParserError};
/// let _ = UuidParserError::Syntax { reason: Reason::Length, index: 0 };
/// ```
///
/// ```compile_fail,E0639
/// use ltr8_uuid::{Constraint, UuidParserError};
/// let _ = UuidParserError::Constraint { constraint: Constraint::Variants };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UuidParserError {
    /// The text is no UUID.
    #[non_exhaustive]
    Syntax {
        /// What is wrong.
        reason: Reason,
        /// Where, in bytes from the start of the text. Every byte before it is ASCII.
        index: usize,
    },
    /// The text is a UUID that the parser's options refuse.
    #[non_exhaustive]
    Constraint {
        /// The option that refuses it.
        constraint: Constraint,
    },
}

impl fmt::Display for UuidParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { reason, index } => match reason {
                Reason::Digit => write!(f, "no hexadecimal digit at byte {index}"),
                Reason::Separator => write!(f, "no hyphen at byte {index}"),
                Reason::Length if *index < 36 => {
                    write!(f, "the text ends at byte {index}, and a UUID has 36")
                }
                Reason::Length => write!(f, "the text is longer than 36 bytes, at byte {index}"),
            },
            Self::Constraint { constraint, .. } => f.write_str(match constraint {
                Constraint::Variants => "the variant is not one of the parser's variants",
                Constraint::Versions => "the version is not one of the parser's versions",
            }),
        }
    }
}

impl Error for UuidParserError {}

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
