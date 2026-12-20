//! String literals.
//!
//! `"abc"` is `c"abc".as_ptr()`, `""` is `EMPTY.as_ptr()`, and with a zero byte inside, `b"a\0b\0".as_ptr().cast::<i8>()`. `u"abc"` is `u16s!("abc")`.

/// `""`. clang and lld give equal literals one address, and some code compares the address of this one. Literals of Rust have an address each.
pub static EMPTY: [i8; 1] = [0];

/// The number of UTF-16 code units of a text.
pub const fn utf16_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut i, mut n) = (0usize, 0usize);
    while i < bytes.len() {
        if bytes[i] & 0xc0 != 0x80 {
            n += 1;
        }
        if bytes[i] >= 0xf0 {
            n += 1;
        }
        i += 1;
    }
    n
}

/// A text as UTF-16, and zeros up to the array's end.
pub const fn utf16<const N: usize>(text: &str) -> [u16; N] {
    let bytes = text.as_bytes();
    let mut units = [0u16; N];
    let (mut i, mut n) = (0usize, 0usize);
    while i < bytes.len() {
        let first = bytes[i] as u32;
        let (code, length) = if first < 0x80 {
            (first, 1)
        } else if first < 0xe0 {
            ((first & 0x1f) << 6 | (bytes[i + 1] as u32 & 0x3f), 2)
        } else if first < 0xf0 {
            ((first & 0x0f) << 12 | (bytes[i + 1] as u32 & 0x3f) << 6 | (bytes[i + 2] as u32 & 0x3f), 3)
        } else {
            ((first & 0x07) << 18 | (bytes[i + 1] as u32 & 0x3f) << 12 | (bytes[i + 2] as u32 & 0x3f) << 6 | (bytes[i + 3] as u32 & 0x3f), 4)
        };
        if code < 0x10000 {
            units[n] = code as u16;
            n += 1;
        } else {
            units[n] = (0xd800 + ((code - 0x10000) >> 10)) as u16;
            units[n + 1] = (0xdc00 + ((code - 0x10000) & 0x3ff)) as u16;
            n += 2;
        }
        i += length;
    }
    units
}

/// `u"text"`: a `*const u16` to its code units and a zero.
#[macro_export]
macro_rules! u16s {
    ($text:literal) => {{
        static UNITS: [u16; $crate::utf16_length($text) + 1] = $crate::utf16($text);
        (&raw const UNITS).cast::<u16>()
    }};
}

/// A text of C as C++'s `const char (&text)[N]`, with the zero at its end: `rt::literal(b"Missing \0")`. The compiler counts the letters, so whoever changes the text
/// hears of each number that doesn't fit any more.
#[inline(always)]
pub const fn literal<const N: usize>(text: &'static [u8; N]) -> *const [i8; N] {
    text as *const [u8; N] as *const [i8; N]
}

/// The value of `char name[N] = "text"`: the bytes as C's `char`, and zeros up to the array's end.
pub const fn chars<const N: usize, const M: usize>(text: &[u8; M]) -> [i8; N] {
    let mut result = [0i8; N];
    let mut i = 0usize;
    while i < M {
        result[i] = text[i] as i8;
        i += 1;
    }
    result
}
