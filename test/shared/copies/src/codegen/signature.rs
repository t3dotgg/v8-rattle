// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_0_1, FixedSizeSignature_ValueType_0_2, FixedSizeSignature_ValueType_1,
    FixedSizeSignature_ValueType_1_1, FixedSizeSignature_ValueType_1_2, internal_FixedSizeSignature_bf14f,
};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

impl FixedSizeSignature_ValueType_1 {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Params(ret: *mut Self, this: *const Self) {
        Self::ctor_ValueType_ptr(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list::<ValueType>::new().begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        this: *const Self,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature_ValueType_1_1::ctor_ValueType_ptr(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list::<ValueType> {
                __begin_: &[param_types.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_d865(
        ret: *mut FixedSizeSignature_ValueType_1_2,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_1_2::ctor_ValueType_ptr(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list::<ValueType> {
                __begin_: &[param_types.to_ValueType(), param_types_2.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        this: *const Self,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_1_1::ctor_ValueType_ptr(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list::<ValueType> {
                __begin_: &[param_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }
}

impl internal_FixedSizeSignature_bf14f<ValueType> {
    /// Add parameters.
    #[inline]
    pub unsafe fn Params_0757(
        ret: *mut FixedSizeSignature_ValueType_0_2,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_0_2::ctor_ValueType_ptr(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::<ValueType> {
                __begin_: &[param_types.to_ValueType(), param_types_2.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_0_1,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_0_1::ctor_ValueType_ptr(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::<ValueType> {
                __begin_: &[param_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }
}
