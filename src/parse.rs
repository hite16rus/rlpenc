//! Token parsing for the command line front end.
//!
//! Every comma separated token becomes one byte string. A token that starts
//! with `0x` is decoded as hex, anything else is taken as literal text.

use std::fmt;

/// Things that can go wrong while reading the token list.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The token was empty, usually from `a,,b` or a trailing comma.
    EmptyToken,
    /// Hex input needs an even number of digits.
    OddHexDigits(String),
    /// A hex digit outside `0-9a-fA-F`.
    BadHexDigit(char),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyToken => write!(f, "empty token"),
            ParseError::OddHexDigits(token) => {
                write!(f, "hex token {} has an odd digit count", token)
            }
            ParseError::BadHexDigit(ch) => write!(f, "not a hex digit: {:?}", ch),
        }
    }
}

/// Splits a comma separated list and decodes every token.
pub fn parse_input(raw: &str) -> Result<Vec<Vec<u8>>, ParseError> {
    let mut items = Vec::new();
    for token in raw.split(',') {
        items.push(parse_token(token)?);
    }
    Ok(items)
}

/// Decodes one token into raw bytes.
pub fn parse_token(token: &str) -> Result<Vec<u8>, ParseError> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(ParseError::EmptyToken);
    }
    match trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        Some(hex) => decode_hex(hex),
        None => Ok(trimmed.as_bytes().to_vec()),
    }
}

/// Decodes a hex body without the `0x` prefix.
fn decode_hex(hex: &str) -> Result<Vec<u8>, ParseError> {
    if hex.len() % 2 != 0 {
        return Err(ParseError::OddHexDigits(format!("0x{}", hex)));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks(2) {
        let high = hex_value(pair[0])?;
        let low = hex_value(pair[1])?;
        out.push(high * 16 + low);
    }
    Ok(out)
}

/// Maps one ASCII byte to its hex value.
fn hex_value(byte: u8) -> Result<u8, ParseError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(ParseError::BadHexDigit(other as char)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_token_decodes() {
        assert_eq!(parse_token("0x01").unwrap(), vec![1]);
        assert_eq!(parse_token("0xdead").unwrap(), vec![0xde, 0xad]);
    }

    #[test]
    fn text_token_keeps_utf8() {
        assert_eq!(parse_token("cat").unwrap(), b"cat".to_vec());
        assert_eq!(parse_token("hé").unwrap(), "hé".as_bytes().to_vec());
    }

    #[test]
    fn uppercase_prefix_and_digits() {
        assert_eq!(parse_token("0XFF").unwrap(), vec![0xff]);
    }

    #[test]
    fn empty_hex_means_empty_bytes() {
        assert_eq!(parse_token("0x").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn odd_hex_is_rejected() {
        let err = parse_token("0xabc").unwrap_err();
        assert_eq!(err, ParseError::OddHexDigits("0xabc".to_string()));
    }

    #[test]
    fn bad_digit_is_rejected() {
        assert_eq!(parse_token("0xzz"), Err(ParseError::BadHexDigit('z')));
    }

    #[test]
    fn empty_token_is_rejected() {
        assert_eq!(parse_token("  "), Err(ParseError::EmptyToken));
    }

    #[test]
    fn comma_list_splits() {
        let items = parse_input("0x01, cat ,0x02").unwrap();
        assert_eq!(items, vec![vec![1], b"cat".to_vec(), vec![2]]);
    }
}
