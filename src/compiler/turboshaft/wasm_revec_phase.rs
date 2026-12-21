// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-phase.cc, src/compiler/turboshaft/wasm-revec-phase.h

use crate::lib::functional::{__policy_storage, function};
use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::assembler::AssemblerWasmRevecReducer;
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase1;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{WasmRevecAnalyzer, WasmRevecReducer};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::NewWithData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecVerifier {
    pub handler: function<*const __policy_storage, *const Graph>,
}

impl WasmRevecVerifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.handler.destroy(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(handler: Ptr<function<*const __policy_storage, *const Graph>>) -> Self {
        Self { handler: function::new_copy(handler) }
    }

    #[inline]
    pub unsafe fn verify(&self, graph: Ptr<Graph>) {
        if self.handler.to_bool() {
            self.handler.call(graph);
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(WasmRevecVerifier as NewWithData<function<*const __policy_storage, *const Graph>>: new(handler: Ptr<function<*const __policy_storage, *const Graph>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecPhase {
    pub _empty: u8,
}

impl WasmRevecPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftWasmRevec".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftWasmRevec") }

    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        rt::object!(analyzer = WasmRevecAnalyzer::construct(data, temp_zone, data.graph()));
        if analyzer.should_reduce() {
            data.set_wasm_revec_percent(analyzer.revectorized_percent());
            data.set_wasm_revec_analyzer(analyzer);
            rt::object!(
                scope =
                    UnparkedScopeIfNeeded::construct(data.broker(), FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value())
            );
            CopyingPhase1::run::<AssemblerWasmRevecReducer, WasmRevecReducer>(data, temp_zone);
            let isolate = Isolate::try_get_current();
            let revec_observer_for_test: Ptr<WasmRevecVerifier> =
                if !isolate.is_null() { isolate.wasm_revec_verifier_for_test() } else { Ptr::null() };
            if !revec_observer_for_test.is_null() {
                revec_observer_for_test.verify(data.graph());
            }
            data.clear_wasm_revec_analyzer();
        }
    }
}
