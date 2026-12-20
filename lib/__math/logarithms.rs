//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/logarithms.h

use crate::imports::{log10, log1pf, logf};

// log

#[inline]
pub unsafe fn log(__x: f32) -> f32 { logf(__x) }

#[inline]
pub unsafe fn log_usize_0(__x: usize) -> f64 { crate::imports::log(__x as f64) }

#[inline]
pub unsafe fn log10_u32_0(__x: u32) -> f64 { log10(__x as f64) }

// log1p

#[inline]
pub unsafe fn log1p(__x: f32) -> f32 { log1pf(__x) }
