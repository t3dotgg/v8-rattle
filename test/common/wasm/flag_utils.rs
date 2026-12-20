// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/flag-utils.h

use crate::src::base::enum_set::EnumSet;
use crate::src::wasm::wasm_features::{WasmEnabledFeature, WasmEnabledFeatures};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFeatureScope {
    pub prev: bool,
    pub feature: WasmEnabledFeature,
    pub features: *mut WasmEnabledFeatures,
}

impl WasmFeatureScope {
    #[inline]
    pub unsafe fn new(features: *mut WasmEnabledFeatures, feature: WasmEnabledFeature, val: bool) -> Self {
        let mut this = Self { prev: (*features).base.contains_2(feature), feature, features };
        Self::set(&raw mut this, val);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::set(this, (*this).prev); }

    #[inline]
    pub unsafe fn set(this: *mut Self, val: bool) {
        if val {
            <EnumSet<WasmEnabledFeature>>::add((*this).features as *mut EnumSet<WasmEnabledFeature>, (*this).feature);
        } else {
            <EnumSet<WasmEnabledFeature>>::remove(
                (*this).features as *mut EnumSet<WasmEnabledFeature>,
                (*this).feature,
            );
        }
    }
}

impl rt::Destroy for WasmFeatureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFeatureScope) { WasmFeatureScope::destroy(this) }
}
