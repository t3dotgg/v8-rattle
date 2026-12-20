// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::kSizetSize;

impl FunctionSig {
    pub const kReturnCountOffset: usize = 0;

    pub const kParameterCountOffset: usize = Self::kReturnCountOffset + kSizetSize as usize;

    pub const kRepsOffset: usize = Self::kParameterCountOffset + kSizetSize as usize;
}
