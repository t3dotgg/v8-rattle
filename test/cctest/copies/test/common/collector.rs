// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::test_::common::collector::Collector;

impl Collector<i8> {
    /// Total number of elements added to collector so far.
    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).size_ }
}
