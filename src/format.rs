use core::fmt;
use core::str;

use uuid::Uuid;

use crate::error::{BuildError, Constraint, Reason, UuidParserError};
use crate::inspect::{Variant, variant, version};
use crate::read::read;
#[cfg(feature = "alloc")]
use crate::sink::Sink;

/// Every variant, as a set.
const ALL_VARIANTS: u8 = 0b1111;

/// The four variants, in the order of RFC 9562's Table 1.
const VARIANTS: [Variant; 4] = [
    Variant::NcsCompatible,
    Variant::Ietf,
    Variant::MicrosoftCompatible,
    Variant::ReservedFuture,
];

/// Each set of variants as the list of them in Table 1's order, by the bits of [`Variant::bit`].
const LISTS: [&[Variant]; 16] = {
    use Variant::{Ietf as I, MicrosoftCompatible as M, NcsCompatible as N, ReservedFuture as R};
    [
        &[],
        &[N],
        &[I],
        &[N, I],
        &[M],
        &[N, M],
        &[I, M],
        &[N, I, M],
        &[R],
        &[N, R],
        &[I, R],
        &[N, I, R],
        &[M, R],
        &[N, M, R],
        &[I, M, R],
        &[N, I, M, R],
    ]
};

/// Which text of a UUID a format reads and writes.
///
/// A format reads its own form alone: a braced format refuses a text with no braces, and the
/// others a text with them. No form reads a `urn:uuid:` prefix. Every form reads a digit in either
/// case and writes it in lower case. The UUID is the same whichever form its text is in, and so is
/// its [`Display`](core::fmt::Display), which is the crate's.
///
/// A minor version may add a form; a caller that matches every form keeps a default arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Form {
    /// RFC 9562's text, 36 bytes: groups of 8, 4, 4, 4 and 12 hexadecimal digits, separated by
    /// single hyphens, as `f81d4fae-7dec-11d0-a765-00a0c91e6bf6`.
    #[default]
    Hyphenated,
    /// The same 32 digits with no hyphen, 32 bytes, as `f81d4fae7dec11d0a76500a0c91e6bf6`.
    Compact,
    /// The 36 bytes of [`Hyphenated`](Self::Hyphenated) inside `{` and `}`, 38 bytes, as
    /// `{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}`: the curly braced GUID string of Microsoft's
    /// MS-DTYP, section 2.3.4.3. The octets are RFC 9562's, the most significant first, as in the
    /// other forms.
    Braced,
}

impl Form {
    /// The length of the form's text, in bytes.
    pub(crate) const fn length(self) -> usize {
        match self {
            Self::Hyphenated => 36,
            Self::Compact => 32,
            Self::Braced => 38,
        }
    }
}

