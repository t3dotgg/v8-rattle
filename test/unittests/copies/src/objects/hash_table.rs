// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hash-table-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::objects::hash_table::{HashTable_ObjectHashTable_132a, ObjectHashTableShapeBase};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::roots::roots::ReadOnlyRoots;

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, ObjectHashTableShapeBase::Hash(roots, key) as i32)
    }
}
