// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::lib::__bit::bit_cast::{__Cr_bit_cast_T_34_6f73d, __Cr_bit_cast_T_34_bdc0d};
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;

// -- Copied from chromium's "base/bit_cast.h", but uses `std::bit_cast` instead
// of `__builtin_bit_cast`.
//
// This is an equivalent to C++20's std::bit_cast<>(), but with additional
// warnings. It morally does what `*reinterpret_cast<Dest*>(&source)` does, but
// the cast/deref pair is undefined behavior, while bit_cast<>() isn't.
//
// This is not a magic "get out of UB free" card. This must only be used on
// values, not on references or pointers. For pointers, use
// reinterpret_cast<>(), or static_cast<>() when casting between void* and other
// pointers, and then look at https://eel.is/c++draft/basic.lval#11 as that's
// probably UB also.

#[inline(always)]
pub unsafe fn base_bit_cast_T_144_2b5b3<Source: Copy, Dest: Copy>(source: *const Source) -> Dest {
    __Cr_bit_cast_T_34_6f73d::<Source, Dest>(source)
}

#[inline(always)]
pub unsafe fn base_bit_cast_T_144_78137<Dest: Copy>(source: *const Dest) -> Dest {
    __Cr_bit_cast_T_34_bdc0d::<Dest>(source)
}

/// The USE(x, ...) template is used to silence C++ compiler warnings
/// issued for (yet) unused variables (typically parameters).
/// The arguments are guaranteed to be evaluated from left to right.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Use {
    pub _empty: u8,
}

impl Use {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new<T: Copy>(p1: *mut T) -> Self { Self { _empty: 0 } }
}

/// implicit_cast<A>(x) triggers an implicit cast from {x} to type {A}. This is
/// useful in situations where static_cast<A>(x) would do too much.
/// Only use this for cheap-to-copy types, or use move semantics explicitly.
#[cfg(feature = "builtins")]
#[inline(always)]
pub unsafe fn implicit_cast<T: Copy>(x: TNode<T>) -> TNode<T> { x }

// Define our own macros for writing 64-bit constants.  This is less fragile
// than defining __STDC_CONSTANT_MACROS before including <stdint.h>, and it
// works on compilers that don't have it (like MSVC).

// ptrdiff_t is 't' according to the standard, but MSVC uses 'I'.

// Fix for Mac OS X defining uintptr_t as "unsigned long":

/// Make a uint64 from two uint32_t halves.
#[inline]
pub unsafe fn make_uint64(high: u32, low: u32) -> usize { ((high as usize) << 32).wrapping_add(low as usize) }

/// Return the largest multiple of m which is <= x.
#[inline]
pub unsafe fn RoundDown_usize(x: usize, m: isize) -> usize {
    // m must be a power of two.
    x & m.wrapping_neg() as usize
}

#[inline]
pub unsafe fn RoundDown<const N: i32>(x: i32) -> i32 {
    // m must be a power of two.
    x & N
}

/// Return the smallest multiple of m which is >= x.
#[inline]
pub unsafe fn RoundUp_usize(x: usize, m: isize) -> usize {
    RoundDown_usize(x.wrapping_add(m.wrapping_sub(1) as usize), m)
}

#[inline]
pub unsafe fn RoundUp<const N: i32, const M: isize>(x: i32) -> i32 { RoundDown::<N>(x.wrapping_add((M - 1) as i32)) }

#[inline]
pub unsafe fn IsAligned_usize_usize(value: usize, alignment: usize) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn AlignedAddress_void(address: *mut rt::c_void, alignment: usize) -> *mut rt::c_void {
    RoundDown_usize(address as usize, alignment as isize) as *mut rt::c_void
}
