// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/sort-state.h

use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged_field::{
    TaggedMember_Boolean, TaggedMember_FixedArray, TaggedMember_JSReceiver, TaggedMember_Map, TaggedMember_Number,
    TaggedMember_Smi, TaggedMember_bb0e,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortState {
    pub base: HeapObject,
    pub receiver_: TaggedMember_JSReceiver,
    pub initial_receiver_map_: TaggedMember_Map,
    pub initial_receiver_length_: TaggedMember_Number,
    pub user_cmp_fn_: TaggedMember_bb0e,
    pub is_reset_to_generic_: TaggedMember_Boolean,
    pub min_gallop_: TaggedMember_Smi,
    pub pending_runs_size_: TaggedMember_Smi,
    pub pending_runs_: TaggedMember_FixedArray,
    pub pending_powers_: TaggedMember_FixedArray,
    pub work_array_: TaggedMember_FixedArray,
    pub temp_array_: TaggedMember_FixedArray,
    pub sort_length_: TaggedMember_Smi,
    pub number_of_undefined_: TaggedMember_Smi,
}

impl SortState {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}
