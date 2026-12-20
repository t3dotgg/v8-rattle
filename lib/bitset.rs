// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/bitset

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::count::count_ba9f;
use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
use crate::lib::__bit_reference::{
    __bit_const_reference___bitset_18_1146, __bit_iterator___bitset_1_8_1, __bit_iterator___bitset_2_128_0,
    __bit_iterator___bitset_2_128_1, __bit_reference___bitset_18_1146_1, __bit_reference___bitset_2_128_1, op_eq,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_e8486, __throw_overflow_error};
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::copy::copy_845c;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_ee20;
use crate::src::copies::lib::__algorithm::find::find_8dbb;
use crate::src::copies::lib::__bit::countr::__countr_zero_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_18_1146 {
    pub __first_: [usize; 18],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_2_128 {
    pub __first_: [usize; 2],
}

impl __bitset_18_1146 {
    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference___bitset_18_1146_1 {
        __bit_reference___bitset_18_1146_1::new(
            (&raw mut (*this).__first_ as *mut usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }
}

impl __bitset_2_128 {
    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference___bitset_2_128_1 {
        __bit_reference___bitset_2_128_1::new(
            (&raw mut (*this).__first_ as *mut usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }
}

impl __bitset_18_1146 {
    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> __bit_const_reference___bitset_18_1146 {
        __bit_const_reference___bitset_18_1146::new(
            (&raw const (*this).__first_ as *const usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }
}

impl __bitset_2_128 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __pos: usize) -> __bit_iterator___bitset_2_128_0 {
        __bit_iterator___bitset_2_128_0::new(
            (&raw mut (*this).__first_ as *mut usize).add(__pos / 64),
            (__pos % 64) as u32,
        )
    }

    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __pos: usize) -> __bit_iterator___bitset_2_128_1 {
        __bit_iterator___bitset_2_128_1::new(
            (&raw const (*this).__first_ as *const usize).add(__pos / 64),
            (__pos % 64) as u32,
        )
    }

    #[inline]
    pub unsafe fn to_ullong(this: *const Self) -> u64 {
        // Check for overflow if _Size does not fit in unsigned long long
        let e = Self::__make_iter_const(this, 128);
        if !op_eq(find_8dbb(Self::__make_iter_const(this, size_of::<u64>() * 8), e, true), e) {
            __throw_overflow_error(c"__bitset<_N_words, _Size>::to_ullong overflow error".as_ptr());
        }
        // If __storage_type is at least as large as unsigned long long, the result spans only one word
        (*this).__first_[0] as u64
    }
}

impl __bitset_18_1146 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).__first_ = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]; }
}

impl __bitset_2_128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __first_: [0, 0] } }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __v: *const Self) {
        for __i in 0..2usize {
            *(&raw mut (*this).__first_ as *mut usize).add(__i) &=
                *(&raw const (*__v).__first_ as *const usize).add(__i);
        }
    }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __v: *const Self) {
        for __i in 0..2usize {
            *(&raw mut (*this).__first_ as *mut usize).add(__i) |=
                *(&raw const (*__v).__first_ as *const usize).add(__i);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_1_64 {
    pub __first_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_1_8 {
    pub __first_: usize,
}

impl __bitset_1_8 {
    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __pos: usize) -> __bit_iterator___bitset_1_8_1 {
        if __pos != 64 {
            __bit_iterator___bitset_1_8_1::new(&raw const (*this).__first_, __pos as u32)
        } else {
            __bit_iterator___bitset_1_8_1::new((&raw const (*this).__first_).add(1), 0)
        }
    }

    #[inline]
    pub unsafe fn __to_string_0_i8_char_traits_i8_allocator_i8(
        ret: *mut string,
        this: *const Self,
        __zero: i8,
        __one: i8,
    ) {
        string::ctor_0_usize(ret, 8, __one, rt::zeroed!(allocator_i8));
        let ___r = rt::guard(ret);
        let mut word = __invert_if_1_usize((*this).__first_);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero_usize(word) as usize;
            *string::op_index(ret, (8usize - 1).wrapping_sub(pos)) = __zero;
            word &= word.wrapping_sub(1);
        }
        ___r.forget();
    }

    #[inline]
    pub unsafe fn __to_string_1_i8_char_traits_i8_allocator_i8(
        ret: *mut string,
        this: *const Self,
        __zero: i8,
        __one: i8,
    ) {
        string::ctor_0_usize(ret, 8, __zero, rt::zeroed!(allocator_i8));
        let ___r = rt::guard(ret);
        let mut word = __invert_if_0_usize((*this).__first_);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero_usize(word) as usize;
            *string::op_index(ret, (8usize - 1).wrapping_sub(pos)) = __one;
            word &= word.wrapping_sub(1);
        }
        ___r.forget();
    }
}

