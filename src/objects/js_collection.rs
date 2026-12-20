// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collection-inl.h, src/objects/js-collection.h

use crate::src::objects::js_collection_iterator::{
    OrderedHashTableIterator_JSMapIterator_OrderedHashMap, OrderedHashTableIterator_JSSetIterator_OrderedHashSet,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedMember_Object;

impl JSCollection {
    #[inline]
    pub unsafe fn table(this: *const Self) -> Tagged_Object { (*this).table_.load() }

    #[inline]
    pub unsafe fn set_table(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).table_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSWeakCollection {
    #[inline]
    pub unsafe fn table(this: *const Self) -> Tagged_Object { (*this).table_.load() }

    #[inline]
    pub unsafe fn set_table(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).table_, &raw mut (*this).base.base.base, value, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollection {
    pub base: JSObject,
    pub table_: TaggedMember_Object,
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
    pub base: OrderedHashTableIterator_JSSetIterator_OrderedHashSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMap {
    pub base: JSCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIterator {
    pub base: OrderedHashTableIterator_JSMapIterator_OrderedHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakCollection {
    pub base: JSObject,
    pub table_: TaggedMember_Object,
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
