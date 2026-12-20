// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType, FixedSizeSignature_ValueType_1, FunctionSig, SignatureBuilder_FunctionSig_ValueType,
};
use crate::src::copies::lib::__algorithm::copy::copy_66c2;
use crate::src::copies::lib::initializer_list::initializer_list_ValueType;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::Zone;
use crate::test_::shared::copies::src::codegen::signature::{
    FixedSizeSignature_ValueType_0_1, FixedSizeSignature_ValueType_1_1,
};

impl FunctionSig {
    #[inline]
    pub unsafe fn Build_Zone(
        storage: *mut Zone,
        returns: initializer_list_ValueType,
        params: initializer_list_ValueType,
    ) -> *mut Self {
        let mut builder = SignatureBuilder_FunctionSig_ValueType::new_Zone(storage, returns.size(), params.size());
        for ret_ in rt::values(returns.begin(), returns.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ret_);
        }
        for param in rt::values(params.begin(), params.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, param);
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
    }

    #[inline]
    pub unsafe fn Build_WasmModuleSignatureStorage(
        storage: *mut WasmModuleSignatureStorage,
        returns: initializer_list_ValueType,
        params: initializer_list_ValueType,
    ) -> *mut Self {
        let mut builder = SignatureBuilder_FunctionSig_ValueType::new_WasmModuleSignatureStorage(
            storage,
            returns.size(),
            params.size(),
        );
        for ret_ in rt::values(returns.begin(), returns.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ret_);
        }
        for param in rt::values(params.begin(), params.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, param);
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_2 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_3 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 3],
}

impl FixedSizeSignature_ValueType_0_1 {
    // Add return types to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Returns_ValueType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        this: *const Self,
        return_types: ValueType,
    ) {
        FixedSizeSignature_ValueType_1_1::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            &raw const (*this).reps_ as *const ValueType,
        );
    }
}

impl FixedSizeSignature_ValueType_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(2, 0, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 2usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(2), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(0), (&raw mut (*this).reps_ as *mut ValueType).add(2));
    }
}

impl FixedSizeSignature_ValueType_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(3, 0, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 3usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(3), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(0), (&raw mut (*this).reps_ as *mut ValueType).add(3));
    }
}

impl FixedSizeSignature_ValueType {
    // Add return types.
    #[inline]
    pub unsafe fn Returns_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_1,
        return_types: IndependentHeapType,
    ) {
        FixedSizeSignature_ValueType_1::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn Returns_290c(
        ret: *mut FixedSizeSignature_ValueType_3,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
        return_types_3: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_3::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types.to_ValueType(), return_types_2.to_ValueType(), return_types_3.to_ValueType()]
                    as *const [ValueType; 3] as *const ValueType,
                __size_: 3,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn Returns_efae(
        ret: *mut FixedSizeSignature_ValueType_2,
        return_types: IndependentValueType,
        return_types_2: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_2::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types.to_ValueType(), return_types_2.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    // Add parameters.
    #[inline]
    pub unsafe fn Params_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_0_1,
        param_types: IndependentHeapType,
    ) {
        FixedSizeSignature_ValueType_0_1::ctor(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list_ValueType {
                __begin_: &[param_types.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueType(ret: *mut FixedSizeSignature_ValueType_0_1, param_types: ValueType) {
        FixedSizeSignature_ValueType_0_1::ctor(
            ret,
            std::ptr::null::<ValueType>(),
            initializer_list_ValueType {
                __begin_: &[param_types] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
        );
    }
}
