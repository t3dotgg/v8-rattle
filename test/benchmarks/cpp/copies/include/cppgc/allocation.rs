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
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ManagedGlobalWrappable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7ec64(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ManagedGlobalWrappable>::internal_Index_136d7(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ManagedWrappableValue, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_2564c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ManagedWrappableValue>::internal_Index_d79dd(),
        )
    }
}

impl MakeGarbageCollectedTraitBase<ManagedGlobalWrappable> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_4a47e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ManagedGlobalWrappable, 0>::internal_Invoke_AllocationHandle_ref_usize_7ec64(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ManagedWrappableValue> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_c7b6c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ManagedWrappableValue, 0>::internal_Invoke_AllocationHandle_ref_usize_2564c(handle, size)
    }
}

impl MakeGarbageCollectedTrait<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_21fc0(
        handle: *mut AllocationHandle,
    ) -> *mut ManagedGlobalWrappable {
        let memory =
            MakeGarbageCollectedTraitBase::<ManagedGlobalWrappable>::cppgc_Allocate_AllocationHandle_ref_usize_4a47e(
                handle,
                size_of::<ManagedGlobalWrappable>(),
            );
        let object = rt::new_at(memory as *mut ManagedGlobalWrappable, ManagedGlobalWrappable::new());
        MakeGarbageCollectedTraitBase::<ManagedGlobalWrappable>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_ac4f9(
        handle: *mut AllocationHandle,
    ) -> *mut ManagedWrappableValue {
        let memory =
            MakeGarbageCollectedTraitBase::<ManagedWrappableValue>::cppgc_Allocate_AllocationHandle_ref_usize_c7b6c(
                handle,
                size_of::<ManagedWrappableValue>(),
            );
        let object = rt::new_at(memory as *mut ManagedWrappableValue, ManagedWrappableValue::new());
        MakeGarbageCollectedTraitBase::<ManagedWrappableValue>::MarkObjectAsFullyConstructed(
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
pub unsafe fn MakeGarbageCollected_ManagedGlobalWrappable(
    handle: *mut AllocationHandle,
) -> *mut ManagedGlobalWrappable {
    let object = MakeGarbageCollectedTrait::<ManagedGlobalWrappable>::cppgc_Call_AllocationHandle_ref_288_21fc0(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ManagedWrappableValue(handle: *mut AllocationHandle) -> *mut ManagedWrappableValue {
    let object = MakeGarbageCollectedTrait::<ManagedWrappableValue>::cppgc_Call_AllocationHandle_ref_288_ac4f9(handle);
    object
}
