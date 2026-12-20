// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
use crate::test_::benchmarks::cpp::copies::include::cppgc::internal::gc_info::{
    GCInfoTrait_ManagedGlobalWrappable, GCInfoTrait_ManagedWrappableValue,
};

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedGlobalWrappable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedWrappableValue_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedGlobalWrappable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ManagedGlobalWrappable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedWrappableValue_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ManagedWrappableValue::Index())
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
pub struct MakeGarbageCollectedTraitBase_ManagedGlobalWrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ManagedWrappableValue {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_ManagedGlobalWrappable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedGlobalWrappable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ManagedWrappableValue {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ManagedWrappableValue_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ManagedGlobalWrappable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ManagedWrappableValue {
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
pub struct MakeGarbageCollectedTrait_ManagedGlobalWrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ManagedWrappableValue {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ManagedGlobalWrappable {
        let memory =
            MakeGarbageCollectedTraitBase_ManagedGlobalWrappable::Allocate(handle, size_of::<ManagedGlobalWrappable>());
        let object: *mut ManagedGlobalWrappable =
            rt::new_at(memory as *mut ManagedGlobalWrappable, ManagedGlobalWrappable::new());
        MakeGarbageCollectedTraitBase_ManagedGlobalWrappable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ManagedWrappableValue {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ManagedWrappableValue {
        let memory =
            MakeGarbageCollectedTraitBase_ManagedWrappableValue::Allocate(handle, size_of::<ManagedWrappableValue>());
        let object: *mut ManagedWrappableValue =
            rt::new_at(memory as *mut ManagedWrappableValue, ManagedWrappableValue::new());
        MakeGarbageCollectedTraitBase_ManagedWrappableValue::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_ManagedGlobalWrappable(
    handle: *mut AllocationHandle,
) -> *mut ManagedGlobalWrappable {
    let object = MakeGarbageCollectedTrait_ManagedGlobalWrappable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ManagedWrappableValue(handle: *mut AllocationHandle) -> *mut ManagedWrappableValue {
    let object = MakeGarbageCollectedTrait_ManagedWrappableValue::Call(handle);
    object
}
