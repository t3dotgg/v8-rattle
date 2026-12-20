// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-initialization.h
// What libv8.so has in another form than include/v8_initialization.rs, or alone.

use super::*;

impl WasmMemoryType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Memory32 as i32 || number > Self::Memory64 as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
