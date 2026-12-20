// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/worklist.h

use crate::src::heap::base::worklist::{SegmentBase, Worklist, WorklistLocal};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;

impl Worklist<*mut SomeObject, 64> {
    pub const MIN_SEGMENT_SIZE: i32 = 64;
}

impl WorklistLocal<*mut SomeObject, 64> {
    pub unsafe fn clear(this: *mut Self) {
        SegmentBase::clear((*this).push_segment);
        SegmentBase::clear((*this).pop_segment);
    }
}
