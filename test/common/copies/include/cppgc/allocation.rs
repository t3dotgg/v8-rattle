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
use crate::include::v8_inspector::V8Inspector_Channel;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::inspector::devtools_session::DevToolsSession;

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DevToolsSession, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ae04a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<DevToolsSession>::internal_Index_7a613(),
        )
    }
}

impl MakeGarbageCollectedTraitBase<DevToolsSession> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_7cb1a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DevToolsSession, 0>::internal_Invoke_AllocationHandle_ref_usize_ae04a(handle, size)
    }
}

impl MakeGarbageCollectedTrait<DevToolsSession> {
    #[inline]
    pub unsafe fn Call_i32_ref_i32_ref_b2cb(
        handle: *mut AllocationHandle,
        args: *mut i32,
        args_3: *mut i32,
        args_4: *mut shared_ptr<V8Inspector_Channel, *mut V8Inspector_Channel>,
    ) -> *mut DevToolsSession {
        let memory = MakeGarbageCollectedTraitBase::<DevToolsSession>::cppgc_Allocate_AllocationHandle_ref_usize_7cb1a(
            handle,
            size_of::<DevToolsSession>(),
        );
        let object = memory as *mut DevToolsSession;
        DevToolsSession::ctor(
            object,
            *args,
            *args_3,
            shared_ptr::<V8Inspector_Channel, *mut V8Inspector_Channel>::__Cr_new_T_8c1f9(args_4),
        );
        MakeGarbageCollectedTraitBase::<DevToolsSession>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_DevToolsSession_41b3(
    handle: *mut AllocationHandle,
    args: *mut i32,
    args_3: *mut i32,
    args_4: *mut shared_ptr<V8Inspector_Channel, *mut V8Inspector_Channel>,
) -> *mut DevToolsSession {
    let object = MakeGarbageCollectedTrait::<DevToolsSession>::Call_i32_ref_i32_ref_b2cb(handle, args, args_3, args_4);
    object
}
