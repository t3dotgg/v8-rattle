// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/embedder-data-array-inl.h, src/objects/embedder-data-array.cc, src/objects/embedder-data-array.h

use crate::include::v8_internal::kNullCppHeapPointerHandle;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kEmbedderDataSlotSize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::slots::CppHeapPointerSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

impl EmbedderDataArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).length_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

pub unsafe fn LoadCppHeapPointerHandle(slot: EmbedderDataSlot) -> u32 {
    let loc = slot.base.address().wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset as usize);
    CppHeapPointerSlot::new(loc).Relaxed_LoadHandle()
}

impl EmbedderDataArray {
    /// Returns a grown copy if the index is bigger than the array's length.
    pub unsafe fn EnsureCapacity(isolate: *mut Isolate, array: DirectHandle<Self>, index: i32) -> DirectHandle<Self> {
        if index < Self::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return array;
        }
        let new_array = Factory::NewEmbedderDataArray(Isolate::factory(isolate), index.wrapping_add(1));
        // Last new space allocation does not require any write barriers.

        let mut i: i32 = 0;
        while i < Self::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let src = EmbedderDataSlot::new_Tagged_EmbedderDataArray(array.internal_op_deref_const_6bcd5(), i);
            let mut dest = EmbedderDataSlot::new_Tagged_EmbedderDataArray(new_array.internal_op_deref_const_6bcd5(), i);
            let src_handle = LoadCppHeapPointerHandle(src);
            if src_handle != kNullCppHeapPointerHandle {
                rt::check!(
                    EmbedderDataSlot::store_handle_without_barrier(
                        &raw mut dest,
                        IsolateForPointerCompression::new_Isolate(isolate),
                        src_handle
                    ),
                    V8_Fatal,
                    c"dest.store_handle_without_barrier(isolate, src_handle)"
                );
            } else {
                EmbedderDataSlot::store_tagged_without_barrier(&raw mut dest, src.load_tagged());
            }
            i = i.wrapping_add(1);
        }
        new_array
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataArray {
    pub base: HeapObject,
    pub length_: TaggedMember<Smi>,
    pub flexible_array_member_data__bytes: [u8; 0],
}

impl EmbedderDataArray {
    #[inline(always)]
    pub unsafe fn flexible_array_member_data_(&self) -> *mut [usize; 0] {
        (&raw const *self as *mut u8).add(8) as *mut [usize; 0]
    }
}

impl EmbedderDataArray {
    #[inline]
    pub unsafe fn OffsetOfDataStart_EmbedderDataArray() -> i32 { 8 }

    /// Garbage collection support. Defined out-of-line below so they can use
    /// OFFSET_OF_DATA_START, which references the FLEXIBLE_ARRAY_MEMBER
    /// declared below the class body.
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        const { assert!(kEmbedderDataSlotSize as usize >= size_of::<usize>()) };
        const { assert!(kEmbedderDataSlotSize as usize % size_of::<usize>() == 0) };
        Self::OffsetOfDataStart_EmbedderDataArray().wrapping_add(length.wrapping_mul(kEmbedderDataSlotSize))
    }

    /// Code Generation support.
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

pub const kEmbedderDataArrayMaxLength: i32 = 16383;
