// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use std::marker::PhantomData;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::{CpuFeatureSet, EnumSet};
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::wasm::wasm_features::WasmDetectedFeature;
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;
use rt::{Place as _, Ptr, Text as _};

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bits == other.bits }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<CpuFeature>) -> Self {
        let mut bits: u32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn add_2(&self, set: Self) { self.m().bits |= set.bits; }

    #[inline]
    pub unsafe fn remove_cpu_feature_set(&self, set: Self) { self.m().bits &= !set.bits; }
}

impl EnumSet<ParserFlag> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: ParserFlag) -> i32 { 1i32.wrapping_shl(element as u32) }
}
