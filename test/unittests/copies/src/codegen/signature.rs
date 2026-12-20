// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueType1, FixedSizeSignature0ValueType2, FixedSizeSignature0ValueType3,
    FixedSizeSignature1ValueType0,
};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

impl FixedSizeSignature0<ValueType> {
    /// Add return types.
    #[inline]
    pub unsafe fn returns_0_independent_heap_type(
        ret: *mut FixedSizeSignature0ValueType1,
        return_types: IndependentHeapType,
    ) {
        FixedSizeSignature0ValueType1::construct(
            ret,
            initializer_list::<ValueType> {
                __begin: &[return_types.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn returns_independent_value_type(
        ret: *mut FixedSizeSignature0ValueType3,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
        return_types_3: IndependentValueType,
    ) {
        FixedSizeSignature0ValueType3::construct(
            ret,
            initializer_list::<ValueType> {
                __begin: &[return_types.to_value_type(), return_types_2.to_value_type(), return_types_3.to_value_type()]
                    as *const [ValueType; 3] as *const ValueType,
                __size: 3,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn returns_value_type(
        ret: *mut FixedSizeSignature0ValueType2,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
    ) {
        FixedSizeSignature0ValueType2::construct(
            ret,
            initializer_list::<ValueType> {
                __begin: &[return_types.to_value_type(), return_types_2.to_value_type()] as *const [ValueType; 2]
                    as *const ValueType,
                __size: 2,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_0_independent_heap_type(
        ret: *mut FixedSizeSignature1ValueType0,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature1ValueType0::construct(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list::<ValueType> {
                __begin: &[param_types.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            }
            .begin(),
        );
    }
}
