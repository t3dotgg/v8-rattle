// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate-full.cc

use crate::src::base::logging::check;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use rt::{Place as _, Ptr, Text as _};

impl SetupIsolateDelegate {
    pub unsafe fn setup_heap(&self, isolate: Ptr<Isolate>, create_heap_objects: bool) -> bool {
        if !create_heap_objects {
            check!(isolate.snapshot_available(), c"isolate->snapshot_available()");
            return true;
        }
        Self::setup_heap_internal(isolate)
    }

    pub unsafe fn setup_builtins(&self, isolate: Ptr<Isolate>, compile_builtins: bool) {
        if !compile_builtins {
            check!(isolate.snapshot_available(), c"isolate->snapshot_available()");
            return;
        }
        Self::setup_builtins_internal(isolate, /* compute_builtns_effects */ true);
    }
}
