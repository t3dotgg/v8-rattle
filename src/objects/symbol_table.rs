// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/symbol-table.cc

use crate::src::objects::hash_table::{HashTableBase, HashTable_c424, RegisteredSymbolTable};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::GetReadOnlyRoots;

impl RegisteredSymbolTable {
    pub unsafe fn SlowReverseLookup(this: *mut Self, value: Tagged_Object) -> Tagged_Object {
        let roots = GetReadOnlyRoots();
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*this).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable_c424::ToKey_ReadOnlyRoots(this as *mut HashTable_c424, roots, i, &raw mut k) {
                    break 'next;
                }
                let e = Self::ValueAt(this, i);
                if e.base.op_eq_1_usize(value.base) {
                    return k;
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
    }
}
