use uuid::Uuid;

use crate::error::{Reason, UuidParserError};

/// The bytes of a UUID's text that a hyphen stands at.
const HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// Reads the text of a UUID, and nothing else.
///
/// Each byte is judged from the first, and the first one out of place is the refusal, so a text is
/// refused for its length only when every byte it has up to the 36th is in place. Every byte
/// before a refusal's index is then ASCII. The platform's own read is not used: it takes braces,
/// `urn:uuid:` and the digits with no hyphens.
pub(crate) fn read(text: &[u8]) -> Result<Uuid, UuidParserError> {
    // The read is given the first 37 bytes at most, so the cost of a read, a refusal's too, is not
    // the size of the text.
    debug_assert!(text.len() <= 37, "a read is given more than 37 bytes");
    let mut octets = [0u8; 16];
    let mut half = None;
    let mut next = 0;
    for place in 0..36 {
        let Some(&byte) = text.get(place) else {
            return Err(UuidParserError::syntax(Reason::Length, place));
        };
        if HYPHENS.contains(&place) {
            if byte != b'-' {
                return Err(UuidParserError::syntax(Reason::Separator, place));
            }
            continue;
        }
        let Some(digit) = digit(byte) else {
            return Err(UuidParserError::syntax(Reason::Digit, place));
        };
        match half.take() {
            None => half = Some(digit),
            Some(high) => {
                octets[next] = (high << 4) | digit;
                next += 1;
            }
        }
    }
    if text.len() > 36 {
        return Err(UuidParserError::syntax(Reason::Length, 36));
    }
    Ok(Uuid::from_bytes(octets))
}

const fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

impl UuidParserError {
    pub(crate) const fn syntax(reason: Reason, index: usize) -> Self {
        Self::Syntax { reason, index }
    }
}
