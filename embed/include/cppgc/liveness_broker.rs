// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h
// What libv8.so has in another form than include/cppgc/liveness_broker.rs, or alone.

use super::*;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::src::execution::microtask_queue;

impl LivenessBroker {
    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member<T: Copy>(
        this: *const Self,
        weak_member: *const BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool
    where
        Self: IsHeapObjectAlive<T>,
    {
        <Self as IsHeapObjectAlive<T>>::is_heap_object_alive(
            this,
            <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }
}

rt::forward!(LivenessBroker as IsHeapObjectAlive<MicrotaskQueue>: is_heap_object_alive(this: *const Self, object: *const MicrotaskQueue) -> bool = Self::is_heap_object_alive_microtask_queue::<MicrotaskQueue>);

rt::forward!(LivenessBroker as IsHeapObjectAlive<microtask_queue::MicrotaskQueue>: is_heap_object_alive(this: *const Self, object: *const microtask_queue::MicrotaskQueue) -> bool = Self::is_heap_object_alive_microtask_queue::<microtask_queue::MicrotaskQueue>);

pub trait IsHeapObjectAlive<T>: Sized {
    unsafe fn is_heap_object_alive(this: *const LivenessBroker, object: *const T) -> bool;
}
