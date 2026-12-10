//! # Formatting and shortening byte slices as hexadecimal strings
//!
//! This crate provides wrappers for byte slices and lists of byte slices that implement the
//! standard formatting traits and print the bytes as a hexadecimal string. It respects the
//! alignment, width and precision parameters and applies padding and shortening.
//!
//! ```
//! # use hex_fmt::{HexFmt, HexList};
//! let bytes: &[u8] = &[0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f];
//!
//! assert_eq!("0a1b2c3d4e5f", &format!("{}", HexFmt(bytes)));
//!
//! // By default the full slice is printed. Change the width to apply padding or shortening.
//! assert_eq!("0a..5f", &format!("{:6}", HexFmt(bytes)));
//! assert_eq!("0a1b2c3d4e5f", &format!("{:12}", HexFmt(bytes)));
//! assert_eq!("  0a1b2c3d4e5f  ", &format!("{:16}", HexFmt(bytes)));
//!
//! // The default alignment is centered. Use `<` or `>` to align left or right.
//! assert_eq!("0a1b..", &format!("{:<6}", HexFmt(bytes)));
//! assert_eq!("0a1b2c3d4e5f    ", &format!("{:<16}", HexFmt(bytes)));
//! assert_eq!("..4e5f", &format!("{:>6}", HexFmt(bytes)));
//! assert_eq!("    0a1b2c3d4e5f", &format!("{:>16}", HexFmt(bytes)));
//!
//! // Use e.g. `4.8` to set the minimum width to 4 and the maximum to 8.
//! assert_eq!(" 12 ", &format!("{:4.8}", HexFmt([0x12])));
//! assert_eq!("123456", &format!("{:4.8}", HexFmt([0x12, 0x34, 0x56])));
//! assert_eq!("123..89a", &format!("{:4.8}", HexFmt([0x12, 0x34, 0x56, 0x78, 0x9a])));
//!
//! // If you prefer uppercase, use `X`.
//! assert_eq!("0A1B2C3D4E5F", &format!("{:X}", HexFmt(bytes)));
//!
//! // All of the above can be combined.
//! assert_eq!("0A1B2C..", &format!("{:<4.8X}", HexFmt(bytes)));
//!
//! // With `HexList`, the parameters are applied to each entry.
//! let list = &[[0x0a; 3], [0x1b; 3], [0x2c; 3]];
//! assert_eq!("[0A.., 1B.., 2C..]", &format!("{:<4X}", HexList(list)));
//! ```

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

use core::convert::TryInto;
use core::fmt::{Alignment, Debug, Display, Formatter, LowerHex, Result, UpperHex};

const ELLIPSIS: &str = "..";
/// Offset from `'0' + 10` (`58`) to `'a'` (`97`).
const LOWER_ALPHA: u8 = b'a' - b'0' - 10;
/// Offset from `'0' + 10` (`58`) to `'A'` (`65`).
const UPPER_ALPHA: u8 = b'A' - b'0' - 10;
const SMALL_BUF: usize = 64;
const LARGE_BUF: usize = 1024;

/// Wrapper for a byte array, whose `Debug`, `Display`, `LowerHex`, and `UpperHex`
/// implementations output optionally padded or shortened hexadecimal strings.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct HexFmt<T>(pub T);

impl<T: AsRef<[u8]>> Debug for HexFmt<T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerHex::fmt(self, f)
    }
}

impl<T: AsRef<[u8]>> Display for HexFmt<T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerHex::fmt(self, f)
    }
}

impl<T: AsRef<[u8]>> LowerHex for HexFmt<T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        fmt_hex::<LOWER_ALPHA>(self.0.as_ref(), f)
    }
}

impl<T: AsRef<[u8]>> UpperHex for HexFmt<T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        fmt_hex::<UPPER_ALPHA>(self.0.as_ref(), f)
    }
}

/// Wrapper for a list of byte arrays, whose `Debug`, `Display`, `LowerHex`, and `UpperHex`
/// implementations output optionally padded or shortened hexadecimal strings for each entry.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct HexList<T>(pub T);

impl<T> Debug for HexList<T>
where
    T: Clone + IntoIterator,
    T::Item: AsRef<[u8]>,
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerHex::fmt(self, f)
    }
}

impl<T> Display for HexList<T>
where
    T: Clone + IntoIterator,
    T::Item: AsRef<[u8]>,
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerHex::fmt(self, f)
    }
}

impl<T> LowerHex for HexList<T>
where
    T: Clone + IntoIterator,
    T::Item: AsRef<[u8]>,
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if f.alternate() {
            let entries = self.0.clone().into_iter().map(HexFmt);
            return f.debug_list().entries(entries).finish();
        }
        fmt_list::<T, LOWER_ALPHA>(self.0.clone(), f)
    }
}

