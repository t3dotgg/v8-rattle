// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/embedder-data-array-inl.h, src/objects/embedder-data-array.cc, src/objects/embedder-data-array.h

use crate::include::v8_internal::NULL_CPP_HEAP_POINTER_HANDLE;
use crate::src::base::logging::check;
use crate::src::common::globals::EMBEDDER_DATA_SLOT_SIZE;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::CppHeapPointerSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataArray {
    pub base: HeapObject,
    pub length: TaggedMember<Smi>,
    pub flexible_array_member_data_bytes: [u8; 0],
}

impl EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn flexible_array_member_data(&self) -> *mut [usize; 0] {
        (&raw const *self as *mut u8).add(8) as *mut [usize; 0]
    }
}

impl EmbedderDataArray {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { 8 }

    /// Garbage collection support. Defined out-of-line below so they can use
    /// OFFSET_OF_DATA_START, which references the FLEXIBLE_ARRAY_MEMBER
    /// declared below the class body.
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 {
        const { assert!(EMBEDDER_DATA_SLOT_SIZE as usize >= size_of::<usize>()) };
        const { assert!(EMBEDDER_DATA_SLOT_SIZE as usize % size_of::<usize>() == 0) };
        Self::offset_of_data_start().wrapping_add(length.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE))
    }

    /// Code Generation support.
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 { Self::size_for(index) }
}

pub const EMBEDDER_DATA_ARRAY_MAX_LENGTH: i32 = 16383;

impl EmbedderDataArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length.load_smi().value() }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).length,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

pub unsafe fn load_cpp_heap_pointer_handle(slot: EmbedderDataSlot) -> u32 {
    let loc = slot.base.address().wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET as usize);
    CppHeapPointerSlot::new(loc).relaxed_load_handle()
}

impl EmbedderDataArray {
    /// Returns a grown copy if the index is bigger than the array's length.
    pub unsafe fn ensure_capacity(isolate: *mut Isolate, array: DirectHandle<Self>, index: i32) -> DirectHandle<Self> {
        if index < Self::length(array.arrow().arrow().arrow()) {
            return array;
        }
        rt::dcheck!(index < EMBEDDER_DATA_ARRAY_MAX_LENGTH);
        let new_array = Factory::new_embedder_data_array(Isolate::factory(isolate), index.wrapping_add(1));
        // Last new space allocation does not require any write barriers.

        let mut i: i32 = 0;
        while i < Self::length(array.arrow().arrow().arrow()) {
            let src = EmbedderDataSlot::new(array.deref(), i);
            let mut dest = EmbedderDataSlot::new(new_array.deref(), i);
            let src_handle = load_cpp_heap_pointer_handle(src);
            if src_handle != NULL_CPP_HEAP_POINTER_HANDLE {
                check!(
                    EmbedderDataSlot::store_handle_without_barrier(
                        &raw mut dest,
                        IsolateForPointerCompression::new(isolate),
                        src_handle
                    ),
                    c"dest.store_handle_without_barrier(isolate, src_handle)"
                );
            } else {
                EmbedderDataSlot::store_tagged_without_barrier(&raw mut dest, src.load_tagged());
            }
            i += 1;
        }
        new_array
    }
}
