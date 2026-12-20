// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-base-inl.h, src/objects/fixed-array-base.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, MAX_REGULAR_HEAP_OBJECT_SIZE, ReleaseStoreTag, UINT32_SIZE};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::trusted_object::TrustedObject;

// Has to be the last include (doesn't have include guards):

/// Limit all fixed arrays to the same max capacity, so that non-resizing
/// transitions between different elements kinds (like Smi to Double) will not
/// error.
/// This could be larger, but the next power of two up would push the maximum
/// byte size of FixedDoubleArray out of int32 range.
pub const MAX_FIXED_ARRAY_CAPACITY: u32 = 128 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBase {
    pub base: HeapObject,
    pub length: u32,
}

impl FixedArrayBase {
    pub const LENGTH_OFFSET: i32 = size_of::<HeapObject>() as i32;

    pub const HEADER_SIZE: u32 = (Self::LENGTH_OFFSET + UINT32_SIZE) as u32;

    pub const MAX_LENGTH: u32 = MAX_FIXED_ARRAY_CAPACITY;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBase {
    pub base: TrustedObject,
    pub length: u32,
}

pub trait Length: Sized {
    unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>;
}

impl FixedArrayBase {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::new((*this).length)
    }
}

impl Length for FixedArrayBase {
    #[inline(always)]
    unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { FixedArrayBase::length(this) }
}

pub trait Ulength: Sized {
    unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>;
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }
}

impl Ulength for FixedArrayBase {
    #[inline(always)]
    unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { FixedArrayBase::ulength(this) }
}

pub trait Length_2: Sized {
    unsafe fn length(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32>;
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn length_with_tag(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(AsAtomicImpl::<i32>::acquire_load_const::<u32>(
            &raw const (*this).length,
        ))
    }
}

impl Length_2 for FixedArrayBase {
    #[inline(always)]
    unsafe fn length(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        FixedArrayBase::length_with_tag(this, tag)
    }
}

pub trait SetLength: Sized {
    unsafe fn set_length(this: *mut Self, value: u32);
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length = value; }
}

impl SetLength for FixedArrayBase {
    #[inline(always)]
    unsafe fn set_length(this: *mut Self, value: u32) { FixedArrayBase::set_length(this, value) }
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn set_length_with_tag(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(&raw mut (*this).length, value);
    }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::new((*this).length)
    }
}

impl Length for TrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { TrustedFixedArrayBase::length(this) }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { Self::length(this) }
}

impl Ulength for TrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn ulength(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> { TrustedFixedArrayBase::ulength(this) }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn length_with_tag(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(AsAtomicImpl::<i32>::acquire_load_const::<u32>(
            &raw const (*this).length,
        ))
    }
}

impl Length_2 for TrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn length(this: *const Self, tag: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        TrustedFixedArrayBase::length_with_tag(this, tag)
    }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length = value; }
}

impl SetLength for TrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn set_length(this: *mut Self, value: u32) { TrustedFixedArrayBase::set_length(this, value) }
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn get_max_length_for_new_space_allocation(kind: ElementsKind) -> i32 {
        (MAX_REGULAR_HEAP_OBJECT_SIZE as u32 - Self::HEADER_SIZE).wrapping_shr(elements_kind_to_shift_size(kind) as u32)
            as i32
    }

    #[inline]
    pub unsafe fn is_cow_array(this: *const Self) -> bool {
        HeapObject::map(this as *const HeapObject).base.base.eq(ReadOnlyHeap::early_get_read_only_roots(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
        )
        .base
        .unchecked_fixed_cow_array_map()
        .base
        .base
        .base)
    }
}
