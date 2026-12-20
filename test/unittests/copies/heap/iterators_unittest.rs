// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/iterators-unittest.cc

use crate::src::base::logging::check;
use crate::src::heap::read_only_heap::ReadOnlyHeapObjectIterator;

pub unsafe fn test_iterator(mut it: ReadOnlyHeapObjectIterator) {
    while !ReadOnlyHeapObjectIterator::next(&raw mut it).is_null() {}
    for _ in 0..20i32 {
        check!(ReadOnlyHeapObjectIterator::next(&raw mut it).is_null(), c"it.Next().is_null()");
    }
}
