// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

impl FixedSizeSignature<ValueType, 1, 0, 1> {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_0(ret: *mut Self, this: *const Self) {
        Self::construct(ret, &raw const (*this).reps as *const ValueType, initializer_list::<ValueType>::new().begin());
    }

    #[inline]
    pub unsafe fn params_1_independent_heap_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>,
        this: *const Self,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature::<ValueType, 1, 1, 2>::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::of(&[param_types.base.to_value_type()]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_value_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 2, 3>,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature::<ValueType, 1, 2, 3>::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::of(&[param_types.to_value_type(), param_types_2.to_value_type()]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_1_independent_value_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>,
        this: *const Self,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature::<ValueType, 1, 1, 2>::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::of(&[param_types.to_value_type()]).begin(),
        );
    }
}

impl FixedSizeSignature0<ValueType> {
    /// Add parameters.
    #[inline]
    pub unsafe fn params_value_type(
        ret: *mut FixedSizeSignature<ValueType, 0, 2, 2>,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature::<ValueType, 0, 2, 2>::construct(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::of(&[param_types.to_value_type(), param_types_2.to_value_type()]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_0_independent_value_type(
        ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature::<ValueType, 0, 1, 1>::construct(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::of(&[param_types.to_value_type()]).begin(),
        );
    }
}
