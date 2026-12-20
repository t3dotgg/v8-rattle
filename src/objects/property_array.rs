// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-array-inl.h, src/objects/property-array.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BitField};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, HeapObjectReferenceType, RELEASE_STORE, ReleaseStoreTag, TAGGED_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::FieldStorageLocation;
use crate::src::objects::slots::SLOT_DATA_SIZE_U32;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyArray {
    pub base: HeapObject,
    pub length_and_hash: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl PropertyArray {
    pub const NO_HASH_SENTINEL: i32 = 0;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects_mut(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }

    /// Garbage collection support. Defined out of line so they can use
    /// OFFSET_OF_DATA_START, which references the FLEXIBLE_ARRAY_MEMBER
    /// declared below the class body.
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(length.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 { Self::size_for(index) }

    #[inline]
    pub unsafe fn offset_in_words_to_index(offset_in_words: i32) -> i32 {
        offset_in_words.wrapping_sub(Self::offset_of_data_start() / TAGGED_SIZE)
    }
}

const _: () = assert!(
    FieldStorageLocation::FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS as i32
        == (offset_of!(PropertyArray, flexible_array_member_data) as i32 + 0 * TAGGED_SIZE) / TAGGED_SIZE
);

impl PropertyArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length_and_hash(this: *const Self) -> i32 { (*this).length_and_hash.load_smi().value() }

    #[inline]
    pub unsafe fn length_and_hash_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        <TaggedMember<Smi>>::acquire_load_smi(&raw const (*this).length_and_hash).value()
    }

    #[inline]
    pub unsafe fn set_length_and_hash(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).length_and_hash,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_length_and_hash_with_release_store_tag(this: *mut Self, value: i32, p2: ReleaseStoreTag) {
        <TaggedMember<Smi>>::release_store_smi(
            &raw mut (*this).length_and_hash,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    // DCHECK_LT(static_cast<uint32_t>(index), this->length(ACQUIRE_LOAD).value());
    pub unsafe fn get(this: *const Self, index: i32) -> TaggedObject {
        TaggedMember::relaxed_load((Self::objects(this) as *const TaggedMember<Object>).offset(index as isize))
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: TaggedObject) {
        // DCHECK(Is<PropertyArray>(this));
        // DCHECK_LT(static_cast<uint32_t>(index), this->length(ACQUIRE_LOAD).value());
        TaggedMember::relaxed_store(
            (Self::objects_mut(this) as *mut TaggedMember<Object>).offset(index as isize),
            this as *mut HeapObject,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn data_start(this: *mut Self) -> CompressedObjectSlot { Self::raw_field_of_element_at(this, 0) }

    /// TODO(jgruber): Remove this method entirely; callers should access
    /// elements directly via objects()[index] when possible.
    #[inline]
    pub unsafe fn raw_field_of_element_at(this: *mut Self, index: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::from_tagged_impl(
            (Self::objects_mut(this) as *mut TaggedMember<Object>).offset(index as isize)
                as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        )
    }

    /// [length]: length of the array.
    /// The function returns an alias instead of uint32_t to force conversion at
    /// the callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        let len = <BitField<i32, 0, 10>>::decode::<{ <BitField<i32, 0, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
            Self::length_and_hash(this) as u32,
        );
        rt::dcheck!(len >= 0);
        SafeHeapObjectSize::new(len as u32)
    }

    /// This is only used on a newly allocated PropertyArray which
    /// doesn't have an existing hash.
    #[inline]
    pub unsafe fn initialize_length(this: *mut Self, len: u32) {
        // DCHECK(LengthField::is_valid(len));
        Self::set_length_and_hash(this, len as i32);
    }

    #[inline]
    pub unsafe fn length_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        let len = <BitField<i32, 0, 10>>::decode::<{ <BitField<i32, 0, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
            Self::length_and_hash_with_acquire_load_tag(this, ACQUIRE_LOAD) as u32,
        );
        rt::dcheck!(len >= 0);
        SafeHeapObjectSize::new(len as u32)
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 {
        <BitField<i32, 10, 20>>::decode::<{ <BitField<i32, 10, 20>>::MASK_I32 }, { BIT_FIELD_SHIFT_10 }>(
            Self::length_and_hash(this) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
        let mut value = Self::length_and_hash(this);
        value = <BitField<i32, 10, 20>>::update_i32::<
            { <BitField<i32, 10, 20>>::MASK_I32 },
            { <BitField<i32, 10, 20>>::MAX },
            { BIT_FIELD_SHIFT_10 },
        >(value as u32, hash) as i32;
        Self::set_length_and_hash_with_release_store_tag(this, value, RELEASE_STORE);
    }

    /// Signature must be in sync with FixedArray::copy_elements().
    #[inline]
    pub unsafe fn copy_elements(
        isolate: *mut Isolate,
        dst: Tagged<Self>,
        dst_index: i32,
        src: Tagged<Self>,
        src_index: i32,
        len: i32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = Self::data_start(dst.arrow()).base.add::<{ SLOT_DATA_SIZE_U32 }>(dst_index as u32);
        let src_slot = Self::data_start(src.arrow()).base.add::<{ SLOT_DATA_SIZE_U32 }>(src_index as u32);
        Heap::copy_range_compressed_object_slot(
            Isolate::heap_mut(isolate),
            dst.base,
            dst_slot,
            src_slot,
            len as u32,
            mode,
        );
    }
}
