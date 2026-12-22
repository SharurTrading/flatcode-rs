//! Deterministic American Soundex encoder for ASCII names and tokens.
//!
//! ```rust
//! use app_components::phonetic_soundex::soundex;
//! let soundex_matches = app_components::phonetic_soundex::soundex_matches;
//!
//! assert_eq!(soundex("Robert"), Some(['R', '1', '6', '3']));
//! assert_eq!(soundex("Rupert"), Some(['R', '1', '6', '3']));
//! assert!(soundex_matches("Ashcraft", "Ashcroft"));
//! assert!(!soundex_matches("Robert", "Smith"));
//! assert_eq!(soundex("123!"), None);
//! ```

/// Encodes the ASCII alphabetic characters of `input` into a four-character
/// American Soundex code (`[char; 4]`).
///
/// Punctuation, whitespace, digits, and non-ASCII characters are ignored.
/// Returns `None` if no ASCII letter is present. Vowels (`A, E, I, O, U, Y`)
/// separate identical adjacent consonant codes; `H` and `W` do not.
#[must_use]
pub fn soundex(input: &str) -> Option<[char; 4]> {
    let mut letters = input
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|ch| ch.to_ascii_uppercase());
    let first = letters.next()?;
    let mut code = [first, '0', '0', '0'];
    let mut len: usize = 1;
    let mut last_digit = consonant_code(first);

    for ch in letters {
        if len >= 4 {
            break;
        }
        match ch {
            'A' | 'E' | 'I' | 'O' | 'U' | 'Y' => {
                last_digit = None;
            }
            'H' | 'W' => {}
            _ => {
                if let Some(digit) = consonant_code(ch)
                    && Some(digit) != last_digit
                {
                    code[len] = digit;
                    len = len.saturating_add(1);
                    last_digit = Some(digit);
                }
            }
        }
    }
    Some(code)
}

/// Returns `true` when both inputs produce valid, equal Soundex codes.
#[must_use]
pub fn soundex_matches(left: &str, right: &str) -> bool {
    matches!((soundex(left), soundex(right)), (Some(a), Some(b)) if a == b)
}

const fn consonant_code(ch: char) -> Option<char> {
    match ch {
        'B' | 'F' | 'P' | 'V' => Some('1'),
        'C' | 'G' | 'J' | 'K' | 'Q' | 'S' | 'X' | 'Z' => Some('2'),
        'D' | 'T' => Some('3'),
        'L' => Some('4'),
        'M' | 'N' => Some('5'),
        'R' => Some('6'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_classic_nara_soundex_reference_vectors() {
        assert_eq!(soundex("Robert"), Some(['R', '1', '6', '3']));
        assert_eq!(soundex("Rupert"), Some(['R', '1', '6', '3']));
        assert_eq!(soundex("Ashcraft"), Some(['A', '2', '6', '1']));
        assert_eq!(soundex("Ashcroft"), Some(['A', '2', '6', '1']));
        assert_eq!(soundex("Tymczak"), Some(['T', '5', '2', '2']));
        assert_eq!(soundex("Pfister"), Some(['P', '2', '3', '6']));
        assert_eq!(soundex("Honeyman"), Some(['H', '5', '5', '5']));
        assert_eq!(soundex("Jackson"), Some(['J', '2', '5', '0']));
        assert_eq!(soundex("Lee"), Some(['L', '0', '0', '0']));
        assert_eq!(soundex("Washington"), Some(['W', '2', '5', '2']));
        assert_eq!(soundex("Lukasiewicz"), Some(['L', '2', '2', '2']));
        assert_eq!(soundex("Lissajous"), Some(['L', '2', '2', '2']));
        assert_eq!(soundex("Euler"), Some(['E', '4', '6', '0']));
        assert_eq!(soundex("Ellery"), Some(['E', '4', '6', '0']));
        assert_eq!(soundex("Gauss"), Some(['G', '2', '0', '0']));
        assert_eq!(soundex("Ghosh"), Some(['G', '2', '0', '0']));
        assert_eq!(soundex("Knuth"), Some(['K', '5', '3', '0']));
        assert_eq!(soundex("Kant"), Some(['K', '5', '3', '0']));
    }

    #[test]
    fn handles_punctuation_case_folding_vowels_hw_and_empty_inputs() {
        assert!(soundex_matches("o'brien", "OBRIEN"));
        assert!(soundex_matches("Van-Deusen", "vandeusen"));
        assert!(!soundex_matches("Robert", "Smith"));
        assert!(!soundex_matches("", ""));
        assert_eq!(soundex(""), None);
        assert_eq!(soundex("  --- 42 "), None);
        assert_eq!(soundex("日本語"), None);
    }
}
