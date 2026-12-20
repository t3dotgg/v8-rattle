// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueType1, FixedSizeSignature1ValueType0, FixedSizeSignature1ValueType1,
    FixedSizeSignature2ValueType0, FixedSizeSignature2ValueType1,
};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

impl FixedSizeSignature0ValueType1 {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_0(ret: *mut Self, this: *const Self) {
        Self::construct(ret, &raw const (*this).reps as *const ValueType, initializer_list::<ValueType>::new().begin());
    }

    #[inline]
    pub unsafe fn params_1_independent_heap_type(
        ret: *mut FixedSizeSignature1ValueType1,
        this: *const Self,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature1ValueType1::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::<ValueType> {
                __begin: &[param_types.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_value_type(
        ret: *mut FixedSizeSignature2ValueType1,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature2ValueType1::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::<ValueType> {
                __begin: &[param_types.to_value_type(), param_types_2.to_value_type()] as *const [ValueType; 2]
                    as *const ValueType,
                __size: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_1_independent_value_type(
        ret: *mut FixedSizeSignature1ValueType1,
        this: *const Self,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature1ValueType1::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::<ValueType> {
                __begin: &[param_types.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature0<ValueType> {
    /// Add parameters.
    #[inline]
    pub unsafe fn params_value_type(
        ret: *mut FixedSizeSignature2ValueType0,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature2ValueType0::construct(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::<ValueType> {
                __begin: &[param_types.to_value_type(), param_types_2.to_value_type()] as *const [ValueType; 2]
                    as *const ValueType,
                __size: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_0_independent_value_type(
        ret: *mut FixedSizeSignature1ValueType0,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature1ValueType0::construct(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::<ValueType> {
                __begin: &[param_types.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
        );
    }
}