/// Reads the text of a UUID in one [`Form`], and writes a UUID in it, under one set of options:
/// one immutable value for both directions.
///
/// [`STANDARD`](Self::STANDARD) reads and writes RFC 9562's text of every UUID,
/// [`COMPACT`](Self::COMPACT) and [`BRACED`](Self::BRACED) the other two forms, and
/// [`builder`](Self::builder) makes a format of a form that admits some variants and versions
/// alone.
///
/// The text of [`Form::Hyphenated`], the form where none is given, is 36 bytes: groups of 8, 4, 4,
/// 4 and 12 hexadecimal digits in either case, separated by single hyphens. A format reads its own
/// form alone, and no form reads `urn:uuid:`. A write gives the one spelling of the form, in lower
/// case, under every option, and the format's read of it answers the same UUID.
///
/// An option that is not given admits every UUID. A list admits what it holds: it is a set, so one
/// that names a thing twice admits what it would named once, and an empty one admits nothing and
/// makes no format. Two formats are equal when their options in force are: the same set of
/// variants, all four being the same as none given, and the same set of versions or none, whatever
/// order or repetition their lists had. So two formats may answer every UUID alike and be unequal,
/// as `variants(&[Variant::Ietf])` is and the same with every version listed. A `versions` that is
/// not given is not one that lists every version, since it also admits a UUID of a variant that has
/// none.
///
/// A format is `Copy`, `Send` and `Sync`, holds nothing of what it read, and has `const`
/// construction, so a `static` holds one. Two formats of different forms are unequal.
///
/// ```
/// use ltr8_uuid::{Form, UuidFormat, Variant};
///
/// static RANDOM: UuidFormat =
///     match UuidFormat::builder().variants(&[Variant::Ietf]).versions(&[4, 7]).build() {
///         Ok(format) => format,
///         Err(_) => panic!("options that make no format"),
///     };
///
/// let id = RANDOM.read("017F22E2-79B0-7CC3-98C4-DC0C0C07398F")?;
/// let mut text = String::new();
/// RANDOM.write(&mut text, id)?;
/// assert_eq!(text, "017f22e2-79b0-7cc3-98c4-dc0c0c07398f");
/// assert!(!RANDOM.is_valid("00000000-0000-0000-0000-000000000000"));
///
/// let braced = UuidFormat::builder().form(Form::Braced).versions(&[7]).build()?;
/// let id = braced.read("{017F22E2-79B0-7CC3-98C4-DC0C0C07398F}")?;
/// text.clear();
/// UuidFormat::COMPACT.write(&mut text, id)?;
/// assert_eq!(text, "017f22e279b07cc398c4dc0c0c07398f");
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct UuidFormat {
    form: Form,
    /// The bits of [`Variant::bit`], all four where no list is given.
    variants: u8,
    /// The versions listed, as the bits 0 to 15, or `None` where no list is given.
    versions: Option<u16>,
    /// The versions listed, in ascending order, followed by zeros: what
    /// [`versions`](Self::versions) answers, made from `versions` alone so that equality is by it.
    listed: [u8; 16],
    /// How many of `listed` are listed.
    count: u8,
}

/// The options of a [`UuidFormat`], set one at a time. A list given twice replaces the first: the
/// last is the one that counts.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[must_use]
pub struct UuidFormatBuilder {
    form: Form,
    variants: Option<u8>,
    versions: Option<u16>,
    /// A version listed that no UUID has, which the format is refused for.
    out_of_range: bool,
}

/// Why a text is refused, before the error is made: a quiet read and a check make none.
#[derive(Clone, Copy)]
enum Fault {
    Syntax(Reason, usize, Form),
    Constraint(Constraint, Uuid),
}

impl Fault {
    const fn error(self) -> UuidParserError {
        match self {
            Self::Syntax(reason, index, form) => UuidParserError::Syntax {
                reason,
                index,
                form,
            },
            Self::Constraint(constraint, uuid) => constraint_error(constraint, uuid),
        }
    }
}

/// The refusal of a UUID for an option, with what the option judged of it.
const fn constraint_error(constraint: Constraint, uuid: Uuid) -> UuidParserError {
    UuidParserError::Constraint {
        constraint,
        variant: variant(uuid),
        version_bits: uuid.as_bytes()[6] >> 4,
    }
}

impl UuidFormat {
    /// The format of no option, which reads and writes RFC 9562's text, [`Form::Hyphenated`], of
    /// every UUID.
    pub const STANDARD: Self = Self::of(Form::Hyphenated);

    /// The format of the 32 digits, [`Form::Compact`], and no other option.
    pub const COMPACT: Self = Self::of(Form::Compact);

    /// The format of the braced text, [`Form::Braced`], and no other option.
    pub const BRACED: Self = Self::of(Form::Braced);

    /// The format of the form that admits every UUID.
    const fn of(form: Form) -> Self {
        Self {
            form,
            variants: ALL_VARIANTS,
            versions: None,
            listed: [0; 16],
            count: 0,
        }
    }

    /// Begins a format whose options are set one at a time, none given, of
    /// [`Form::Hyphenated`] unless [`form`](UuidFormatBuilder::form) says otherwise.
    pub const fn builder() -> UuidFormatBuilder {
        UuidFormatBuilder {
            form: Form::Hyphenated,
            variants: None,
            versions: None,
            out_of_range: false,
        }
    }

