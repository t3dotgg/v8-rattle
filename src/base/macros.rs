// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::lib::bit;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "v8")]
use crate::src::copies::base::macros::{
    round_down_1048576, round_down_16, round_down_2, round_down_4294967296, round_down_64_usize, round_down_8,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::TNode;

// The arraysize(arr) macro returns the # of elements in an array arr.
// The expression is a compile-time constant, and therefore can be
// used in defining new arrays, for example.  If you use arraysize on
// a pointer by mistake, you will get a compile-time error.
macro_rules! arraysize {
    ($array:expr) => {
        rt::len($array.p())
    };
}
pub(crate) use arraysize;

macro_rules! arraysize_2 {
    ($array:expr) => {
        rt::len($array.p()) as i32
    };
}
pub(crate) use arraysize_2;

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
pub unsafe fn bit_cast<Dest: Copy, Source: Copy>(source: Ptr<Source>) -> Dest { bit::bit_cast(source) }

#[inline(always)]
pub unsafe fn bit_cast_2<Dest: Copy>(source: Ptr<Dest>) -> Dest { bit::bit_cast_2(source) }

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
    pub unsafe fn new<T: Copy>(p1: Ptr<T>) -> Self { Self { _empty: 0 } }
}

macro_rules! use_ {
    ($a:expr) => {
        let unused_tmp_array_for_use_macro: [crate::src::base::macros::Use; 1] = [$a];
    };
    ($a:expr, $a_2:expr) => {{
        let unused_tmp_array_for_use_macro: [crate::src::base::macros::Use; 2] = [$a, $a_2];
    }};
}
pub(crate) use use_;

macro_rules! use_2 {
    ($a:expr) => {{
        let unused_tmp_array_for_use_macro: [crate::src::base::macros::Use; 1] = [$a];
    }};
}
pub(crate) use use_2;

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
pub unsafe fn round_down_usize(x: usize, m: isize) -> usize {
    // m must be a power of two.
    // DCHECK(m != 0 && ((m & (m - 1)) == 0));
    x & m.wrapping_neg() as usize
}

#[inline]
pub unsafe fn round_down<const N: i32>(x: i32) -> i32 {
    // m must be a power of two.
    x & N
}

#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<1048576>: round_down(x: Self) -> Self = round_down_1048576);
#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<16>: round_down(x: Self) -> Self = round_down_16);
#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<2>: round_down(x: Self) -> Self = round_down_2);
#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<4294967296>: round_down(x: Self) -> Self = round_down_4294967296);
#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<64>: round_down(x: Self) -> Self = round_down_64_usize);
#[cfg(feature = "v8")]
rt::forward!(usize as RoundDown<8>: round_down(x: Self) -> Self = round_down_8);

/// Return the smallest multiple of m which is >= x.
#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up_usize(x: usize, m: isize) -> usize {
    round_down_usize(x.wrapping_add(m.wrapping_sub(1) as usize), m)
}

pub trait RoundDown<const M: isize>: Sized {
    unsafe fn round_down(x: usize) -> usize;
}

#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up<const M: isize>(x: usize) -> usize
where
    usize: RoundDown<M>,
{
    <usize as RoundDown<M>>::round_down(x.wrapping_add((M - 1) as usize))
}

#[inline]
// DCHECK_GE(x, 0);
// DCHECK_GE(std::numeric_limits<T>::max() - x, m - 1);  // Overflow check.
pub unsafe fn round_up_i32<const M: isize, const N: i32>(x: i32) -> i32 {
    round_down::<N>((x as isize).wrapping_add(M - 1) as i32)
}

#[inline]
pub unsafe fn is_aligned(value: usize, alignment: usize) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn aligned_address(address: Ptr<rt::c_void>, alignment: usize) -> Ptr<rt::c_void> {
    Ptr::new(round_down_usize(address.raw() as usize, alignment as isize) as *mut rt::c_void)
}
