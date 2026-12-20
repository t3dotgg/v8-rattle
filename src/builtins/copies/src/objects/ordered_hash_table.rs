// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table.h

use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::ordered_hash_table::OrderedHashTable_OrderedHashSet_1;

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfElementsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfElementsIndex())
    }

    #[inline]
    pub unsafe fn NextTableOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NextTableIndex())
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfDeletedElementsIndex())
    }

    #[inline]
    pub unsafe fn NumberOfBucketsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfBucketsIndex())
    }
}
