// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-string-iterator.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::tagged_field::{
    TaggedMember_JSReceiver, TaggedMember_String_, internal_SmiBitFieldMember_Flags_bde10,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpStringIterator {
    pub base: JSObject,
    pub iterating_reg_exp_: TaggedMember_JSReceiver,
    pub iterated_string_: TaggedMember_String_,
    pub flags_: internal_SmiBitFieldMember_Flags_bde10,
}
