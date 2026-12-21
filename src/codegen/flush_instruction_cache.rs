// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/flush-instruction-cache.cc, src/codegen/flush-instruction-cache.h

use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::flags::flags::V8_FLAGS;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn flush_instruction_cache(start: usize, size: usize) {
    flush_instruction_cache_void(Ptr::new(start as *mut rt::c_void), size);
}

pub unsafe fn flush_instruction_cache_void(start: Ptr<rt::c_void>, size: usize) {
    if size == 0 {
        return;
    }
    if V8_FLAGS.jitless.to_value() {
        return;
    }
    CpuFeatures::flush_i_cache(start, size);
}
