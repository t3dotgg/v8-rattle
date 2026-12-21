// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/cpu-x64.cc

use crate::src::codegen::cpu_features::CpuFeatures;
use rt::{Place as _, Ptr, Text as _};

impl CpuFeatures {
    // CPU specific code for x64 independent of OS goes here.

    /// Flush instruction cache.
    pub unsafe fn flush_i_cache(start: Ptr<rt::c_void>, size: usize) {
        // No need to flush the instruction cache on Intel. On Intel instruction
        // cache flushing is only necessary when multiple cores running the same
        // code simultaneously. V8 (and JavaScript) is single threaded and when code
        // is patched on an intel CPU the core performing the patching will have its
        // own instruction cache updated automatically.

        // If flushing of the instruction cache becomes necessary Windows has the
        // API function flush_instruction_cache.

        // By default, valgrind only checks the stack for writes that might need to
        // invalidate already cached translated code.  This leads to random
        // instability when code patches or moves are sometimes unnoticed.  One
        // solution is to run valgrind with --smc-check=all, but this comes at a big
        // performance cost.  We can notify valgrind to invalidate its cache.
    }
}
