// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hash-table-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::hash_table::{
    HashTable, ObjectHashTable, ObjectHashTableShape, ObjectHashTableShapeBase, kElementsStartIndex, kEntrySize,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl HashTable<ObjectHashTable, ObjectHashTableShape> {
    #[inline]
    pub unsafe fn FindEntry_Isolate_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_4665b::<{ kEntrySize }, { kElementsStartIndex }>(
            this,
            roots,
            key,
            ObjectHashTableShapeBase::Hash(roots, key) as i32,
        )
    }
}
