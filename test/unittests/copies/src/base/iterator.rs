// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __Cr_op_sub_T_T_f510f, __deque_iterator_i32_i32_ptr_4e4a};
use crate::src::base::iterator::iterator_range;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry;

impl iterator_range<*mut i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { begin_: std::ptr::null_mut::<i8>(), end_: std::ptr::null_mut::<i8>() } }
}

impl iterator_range<__deque_iterator_i32_i32_ptr_4e4a> {
    #[inline]
    pub unsafe fn base_cbegin_const_54118(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).begin_ }

    #[inline]
    pub unsafe fn base_cend_const_a925f(this: *const Self) -> __deque_iterator_i32_i32_ptr_4e4a { (*this).end_ }

    #[inline]
    pub unsafe fn base_empty_const_3096b(this: *const Self) -> bool {
        __Cr_op_eq_T_T_4611b::<i32>(Self::base_cbegin_const_54118(this), Self::base_cend_const_a925f(this))
    }

    #[inline]
    pub unsafe fn base_size_const_a3fd7(this: *const Self) -> isize {
        __Cr_op_sub_T_T_f510f::<i32, 128>(Self::base_cend_const_a925f(this), Self::base_cbegin_const_54118(this))
    }
}

impl iterator_range<*mut i32> {
    /// Random Access iterators only.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: isize) -> *mut i32 { (*this).base_begin_const_9c209().offset(n) }
}

impl iterator_range<__wrap_iter<*const DebugSideTable_Entry>> {
    #[inline]
    pub unsafe fn base_size_const_75224(self) -> isize {
        __Cr_op_sub_T_T_218_d2053::<DebugSideTable_Entry>(self.base_cend_const_67a27(), self.base_cbegin_const_e53cf())
    }
}
