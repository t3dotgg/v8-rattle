// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_0_1, FixedSizeSignature_ValueType_0_2, FixedSizeSignature_ValueType_1,
    FixedSizeSignature_ValueType_1_1, FixedSizeSignature_ValueType_1_2, internal_FixedSizeSignature_bf14f,
};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::test_::common::wasm::test_signatures::TestSignatures;

impl TestSignatures {
    #[inline]
    pub unsafe fn MakeSigNoReturn_58f1(
        ret: *mut FixedSizeSignature_ValueType_0_2,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_0757(ret, param_types, param_types_2);
    }

    #[inline]
    pub unsafe fn MakeSigNoReturn_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_0_1,
        param_types: IndependentValueType,
    ) {
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_IndependentValueType(ret, param_types);
    }

    #[inline]
    pub unsafe fn MakeSig1Return(ret: *mut FixedSizeSignature_ValueType_1, return_type: ValueType) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params(ret, &raw mut t_1);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        return_type: ValueType,
        param_types: IndependentHeapType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_IndependentHeapType(ret, &raw mut t_1, param_types);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_6893(
        ret: *mut FixedSizeSignature_ValueType_1_2,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_d865(ret, &raw mut t_1, param_types, param_types_3);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        return_type: ValueType,
        param_types: IndependentValueType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_IndependentValueType(ret, &raw mut t_1, param_types);
        }
    }
}
