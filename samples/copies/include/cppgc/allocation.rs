// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use std::ptr;
use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;

impl MakeGarbageCollectedTrait<Rope> {
    #[inline]
    pub unsafe fn call_rope_ptr(
        handle: *mut AllocationHandle,
        args: *const [i8; 7],
        args_2: *mut *mut Rope,
    ) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            AllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t, string);
            let p = memory as *mut Rope;
            *t.p() = string::with_value(args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::construct(p, t.live(), *args_2);
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn call_rope(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            AllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t, string);
            let p = memory as *mut Rope;
            *t.p() = string::with_value(args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::construct(p, t.live(), ptr::null_mut());
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object as *const rt::c_void);
        object
    }
}
