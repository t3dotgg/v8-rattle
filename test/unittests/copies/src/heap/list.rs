// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::src::heap::list::List;
use crate::test_::unittests::heap::list_unittest::TestChunk;

impl List<TestChunk> {
    #[inline]
    pub unsafe fn contains(this: *const Self, element: *const TestChunk) -> bool {
        let mut it = (*this).front as *const TestChunk;
        while !it.is_null() {
            if it == element {
                return true;
            }
            it = (*TestChunk::list_node_const(it)).next_const();
        }
        false
    }
}
