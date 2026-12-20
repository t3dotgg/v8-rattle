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
pub unsafe fn __is_sufficiently_aligned_1_u8(__ptr: *mut u8) -> bool {
    1usize <= align_of::<u8>() || __ptr as usize % 1usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_2_u16(__ptr: *mut u16) -> bool {
    2usize <= align_of::<u16>() || __ptr as usize % 2usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_4_i32(__ptr: *mut i32) -> bool {
    4usize <= align_of::<i32>() || __ptr as usize % 4usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_4_u32(__ptr: *mut u32) -> bool {
    4usize <= align_of::<u32>() || __ptr as usize % 4usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_8_isize(__ptr: *mut isize) -> bool {
    8usize <= align_of::<isize>() || __ptr as usize % 8usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_8_usize(__ptr: *mut usize) -> bool {
    8usize <= align_of::<usize>() || __ptr as usize % 8usize == 0
}
