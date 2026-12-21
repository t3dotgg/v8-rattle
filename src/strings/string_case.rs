// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-case.cc

use crate::src::base::macros::is_aligned;
use rt::{Place as _, Ptr, Text as _};

pub const WORD_T_ALL_BITS_SET: u32 = u32::MAX;

pub const ONE_IN_EVERY_BYTE: u32 = WORD_T_ALL_BITS_SET / 0xFF;

pub const ASCII_MASK: u32 = ONE_IN_EVERY_BYTE << 7;

/// Given a word and two range boundaries returns a word with high bit
/// set in every byte iff the corresponding input byte was strictly in
/// the range (m, n). All the other bits in the result are cleared.
/// This function is only useful when it can be inlined and the
/// boundaries are statically known.
/// Requires: all bytes in the input word and the boundaries must be
/// ASCII (less than 0x7F).
#[inline]
pub unsafe fn ascii_range_mask_64(w: u32) -> u32 {
    // Use strict inequalities since in edge cases the function could be
    // further simplified.
    // DCHECK_LT(0, low);
    // DCHECK_LT(low, high);
    // Has high bit set in every w byte less than n.
    let tmp1 = (ONE_IN_EVERY_BYTE * (0x7F + b'[' as i32) as u32).wrapping_sub(w);
    // Has high bit set in every w byte greater than m.
    let tmp2 = w.wrapping_add(ONE_IN_EVERY_BYTE * (0x7F - b'@' as i32) as u32);
    tmp1 & tmp2 & (ONE_IN_EVERY_BYTE * 0x80)
}

#[inline]
pub unsafe fn ascii_range_mask_96(w: u32) -> u32 {
    // Use strict inequalities since in edge cases the function could be
    // further simplified.
    // DCHECK_LT(0, low);
    // DCHECK_LT(low, high);
    // Has high bit set in every w byte less than n.
    let tmp1 = (ONE_IN_EVERY_BYTE * (0x7F + b'{' as i32) as u32).wrapping_sub(w);
    // Has high bit set in every w byte greater than m.
    let tmp2 = w.wrapping_add(ONE_IN_EVERY_BYTE * (0x7F - b'`' as i32) as u32);
    tmp1 & tmp2 & (ONE_IN_EVERY_BYTE * 0x80)
}

rt::forward!(u32 as AsciiRangeMask<64, 91>: ascii_range_mask(w: Self) -> Self = ascii_range_mask_64);
rt::forward!(u32 as AsciiRangeMask<96, 123>: ascii_range_mask(w: Self) -> Self = ascii_range_mask_96);

pub trait AsciiRangeMask<const LOW: i8, const HIGH: i8>: Sized {
    unsafe fn ascii_range_mask(w: u32) -> u32;
}

/// Computes the prefix length of src that's ascii and matches the case.
pub unsafe fn fast_ascii_case_prefix_length<const N: bool, const M: i8, const K: i8>(
    mut src: Ptr<i8>,
    length: u32,
) -> u32
where
    u32: AsciiRangeMask<M, K>,
{
    let saved_src = src;
    // We rely on the distance between upper and lower case letters
    // being a known power of 2.
    // DCHECK_EQ('a' - 'A', 1 << 5);
    // Boundaries for the range of input characters that require conversion.
    let lo: i8 = if N { (b'A' as i8).wrapping_sub(1) } else { (b'a' as i8).wrapping_sub(1) };
    let hi: i8 = if N { (b'Z' as i8).wrapping_add(1) } else { (b'z' as i8).wrapping_add(1) };
    let limit = src.offset(length as isize);
    // Only attempt processing one word at a time if src is also aligned.
    if is_aligned(src.raw() as usize, size_of::<u32>()) {
        // Process the prefix of the input that requires no conversion one aligned
        // (machine) word at a time.
        while src <= limit.offset((size_of::<u32>() as isize).wrapping_neg()) {
            let w = *src.cast::<u32>();
            if (w & ASCII_MASK) != 0 {
                return rt::ptr_diff(src, saved_src) as u32;
            }
            if <u32 as AsciiRangeMask<M, K>>::ascii_range_mask(w) != 0 {
                return rt::ptr_diff(src, saved_src) as u32;
            }
            src = src.add(size_of::<u32>());
        }
    }
    // Process the last few bytes of the input (or the whole input if
    // unaligned access is not supported).
    while src < limit {
        let c = *src;
        if (c as u32 & ASCII_MASK) != 0 || (lo < c && c < hi) {
            return rt::ptr_diff(src, saved_src) as u32;
        }
        src = src.add(1);
    }
    length
}

/// Converts ascii chars from src to dst to the expected case in a latin1 string.
/// In case non-ascii chars appears it may bail out early. Returns the length of
/// the already processed ascii prefix.
pub unsafe fn fast_ascii_convert<const N: bool, const M: i8, const K: i8>(
    mut dst: Ptr<i8>,
    mut src: Ptr<i8>,
    length: u32,
) -> u32
where
    u32: AsciiRangeMask<M, K>,
{
    let saved_src = src;
    // We rely on the distance between upper and lower case letters
    // being a known power of 2.
    // DCHECK_EQ('a' - 'A', 1 << 5);
    // Boundaries for the range of input characters that require conversion.
    let lo: i8 = if N { (b'A' as i8).wrapping_sub(1) } else { (b'a' as i8).wrapping_sub(1) };
    let hi: i8 = if N { (b'Z' as i8).wrapping_add(1) } else { (b'z' as i8).wrapping_add(1) };
    let limit = src.offset(length as isize);
    // dst is newly allocated and always aligned.
    // Only attempt processing one word at a time if src and dst are aligned.

    if is_aligned(dst.raw() as usize, size_of::<u32>()) && is_aligned(src.raw() as usize, size_of::<u32>()) {
        // Process the prefix of the input that requires no conversion one aligned
        // (machine) word at a time.
        while src <= limit.offset((size_of::<u32>() as isize).wrapping_neg()) {
            let w = *src.cast::<u32>();
            if (w & ASCII_MASK) != 0 {
                return rt::ptr_diff(src, saved_src) as u32;
            }
            if <u32 as AsciiRangeMask<M, K>>::ascii_range_mask(w) != 0 {
                break;
            }
            *dst.cast::<u32>().m() = w;
            src = src.add(size_of::<u32>());
            dst = dst.add(size_of::<u32>());
        }
        // Process the remainder of the input performing conversion when
        // required one word at a time.
        while src <= limit.offset((size_of::<u32>() as isize).wrapping_neg()) {
            let w = *src.cast::<u32>();
            if (w & ASCII_MASK) != 0 {
                return rt::ptr_diff(src, saved_src) as u32;
            }
            let m = <u32 as AsciiRangeMask<M, K>>::ascii_range_mask(w);
            // The mask has high (7th) bit set in every byte that needs
            // conversion and we know that the distance between cases is
            // 1 << 5.
            *dst.cast::<u32>().m() = w ^ (m >> 2);
            src = src.add(size_of::<u32>());
            dst = dst.add(size_of::<u32>());
        }
    }
    // Process the last few bytes of the input (or the whole input if
    // unaligned access is not supported).
    while src < limit {
        let mut c = *src;
        if (c as u32 & ASCII_MASK) != 0 {
            return rt::ptr_diff(src, saved_src) as u32;
        }
        if lo < c && c < hi {
            c ^= 1 << 5;
        }
        *dst.m() = c;
        src = src.add(1);
        dst = dst.add(1);
    }
    length
}