impl<T> UpperHex for HexList<T>
where
    T: Clone + IntoIterator,
    T::Item: AsRef<[u8]>,
{
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        fmt_list::<T, UPPER_ALPHA>(self.0.clone(), f)
    }
}

#[inline]
fn fmt_list<T, const ALPHA: u8>(iter: T, f: &mut Formatter<'_>) -> Result
where
    T: IntoIterator,
    T::Item: AsRef<[u8]>,
{
    let mut it = iter.into_iter();
    f.write_str("[")?;
    if let Some(item) = it.next() {
        fmt_hex::<ALPHA>(item.as_ref(), f)?;
        for item in it {
            f.write_str(", ")?;
            fmt_hex::<ALPHA>(item.as_ref(), f)?;
        }
    }
    f.write_str("]")
}

#[inline(always)]
fn hex_nibble<const ALPHA: u8>(n: u8) -> u8 {
    debug_assert!(n < 16);
    let ge10 = (9u8.wrapping_sub(n)) >> 7;
    n + b'0' + ge10 * ALPHA
}

/// Fixed-size 16-byte branchless kernel; LLVM auto-vectorizes this to NEON/SSE2/AVX2.
#[inline(always)]
fn encode_16<const ALPHA: u8>(s: &[u8; 16], d: &mut [u8; 32]) {
    let mut hi = [0u8; 16];
    let mut lo = [0u8; 16];
    for i in 0..16 {
        let b = s[i];
        hi[i] = hex_nibble::<ALPHA>(b >> 4);
        lo[i] = hex_nibble::<ALPHA>(b & 0x0f);
    }
    for i in 0..16 {
        d[i * 2] = hi[i];
        d[i * 2 + 1] = lo[i];
    }
}

#[inline(always)]
fn encode_slice<const ALPHA: u8>(src: &[u8], dst: &mut [u8]) -> usize {
    debug_assert!(dst.len() >= 2 * src.len());
    let mut off = 0;
    let mut chunks = src.chunks_exact(16);
    for sc in chunks.by_ref() {
        if let (Ok(sa), Ok(da)) = (sc.try_into(), (&mut dst[off..off + 32]).try_into()) {
            encode_16::<ALPHA>(sa, da);
        } else {
            debug_assert!(false);
        }
        off += 32;
    }
    for &b in chunks.remainder() {
        dst[off] = hex_nibble::<ALPHA>(b >> 4);
        dst[off + 1] = hex_nibble::<ALPHA>(b & 0x0f);
        off += 2;
    }
    debug_assert_eq!(off, 2 * src.len());
    off
}

#[inline(always)]
fn write_ascii(f: &mut Formatter<'_>, buf: &[u8]) -> Result {
    if let Ok(s) = core::str::from_utf8(buf) {
        f.write_str(s)
    } else {
        unreachable!()
    }
}

#[inline]
fn write_hex_bytes<const ALPHA: u8>(f: &mut Formatter<'_>, bytes: &[u8]) -> Result {
    let len = bytes.len();
    if len == 0 {
        return Ok(());
    }
    if len <= SMALL_BUF / 2 {
        let mut buf = [0u8; SMALL_BUF];
        let n = encode_slice::<ALPHA>(bytes, &mut buf[..len * 2]);
        return write_ascii(f, &buf[..n]);
    }
    write_hex_bytes_large::<ALPHA>(f, bytes)
}

#[inline(never)]
fn write_hex_bytes_large<const ALPHA: u8>(f: &mut Formatter<'_>, bytes: &[u8]) -> Result {
    let mut buf = [0u8; LARGE_BUF];
    for chunk in bytes.chunks(LARGE_BUF / 2) {
        let n = encode_slice::<ALPHA>(chunk, &mut buf[..chunk.len() * 2]);
        write_ascii(f, &buf[..n])?;
    }
    Ok(())
}

#[inline]
fn write_fill(f: &mut Formatter<'_>, fill: char, mut count: usize) -> Result {
    if fill.is_ascii() {
        let buf = [fill as u8; SMALL_BUF];
        while count > 0 {
            let n = count.min(buf.len());
            write_ascii(f, &buf[..n])?;
            count -= n;
        }
        return Ok(());
    }
    let mut char_buf = [0u8; 4];
    let s = fill.encode_utf8(&mut char_buf);
    for _ in 0..count {
        f.write_str(s)?;
    }
    Ok(())
}

#[inline(always)]
fn encode_shortened<const ALPHA: u8>(
    bytes: &[u8],
    left: usize,
    right: usize,
    buf: &mut [u8; SMALL_BUF],
) -> usize {
    debug_assert!(left + right + 2 <= SMALL_BUF);
    let mut pos = encode_slice::<ALPHA>(&bytes[..(left / 2)], buf);
    if left & 1 == 1 {
        buf[pos] = hex_nibble::<ALPHA>(bytes[left / 2] >> 4);
        pos += 1;
    }
    buf[pos] = b'.';
    buf[pos + 1] = b'.';
    pos += 2;
    if right & 1 == 1 {
        buf[pos] = hex_nibble::<ALPHA>(bytes[bytes.len() - right / 2 - 1] & 0x0f);
        pos += 1;
    }
    pos += encode_slice::<ALPHA>(&bytes[(bytes.len() - right / 2)..], &mut buf[pos..]);
    debug_assert_eq!(pos, left + right + 2);
    pos
}

#[inline]
fn write_shortened<const ALPHA: u8>(
    f: &mut Formatter<'_>,
    bytes: &[u8],
    left: usize,
    right: usize,
) -> Result {
    let mut buf = [0u8; SMALL_BUF];
    let pos = encode_shortened::<ALPHA>(bytes, left, right, &mut buf);
    write_ascii(f, &buf[..pos])
}

#[inline(always)]
fn padding_counts(missing: usize, align: Alignment) -> (usize, usize) {
    match align {
        Alignment::Left => (0, missing),
        Alignment::Right => (missing, 0),
        Alignment::Center => (missing / 2, missing - missing / 2),
    }
}

#[inline(always)]
fn shortening_counts(max_width: usize, align: Alignment) -> (usize, usize) {
    let digits = max_width - ELLIPSIS.len();
    match align {
        Alignment::Left => (digits, 0),
        Alignment::Right => (0, digits),
        Alignment::Center => (digits - digits / 2, digits / 2),
    }
}

#[inline]
fn fmt_hex<const ALPHA: u8>(bytes: &[u8], f: &mut Formatter<'_>) -> Result {
    let (width, precision) = (f.width(), f.precision());
    if width.is_none() && precision.is_none() {
        return write_hex_bytes::<ALPHA>(f, bytes);
    }

    let min_width = width.unwrap_or(0);
    let max_width = precision.or(width).unwrap_or(usize::MAX);
    let align = f.align().unwrap_or(Alignment::Center);

    let full_len = 2 * bytes.len();
    if full_len <= max_width {
        let missing = min_width.saturating_sub(full_len);
        if missing == 0 {
            return write_hex_bytes::<ALPHA>(f, bytes);
        }
        let fill = f.fill();
        let (left, right) = padding_counts(missing, align);
        let total = full_len + missing;
        if fill.is_ascii() && total <= SMALL_BUF {
            let mut buf = [fill as u8; SMALL_BUF];
            encode_slice::<ALPHA>(bytes, &mut buf[left..left + full_len]);
            return write_ascii(f, &buf[..total]);
        }
        write_fill(f, fill, left)?;
        write_hex_bytes::<ALPHA>(f, bytes)?;
        return write_fill(f, fill, right);
    }

    if max_width <= ELLIPSIS.len() {
        return f.write_str(&ELLIPSIS[..max_width]);
    }

    let (left, right) = shortening_counts(max_width, align);
    if max_width <= SMALL_BUF {
        return write_shortened::<ALPHA>(f, bytes, left, right);
    }

    write_hex_bytes::<ALPHA>(f, &bytes[..(left / 2)])?;
    if left & 1 == 1 {
        write_ascii(f, &[hex_nibble::<ALPHA>(bytes[left / 2] >> 4)])?;
    }
    f.write_str(ELLIPSIS)?;
    if right & 1 == 1 {
        write_ascii(
            f,
            &[hex_nibble::<ALPHA>(
                bytes[bytes.len() - right / 2 - 1] & 0x0f,
            )],
        )?;
    }
    write_hex_bytes::<ALPHA>(f, &bytes[(bytes.len() - right / 2)..])
}

#[cfg(test)]
mod tests {
    use super::{HexFmt, HexList};
    use core::fmt::{Alignment, Debug, Formatter, LowerHex, Result, UpperHex, Write};

    struct Ref030<'a>(&'a [u8]);
    impl<'a> Debug for Ref030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            ref_fmt(self.0, f, false)
        }
    }
    impl<'a> LowerHex for Ref030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            ref_fmt(self.0, f, false)
        }
    }
    impl<'a> UpperHex for Ref030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            ref_fmt(self.0, f, true)
        }
    }

    struct RefList030<'a>(&'a [Vec<u8>]);
    impl<'a> Debug for RefList030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            LowerHex::fmt(self, f)
        }
    }
    impl<'a> core::fmt::Display for RefList030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            LowerHex::fmt(self, f)
        }
    }
    impl<'a> LowerHex for RefList030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            f.debug_list()
                .entries(self.0.iter().map(|b| Ref030(b)))
                .finish()
        }
    }
    impl<'a> UpperHex for RefList030<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            f.write_str("[")?;
            for (i, b) in self.0.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                ref_fmt(b, f, true)?;
            }
            f.write_str("]")
        }
    }

    fn ref_fmt(bytes: &[u8], f: &mut Formatter<'_>, upper: bool) -> Result {
        let min_w = f.width().unwrap_or(0);
        let max_w = f.precision().or_else(|| f.width()).unwrap_or(usize::MAX);
        let align = f.align().unwrap_or(Alignment::Center);
        let put = |f: &mut Formatter<'_>, v: u8, w: usize| {
            if upper {
                write!(f, "{:01$X}", v, w)
            } else {
                write!(f, "{:01$x}", v, w)
            }
        };
        if 2 * bytes.len() <= max_w {
            let (fill, missing) = (f.fill(), min_w.saturating_sub(2 * bytes.len()));
            let (l, r) = match align {
                Alignment::Left => (0, missing),
                Alignment::Right => (missing, 0),
                Alignment::Center => (missing / 2, missing - missing / 2),
            };
            for _ in 0..l {
                f.write_char(fill)?;
            }
            for &b in bytes {
                put(f, b, 2)?;
            }
            for _ in 0..r {
                f.write_char(fill)?;
            }
            return Ok(());
        }
        if max_w <= 2 {
            return write!(f, "{:.*}", max_w, "..");
        }
        let d = max_w - 2;
        let (l, r) = match align {
            Alignment::Left => (d, 0),
            Alignment::Right => (0, d),
            Alignment::Center => (d - d / 2, d / 2),
        };
        for &b in &bytes[..(l / 2)] {
            put(f, b, 2)?;
        }
        if l & 1 == 1 {
            put(f, bytes[l / 2] >> 4, 1)?;
        }
        f.write_str("..")?;
        if r & 1 == 1 {
            put(f, bytes[bytes.len() - r / 2 - 1] & 0x0f, 1)?;
        }
        for &b in &bytes[(bytes.len() - r / 2)..] {
            put(f, b, 2)?;
        }
        Ok(())
    }

    struct Rng(u64);
    impl Rng {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_f491_4f6c_dd1d)
        }
        fn range(&mut self, n: usize) -> usize {
            (self.next_u64() as usize) % n
        }
        fn bytes(&mut self, len: usize) -> Vec<u8> {
            (0..len).map(|_| (self.next_u64() & 0xff) as u8).collect()
        }
        fn boundary_bytes(&mut self, max_len: usize) -> Vec<u8> {
            let len = self.boundary_len(max_len);
            self.bytes(len)
        }
        fn boundary_len(&mut self, max_len: usize) -> usize {
            const B: &[usize] = &[
                0, 1, 2, 3, 4, 5, 15, 16, 17, 20, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256,
                257, 511, 512, 513, 1023, 1024, 1025,
            ];
            if self.range(2) == 0 {
                let b = B[self.range(B.len())];
                if b <= max_len {
                    return b;
                }
            }
            self.range(max_len + 1)
        }
    }

    fn decode_hex(s: &str, upper: bool) -> Vec<u8> {
        assert_eq!(s.len() % 2, 0);
        let nib = |b: u8| match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' if !upper => b - b'a' + 10,
            b'A'..=b'F' if upper => b - b'A' + 10,
            _ => panic!("invalid hex byte 0x{:02x} (upper={})", b, upper),
        };
        s.as_bytes()
            .chunks_exact(2)
            .map(|p| (nib(p[0]) << 4) | nib(p[1]))
            .collect()
    }

    fn fmt_spec<T: LowerHex + UpperHex>(
        v: &T,
        align: u8,
        fill_idx: u8,
        width: Option<usize>,
        prec: Option<usize>,
        upper: bool,
    ) -> String {
        macro_rules! f {
            ($p:literal) => {
                match (width, prec, upper) {
                    (None, None, false) => format!(concat!("{:", $p, "x}"), v),
                    (None, None, true) => format!(concat!("{:", $p, "X}"), v),
                    (Some(w), None, false) => format!(concat!("{:", $p, "1$x}"), v, w),
                    (Some(w), None, true) => format!(concat!("{:", $p, "1$X}"), v, w),
                    (None, Some(p), false) => format!(concat!("{:", $p, ".1$x}"), v, p),
                    (None, Some(p), true) => format!(concat!("{:", $p, ".1$X}"), v, p),
                    (Some(w), Some(p), false) => format!(concat!("{:", $p, "1$.2$x}"), v, w, p),
                    (Some(w), Some(p), true) => format!(concat!("{:", $p, "1$.2$X}"), v, w, p),
                }
            };
        }
        match (align % 3, fill_idx % 4) {
            (0, 0) => f!("<"),
            (0, 1) => f!("0<"),
            (0, 2) => f!("·<"),
            (0, _) => f!("\u{10348}<"),
            (1, 0) => f!("^"),
            (1, 1) => f!("0^"),
            (1, 2) => f!("·^"),
            (1, _) => f!("\u{10348}^"),
            (_, 0) => f!(">"),
            (_, 1) => f!("0>"),
            (_, 2) => f!("·>"),
            (_, _) => f!("\u{10348}>"),
        }
    }

    #[test]
    fn test_edges_and_derives() {
        assert_eq!("", format!("{:.0}", HexFmt([0x01])));
        assert_eq!(".", format!("{:.1}", HexFmt([0x01])));
        assert_eq!("01", format!("{:.2}", HexFmt([0x01])));
        assert_eq!("..", format!("{:.2}", HexFmt([0x01, 0x23])));
        assert_eq!("", format!("{}", HexFmt([0u8; 0])));
        assert_eq!("0000", format!("{:0^4}", HexFmt([0u8; 0])));
        assert_eq!("0..", format!("{:.3}", HexFmt([0x0a, 0x1b])));
        assert_eq!("..b", format!("{:>.3}", HexFmt([0x0a, 0x1b])));
        assert_eq!("··0abc··", format!("{:·^8}", HexFmt([0x0a, 0xbc])));
        assert_eq!("   abab   ", format!("{:10.4}", HexFmt([0xab; 2])));
        assert_eq!("a..b", format!("{:10.4}", HexFmt([0xab; 3])));

        let one = &[[0x0a, 0x1b, 0x2c]];
        assert_eq!("[]", format!("{}", HexList(&[[0u8; 0]; 0])));
        assert_eq!("[\n    0a1b2c,\n]", format!("{:#?}", HexList(one)));
        assert_eq!("[0A1B2C]", format!("{:#X}", HexList(one)));

        let a = HexFmt([0x01u8, 0x02]);
        let b = a;
        assert_eq!(a, b);
        assert_eq!(HexFmt::<[u8; 2]>::default(), HexFmt([0, 0]));
        let la = HexList(one);
        let lb = la;
        assert_eq!(la, lb);
    }

    /// Bug 7d0e13c: max_width in 0..=2 never exceeds max_width.
    #[test]
    fn prop_bug_7d0e13c_small_precision() {
        let mut rng = Rng(0x7d0e_13c4_a8d5_80bc);
        for _ in 0..300 {
            let len = 1 + rng.boundary_len(600);
            let bytes = rng.bytes(len);
            for max_w in 0..=2usize {
                for align in 0..3u8 {
                    for &upper in &[false, true] {
                        let got = fmt_spec(&HexFmt(&bytes), align, 0, None, Some(max_w), upper);
                        assert_eq!(
                            got,
                            fmt_spec(&Ref030(&bytes), align, 0, None, Some(max_w), upper)
                        );
                        assert!(got.len() <= max_w);
                        if 2 * len <= max_w {
                            assert_eq!(decode_hex(&got, upper), bytes);
                        } else {
                            assert_eq!(got, &".."[..max_w]);
                        }
                    }
                }
            }
        }
    }

    /// Bug 606bdb3 + v0.3.1 16-byte SIMD kernel: bijection and lane independence.
    #[test]
    fn prop_bug_606bdb3_bijection_and_lane_independence() {
        for &fill in &[0x00u8, 0x09, 0x0a, 0x0f, 0x99, 0x9a, 0xa0, 0xff] {
            for pos in 0..20usize {
                let mut block = [fill; 20];
                for b in 0..=255u8 {
                    block[pos] = b;
                    let lo = format!("{:x}", HexFmt(&block));
                    let hi = format!("{:X}", HexFmt(&block));
                    assert_eq!(decode_hex(&lo, false), block);
                    assert_eq!(decode_hex(&hi, true), block);
                    assert_eq!(lo.to_ascii_uppercase(), hi);
                }
            }
        }
        let mut rng = Rng(0x606b_db33_4855_b107);
        for _ in 0..400 {
            let bytes = rng.boundary_bytes(1200);
            let lo = format!("{:x}", HexFmt(&bytes));
            let hi = format!("{:X}", HexFmt(&bytes));
            assert_eq!(format!("{}", HexFmt(&bytes)), lo);
            assert_eq!(format!("{:?}", HexFmt(&bytes)), lo);
            assert_eq!(decode_hex(&lo, false), bytes);
            assert_eq!(lo.to_ascii_uppercase(), hi);
            assert_eq!(lo, format!("{:x}", Ref030(&bytes)));
            assert_eq!(hi, format!("{:X}", Ref030(&bytes)));
        }
    }

    /// Bug ee7af4d + v0.3.1 tiered buffers: algebraic padding/shortening/UTF-8 fill + 0.3.0 parity.
    #[test]
    fn prop_bug_ee7af4d_padding_shortening_and_utf8_fill() {
        const FILLS: [char; 4] = [' ', '0', '·', '\u{10348}'];
        let mut rng = Rng(0xee7a_f4d4_ce65_f5e2);
        for _ in 0..1000 {
            let bytes = rng.boundary_bytes(600);
            let align = rng.range(3) as u8;
            let fill_idx = rng.range(4) as u8;
            let width = if rng.range(4) == 0 {
                None
            } else {
                Some(rng.boundary_len(300))
            };
            let prec = if rng.range(4) == 0 {
                None
            } else {
                Some(rng.boundary_len(300))
            };

            let lo = fmt_spec(&HexFmt(&bytes), align, fill_idx, width, prec, false);
            let hi = fmt_spec(&HexFmt(&bytes), align, fill_idx, width, prec, true);
            assert_eq!(
                lo,
                fmt_spec(&Ref030(&bytes), align, fill_idx, width, prec, false)
            );
            assert_eq!(
                hi,
                fmt_spec(&Ref030(&bytes), align, fill_idx, width, prec, true)
            );
            assert_eq!(lo.to_ascii_uppercase(), hi);

            let min_w = width.unwrap_or(0);
            let max_w = prec.or(width).unwrap_or(usize::MAX);
            let full = format!("{:x}", HexFmt(&bytes));
            if 2 * bytes.len() <= max_w {
                let missing = min_w.saturating_sub(2 * bytes.len());
                let (lp, rp) = match align {
                    0 => (0, missing),
                    1 => (missing / 2, missing - missing / 2),
                    _ => (missing, 0),
                };
                let pad = |n: usize| core::iter::repeat(FILLS[fill_idx as usize]).take(n);
                let mut exp = String::new();
                exp.extend(pad(lp));
                exp.push_str(&full);
                exp.extend(pad(rp));
                assert_eq!(lo, exp);
            } else if max_w <= 2 {
                assert_eq!(lo, &".."[..max_w]);
            } else {
                let d = max_w - 2;
                let (l, r) = match align {
                    0 => (d, 0),
                    1 => (d - d / 2, d / 2),
                    _ => (0, d),
                };
                assert_eq!(
                    (lo.len(), &lo[..l], &lo[l..l + 2], &lo[l + 2..]),
                    (max_w, &full[..l], "..", &full[full.len() - r..])
                );
            }
        }
    }

    /// v0.3.1 HexList non-alternate fast path and alternate {:#?}/{:#x}/{:#X} parity.
    #[test]
    fn prop_hex_list_equivalence() {
        let mut rng = Rng(0x492f_abe9_eb67_27ca);
        for _ in 0..300 {
            let items: Vec<Vec<u8>> = (0..rng.range(9)).map(|_| rng.boundary_bytes(80)).collect();
            let align = rng.range(3) as u8;
            let fill_idx = rng.range(4) as u8;
            let width = if rng.range(3) == 0 {
                None
            } else {
                Some(rng.boundary_len(40))
            };
            let prec = if rng.range(3) == 0 {
                None
            } else {
                Some(rng.boundary_len(40))
            };
            for &upper in &[false, true] {
                let got = fmt_spec(&HexList(&items), align, fill_idx, width, prec, upper);
                assert_eq!(
                    got,
                    fmt_spec(&RefList030(&items), align, fill_idx, width, prec, upper)
                );
                let parts: Vec<String> = items
                    .iter()
                    .map(|b| fmt_spec(&HexFmt(b), align, fill_idx, width, prec, upper))
                    .collect();
                assert_eq!(got, format!("[{}]", parts.join(", ")));
            }
            assert_eq!(
                format!("{}", HexList(&items)),
                format!("{}", RefList030(&items))
            );
            assert_eq!(
                format!("{:?}", HexList(&items)),
                format!("{:?}", RefList030(&items))
            );
            assert_eq!(
                format!("{:#}", HexList(&items)),
                format!("{:#}", RefList030(&items))
            );
            assert_eq!(
                format!("{:#?}", HexList(&items)),
                format!("{:#?}", RefList030(&items))
            );
            assert_eq!(
                format!("{:#x}", HexList(&items)),
                format!("{:#x}", RefList030(&items))
            );
            assert_eq!(
                format!("{:#X}", HexList(&items)),
                format!("{:#X}", RefList030(&items))
            );
        }
    }

    /// fmt::Write error propagation: never panics, exact prefix, and HexList short-circuits.
    #[test]
    fn prop_write_error_prefix_and_short_circuit() {
        struct FailAfter {
            limit: usize,
            buf: String,
        }
        impl Write for FailAfter {
            fn write_str(&mut self, s: &str) -> Result {
                if self.buf.len() + s.len() > self.limit {
                    return Err(core::fmt::Error);
                }
                self.buf.push_str(s);
                Ok(())
            }
        }

        let mut rng = Rng(0x0301_f00d_cafe_babe);
        for _ in 0..200 {
            let bytes = rng.boundary_bytes(600);
            let mode = rng.range(4);
            let full = match mode {
                0 => format!("{}", HexFmt(&bytes)),
                1 => format!("{:0^150}", HexFmt(&bytes)),
                2 => format!("{:.35}", HexFmt(&bytes)),
                _ => format!("{:·^140}", HexFmt(&bytes)),
            };
            for _ in 0..4 {
                let limit = rng.range(full.len() + 3);
                let mut w = FailAfter {
                    limit,
                    buf: String::new(),
                };
                let res = match mode {
                    0 => write!(w, "{}", HexFmt(&bytes)),
                    1 => write!(w, "{:0^150}", HexFmt(&bytes)),
                    2 => write!(w, "{:.35}", HexFmt(&bytes)),
                    _ => write!(w, "{:·^140}", HexFmt(&bytes)),
                };
                assert_eq!(res.is_ok(), limit >= full.len());
                assert!(full.starts_with(&w.buf));
            }
        }

        #[derive(Clone)]
        struct CountingIter<'a>(&'a core::cell::Cell<usize>);
        impl<'a> Iterator for CountingIter<'a> {
            type Item = [u8; 2];
            fn next(&mut self) -> Option<Self::Item> {
                let n = self.0.get();
                if n >= 4 {
                    return None;
                }
                self.0.set(n + 1);
                Some([0xaa, 0xbb])
            }
        }
        let calls = core::cell::Cell::new(0);
        let mut w = FailAfter {
            limit: 0,
            buf: String::new(),
        };
        assert!(write!(w, "{}", HexList(CountingIter(&calls))).is_err());
        assert_eq!(calls.get(), 0);
    }
}

