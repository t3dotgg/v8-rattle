// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/address-map.cc, src/utils/address-map.h

use crate::include::v8_maybe::{Just_u32, Maybe_u32, Nothing_u32};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::hashmap::{DefaultAllocationPolicy, KeyEqualityMatcher_isize, TemplateHashMapImpl_usize_u32_07f9};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable, op_inc, root_index};

impl RootIndexMap {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).map_ = Isolate::root_index_map(isolate);
        if !(*this).map_.is_null() {
            return;
        }
        let p_1 = rt::operator_new(size_of::<HeapObjectToIndexHashMap>()) as *mut HeapObjectToIndexHashMap;
        *p_1 = rt::zeroed!(HeapObjectToIndexHashMap);
        HeapObjectToIndexHashMap::ctor(p_1);
        (*this).map_ = p_1;
        let mut root_index: RootIndex = root_index::kFirstStrongOrReadOnlyRoot;
        while root_index <= root_index::kLastStrongOrReadOnlyRoot {
            // Omit root entries that can be written after initialization. They must
            // not be referenced through the root list in the snapshot.
            // Since we map the raw address of an root item to its root list index, the
            // raw address must be constant, i.e. the object must be immovable.
            if RootsTable::IsImmortalImmovable(root_index) {
                let root = Isolate::root(isolate, root_index);
                let heap_object = Cast_HeapObject_Object_Tagged(root, SourceLocation::CurrentIfDebug());
                let maybe_index = PointerToIndexHashMap_Tagged_HeapObject::Get(
                    (*this).map_ as *const PointerToIndexHashMap_Tagged_HeapObject,
                    heap_object,
                );
                let index = root_index as u32;
                if !maybe_index.IsJust() {
                    PointerToIndexHashMap_Tagged_HeapObject::Set(
                        (*this).map_ as *mut PointerToIndexHashMap_Tagged_HeapObject,
                        heap_object,
                        index,
                    );
                }
            }
            op_inc(&raw mut root_index);
        }
        Isolate::set_root_index_map(isolate, (*this).map_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerToIndexHashMap_usize {
    pub base: TemplateHashMapImpl_usize_u32_07f9,
}

impl PointerToIndexHashMap_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::ctor(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            TemplateHashMapImpl_usize_u32_07f9::kDefaultHashMapCapacity,
            rt::zeroed!(KeyEqualityMatcher_isize),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::dtor(this as *mut TemplateHashMapImpl_usize_u32_07f9);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerToIndexHashMap_Tagged_HeapObject {
    pub base: TemplateHashMapImpl_usize_u32_07f9,
}

impl PointerToIndexHashMap_Tagged_HeapObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::ctor(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            TemplateHashMapImpl_usize_u32_07f9::kDefaultHashMapCapacity,
            rt::zeroed!(KeyEqualityMatcher_isize),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::dtor(this as *mut TemplateHashMapImpl_usize_u32_07f9);
    }
}

impl PointerToIndexHashMap_usize {
    #[inline]
    pub unsafe fn Set(this: *mut Self, value: usize, index: u32) {
        let key = Self::Key(value);
        (*TemplateHashMapImpl_usize_u32_07f9::LookupOrInsert(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        ))
        .value = index;
    }
}

impl PointerToIndexHashMap_Tagged_HeapObject {
    #[inline]
    pub unsafe fn Set(this: *mut Self, value: Tagged_HeapObject, index: u32) {
        let key = Self::Key(value);
        (*TemplateHashMapImpl_usize_u32_07f9::LookupOrInsert(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        ))
        .value = index;
    }
}

impl PointerToIndexHashMap_usize {
    #[inline]
    pub unsafe fn Get(this: *const Self, value: usize) -> Maybe_u32 {
        let key = Self::Key(value);
        let entry = TemplateHashMapImpl_usize_u32_07f9::Lookup(
            this as *const TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        );
        if entry.is_null() {
            return Nothing_u32();
        }
        Just_u32((*entry).value)
    }
}

impl PointerToIndexHashMap_Tagged_HeapObject {
    #[inline]
    pub unsafe fn Get(this: *const Self, value: Tagged_HeapObject) -> Maybe_u32 {
        let key = Self::Key(value);
        let entry = TemplateHashMapImpl_usize_u32_07f9::Lookup(
            this as *const TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        );
        if entry.is_null() {
            return Nothing_u32();
        }
        Just_u32((*entry).value)
    }
}

impl PointerToIndexHashMap_usize {
    #[inline]
    pub unsafe fn Hash(key: usize) -> u32 { key as u32 }
}

impl PointerToIndexHashMap_Tagged_HeapObject {
    #[inline]
    pub unsafe fn Hash(key: usize) -> u32 { key as u32 }
}

impl PointerToIndexHashMap_usize {
    #[inline]
    pub unsafe fn Key(value: usize) -> usize { value }
}

impl PointerToIndexHashMap_Tagged_HeapObject {
    #[inline]
    pub unsafe fn Key(value: Tagged_HeapObject) -> usize { value.base.ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToIndexHashMap {
    pub base: PointerToIndexHashMap_usize,
}

impl AddressToIndexHashMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { PointerToIndexHashMap_usize::ctor(this as *mut PointerToIndexHashMap_usize); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerToIndexHashMap_usize::dtor(this as *mut PointerToIndexHashMap_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectToIndexHashMap {
    pub base: PointerToIndexHashMap_Tagged_HeapObject,
}

impl HeapObjectToIndexHashMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerToIndexHashMap_Tagged_HeapObject::ctor(this as *mut PointerToIndexHashMap_Tagged_HeapObject);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PointerToIndexHashMap_Tagged_HeapObject::dtor(this as *mut PointerToIndexHashMap_Tagged_HeapObject);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootIndexMap {
    pub map_: *mut HeapObjectToIndexHashMap,
}

impl RootIndexMap {
    #[inline]
    pub unsafe fn Lookup(this: *const Self, obj: Tagged_HeapObject, out_root_list: *mut RootIndex) -> bool {
        let maybe_index = PointerToIndexHashMap_Tagged_HeapObject::Get(
            (*this).map_ as *const PointerToIndexHashMap_Tagged_HeapObject,
            obj,
        );
        if maybe_index.IsJust() {
            *out_root_list = Maybe_u32::FromJust_const(&raw const maybe_index) as RootIndex;
            return true;
        }
        false
    }
}
