// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-callbacks.h
// What libv8.so has in another form than include/v8_callbacks.rs, or alone.

use super::*;

impl JitCodeEventOptions {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST_JIT_CODE_EVENT_OPTION as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
