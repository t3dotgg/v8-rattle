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

use crate::lib::algorithm::copy;
use crate::lib::bit_reference::{
    BitIteratorBool, SpecializedAlgorithmBitIteratorSingleIterator, SpecializedAlgorithmBool, __bit_const_reference,
    __bit_iterator, __bit_reference, sub,
};
use crate::opaque::__single_iterator;
use crate::src::copies::lib::bit_reference::{__leading_mask, __middle_mask, __trailing_mask};
use crate::src::copies::lib::vector::VectorBoolAllocator;

impl BitIteratorBool {
    #[inline]
    pub unsafe fn deref(self) -> __bit_reference<VectorBoolAllocator> {
        __bit_reference::<VectorBoolAllocator>::new(self.__seg, 1usize.wrapping_shl(self.__ctz))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        if (*this).__ctz != 64 - 1 {
            (*this).__ctz = (*this).__ctz.wrapping_add(1);
        } else {
            (*this).__ctz = 0;
            (*this).__seg = (*this).__seg.add(1);
        }
        this
    }
}

impl __bit_iterator<VectorBoolAllocator, true> {
    #[inline]
    pub unsafe fn deref(self) -> bool {
        __bit_const_reference::<VectorBoolAllocator>::new(self.__seg, 1usize.wrapping_shl(self.__ctz)).to_bool()
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        if (*this).__ctz != 64 - 1 {
            (*this).__ctz = (*this).__ctz.wrapping_add(1);
        } else {
            (*this).__ctz = 0;
            (*this).__seg = (*this).__seg.add(1);
        }
        this
    }
}

impl SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<BitIteratorBool>> {
    #[inline]
    pub unsafe fn call_u32(__first: BitIteratorBool, __n: u32, __value: *const i32) -> BitIteratorBool {
        if __n <= 0 {
            return __first;
        }
        if *__value != 0 {
            Self::__impl_fill_val(__first, __n as usize);
        } else {
            Self::__impl(__first, __n as usize);
        }
        __first.add(__n as isize)
    }
}

impl SpecializedAlgorithmBool {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: __bit_iterator<VectorBoolAllocator, true>,
        __last: __bit_iterator<VectorBoolAllocator, true>,
        mut __result: BitIteratorBool,
    ) -> BitIteratorBool {
        let bits_per_word: i32 = 64;
        let mut n = sub::<VectorBoolAllocator>(__last, __first);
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
            copy::<*const usize, *mut usize, *const usize>(__first.__seg, __first.__seg.add(nw), __result.__seg);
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
        mut __first: __bit_iterator<VectorBoolAllocator, true>,
        __last: __bit_iterator<VectorBoolAllocator, true>,
        mut __result: BitIteratorBool,
    ) -> BitIteratorBool {
        let bits_per_word: i32 = 64;
        let mut n = sub::<VectorBoolAllocator>(__last, __first);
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
