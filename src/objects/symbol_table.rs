// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/symbol-table.cc

use crate::src::handles::handles::DirectHandle;
use crate::src::objects::hash_table::{
    BaseShape, HashTable, HashTableBase, RegisteredSymbolTable, RegisteredSymbolTableShape,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::get_read_only_roots;

impl RegisteredSymbolTable {
    pub unsafe fn slow_reverse_lookup(this: *mut Self, value: TaggedObject) -> TaggedObject {
        let roots = get_read_only_roots();
        let mut range = HashTableBase::iterate_entries(&raw const (*this).base.base);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::to_key_read_only_roots::<
                    { HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE },
                    { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<String>>,
                >(this as *mut HashTable<Self, RegisteredSymbolTableShape>, roots, i, &raw mut k)
                {
                    break 'next;
                }
                let e = Self::value_at(this, i);
                if e.base.eq(value.base) {
                    return k;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}
