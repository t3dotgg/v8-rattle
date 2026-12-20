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
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::test_::unittests::copies::lib::__bit_reference::{
    __bit_const_reference___bitset_256_16383, __bit_reference___bitset_256_16383_1,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_256_16383 {
    pub __first_: [usize; 256],
}

impl __bitset_256_16383 {
    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference___bitset_256_16383_1 {
        __bit_reference___bitset_256_16383_1::new(
            (&raw mut (*this).__first_ as *mut usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }

    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> __bit_const_reference___bitset_256_16383 {
        __bit_const_reference___bitset_256_16383::new(
            (&raw const (*this).__first_ as *const usize).add(__pos / 64),
            1usize.wrapping_shl((__pos % 64) as u32),
        )
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let mut v_1: [usize; 256] = [0; 256];
        v_1[0] = 0;
        (*this).__first_ = v_1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset_16383 {
    pub base: __bitset_256_16383,
}

impl bitset_16383 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { __bitset_256_16383::ctor(this as *mut __bitset_256_16383); }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __p: usize) -> bool {
        rt::check!(
            __p < 16383,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:686: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset_256_16383::__make_ref_const(this as *const __bitset_256_16383, __p).to_bool()
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __p: usize) -> __bit_reference___bitset_256_16383_1 {
        rt::check!(
            __p < 16383,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset_256_16383::__make_ref(this as *mut __bitset_256_16383, __p)
    }

    pub unsafe fn set(this: *mut Self, __pos: usize, __val: bool) -> *mut Self {
        if __pos >= 16383 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset set argument out of range".as_ptr());
        }
        __bit_reference___bitset_256_16383_1::op_assign(&mut Self::op_index(this, __pos), __val);
        this
    }

    pub unsafe fn test(this: *const Self, __pos: usize) -> bool {
        if __pos >= 16383 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"bitset test argument out of range".as_ptr());
        }
        Self::op_index_const(this, __pos)
    }
}
