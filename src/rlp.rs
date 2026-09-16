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
