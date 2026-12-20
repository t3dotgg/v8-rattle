// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTraitBase_CppGCManagedWrapper, MakeGarbageCollectedTraitInternal,
    MakeGarbageCollectedTrait_CppGCManagedWrapper,
};
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::shared_ptr::shared_ptr_bool;
use crate::src::d8::copies::include::cppgc::internal::gc_info::GCInfoTrait_D8Console;
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    shared_ptr_AsyncHooksWrap, shared_ptr_ModuleEmbedderData, shared_ptr_Worker,
};
use crate::src::d8::d8_console::D8Console;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::managed::CppGCManagedWrapper;

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_D8Console_void_8_1 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_D8Console_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_D8Console::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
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
pub struct MakeGarbageCollectedTraitBase_D8Console {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_D8Console {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_D8Console_void_8_1::Invoke(handle, size)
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
pub struct MakeGarbageCollectedTrait_D8Console {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_D8Console {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref(handle: *mut AllocationHandle, args: *mut *mut Isolate) -> *mut D8Console {
        let memory = MakeGarbageCollectedTraitBase_D8Console::Allocate(handle, size_of::<D8Console>());
        let object: *mut D8Console = memory as *mut D8Console;
        D8Console::ctor(object, *args);
        MakeGarbageCollectedTraitBase_D8Console::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn Call_ced8(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_ModuleEmbedderData,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_7241(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_AsyncHooksWrap,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_451e(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_Worker,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_D8Console_Isolate_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
) -> *mut D8Console {
    let object = MakeGarbageCollectedTrait_D8Console::Call_Isolate_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_871f(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_ModuleEmbedderData,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_ced8(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_69b2(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_AsyncHooksWrap,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_7241(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9b7b(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_Worker,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_451e(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}
