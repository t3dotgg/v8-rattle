//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__iterator::iter_move::{__fn, iter_move};
#[cfg(feature = "v8")]
use crate::lib::__iterator::advance::{__advance, advance};
#[cfg(feature = "v8")]
use crate::lib::__iterator::distance::{__distance, distance};
#[cfg(feature = "v8")]
use crate::lib::__iterator::iter_swap::iter_swap;
#[cfg(feature = "v8")]
use crate::lib::__iterator::next::{__next, next};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IterOps__RangeAlgPolicy {
    pub _empty: u8,
}

impl _IterOps__RangeAlgPolicy {
    #[cfg(feature = "v8")]
    pub const advance: __advance = advance;

    #[cfg(feature = "v8")]
    pub const distance: __distance = distance;

    pub const __iter_move: __fn = iter_move;

    #[cfg(feature = "v8")]
    pub const iter_swap: crate::lib::__iterator::iter_swap::__fn = iter_swap;

    #[cfg(feature = "v8")]
    pub const next: __next = next;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IterOps__ClassicAlgPolicy {
    pub _empty: u8,
}

impl _IterOps__ClassicAlgPolicy {
    // next
    #[inline]
    pub unsafe fn __Cr_next_const_i8_ptr_i8_ptr_i8_ptr_143_8654e(p1: *const i8, __last: *const i8) -> *const i8 {
        __last
    }

    #[inline]
    pub unsafe fn next_const_i32_ptr(p1: *const i32, __last: *const i32) -> *const i32 { __last }
}
