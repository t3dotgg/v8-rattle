// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::src::codegen::signature::Signature;
use crate::src::common::globals::SIZET_SIZE;
use crate::src::wasm::value_type::ValueType;

impl Signature<ValueType> {
    pub const RETURN_COUNT_OFFSET: usize = 0;

    pub const PARAMETER_COUNT_OFFSET: usize = Self::RETURN_COUNT_OFFSET + SIZET_SIZE as usize;

    pub const REPS_OFFSET: usize = Self::PARAMETER_COUNT_OFFSET + SIZET_SIZE as usize;
}
