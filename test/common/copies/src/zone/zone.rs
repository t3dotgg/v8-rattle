// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::zone::zone::Zone;

impl Zone {
    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn New_WasmModuleBuilder(this: *mut Self, zone: *mut Self) -> *mut WasmModuleBuilder {
        let memory = Self::Allocate(this, size_of::<WasmModuleBuilder>());
        let p_1 = memory as *mut WasmModuleBuilder;
        WasmModuleBuilder::ctor(p_1, zone);
        p_1
    }
}
