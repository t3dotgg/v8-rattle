// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-inl.h

use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::{CastTraits, CastTraits_HeapObject};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::{CastTraits_ByteArray, CastTraits_FixedArray, HeapObject};
use crate::src::objects::tagged::{ReadOnly, Tagged_HeapObject};

impl CastTraits<ReadOnly<ByteArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_HeapObject_d039b(value: Tagged_HeapObject) -> bool {
        HeapLayout::InReadOnlySpace(value) && CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value)
    }
}

impl CastTraits<ReadOnly<FixedArray>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_HeapObject_24d74(value: Tagged_HeapObject) -> bool {
        HeapLayout::InReadOnlySpace(value) && CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value)
    }
}

impl CastTraits<ReadOnly<HeapObject>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_HeapObject_b1059(value: Tagged_HeapObject) -> bool {
        HeapLayout::InReadOnlySpace(value) && CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value)
    }
}
