// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::lib::utility::pair;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::wasm::wasm_result::{Result, WasmError};

impl Result<pair<WasmModuleSignatureStorage, *const FunctionSig>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmError::destroy(&raw mut (*this).error);
        pair::<WasmModuleSignatureStorage, *const FunctionSig>::destroy_2(&raw mut (*this).value);
    }
}

/// Either a result of type T, or a WasmError.
impl rt::Destroy for Result<pair<WasmModuleSignatureStorage, *const FunctionSig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<pair<WasmModuleSignatureStorage, *const FunctionSig>>) {
        Result::<pair<WasmModuleSignatureStorage, *const FunctionSig>>::destroy(this)
    }
}
