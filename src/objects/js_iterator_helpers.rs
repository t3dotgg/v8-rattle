// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-iterator-helpers.h

use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{JSAny, JSCallable, Number};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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

rt::derives!(JSIteratorHelper, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimple {
    pub base: JSIteratorHelper,
    pub underlying_iterator: JSIteratorHelperSimpleIteratorRecord,
}

rt::derives!(JSIteratorHelperSimple, base: JSIteratorHelper);

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorHelperSimpleIteratorRecord {
    pub object: TaggedMember<JSReceiver>,
    pub next: TaggedMember<JSAny>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper: TaggedMember<JSCallable>,
    pub counter: TaggedMember<Number>,
}

rt::derives!(JSIteratorMapHelper, base: JSIteratorHelperSimple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFilterHelper {
    pub base: JSIteratorHelperSimple,
    pub predicate: TaggedMember<JSCallable>,
    pub counter: TaggedMember<Number>,
}

rt::derives!(JSIteratorFilterHelper, base: JSIteratorHelperSimple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorTakeHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining: TaggedMember<Number>,
}

rt::derives!(JSIteratorTakeHelper, base: JSIteratorHelperSimple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorDropHelper {
    pub base: JSIteratorHelperSimple,
    pub remaining: TaggedMember<Number>,
}

rt::derives!(JSIteratorDropHelper, base: JSIteratorHelperSimple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorFlatMapHelper {
    pub base: JSIteratorHelperSimple,
    pub mapper: TaggedMember<JSCallable>,
    pub counter: TaggedMember<Number>,
    pub inner_iterator: JSIteratorHelperSimpleIteratorRecord,
}

rt::derives!(JSIteratorFlatMapHelper, base: JSIteratorHelperSimple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorConcatHelper {
    pub base: JSIteratorHelperSimple,
    pub iterables: TaggedMember<FixedArray>,
    pub current: TaggedMember<Smi>,
}

rt::derives!(JSIteratorConcatHelper, base: JSIteratorHelperSimple);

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

rt::derives!(JSIteratorZipHelper, base: JSIteratorHelper);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorZipKeyedHelper {
    pub base: JSIteratorZipHelper,
    pub keys: TaggedMember<FixedArray>,
}

rt::derives!(JSIteratorZipKeyedHelper, base: JSIteratorZipHelper);
