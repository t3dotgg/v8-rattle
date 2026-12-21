// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTrait<Holder> {
    #[inline]
    pub unsafe fn call_g_ced_with_mixin_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<GCedWithMixin>>,
    ) -> Ptr<Holder> {
        let memory = MakeGarbageCollectedTraitBase::<Holder>::allocate::<
            AllocationDispatcher<Holder, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Holder>());
        let object = memory.cast::<Holder>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<Holder>::mark_object_as_fully_constructed(object.cast());
        object
    }
}
