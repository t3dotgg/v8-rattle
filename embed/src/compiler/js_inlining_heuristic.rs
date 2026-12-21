// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-inlining-heuristic.cc, src/compiler/js-inlining-heuristic.h
// What libv8.so has in another form than src/compiler/js_inlining_heuristic.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl JSInliningHeuristic {
    pub unsafe fn max_inlined_bytecode_size_cumulative() -> i32 {
        // With a single worker thread there are at most two processors. Then the
        // program itself has to wait for some of the compilation, so less is inlined.
        let size = V8_FLAGS.max_inlined_bytecode_size_cumulative.to_value();
        let object = V8::get_current_platform();
        if ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()) > 1 {
            size
        } else {
            size / 3
        }
    }
}
