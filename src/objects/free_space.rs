// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/free-space-inl.h, src/objects/free-space.h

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
use crate::src::sandbox::check::sbxcheck_eq;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_isize_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeSpace {
    pub base: HeapObject,
    pub size_in_tagged: TaggedMember<Smi>,
    pub next: TaggedMember<Smi>,
}

rt::derives!(FreeSpace, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObject,
}

rt::derives!(Filler, base: HeapObject);

impl FreeSpace {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [size]: size of the free space including the header.
    #[inline]
    pub unsafe fn size_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> i32 {
        self.size_in_tagged.relaxed_load_smi().value().wrapping_mul(TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn set_size(writable_free_space: Ptr<WritableFreeSpace>, size: i32, tag: RelaxedStoreTag) {
        // For size <= 2 * TAGGED_SIZE, we expect to use one/two pointer filler maps.
        rt::dcheck!(size > 2 * TAGGED_SIZE);
        rt::dcheck!(size % TAGGED_SIZE == 0);
        writable_free_space.write_header_slot::<4, 4>(Smi::from_int(size / TAGGED_SIZE), tag);
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size_with_relaxed_load_tag(RELAXED_LOAD) }

    /// Accessors for the next field.
    #[inline]
    pub unsafe fn next(&self) -> Tagged<Self> {
        // DCHECK(is_valid(Isolate::Current()->heap()));
        let diff_to_next = self.next.relaxed_load_smi().value() as isize;
        if diff_to_next == 0 {
            return Tagged::new();
        }
        let next_ptr = self.ptr().wrapping_add(diff_to_next.wrapping_mul(OBJECT_ALIGNMENT) as usize);
        let next = unchecked_cast::<Tagged<Self>>(TaggedObject::with_usize(next_ptr));
        // A FreeSpace can only point to another FreeSpace object on the same page.
        sbxcheck_eq!(
            MemoryChunk::from_address(self.ptr()),
            MemoryChunk::from_address(next.base.base.ptr()),
            c"MemoryChunk::FromAddress(ptr()) == MemoryChunk::FromAddress(next.ptr())"
        );
        next
    }

    #[inline]
    pub unsafe fn set_next(&self, heap: Ptr<Heap>, writable_free_space: Ptr<WritableFreeSpace>, next: Tagged<Self>) {
        // DCHECK(is_valid(heap));
        if next.base.is_null() {
            writable_free_space.write_header_slot::<8, 8>(Smi::zero(), RELAXED_STORE);
            return;
        }
        let diff_to_next = next.base.base.ptr().wrapping_sub(self.ptr()) as isize;
        rt::dcheck!(is_aligned_isize_isize(diff_to_next, OBJECT_ALIGNMENT));
        writable_free_space.write_header_slot::<8, 8>(Smi::from_intptr(diff_to_next / OBJECT_ALIGNMENT), RELAXED_STORE);
    }
}
