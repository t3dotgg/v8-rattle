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
use crate::lib::__algorithm::fill_n::fill_n_T_usize_bool_ref_67;
use crate::lib::__algorithm::find::find_bool_ref;
use crate::lib::__bit::countr::__countr_zero_usize;
use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
use crate::lib::__bit_reference::{
    __bit_const_reference, __bit_iterator___bitset_1_8_1, __bit_iterator___bitset_2_128_0,
    __bit_iterator___bitset_2_128_1, __bit_reference, __bit_reference___bitset_2_128_1, op_eq,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_e8486, __throw_overflow_error};
use crate::lib::string::basic_string;
use crate::src::copies::lib::__algorithm::copy::copy_845c;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___bitset_eb375<const _N_words: usize, const _Size: usize> {
    pub __first_: [usize; _N_words],
}

impl<const _N_words: usize, const _Size: usize> __Cr___bitset_eb375<_N_words, _Size> {
    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::<__Cr___bitset_eb375<_N_words, _Size>>::new(
            (&raw mut (*this).__first_ as *mut usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }

    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> __bit_const_reference<Self> {
        __bit_const_reference::<__Cr___bitset_eb375<_N_words, _Size>>::new(
            (&raw const (*this).__first_ as *const usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }
}

impl __Cr___bitset_eb375<2, 128> {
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
        if !op_eq::<__Cr___bitset_eb375<2, 128>>(
            find_bool_ref::<__Cr___bitset_eb375<2, 128>>(Self::__make_iter_const(this, size_of::<u64>() * 8), e, true),
            e,
        ) {
            __throw_overflow_error(c"__bitset<_N_words, _Size>::to_ullong overflow error".as_ptr());
        }
        // At this point, the effective bitset size (excluding leading zeros) fits in unsigned long long

        // If __storage_type is at least as large as unsigned long long, the result spans only one word
        (*this).__first_[0] as u64
    }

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

impl __Cr___bitset_eb375<18, 1146> {
    #[inline]
    pub unsafe fn __Cr_ctor_27291(this: *mut Self) {
        (*this).__first_ = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___bitset_675f5<const _Size: usize> {
    pub __first_: usize,
}

impl __Cr___bitset_675f5<8> {
    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __pos: usize) -> __bit_iterator___bitset_1_8_1 {
        // Allow the == case to accommodate the past-the-end iterator.
        if __pos != 64 {
            __bit_iterator___bitset_1_8_1::new(&raw const (*this).__first_, __pos as u32)
        } else {
            __bit_iterator___bitset_1_8_1::new((&raw const (*this).__first_).add(1), 0)
        }
    }

    #[inline]
    pub unsafe fn __to_string_0_i8_char_traits_i8_allocator_i8(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __zero: i8,
        __one: i8,
    ) {
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(ret, 8, __one, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_1_usize((*this).__first_);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero_usize(word) as usize;
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, (8usize - 1).wrapping_sub(pos)) = __zero;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }

    #[inline]
    pub unsafe fn __to_string_1_i8_char_traits_i8_allocator_i8(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __zero: i8,
        __one: i8,
    ) {
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(ret, 8, __zero, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_0_usize((*this).__first_);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero_usize(word) as usize;
            *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, (8usize - 1).wrapping_sub(pos)) = __one;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }
}

impl __Cr___bitset_675f5<64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __first_: 0 } }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __v: Self) { (*this).__first_ &= __v.__first_; }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __v: Self) { (*this).__first_ |= __v.__first_; }

    #[inline]
    pub unsafe fn flip(this: *mut Self) { (*this).__first_ ^= !0 >> (64usize - 64); }
}

