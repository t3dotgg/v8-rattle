// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_first_of.h

#[inline]
pub unsafe fn __find_first_of_ce_const_i8_ptr_const_i8_ptr_fn_ref(
    mut __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
    __pred: Option<unsafe fn(i8, i8) -> bool>,
) -> *const i8 {
    while __first1 != __last1 {
        let mut j = __first2;
        while j != __last2 {
            if rt::known(__pred)(*__first1, *j) {
                return __first1;
            }
            j = j.add(1);
        }
        __first1 = __first1.add(1);
    }
    __last1
}

#[inline]
pub unsafe fn __find_first_of_ce_const_i32_ptr_dfb5(
    mut __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    __last2: *const i32,
    __pred: Option<unsafe fn(i32, i32) -> bool>,
) -> *const i32 {
    while __first1 != __last1 {
        let mut j = __first2;
        while j != __last2 {
            if rt::known(__pred)(*__first1, *j) {
                return __first1;
            }
            j = j.add(1);
        }
        __first1 = __first1.add(1);
    }
    __last1
}
