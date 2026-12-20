// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/caged-heap-local-data.h
// What libv8.so has in another form than include/cppgc/internal/caged_heap_local_data.rs, or alone.

use super::*;

impl AgeTableAge {
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Mixed as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl AdjacentCardsPolicy {
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Ignore as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
