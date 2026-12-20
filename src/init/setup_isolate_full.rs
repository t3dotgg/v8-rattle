// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate-full.cc

use crate::src::base::logging::check;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;

impl SetupIsolateDelegate {
    pub unsafe fn setup_heap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            check!(Isolate::snapshot_available(isolate), c"isolate->snapshot_available()");
            return true;
        }
        Self::setup_heap_internal(isolate)
    }

    pub unsafe fn setup_builtins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        if !compile_builtins {
            check!(Isolate::snapshot_available(isolate), c"isolate->snapshot_available()");
            return;
        }
        Self::setup_builtins_internal(isolate, /* compute_builtns_effects */ true);
    }
}