impl<const _Size: usize> __Cr___bitset_675f5<_Size> {
    #[inline]
    pub unsafe fn new_u64(__v: u64) -> Self { Self { __first_: __v as usize } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset<const _Size: usize, T> {
    pub base: T,
}

pub type bitset_1146 = bitset<1146, __Cr___bitset_eb375<18, 1146>>;

pub type bitset_128 = bitset<128, __Cr___bitset_eb375<2, 128>>;

pub type bitset_16383 = bitset<16383, __Cr___bitset_eb375<256, 16383>>;

pub type bitset_64 = bitset<64, __Cr___bitset_675f5<64>>;

pub type bitset_8 = bitset<8, __Cr___bitset_675f5<8>>;

impl bitset_1146 {
    /// 23.3.5.1 constructors:
    #[inline]
    pub unsafe fn __Cr_ctor_b211b(this: *mut Self) {
        __Cr___bitset_eb375::<18, 1146>::__Cr_ctor_27291(this as *mut __Cr___bitset_eb375<18, 1146>);
    }
}

impl bitset_128 {
    #[inline]
    pub unsafe fn __Cr_new_00079() -> Self { Self { base: __Cr___bitset_eb375::<2, 128>::new() } }

    #[inline]
    pub unsafe fn to_ullong(this: *const Self) -> u64 {
        __Cr___bitset_eb375::<2, 128>::to_ullong(this as *const __Cr___bitset_eb375<2, 128>)
    }

    /// 23.3.5.2 bitset operations:
    #[inline]
    pub unsafe fn op_and_assign_bitset_128_ref(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __Cr___bitset_eb375::<2, 128>::op_and_assign(
            this as *mut __Cr___bitset_eb375<2, 128>,
            __rhs as *const __Cr___bitset_eb375<2, 128>,
        );
        this
    }

    #[inline]
    pub unsafe fn op_or_assign_bitset_128_ref(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __Cr___bitset_eb375::<2, 128>::op_or_assign(
            this as *mut __Cr___bitset_eb375<2, 128>,
            __rhs as *const __Cr___bitset_eb375<2, 128>,
        );
        this
    }

    pub unsafe fn op_shr_assign(this: *mut Self, mut __pos: usize) -> *mut Self {
        __pos = __pos.min(128);
        copy_845c(
            __Cr___bitset_eb375::<2, 128>::__make_iter(this as *mut __Cr___bitset_eb375<2, 128>, __pos),
            __Cr___bitset_eb375::<2, 128>::__make_iter(this as *mut __Cr___bitset_eb375<2, 128>, 128),
            __Cr___bitset_eb375::<2, 128>::__make_iter(this as *mut __Cr___bitset_eb375<2, 128>, 0),
        );
        fill_n_T_usize_bool_ref_67::<__Cr___bitset_eb375<2, 128>>(
            __Cr___bitset_eb375::<2, 128>::__make_iter(
                this as *mut __Cr___bitset_eb375<2, 128>,
                128usize.wrapping_sub(__pos),
            ),
            __pos,
            &false,
        );
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self) -> *mut Self {
        fill_n_T_usize_bool_ref_67::<__Cr___bitset_eb375<2, 128>>(
            __Cr___bitset_eb375::<2, 128>::__make_iter(this as *mut __Cr___bitset_eb375<2, 128>, 0),
            128,
            &true,
        );
        this
    }

    pub unsafe fn reset(this: *mut Self, __pos: usize) -> *mut Self {
        if __pos >= 128 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset reset argument out of range".as_ptr());
        }
        __bit_reference___bitset_2_128_1::op_assign(&mut Self::op_index(this, __pos), false);
        this
    }

    #[inline]
    pub unsafe fn op_shr(self, __pos: usize) -> Self {
        let mut r = self;
        Self::op_shr_assign(&raw mut r, __pos);
        r
    }
}

impl bitset_64 {
    #[inline]
    pub unsafe fn __Cr_new_6746e() -> Self { Self { base: __Cr___bitset_675f5::<64>::new() } }

