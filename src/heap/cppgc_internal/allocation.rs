// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/allocation.cc

use crate::include::cppgc::allocation::{MakeGarbageCollectedTraitInternal, MakeGarbageCollectedTraitInternal_MixinTag};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::lib::__new::align_val_t::align_val_t;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};

impl MakeGarbageCollectedTraitInternal {
    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize, index: u16) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_0(handle as *mut ObjectAllocator, size, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn Allocate_AllocationHandle_ref_usize_align_val_t_u16(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_0_usize_align_val_t_u16_151(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_0_CustomSpaceIndex(handle as *mut ObjectAllocator, size, index, space_index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn internal_Allocate_AllocationHandle_ref_usize_align_val_t_u16_Cust_37462(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_0_usize_align_val_t_u16_CustomSpaceIndex_193(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
            space_index,
        )
    }

    #[inline(always)]
    pub unsafe fn Allocate_MixinTag(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        p4: MakeGarbageCollectedTraitInternal_MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_1(handle as *mut ObjectAllocator, size, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn Allocate_AllocationHandle_ref_usize_align_val_t_u16_Mixi(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        p5: MakeGarbageCollectedTraitInternal_MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_1_usize_align_val_t_u16_151(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_f9cff(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
        p5: MakeGarbageCollectedTraitInternal_MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_1_CustomSpaceIndex(handle as *mut ObjectAllocator, size, index, space_index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    /// static
    #[inline(always)]
    pub unsafe fn internal_Allocate_AllocationHandle_ref_usize_align_val_t_u16_Cust_d3e39(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
        p6: MakeGarbageCollectedTraitInternal_MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::AllocateObject_1_usize_align_val_t_u16_CustomSpaceIndex_193(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
            space_index,
        )
    }
}
