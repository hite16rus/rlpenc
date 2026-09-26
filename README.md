# rlpenc

I wrote this to understand RLP, the encoding Ethereum uses before it hashes
or stores anything. The spec is short, but the prefix rules only clicked for
me once I could feed bytes in and look at the hex that came out.

Source: https://github.com/hite16rus/rlpenc

## What it does

- Reads a comma separated token list from the command line.
- A token starting with `0x` is decoded as hex, anything else as literal text.
- Encodes the tokens as one RLP list and prints a single `0x...` line.
- `--single` joins the tokens first and encodes them as one byte string.

## Behaviour worth knowing

- A single byte below `0x80` encodes to itself, so `0x00` stays `0x00`.
- An empty byte string becomes `0x80`, an empty list becomes `0xc0`.
- Payloads of 56 bytes or more switch to the long form length prefix.
- Odd length hex like `0xabc` is rejected with exit code 2.
- An unknown flag or a missing argument also exits 2 after printing usage.
- There is no decoder yet, this crate only encodes.

## Usage

```console
$ cargo run --quiet -- 0x01,0x02,0x03
0xc3010203

$ cargo run --quiet -- cat,dog
0xc88363617483646f67

$ cargo run --quiet -- --single 0xde,0xad
0x82dead
```

## Tests

```console
cargo test
```

The encoder tests live next to the code in `src/rlp.rs`, and the parser and
CLI tests sit in their own modules.

## Caveats

- No decoding, no integer interpretation, every token is just bytes.
- Lists are flat, nesting would need another flag and is not implemented.
- Lengths are handled as `usize`, so no special casing above 32 bits.

Licensed under MIT, see LICENSE.
