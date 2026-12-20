// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
    MakeGarbageCollectedTraitInternalAllocationDispatcher,
};
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;

impl MakeGarbageCollectedTrait<Rope> {
    #[inline]
    pub unsafe fn call_rope_ptr(
        handle: *mut AllocationHandle,
        args: *const [i8; 7],
        args_3: *mut *mut Rope,
    ) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t, basic_string<i8>);
            let p = memory as *mut Rope;
            <basic_string<i8>>::construct_with_s(t.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::construct(p, t.live(), *args_3);
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_rope(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t, basic_string<i8>);
            let p = memory as *mut Rope;
            <basic_string<i8>>::construct_with_s(t.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::construct(p, t.live(), std::ptr::null_mut::<Rope>());
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}
