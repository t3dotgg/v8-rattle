// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use rt::{Place as _, Ptr, Text as _};

impl FixedSizeSignature0<ValueType> {
    /// Add return types.
    #[inline]
    pub unsafe fn returns_independent_heap_type(
        ret: Ptr<FixedSizeSignature<ValueType, 1, 0, 1>>,
        return_types: IndependentHeapType,
    ) {
        ret.construct(initializer_list::of(&[return_types.to_value_type()]).begin(), Ptr::null());
    }

    #[inline]
    pub unsafe fn returns_with_3_return_types(
        ret: Ptr<FixedSizeSignature<ValueType, 3, 0, 3>>,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
        return_types_3: IndependentValueType,
    ) {
        ret.construct(
            initializer_list::of(&[
                return_types.to_value_type(),
                return_types_2.to_value_type(),
                return_types_3.to_value_type(),
            ])
            .begin(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn returns_with_2_return_types(
        ret: Ptr<FixedSizeSignature<ValueType, 2, 0, 2>>,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
    ) {
        ret.construct(
            initializer_list::of(&[return_types.to_value_type(), return_types_2.to_value_type()]).begin(),
            Ptr::null(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_independent_heap_type(
        ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>,
        param_types: IndependentHeapType,
    ) {
        ret.construct(Ptr::null(), initializer_list::of(&[param_types.to_value_type()]).begin());
    }
}
