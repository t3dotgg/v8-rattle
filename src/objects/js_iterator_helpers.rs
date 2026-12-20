// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-iterator-helpers.h

use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberNumber};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionJSFunctionJSBoundFunction};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSIteratorHelperState {
    SuspendedStart,
    SuspendedYield,
    Executing,
    Completed,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSIteratorZipHelperMode {
    Shortest,
    Longest,
    Strict,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelper {
    pub base: JSObject,
    /// SmiTagged<JSIteratorHelperState>.
    pub state: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimple {
    pub base: JSIteratorHelper,
    pub underlying_iterator: JSIteratorHelperSimpleIteratorRecord,
}

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimpleIteratorRecord {
    pub object: TaggedMember<JSReceiver>,
    pub next: TaggedMember<UnionHeapNumberBigInt>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper: TaggedMember<UnionJSFunctionJSBoundFunction>,
    pub counter: TaggedMemberNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFilterHelper {
    pub base: JSIteratorHelperSimple,
    pub predicate: TaggedMember<UnionJSFunctionJSBoundFunction>,
    pub counter: TaggedMemberNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorTakeHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining: TaggedMemberNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorDropHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining: TaggedMemberNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFlatMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper: TaggedMember<UnionJSFunctionJSBoundFunction>,
    pub counter: TaggedMemberNumber,
    pub inner_iterator: JSIteratorHelperSimpleIteratorRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorConcatHelper {
    pub base: JSIteratorHelperSimple,
    pub iterables: TaggedMember<FixedArray>,
    pub current: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipHelper {
    pub base: JSIteratorHelper,
    pub underlying_iterators: TaggedMember<FixedArray>,
    /// SmiTagged<JSIteratorZipHelperMode>.
    pub mode: TaggedMember<Smi>,
    pub active_count: TaggedMember<Smi>,
    pub padding: TaggedMember<FixedArray>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipKeyedHelper {
    pub base: JSIteratorZipHelper,
    pub keys: TaggedMember<FixedArray>,
}
