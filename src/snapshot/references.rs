// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/references.h

use crate::src::base::bit_field::{BitField_SpecialValueType_0_2, BitField_u32_2_30};
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_const_iterator_0f50_ref, unordered_map_void_ptr_SerializerReference,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_HeapObject, DirectHandle_Object};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::utils::identity_map::IdentityMap_7bba;

// Values must be contiguous and start at 0 since they're directly used as
// array indices.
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
        Self { bit_field_: BitField_SpecialValueType_0_2::encode(type_) | BitField_u32_2_30::encode(value) }
    }

    #[inline]
    pub unsafe fn BackReference(index: u32) -> Self { Self::new(Self::kBackReference, index) }

    #[inline]
    pub unsafe fn OffHeapBackingStoreReference(index: u32) -> Self { Self::new(Self::kOffHeapBackingStore, index) }

    #[inline]
    pub unsafe fn AttachedReference(index: u32) -> Self { Self::new(Self::kAttachedReference, index) }

    #[inline]
    pub unsafe fn back_ref_index(self) -> u32 { BitField_u32_2_30::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn off_heap_backing_store_index(self) -> u32 { BitField_u32_2_30::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn is_attached_reference(self) -> bool {
        BitField_SpecialValueType_0_2::decode(self.bit_field_) as i32 == Self::kAttachedReference as i32
    }

    #[inline]
    pub unsafe fn attached_reference_index(self) -> u32 { BitField_u32_2_30::decode(self.bit_field_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerReferenceMap {
    pub map_: IdentityMap_7bba,
    pub backing_store_map_: unordered_map_void_ptr_SerializerReference,
    pub attached_reference_index_: i32,
}

impl SerializerReferenceMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_void_ptr_SerializerReference::dtor(&raw mut (*this).backing_store_map_);
        IdentityMap_7bba::dtor(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            map_: IdentityMap_7bba::new(Isolate::heap(isolate), rt::zeroed!(DefaultAllocationPolicy)),
            backing_store_map_: unordered_map_void_ptr_SerializerReference::new(),
            attached_reference_index_: 0,
        }
    }

    #[inline]
    pub unsafe fn LookupReference(this: *const Self, object: Tagged_HeapObject) -> *const SerializerReference {
        IdentityMap_7bba::Find(&raw const (*this).map_, Tagged_Object::new_TaggedImpl_1_usize(object.base))
    }

    #[inline]
    pub unsafe fn LookupReference_DirectHandle_HeapObject(
        this: *const Self,
        object: DirectHandle_HeapObject,
    ) -> *const SerializerReference {
        IdentityMap_7bba::Find_DirectHandle_Object(
            &raw const (*this).map_,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(object),
        )
    }

    #[inline]
    pub unsafe fn LookupBackingStore(this: *const Self, backing_store: *mut rt::c_void) -> *const SerializerReference {
        let it = unordered_map_void_ptr_SerializerReference::find(
            &raw const (*this).backing_store_map_,
            &raw const backing_store,
        );
        if op_eq___hash_map_const_iterator_0f50_ref(
            it,
            unordered_map_void_ptr_SerializerReference::end(&raw const (*this).backing_store_map_),
        ) {
            return std::ptr::null::<SerializerReference>();
        }
        &raw const (*it.op_arrow()).second
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, object: Tagged_HeapObject, reference: SerializerReference) {
        IdentityMap_7bba::Insert(&raw mut (*this).map_, Tagged_Object::new_TaggedImpl_1_usize(object.base), reference);
    }

    #[inline]
    pub unsafe fn AddBackingStore(
        this: *mut Self,
        mut backing_store: *mut rt::c_void,
        mut reference: SerializerReference,
    ) {
        unordered_map_void_ptr_SerializerReference::emplace_void_ptr_ref_f067(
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
        IdentityMap_7bba::Insert(&raw mut (*this).map_, Tagged_Object::new_TaggedImpl_1_usize(object.base), reference);
        reference
    }
}
