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

use crate::lib::__utility::pair::pair_Tagged_String__i32;
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::stack::{
    __Cr_stack_State_3e492, __Cr_stack_State_7d893, stack_i32, stack_isize, stack_pair_Tagged_String__i32,
};
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

impl rt::Destroy for __Cr_stack_State_3e492 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_stack_State_3e492) { __Cr_stack_State_3e492::__Cr_dtor_1f129::<32, 32>(this) }
}

impl rt::Destroy for stack_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_i32) { stack_i32::__Cr_dtor_1f129::<128, 128>(this) }
}

impl rt::Destroy for stack_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_isize) { stack_isize::__Cr_dtor_1f129::<64, 64>(this) }
}

impl rt::Destroy for stack_pair_Tagged_String__i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_pair_Tagged_String__i32) {
        stack_pair_Tagged_String__i32::__Cr_dtor_1f129::<32, 32>(this)
    }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn new_deque_pair_Tagged_String__i32_ref(__c: *mut __Cr_deque_04573<pair_Tagged_String__i32>) -> Self {
        Self {
            c: __Cr_deque_04573::<pair_Tagged_String__i32>::new_deque_pair_Tagged_String__i32_ref(__c),
            _of: std::marker::PhantomData,
        }
    }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn __Cr_size_const_63596(this: *const Self) -> usize {
        __Cr_deque_04573::<i32>::size(&raw const (*this).c)
    }
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn emplace_Container(this: *mut Self, __args: *mut Container) -> *mut State {
        __Cr_deque_04573::<State>::emplace_back_Container(&raw mut (*this).c, __args)
    }
}
