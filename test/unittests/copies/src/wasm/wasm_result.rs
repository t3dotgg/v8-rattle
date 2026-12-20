// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::lib::__utility::pair::pair_968c;
use crate::src::wasm::wasm_result::{Result_, WasmError};

/// Either a result of type T, or a WasmError.
impl rt::Destroy for Result_<pair_968c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result_<pair_968c>) { Result_::<pair_968c>::wasm_dtor_4d20c(this) }
}

impl Result_<pair_968c> {
    #[inline]
    pub unsafe fn wasm_dtor_4d20c(this: *mut Self) {
        WasmError::dtor(&raw mut (*this).error_);
        pair_968c::__Cr_dtor_e003a(&raw mut (*this).value_);
    }
}
