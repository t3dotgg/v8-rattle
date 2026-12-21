// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/allocation.cc

use crate::include::cppgc::allocation::{MakeGarbageCollectedTraitInternal, MixinTag};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::lib::new::align_val_t;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, MayContainMixins, ObjectAllocator};
use rt::{Place as _, Ptr, Text as _};

impl MakeGarbageCollectedTraitInternal {
    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate(handle: Ptr<AllocationHandle>, size: usize, index: u16) -> Ptr<rt::c_void> {
        handle.cast::<ObjectAllocator>().allocate_object::<{ MayContainMixins::No as i32 }>(size, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t(
        handle: Ptr<AllocationHandle>,
        size: usize,
        alignment: align_val_t,
        index: u16,
    ) -> Ptr<rt::c_void> {
        handle
            .cast::<ObjectAllocator>()
            .allocate_object_align_val_t::<{ MayContainMixins::No as i32 }>(size, alignment, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_with_space_index(
        handle: Ptr<AllocationHandle>,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> Ptr<rt::c_void> {
        handle.cast::<ObjectAllocator>().allocate_object_with_space_index::<{ MayContainMixins::No as i32 }>(
            size,
            index,
            space_index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_space_index(
        handle: Ptr<AllocationHandle>,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
    ) -> Ptr<rt::c_void> {
        handle
            .cast::<ObjectAllocator>()
            .allocate_object_align_val_t_with_space_index::<{ MayContainMixins::No as i32 }>(
                size,
                alignment,
                index,
                space_index,
            )
    }

    #[inline(always)]
    pub unsafe fn allocate_with_mixin_tag(
        handle: Ptr<AllocationHandle>,
        size: usize,
        index: u16,
        p4: MixinTag,
    ) -> Ptr<rt::c_void> {
        handle.cast::<ObjectAllocator>().allocate_object::<{ MayContainMixins::Yes as i32 }>(size, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_mixin_tag(
        handle: Ptr<AllocationHandle>,
        size: usize,
        alignment: align_val_t,
        index: u16,
        p5: MixinTag,
    ) -> Ptr<rt::c_void> {
        handle
            .cast::<ObjectAllocator>()
            .allocate_object_align_val_t::<{ MayContainMixins::Yes as i32 }>(size, alignment, index)
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_with_space_index_and_mixin_tag(
        handle: Ptr<AllocationHandle>,
        size: usize,
        index: u16,
        space_index: CustomSpaceIndex,
        p5: MixinTag,
    ) -> Ptr<rt::c_void> {
        handle.cast::<ObjectAllocator>().allocate_object_with_space_index::<{ MayContainMixins::Yes as i32 }>(
            size,
            index,
            space_index,
        )
    }

    /// Using CPPGC_FORCE_ALWAYS_INLINE to guide LTO for inlining the allocation
    /// fast path.
    #[inline(always)]
    pub unsafe fn allocate_align_val_t_with_space_index_and_mixin_tag(
        handle: Ptr<AllocationHandle>,
        size: usize,
        alignment: align_val_t,
        index: u16,
        space_index: CustomSpaceIndex,
        p6: MixinTag,
    ) -> Ptr<rt::c_void> {
        handle
            .cast::<ObjectAllocator>()
            .allocate_object_align_val_t_with_space_index::<{ MayContainMixins::Yes as i32 }>(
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
