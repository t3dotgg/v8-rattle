// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

impl FixedSizeSignature0<ValueType> {
    /// Add return types.
    #[inline]
    pub unsafe fn returns_independent_heap_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 0, 1>,
        return_types: IndependentHeapType,
    ) {
        FixedSizeSignature::construct(
            ret,
            initializer_list::of(&[return_types.base.to_value_type()]).begin(),
            ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn returns_with_3_return_types(
        ret: *mut FixedSizeSignature<ValueType, 3, 0, 3>,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
        return_types_3: IndependentValueType,
    ) {
        FixedSizeSignature::construct(
            ret,
            initializer_list::of(&[
                return_types.to_value_type(),
                return_types_2.to_value_type(),
                return_types_3.to_value_type(),
            ])
            .begin(),
            ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn returns_with_2_return_types(
        ret: *mut FixedSizeSignature<ValueType, 2, 0, 2>,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
    ) {
        FixedSizeSignature::construct(
            ret,
            initializer_list::of(&[return_types.to_value_type(), return_types_2.to_value_type()]).begin(),
            ptr::null(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_independent_heap_type(
        ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature::construct(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types.base.to_value_type()]).begin(),
        );
    }
}
