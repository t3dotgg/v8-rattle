// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h
// What libv8.so has in another form than include/v8_traced_handle.rs, or alone.

use super::*;

impl TracedReferenceStoreMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::InitializingStore as i32 || number > Self::AssigningStore as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TracedReferenceHandling {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Default as i32 || number > Self::Droppable as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
