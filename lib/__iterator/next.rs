// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::lib::__iterator::advance::{
    __Cr_advance_T_isize_65_16805, __Cr_advance_T_isize_65_2bbe3, __Cr_advance_T_isize_65_38d07,
    __Cr_advance_T_isize_65_85423, __Cr_advance_T_isize_65_9d151, __Cr_advance_T_isize_65_aa61f,
    __Cr_advance_T_isize_65_f86cd, __cpo_advance,
};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::__tree_const_iterator;
use crate::lib::list::__list_iterator;

#[inline]
pub unsafe fn __Cr_next_T_isize_28_ca4eb<T: Copy>(mut __x: *mut T, __n: isize) -> *mut T {
    __Cr_advance_T_isize_65_2bbe3::<T>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_92ef5<T: Copy>(mut __x: *const T, __n: isize) -> *const T {
    __Cr_advance_T_isize_65_16805::<T>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_3ffcf<T: Copy>(mut __x: __list_iterator<T>, __n: isize) -> __list_iterator<T> {
    __Cr_advance_T_isize_65_38d07::<T>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_3408b<T: Copy, U: Copy>(
    mut __x: __tree_const_iterator<T, *mut U>,
    __n: isize,
) -> __tree_const_iterator<T, *mut U> {
    __Cr_advance_T_isize_65_f86cd::<T, U>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_989f9<T: Copy>(mut __x: __wrap_iter<*mut T>, __n: isize) -> __wrap_iter<*mut T> {
    __Cr_advance_T_isize_65_85423::<T>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_0b063<T: Copy>(mut __x: __wrap_iter<*const T>, __n: isize) -> __wrap_iter<*const T> {
    __Cr_advance_T_isize_65_9d151::<T>(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_T_isize_28_aeee3<T: Copy>(
    mut __x: move_iterator<__wrap_iter<*mut T>>,
    __n: isize,
) -> move_iterator<__wrap_iter<*mut T>> {
    __Cr_advance_T_isize_65_aa61f::<T>(&raw mut __x, __n);
    __x
}

// [range.iter.op.next]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __next {
    pub _empty: u8,
}

impl __next {
    #[inline]
    pub unsafe fn call<T: Copy>(self, mut __x: *mut T, __bound_sentinel: *mut T) -> *mut T {
        __cpo_advance.call::<T>(&raw mut __x, __bound_sentinel);
        __x
    }
}

pub const __cpo_next: __next = __next { _empty: 0 };
