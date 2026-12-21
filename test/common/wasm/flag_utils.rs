// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/flag-utils.h

use crate::src::wasm::wasm_features::{WasmEnabledFeature, WasmEnabledFeatures};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFeatureScope {
    pub prev: bool,
    pub feature: WasmEnabledFeature,
    pub features: Ptr<WasmEnabledFeatures>,
}

impl WasmFeatureScope {
    #[inline]
    pub unsafe fn new(features: Ptr<WasmEnabledFeatures>, feature: WasmEnabledFeature, val: bool) -> Self {
        let this = Self { prev: features.contains(feature), feature, features };
        this.set(val);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.set(self.prev); }

    #[inline]
    pub unsafe fn set(&self, val: bool) {
        if val {
            (*self.features).add(self.feature);
        } else {
            self.features.remove(self.feature);
        }
    }
}

impl rt::Destroy for WasmFeatureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFeatureScope) { WasmFeatureScope::destroy(&*this) }
}
