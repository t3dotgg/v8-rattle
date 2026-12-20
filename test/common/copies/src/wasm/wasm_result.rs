// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::src::wasm::wasm_result::{VoidResult, WasmError};

impl VoidResult {
    #[inline]
    pub unsafe fn error_mutrtcvoid(this: *const Self) -> *const WasmError { &raw const (*this).error }
}
