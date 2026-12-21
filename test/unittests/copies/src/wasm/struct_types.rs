// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/struct-types.h

use std::marker::PhantomData;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use rt::{Place as _, Ptr, Text as _};

impl BuilderImpl<StructType, ValueType, WasmModuleSignatureStorage> {
    #[inline]
    pub unsafe fn new(
        storage: Ptr<WasmModuleSignatureStorage>,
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
            field_offsets: Ptr::null(),
            buffer: Ptr::null(),
            mutabilities: Ptr::null(),
            _of: PhantomData,
        };
        this.field_offsets = storage.allocate_array::<u32>(this.field_count as usize);
        this.buffer = storage.allocate_array::<ValueType>(field_count as i32 as usize);
        this.mutabilities = storage.allocate_array::<bool>(field_count as i32 as usize);
        this
    }

    #[inline]
    pub unsafe fn build(&self, compute_offsets: ComputeOffsets) -> Ptr<StructType> {
        // DCHECK_EQ(cursor, field_count);
        let result = self.storage.make_struct_type(
            self.field_count.p(),
            self.field_offsets.p(),
            self.buffer.p(),
            self.mutabilities.p(),
            self.is_descriptor.p(),
            self.is_shared.p(),
        );
        if matches!(compute_offsets, ComputeOffsets::ComputeOffsets) {
            result.initialize_offsets();
        }
        result
    }
}
