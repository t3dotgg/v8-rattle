// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/setup-isolate-deserialize.cc

use crate::src::base::logging::check_with_msg;
use crate::src::execution::isolate::Isolate;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn setup_heap(&self, isolate: Ptr<Isolate>, create_heap_objects: bool) -> bool {
        // No actual work to be done; heap will be deserialized from the snapshot.
        check_with_msg!(!create_heap_objects, c"Heap setup supported only in mksnapshot");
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
    pub unsafe fn setup_builtins(&self, isolate: Ptr<Isolate>, compile_builtins: bool) {
        // No actual work to be done; builtins will be deserialized from the snapshot.
        check_with_msg!(!compile_builtins, c"Builtin compilation supported only in mksnapshot");
    }
}
