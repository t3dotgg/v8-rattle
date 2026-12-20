// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-iterator-helpers.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::tagged_field::{
    TaggedMember_FixedArray, TaggedMember_JSAny, TaggedMember_JSCallable, TaggedMember_JSReceiver, TaggedMember_Number,
    TaggedMember_Smi,
};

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
    pub state_: TaggedMember_Smi,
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
    pub object_: TaggedMember_JSReceiver,
    pub next_: TaggedMember_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper_: TaggedMember_JSCallable,
    pub counter_: TaggedMember_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFilterHelper {
    pub base: JSIteratorHelperSimple,
    pub predicate_: TaggedMember_JSCallable,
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
    pub mapper_: TaggedMember_JSCallable,
    pub counter_: TaggedMember_Number,
    pub inner_iterator_: JSIteratorHelperSimple_IteratorRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorConcatHelper {
    pub base: JSIteratorHelperSimple,
    pub iterables_: TaggedMember_FixedArray,
    pub current_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipHelper {
    pub base: JSIteratorHelper,
    pub underlying_iterators_: TaggedMember_FixedArray,
    /// SmiTagged<JSIteratorZipHelperMode>.
    pub mode_: TaggedMember_Smi,
    pub active_count_: TaggedMember_Smi,
    pub padding_: TaggedMember_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipKeyedHelper {
    pub base: JSIteratorZipHelper,
    pub keys_: TaggedMember_FixedArray,
}
