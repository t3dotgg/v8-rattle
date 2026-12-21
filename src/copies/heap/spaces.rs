// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces-inl.h, src/heap/spaces.h

use crate::src::heap::spaces::{ConstLargePageIterator, ConstPageIterator};
use rt::{Place as _, Ptr, Text as _};

impl ConstPageIterator {
    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool { rhs.p == self.p }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn inc_normal_page_const(&self) -> Ptr<Self> {
        self.m().p = self.p.next_page();
        self.p()
    }

    #[inline]
    pub unsafe fn inc_normal_page(&self) -> Ptr<Self> {
        self.m().p = self.p.next_page_mut();
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc_normal_page(&self, p1: i32) -> Self {
        let tmp = *self;
        self.inc_normal_page();
        tmp
    }
}

impl ConstLargePageIterator {
    #[inline]
    pub unsafe fn inc_large_page_const(&self) -> Ptr<Self> {
        self.m().p = self.p.next_page();
        self.p()
    }

    #[inline]
    pub unsafe fn inc_large_page(&self) -> Ptr<Self> {
        self.m().p = self.p.next_page_mut();
        self.p()
    }
}
