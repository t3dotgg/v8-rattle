// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event-no-perfetto.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticString {
    pub _empty: u8,
}

impl StaticString {
    #[inline]
    pub unsafe fn new(p1: Ptr<i8>) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedTrack {
    pub _empty: u8,
}

impl NamedTrack {
    #[inline]
    pub unsafe fn new<T: Copy>(name: T) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn from_pointer(name: Ptr<i8>, ptr: Ptr<rt::c_void>) -> Self { rt::zeroed!(Self) }

    #[inline]
    pub unsafe fn disable_sibling_merge(&self) -> Self { *self }
}
