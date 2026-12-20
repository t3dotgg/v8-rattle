// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::src::codegen::signature::{FixedSizeSignature_ValueType, FixedSizeSignature_ValueType_1, FunctionSig};
use crate::src::copies::lib::__algorithm::copy::copy_66c2;
use crate::src::copies::lib::initializer_list::initializer_list_ValueType;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_0_1 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_0_2 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_1_1 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_1_2 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 3],
}

impl FixedSizeSignature_ValueType_1 {
    // Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Params(ret: *mut Self, this: *const Self) {
        Self::ctor(ret, &raw const (*this).reps_ as *const ValueType, initializer_list_ValueType::new().begin());
    }

    #[inline]
    pub unsafe fn Params_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        this: *const Self,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature_ValueType_1_1::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list_ValueType {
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
        FixedSizeSignature_ValueType_1_2::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list_ValueType {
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
        FixedSizeSignature_ValueType_1_1::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list_ValueType {
                __begin_: &[param_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_ValueType_0_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(0, 1, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 1usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(1), (&raw mut (*this).reps_ as *mut ValueType).add(0));
    }
}

impl FixedSizeSignature_ValueType_0_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(0, 2, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 2usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(2), (&raw mut (*this).reps_ as *mut ValueType).add(0));
    }
}

impl FixedSizeSignature_ValueType_1_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(1, 1, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 2usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(1), (&raw mut (*this).reps_ as *mut ValueType).add(1));
    }
}

impl FixedSizeSignature_ValueType_1_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(1, 2, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 3usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(2), (&raw mut (*this).reps_ as *mut ValueType).add(1));
    }
}

impl FixedSizeSignature_ValueType {
    // Add parameters.
    #[inline]
    pub unsafe fn Params_0757(
        ret: *mut FixedSizeSignature_ValueType_0_2,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_0_2::ctor(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list_ValueType {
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
        FixedSizeSignature_ValueType_0_1::ctor(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list_ValueType {
                __begin_: &[param_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }
}
