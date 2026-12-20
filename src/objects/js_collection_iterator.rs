// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collection-iterator-inl.h, src/objects/js-collection-iterator.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedMember;

impl JSCollectionIterator {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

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

    #[inline]
    pub unsafe fn index(this: *const Self) -> Tagged_Object { (*this).index_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(
            &raw mut (*this).index_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollectionIterator {
    pub base: JSObject,
    pub table_: TaggedMember<Object>,
    pub index_: TaggedMember<Object>,
}

impl JSCollectionIterator {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

/// OrderedHashTableIterator is an iterator that iterates over the keys and
/// values of an OrderedHashTable.
///
/// The iterator has a reference to the underlying OrderedHashTable data,
/// [table], as well as the current [index] the iterator is at.
///
/// When the OrderedHashTable is rehashed it adds a reference from the old table
/// to the new table as well as storing enough data about the changes so that the
/// iterator [index] can be adjusted accordingly.
///
/// When the [Next] result from the iterator is requested, the iterator checks if
/// there is a newer table that it needs to transition to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableIterator<Derived, TableType> {
    pub base: JSCollectionIterator,
    pub _of: std::marker::PhantomData<(Derived, TableType)>,
}

impl<Derived: Copy, TableType: Copy> OrderedHashTableIterator<Derived, TableType> {
    /// Move the index forward one.
    #[inline]
    pub unsafe fn MoveNext(this: *mut Self) {
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromInt(
                    Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator)).wrapping_add(1),
                )
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
}
