// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate-deserialize.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;

impl SetupIsolateDelegate {
    #[cfg(not(any(
        feature = "mksnapshot",
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    )))]
    pub unsafe fn SetupHeap(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) -> bool {
        // No actual work to be done; heap will be deserialized from the snapshot.
        rt::check!(!create_heap_objects, V8_Fatal, c"Heap setup supported only in mksnapshot");
        true
    }

    #[cfg(not(any(
        feature = "mksnapshot",
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    )))]
    pub unsafe fn SetupBuiltins(this: *mut Self, isolate: *mut Isolate, compile_builtins: bool) {
        // No actual work to be done; builtins will be deserialized from the snapshot.
        rt::check!(!compile_builtins, V8_Fatal, c"Builtin compilation supported only in mksnapshot");
    }
}
