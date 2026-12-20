// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/references.h

use crate::lib::unordered_map::{UnorderedMapSerializerReference, eq_hash_const_iterator};
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::utils::identity_map::IdentityMap;

/// Values must be contiguous and start at 0 since they're directly used as
/// array indices.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SnapshotSpace {
    ReadOnlyHeap = 0,
    Old = 1,
    Code = 2,
    Trusted = 3,
}

impl SnapshotSpace {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Trusted as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const NUMBER_OF_SNAPSHOT_SPACES: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerReference {
    pub bit_field: u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpecialValueType {
    BackReference,
    AttachedReference,
    OffHeapBackingStore,
    BuiltinReference,
}

impl SpecialValueType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::BuiltinReference as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl SerializerReference {
    #[inline]
    pub unsafe fn new(type_: SpecialValueType, value: u32) -> Self {
        Self {
            bit_field: <BitField<SpecialValueType, 0, 2>>::encode(type_)
                | BitField::<u32, 2, 30, u32>::encode::<{ BitField::<u32, 2, 30, u32>::MAX }, { BIT_FIELD_SHIFT_2 }>(
                    value,
                ),
        }
    }

    #[inline]
    pub unsafe fn back_reference(index: u32) -> Self { Self::new(SpecialValueType::BackReference, index) }

    #[inline]
    pub unsafe fn off_heap_backing_store_reference(index: u32) -> Self {
        Self::new(SpecialValueType::OffHeapBackingStore, index)
    }

    #[inline]
    pub unsafe fn attached_reference(index: u32) -> Self { Self::new(SpecialValueType::AttachedReference, index) }

    #[inline]
    pub unsafe fn back_ref_index(self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn off_heap_backing_store_index(self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_attached_reference(self) -> bool {
        matches!(<BitField<SpecialValueType, 0, 2>>::decode(self.bit_field), SpecialValueType::AttachedReference)
    }

    #[inline]
    pub unsafe fn attached_reference_index(self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.bit_field)
    }
}

// SerializerReference has to fit in an IdentityMap value field.
const _: () = assert!(size_of::<SerializerReference>() <= size_of::<*mut rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerReferenceMap {
    pub map: IdentityMap<SerializerReference, DefaultAllocationPolicy>,
    pub backing_store_map: UnorderedMapSerializerReference,
    pub attached_reference_index: i32,
}

impl SerializerReferenceMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapSerializerReference::destroy(&raw mut (*this).backing_store_map);
        IdentityMap::<SerializerReference, DefaultAllocationPolicy>::destroy(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            map: IdentityMap::<SerializerReference, DefaultAllocationPolicy>::new(
                Isolate::heap_mut(isolate),
                rt::zeroed!(DefaultAllocationPolicy),
            ),
            backing_store_map: UnorderedMapSerializerReference::new(),
            attached_reference_index: 0,
        }
    }

    #[inline]
    pub unsafe fn lookup_reference(this: *const Self, object: TaggedHeapObject) -> *const SerializerReference {
        IdentityMap::<SerializerReference, DefaultAllocationPolicy>::find_tagged(
            &raw const (*this).map,
            TaggedObject::from_tagged_impl(object.base),
        )
    }

    #[inline]
    pub unsafe fn lookup_reference_direct_handle(
        this: *const Self,
        object: DirectHandle<HeapObject>,
    ) -> *const SerializerReference {
        IdentityMap::<SerializerReference, DefaultAllocationPolicy>::find(
            &raw const (*this).map,
            DirectHandle::<Object>::from_direct_handle_heap_object(object),
        )
    }

    #[inline]
    pub unsafe fn lookup_backing_store(
        this: *const Self,
        backing_store: *mut rt::c_void,
    ) -> *const SerializerReference {
        let it = UnorderedMapSerializerReference::find(&raw const (*this).backing_store_map, &raw const backing_store);
        if eq_hash_const_iterator::<*mut rt::c_void, SerializerReference>(
            it,
            UnorderedMapSerializerReference::end(&raw const (*this).backing_store_map),
        ) {
            return std::ptr::null::<SerializerReference>();
        }
        &raw const (*it.arrow()).second
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, object: TaggedHeapObject, reference: SerializerReference) {
        IdentityMap::<SerializerReference, DefaultAllocationPolicy>::insert_tagged(
            &raw mut (*this).map,
            TaggedObject::from_tagged_impl(object.base),
            reference,
        );
    }

    #[inline]
    pub unsafe fn add_backing_store(
        this: *mut Self,
        mut backing_store: *mut rt::c_void,
        mut reference: SerializerReference,
    ) {
        UnorderedMapSerializerReference::emplace::<
            *mut *mut rt::c_void,
            *mut SerializerReference,
            *mut *mut rt::c_void,
            *mut SerializerReference,
            *mut rt::c_void,
            SerializerReference,
        >(&raw mut (*this).backing_store_map, &raw mut backing_store, &raw mut reference);
    }

    #[inline]
    pub unsafe fn add_attached_reference(this: *mut Self, object: TaggedHeapObject) -> SerializerReference {
        let v = (*this).attached_reference_index;
        (*this).attached_reference_index = v.wrapping_add(1);
        let reference = SerializerReference::attached_reference(v as u32);
        IdentityMap::<SerializerReference, DefaultAllocationPolicy>::insert_tagged(
            &raw mut (*this).map,
            TaggedObject::from_tagged_impl(object.base),
            reference,
        );
        reference
    }
}
