// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces.h

use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;

impl PageIteratorImpl<NormalPage> {
    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool { rhs.p == self.p }
}
