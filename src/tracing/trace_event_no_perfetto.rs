// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event-no-perfetto.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticString {
    pub _empty: u8,
}

impl StaticString {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self { Self { _empty: 0 } }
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
    pub unsafe fn from_pointer(name: *const i8, ptr: *const rt::c_void) -> Self { rt::zeroed!(Self) }

    #[inline]
    pub unsafe fn disable_sibling_merge(this: *mut Self) -> Self { *this }
}
