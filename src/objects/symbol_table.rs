// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/symbol-table.cc

use crate::src::handles::handles::DirectHandle;
use crate::src::objects::hash_table::{BaseShape, HashTable, RegisteredSymbolTable, RegisteredSymbolTableShape};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::get_read_only_roots;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

impl RegisteredSymbolTable {
    pub unsafe fn slow_reverse_lookup(&self, value: TaggedObject) -> TaggedObject {
        let roots = get_read_only_roots();
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !self.to_key_read_only_roots::<{ HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, BaseShape<DirectHandle<String>>>(roots, i, k.p()) {
                    break 'next;
                }
                let e = self.value_at(i);
                if e.eq(value.base) {
                    return k;
                }
            }
            begin.inc();
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}
