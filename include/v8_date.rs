// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-date.h

use crate::include::v8_value::Value;

/// *
/// An instance of the built-in Date constructor (ECMA-262, 15.9).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Date {
    pub _empty: u8,
}

impl Date {
    #[inline(always)]
    pub unsafe fn Cast(value: *mut Value) -> *mut Self { value as *mut Self }
}
