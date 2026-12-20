// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use std::marker::PhantomData;
use std::ptr;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType, StructTypeBase};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;

impl BuilderImpl<StructType, ValueType, WasmModuleSignatureStorage> {
    #[inline]
    pub unsafe fn new(
        storage: *mut WasmModuleSignatureStorage,
        field_count: u32,
        is_descriptor: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            storage,
            field_count,
            is_descriptor,
            is_shared,
            cursor: 0,
            field_offsets: ptr::null_mut(),
            buffer: ptr::null_mut(),
            mutabilities: ptr::null_mut(),
            _of: PhantomData,
        };
        this.field_offsets = WasmModuleSignatureStorage::allocate_array::<u32>(storage, this.field_count as usize);
        this.buffer = WasmModuleSignatureStorage::allocate_array::<ValueType>(storage, field_count as i32 as usize);
        this.mutabilities = WasmModuleSignatureStorage::allocate_array::<bool>(storage, field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, compute_offsets: ComputeOffsets) -> *mut StructType {
        // DCHECK_EQ(cursor, field_count);
        let result = WasmModuleSignatureStorage::make_u32(
            (*this).storage,
            &raw const (*this).field_count,
            &raw mut (*this).field_offsets,
            &raw const (*this).buffer,
            &raw const (*this).mutabilities,
            &raw const (*this).is_descriptor,
            &raw const (*this).is_shared,
        );
        if matches!(compute_offsets, ComputeOffsets::ComputeOffsets) {
            StructTypeBase::initialize_offsets(result as *mut StructTypeBase);
        }
        result
    }
}
