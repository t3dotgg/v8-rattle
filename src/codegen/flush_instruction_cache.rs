// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/flush-instruction-cache.cc, src/codegen/flush-instruction-cache.h

use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::flags::flags::v8_flags;

pub unsafe fn FlushInstructionCache_void_ptr(start: *mut rt::c_void, size: usize) {
    if size == 0 {
        return;
    }
    if (*v8_flags.p()).jitless.to_bool() {
        return;
    }
    CpuFeatures::FlushICache(start, size);
}

#[inline(always)]
pub unsafe fn FlushInstructionCache(start: usize, size: usize) {
    FlushInstructionCache_void_ptr(start as *mut rt::c_void, size);
}
