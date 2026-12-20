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
    pub prev_: bool,
    pub feature_: WasmEnabledFeature,
    pub features_: *mut WasmEnabledFeatures,
}

impl rt::Destroy for WasmFeatureScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFeatureScope) { WasmFeatureScope::dtor(this) }
}

impl WasmFeatureScope {
    #[inline]
    pub unsafe fn new(features: *mut WasmEnabledFeatures, feature: WasmEnabledFeature, val: bool) -> Self {
        let mut this = Self {
            prev_: (*features).base.base_contains_T_const_d2321(feature),
            feature_: feature,
            features_: features,
        };
        Self::set(&raw mut this, val);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::set(this, (*this).prev_); }

    #[inline]
    pub unsafe fn set(this: *mut Self, val: bool) {
        if val {
            EnumSet::<i32, i32>::base_Add_T_6b3dd((*this).features_ as *mut EnumSet<i32, i32>, (*this).feature_);
        } else {
            EnumSet::<i32, i32>::Remove_WasmEnabledFeature(
                (*this).features_ as *mut EnumSet<i32, i32>,
                (*this).feature_,
            );
        }
    }
}
