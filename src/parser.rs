use core::fmt;

use uuid::Uuid;

use crate::error::{BuildError, Constraint, UuidError};
use crate::inspect::{Variant, variant, version};
use crate::read::read;

/// Every variant, as a set.
const ALL_VARIANTS: u8 = 0b1111;

/// Reads a UUID's text, and refuses one whose variant or version the options leave out.
///
/// An option that is not given admits every UUID. A list admits what it holds: it is a set, so one
/// that names a thing twice admits what it would named once, and an empty one admits nothing and
/// makes no parser. Two parsers are equal when they admit the same UUIDs, whatever order or
/// repetition their lists had, and a `versions` that is not given is not one that lists every
/// version: it also admits a UUID of a variant that has none.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct UuidParser {
    /// The bits of [`Variant::bit`], all four where no list is given.
    variants: u8,
    /// The versions listed, as the bits 0 to 15, or `None` where no list is given.
    versions: Option<u16>,
}

/// A set of variants, shown as the list it was made from.
struct Variants(u8);

impl fmt::Debug for Variants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = [
            Variant::NcsCompatible,
            Variant::Ietf,
            Variant::MicrosoftCompatible,
            Variant::ReservedFuture,
        ];
        f.debug_list()
            .entries(all.iter().filter(|variant| self.0 & variant.bit() != 0))
            .finish()
    }
}

/// A set of versions, shown as the list it was made from.
struct Versions(u16);

impl fmt::Debug for Versions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries((0..16u8).filter(|version| (self.0 >> version) & 1 == 1))
            .finish()
    }
}

impl fmt::Debug for UuidParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UuidParser")
            .field("variants", &Variants(self.variants))
            .field("versions", &self.versions.map(Versions))
            .finish()
    }
}

impl UuidParser {
    /// The parser of every UUID, which is what [`parse`](crate::parse) reads with.
    pub const ANY: Self = Self {
        variants: ALL_VARIANTS,
        versions: None,
    };

    /// Begins a parser, with no option given.
    #[must_use]
    pub const fn builder() -> UuidParserBuilder {
        UuidParserBuilder {
            variants: None,
            versions: None,
            out_of_range: false,
        }
    }

    /// Reads the text of a UUID.
    ///
    /// The text is anything that gives its bytes: a `str`, or bytes that may be no UTF-8. An index
    /// counts bytes from the start of what is given, so a UUID within a larger text is read from a
    /// slice of it, and nothing is copied.
    ///
    /// The text is 36 bytes: groups of 8, 4, 4, 4 and 12 hexadecimal digits in either case,
    /// separated by single hyphens. No other form is read. A text that is no UUID is refused with
    /// [`UuidError::Syntax`], and a UUID that the options refuse with [`UuidError::Constraint`],
    /// which names `variants` before `versions`.
    ///
    /// # Errors
    ///
    /// The text is no UUID, or its UUID is one the options refuse.
    pub fn parse<T: AsRef<[u8]> + ?Sized>(&self, text: &T) -> Result<Uuid, UuidError> {
        // The text is judged by its first 37 bytes at most, so no more is given to the read.
        let text = text.as_ref();
        let uuid = read(&text[..text.len().min(37)]).map_err(|refusal| refusal.counted(text))?;
        match self.refuses(uuid) {
            Some(constraint) => Err(UuidError::Constraint { constraint }),
            None => Ok(uuid),
        }
    }

    /// The option that refuses the UUID, `variants` first.
    const fn refuses(&self, uuid: Uuid) -> Option<Constraint> {
        if self.variants & variant(uuid).bit() == 0 {
            return Some(Constraint::Variants);
        }
        let Some(listed) = self.versions else {
            return None;
        };
        match version(uuid) {
            Some(found) if (listed >> found) & 1 == 1 => None,
            _ => Some(Constraint::Versions),
        }
    }
}

/// Builds a [`UuidParser`].
///
/// A list given twice replaces the first: the last is the one that counts.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct UuidParserBuilder {
    variants: Option<u8>,
    versions: Option<u16>,
    /// A version listed that no UUID has, which the parser is refused for.
    out_of_range: bool,
}

impl fmt::Debug for UuidParserBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UuidParserBuilder")
            .field("variants", &self.variants.map(Variants))
            .field("versions", &self.versions.map(Versions))
            .field("out_of_range", &self.out_of_range)
            .finish()
    }
}

impl UuidParserBuilder {
    /// Admits the UUIDs of the variants listed, and no others.
    #[must_use]
    pub const fn variants(mut self, variants: &[Variant]) -> Self {
        let mut set = 0;
        let mut at = 0;
        while at < variants.len() {
            set |= variants[at].bit();
            at += 1;
        }
        self.variants = Some(set);
        self
    }

    /// Admits the UUIDs of the [`Variant::Ietf`] variant whose version is listed, and no others.
    ///
    /// A version is 0 to 15. One above that makes no parser, and so does a list given while
    /// [`variants`](Self::variants) is given without `Ietf`, since nothing would be admitted.
    #[must_use]
    pub const fn versions(mut self, versions: &[u8]) -> Self {
        let mut set = 0u16;
        self.out_of_range = false;
        let mut at = 0;
        while at < versions.len() {
            if versions[at] > 15 {
                self.out_of_range = true;
            } else {
                set |= 1 << versions[at];
            }
            at += 1;
        }
        self.versions = Some(set);
        self
    }

    /// Makes the parser.
    ///
    /// # Errors
    ///
    /// A list is empty, a version is above 15, or `versions` is given while `variants` is given
    /// without `Ietf`: each admits nothing, or what no UUID is.
    pub const fn build(self) -> Result<UuidParser, BuildError> {
        if matches!(self.variants, Some(0)) {
            return Err(BuildError("variants is empty, so it admits nothing"));
        }
        if matches!(self.versions, Some(0)) && !self.out_of_range {
            return Err(BuildError("versions is empty, so it admits nothing"));
        }
        if self.out_of_range {
            return Err(BuildError("a version is above 15, and no UUID has one"));
        }
        let variants = match self.variants {
            Some(set) => set,
            None => ALL_VARIANTS,
        };
        if self.versions.is_some() && variants & Variant::Ietf.bit() == 0 {
            return Err(BuildError(
                "versions is given and variants is without Ietf, the only variant with a version",
            ));
        }
        Ok(UuidParser {
            variants,
            versions: self.versions,
        })
    }
}
