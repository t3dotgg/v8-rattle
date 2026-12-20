// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/free-space-inl.h, src/objects/free-space.h

use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_5d25d};
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    RelaxedLoadTag, RelaxedStoreTag, kObjectAlignment, kRelaxedLoad, kRelaxedStore, kTaggedSize,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::internal_UncheckedCast_Tagged_Object_244_56155;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember_Smi;

impl FreeSpace {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// [size]: size of the free space including the header.
    #[inline]
    pub unsafe fn size(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        TaggedMember_Smi::internal_Relaxed_Load_const_d857f(&raw const (*this).size_in_tagged_)
            .value()
            .wrapping_mul(kTaggedSize)
    }

    #[inline]
    pub unsafe fn SetSize(writable_free_space: *const WritableFreeSpace, size: i32, tag: RelaxedStoreTag) {
        // For size <= 2 * kTaggedSize, we expect to use one/two pointer filler maps.
        WritableFreeSpace::WriteHeaderSlot::<4, 4>(writable_free_space, Smi::FromInt(size / kTaggedSize), tag);
    }

    #[inline]
    pub unsafe fn Size(this: *mut Self) -> i32 { Self::size(this, kRelaxedLoad) }

    /// Accessors for the next field.
    #[inline]
    pub unsafe fn next(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let diff_to_next =
            TaggedMember_Smi::internal_Relaxed_Load_const_d857f(&raw const (*this).next_).value() as isize;
        if diff_to_next == 0 {
            return internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new();
        }
        let next_ptr = HeapObject::ptr(this as *const HeapObject)
            .wrapping_add(diff_to_next.wrapping_mul(kObjectAlignment) as usize);
        let next = internal_UncheckedCast_Tagged_Object_244_56155::<Self>(Tagged_Object::new_usize(next_ptr));
        // A FreeSpace can only point to another FreeSpace object on the same page.
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<MemoryChunk>(
            MemoryChunk::FromAddress(HeapObject::ptr(this as *const HeapObject)),
            MemoryChunk::FromAddress(next.base.base.ptr()),
        );
        rt::check!(_cmp, V8_Fatal, c"MemoryChunk::FromAddress(ptr()) == MemoryChunk::FromAddress(next.ptr())");
        next
    }

    #[inline]
    pub unsafe fn SetNext(
        this: *mut Self,
        heap: *const Heap,
        writable_free_space: *const WritableFreeSpace,
        next: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) {
        if next.base.is_null() {
            WritableFreeSpace::WriteHeaderSlot::<8, 8>(writable_free_space, Smi::zero(), kRelaxedStore);
            return;
        }
        let diff_to_next = next.base.base.ptr().wrapping_sub(HeapObject::ptr(this as *const HeapObject)) as isize;
        WritableFreeSpace::WriteHeaderSlot::<8, 8>(
            writable_free_space,
            Smi::FromIntptr(diff_to_next / kObjectAlignment),
            kRelaxedStore,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeSpace {
    pub base: HeapObject,
    pub size_in_tagged_: TaggedMember_Smi,
    pub next_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObject,
}
