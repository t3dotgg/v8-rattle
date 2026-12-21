// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTrait<Rope> {
    #[inline]
    pub unsafe fn call_i8_rope_ptr(
        handle: Ptr<AllocationHandle>,
        args: Ptr<[i8; 7]>,
        args_2: Ptr<Ptr<Rope>>,
    ) -> Ptr<Rope> {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            AllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: Ptr<Rope> = {
            let p = memory.cast::<Rope>();
            rt::scoped!(string, t = string::with_value(args.cast(), rt::zeroed!(allocator<i8>)));
            p.construct(t.p(), *args_2);
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object.cast());
        object
    }

    #[inline]
    pub unsafe fn call_i8_rope(handle: Ptr<AllocationHandle>, args: Ptr<[i8; 7]>) -> Ptr<Rope> {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::allocate::<
            AllocationDispatcher<Rope, { CanContainMixins::No as i32 }>,
            0,
        >(handle, size_of::<Rope>());
        let object: Ptr<Rope> = {
            let p = memory.cast::<Rope>();
            rt::scoped!(string, t = string::with_value(args.cast(), rt::zeroed!(allocator<i8>)));
            p.construct(t.p(), Ptr::null());
            p
        };
        MakeGarbageCollectedTraitBase::<Rope>::mark_object_as_fully_constructed(object.cast());
        object
    }
}