#[allow(unknown_lints, unexpected_cfgs)]
mod kani_proofs {
    #[cfg(kani)]
    mod harnesses {
        use super::super::{
            encode_16, encode_shortened, encode_slice, hex_nibble, padding_counts,
            shortening_counts, ELLIPSIS, LOWER_ALPHA, SMALL_BUF, UPPER_ALPHA,
        };
        use core::fmt::Alignment;

        const HEX_LO: &[u8; 16] = b"0123456789abcdef";
        const HEX_HI: &[u8; 16] = b"0123456789ABCDEF";

        fn any_align() -> Alignment {
            let k: u8 = kani::any();
            match k % 3 {
                0 => Alignment::Left,
                1 => Alignment::Right,
                _ => Alignment::Center,
            }
        }

        fn ref_nibble(bytes: &[u8], idx: usize, upper: bool) -> u8 {
            let b = bytes[idx / 2];
            let nib = if idx & 1 == 0 { b >> 4 } else { b & 0x0f };
            if upper {
                HEX_HI[nib as usize]
            } else {
                HEX_LO[nib as usize]
            }
        }

        #[kani::proof]
        fn proof_hex_nibble_exact_and_ascii() {
            let n: u8 = kani::any();
            kani::assume(n < 16);

            let lo = hex_nibble::<LOWER_ALPHA>(n);
            let hi = hex_nibble::<UPPER_ALPHA>(n);

            assert_eq!(lo, HEX_LO[n as usize]);
            assert_eq!(hi, HEX_HI[n as usize]);
            assert!(lo <= 0x7f);
            assert!(hi <= 0x7f);
        }

