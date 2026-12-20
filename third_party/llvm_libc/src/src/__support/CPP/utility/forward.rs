//===-- forward utility -----------------------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/utility/forward.h

// forward
#[inline]
pub unsafe fn forward_f64_ref(value: *const f64) -> *const f64 { value }

#[inline]
pub unsafe fn forward_f64(value: *mut f64) -> *mut f64 { value }
