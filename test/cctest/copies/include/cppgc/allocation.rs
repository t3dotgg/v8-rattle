// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::include::v8_isolate::Isolate;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTrait<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn call_isolate_ref(
        handle: Ptr<AllocationHandle>,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Ptr<TestGarbagedCollectedData>>,
    ) -> Ptr<GCedWithCppHeapExternalJSRef> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::allocate::<
            AllocationDispatcher<GCedWithCppHeapExternalJSRef, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<GCedWithCppHeapExternalJSRef>());
        let object = memory.cast::<GCedWithCppHeapExternalJSRef>();
        object.construct(*args, *args_2);
        MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::mark_object_as_fully_constructed(object.cast());
        object
    }
}
