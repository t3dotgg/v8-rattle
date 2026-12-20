// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate-full.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;

impl SetupIsolateDelegate {
    pub unsafe fn SetupHeap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            rt::check!(Isolate::snapshot_available(isolate), V8_Fatal, c"isolate->snapshot_available()");
            return true;
        }
        Self::SetupHeapInternal(isolate)
    }

    pub unsafe fn SetupBuiltins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        if !compile_builtins {
            rt::check!(Isolate::snapshot_available(isolate), V8_Fatal, c"isolate->snapshot_available()");
            return;
        }
        Self::SetupBuiltinsInternal(isolate, /* compute_builtns_effects */ true);
    }
}
