//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/is_pointer_in_range.h

#[inline]
pub unsafe fn __is_pointer_in_range_i8_i16_0(__begin: *const i8, __end: *const i8, __ptr: *const i16) -> bool {
    __begin <= __ptr as *const i8 && (__ptr as *const i8) < __end
}
