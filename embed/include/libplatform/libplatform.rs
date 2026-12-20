// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/libplatform.h
// What libv8.so has in another form than include/libplatform/libplatform.rs, or alone.

use super::*;

impl IdleTaskSupport {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Disabled as i32 || number > Self::Enabled as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl InProcessStackDumping {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Disabled as i32 || number > Self::Enabled as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PriorityMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Apply as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
