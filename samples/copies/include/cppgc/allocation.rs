// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::samples::copies::include::cppgc::internal::gc_info::GCInfoTrait_Rope;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Rope_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Rope_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Rope::Index())
    }
}

// *
// Base trait that provides utilities for advancers users that have custom
// allocation needs (e.g., overriding size). It's expected that users override
// MakeGarbageCollectedTrait (see below) and inherit from
// MakeGarbageCollectedTraitBase and make use of the low-level primitives
// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Rope {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_Rope {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Rope_void_8_0::Invoke(handle, size)
    }

    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

// *
// Default trait class that specifies how to construct an object of type T.
// Advanced users may override how an object is constructed using the utilities
// that are provided through MakeGarbageCollectedTraitBase.
//
// Any trait overriding construction must
// - allocate through `MakeGarbageCollectedTraitBase<T>::Allocate`;
// - mark the object as fully constructed using
//  `MakeGarbageCollectedTraitBase<T>::MarkObjectAsFullyConstructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Rope {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_Rope {
    #[inline]
    pub unsafe fn Call_i8_array_ref_Rope_ptr(
        handle: *mut AllocationHandle,
        args: *const [i8; 7],
        args_3: *mut *mut Rope,
    ) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase_Rope::Allocate(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t_2, string);
            let p_1 = memory as *mut Rope;
            string::ctor_0(t_2.p(), args as *const i8, rt::zeroed!(allocator_i8));
            Rope::ctor(p_1, t_2.live(), *args_3);
            p_1
        };
        MakeGarbageCollectedTraitBase_Rope::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_i8_array_ref(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase_Rope::Allocate(handle, size_of::<Rope>());
        let object: *mut Rope = {
            rt::temp!(t_2, string);
            let p_1 = memory as *mut Rope;
            string::ctor_0(t_2.p(), args as *const i8, rt::zeroed!(allocator_i8));
            Rope::ctor(p_1, t_2.live(), std::ptr::null_mut::<Rope>());
            p_1
        };
        MakeGarbageCollectedTraitBase_Rope::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected.
//
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_Rope_i8_array_ref_Rope_ptr(
    handle: *mut AllocationHandle,
    args: *const [i8; 7],
    args_3: *mut *mut Rope,
) -> *mut Rope {
    let object = MakeGarbageCollectedTrait_Rope::Call_i8_array_ref_Rope_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Rope_i8_array_ref(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
    let object = MakeGarbageCollectedTrait_Rope::Call_i8_array_ref(handle, args);
    object
}
