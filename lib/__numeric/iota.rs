// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/iota.h

#[inline]
pub unsafe fn iota_i32_ptr_i32(mut __first: *mut i32, __last: *mut i32, mut __value: i32) {
    while __first != __last {
        *__first = __value;
        __first = __first.add(1);
        __value = __value.wrapping_add(1);
    }
}
