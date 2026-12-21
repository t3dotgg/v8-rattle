// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive-object.h

use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

/// A Number object (ECMA-262, 4.3.21).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberObject {
    pub _empty: u8,
}

/// A BigInt object (https://tc39.es/proposal-bigint)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntObject {
    pub _empty: u8,
}

/// A Boolean object (ECMA-262, 4.3.15).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BooleanObject {
    pub _empty: u8,
}

rt::derives!(BooleanObject as Object);

/// A String object (ECMA-262, 4.3.18).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringObject {
    pub _empty: u8,
}

/// A Symbol object (ECMA-262 edition 6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolObject {
    pub _empty: u8,
}

impl SymbolObject {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(SymbolObject as Object);
