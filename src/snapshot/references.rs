// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/references.h

use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, unordered_map_void_ptr_SerializerReference};
use crate::src::base::bit_field::{
    BitField_PromiseState_0_2, BitField_u32_2_30, base_kMask_faa4e, base_kShift_185f4, base_kShift_e82a8,
};
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::utils::identity_map::internal_IdentityMap_03147;

/// Values must be contiguous and start at 0 since they're directly used as
/// array indices.
pub type SnapshotSpace = u8;
pub mod snapshot_space {
    pub const kReadOnlyHeap: u8 = 0;
    pub const kOld: u8 = 1;
    pub const kCode: u8 = 2;
    pub const kTrusted: u8 = 3;
}

pub const kNumberOfSnapshotSpaces: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerReference {
    pub bit_field_: u32,
}

pub type SerializerReference_SpecialValueType = u32;
impl SerializerReference {
    pub const kBackReference: SerializerReference_SpecialValueType = 0;
    pub const kAttachedReference: SerializerReference_SpecialValueType = 1;
    pub const kOffHeapBackingStore: SerializerReference_SpecialValueType = 2;
    pub const kBuiltinReference: SerializerReference_SpecialValueType = 3;

    #[inline]
    pub unsafe fn new(type_: SerializerReference_SpecialValueType, value: u32) -> Self {
        Self {
            bit_field_: BitField_PromiseState_0_2::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(type_)
                | BitField_u32_2_30::base_encode_u32_83011::<
                    { BitField_u32_2_30::base_kMax_dfe65 },
                    { base_kShift_e82a8 },
                >(value),
        }
    }

    #[inline]
    pub unsafe fn BackReference(index: u32) -> Self { Self::new(Self::kBackReference, index) }

    #[inline]
    pub unsafe fn OffHeapBackingStoreReference(index: u32) -> Self { Self::new(Self::kOffHeapBackingStore, index) }

    #[inline]
    pub unsafe fn AttachedReference(index: u32) -> Self { Self::new(Self::kAttachedReference, index) }

    #[inline]
    pub unsafe fn back_ref_index(self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn off_heap_backing_store_index(self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(self.bit_field_)
    }

    #[inline]
    pub unsafe fn is_attached_reference(self) -> bool {
        BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_addfc },
            { base_kShift_185f4 },
        >(self.bit_field_)
            == Self::kAttachedReference
    }

    #[inline]
    pub unsafe fn attached_reference_index(self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(self.bit_field_)
    }
}

// SerializerReference has to fit in an IdentityMap value field.
const _: () = assert!(size_of::<SerializerReference>() <= size_of::<*mut rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerReferenceMap {
    pub map_: internal_IdentityMap_03147<SerializerReference, DefaultAllocationPolicy>,
    pub backing_store_map_: unordered_map_void_ptr_SerializerReference,
    pub attached_reference_index_: i32,
}

impl SerializerReferenceMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_void_ptr_SerializerReference::__Cr_dtor_0fbf7(&raw mut (*this).backing_store_map_);
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_dtor_d39d3(
            &raw mut (*this).map_,
        );
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { map_: internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::internal_new_Heap_ptr_DefaultAllocationPolicy_a9304(Isolate::heap(isolate), rt::zeroed!(DefaultAllocationPolicy)), backing_store_map_: unordered_map_void_ptr_SerializerReference::new(), attached_reference_index_: 0 }
    }

    #[inline]
    pub unsafe fn LookupReference(this: *const Self, object: Tagged_HeapObject) -> *const SerializerReference {
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::Find(
            &raw const (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        )
    }

    #[inline]
    pub unsafe fn LookupReference_DirectHandle_HeapObject(
        this: *const Self,
        object: DirectHandle<HeapObject>,
    ) -> *const SerializerReference {
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::Find_DirectHandle_Object(
            &raw const (*this).map_,
            DirectHandle::<Object>::new_T_669::<HeapObject>(object),
        )
    }

    #[inline]
    pub unsafe fn LookupBackingStore(this: *const Self, backing_store: *mut rt::c_void) -> *const SerializerReference {
        let it = unordered_map_void_ptr_SerializerReference::__Cr_find_T_const_cec81(
            &raw const (*this).backing_store_map_,
            &raw const backing_store,
        );
        if __Cr_op_eq_T_T_7a4cb::<*mut rt::c_void, SerializerReference>(
            it,
            unordered_map_void_ptr_SerializerReference::end_const(&raw const (*this).backing_store_map_),
        ) {
            return std::ptr::null::<SerializerReference>();
        }
        &raw const (*it.op_arrow()).second
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, object: Tagged_HeapObject, reference: SerializerReference) {
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::Insert(
            &raw mut (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
            reference,
        );
    }

    #[inline]
    pub unsafe fn AddBackingStore(
        this: *mut Self,
        mut backing_store: *mut rt::c_void,
        mut reference: SerializerReference,
    ) {
        unordered_map_void_ptr_SerializerReference::__Cr_emplace_T_T_1090_45f15(
            &raw mut (*this).backing_store_map_,
            &raw mut backing_store,
            &raw mut reference,
        );
    }

    #[inline]
    pub unsafe fn AddAttachedReference(this: *mut Self, object: Tagged_HeapObject) -> SerializerReference {
        let v_1 = (*this).attached_reference_index_;
        (*this).attached_reference_index_ = v_1.wrapping_add(1);
        let reference = SerializerReference::AttachedReference(v_1 as u32);
        internal_IdentityMap_03147::<SerializerReference, DefaultAllocationPolicy>::Insert(
            &raw mut (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
            reference,
        );
        reference
    }
}
