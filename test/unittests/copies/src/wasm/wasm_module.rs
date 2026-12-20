// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module.h

use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn New_StructType_04a1(
        this: *mut Self,
        args: *const u32,
        args_2: *mut *mut u32,
        args_3: *const *mut ValueType,
        args_4: *const *mut bool,
        args_5: *const bool,
        args_6: *const StrongAlias<SharedFlagTag, bool>,
    ) -> *mut StructType {
        let memory = Self::AllocateArray::<StructType>(this, 1);
        rt::new_at(memory, StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6))
    }
}
