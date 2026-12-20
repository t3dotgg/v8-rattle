// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-string-iterator.h

use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::string::String_;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpStringIterator {
    pub base: JSObject,
    pub iterating_reg_exp_: TaggedMember<JSReceiver>,
    pub iterated_string_: TaggedMember<String_>,
    pub flags_: SmiBitFieldMember<JSRegExpStringIterator_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpStringIterator_Flags {
    pub base: BitFieldGroup<JSRegExpStringIterator_Flags, u32>,
}
