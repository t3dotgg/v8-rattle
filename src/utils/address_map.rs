// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/address-map.cc, src/utils/address-map.h

use std::marker::PhantomData;
use crate::include::v8_maybe::{Maybe, just_copy, nothing_2};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImplIsizeUsize,
};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable, inc};
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_heap_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerToIndexHashMap<Type> {
    pub base: TemplateHashMapImplIsizeUsize,
    pub _of: PhantomData<Type>,
}

impl<Type: Copy> PointerToIndexHashMap<Type> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TemplateHashMapImplIsizeUsize::construct_with_initial_capacity(
            this as *mut TemplateHashMapImplIsizeUsize,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplIsizeUsize::destroy(this as *mut TemplateHashMapImplIsizeUsize);
    }

    #[inline]
    pub unsafe fn hash(key: usize) -> u32 { key as u32 }
}

impl PointerToIndexHashMap<usize> {
    #[inline]
    pub unsafe fn set(this: *mut Self, value: usize, index: u32) {
        let key = value;
        (*TemplateHashMapImplIsizeUsize::lookup_or_insert(
            this as *mut TemplateHashMapImplIsizeUsize,
            &raw const key,
            Self::hash(key),
        ))
        .value = index;
    }

    #[inline]
    pub unsafe fn get(this: *const Self, value: usize) -> Maybe<u32> {
        let key = value;
        let entry = TemplateHashMapImplIsizeUsize::lookup_2(
            this as *const TemplateHashMapImplIsizeUsize,
            &raw const key,
            Self::hash(key),
        );
        if entry.is_null() {
            return nothing_2();
        }
        just_copy((*entry).value)
    }
}

impl PointerToIndexHashMap<TaggedHeapObject> {
    #[inline]
    pub unsafe fn set(this: *mut Self, value: TaggedHeapObject, index: u32) {
        let key = Self::key(value);
        (*TemplateHashMapImplIsizeUsize::lookup_or_insert(
            this as *mut TemplateHashMapImplIsizeUsize,
            &raw const key,
            Self::hash(key),
        ))
        .value = index;
    }

    #[inline]
    pub unsafe fn get(this: *const Self, value: TaggedHeapObject) -> Maybe<u32> {
        let key = Self::key(value);
        let entry = TemplateHashMapImplIsizeUsize::lookup_2(
            this as *const TemplateHashMapImplIsizeUsize,
            &raw const key,
            Self::hash(key),
        );
        if entry.is_null() {
            return nothing_2();
        }
        just_copy((*entry).value)
    }

    #[inline]
    pub unsafe fn key(value: TaggedHeapObject) -> usize { value.base.ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToIndexHashMap {
    pub base: PointerToIndexHashMap<usize>,
}

impl AddressToIndexHashMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerToIndexHashMap::construct(this as *mut PointerToIndexHashMap<usize>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PointerToIndexHashMap::destroy(this as *mut PointerToIndexHashMap<usize>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectToIndexHashMap {
    pub base: PointerToIndexHashMap<TaggedHeapObject>,
}

impl HeapObjectToIndexHashMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerToIndexHashMap::construct(this as *mut PointerToIndexHashMap<TaggedHeapObject>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PointerToIndexHashMap::destroy(this as *mut PointerToIndexHashMap<TaggedHeapObject>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootIndexMap {
    pub map: *mut HeapObjectToIndexHashMap,
}

impl RootIndexMap {
    #[inline]
    pub unsafe fn lookup(this: *const Self, obj: TaggedHeapObject, out_root_list: *mut RootIndex) -> bool {
        let maybe_index = PointerToIndexHashMap::<TaggedHeapObject>::get(
            (*this).map as *const PointerToIndexHashMap<TaggedHeapObject>,
            obj,
        );
        if maybe_index.is_just() {
            *out_root_list = RootIndex::from_raw(Maybe::from_just(&raw const maybe_index) as u16);
            return true;
        }
        false
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).map = Isolate::root_index_map(isolate);
        if !(*this).map.is_null() {
            return;
        }
        let p = rt::operator_new(size_of::<HeapObjectToIndexHashMap>()) as *mut HeapObjectToIndexHashMap;
        *p = rt::zeroed!(HeapObjectToIndexHashMap);
        HeapObjectToIndexHashMap::construct(p);
        (*this).map = p;
        let mut root_index = RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT;
        while root_index as u16 <= RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT as u16 {
            // Omit root entries that can be written after initialization. They must
            // not be referenced through the root list in the snapshot.
            // Since we map the raw address of an root item to its root list index, the
            // raw address must be constant, i.e. the object must be immovable.
            if RootsTable::is_immortal_immovable(root_index) {
                let root = Isolate::root(isolate, root_index);
                rt::dcheck!(is_heap_object(root));
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(root);
                let maybe_index = PointerToIndexHashMap::<TaggedHeapObject>::get(
                    (*this).map as *const PointerToIndexHashMap<TaggedHeapObject>,
                    heap_object,
                );
                let index = root_index as u32;
                if maybe_index.is_just() {
                    // Some are initialized to a previous value in the root list.
                    // DCHECK_LT(maybe_index.from_just(), index);
                } else {
                    PointerToIndexHashMap::<TaggedHeapObject>::set(
                        (*this).map as *mut PointerToIndexHashMap<TaggedHeapObject>,
                        heap_object,
                        index,
                    );
                }
            }
            inc(&raw mut root_index);
        }
        Isolate::set_root_index_map(isolate, (*this).map);
    }
}
