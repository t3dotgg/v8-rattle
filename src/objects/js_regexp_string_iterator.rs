// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-string-iterator.h

use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::string::String;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpStringIterator {
    pub base: JSObject,
    pub iterating_reg_exp: TaggedMember<JSReceiver>,
    pub iterated_string: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSRegExpStringIteratorFlags>,
}

rt::derives!(JSRegExpStringIterator, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpStringIteratorFlags {
    pub base: BitFieldGroup<JSRegExpStringIteratorFlags, u32>,
}

rt::derives!(JSRegExpStringIteratorFlags, base: BitFieldGroup<JSRegExpStringIteratorFlags, u32>);
