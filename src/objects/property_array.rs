// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-array-inl.h, src/objects/property-array.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitField_i32_0_10, BitField_i32_10_20, base_kShift_185f4, base_kShift_f0bc7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, kAcquireLoad, kReleaseStore, kTaggedSize};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember_Object, TaggedMember_Smi};
use crate::src::objects::tagged_impl::TaggedImpl;
use rt::offset_of;

impl PropertyArray {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length_and_hash(this: *const Self) -> i32 {
        (*this).length_and_hash_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn length_and_hash_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        TaggedMember_Smi::internal_Acquire_Load_const_11e33(&raw const (*this).length_and_hash_).value()
    }

    #[inline]
    pub unsafe fn set_length_and_hash(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).length_and_hash_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_length_and_hash_ReleaseStoreTag(this: *mut Self, value: i32, p2: ReleaseStoreTag) {
        TaggedMember_Smi::Release_Store_Tagged_Smi(
            &raw mut (*this).length_and_hash_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_Object {
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (Self::objects_const(this) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (Self::objects(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Gives access to raw memory which stores the array's data.
    #[inline]
    pub unsafe fn data_start(this: *mut Self) -> CompressedObjectSlot { Self::RawFieldOfElementAt(this, 0) }

    /// TODO(jgruber): Remove this method entirely; callers should access
    /// elements directly via objects()[index] when possible.
    #[inline]
    pub unsafe fn RawFieldOfElementAt(this: *mut Self, index: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
            (Self::objects(this) as *mut TaggedMember_Object).offset(index as isize) as *const TaggedImpl<0, u32>,
        )
    }

    /// [length]: length of the array.
    /// The function returns an alias instead of uint32_t to force conversion at
    /// the callsites without missing any implicit casts.
    #[inline]
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        let len = BitField_i32_0_10::base_decode_u32_94e85::<
            { BitField_i32_0_10::base_kMask_8d526 },
            { base_kShift_185f4 },
        >(Self::length_and_hash(this) as u32);
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(len as u32)
    }

    /// This is only used on a newly allocated PropertyArray which
    /// doesn't have an existing hash.
    #[inline]
    pub unsafe fn initialize_length(this: *mut Self, len: u32) { Self::set_length_and_hash(this, len as i32); }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        let len = BitField_i32_0_10::base_decode_u32_94e85::<
            { BitField_i32_0_10::base_kMask_8d526 },
            { base_kShift_185f4 },
        >(Self::length_and_hash_AcquireLoadTag(this, kAcquireLoad) as u32);
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(len as u32)
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> i32 {
        BitField_i32_10_20::base_decode_u32_94e85::<{ BitField_i32_10_20::base_kMask_7f76e }, { base_kShift_f0bc7 }>(
            Self::length_and_hash(this) as u32,
        )
    }

    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) {
        let mut value = Self::length_and_hash(this);
        value = BitField_i32_10_20::update_u32_i32::<
            { BitField_i32_10_20::base_kMask_7f76e },
            { BitField_i32_10_20::base_kMax_ad7df },
            { base_kShift_f0bc7 },
        >(value as u32, hash) as i32;
        Self::set_length_and_hash_ReleaseStoreTag(this, value, kReleaseStore);
    }

    /// Signature must be in sync with FixedArray::CopyElements().
    #[inline]
    pub unsafe fn CopyElements(
        isolate: *mut Isolate,
        dst: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        dst_index: i32,
        src: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        src_index: i32,
        len: i32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = Self::data_start(dst.op_arrow()).base.internal_op_add_u32_const_c2153(dst_index as u32);
        let src_slot = Self::data_start(src.op_arrow()).base.internal_op_add_u32_const_c2153(src_index as u32);
        Heap::CopyRange_CompressedObjectSlot(Isolate::heap(isolate), dst.base, dst_slot, src_slot, len as u32, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyArray {
    pub base: HeapObject,
    pub length_and_hash_: TaggedMember_Smi,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl PropertyArray {
    pub const kNoHashSentinel: i32 = 0;

    #[inline]
    pub unsafe fn OffsetOfDataStart_PropertyArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    /// Garbage collection support. Defined out of line so they can use
    /// OFFSET_OF_DATA_START, which references the FLEXIBLE_ARRAY_MEMBER
    /// declared below the class body.
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        Self::OffsetOfDataStart_PropertyArray().wrapping_add(length.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }

    #[inline]
    pub unsafe fn OffsetInWordsToIndex(offset_in_words: i32) -> i32 {
        offset_in_words.wrapping_sub(Self::OffsetOfDataStart_PropertyArray() / kTaggedSize)
    }
}
