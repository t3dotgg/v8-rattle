// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/free-space-inl.h, src/objects/free-space.h

use crate::src::base::logging::{cmp_eq_impl_ptr_5, v8_fatal};
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    OBJECT_ALIGNMENT, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag, RelaxedStoreTag, TAGGED_SIZE,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::unchecked_cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_isize_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeSpace {
    pub base: HeapObject,
    pub size_in_tagged: TaggedMember<Smi>,
    pub next: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObject,
}

impl FreeSpace {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [size]: size of the free space including the header.
    #[inline]
    pub unsafe fn size_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        <TaggedMember<Smi>>::relaxed_load_smi(&raw const (*this).size_in_tagged).value().wrapping_mul(TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn set_size(writable_free_space: *const WritableFreeSpace, size: i32, tag: RelaxedStoreTag) {
        // For size <= 2 * TAGGED_SIZE, we expect to use one/two pointer filler maps.
        rt::dcheck!(size > 2 * TAGGED_SIZE);
        rt::dcheck!(size % TAGGED_SIZE == 0);
        WritableFreeSpace::write_header_slot::<4, 4>(writable_free_space, Smi::from_int(size / TAGGED_SIZE), tag);
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { Self::size_with_relaxed_load_tag(this, RELAXED_LOAD) }

    /// Accessors for the next field.
    #[inline]
    pub unsafe fn next(this: *const Self) -> Tagged<Self> {
        // DCHECK(is_valid(Isolate::Current()->heap()));
        let diff_to_next = <TaggedMember<Smi>>::relaxed_load_smi(&raw const (*this).next).value() as isize;
        if diff_to_next == 0 {
            return Tagged::new();
        }
        let next_ptr = HeapObject::ptr(this as *const HeapObject)
            .wrapping_add(diff_to_next.wrapping_mul(OBJECT_ALIGNMENT) as usize);
        let next = unchecked_cast::<Tagged<Self>>(TaggedObject::with_usize(next_ptr));
        // A FreeSpace can only point to another FreeSpace object on the same page.
        let _cmp = cmp_eq_impl_ptr_5(
            MemoryChunk::from_address(HeapObject::ptr(this as *const HeapObject)),
            MemoryChunk::from_address(next.base.base.ptr()),
        );
        rt::check!(_cmp, v8_fatal, c"MemoryChunk::FromAddress(ptr()) == MemoryChunk::FromAddress(next.ptr())");
        next
    }

    #[inline]
    pub unsafe fn set_next(
        this: *mut Self,
        heap: *const Heap,
        writable_free_space: *const WritableFreeSpace,
        next: Tagged<Self>,
    ) {
        // DCHECK(is_valid(heap));
        if next.base.is_null() {
            WritableFreeSpace::write_header_slot::<8, 8>(writable_free_space, Smi::zero(), RELAXED_STORE);
            return;
        }
        let diff_to_next = next.base.base.ptr().wrapping_sub(HeapObject::ptr(this as *const HeapObject)) as isize;
        rt::dcheck!(is_aligned_isize_isize(diff_to_next, OBJECT_ALIGNMENT));
        WritableFreeSpace::write_header_slot::<8, 8>(
            writable_free_space,
            Smi::from_intptr(diff_to_next / OBJECT_ALIGNMENT),
            RELAXED_STORE,
        );
    }
}
