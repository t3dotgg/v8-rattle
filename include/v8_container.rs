// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-container.h

use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

/// An instance of the built-in array constructor (ECMA-262, 15.4.2).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Array {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallbackResult {
    Exception,
    Break,
    Continue,
}

impl Array {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

impl CallbackResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Exception as i32 || number > Self::Continue as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

rt::derives!(Array as Object);

/// An instance of the built-in Map constructor (ECMA-262, 6th Edition, 23.1.1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map {
    pub _empty: u8,
}

impl Map {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(Map as Object);

/// An instance of the built-in Set constructor (ECMA-262, 6th Edition, 23.2.1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Set {
    pub _empty: u8,
}

impl Set {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(Set as Object);
