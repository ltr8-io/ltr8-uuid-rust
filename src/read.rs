use uuid::Uuid;

use crate::error::Reason;
use crate::format::Form;

/// The places of a form's text: `x` where a digit belongs, and elsewhere the one byte the place
/// takes. `x` is no hexadecimal digit, so no byte of a text is taken for it.
const HYPHENATED: &[u8; 36] = b"xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx";
const COMPACT: &[u8; 32] = b"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
const BRACED: &[u8; 38] = b"{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}";

/// Reads the text of a UUID in the form, and nothing else, answering a refusal as its reason and
/// index.
///
/// Each byte is judged from the first, and the first one out of place is the refusal, so a text is
/// refused for its length only when every byte it has up to the form's last is in place. Every
/// byte before a refusal's index is then ASCII. The platform's own read is not used: it takes
/// braces, `urn:uuid:` and the digits with no hyphens, whatever the form.
pub(crate) fn read(text: &[u8], form: Form) -> Result<Uuid, (Reason, usize)> {
    // Each form has a loop of its own over a layout of a known length, so the 36 characters are
    // read by the loop they would have alone. Each loop is given the form's length and one byte
    // more at most, so the cost of a read, a refusal's too, is not the size of the text.
    match form {
        Form::Hyphenated => read_places(&text[..text.len().min(37)], HYPHENATED),
        Form::Compact => read_places(&text[..text.len().min(33)], COMPACT),
        Form::Braced => read_places(&text[..text.len().min(39)], BRACED),
    }
}

#[inline(always)]
fn read_places<const N: usize>(text: &[u8], places: &[u8; N]) -> Result<Uuid, (Reason, usize)> {
    debug_assert!(
        text.len() <= N + 1,
        "a read is given more than its form and one byte"
    );
    let mut octets = [0u8; 16];
    let mut half = None;
    let mut next = 0;
    for (place, &wanted) in places.iter().enumerate() {
        let Some(&byte) = text.get(place) else {
            return Err((Reason::Length, place));
        };
        if wanted != b'x' {
            if byte != wanted {
                return Err((Reason::Separator, place));
            }
            continue;
        }
        let Some(digit) = digit(byte) else {
            return Err((Reason::Digit, place));
        };
        match half.take() {
            None => half = Some(digit),
            Some(high) => {
                octets[next] = (high << 4) | digit;
                next += 1;
            }
        }
    }
    if text.len() > N {
        return Err((Reason::Length, N));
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
