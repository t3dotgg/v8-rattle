// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/is_sufficiently_aligned.h

/// Clang knows that a reference to a `_Tp` is aligned as the type is, so it never tests this in `std::atomic_ref`.
#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_1_i8(__ptr: *mut i8) -> bool {
    1usize <= align_of::<i8>() || __ptr as usize % 1usize == 0
}
