// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/address-map.cc, src/utils/address-map.h

use std::marker::PhantomData;
use crate::include::v8_maybe::{Maybe, just_copy, nothing};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImplIsizeUsize,
};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable, inc};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_heap_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerToIndexHashMap<Type> {
    pub base: TemplateHashMapImplIsizeUsize,
    pub _of: PhantomData<Type>,
}

rt::derives!([Type: Copy] PointerToIndexHashMap<Type>, base: TemplateHashMapImplIsizeUsize);

impl<Type: Copy> PointerToIndexHashMap<Type> {
    #[inline]
    pub unsafe fn construct(&self) {
        TemplateHashMapImplIsizeUsize::construct_with_initial_capacity(
            self,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { TemplateHashMapImplIsizeUsize::destroy(self); }

    #[inline]
    pub unsafe fn hash(key: usize) -> u32 { key as u32 }
}

impl PointerToIndexHashMap<usize> {
    #[inline]
    pub unsafe fn set(&self, value: usize, index: u32) {
        let key = value;
        self.lookup_or_insert(key.p(), Self::hash(key)).m().value = index;
    }

    #[inline]
    pub unsafe fn get(&self, value: usize) -> Maybe<u32> {
        let key = value;
        let entry = self.lookup(key.p(), Self::hash(key));
        if entry.is_null() {
            return nothing::<u32>();
        }
        just_copy(entry.value)
    }
}

impl PointerToIndexHashMap<TaggedHeapObject> {
    #[inline]
    pub unsafe fn set(&self, value: TaggedHeapObject, index: u32) {
        let key = Self::key(value);
        self.lookup_or_insert(key.p(), Self::hash(key)).m().value = index;
    }

    #[inline]
    pub unsafe fn get(&self, value: TaggedHeapObject) -> Maybe<u32> {
        let key = Self::key(value);
        let entry = self.lookup(key.p(), Self::hash(key));
        if entry.is_null() {
            return nothing::<u32>();
        }
        just_copy(entry.value)
    }

    #[inline]
    pub unsafe fn key(value: TaggedHeapObject) -> usize { value.base.ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToIndexHashMap {
    pub base: PointerToIndexHashMap<usize>,
}

rt::derives!(AddressToIndexHashMap, base: PointerToIndexHashMap<usize>);

impl AddressToIndexHashMap {
    #[inline]
    pub unsafe fn construct(&self) { PointerToIndexHashMap::<usize>::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { PointerToIndexHashMap::<usize>::destroy(self); }
}

/// Most objects that somebody looks up here aren't in the map. A filter with a
/// few bits for each entry tells so without a search in the table, which is too
/// large for the first-level cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectToIndexHashMap {
    pub base: PointerToIndexHashMap<TaggedHeapObject>,
    pub filter: [usize; ((1i32 << HeapObjectToIndexHashMap::FILTER_SIZE_LOG2) / 64) as usize],
}

rt::derives!(HeapObjectToIndexHashMap, base: PointerToIndexHashMap<TaggedHeapObject>);

impl HeapObjectToIndexHashMap {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerToIndexHashMap::<TaggedHeapObject>::construct(self);
        self.m().filter = [0; ((1i32 << Self::FILTER_SIZE_LOG2) / 64) as usize];
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerToIndexHashMap::<TaggedHeapObject>::destroy(self); }

    #[inline]
    pub unsafe fn set(&self, value: TaggedHeapObject, index: u32) {
        let bit = Self::filter_bit(value);
        *self.filter.p().cast::<usize>().offset((bit / 64) as isize).m() |= 1 << (bit % 64);
        PointerToIndexHashMap::<TaggedHeapObject>::set(self, value, index);
    }

    #[inline]
    pub unsafe fn get(&self, value: TaggedHeapObject) -> Maybe<u32> {
        let bit = Self::filter_bit(value);
        if (*self.filter.p().cast::<usize>().offset((bit / 64) as isize) & (1 << (bit % 64))) == 0 {
            return nothing::<u32>();
        }
        PointerToIndexHashMap::<TaggedHeapObject>::get(self, value)
    }

    pub const FILTER_SIZE_LOG2: i32 = 13;

    #[inline]
    pub unsafe fn filter_bit(value: TaggedHeapObject) -> u32 {
        (value.base.ptr() as u32).wrapping_mul(0x9E3779B1).wrapping_shr((32 - Self::FILTER_SIZE_LOG2) as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootIndexMap {
    pub map: Ptr<HeapObjectToIndexHashMap>,
}

impl RootIndexMap {
    #[inline]
    pub unsafe fn lookup(&self, obj: TaggedHeapObject, out_root_list: Ptr<RootIndex>) -> bool {
        let maybe_index = self.map.get(obj);
        if maybe_index.is_just() {
            *out_root_list.m() = RootIndex::from_raw(maybe_index.from_just() as u16);
            return true;
        }
        false
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().map = isolate.root_index_map();
        if !self.map.is_null() {
            return;
        }
        let p = rt::operator_new(size_of::<HeapObjectToIndexHashMap>()).cast::<HeapObjectToIndexHashMap>();
        *p.m() = rt::zeroed!(HeapObjectToIndexHashMap);
        p.construct();
        self.m().map = p;
        let mut root_index = RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT;
        while root_index as u16 <= RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT as u16 {
            // Omit root entries that can be written after initialization. They must
            // not be referenced through the root list in the snapshot.
            // Since we map the raw address of an root item to its root list index, the
            // raw address must be constant, i.e. the object must be immovable.
            if RootsTable::is_immortal_immovable(root_index) {
                let root = isolate.root(root_index);
                rt::dcheck!(is_heap_object(root));
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(root);
                let maybe_index = self.map.get(heap_object);
                let index = root_index as u32;
                if maybe_index.is_just() {
                    // Some are initialized to a previous value in the root list.
                    // DCHECK_LT(maybe_index.from_just(), index);
                } else {
                    self.map.set(heap_object, index);
                }
            }
            inc(root_index.p());
        }
        isolate.set_root_index_map(self.map);
    }
}
