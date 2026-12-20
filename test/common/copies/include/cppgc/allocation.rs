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

impl MakeGarbageCollectedTrait<DevToolsSession> {
    #[inline]
    pub unsafe fn call_i32_ref(
        handle: *mut AllocationHandle,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut shared_ptr<V8InspectorChannel>,
    ) -> *mut DevToolsSession {
        let memory = MakeGarbageCollectedTraitBase::<DevToolsSession>::allocate::<
            AllocationDispatcher<DevToolsSession, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<DevToolsSession>());
        let object = memory as *mut DevToolsSession;
        DevToolsSession::construct(object, *args, *args_2, <shared_ptr<V8InspectorChannel>>::new_move(args_3));
        MakeGarbageCollectedTraitBase::<DevToolsSession>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}
