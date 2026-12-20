// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-phase.cc, src/compiler/turboshaft/wasm-in-js-inlining-phase.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_b9965;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl WasmInJSInliningPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Unpark the LocalHeap unconditionally: WasmInJsInliningInterface::RefCast
        // dereferences `wasm_instance()` and creates canonical persistent handles in
        // release builds.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, PipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        // GVN (ValueNumberingReducer) is run here to deduplicate Wasm operations
        // across multiple inlined functions. This can also help with subsequent
        // WasmGC typed optimizations or Wasm load elimination.
        turboshaft_CopyingPhase_b9965::turboshaft_Run_PipelineData_ptr_Zone_ptr_3c90d(data, temp_zone);
    }
}

/// This reducer is part of the JavaScript pipeline and inlines the code of
/// sufficiently small/hot Wasm functions into the caller JS function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInJSInliningPhase {
    pub _empty: u8,
}

impl WasmInJSInliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmInJSInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftWasmInJSInlining".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }
}
