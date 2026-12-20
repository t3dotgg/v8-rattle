// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::include::v8_isolate::Isolate;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::cctest::copies::include::cppgc::internal::gc_info::{
    GCInfoTrait_GCedWithCppHeapExternalJSRef, GCInfoTrait_TestGarbagedCollectedData, GCInfoTrait_Wrapper,
};
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_b530 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_efe1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrapper_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_b530 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithCppHeapExternalJSRef::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_efe1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TestGarbagedCollectedData::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrapper_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Wrapper::Index())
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
pub struct MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TestGarbagedCollectedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Wrapper {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_b530::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TestGarbagedCollectedData {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_efe1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Wrapper {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrapper_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_TestGarbagedCollectedData {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Wrapper {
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
pub struct MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TestGarbagedCollectedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Wrapper {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_fc64(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut *mut TestGarbagedCollectedData,
    ) -> *mut GCedWithCppHeapExternalJSRef {
        let memory = MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef::Allocate(
            handle,
            size_of::<GCedWithCppHeapExternalJSRef>(),
        );
        let object: *mut GCedWithCppHeapExternalJSRef = memory as *mut GCedWithCppHeapExternalJSRef;
        GCedWithCppHeapExternalJSRef::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_TestGarbagedCollectedData {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TestGarbagedCollectedData {
        let memory = MakeGarbageCollectedTraitBase_TestGarbagedCollectedData::Allocate(
            handle,
            size_of::<TestGarbagedCollectedData>(),
        );
        let object: *mut TestGarbagedCollectedData =
            rt::new_at(memory as *mut TestGarbagedCollectedData, TestGarbagedCollectedData::new());
        MakeGarbageCollectedTraitBase_TestGarbagedCollectedData::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_Wrapper {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
        let memory = MakeGarbageCollectedTraitBase_Wrapper::Allocate(
            handle,
            size_of::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>(),
        );
        let object: *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper = rt::new_at(
            memory as *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
            TestArrayBuffer_DetachCallback_Wrapped_Wrapper::new(),
        );
        MakeGarbageCollectedTraitBase_Wrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_1f4e(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut *mut TestGarbagedCollectedData,
) -> *mut GCedWithCppHeapExternalJSRef {
    let object =
        MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef::Call_Isolate_ptr_ref_fc64(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TestGarbagedCollectedData(
    handle: *mut AllocationHandle,
) -> *mut TestGarbagedCollectedData {
    let object = MakeGarbageCollectedTrait_TestGarbagedCollectedData::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrapper(
    handle: *mut AllocationHandle,
) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    let object = MakeGarbageCollectedTrait_Wrapper::Call(handle);
    object
}
