// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collection-iterator-inl.h, src/objects/js-collection-iterator.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollectionIterator {
    pub base: JSObject,
    pub table: TaggedMember<Object>,
    pub index: TaggedMember<Object>,
}

rt::derives!(JSCollectionIterator, base: JSObject);

impl JSCollectionIterator {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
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
    pub _of: PhantomData<(Derived, TableType)>,
}

rt::derives!([Derived: Copy, TableType: Copy] OrderedHashTableIterator<Derived, TableType>, base: JSCollectionIterator);

impl<Derived: Copy, TableType: Copy> OrderedHashTableIterator<Derived, TableType> {
    /// Move the index forward one.
    #[inline]
    pub unsafe fn move_next(&self) {
        self.set_index(
            TaggedObject::from_tagged_impl(Smi::from_int(Smi::to_int(self.index()).wrapping_add(1)).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSCollectionIterator {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn table(&self) -> TaggedObject { self.table.load_object() }

    #[inline]
    pub unsafe fn set_table(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.table.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn index(&self) -> TaggedObject { self.index.load_object() }

    #[inline]
    pub unsafe fn set_index(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.index.store_object(self.base.base.base.p(), value, mode);
    }
}
