// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::wasm::value_type::{IndependentValueType, ValueType};
use crate::test_::common::wasm::test_signatures::TestSignatures;

impl TestSignatures {
    #[inline]
    pub unsafe fn make_sig_no_return_independent_value_type(
        ret: *mut FixedSizeSignature<ValueType, 0, 2, 2>,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature0::<ValueType>::params_0(ret, param_types, param_types_2);
    }

    #[inline]
    pub unsafe fn make_sig1_return_2(ret: *mut FixedSizeSignature<ValueType, 1, 0, 1>, return_type: ValueType) {
        {
            let mut t = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
            FixedSizeSignature0::returns(&raw mut t, return_type);
            FixedSizeSignature::<ValueType, 1, 0, 1>::params(ret, &raw mut t);
        }
    }

    #[inline]
    pub unsafe fn make_sig1_return_value_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 2, 3>,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        {
            let mut t = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
            FixedSizeSignature0::returns(&raw mut t, return_type);
            FixedSizeSignature::<ValueType, 1, 0, 1>::params_with_2_param_types(
                ret,
                &raw mut t,
                param_types,
                param_types_2,
            );
        }
    }
}
