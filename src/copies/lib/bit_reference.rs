// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit_reference

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::copy;
use crate::lib::bit_reference::{BitIterator2NoIsConst, SpecializedAlgorithmBitset};

// The `__x_mask` functions are designed to work exclusively with any unsigned `_StorageType`s, including small
// integral types such as unsigned char/short, `uint8_t`, and `uint16_t`. To prevent undefined behavior or
// ambiguities due to integral promotions for the small integral types, all intermediate bitwise operations are
// explicitly cast back to the unsigned `_StorageType`.

/// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz) and sets all remaining
/// bits to one.
#[inline]
pub unsafe fn __trailing_mask(__clz: u32) -> usize { (!0usize).wrapping_shr(__clz) }

/// Creates a mask of type `_StorageType` with a specified number of trailing zeros (__ctz) and sets all remaining
/// bits to one.
#[inline]
pub unsafe fn __leading_mask(__ctz: u32) -> usize { (!0usize).wrapping_shl(__ctz) }

/// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz), a specified number of
/// trailing zeros (__ctz), and sets all bits in between to one.
#[inline]
pub unsafe fn __middle_mask(__clz: u32, __ctz: u32) -> usize { __leading_mask(__ctz) & __trailing_mask(__clz) }

/// This function is designed to operate correctly even for smaller integral types like `uint8_t`, `uint16_t`,
/// or `unsigned short`.
/// See https://github.com/llvm/llvm-project/pull/122410.
#[inline]
pub unsafe fn __fill_masked_range(__word: *mut usize, __clz: u32, __ctz: u32, __fill_val: bool) {
    rt::check!((__ctz.wrapping_add(__clz) as usize) < size_of::<usize>() * 8, __libcpp_verbose_abort(c"%s".as_ptr(), c"__bit_reference:112: libc++ Hardening assertion __ctz + __clz < sizeof(_StorageType) * 8 failed: __fill_masked_range called with invalid range\n".as_ptr()));
    let m = __middle_mask(__clz, __ctz);
    if __fill_val {
        *__word |= m;
    } else {
        *__word &= !m;
    }
}

#[inline]
pub unsafe fn sub(__x: BitIterator2NoIsConst, __y: BitIterator2NoIsConst) -> isize {
    rt::ptr_diff(__x.__seg, __y.__seg)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz as isize)
        .wrapping_sub(__y.__ctz as isize)
}

impl SpecializedAlgorithmBitset {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: BitIterator2NoIsConst,
        __last: BitIterator2NoIsConst,
        mut __result: BitIterator2NoIsConst,
    ) -> BitIterator2NoIsConst {
        let bits_per_word: i32 = 64;
        let mut n = sub(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz != 0 {
                let clz = (bits_per_word as u32).wrapping_sub(__first.__ctz);
                let dn = (clz as isize).min(n);
                n = n.wrapping_sub(dn);
                let m = __middle_mask(clz.wrapping_sub(dn as u32), __first.__ctz);
                let b = *__first.__seg & m;
                *__result.__seg &= !m;
                *__result.__seg |= b;
                __result.__seg =
                    __result.__seg.offset(dn.wrapping_add(__result.__ctz as isize) / bits_per_word as isize);
                __result.__ctz = (dn.wrapping_add(__result.__ctz as isize) % bits_per_word as isize) as u32;
                __first.__seg = __first.__seg.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let nw = (n / bits_per_word as isize) as usize;
            copy::<*mut usize, *mut usize, *mut usize>(__first.__seg, __first.__seg.add(nw), __result.__seg);
            n = n.wrapping_sub((nw as isize).wrapping_mul(bits_per_word as isize));
            __result.__seg = __result.__seg.add(nw);
            // do last word
            if n > 0 {
                __first.__seg = __first.__seg.add(nw);
                let m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                let b = *__first.__seg & m;
                *__result.__seg &= !m;
                *__result.__seg |= b;
                __result.__ctz = n as u32;
            }
        }
        __result
    }

    #[inline]
    pub unsafe fn __unaligned_impl(
        mut __first: BitIterator2NoIsConst,
        __last: BitIterator2NoIsConst,
        mut __result: BitIterator2NoIsConst,
    ) -> BitIterator2NoIsConst {
        let bits_per_word: i32 = 64;
        let mut n = sub(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz != 0 {
                let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz);
                let mut dn = (clz_f as isize).min(n);
                n = n.wrapping_sub(dn);
                let mut m = __middle_mask(clz_f.wrapping_sub(dn as u32), __first.__ctz);
                let b = *__first.__seg & m;
                let clz_r = (bits_per_word as u32).wrapping_sub(__result.__ctz);
                let ddn = (dn as usize).min(clz_r as usize);
                m = __middle_mask(clz_r.wrapping_sub(ddn as u32), __result.__ctz);
                *__result.__seg &= !m;
                if __result.__ctz > __first.__ctz {
                    *__result.__seg |= b.wrapping_shl(__result.__ctz.wrapping_sub(__first.__ctz));
                } else {
                    *__result.__seg |= b.wrapping_shr(__first.__ctz.wrapping_sub(__result.__ctz));
                }
                __result.__seg = __result.__seg.add(ddn.wrapping_add(__result.__ctz as usize) / bits_per_word as usize);
                __result.__ctz = (ddn.wrapping_add(__result.__ctz as usize) % bits_per_word as usize) as u32;
                dn = dn.wrapping_sub(ddn as isize);
                if dn > 0 {
                    m = __trailing_mask((bits_per_word as isize - dn) as u32);
                    *__result.__seg &= !m;
                    *__result.__seg |= b.wrapping_shr((__first.__ctz as usize).wrapping_add(ddn) as u32);
                    __result.__ctz = dn as u32;
                }
                __first.__seg = __first.__seg.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let clz_r = (bits_per_word as u32).wrapping_sub(__result.__ctz);
            let mut m = __leading_mask(__result.__ctz);
            while n >= bits_per_word as isize {
                let b = *__first.__seg;
                *__result.__seg &= !m;
                *__result.__seg |= b.wrapping_shl(__result.__ctz);
                __result.__seg = __result.__seg.add(1);
                *__result.__seg &= m;
                *__result.__seg |= b.wrapping_shr(clz_r);
                n = n.wrapping_sub(bits_per_word as isize);
                __first.__seg = __first.__seg.add(1);
            }
            // do last word
            if n > 0 {
                m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                let b = *__first.__seg & m;
                let mut dn = n.min(clz_r as isize) as usize;
                m = __middle_mask(clz_r.wrapping_sub(dn as u32), __result.__ctz);
                *__result.__seg &= !m;
                *__result.__seg |= b.wrapping_shl(__result.__ctz);
                __result.__seg = __result.__seg.add(dn.wrapping_add(__result.__ctz as usize) / bits_per_word as usize);
                __result.__ctz = (dn.wrapping_add(__result.__ctz as usize) % bits_per_word as usize) as u32;
                n = n.wrapping_sub(dn as isize);
                if n > 0 {
                    m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                    *__result.__seg &= !m;
                    *__result.__seg |= b.wrapping_shr(dn as u32);
                    __result.__ctz = n as u32;
                }
            }
        }
        __result
    }
}
