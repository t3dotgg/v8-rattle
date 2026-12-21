// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array-base-inl.h, src/objects/fixed-array-base.h

use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AcquireLoadTag, MAX_REGULAR_HEAP_OBJECT_SIZE, ReleaseStoreTag, TAGGED_SIZE, UINT32_SIZE};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::trusted_object::TrustedObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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

rt::derives!(FixedArrayBase, base: HeapObject);

impl FixedArrayBase {
    pub const LENGTH_OFFSET: i32 = size_of::<HeapObject>() as i32;

    pub const HEADER_SIZE: u32 = (Self::LENGTH_OFFSET + UINT32_SIZE) as u32;

    pub const MAX_LENGTH: u32 = MAX_FIXED_ARRAY_CAPACITY;

    pub const MAX_REGULAR_LENGTH: i32 =
        ((MAX_REGULAR_HEAP_OBJECT_SIZE as u32 - Self::HEADER_SIZE) / TAGGED_SIZE as u32) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBase {
    pub base: TrustedObject,
    pub length: u32,
}

rt::derives!(TrustedFixedArrayBase, base: TrustedObject);

impl FixedArrayBase {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(self.length) }

    #[inline]
    pub unsafe fn ulength(&self) -> SafeHeapObjectSize { self.length() }

    #[inline]
    pub unsafe fn length_with_tag(&self, tag: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(AsAtomic32::acquire_load_const(self.length.p()))
    }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) { self.m().length = value; }

    #[inline]
    pub unsafe fn set_length_with_tag(&self, value: u32, tag: ReleaseStoreTag) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.length.p(), value);
    }
}

impl TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(self.length) }

    #[inline]
    pub unsafe fn ulength(&self) -> SafeHeapObjectSize { self.length() }

    #[inline]
    pub unsafe fn length_with_tag(&self, tag: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(AsAtomic32::acquire_load_const(self.length.p()))
    }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) { self.m().length = value; }
}

impl FixedArrayBase {
    #[inline]
    pub unsafe fn get_max_length_for_new_space_allocation(kind: ElementsKind) -> i32 {
        (MAX_REGULAR_HEAP_OBJECT_SIZE as u32 - Self::HEADER_SIZE).wrapping_shr(elements_kind_to_shift_size(kind) as u32)
            as i32
    }

    #[inline]
    pub unsafe fn is_cow_array(&self) -> bool {
        self.map().base.base.eq(ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
            self.p().cast(),
        ))
        .unchecked_fixed_cow_array_map()
        .base
        .base
        .base)
    }
}
