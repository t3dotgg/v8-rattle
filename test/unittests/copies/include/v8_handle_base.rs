// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_script::{CompileHintsCollector, UnboundScript};
use crate::include::v8_template::DictionaryTemplate;
use crate::include::v8_wasm::WasmModuleObject;

impl IndirectHandleBase {
    // Returns the handler's "value" (direct or indirect pointer, depending on
    // whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value_CompileHintsCollector_0(this: *const Self) -> *mut CompileHintsCollector {
        ValueHelper::SlotAsValue_CompileHintsCollector_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_DictionaryTemplate_0(this: *const Self) -> *mut DictionaryTemplate {
        ValueHelper::SlotAsValue_DictionaryTemplate_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_SharedArrayBuffer_1(this: *const Self) -> *mut SharedArrayBuffer {
        ValueHelper::SlotAsValue_SharedArrayBuffer_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_UnboundScript_1(this: *const Self) -> *mut UnboundScript {
        ValueHelper::SlotAsValue_UnboundScript_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmModuleObject_1(this: *const Self) -> *mut WasmModuleObject {
        ValueHelper::SlotAsValue_WasmModuleObject_1_usize(*Self::slot_const(this))
    }
}
