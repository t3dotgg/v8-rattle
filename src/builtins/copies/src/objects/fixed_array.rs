// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array.h

use crate::src::objects::dictionary::{NameDictionary, SimpleNameDictionary};
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_RegExpMatchInfo_Smi, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::kMaxFixedArrayCapacity;
use crate::src::objects::transitions::TransitionArray;
use std::mem::offset_of;

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    // Maximal allowed capacity, in number of elements. Chosen s.t. the byte size
    // fits into a Smi which is necessary for being able to create a free space
    // filler.
    pub const kMaxCapacity: u32 = kMaxFixedArrayCapacity;

    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl TaggedArrayBase_RegExpMatchInfo_Smi {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }
}

impl FixedArray {
    #[inline]
    pub unsafe fn OffsetOfDataStart_NameDictionary() -> i32 {
        offset_of!(NameDictionary, base.base.base.base.base.flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_SimpleNameDictionary() -> i32 {
        offset_of!(SimpleNameDictionary, base.base.base.base.flexible_array_member_data_) as i32
    }
}

impl WeakFixedArray {
    #[inline]
    pub unsafe fn OffsetOfDataStart_TransitionArray() -> i32 {
        offset_of!(TransitionArray, base.flexible_array_member_data_) as i32
    }
}
