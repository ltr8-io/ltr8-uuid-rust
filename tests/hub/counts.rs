//! The figures of a run of the hub's suite at its pin, as the reader counts them.
//!
//! No figure here holds an adapter that answers for the library itself, as an
//! entry that calls the value function in its own code and not the library's
//! read: that is the port's assessor's to read in `adapter.rs`.

use crate::reader::adapter::Counts;

/// What the adapter leaves out, by cause, first; then the cases judged, those each
/// declaration skips, and each question asked.
pub const COUNTS: Counts = Counts {
    run: 1972,
    left_out: &[
        (
            "declined: the value's own writer, which no option bounds, of a value case",
            32,
        ),
        (
            "held by no format: an option below 0, which no u8 holds, so that no program can give it",
            2,
        ),
        (
            "held by no format: versions outside the u8 it is, so that no program can give it",
            1,
        ),
    ],
    skipped: &[("lone_surrogates", 2)],
    asked: &[
        ("uuid: STANDARD", 1691),
        (
            "uuid: a run of the input in its words, the crate's own",
            21530,
        ),
        (
            "uuid: declined by to_string: the value's own writer, which no option bounds, of a value case",
            32,
        ),
        ("uuid: held by an altered read", 22488),
        ("uuid: held by an altered write", 13872),
        ("uuid: held by no altered read", 468),
        ("uuid: held by no altered write", 976),
        (
            "uuid: held by no format: an option below 0, which no u8 holds, so that no program can give it",
            2,
        ),
        (
            "uuid: held by no format: versions outside the u8 it is, so that no program can give it",
            1,
        ),
        (
            "uuid: is_valid(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: is_valid(a range of a str)", 3111),
        (
            "uuid: is_valid(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: is_valid(a range of octets)", 3435),
        ("uuid: is_valid(octets)", 3435),
        ("uuid: is_valid(str)", 3111),
        ("uuid: is_writable", 1557),
        ("uuid: is_writable again", 70),
        ("uuid: is_writable_parts", 1557),
        ("uuid: is_writable_parts again", 70),
        ("uuid: is_writable_str(a range of a str)", 3111),
        ("uuid: is_writable_str(a str)", 3111),
        ("uuid: make", 2042),
        ("uuid: nothing to alter", 204),
        ("uuid: nothing to alter of a write", 640),
        ("uuid: read again", 70),
        ("uuid: read back", 688),
        ("uuid: read(a range of a str in its own characters)", 3105),
        ("uuid: read(a range of a str)", 3111),
        ("uuid: read(a range of octets in its own characters)", 3429),
        ("uuid: read(a range of octets)", 3435),
        ("uuid: read(octets)", 3435),
        ("uuid: read(str)", 3111),
        (
            "uuid: read_str(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: read_str(a range of a str)", 3111),
        (
            "uuid: read_str(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: read_str(a range of octets)", 3435),
        ("uuid: read_str(octets)", 3435),
        ("uuid: read_str(str)", 3111),
        (
            "uuid: read_value(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: read_value(a range of a str)", 3111),
        (
            "uuid: read_value(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: read_value(a range of octets)", 3435),
        ("uuid: read_value(octets)", 3435),
        ("uuid: read_value(str)", 3111),
        ("uuid: rebuilt from its accessors", 2030),
        ("uuid: to_string(String with room)", 653),
        ("uuid: to_string(String)", 653),
        ("uuid: to_string(Vec<u8> with room)", 653),
        ("uuid: to_string(Vec<u8>)", 653),
        (
            "uuid: try_read(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: try_read(a range of a str)", 3111),
        (
            "uuid: try_read(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: try_read(a range of octets)", 3435),
        ("uuid: try_read(octets)", 3435),
        ("uuid: try_read(str)", 3111),
        (
            "uuid: try_read_str(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: try_read_str(a range of a str)", 3111),
        (
            "uuid: try_read_str(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: try_read_str(a range of octets)", 3435),
        ("uuid: try_read_str(octets)", 3435),
        ("uuid: try_read_str(str)", 3111),
        (
            "uuid: try_read_value(a range of a str in its own characters)",
            3105,
        ),
        ("uuid: try_read_value(a range of a str)", 3111),
        (
            "uuid: try_read_value(a range of octets in its own characters)",
            3429,
        ),
        ("uuid: try_read_value(a range of octets)", 3435),
        ("uuid: try_read_value(octets)", 3435),
        ("uuid: try_read_value(str)", 3111),
        ("uuid: write(String with room)", 1557),
        ("uuid: write(String with room) again", 70),
        ("uuid: write(String)", 1557),
        ("uuid: write(String) again", 70),
        ("uuid: write(Vec<u8> with room)", 1557),
        ("uuid: write(Vec<u8> with room) again", 70),
        ("uuid: write(Vec<u8>)", 1557),
        ("uuid: write(Vec<u8>) again", 70),
        ("uuid: write_parts(String with room)", 1557),
        ("uuid: write_parts(String with room) again", 70),
        ("uuid: write_parts(String)", 1557),
        ("uuid: write_parts(String) again", 70),
        ("uuid: write_parts(Vec<u8> with room)", 1557),
        ("uuid: write_parts(Vec<u8> with room) again", 70),
        ("uuid: write_parts(Vec<u8>)", 1557),
        ("uuid: write_parts(Vec<u8>) again", 70),
        ("uuid: write_str(a range of a str, String with room)", 3111),
        ("uuid: write_str(a range of a str, String)", 3111),
        ("uuid: write_str(a range of a str, Vec<u8> with room)", 3111),
        ("uuid: write_str(a range of a str, Vec<u8>)", 3111),
        ("uuid: write_str(a str, String with room)", 3111),
        ("uuid: write_str(a str, String)", 3111),
        ("uuid: write_str(a str, Vec<u8> with room)", 3111),
        ("uuid: write_str(a str, Vec<u8>)", 3111),
    ],
};
