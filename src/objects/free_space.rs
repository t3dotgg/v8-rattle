// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/free-space-inl.h, src/objects/free-space.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::code_memory_access::WritableFreeSpace;
use crate::src::common::globals::{
    RelaxedLoadTag, RelaxedStoreTag, kObjectAlignment, kRelaxedLoad, kRelaxedStore, kTaggedSize,
};
use crate::src::copies::base::logging::CmpEQImpl_MemoryChunk_ptr_MemoryChunk_ptr;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::UncheckedCast_FreeSpace_Object;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_FreeSpace, Tagged_Object};
use crate::src::objects::tagged_field::TaggedMember_Smi;

impl FreeSpace {
    #[inline]
    pub unsafe fn size(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        TaggedMember_Smi::Relaxed_Load(&raw const (*this).size_in_tagged_).value().wrapping_mul(kTaggedSize)
    }

    // static
    #[inline]
    pub unsafe fn SetSize(writable_free_space: *const WritableFreeSpace, size: i32, tag: RelaxedStoreTag) {
        WritableFreeSpace::WriteHeaderSlot_Smi_4(writable_free_space, Smi::FromInt(size / kTaggedSize), tag);
    }

    #[inline]
    pub unsafe fn Size(this: *mut Self) -> i32 { Self::size(this, kRelaxedLoad) }

    #[inline]
    pub unsafe fn next(this: *const Self) -> Tagged_FreeSpace {
        let mut next = Tagged_FreeSpace::new();
        let diff_to_next = TaggedMember_Smi::Relaxed_Load(&raw const (*this).next_).value() as isize;
        if diff_to_next == 0 {
            return Tagged_FreeSpace::new();
        }
        let next_ptr: usize = HeapObject::ptr(this as *const HeapObject)
            .wrapping_add(diff_to_next.wrapping_mul(kObjectAlignment) as usize);
        next = UncheckedCast_FreeSpace_Object(Tagged_Object::new_usize(next_ptr));
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_MemoryChunk_ptr_MemoryChunk_ptr(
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
        next: Tagged_FreeSpace,
    ) {
        if next.base.is_null() {
            WritableFreeSpace::WriteHeaderSlot_Smi_8(writable_free_space, Smi::zero(), kRelaxedStore);
            return;
        }
        let diff_to_next = next.base.base.ptr().wrapping_sub(HeapObject::ptr(this as *const HeapObject)) as isize;
        WritableFreeSpace::WriteHeaderSlot_Smi_8(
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
