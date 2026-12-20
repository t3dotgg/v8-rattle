//===-- Portable optimization macros ----------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
// This header file defines portable macros for performance optimization.
//
// From third_party/llvm-libc/src/src/__support/macros/optimization.h

#[inline(always)]
pub unsafe fn expects_bool_condition_bool(value: bool) -> bool { value }
