// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::lib::stack::stack_i32_SmallVector_i32_2;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_be768};

impl rt::Destroy for stack_i32_SmallVector_i32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_i32_SmallVector_i32_2) { stack_i32_SmallVector_i32_2::__Cr_dtor_a3a90(this) }
}

impl stack_i32_SmallVector_i32_2 {
    #[inline]
    pub unsafe fn __Cr_dtor_a3a90(this: *mut Self) {
        <base_SmallVector_fb147<i32, 2>>::base_dtor_3888b(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).c = rt::zeroed!(base_SmallVector_fb147<i32, 2>);
        <base_SmallVector_fb147<i32, 2>>::ctor::<{ base_kInlineSize_be768 }>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn __Cr_size_const_6ef98(this: *const Self) -> usize {
        <base_SmallVector_fb147<i32, 2>>::size(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn __Cr_top_4be87(this: *mut Self) -> *mut i32 {
        <base_SmallVector_fb147<i32, 2>>::back(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_i32_ref(this: *mut Self, __v: i32) {
        <base_SmallVector_fb147<i32, 2>>::base_push_back_T_935c9(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_696a6(this: *mut Self) {
        <base_SmallVector_fb147<i32, 2>>::base_pop_back_usize_7af63(&raw mut (*this).c, 1);
    }
}
