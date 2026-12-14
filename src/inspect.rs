use uuid::Uuid;

/// What a UUID's variant bits say, by RFC 9562 section 4.1, Table 1.
///
/// This is the library's own type, and not the `uuid` crate's `Variant`, whose names are RFC
/// 4122's. The four are all there can be, so a `match` on one needs no arm for more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    /// The first digit of the fourth group is `0` to `7`: the Nil UUID is of it.
    NcsCompatible,
    /// `8` to `b`: the variant that RFC 9562 defines.
    Ietf,
    /// `c` or `d`.
    MicrosoftCompatible,
    /// `e` or `f`: the Max UUID is of it.
    ReservedFuture,
}

impl Variant {
    /// The variant's bit in a parser's set of variants.
    pub(crate) const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// The variant of a UUID, by the first three bits of its ninth octet.
///
/// `0xx` is [`Variant::NcsCompatible`]: the range of `1-7` that Table 1 gives it includes the Nil
/// UUID, whose bits are `000`.
#[must_use]
pub const fn variant(id: Uuid) -> Variant {
    match id.as_bytes()[8] >> 5 {
        0..=3 => Variant::NcsCompatible,
        4 | 5 => Variant::Ietf,
        6 => Variant::MicrosoftCompatible,
        _ => Variant::ReservedFuture,
    }
}

/// The version of a UUID, 0 to 15 as the field holds it, where the variant is
/// [`Variant::Ietf`], and `None` for any other.
///
/// A version says how a UUID was made only within that variant. The `uuid` crate's own
/// `get_version_num` answers in every variant, so it is not used.
#[must_use]
pub const fn version(id: Uuid) -> Option<u8> {
    match variant(id) {
        Variant::Ietf => Some(id.as_bytes()[6] >> 4),
        _ => None,
    }
}

/// The whole of a field of the octets, from the one at `from` for `count` octets, the first the
/// most significant.
const fn field(id: Uuid, from: usize, count: usize) -> u64 {
    let octets = id.as_bytes();
    let mut value = 0u64;
    let mut at = from;
    while at < from + count {
        value = (value << 8) | octets[at] as u64;
        at += 1;
    }
    value
}

/// The 12 bits after the version, in the seventh and eighth octets.
const fn twelve_bits(id: Uuid) -> u64 {
    field(id, 6, 2) & 0x0FFF
}

/// The timestamp field as RFC 9562 lays it out, for versions 1, 6 and 7 of the IETF variant, and
/// `None` for any other UUID.
///
/// - Version 1 counts intervals of 100 nanoseconds from 1582-10-15T00:00:00Z. Its fields are in the
///   order `time_low`, `time_mid`, `time_hi`, and the timestamp has `time_hi` as its highest 12
///   bits, as the test vector of Appendix A.1 has it, though section 5.1 calls `time_hi` the
///   least significant.
/// - Version 6 counts the same, with the highest 32 bits first: `time_high`, `time_mid`,
///   `time_low`.
/// - Version 7 counts milliseconds from 1970-01-01T00:00:00Z in its first 48 bits.
#[must_use]
pub const fn timestamp_field(id: Uuid) -> Option<u64> {
    match version(id) {
        Some(1) => Some(field(id, 0, 4) | (field(id, 4, 2) << 32) | (twelve_bits(id) << 48)),
        Some(6) => Some((field(id, 0, 4) << 28) | (field(id, 4, 2) << 12) | twelve_bits(id)),
        Some(7) => Some(field(id, 0, 6)),
        _ => None,
    }
}

/// The 100-nanosecond intervals between 1582-10-15T00:00:00Z and 1970-01-01T00:00:00Z.
const GREGORIAN_TO_UNIX: i64 = 122_192_928_000_000_000;

/// The time of a version 1, 6 or 7 UUID in whole milliseconds from 1970-01-01T00:00:00Z, and
/// `None` for any other UUID.
///
/// A time before 1970 is negative. Versions 1 and 6 count in units of 100 nanoseconds, so their
/// milliseconds are rounded toward the past: a time and its milliseconds fall in the same
/// millisecond. The RFC does not speak of milliseconds for them, and this is the library's choice.
/// Version 7 is read to the millisecond, whatever the bits after its version hold.
#[must_use]
pub const fn unix_millis(id: Uuid) -> Option<i64> {
    let Some(timestamp) = timestamp_field(id) else {
        return None;
    };
    // A version 1 or 6 timestamp has 60 bits, and a version 7 one 48, so neither wraps an i64.
    let timestamp = timestamp as i64;
    Some(match version(id) {
        Some(7) => timestamp,
        _ => (timestamp - GREGORIAN_TO_UNIX).div_euclid(10_000),
    })
}

/// The time of a version 1, 6 or 7 UUID exactly, in nanoseconds from 1970-01-01T00:00:00Z, and
/// `None` for any other UUID.
///
/// A time before 1970 is negative. An `i128` holds every one: a version 7 goes past an `i64`.
#[must_use]
pub const fn unix_nanos(id: Uuid) -> Option<i128> {
    let Some(timestamp) = timestamp_field(id) else {
        return None;
    };
    Some(match version(id) {
        Some(7) => timestamp as i128 * 1_000_000,
        _ => (timestamp as i128 - GREGORIAN_TO_UNIX as i128) * 100,
    })
}
