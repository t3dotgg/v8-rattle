// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::deque::{__deque_iterator, eq, sub};
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter};
use crate::src::base::iterator::iterator_range;
use crate::src::wasm::wasm_debug::DebugSideTableEntry;
use rt::{Place as _, Ptr, Text as _};

impl iterator_range<Ptr<i8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { begin: Ptr::null(), end: Ptr::null() } }
}

impl iterator_range<__deque_iterator<i32>> {
    #[inline]
    pub unsafe fn cbegin_i32(&self) -> __deque_iterator<i32> { self.begin }

    #[inline]
    pub unsafe fn cend_i32(&self) -> __deque_iterator<i32> { self.end }

    #[inline]
    pub unsafe fn empty(&self) -> bool { eq(self.cbegin_i32(), self.cend_i32()) }

    #[inline]
    pub unsafe fn size(&self) -> isize { sub::<_, 128>(self.cend_i32(), self.cbegin_i32()) }
}

impl iterator_range<Ptr<i32>> {
    /// Random Access iterators only.
    #[inline]
    pub unsafe fn index(&self, n: isize) -> Ptr<i32> { self.begin_2().offset(n) }
}

impl iterator_range<__wrap_iter<Ptr<DebugSideTableEntry>>> {
    #[inline]
    pub unsafe fn size(self) -> isize { sub_wrap_iter(self.cend(), self.cbegin()) }
}
