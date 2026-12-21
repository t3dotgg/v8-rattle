// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::include::v8_inspector::V8InspectorChannel;
use crate::lib::memory::shared_ptr;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::inspector::devtools_session::DevToolsSession;
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTrait<DevToolsSession> {
    #[inline]
    pub unsafe fn call_i32(
        handle: Ptr<AllocationHandle>,
        args: Ptr<i32>,
        args_2: Ptr<i32>,
        args_3: Ptr<shared_ptr<V8InspectorChannel>>,
    ) -> Ptr<DevToolsSession> {
        let memory = MakeGarbageCollectedTraitBase::<DevToolsSession>::allocate::<
            AllocationDispatcher<DevToolsSession, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<DevToolsSession>());
        let object = memory.cast::<DevToolsSession>();
        object.construct(*args, *args_2, shared_ptr::new_move(args_3));
        MakeGarbageCollectedTraitBase::<DevToolsSession>::mark_object_as_fully_constructed(object.cast());
        object
    }
}
