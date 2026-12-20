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
use crate::src::d8::d8_console::D8Console;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<D8Console, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_957d7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<D8Console>::internal_Index_e51b5(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitBase<D8Console> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b5ab1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<D8Console, 1>::internal_Invoke_AllocationHandle_ref_usize_957d7(handle, size)
    }
}

impl MakeGarbageCollectedTrait<D8Console> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref(handle: *mut AllocationHandle, args: *mut *mut Isolate) -> *mut D8Console {
        let memory = MakeGarbageCollectedTraitBase::<D8Console>::cppgc_Allocate_AllocationHandle_ref_usize_b5ab1(
            handle,
            size_of::<D8Console>(),
        );
        let object = memory as *mut D8Console;
        D8Console::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<D8Console>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_D8Console_Isolate_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
) -> *mut D8Console {
    let object = MakeGarbageCollectedTrait::<D8Console>::Call_Isolate_ptr_ref(handle, args);
    object
}
