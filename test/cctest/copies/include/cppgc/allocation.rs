// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase, MakeGarbageCollectedTraitInternal,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69,
};
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::include::v8_isolate::Isolate;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCppHeapExternalJSRef, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ece5b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCppHeapExternalJSRef>::internal_Index_16487(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TestGarbagedCollectedData, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c7bd4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<TestGarbagedCollectedData>::internal_Index_de941(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_9c2e0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_Index_8b4ab(),
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCppHeapExternalJSRef> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_c6a49(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCppHeapExternalJSRef, 0>::internal_Invoke_AllocationHandle_ref_usize_ece5b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TestGarbagedCollectedData> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0cb81(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TestGarbagedCollectedData, 0>::internal_Invoke_AllocationHandle_ref_usize_c7bd4(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d4448(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_9c2e0(handle, size)
    }
}

impl MakeGarbageCollectedTrait<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_fc64(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut *mut TestGarbagedCollectedData,
    ) -> *mut GCedWithCppHeapExternalJSRef {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::cppgc_Allocate_AllocationHandle_ref_usize_c6a49(handle, size_of::<GCedWithCppHeapExternalJSRef>());
        let object = memory as *mut GCedWithCppHeapExternalJSRef;
        GCedWithCppHeapExternalJSRef::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_4f05a(
        handle: *mut AllocationHandle,
    ) -> *mut TestGarbagedCollectedData {
        let memory =
            MakeGarbageCollectedTraitBase::<TestGarbagedCollectedData>::cppgc_Allocate_AllocationHandle_ref_usize_0cb81(
                handle,
                size_of::<TestGarbagedCollectedData>(),
            );
        let object = rt::new_at(memory as *mut TestGarbagedCollectedData, TestGarbagedCollectedData::new());
        MakeGarbageCollectedTraitBase::<TestGarbagedCollectedData>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f1b83(
        handle: *mut AllocationHandle,
    ) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
        let memory = MakeGarbageCollectedTraitBase::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::cppgc_Allocate_AllocationHandle_ref_usize_d4448(handle, size_of::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>());
        let object = rt::new_at(
            memory as *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper,
            TestArrayBuffer_DetachCallback_Wrapped_Wrapper::new(),
        );
        MakeGarbageCollectedTraitBase::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_1f4e(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut *mut TestGarbagedCollectedData,
) -> *mut GCedWithCppHeapExternalJSRef {
    let object =
        MakeGarbageCollectedTrait::<GCedWithCppHeapExternalJSRef>::Call_Isolate_ptr_ref_fc64(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TestGarbagedCollectedData(
    handle: *mut AllocationHandle,
) -> *mut TestGarbagedCollectedData {
    let object =
        MakeGarbageCollectedTrait::<TestGarbagedCollectedData>::cppgc_Call_AllocationHandle_ref_288_4f05a(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrapper(
    handle: *mut AllocationHandle,
) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    let object = MakeGarbageCollectedTrait::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::cppgc_Call_AllocationHandle_ref_288_f1b83(handle);
    object
}
