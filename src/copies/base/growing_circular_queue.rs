// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::src::base::growing_circular_queue::GrowingCircularQueue;
use crate::src::heap::heap::StrongRootAllocatorUsize;

pub const INITIAL_CAPACITY: usize = 4;

impl GrowingCircularQueue<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head.is_null() }
}
