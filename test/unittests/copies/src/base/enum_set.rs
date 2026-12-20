// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::wasm::wasm_features::WasmDetectedFeature;
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn eq(self, p1: Self) -> bool { self.bits == p1.bits }
}

impl EnumSet<CpuFeature, u32> {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<CpuFeature>) -> Self {
        let mut bits: u32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn add_cpu_feature_2(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    pub unsafe fn remove_cpu_feature_set(this: *mut Self, set: Self) { (*this).bits &= !set.bits; }
}

impl EnumSet<ParserFlag> {
    #[inline]
    pub unsafe fn mask(element: ParserFlag) -> i32 { 1i32.wrapping_shl(element as u32) }
}