    #[inline]
    pub unsafe fn __Cr_new_u64_ca97f(__v: u64) -> Self {
        Self {
            base: __Cr___bitset_675f5::<64>::new_u64(if size_of::<u64>() * 8 <= 64 {
                __v
            } else {
                __v & 1u64.wrapping_shl(64).wrapping_sub(1)
            }),
        }
    }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        __Cr___bitset_675f5::<64>::op_and_assign(this as *mut __Cr___bitset_675f5<64>, __rhs.base);
        this
    }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        __Cr___bitset_675f5::<64>::op_or_assign(this as *mut __Cr___bitset_675f5<64>, __rhs.base);
        this
    }

    #[inline]
    pub unsafe fn op_not(self) -> Self {
        let mut x = self;
        Self::flip(&raw mut x);
        x
    }

    #[inline]
    pub unsafe fn flip(this: *mut Self) -> *mut Self {
        __Cr___bitset_675f5::<64>::flip(this as *mut __Cr___bitset_675f5<64>);
        this
    }

    #[inline]
    pub unsafe fn count(self) -> usize { (self.base.__first_ as u64).count_ones() as i32 as usize }
}

impl bitset_8 {
    #[inline]
    pub unsafe fn __Cr_new_u64_497fc(__v: u64) -> Self {
        Self {
            base: __Cr___bitset_675f5::<8>::new_u64(if size_of::<u64>() * 8 <= 8 { __v } else { __v & ((1 << 8) - 1) }),
        }
    }

    pub unsafe fn to_string_i8_char_traits_i8_allocator_i8(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __zero: i8,
        __one: i8,
    ) {
        let sparse = (count_ba9f(
            __Cr___bitset_675f5::<8>::__make_iter(this as *const __Cr___bitset_675f5<8>, 0),
            __Cr___bitset_675f5::<8>::__make_iter(this as *const __Cr___bitset_675f5<8>, 8),
            true,
        ) as usize)
            < 8 / 2;
        if sparse {
            __Cr___bitset_675f5::<8>::__to_string_1_i8_char_traits_i8_allocator_i8(
                ret,
                this as *const __Cr___bitset_675f5<8>,
                __zero,
                __one,
            );
        } else {
            __Cr___bitset_675f5::<8>::__to_string_0_i8_char_traits_i8_allocator_i8(
                ret,
                this as *const __Cr___bitset_675f5<8>,
                __zero,
                __one,
            );
        }
    }

    #[inline]
    pub unsafe fn to_string_i8_char_traits_i8(ret: *mut basic_string<i8>, this: *const Self, __zero: i8, __one: i8) {
        Self::to_string_i8_char_traits_i8_allocator_i8(ret, this, __zero, __one);
    }
}

impl<const _Size: usize, const N: usize> bitset<_Size, __Cr___bitset_eb375<N, _Size>> {
    // element access:
    // TODO(LLVM 25): Remove the opt-out

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __p: usize) -> bool {
        rt::check!(
            __p < _Size,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:686: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __Cr___bitset_eb375::<N, _Size>::__make_ref_const(this as *const __Cr___bitset_eb375<N, _Size>, __p).to_bool()
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __p: usize) -> __bit_reference<__Cr___bitset_eb375<N, _Size>> {
        rt::check!(
            __p < _Size,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __Cr___bitset_eb375::<N, _Size>::__make_ref(this as *mut __Cr___bitset_eb375<N, _Size>, __p)
    }

    pub unsafe fn set_usize(this: *mut Self, __pos: usize, __val: bool) -> *mut Self {
        if __pos >= _Size {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset set argument out of range".as_ptr());
        }
        __bit_reference::<__Cr___bitset_eb375<N, _Size>>::op_assign(&mut Self::op_index(this, __pos), __val);
        this
    }

    pub unsafe fn test(this: *const Self, __pos: usize) -> bool {
        if __pos >= _Size {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset test argument out of range".as_ptr());
        }
        Self::op_index_const(this, __pos)
    }
}

#[inline]
pub unsafe fn op_and_128(__x: bitset_128, __y: *const bitset_128) -> bitset_128 {
    let mut r = __x;
    bitset_128::op_and_assign_bitset_128_ref(&raw mut r, __y);
    r
}

#[inline]
pub unsafe fn op_and_64(__x: bitset_64, __y: bitset_64) -> bitset_64 {
    let mut r = __x;
    bitset_64::op_and_assign(&raw mut r, __y);
    r
}
