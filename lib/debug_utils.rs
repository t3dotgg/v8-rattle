//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__debug_utils/randomize_range.h

use crate::lib::iterator::__wrap_iter;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __debug_randomize_range(__first: __wrap_iter<Ptr<f64>>, __last: __wrap_iter<Ptr<f64>>) {}
