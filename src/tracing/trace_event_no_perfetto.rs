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
    pub unsafe fn new_const_i8_ptr(p1: *const i8) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Track {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTrack {
    pub _empty: u8,
}

impl ThreadTrack {
    #[inline]
    pub unsafe fn Current() -> Self { rt::zeroed!(Self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedTrack {
    pub _empty: u8,
}

impl NamedTrack {
    #[inline]
    pub unsafe fn new_const_i8_ptr(name: *const i8, id: usize, parent: Track) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StaticString(name: StaticString, id: usize, parent: Track) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn FromPointer_const_i8_ptr(name: *const i8, ptr: *const rt::c_void, parent: Track) -> Self {
        rt::zeroed!(Self)
    }

    #[inline]
    pub unsafe fn disable_sibling_merge(this: *mut Self) -> Self { *this }
}
