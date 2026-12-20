// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array.h

use crate::src::objects::dictionary::{NameDictionary, SimpleNameDictionary};
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase, TaggedArrayBase_ArrayList_Object_HeapObject, WeakFixedArray,
};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::transitions::TransitionArray;
use rt::offset_of;

impl TaggedArrayBase_ArrayList_Object_HeapObject {
    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_c54c0(index: i32) -> i32 { Self::internal_SizeFor_i32_49a29(index) }
}

impl TaggedArrayBase<RegExpMatchInfo, Smi> {
    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_afcaa(index: i32) -> i32 { Self::internal_SizeFor_i32_1cede(index) }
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
