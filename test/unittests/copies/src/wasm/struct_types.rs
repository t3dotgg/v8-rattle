// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::wasm::struct_types::{
    StructType, StructTypeBase, StructTypeBase_BuilderImpl_ComputeOffsets, StructTypeBase_BuilderImpl_StructType_95ee,
    kComputeOffsets,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;

impl StructTypeBase_BuilderImpl_StructType_95ee {
    #[inline]
    pub unsafe fn new_WasmModuleSignatureStorage_ptr(
        storage: *mut WasmModuleSignatureStorage,
        field_count: u32,
        is_descriptor: bool,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        let mut this = Self {
            storage_: storage,
            field_count_: field_count,
            is_descriptor_: is_descriptor,
            is_shared_: is_shared,
            cursor_: 0,
            field_offsets_: std::ptr::null_mut::<u32>(),
            buffer_: std::ptr::null_mut::<ValueType>(),
            mutabilities_: std::ptr::null_mut::<bool>(),
            _of: std::marker::PhantomData,
        };
        this.field_offsets_ = WasmModuleSignatureStorage::AllocateArray::<u32>(storage, this.field_count_ as usize);
        this.buffer_ = WasmModuleSignatureStorage::AllocateArray::<ValueType>(storage, field_count as i32 as usize);
        this.mutabilities_ = WasmModuleSignatureStorage::AllocateArray::<bool>(storage, field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn wasm_Build_ComputeOffsets_11f0c(
        this: *mut Self,
        compute_offsets: StructTypeBase_BuilderImpl_ComputeOffsets,
    ) -> *mut StructType {
        let result = WasmModuleSignatureStorage::New_StructType_04a1(
            (*this).storage_,
            &raw const (*this).field_count_,
            &raw mut (*this).field_offsets_,
            &raw const (*this).buffer_,
            &raw const (*this).mutabilities_,
            &raw const (*this).is_descriptor_,
            &raw const (*this).is_shared_,
        );
        if compute_offsets == kComputeOffsets {
            StructTypeBase::InitializeOffsets(result as *mut StructTypeBase);
        }
        result
    }
}
