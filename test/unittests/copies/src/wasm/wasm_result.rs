// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::lib::utility::PairWasmModuleSignatureStorage;
use crate::src::wasm::wasm_result::{Result, WasmError};

impl Result<PairWasmModuleSignatureStorage> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmError::destroy(&raw mut (*this).error);
        PairWasmModuleSignatureStorage::destroy_4(&raw mut (*this).value);
    }
}

/// Either a result of type T, or a WasmError.
impl rt::Destroy for Result<PairWasmModuleSignatureStorage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<PairWasmModuleSignatureStorage>) {
        Result::<PairWasmModuleSignatureStorage>::destroy(this)
    }
}
