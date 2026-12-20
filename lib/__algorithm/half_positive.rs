//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/half_positive.h

// Perform division by two quickly for positive integers (llvm.org/PR39129)

#[inline]
pub unsafe fn __half_positive(__value: isize) -> isize { (__value as usize / 2) as isize }
