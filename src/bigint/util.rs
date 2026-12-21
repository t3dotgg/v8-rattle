// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/util.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// "Generic" helper functions (not specific to BigInts).

/// Rounds up x to a multiple of y.
#[inline]
pub unsafe fn round_up(x: i32, y: i32) -> i32 { x.wrapping_add(y).wrapping_sub(1) & y.wrapping_neg() }

#[inline]
pub unsafe fn count_trailing_zeros(value: u32) -> i32 { value.trailing_zeros() as i32 }

#[inline]
pub unsafe fn is_power_of_two(value: i32) -> bool { value > 0 && (value & (value - 1)) == 0 }