    /// The text the format reads and writes: [`Form::Hyphenated`] where none was given.
    #[must_use]
    pub const fn form(&self) -> Form {
        self.form
    }

    /// The variants the format admits, in the order of RFC 9562's Table 1, or `None` where it
    /// admits every variant, as it does where `variants` is not given.
    #[must_use]
    pub const fn variants(&self) -> Option<&'static [Variant]> {
        if self.variants == ALL_VARIANTS {
            None
        } else {
            Some(LISTS[self.variants as usize])
        }
    }

    /// The versions the format admits, in ascending order, or `None` where `versions` is not
    /// given. A list of every version is not `None`: it refuses a UUID of a variant that has none.
    #[must_use]
    pub const fn versions(&self) -> Option<&[u8]> {
        match self.versions {
            Some(_) => Some(self.listed.split_at(self.count as usize).0),
            None => None,
        }
    }

    /// Reads the text of a UUID in the format's form.
    ///
    /// A text is anything that gives its bytes: a `str`, or octets that may be no UTF-8, each
    /// judged alone. A UUID within a larger text is read from a slice of it, and nothing is copied;
    /// an index counts bytes from the slice's start. No byte is read past the form's length and one
    /// more, 37 bytes of [`Form::Hyphenated`], 33 of [`Form::Compact`] and 39 of [`Form::Braced`],
    /// so a read costs the same whatever the size of the text.
    ///
    /// # Errors
    ///
    /// A text that is no UUID of the form is refused with [`UuidParserError::Syntax`], at the
    /// first byte out of place, and for its length only where every byte up to the form's last is
    /// in place. A UUID that the options refuse is refused with [`UuidParserError::Constraint`],
    /// which names `variants` before `versions`.
    pub fn read<T: AsRef<[u8]> + ?Sized>(&self, text: &T) -> Result<Uuid, UuidParserError> {
        self.judge(text.as_ref()).map_err(Fault::error)
    }

    /// The UUID that [`read`](Self::read) answers, or `None` where it refuses. It makes no error.
    #[must_use]
    pub fn try_read<T: AsRef<[u8]> + ?Sized>(&self, text: &T) -> Option<Uuid> {
        self.judge(text.as_ref()).ok()
    }

    /// Reads the text and answers it as it was given, borrowed: a text that [`read`](Self::read)
    /// reads, judged by every option as `read` judges it, its case kept, and refused where `read`
    /// refuses it, with the same error.
    ///
    /// # Errors
    ///
    /// Those of [`read`](Self::read).
    pub fn read_str<'t, T: AsRef<[u8]> + ?Sized>(
        &self,
        text: &'t T,
    ) -> Result<&'t str, UuidParserError> {
        let text = text.as_ref();
        self.judge(text).map_err(Fault::error)?;
        Ok(judged_str(text))
    }

    /// The text that [`read_str`](Self::read_str) answers, or `None` where it refuses. It makes no
    /// error.
    #[must_use]
    pub fn try_read_str<'t, T: AsRef<[u8]> + ?Sized>(&self, text: &'t T) -> Option<&'t str> {
        let text = text.as_ref();
        self.judge(text).ok()?;
        Some(judged_str(text))
    }

    /// Reads the text and hands the caller's function the UUID's two halves, with no `Uuid` made:
    /// `most`, the first 8 octets, and `least`, the last 8, each as one unsigned number, the first
    /// octet the most significant. The function is called once, after the text and the options are
    /// judged, and never for a text refused.
    ///
    /// ```
    /// use ltr8_uuid::UuidFormat;
    ///
    /// let text = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
    /// let halves = UuidFormat::STANDARD.read_value(text, |most, least| (most, least))?;
    /// assert_eq!(halves, (0xf81d_4fae_7dec_11d0, 0xa765_00a0_c91e_6bf6));
    /// # Ok::<(), ltr8_uuid::UuidParserError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Those of [`read`](Self::read).
    pub fn read_value<V, T, F>(&self, text: &T, value: F) -> Result<V, UuidParserError>
    where
        T: AsRef<[u8]> + ?Sized,
        F: FnOnce(u64, u64) -> V,
    {
        let (most, least) = self
            .judge(text.as_ref())
            .map_err(Fault::error)?
            .as_u64_pair();
        Ok(value(most, least))
    }

    /// What [`read_value`](Self::read_value) answers, or `None` where it refuses. It makes no
    /// error, and calls the function only for a text it reads.
    pub fn try_read_value<V, T, F>(&self, text: &T, value: F) -> Option<V>
    where
        T: AsRef<[u8]> + ?Sized,
        F: FnOnce(u64, u64) -> V,
    {
        let (most, least) = self.judge(text.as_ref()).ok()?.as_u64_pair();
        Some(value(most, least))
    }

    /// Whether [`read`](Self::read) reads the text. It makes no UUID and no error, and allocates
    /// nothing.
    #[must_use]
    pub fn is_valid<T: AsRef<[u8]> + ?Sized>(&self, text: &T) -> bool {
        self.judge(text.as_ref()).is_ok()
    }

    /// Appends the UUID's text in the format's form, in lower case: the one spelling, under every
    /// option. The format's [`read`](Self::read) of what it appends answers the same UUID.
    ///
    /// It needs the feature `alloc`, which is on by default.
    ///
    /// # Errors
    ///
    /// The options refuse the UUID, as [`read`](Self::read) of its text would: a
    /// [`UuidParserError::Constraint`], `variants` judged first. Nothing is appended. Every 128
    /// bits have a text, so nothing else refuses a UUID.
    #[cfg(feature = "alloc")]
    pub fn write<S: Sink>(&self, sink: &mut S, uuid: Uuid) -> Result<(), UuidParserError> {
        if let Some(constraint) = self.refuses(uuid) {
            return Err(constraint_error(constraint, uuid));
        }
        // The 36 characters are written inline, as they would be by a write of them alone, and the
        // other forms out of line, so that the write of the 36 carries no more code than its own.
        if let Form::Hyphenated = self.form {
            sink.append(uuid.hyphenated().encode_lower(&mut [0u8; 36]));
        } else {
            append_other(sink, uuid, self.form);
        }
        Ok(())
    }

    /// Appends the text of the UUID of these halves, as [`write`](Self::write) appends it:
    /// `most`, the first 8 octets, and `least`, the last 8, as [`read_value`](Self::read_value)
    /// hands them. Every two halves make a UUID.
    ///
    /// It needs the feature `alloc`, which is on by default.
    ///
    /// # Errors
    ///
    /// Those of [`write`](Self::write).
    #[cfg(feature = "alloc")]
    pub fn write_parts<S: Sink>(
        &self,
        sink: &mut S,
        most: u64,
        least: u64,
    ) -> Result<(), UuidParserError> {
        self.write(sink, Uuid::from_u64_pair(most, least))
    }

    /// Appends the text as it is, its case kept, where [`read_str`](Self::read_str) reads it, so
    /// that a text read and written goes both ways unchanged under every option.
    ///
    /// It needs the feature `alloc`, which is on by default.
    ///
    /// # Errors
    ///
    /// Those of [`read`](Self::read) of the text, its index into the text given. Nothing is
    /// appended.
    #[cfg(feature = "alloc")]
    pub fn write_str<S: Sink>(&self, sink: &mut S, text: &str) -> Result<(), UuidParserError> {
        self.judge(text.as_bytes()).map_err(Fault::error)?;
        sink.append(text);
        Ok(())
    }

    /// Whether [`write`](Self::write) writes the UUID: where the options admit it. It spells
    /// nothing and allocates nothing.
    #[must_use]
    pub const fn is_writable(&self, uuid: Uuid) -> bool {
        self.refuses(uuid).is_none()
    }

    /// Whether [`write_parts`](Self::write_parts) writes the UUID of these halves. It spells
    /// nothing and allocates nothing.
    #[must_use]
    pub const fn is_writable_parts(&self, most: u64, least: u64) -> bool {
        self.is_writable(Uuid::from_u64_pair(most, least))
    }

    /// Whether [`write_str`](Self::write_str) writes the text, which is where
    /// [`is_valid`](Self::is_valid) is true.
    #[must_use]
    pub fn is_writable_str(&self, text: &str) -> bool {
        self.is_valid(text)
    }

    /// Judges the text and then the UUID by the options.
    fn judge(&self, text: &[u8]) -> Result<Uuid, Fault> {
        let uuid = read(text, self.form)
            .map_err(|(reason, index)| Fault::Syntax(reason, index, self.form))?;
        match self.refuses(uuid) {
            Some(constraint) => Err(Fault::Constraint(constraint, uuid)),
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

/// Appends the text of a form other than [`Form::Hyphenated`].
#[cfg(feature = "alloc")]
#[inline(never)]
fn append_other<S: Sink>(sink: &mut S, uuid: Uuid, form: Form) {
    match form {
        Form::Compact => sink.append(uuid.simple().encode_lower(&mut [0u8; 32])),
        Form::Braced => sink.append(uuid.braced().encode_lower(&mut [0u8; 38])),
        Form::Hyphenated => sink.append(uuid.hyphenated().encode_lower(&mut [0u8; 36])),
    }
}

/// A judged text as a `str`: it is ASCII bytes, which are UTF-8.
fn judged_str(text: &[u8]) -> &str {
    match str::from_utf8(text) {
        Ok(text) => text,
        Err(_) => unreachable!("a judged text is ASCII"),
    }
}

impl Default for UuidFormat {
    /// [`UuidFormat::STANDARD`].
    fn default() -> Self {
        Self::STANDARD
    }
}

/// A set of variants, shown as the list it was made from.
struct Variants(u8);

impl fmt::Debug for Variants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(
                VARIANTS
                    .iter()
                    .filter(|variant| self.0 & variant.bit() != 0),
            )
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

impl fmt::Debug for UuidFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UuidFormat")
            .field("form", &self.form)
            .field("variants", &Variants(self.variants))
            .field("versions", &self.versions.map(Versions))
            .finish()
    }
}

