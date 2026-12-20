// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-base-inl.h, src/objects/fixed-array-base.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, kMaxRegularHeapObjectSize, kUInt32Size};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToShiftSize};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::trusted_object::TrustedObject;

impl FixedArrayBase {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).length_)
    }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            &raw const (*this).length_,
        ))
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn set_length_ReleaseStoreTag(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(&raw mut (*this).length_, value);
    }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).length_)
    }

    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            &raw const (*this).length_,
        ))
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn GetMaxLengthForNewSpaceAllocation(kind: ElementsKind) -> i32 {
        (kMaxRegularHeapObjectSize as u32 - Self::kHeaderSize).wrapping_shr(ElementsKindToShiftSize(kind) as u32) as i32
    }

    #[inline]
    pub unsafe fn IsCowArray(this: *const Self) -> bool {
        HeapObject::map(this as *const HeapObject).base.base.op_eq::<1>(
            ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject))
                .base
                .unchecked_fixed_cow_array_map()
                .base
                .base
                .base,
        )
    }
}

// Has to be the last include (doesn't have include guards):

/// Limit all fixed arrays to the same max capacity, so that non-resizing
/// transitions between different elements kinds (like Smi to Double) will not
/// error.
/// This could be larger, but the next power of two up would push the maximum
/// byte size of FixedDoubleArray out of int32 range.
pub const kMaxFixedArrayCapacity: u32 = 128 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBase {
    pub base: HeapObject,
    pub length_: u32,
}

impl FixedArrayBase {
    pub const kLengthOffset: i32 = size_of::<HeapObject>() as i32;

    pub const kHeaderSize: u32 = (Self::kLengthOffset + kUInt32Size) as u32;

    pub const kMaxLength: u32 = kMaxFixedArrayCapacity;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBase {
    pub base: TrustedObject,
    pub length_: u32,
}
