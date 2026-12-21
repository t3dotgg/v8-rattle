// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::lib::utility::pair;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::wasm::wasm_result::Result;
use rt::{Place as _, Ptr, Text as _};

impl Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.value.destroy();
    }
}

/// Either a result of type T, or a WasmError.
impl rt::Destroy for Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>) {
        Result::<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>::destroy(&*this)
    }
}
