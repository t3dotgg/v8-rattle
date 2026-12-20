// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::src::base::enum_set::{
    CpuFeatureSet, EnumSet_WasmDetectedFeature_usize, EnumSet_WasmEnabledFeature, EnumSet_WasmModuleGenerationOption,
};
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
use crate::src::wasm::wasm_features::WasmEnabledFeature;
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_CpuFeature;
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;

// A poor man's version of STL's bitset: A bit set of enums E (without explicit
// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_ParserFlag {
    pub bits_: i32,
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.bits_ == p1.bits_ }
}

impl EnumSet_ParserFlag {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn new_initializer_list_CpuFeature(init: initializer_list_CpuFeature) -> Self {
        let mut bits: u32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::Mask(e);
        }
        Self { bits_: bits }
    }
}

impl EnumSet_ParserFlag {
    #[inline]
    pub unsafe fn contains(self, element: ParserFlag) -> bool { (self.bits_ & Self::Mask(element)) != 0 }

    #[inline]
    pub unsafe fn Add(this: *mut Self, element: ParserFlag) { (*this).bits_ |= Self::Mask(element); }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn Add_CpuFeatureSet(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl EnumSet_ParserFlag {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: ParserFlag) { (*this).bits_ &= !Self::Mask(element); }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: WasmEnabledFeature) { (*this).bits_ &= !Self::Mask(element); }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn Remove_CpuFeatureSet(this: *mut Self, set: Self) { (*this).bits_ &= !set.bits_; }
}

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn op_sub(self, element: WasmModuleGenerationOption) -> Self {
        Self::new_i32(self.bits_ & !Self::Mask(element))
    }

    #[inline]
    pub unsafe fn new_i32(bits: i32) -> Self { Self { bits_: bits } }
}

impl EnumSet_ParserFlag {
    #[inline]
    pub unsafe fn Mask(element: ParserFlag) -> i32 { 1i32.wrapping_shl(element) }
}
