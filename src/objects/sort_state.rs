// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/sort-state.h

use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Number};
use crate::src::objects::union::Union_JSBoundFunction_d7f0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortState {
    pub base: HeapObject,
    pub receiver_: TaggedMember<JSReceiver>,
    pub initial_receiver_map_: TaggedMember<Map>,
    pub initial_receiver_length_: TaggedMember_Number,
    pub user_cmp_fn_: TaggedMember<Union_JSBoundFunction_d7f0>,
    pub is_reset_to_generic_: TaggedMember<Boolean>,
    pub min_gallop_: TaggedMember<Smi>,
    pub pending_runs_size_: TaggedMember<Smi>,
    pub pending_runs_: TaggedMember<FixedArray>,
    pub pending_powers_: TaggedMember<FixedArray>,
    pub work_array_: TaggedMember<FixedArray>,
    pub temp_array_: TaggedMember<FixedArray>,
    pub sort_length_: TaggedMember<Smi>,
    pub number_of_undefined_: TaggedMember<Smi>,
}

impl SortState {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}
