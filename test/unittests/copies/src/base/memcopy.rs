// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memcopy.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};

/// Helper to replicate an integral `value` across all bytes of a uintptr_t word.
#[inline]
pub unsafe fn replicate_value_word_i32(value: i32) -> usize {
    let multiplier: usize = usize::MAX / u32::MAX as usize;
    (value as u32 as usize).wrapping_mul(multiplier)
}

#[inline]
pub unsafe fn replicate_value_word_i8(value: i8) -> usize {
    let multiplier: usize = usize::MAX / u8::MAX as usize;
    (value as u8 as usize).wrapping_mul(multiplier)
}

#[inline]
pub unsafe fn replicate_value_word_u8(value: u8) -> usize {
    let multiplier: usize = usize::MAX / u8::MAX as usize;
    (value as usize).wrapping_mul(multiplier)
}

#[inline]
pub unsafe fn replicate_value_word_u16(value: u16) -> usize {
    let multiplier: usize = usize::MAX / u16::MAX as usize;
    (value as usize).wrapping_mul(multiplier)
}

/// Fills `destination` with `count` `value`s.
#[inline(always)]
pub unsafe fn relaxed_memset(destination: *mut usize, value: usize, count: usize) {
    for i in 0..count {
        atomic_ref::new::<8>(destination.add(i)).base.store(value, MEMORY_ORDER_RELAXED);
    }
}
