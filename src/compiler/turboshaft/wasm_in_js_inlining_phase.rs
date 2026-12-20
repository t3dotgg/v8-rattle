// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-phase.cc, src/compiler/turboshaft/wasm-in-js-inlining-phase.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_3;
use crate::src::compiler::turboshaft::phase::PipelineData;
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmInJSInlining".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmInJSInliningPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmInJSInliningPhase::phase_name() }
}

impl SynchronizationPointName for WasmInJSInliningPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmInJSInliningPhase::synchronization_point_name()
    }
}

impl WasmInJSInliningPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // Unpark the LocalHeap unconditionally: WasmInJsInliningInterface::ref_cast
        // dereferences `wasm_instance()` and creates canonical persistent handles in
        // release builds.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        // GVN (ValueNumberingReducer) is run here to deduplicate Wasm operations
        // across multiple inlined functions. This can also help with subsequent
        // wasm_gc typed optimizations or Wasm load elimination.
        CopyingPhase_3::run_wasm_in_js_inlining_reducer(data, temp_zone);
    }
}

impl Run for WasmInJSInliningPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmInJSInliningPhase::run(this, data, temp_zone)
    }
}
