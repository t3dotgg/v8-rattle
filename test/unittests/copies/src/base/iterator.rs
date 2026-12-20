// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::deque::{__deque_iterator, eq, sub};
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter};
use crate::src::base::iterator::iterator_range;
use crate::src::wasm::wasm_debug::DebugSideTableEntry;

impl iterator_range<*mut i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { begin: std::ptr::null_mut::<i8>(), end: std::ptr::null_mut::<i8>() } }
}

impl iterator_range<__deque_iterator<i32, *mut i32, *mut *mut i32>> {
    #[inline]
    pub unsafe fn cbegin_i32(this: *const Self) -> __deque_iterator<i32, *mut i32, *mut *mut i32> { (*this).begin }

    #[inline]
    pub unsafe fn cend_i32(this: *const Self) -> __deque_iterator<i32, *mut i32, *mut *mut i32> { (*this).end }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { eq::<i32>(Self::cbegin_i32(this), Self::cend_i32(this)) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> isize { sub::<i32, 128>(Self::cend_i32(this), Self::cbegin_i32(this)) }
}

impl iterator_range<*mut i32> {
    /// Random Access iterators only.
    #[inline]
    pub unsafe fn index(this: *mut Self, n: isize) -> *mut i32 { (*this).begin().offset(n) }
}

impl iterator_range<__wrap_iter<*const DebugSideTableEntry>> {
    #[inline]
    pub unsafe fn size(self) -> isize { sub_wrap_iter::<DebugSideTableEntry>(self.cend(), self.cbegin()) }
}
