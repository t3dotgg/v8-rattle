// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-phase.cc, src/compiler/turboshaft/wasm-in-js-inlining-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerWasmInJSInliningReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::pipelines::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::zone::zone::Zone;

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
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmInJSInlining") }
}

rt::forward!(WasmInJSInliningPhase as PhaseName: phase_name() -> *const i8 = Self::phase_name);
rt::forward!(WasmInJSInliningPhase as SynchronizationPointName: synchronization_point_name() -> string_view = Self::synchronization_point_name);

impl WasmInJSInliningPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Unpark the LocalHeap unconditionally: WasmInJsInliningInterface::ref_cast
        // dereferences `wasm_instance()` and creates canonical persistent handles in
        // release builds.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        // GVN (ValueNumberingReducer) is run here to deduplicate Wasm operations
        // across multiple inlined functions. This can also help with subsequent
        // wasm_gc typed optimizations or Wasm load elimination.
        CopyingPhase::run_2::<AssemblerWasmInJSInliningReducer, WasmInJSInliningReducer, (), ()>(data, temp_zone);
    }
}

rt::forward!(WasmInJSInliningPhase as Run: run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) = Self::run);
