// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc
// What libv8.so has in another form than test/cctest/test_code_stub_assembler.rs, or alone.

use super::*;

pub unsafe extern "C" fn test_short_builtin_calls_threshold_c() { test_short_builtin_calls_threshold() }

pub unsafe extern "C" fn custom_promise_hook_c(p0: i32, p1: usize, p2: usize) {
    custom_promise_hook(PromiseHookType::from_raw(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}
