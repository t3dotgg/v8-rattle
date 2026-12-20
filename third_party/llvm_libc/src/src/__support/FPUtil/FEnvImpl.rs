//===-- Floating point environment manipulation functions -------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/FEnvImpl.h

#[inline]
pub unsafe fn clear_except_if_required(excepts: i32) -> i32 { 0 }

#[inline]
pub unsafe fn raise_except_if_required(excepts: i32) -> i32 { 0 }

#[inline]
pub unsafe fn set_errno_if_required(err: i32) {}

#[inline]
pub unsafe fn raise_underflow_except_if_required_f64() { raise_except_if_required(0x10 | 0x20); }