        #[kani::proof]
        fn proof_encode_16_exact_and_ascii() {
            let src: [u8; 16] = kani::any();
            let mut dst_lo = [0u8; 32];
            let mut dst_hi = [0u8; 32];

            encode_16::<LOWER_ALPHA>(&src, &mut dst_lo);
            encode_16::<UPPER_ALPHA>(&src, &mut dst_hi);

            let i: usize = kani::any();
            kani::assume(i < 16);
            assert_eq!(dst_lo[i * 2], HEX_LO[(src[i] >> 4) as usize]);
            assert_eq!(dst_lo[i * 2 + 1], HEX_LO[(src[i] & 0x0f) as usize]);
            assert_eq!(dst_hi[i * 2], HEX_HI[(src[i] >> 4) as usize]);
            assert_eq!(dst_hi[i * 2 + 1], HEX_HI[(src[i] & 0x0f) as usize]);
        }

        #[kani::proof]
        #[kani::unwind(17)]
        fn proof_encode_slice_exact_and_bounds() {
            let arr: [u8; 33] = kani::any();
            let len: usize = kani::any();
            kani::assume(len <= 33);

            let mut dst_lo = [0u8; 66];
            let mut dst_hi = [0u8; 66];
            let n_lo = encode_slice::<LOWER_ALPHA>(&arr[..len], &mut dst_lo[..len * 2]);
            let n_hi = encode_slice::<UPPER_ALPHA>(&arr[..len], &mut dst_hi[..len * 2]);

            assert_eq!(n_lo, 2 * len);
            assert_eq!(n_hi, 2 * len);
            if len > 0 {
                let i: usize = kani::any();
                kani::assume(i < len);
                assert_eq!(dst_lo[i * 2], HEX_LO[(arr[i] >> 4) as usize]);
                assert_eq!(dst_lo[i * 2 + 1], HEX_LO[(arr[i] & 0x0f) as usize]);
                assert_eq!(dst_hi[i * 2], HEX_HI[(arr[i] >> 4) as usize]);
                assert_eq!(dst_hi[i * 2 + 1], HEX_HI[(arr[i] & 0x0f) as usize]);
            }
        }

