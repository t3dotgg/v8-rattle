// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::deque::{DequeIteratorI32Ref, eq, sub};
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter};
use crate::src::base::iterator::iterator_range;
use crate::src::wasm::wasm_debug::DebugSideTableEntry;

impl iterator_range<*mut i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { begin: std::ptr::null_mut::<i8>(), end: std::ptr::null_mut::<i8>() } }
}

impl iterator_range<DequeIteratorI32Ref> {
    #[inline]
    pub unsafe fn cbegin_i32(this: *const Self) -> DequeIteratorI32Ref { (*this).begin }

    #[inline]
    pub unsafe fn cend_i32(this: *const Self) -> DequeIteratorI32Ref { (*this).end }

    #[inline]
    pub unsafe fn empty_i32(this: *const Self) -> bool { eq::<i32>(Self::cbegin_i32(this), Self::cend_i32(this)) }

    #[inline]
    pub unsafe fn size_i32(this: *const Self) -> isize { sub::<i32, 128>(Self::cend_i32(this), Self::cbegin_i32(this)) }
}

impl iterator_range<*mut i32> {
    /// Random Access iterators only.
    #[inline]
    pub unsafe fn index(this: *mut Self, n: isize) -> *mut i32 { (*this).begin().offset(n) }
}

impl iterator_range<__wrap_iter<*const DebugSideTableEntry>> {
    #[inline]
    pub unsafe fn size_debug_side_table_entry(self) -> isize {
        sub_wrap_iter::<DebugSideTableEntry>(self.cend(), self.cbegin())
    }
}