impl __bitset_1_64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __first_: 0 } }

    #[inline]
    pub unsafe fn new_u64(__v: u64) -> Self { Self { __first_: __v as usize } }
}

impl __bitset_1_8 {
    #[inline]
    pub unsafe fn new(__v: u64) -> Self { Self { __first_: __v as usize } }
}

impl __bitset_1_64 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __v: Self) { (*this).__first_ &= __v.__first_; }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __v: Self) { (*this).__first_ |= __v.__first_; }

    #[inline]
    pub unsafe fn flip(this: *mut Self) { (*this).__first_ ^= !0 >> (64usize - 64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset_1146 {
    pub base: __bitset_18_1146,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset_128 {
    pub base: __bitset_2_128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset_64 {
    pub base: __bitset_1_64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset_8 {
    pub base: __bitset_1_8,
}

impl bitset_1146 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __bitset_18_1146::ctor(this as *mut __bitset_18_1146); }
}

impl bitset_128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __bitset_2_128::new() } }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __bitset_1_64::new() } }

    #[inline]
    pub unsafe fn new_u64(__v: u64) -> Self {
        Self {
            base: __bitset_1_64::new_u64(if size_of::<u64>() * 8 <= 64 {
                __v
            } else {
                __v & 1u64.wrapping_shl(64).wrapping_sub(1)
            }),
        }
    }
}

impl bitset_8 {
    #[inline]
    pub unsafe fn new(__v: u64) -> Self {
        Self { base: __bitset_1_8::new(if size_of::<u64>() * 8 <= 8 { __v } else { __v & ((1 << 8) - 1) }) }
    }
}

impl bitset_1146 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __p: usize) -> bool {
        rt::check!(
            __p < 1146,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:686: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset_18_1146::__make_ref_const(this as *const __bitset_18_1146, __p).to_bool()
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __p: usize) -> __bit_reference___bitset_18_1146_1 {
        rt::check!(
            __p < 1146,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset_18_1146::__make_ref(this as *mut __bitset_18_1146, __p)
    }
}

impl bitset_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __p: usize) -> __bit_reference___bitset_2_128_1 {
        rt::check!(
            __p < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset_2_128::__make_ref(this as *mut __bitset_2_128, __p)
    }

    #[inline]
    pub unsafe fn to_ullong(this: *const Self) -> u64 { __bitset_2_128::to_ullong(this as *const __bitset_2_128) }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __bitset_2_128::op_and_assign(this as *mut __bitset_2_128, __rhs as *const __bitset_2_128);
        this
    }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        __bitset_1_64::op_and_assign(this as *mut __bitset_1_64, __rhs.base);
        this
    }
}

impl bitset_128 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __bitset_2_128::op_or_assign(this as *mut __bitset_2_128, __rhs as *const __bitset_2_128);
        this
    }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        __bitset_1_64::op_or_assign(this as *mut __bitset_1_64, __rhs.base);
        this
    }
}

