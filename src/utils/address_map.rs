// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/address-map.cc, src/utils/address-map.h

use crate::include::v8_maybe::{Maybe, v8_Just_T_140_d378b, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImpl_usize_u32_07f9, kDefaultHashMapCapacity,
};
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
        let mut root_index = root_index::kFirstStrongOrReadOnlyRoot;
        while root_index <= root_index::kLastStrongOrReadOnlyRoot {
            // Omit root entries that can be written after initialization. They must
            // not be referenced through the root list in the snapshot.
            // Since we map the raw address of an root item to its root list index, the
            // raw address must be constant, i.e. the object must be immovable.
            if RootsTable::IsImmortalImmovable(root_index) {
                let root = Isolate::root(isolate, root_index);
                let heap_object = Cast_HeapObject_Object_Tagged(root, SourceLocation::CurrentIfDebug());
                let maybe_index = PointerToIndexHashMap::<Tagged_HeapObject>::Get_Tagged_HeapObject(
                    (*this).map_ as *const PointerToIndexHashMap<Tagged_HeapObject>,
                    heap_object,
                );
                let index = root_index as u32;
                if maybe_index.v8_IsJust_const_90e4f() {
                    // Some are initialized to a previous value in the root list.
                } else {
                    PointerToIndexHashMap::<Tagged_HeapObject>::Set_Tagged_HeapObject(
                        (*this).map_ as *mut PointerToIndexHashMap<Tagged_HeapObject>,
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
pub struct PointerToIndexHashMap<Type> {
    pub base: TemplateHashMapImpl_usize_u32_07f9,
    pub _of: std::marker::PhantomData<Type>,
}

impl<Type: Copy> PointerToIndexHashMap<Type> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::ctor_u32_T_DefaultAllocationPolicy(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            kDefaultHashMapCapacity,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_usize_u32_07f9::base_dtor_f6829(this as *mut TemplateHashMapImpl_usize_u32_07f9);
    }

    #[inline]
    pub unsafe fn Hash(key: usize) -> u32 { key as u32 }
}

impl PointerToIndexHashMap<usize> {
    #[inline]
    pub unsafe fn Set(this: *mut Self, value: usize, index: u32) {
        let key = value;
        (*TemplateHashMapImpl_usize_u32_07f9::LookupOrInsert(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        ))
        .value = index;
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, value: usize) -> Maybe<u32> {
        let key = value;
        let entry = TemplateHashMapImpl_usize_u32_07f9::base_Lookup_usize_ref_u32_const_a653c(
            this as *const TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        );
        if entry.is_null() {
            return v8_Nothing_135_f3b17();
        }
        v8_Just_T_140_d378b::<u32>((*entry).value)
    }
}

impl PointerToIndexHashMap<Tagged_HeapObject> {
    #[inline]
    pub unsafe fn Set_Tagged_HeapObject(this: *mut Self, value: Tagged_HeapObject, index: u32) {
        let key = Self::Key(value);
        (*TemplateHashMapImpl_usize_u32_07f9::LookupOrInsert(
            this as *mut TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        ))
        .value = index;
    }

    #[inline]
    pub unsafe fn Get_Tagged_HeapObject(this: *const Self, value: Tagged_HeapObject) -> Maybe<u32> {
        let key = Self::Key(value);
        let entry = TemplateHashMapImpl_usize_u32_07f9::base_Lookup_usize_ref_u32_const_a653c(
            this as *const TemplateHashMapImpl_usize_u32_07f9,
            &raw const key,
            Self::Hash(key),
        );
        if entry.is_null() {
            return v8_Nothing_135_f3b17();
        }
        v8_Just_T_140_d378b::<u32>((*entry).value)
    }

    #[inline]
    pub unsafe fn Key(value: Tagged_HeapObject) -> usize { value.base.ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToIndexHashMap {
    pub base: PointerToIndexHashMap<usize>,
}

impl AddressToIndexHashMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerToIndexHashMap::<usize>::ctor(this as *mut PointerToIndexHashMap<usize>);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PointerToIndexHashMap::<usize>::dtor(this as *mut PointerToIndexHashMap<usize>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectToIndexHashMap {
    pub base: PointerToIndexHashMap<Tagged_HeapObject>,
}

impl HeapObjectToIndexHashMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerToIndexHashMap::<Tagged_HeapObject>::ctor(this as *mut PointerToIndexHashMap<Tagged_HeapObject>);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PointerToIndexHashMap::<Tagged_HeapObject>::dtor(this as *mut PointerToIndexHashMap<Tagged_HeapObject>);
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
        let maybe_index = PointerToIndexHashMap::<Tagged_HeapObject>::Get_Tagged_HeapObject(
            (*this).map_ as *const PointerToIndexHashMap<Tagged_HeapObject>,
            obj,
        );
        if maybe_index.v8_IsJust_const_90e4f() {
            *out_root_list = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe_index) as RootIndex;
            return true;
        }
        false
    }
}
