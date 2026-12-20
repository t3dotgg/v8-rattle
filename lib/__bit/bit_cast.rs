// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_cast.h

#[inline]
pub unsafe fn __Cr_bit_cast_T_34_6f73d<_FromType: Copy, _ToType: Copy>(__from: *const _FromType) -> _ToType {
    rt::bit_cast(*__from)
}

#[inline]
pub unsafe fn __Cr_bit_cast_T_34_bdc0d<_ToType: Copy>(__from: *const _ToType) -> _ToType { *__from }