impl bitset_128 {
    pub unsafe fn op_shr_assign(this: *mut Self, mut __pos: usize) -> *mut Self {
        __pos = __pos.min(128);
        copy_845c(
            __bitset_2_128::__make_iter(this as *mut __bitset_2_128, __pos),
            __bitset_2_128::__make_iter(this as *mut __bitset_2_128, 128),
            __bitset_2_128::__make_iter(this as *mut __bitset_2_128, 0),
        );
        fill_n_ee20(
            __bitset_2_128::__make_iter(this as *mut __bitset_2_128, 128usize.wrapping_sub(__pos)),
            __pos,
            &false,
        );
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self) -> *mut Self {
        fill_n_ee20(__bitset_2_128::__make_iter(this as *mut __bitset_2_128, 0), 128, &true);
        this
    }
}

impl bitset_1146 {
    pub unsafe fn set(this: *mut Self, __pos: usize, __val: bool) -> *mut Self {
        if __pos >= 1146 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset set argument out of range".as_ptr());
        }
        __bit_reference___bitset_18_1146_1::op_assign(&mut Self::op_index(this, __pos), __val);
        this
    }
}

impl bitset_128 {
    pub unsafe fn set_usize(this: *mut Self, __pos: usize, __val: bool) -> *mut Self {
        if __pos >= 128 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset set argument out of range".as_ptr());
        }
        __bit_reference___bitset_2_128_1::op_assign(&mut Self::op_index(this, __pos), __val);
        this
    }

    pub unsafe fn reset(this: *mut Self, __pos: usize) -> *mut Self {
        if __pos >= 128 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset reset argument out of range".as_ptr());
        }
        __bit_reference___bitset_2_128_1::op_assign(&mut Self::op_index(this, __pos), false);
        this
    }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn op_not(self) -> Self {
        let mut x = self;
        Self::flip(&raw mut x);
        x
    }

    #[inline]
    pub unsafe fn flip(this: *mut Self) -> *mut Self {
        __bitset_1_64::flip(this as *mut __bitset_1_64);
        this
    }
}

impl bitset_8 {
    pub unsafe fn to_string_i8_char_traits_i8_allocator_i8(ret: *mut string, this: *const Self, __zero: i8, __one: i8) {
        let sparse: bool = (count_ba9f(
            __bitset_1_8::__make_iter(this as *const __bitset_1_8, 0),
            __bitset_1_8::__make_iter(this as *const __bitset_1_8, 8),
            true,
        ) as usize)
            < 8 / 2;
        if sparse {
            __bitset_1_8::__to_string_1_i8_char_traits_i8_allocator_i8(ret, this as *const __bitset_1_8, __zero, __one);
        } else {
            __bitset_1_8::__to_string_0_i8_char_traits_i8_allocator_i8(ret, this as *const __bitset_1_8, __zero, __one);
        }
    }

    #[inline]
    pub unsafe fn to_string_i8_char_traits_i8(ret: *mut string, this: *const Self, __zero: i8, __one: i8) {
        Self::to_string_i8_char_traits_i8_allocator_i8(ret, this, __zero, __one);
    }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn count(self) -> usize { (self.base.__first_ as u64).count_ones() as i32 as usize }
}

impl bitset_1146 {
    pub unsafe fn test(this: *const Self, __pos: usize) -> bool {
        if __pos >= 1146 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset test argument out of range".as_ptr());
        }
        Self::op_index_const(this, __pos)
    }
}

impl bitset_128 {
    #[inline]
    pub unsafe fn op_shr(self, __pos: usize) -> Self {
        let mut r = self;
        Self::op_shr_assign(&raw mut r, __pos);
        r
    }
}

#[inline]
pub unsafe fn op_and_128(__x: bitset_128, __y: *const bitset_128) -> bitset_128 {
    let mut r = __x;
    bitset_128::op_and_assign(&raw mut r, __y);
    r
}

#[inline]
pub unsafe fn op_and_64(__x: bitset_64, __y: bitset_64) -> bitset_64 {
    let mut r = __x;
    bitset_64::op_and_assign(&raw mut r, __y);
    r
}
