// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn unsigned_i16(value: i16) -> u16 { value as u16 }

#[inline]
pub unsafe fn unsigned_i8(value: i8) -> u8 { value as u8 }

/// count_trailing_zeros(value) returns the number of zero bits preceding the
/// least significant 1 bit in |value| if |value| is non-zero, otherwise it
/// returns {sizeof(T) * 8}.
/// See count_trailing_zeros_non_zero for an optimized version for the case that
/// |value| is guaranteed to be non-zero.
#[inline]
pub unsafe fn count_trailing_zeros(value: u16) -> u32 { value.trailing_zeros() }
