# Formatting and shortening byte slices as hexadecimal strings

[![crates.io](https://img.shields.io/crates/v/hex_fmt.svg)](https://crates.io/crates/hex_fmt)
[![Documentation](https://docs.rs/hex_fmt/badge.svg)](https://docs.rs/hex_fmt)
[![CI](https://github.com/poanetwork/hex_fmt/actions/workflows/ci.yml/badge.svg)](https://github.com/poanetwork/hex_fmt/actions/workflows/ci.yml)

`hex_fmt` provides zero-dependency, `no_std`, `#![forbid(unsafe_code)]` wrappers for byte slices
and lists of byte slices that implement `Display`, `Debug`, `LowerHex`, and `UpperHex`. It respects
standard Rust alignment, width, fill, and precision specifiers. The hex encoder writes through
fixed-size stack buffers with no heap allocations of its own. Cloning the iterator inside `HexList`
or writing into a growable target like `String` may still allocate; pass a borrowed slice to
`HexList` for allocation-free traversal.

```rust
use hex_fmt::{HexFmt, HexList};

let bytes: &[u8] = &[0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f];

assert_eq!("0a1b2c3d4e5f", &format!("{}", HexFmt(bytes)));

// By default the full slice is printed. Change the width to apply padding or shortening.
assert_eq!("0a..5f", &format!("{:6}", HexFmt(bytes)));
assert_eq!("0a1b2c3d4e5f", &format!("{:12}", HexFmt(bytes)));
assert_eq!("  0a1b2c3d4e5f  ", &format!("{:16}", HexFmt(bytes)));

// The default alignment is centered. Use `<` or `>` to align left or right.
assert_eq!("0a1b..", &format!("{:<6}", HexFmt(bytes)));
assert_eq!("0a1b2c3d4e5f    ", &format!("{:<16}", HexFmt(bytes)));
assert_eq!("..4e5f", &format!("{:>6}", HexFmt(bytes)));
assert_eq!("    0a1b2c3d4e5f", &format!("{:>16}", HexFmt(bytes)));

// Use e.g. `4.8` to set the minimum width to 4 and the maximum to 8.
assert_eq!(" 12 ", &format!("{:4.8}", HexFmt([0x12])));
assert_eq!("123456", &format!("{:4.8}", HexFmt([0x12, 0x34, 0x56])));
assert_eq!("123..89a", &format!("{:4.8}", HexFmt([0x12, 0x34, 0x56, 0x78, 0x9a])));

// If you prefer uppercase, use `X`.
assert_eq!("0A1B2C3D4E5F", &format!("{:X}", HexFmt(bytes)));

// All of the above can be combined.
assert_eq!("0A1B2C..", &format!("{:<4.8X}", HexFmt(bytes)));

// With `HexList`, the parameters are applied to each entry.
let list = &[[0x0a; 3], [0x1b; 3], [0x2c; 3]];
assert_eq!("[0A.., 1B.., 2C..]", &format!("{:<4X}", HexList(list)));
```

## Safety and compatibility

- **Zero `unsafe`.** Enforced crate-wide with `#![forbid(unsafe_code)]`.
- **Formal verification.** Six Kani model-checking harnesses (`cargo kani`, run in CI) prove
  panic-freedom, ASCII output bounds, and exact hex encoding for `hex_nibble`, `encode_16`,
  `encode_slice`, `encode_shortened`, and the unbounded `usize` arithmetic in `fmt_hex`.
- **Zero dependencies and `no_std`.** The crate depends only on `core` and sets an explicit MSRV of
  Rust `1.56`. The hex encoder uses fixed-size stack buffers with no heap allocations; pass a
  borrowed slice to `HexList` to avoid iterator-clone allocations.
- **Byte-for-byte `0.3.x` compatibility.** CI checks output against a reference copy of `0.3.0`
  across slice lengths, widths, precisions, alignments, fill characters, and `HexList` modes.
  Release validation also tested published downstream crates (`libp2p-gossipsub`, `blsttc`,
  `fedimint-threshold-crypto`, `threshold_crypto`, `casper-hashing`, `static-regular-grammar`).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
