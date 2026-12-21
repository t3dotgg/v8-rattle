// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use rt::{Place as _, Ptr, Text as _};

impl FixedSizeSignature<ValueType, 1, 0, 1> {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params(&self, ret: Ptr<Self>) {
        ret.construct(self.reps.p().cast(), initializer_list::<ValueType>::new().begin());
    }

    #[inline]
    pub unsafe fn params_2(&self, ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>, param_types: IndependentHeapType) {
        ret.construct(self.reps.p().cast(), initializer_list::of(&[param_types.to_value_type()]).begin());
    }

    #[inline]
    pub unsafe fn params_with_2_param_types(
        &self,
        ret: Ptr<FixedSizeSignature<ValueType, 1, 2, 3>>,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        ret.construct(
            self.reps.p().cast(),
            initializer_list::of(&[param_types.to_value_type(), param_types_2.to_value_type()]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_param_type(
        &self,
        ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>,
        param_types: IndependentValueType,
    ) {
        ret.construct(self.reps.p().cast(), initializer_list::of(&[param_types.to_value_type()]).begin());
    }
}

impl FixedSizeSignature0<ValueType> {
    /// Add parameters.
    #[inline]
    pub unsafe fn params_0(
        ret: Ptr<FixedSizeSignature<ValueType, 0, 2, 2>>,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        ret.construct(
            Ptr::null(),
            initializer_list::of(&[param_types.to_value_type(), param_types_2.to_value_type()]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_independent_value_type(
        ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>,
        param_types: IndependentValueType,
    ) {
        ret.construct(Ptr::null(), initializer_list::of(&[param_types.to_value_type()]).begin());
    }
}