impl fmt::Debug for UuidFormatBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UuidFormatBuilder")
            .field("form", &self.form)
            .field("variants", &self.variants.map(Variants))
            .field("versions", &self.versions.map(Versions))
            .field("out_of_range", &self.out_of_range)
            .finish()
    }
}

impl UuidFormatBuilder {
    /// Reads and writes this form: [`Form::Hyphenated`], which is where it is not set,
    /// [`Form::Compact`] or [`Form::Braced`]. Given twice, the second counts.
    pub const fn form(mut self, form: Form) -> Self {
        self.form = form;
        self
    }

    /// Admits the UUIDs of the variants listed, and no others.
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
    /// A version is 0 to 15. One above that makes no format, and so does a list given while
    /// [`variants`](Self::variants) is given without `Ietf`, since nothing would be admitted.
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

    /// Makes the format.
    ///
    /// # Errors
    ///
    /// A list is empty, a version is above 15, or `versions` is given while `variants` is given
    /// without `Ietf`: each admits nothing, or what no UUID is.
    pub const fn build(self) -> Result<UuidFormat, BuildError> {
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
        let mut listed = [0u8; 16];
        let mut count = 0;
        if let Some(set) = self.versions {
            let mut version = 0;
            while version < 16 {
                if (set >> version) & 1 == 1 {
                    listed[count] = version;
                    count += 1;
                }
                version += 1;
            }
        }
        Ok(UuidFormat {
            form: self.form,
            variants,
            versions: self.versions,
            listed,
            count: count as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each set of variants is listed as the variants of its bits, in Table 1's order.
    #[test]
    fn each_list_of_variants_is_the_set_of_its_bits() {
        for (bits, list) in LISTS.iter().enumerate() {
            let wanted: [bool; 4] = VARIANTS.map(|variant| bits as u8 & variant.bit() != 0);
            let found: [bool; 4] = VARIANTS.map(|variant| list.contains(&variant));
            assert_eq!(found, wanted, "{bits:04b}");
            assert!(list.windows(2).all(|pair| pair[0].bit() < pair[1].bit()));
        }
    }
}
