//! What the suite cannot hold: the octets a host's own conversion may take, and the answers that
//! are the `uuid` crate's own, named here so that a version of the crate that changes one is found.

use std::collections::HashSet;

use ltr8_uuid::{Uuid, UuidFormat, UuidParserError};

/// The library's read of every UUID.
fn read(text: &str) -> Result<Uuid, UuidParserError> {
    UuidFormat::STANDARD.read(text)
}

const TEXT: &str = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
const OCTETS: [u8; 16] = [
    0xf8, 0x1d, 0x4f, 0xae, 0x7d, 0xec, 0x11, 0xd0, 0xa7, 0x65, 0x00, 0xa0, 0xc9, 0x1e, 0x6b, 0xf6,
];

/// 15 octets and 17 are no UUID: the crate refuses both, and does not drop the 17th.
#[test]
fn octets_of_another_number_than_16_make_no_uuid() {
    assert_eq!(
        Uuid::from_slice(&OCTETS).map(|id| *id.as_bytes()),
        Ok(OCTETS)
    );
    for count in 0..=40 {
        let octets = vec![0xAB; count];
        assert_eq!(
            Uuid::from_slice(&octets).is_ok(),
            count == 16,
            "{count} octets"
        );
    }
    let mut seventeen = OCTETS.to_vec();
    seventeen.push(0);
    assert!(Uuid::from_slice(&seventeen).is_err());
    assert!(Uuid::from_slice(&OCTETS[..15]).is_err());
}

/// The text is the crate's `Display`, and is lower case with hyphens, whatever the case it was
/// read in.
#[test]
fn the_text_is_lower_case_with_hyphens() {
    let id = read(&TEXT.to_uppercase()).expect("a UUID");
    assert_eq!(id.to_string(), TEXT);
    assert_eq!(format!("{id}"), TEXT);
    assert_eq!(Uuid::from_bytes(OCTETS).to_string(), TEXT);
    assert_eq!(
        Uuid::nil().to_string(),
        "00000000-0000-0000-0000-000000000000"
    );
    assert_eq!(
        Uuid::max().to_string(),
        "ffffffff-ffff-ffff-ffff-ffffffffffff"
    );
}

/// The octets are the 32 digits in order, the first the most significant.
#[test]
fn the_octets_are_the_digits_in_order() {
    let id = read(TEXT).expect("a UUID");
    assert_eq!(id.as_bytes(), &OCTETS);
    assert_eq!(id, Uuid::from_bytes(OCTETS));
    assert_eq!(id.as_u128(), 0xf81d_4fae_7dec_11d0_a765_00a0_c91e_6bf6);
}

/// A UUID is ordered by its octets as unsigned numbers, the first the most significant, which is
/// the order of its lower-case text. A first octet of `0x80` or more is above one below it, and a
/// ninth octet likewise, as signed halves would not have it.
#[test]
fn the_order_is_by_the_octets_as_unsigned_numbers() {
    let texts = [
        "00000000-0000-0000-0000-000000000000",
        "00000000-0000-0000-7fff-ffffffffffff",
        "00000000-0000-0000-8000-000000000000",
        "00000000-0000-0000-ffff-ffffffffffff",
        "7fffffff-ffff-ffff-ffff-ffffffffffff",
        "80000000-0000-0000-0000-000000000000",
        "ffffffff-ffff-ffff-ffff-fffffffffffe",
        "ffffffff-ffff-ffff-ffff-ffffffffffff",
    ];
    let ids: Vec<Uuid> = texts
        .iter()
        .map(|text| read(text).expect("a UUID"))
        .collect();
    for (at, a) in ids.iter().enumerate() {
        for (other, b) in ids.iter().enumerate() {
            assert_eq!(a.cmp(b), at.cmp(&other), "{a} against {b}");
        }
    }
    assert!(
        ids.windows(2)
            .all(|pair| pair[0].to_string() < pair[1].to_string())
    );
}

/// Two UUIDs are equal when their octets are, whatever case they were read in, and then hash alike.
#[test]
fn equality_and_the_hash_are_of_the_octets() {
    let lower = read(TEXT).expect("a UUID");
    let upper = read(&TEXT.to_uppercase()).expect("a UUID");
    let other = read("f81d4fae-7dec-11d0-a765-00a0c91e6bf7").expect("a UUID");
    assert_eq!(lower, upper);
    assert_ne!(lower, other);
    let set: HashSet<Uuid> = [lower, upper, other].into_iter().collect();
    assert_eq!(set.len(), 2);
}

/// The crate's own reads take what RFC 9562 refuses, which is why the library reads for itself.
/// Its `serde` feature reads by `parse_str` and is not enabled, so no test reads it.
#[test]
fn the_crates_own_read_takes_what_this_one_refuses() {
    for text in [
        "{f81d4fae-7dec-11d0-a765-00a0c91e6bf6}",
        "urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6",
        "f81d4fae7dec11d0a76500a0c91e6bf6",
    ] {
        assert!(Uuid::parse_str(text).is_ok(), "{text}");
        assert!(text.parse::<Uuid>().is_ok(), "{text}");
        assert!(Uuid::try_from(text).is_ok(), "{text}");
        assert!(read(text).is_err(), "{text}");
    }
}

/// The crate answers a version in every variant, and the library only in the one that has it, so
/// the library does not use the crate's.
#[test]
fn the_crates_own_version_answers_in_every_variant() {
    let microsoft = read("f81d4fae-7dec-41d0-c765-00a0c91e6bf6").expect("a UUID");
    assert_eq!(microsoft.get_version_num(), 4);
    assert_eq!(ltr8_uuid::version(microsoft), None);
    assert_eq!(Uuid::max().get_version_num(), 15);
    assert_eq!(ltr8_uuid::version(Uuid::max()), None);
}
