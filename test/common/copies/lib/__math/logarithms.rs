//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/logarithms.h

use crate::imports::{log10, log2};

#[inline]
pub unsafe fn log10_usize_0(__x: usize) -> f64 { log10(__x as f64) }

#[inline]
pub unsafe fn log2_i32_0(__x: i32) -> f64 { log2(__x as f64) }
