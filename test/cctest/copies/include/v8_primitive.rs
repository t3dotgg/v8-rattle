// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Number;
use rt::{Place as _, Ptr, Text as _};

impl Number {
    #[inline(always)]
    pub unsafe fn make_i16(isolate: Ptr<Isolate>, value: i16) -> Local<Self> {
        Self::new_from_int32(isolate, value as i32)
    }

    #[inline(always)]
    pub unsafe fn make_u8(isolate: Ptr<Isolate>, value: u8) -> Local<Self> {
        Self::new_from_uint32(isolate, value as u32)
    }

    #[inline(always)]
    pub unsafe fn make_u16(isolate: Ptr<Isolate>, value: u16) -> Local<Self> {
        Self::new_from_uint32(isolate, value as u32)
    }
}