        #[kani::proof]
        fn proof_fmt_hex_unbounded_arithmetic_and_bounds() {
            let len: usize = kani::any();
            kani::assume(len <= isize::MAX as usize);
            let min_width: usize = kani::any();
            let max_width: usize = kani::any();
            let align = any_align();

            let full_len = 2 * len;
            if full_len <= max_width {
                let missing = min_width.saturating_sub(full_len);
                if missing > 0 {
                    let (left, right) = padding_counts(missing, align);
                    let total = full_len + missing;
                    assert_eq!(left + right, missing);
                    assert_eq!(total, min_width);
                    if total <= SMALL_BUF {
                        assert!(left + full_len <= SMALL_BUF);
                    }
                }
            } else if max_width > ELLIPSIS.len() {
                let (left, right) = shortening_counts(max_width, align);
                assert!(len >= 2);
                assert_eq!(left + right + ELLIPSIS.len(), max_width);
                assert!(left + right <= full_len - 3);
                assert!(left / 2 <= len - 2);
                assert!(right / 2 <= len - 2);
                assert!(len - right / 2 >= 2);
                assert!(len - right / 2 - 1 >= 1);
                if max_width <= SMALL_BUF {
                    let pos_after_left = 2 * (left / 2) + (left & 1);
                    assert_eq!(pos_after_left, left);
                    let pos_after_mid = pos_after_left + 2 + (right & 1);
                    assert!(pos_after_mid <= SMALL_BUF);
                    assert!(SMALL_BUF - pos_after_mid >= 2 * (right / 2));
                    assert_eq!(pos_after_mid + 2 * (right / 2), max_width);
                }
            }
        }

