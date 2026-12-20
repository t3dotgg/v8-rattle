//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__utility::pair::{__Cr_op_eq_T_T_441_422bd, pair};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __equal_to {
    pub _empty: u8,
}

impl __equal_to {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_26_4612f(self, __x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
        __Cr_op_eq_T_T_441_422bd(__x, __y)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_26_0c271<T: Copy>(self, __x: *mut T, __y: *mut T) -> bool { __x == __y }
}

/// The definition is required because __less is part of the ABI, but it's empty
/// because all comparisons should be transparent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___less_a4035<_T1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_T1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___less_9257e {
    pub _empty: u8,
}

impl __Cr___less_9257e {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_42_094b9<T: Copy>(self, __lhs: *const T, __rhs: *const T) -> bool {
        __lhs < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_42_04827<T: Copy>(self, __lhs: *mut T, __rhs: *const T) -> bool {
        (__lhs as *const T) < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_42_b2825<T: Copy>(self, __lhs: *mut T, __rhs: *mut T) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_42_33d6d(self, __lhs: i32, __rhs: i32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_42_177b5(self, __lhs: u8, __rhs: u8) -> bool { __lhs < __rhs }
}
