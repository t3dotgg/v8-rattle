// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-embedder-state-scope.h
// What libv8.so has in another form than include/v8_embedder_state_scope.rs, or alone.

use super::*;

impl EmbedderStateTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::OTHER as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
