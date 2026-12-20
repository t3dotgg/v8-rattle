// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::EnumSet;
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmEnabledFeature};
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn op_eq_EnumSet_WasmDetectedFeature_usize_ref(self, p1: Self) -> bool { self.bits_ == p1.bits_ }
}

impl EnumSet<u32, u32> {
    #[inline]
    pub unsafe fn new_initializer_list_CpuFeature(init: initializer_list<u32>) -> Self {
        let mut bits: u32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::Mask_CpuFeature(e);
        }
        Self { bits_: bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Add_CpuFeatureSet(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }

    #[inline]
    pub unsafe fn Remove_CpuFeatureSet(this: *mut Self, set: Self) { (*this).bits_ &= !set.bits_; }
}

impl EnumSet<u32, i32> {
    #[inline]
    pub unsafe fn Add_ParserFlag(this: *mut Self, element: ParserFlag) {
        (*this).bits_ |= Self::base_Mask_T_358d5(element);
    }

    #[inline]
    pub unsafe fn Remove_ParserFlag(this: *mut Self, element: ParserFlag) {
        (*this).bits_ &= !Self::base_Mask_T_358d5(element);
    }

    #[inline]
    pub unsafe fn op_sub_WasmModuleGenerationOption(self, element: WasmModuleGenerationOption) -> Self {
        Self::new_T(self.bits_ & !Self::base_Mask_T_358d5(element))
    }
}

impl EnumSet<i32, i32> {
    #[inline]
    pub unsafe fn Remove_WasmEnabledFeature(this: *mut Self, element: WasmEnabledFeature) {
        (*this).bits_ &= !Self::base_Mask_T_34991(element);
    }
}
