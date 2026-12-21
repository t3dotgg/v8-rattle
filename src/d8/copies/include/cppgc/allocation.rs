// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::include::v8_isolate::Isolate;
use crate::src::d8::d8_console::D8Console;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTrait<D8Console> {
    #[inline]
    pub unsafe fn call_isolate_ref(handle: Ptr<AllocationHandle>, args: Ptr<Ptr<Isolate>>) -> Ptr<D8Console> {
        let memory = MakeGarbageCollectedTraitBase::<D8Console>::allocate::<
            AllocationDispatcher<D8Console, { CanContainMixins::Yes as i32 }>,
            0,
        >(handle, size_of::<D8Console>());
        let object = memory.cast::<D8Console>();
        object.construct(*args);
        MakeGarbageCollectedTraitBase::<D8Console>::mark_object_as_fully_constructed(object.cast());
        object
    }
}
