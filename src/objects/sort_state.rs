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
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{Number, UnionJSProxyUndefined};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortState {
    pub base: HeapObject,
    pub receiver: TaggedMember<JSReceiver>,
    pub initial_receiver_map: TaggedMember<Map>,
    pub initial_receiver_length: TaggedMember<Number>,
    pub user_cmp_fn: TaggedMember<UnionJSProxyUndefined>,
    pub is_reset_to_generic: TaggedMember<Boolean>,
    pub min_gallop: TaggedMember<Smi>,
    pub pending_runs_size: TaggedMember<Smi>,
    pub pending_runs: TaggedMember<FixedArray>,
    pub pending_powers: TaggedMember<FixedArray>,
    pub work_array: TaggedMember<FixedArray>,
    pub temp_array: TaggedMember<FixedArray>,
    pub sort_length: TaggedMember<Smi>,
    pub number_of_undefined: TaggedMember<Smi>,
}

rt::derives!(SortState, base: HeapObject);

impl SortState {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}
