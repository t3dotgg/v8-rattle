// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelperPtr};
use crate::src::utils::locked_queue::{LockedQueue, LockedQueueNode};
use rt::{Place as _, Ptr, Text as _};

/// Simple lock-based unbounded size queue (multi producer; multi consumer) based
/// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
/// Algorithms" by M. Scott and M. Michael.
/// See:
/// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
impl rt::Destroy for LockedQueue<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockedQueue<i32>) { LockedQueue::<i32>::destroy_2(&*this) }
}

impl LockedQueueNode<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: 0,
            next: AtomicValue::<Ptr<LockedQueueNode<i32>>>::new::<AtomicValueCastHelperPtr<Ptr<LockedQueueNode<i32>>>>(
                Ptr::null(),
            ),
        }
    }
}
