// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module.h

use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::struct_types::{ContType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::ZoneObject;

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn New_ContType_ModuleTypeIndex_ref(this: *mut Self, args: *mut ModuleTypeIndex) -> *mut ContType {
        let memory = Self::AllocateArray_ContType(this, 1);
        rt::new_at(
            ZoneObject::op_new(size_of::<ContType>(), memory as *mut rt::c_void) as *mut ContType,
            ContType::new(*args),
        )
    }

    #[inline]
    pub unsafe fn New_StructType_04a1(
        this: *mut Self,
        args: *const u32,
        args_2: *mut *mut u32,
        args_3: *const *mut ValueType,
        args_4: *const *mut bool,
        args_5: *const bool,
        args_6: *const SharedFlag,
    ) -> *mut StructType {
        let memory = Self::AllocateArray_StructType(this, 1);
        rt::new_at(
            ZoneObject::op_new(size_of::<StructType>(), memory as *mut rt::c_void) as *mut StructType,
            StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6),
        )
    }
}
