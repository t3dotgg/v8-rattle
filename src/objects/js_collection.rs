// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collection-inl.h, src/objects/js-collection.h

use crate::src::objects::js_collection_iterator::OrderedHashTableIterator;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedMember;

impl JSCollection {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The backing hash table.
    #[inline]
    pub unsafe fn table(this: *const Self) -> Tagged_Object { (*this).table_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_table(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(
            &raw mut (*this).table_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSWeakCollection {
    /// The backing hash table mapping keys to values.
    #[inline]
    pub unsafe fn table(this: *const Self) -> Tagged_Object { (*this).table_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_table(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(
            &raw mut (*this).table_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollection {
    pub base: JSObject,
    pub table_: TaggedMember<Object>,
}

impl JSCollection {
    pub const kAddFunctionDescriptorIndex: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSet {
    pub base: JSCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetIterator {
    pub base: OrderedHashTableIterator<JSSetIterator, OrderedHashSet>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMap {
    pub base: JSCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIterator {
    pub base: OrderedHashTableIterator<JSMapIterator, OrderedHashMap>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakCollection {
    pub base: JSObject,
    pub table_: TaggedMember<Object>,
}

impl JSWeakCollection {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakMap {
    pub base: JSWeakCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakSet {
    pub base: JSWeakCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapKeyIterator {
    pub base: JSMapIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapKeyValueIterator {
    pub base: JSMapIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapValueIterator {
    pub base: JSMapIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetKeyValueIterator {
    pub base: JSSetIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetValueIterator {
    pub base: JSSetIterator,
}
