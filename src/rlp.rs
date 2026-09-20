//! RLP encoding for byte strings and flat lists.
//!
//! The encoder only deals with bytes. Turning those bytes into integers or
//! structs is left to the caller.

/// Longest payload that still uses the short form length prefix.
const SHORT_LIMIT: usize = 56;

/// Builds the prefix that announces a payload of `len` bytes.
fn length_prefix(len: usize, short_offset: u8, long_offset: u8) -> Vec<u8> {
    if len < SHORT_LIMIT {
        return vec![short_offset + len as u8];
    }
    let be = len.to_be_bytes();
    let first = be
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(be.len() - 1);
    let body = &be[first..];
    let mut out = Vec::with_capacity(body.len() + 1);
    out.push(long_offset + body.len() as u8);
    out.extend_from_slice(body);
    out
}

/// Encodes one byte string.
pub fn encode_bytes(input: &[u8]) -> Vec<u8> {
    if input.len() == 1 && input[0] < 0x80 {
        return vec![input[0]];
    }
    let mut out = length_prefix(input.len(), 0x80, 0xb7);
    out.extend_from_slice(input);
    out
}

/// Encodes a list whose items are already encoded.
pub fn encode_list(items: &[Vec<u8>]) -> Vec<u8> {
    let payload_len: usize = items.iter().map(Vec::len).sum();
    let mut out = length_prefix(payload_len, 0xc0, 0xf7);
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

/// Formats bytes as lowercase hex with a `0x` prefix.
pub fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        let _ = write!(out, "{:02x}", byte);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_byte_rules() {
        assert_eq!(encode_bytes(&[0x00]), vec![0x00]);
        assert_eq!(encode_bytes(&[0x7f]), vec![0x7f]);
        assert_eq!(encode_bytes(&[0x80]), vec![0x81, 0x80]);
    }

    #[test]
    fn empty_string_is_0x80() {
        assert_eq!(encode_bytes(&[]), vec![0x80]);
        assert_eq!(to_hex(&encode_bytes(&[])), "0x80");
    }

    #[test]
    fn short_string_uses_short_prefix() {
        assert_eq!(to_hex(&encode_bytes(b"dog")), "0x83646f67");
    }

    #[test]
    fn long_string_switches_to_long_form() {
        let payload = vec![0x61u8; 56];
        let encoded = encode_bytes(&payload);
        assert_eq!(encoded[0], 0xb8);
        assert_eq!(encoded[1], 56);
        assert_eq!(encoded.len(), 58);
    }

    #[test]
    fn list_of_two_strings() {
        let items = vec![encode_bytes(b"cat"), encode_bytes(b"dog")];
        assert_eq!(to_hex(&encode_list(&items)), "0xc88363617483646f67");
    }

    #[test]
    fn empty_list_is_0xc0() {
        assert_eq!(to_hex(&encode_list(&[])), "0xc0");
    }
}
