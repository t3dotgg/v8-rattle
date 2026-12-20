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
pub unsafe fn __find_first_of_ce<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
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
