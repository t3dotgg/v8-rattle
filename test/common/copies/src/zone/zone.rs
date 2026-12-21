// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

impl Zone {
    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn make_wasm_module_builder(&self, zone: Ptr<Self>) -> Ptr<WasmModuleBuilder> {
        let memory = self.allocate(size_of::<WasmModuleBuilder>());
        let p = memory.cast::<WasmModuleBuilder>();
        p.construct(zone);
        p
    }
}
