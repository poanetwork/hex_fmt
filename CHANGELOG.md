# Changelog

This file documents all notable changes to `hex_fmt`.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.1] - 2026-12-10

### Added
- Derived `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, and `Default` for
  `HexFmt` and `HexList`.
- Added `#![forbid(unsafe_code)]`, explicit MSRV (`rust-version = "1.56"`), and GitHub Actions CI
  with `contents: read` permissions (tests, doctests, clippy, rustfmt, `cargo doc`,
  `thumbv6m-none-eabi` true `no_std` check, `wasm32-unknown-unknown` 32-bit check, and MSRV
  `1.56.0` test job).
- Added six Kani formal verification harnesses (`cargo kani`, verified in CI) proving
  panic-freedom, ASCII bounds, and exact output for `hex_nibble`, `encode_16`, `encode_slice`,
  `encode_shortened`, and unbounded `usize` arithmetic in `fmt_hex`.
- Added unit and deterministic zero-dependency property tests for byte-for-byte equivalence against
  `0.3.0` (`HexFmt` and `HexList`). The suite also covers small precision (`0..=2`), unlimited
  default width, 16-byte SIMD lane independence, alignment, padding, shortening, 1-4 byte UTF-8
  fill characters, large slices, and `fmt::Write` error propagation.

### Changed
- Replaced per-byte `write!(f, "{:02x}", byte)` formatting with a `#![forbid(unsafe_code)]`
  branchless auto-vectorized 16-byte encoder backed by two fixed stack buffer tiers (`64` and
  `1024` bytes). Removing per-byte formatting dispatch speeds up 32-byte hashes by up to 25x and
  4 KiB slices by 44x to 101x across arm64 and x86-64.
- Updated `Cargo.toml` license expression from deprecated `MIT/Apache-2.0` to SPDX
  `MIT OR Apache-2.0`, and added `homepage = "https://poa.net"`.

### Fixed
- Removed `unused_parens` compiler warning on recent Rust toolchains.
- Fixed the `{:X}` example assertion in `README.md`.

### Safety and compatibility guarantees
- **Memory safety.** The crate enforces `#![forbid(unsafe_code)]`, uses zero runtime dependencies,
  supports `no_std`, and makes zero encoder heap allocations. Pass a borrowed slice to `HexList`
  for allocation-free list traversal.
- **Arithmetic and bounds invariants.** `2 * bytes.len()` cannot overflow `usize` on 32-bit or
  64-bit targets because Rust bounds slice lengths to `isize::MAX as usize`. Branchless nibble
  conversion produces valid ASCII (`<= 0x66`) for all `n < 16` with debug-asserted contracts on
  private helpers, and every shortening index and UTF-8 buffer slice stays in bounds by
  construction.
- **Backwards compatibility.** Tests check byte-for-byte equivalence against an in-tree `0.3.0`
  reference implementation across slice lengths, widths, precisions, alignments, ASCII and UTF-8
  fills, and `HexList` modes (including `{:#?}`).
- **Downstream validation.** Release testing patched 12 published crates.io dependents via
  `[patch.crates-io]` (**963/963 tests passed, 0 failures**): `static-regular-grammar 2.0.2`,
  `blsttc 8.0.2` (51), `libp2p-gossipsub 0.50.1` (lib check and A/B `MessageId`/`Message`),
  `websocket-sans-io 0.1.0` (21), `fedimint-threshold-crypto 0.2.1` (23), `threshold_crypto 0.4.0`
  (24), `casper-hashing 3.0.0` (40, with `casper-types 4.0.2`), `fedimint-hbbft 0.1.0` (3),
  `casper-types 7.0.0` (785), `sn_sdkg 3.1.4` (2), `abootimg-oxide 0.5.2` (11), and
  `hbbft 0.1.1` (3).

## [0.3.0] - 2018-12-27

### Added
- `no_std` support and Rust 2018 edition.
- Default unlimited width with alignment, padding, and shortening via width/precision specifiers.
