// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{FixedSizeSignature_ValueType_0_1, internal_FixedSizeSignature_bf14f};
use crate::src::wasm::value_type::{IndependentHeapType, ValueType};
use crate::test_::common::wasm::test_signatures::TestSignatures;

impl TestSignatures {
    #[inline]
    pub unsafe fn MakeSigNoReturn_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_0_1,
        param_types: IndependentHeapType,
    ) {
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_IndependentHeapType(ret, param_types);
    }
}
