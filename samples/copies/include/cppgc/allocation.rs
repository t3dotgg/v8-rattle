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
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::samples::cppgc::hello_world::Rope;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Rope, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_87f3c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Rope>::internal_Index_46a47())
    }
}

impl MakeGarbageCollectedTraitBase<Rope> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_10882(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Rope, 0>::internal_Invoke_AllocationHandle_ref_usize_87f3c(handle, size)
    }
}

impl MakeGarbageCollectedTrait<Rope> {
    #[inline]
    pub unsafe fn Call_i8_array_ref_Rope_ptr(
        handle: *mut AllocationHandle,
        args: *const [i8; 7],
        args_3: *mut *mut Rope,
    ) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::cppgc_Allocate_AllocationHandle_ref_usize_10882(
            handle,
            size_of::<Rope>(),
        );
        let object: *mut Rope = {
            rt::temp!(t_2, basic_string<i8>);
            let p_1 = memory as *mut Rope;
            <basic_string<i8>>::ctor_0(t_2.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::ctor(p_1, t_2.live(), *args_3);
            p_1
        };
        MakeGarbageCollectedTraitBase::<Rope>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_i8_array_ref_AllocationHandle_ref_i8_array_ref_288_ae65c(
        handle: *mut AllocationHandle,
        args: *const [i8; 7],
    ) -> *mut Rope {
        let memory = MakeGarbageCollectedTraitBase::<Rope>::cppgc_Allocate_AllocationHandle_ref_usize_10882(
            handle,
            size_of::<Rope>(),
        );
        let object: *mut Rope = {
            rt::temp!(t_2, basic_string<i8>);
            let p_1 = memory as *mut Rope;
            <basic_string<i8>>::ctor_0(t_2.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            Rope::ctor(p_1, t_2.live(), std::ptr::null_mut::<Rope>());
            p_1
        };
        MakeGarbageCollectedTraitBase::<Rope>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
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
pub unsafe fn MakeGarbageCollected_Rope_i8_array_ref_Rope_ptr(
    handle: *mut AllocationHandle,
    args: *const [i8; 7],
    args_3: *mut *mut Rope,
) -> *mut Rope {
    let object = MakeGarbageCollectedTrait::<Rope>::Call_i8_array_ref_Rope_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Rope_i8_array_ref(handle: *mut AllocationHandle, args: *const [i8; 7]) -> *mut Rope {
    let object = MakeGarbageCollectedTrait::<Rope>::cppgc_Call_i8_array_ref_AllocationHandle_ref_i8_array_ref_288_ae65c(
        handle, args,
    );
    object
}
