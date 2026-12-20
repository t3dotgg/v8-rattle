// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.h

use crate::src::copies::lib::__utility::pair::pair_968c;
use crate::src::wasm::wasm_result::{Result__3ab2, WasmError};

// Either a result of type T, or a WasmError.
impl rt::Destroy for Result__3ab2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result__3ab2) { Result__3ab2::dtor(this) }
}

impl Result__3ab2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmError::dtor(&raw mut (*this).error_);
        pair_968c::dtor(&raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !Self::failed(this) }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { WasmError::has_error(&raw const (*this).error_) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const WasmError { &raw const (*this).error_ }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut pair_968c { &raw mut (*this).value_ }
}
