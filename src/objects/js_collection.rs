// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collection-inl.h, src/objects/js-collection.h

use crate::src::objects::js_collection_iterator::OrderedHashTableIterator;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollection {
    pub base: JSObject,
    pub table: TaggedMember<Object>,
}

rt::derives!(JSCollection, base: JSObject);

impl JSCollection {
    pub const ADD_FUNCTION_DESCRIPTOR_INDEX: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSet {
    pub base: JSCollection,
}

rt::derives!(JSSet, base: JSCollection);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetIterator {
    pub base: OrderedHashTableIterator<JSSetIterator, OrderedHashSet>,
}

rt::derives!(JSSetIterator, base: OrderedHashTableIterator<JSSetIterator, OrderedHashSet>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMap {
    pub base: JSCollection,
}

rt::derives!(JSMap, base: JSCollection);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIterator {
    pub base: OrderedHashTableIterator<JSMapIterator, OrderedHashMap>,
}

rt::derives!(JSMapIterator, base: OrderedHashTableIterator<JSMapIterator, OrderedHashMap>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakCollection {
    pub base: JSObject,
    pub table: TaggedMember<Object>,
}

rt::derives!(JSWeakCollection, base: JSObject);

impl JSWeakCollection {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakMap {
    pub base: JSWeakCollection,
}

rt::derives!(JSWeakMap, base: JSWeakCollection);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakSet {
    pub base: JSWeakCollection,
}

rt::derives!(JSWeakSet, base: JSWeakCollection);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapKeyIterator {
    pub base: JSMapIterator,
}

rt::derives!(JSMapKeyIterator, base: JSMapIterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapKeyValueIterator {
    pub base: JSMapIterator,
}

rt::derives!(JSMapKeyValueIterator, base: JSMapIterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapValueIterator {
    pub base: JSMapIterator,
}

rt::derives!(JSMapValueIterator, base: JSMapIterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetKeyValueIterator {
    pub base: JSSetIterator,
}

rt::derives!(JSSetKeyValueIterator, base: JSSetIterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetValueIterator {
    pub base: JSSetIterator,
}

rt::derives!(JSSetValueIterator, base: JSSetIterator);

impl JSCollection {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The backing hash table.
    #[inline]
    pub unsafe fn table(&self) -> TaggedObject { self.table.load_object() }

    #[inline]
    pub unsafe fn set_table(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.table.store_object(self.base.base.base.p(), value, mode);
    }
}

impl JSWeakCollection {
    /// The backing hash table mapping keys to values.
    #[inline]
    pub unsafe fn table(&self) -> TaggedObject { self.table.load_object() }

    #[inline]
    pub unsafe fn set_table(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.table.store_object(self.base.base.base.p(), value, mode);
    }
}
