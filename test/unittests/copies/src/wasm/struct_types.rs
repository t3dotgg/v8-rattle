// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::struct_types::{StructType, StructTypeBase, StructTypeBase_BuilderImpl_StructType_ValueType_Zone};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;

// For incrementally building StructTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeBase_BuilderImpl_StructType_95ee {
    pub storage_: *mut WasmModuleSignatureStorage,
    pub field_count_: u32,
    pub is_descriptor_: bool,
    pub is_shared_: SharedFlag,
    pub cursor_: u32,
    pub field_offsets_: *mut u32,
    pub buffer_: *mut ValueType,
    pub mutabilities_: *mut bool,
}

pub type StructTypeBase_BuilderImpl_StructType_95ee_ComputeOffsets = bool;
impl StructTypeBase_BuilderImpl_StructType_95ee {
    pub const kComputeOffsets: StructTypeBase_BuilderImpl_StructType_95ee_ComputeOffsets = true;
    pub const kUseProvidedOffsets: StructTypeBase_BuilderImpl_StructType_95ee_ComputeOffsets = false;

    #[inline]
    pub unsafe fn new(
        storage: *mut WasmModuleSignatureStorage,
        field_count: u32,
        is_descriptor: bool,
        is_shared: SharedFlag,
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
        };
        this.field_offsets_ = WasmModuleSignatureStorage::AllocateArray_u32(storage, this.field_count_ as usize);
        this.buffer_ = WasmModuleSignatureStorage::AllocateArray_ValueType(storage, field_count as i32 as usize);
        this.mutabilities_ = WasmModuleSignatureStorage::AllocateArray_bool(storage, field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn AddField(this: *mut Self, type_: ValueType, mutability: bool, offset: u32) {
        if (*this).cursor_ > 0 {
            *(*this).field_offsets_.offset((*this).cursor_.wrapping_sub(1) as isize) = offset;
        }
        *(*this).mutabilities_.offset((*this).cursor_ as isize) = mutability;
        *(*this).buffer_.offset({
            let v_1 = (*this).cursor_;
            (*this).cursor_ = v_1.wrapping_add(1);
            v_1
        } as isize) = type_;
    }
}

impl StructTypeBase_BuilderImpl_StructType_ValueType_Zone {
    #[inline]
    pub unsafe fn set_total_fields_size(this: *mut Self, size: u32) {
        if (*this).field_count_ == 0 {
            return;
        }
        *(*this).field_offsets_.offset((*this).field_count_.wrapping_sub(1) as isize) = size;
    }
}

impl StructTypeBase_BuilderImpl_StructType_95ee {
    #[inline]
    pub unsafe fn Build(
        this: *mut Self,
        compute_offsets: StructTypeBase_BuilderImpl_StructType_95ee_ComputeOffsets,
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
        if compute_offsets == Self::kComputeOffsets {
            StructTypeBase::InitializeOffsets(result as *mut StructTypeBase);
        }
        result
    }
}
