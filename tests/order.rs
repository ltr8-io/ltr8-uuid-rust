//! The order of UUIDs over every value of the hub's suite. No case states a pair, so the values
//! the suite states, accepted or written, are put in order by the crate's `Ord` and by their
//! lower-case digits, and the two orders are held the same.

use std::path::PathBuf;

use ltr8_uuid::Uuid;
use serde_json::Value;

/// The directory of the suite's cases: `LTR8_HUB_UUID`'s checkout, or the one
/// `scripts/fetch-references.sh` fetches.
fn cases() -> PathBuf {
    let hub = std::env::var_os("LTR8_HUB_UUID").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".references/hubs/ltr8-uuid"),
        PathBuf::from,
    );
    hub.join("conformance/cases")
}

fn uuid_of(digits: &str) -> Uuid {
    let n = u128::from_str_radix(digits, 16).expect("32 hexadecimal digits");
    Uuid::from_u128(n)
}

/// The values of the suite, in the order of the crate's `Ord`, are in the order of their 16
/// octets as unsigned numbers and of their lower-case text.
#[test]
fn the_values_of_the_suite_are_in_the_order_of_their_octets() {
    let dir = cases();
    let mut digits: Vec<String> = Vec::new();
    let entries = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("the suite is not fetched at {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let file: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("a file"))
            .expect("a file of JSON");
        for case in file["cases"].as_array().expect("cases") {
            for key in ["accepted", "value"] {
                if let Some(octets) = case[key]["octets"].as_str() {
                    digits.push(octets.to_owned());
                }
            }
        }
    }
    assert!(digits.len() > 800, "{} values in the suite", digits.len());
    let mut by_type: Vec<Uuid> = digits.iter().map(|d| uuid_of(d)).collect();
    by_type.sort();
    let mut by_digits = digits.clone();
    by_digits.sort();
    let sorted: Vec<String> = by_type
        .iter()
        .map(|id| format!("{:032x}", id.as_u128()))
        .collect();
    assert_eq!(sorted, by_digits);
    for pair in by_type.windows(2) {
        assert_eq!(
            pair[0].cmp(&pair[1]),
            pair[0].as_bytes().cmp(pair[1].as_bytes())
        );
        assert!(pair[0].to_string() <= pair[1].to_string());
    }
}
