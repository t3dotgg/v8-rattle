// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-iterator-helpers.h

use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Number};
use crate::src::objects::union::{JSAny, JSCallable};

pub type JSIteratorHelperState = i32;
pub mod js_iterator_helper_state {
    pub const kSuspendedStart: i32 = 0;
    pub const kSuspendedYield: i32 = 1;
    pub const kExecuting: i32 = 2;
    pub const kCompleted: i32 = 3;
}

pub type JSIteratorZipHelperMode = i32;
pub mod js_iterator_zip_helper_mode {
    pub const kShortest: i32 = 0;
    pub const kLongest: i32 = 1;
    pub const kStrict: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelper {
    pub base: JSObject,
    /// SmiTagged<JSIteratorHelperState>.
    pub state_: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimple {
    pub base: JSIteratorHelper,
    pub underlying_iterator_: JSIteratorHelperSimple_IteratorRecord,
}

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimple_IteratorRecord {
    pub object_: TaggedMember<JSReceiver>,
    pub next_: TaggedMember<JSAny>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper_: TaggedMember<JSCallable>,
    pub counter_: TaggedMember_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFilterHelper {
    pub base: JSIteratorHelperSimple,
    pub predicate_: TaggedMember<JSCallable>,
    pub counter_: TaggedMember_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorTakeHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining_: TaggedMember_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorDropHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining_: TaggedMember_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFlatMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper_: TaggedMember<JSCallable>,
    pub counter_: TaggedMember_Number,
    pub inner_iterator_: JSIteratorHelperSimple_IteratorRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorConcatHelper {
    pub base: JSIteratorHelperSimple,
    pub iterables_: TaggedMember<FixedArray>,
    pub current_: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipHelper {
    pub base: JSIteratorHelper,
    pub underlying_iterators_: TaggedMember<FixedArray>,
    /// SmiTagged<JSIteratorZipHelperMode>.
    pub mode_: TaggedMember<Smi>,
    pub active_count_: TaggedMember<Smi>,
    pub padding_: TaggedMember<FixedArray>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipKeyedHelper {
    pub base: JSIteratorZipHelper,
    pub keys_: TaggedMember<FixedArray>,
}