        #[kani::proof]
        #[kani::unwind(10)]
        fn proof_encode_shortened_panic_free_and_exact() {
            let arr: [u8; 10] = kani::any();
            let len: usize = kani::any();
            kani::assume(len >= 2 && len <= 10);
            let full_len = 2 * len;

            let max_width: usize = kani::any();
            kani::assume(max_width > ELLIPSIS.len() && max_width < full_len);

            let (left, right) = shortening_counts(max_width, any_align());
            let upper: bool = kani::any();

            let mut buf = [0u8; SMALL_BUF];
            let pos = if upper {
                encode_shortened::<UPPER_ALPHA>(&arr[..len], left, right, &mut buf)
            } else {
                encode_shortened::<LOWER_ALPHA>(&arr[..len], left, right, &mut buf)
            };

            assert_eq!(pos, max_width);
            assert_eq!(buf[left], b'.');
            assert_eq!(buf[left + 1], b'.');

            let idx: usize = kani::any();
            kani::assume(idx < pos);
            assert!(buf[idx] <= 0x7f);
            if idx < left {
                assert_eq!(buf[idx], ref_nibble(&arr[..len], idx, upper));
            } else if idx >= left + 2 {
                let r_offset = idx - (left + 2);
                let src_nibble = full_len - right + r_offset;
                assert_eq!(buf[idx], ref_nibble(&arr[..len], src_nibble, upper));
            }
        }

        #[kani::proof]
        #[kani::unwind(17)]
        fn proof_encode_shortened_small_buf_boundary() {
            let arr: [u8; 34] = kani::any();
            let max_width: usize = kani::any();
            kani::assume(max_width == SMALL_BUF - 1 || max_width == SMALL_BUF);

            let (left, right) = shortening_counts(max_width, any_align());

            let mut buf = [0u8; SMALL_BUF];
            let pos = encode_shortened::<LOWER_ALPHA>(&arr, left, right, &mut buf);

            assert_eq!(pos, max_width);
            assert_eq!(buf[left], b'.');
            assert_eq!(buf[left + 1], b'.');

            let idx: usize = kani::any();
            kani::assume(idx < pos);
            assert!(buf[idx] <= 0x7f);
            if idx < left {
                assert_eq!(buf[idx], ref_nibble(&arr, idx, false));
            } else if idx >= left + 2 {
                let r_offset = idx - (left + 2);
                let src_nibble = 2 * arr.len() - right + r_offset;
                assert_eq!(buf[idx], ref_nibble(&arr, src_nibble, false));
            }
        }
    }
}
