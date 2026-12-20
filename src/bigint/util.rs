// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/util.h

// "Generic" helper functions (not specific to BigInts).

/// Rounds up x to a multiple of y.
#[inline]
pub unsafe fn RoundUp(x: i32, y: i32) -> i32 { x.wrapping_add(y).wrapping_sub(1) & y.wrapping_neg() }

#[inline]
pub unsafe fn CountTrailingZeros(value: u32) -> i32 { value.trailing_zeros() as i32 }

#[inline]
pub unsafe fn IsPowerOfTwo(value: i32) -> bool { value > 0 && (value & value.wrapping_sub(1)) == 0 }
