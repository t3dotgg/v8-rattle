// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::lib::__ostream::basic_ostream::ostream;

#[inline(always)]
pub unsafe fn bit_cast_f64_usize(source: *const usize) -> f64 {
    crate::lib::__bit::bit_cast::bit_cast_f64_usize(source)
}

#[inline(always)]
pub unsafe fn bit_cast_i32_u32(source: *const u32) -> i32 { crate::lib::__bit::bit_cast::bit_cast_i32_u32(source) }

#[inline(always)]
pub unsafe fn bit_cast_isize_usize(source: *const usize) -> isize {
    crate::lib::__bit::bit_cast::bit_cast_isize_usize(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_i32(source: *const i32) -> u32 { crate::lib::__bit::bit_cast::bit_cast_u32_i32(source) }

#[inline(always)]
pub unsafe fn bit_cast_usize_f64(source: *const f64) -> usize {
    crate::lib::__bit::bit_cast::bit_cast_usize_f64(source)
}

#[inline(always)]
pub unsafe fn bit_cast_usize_isize(source: *const isize) -> usize {
    crate::lib::__bit::bit_cast::bit_cast_usize_isize(source)
}

// The USE(x, ...) template is used to silence C++ compiler warnings
// issued for (yet) unused variables (typically parameters).
// The arguments are guaranteed to be evaluated from left to right.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Use {
    pub _empty: u8,
}

impl Use {
    #[inline]
    pub unsafe fn new_bool(p1: *mut bool) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ostream_ref(p1: *mut ostream) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_usize(p1: *mut usize) -> Self { Self { _empty: 0 } }
}

// Make a uint64 from two uint32_t halves.
#[inline]
pub unsafe fn make_uint64(high: u32, low: u32) -> usize { ((high as usize) << 32).wrapping_add(low as usize) }

// Return the largest multiple of m which is <= x.
#[inline]
pub unsafe fn RoundDown_usize(x: usize, m: isize) -> usize { x & m.wrapping_neg() as usize }

// Return the smallest multiple of m which is >= x.
#[inline]
pub unsafe fn RoundUp_usize(x: usize, m: isize) -> usize {
    RoundDown_usize(x.wrapping_add(m.wrapping_sub(1) as usize), m)
}

#[inline]
pub unsafe fn IsAligned_usize_usize(value: usize, alignment: usize) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn AlignedAddress_void(address: *mut rt::c_void, alignment: usize) -> *mut rt::c_void {
    RoundDown_usize(address as usize, alignment as isize) as *mut rt::c_void
}
