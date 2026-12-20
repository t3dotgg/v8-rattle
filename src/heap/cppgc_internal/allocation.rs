// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/allocation.cc

use crate::include::cppgc::allocation::{MakeGarbageCollectedTraitInternal, MixinTag};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::lib::new::align_val_t;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, MayContainMixins, ObjectAllocator};

impl MakeGarbageCollectedTraitInternal {
    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate(handle: *mut AllocationHandle, size: usize, index: u16) -> *mut rt::c_void {
        ObjectAllocator::allocate_object::<{ MayContainMixins::No as i32 }>(handle as *mut ObjectAllocator, size, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_align_val_t::<{ MayContainMixins::No as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_with_space_index(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_with_space_index::<{ MayContainMixins::No as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            index,
            space_index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_space_index(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_align_val_t_with_space_index::<{ MayContainMixins::No as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
            space_index,
        )
    }

    #[inline(always)]
    pub unsafe fn allocate_with_mixin_tag(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        p4: MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object::<{ MayContainMixins::Yes as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_mixin_tag(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        p5: MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_align_val_t::<{ MayContainMixins::Yes as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_with_space_index_and_mixin_tag(
        handle: *mut AllocationHandle,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
        p5: MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_with_space_index::<{ MayContainMixins::Yes as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            index,
            space_index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_space_index_and_mixin_tag(
        handle: *mut AllocationHandle,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
        p6: MixinTag,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_align_val_t_with_space_index::<{ MayContainMixins::Yes as i32 }>(
            handle as *mut ObjectAllocator,
            size,
            alignment,
            index,
            space_index,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/allocation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
