// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-phase.cc, src/compiler/turboshaft/wasm-revec-phase.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::copying_phase::CopyingPhase_5;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecVerifier {
    pub handler: function<*const __policy_storage, *const Graph>,
}

impl WasmRevecVerifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function::<*const __policy_storage, *const Graph>::destroy(&raw mut (*this).handler);
    }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for WasmRevecVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmRevecVerifier::destroy(this) }
}

impl WasmRevecVerifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(handler: *mut function<*const __policy_storage, *const Graph>) -> Self {
        Self { handler: function::<*const __policy_storage, *const Graph>::new_copy(handler) }
    }

    #[inline]
    pub unsafe fn verify(this: *mut Self, graph: *const Graph) {
        if function::<*const __policy_storage, *const Graph>::to_bool(&raw const (*this).handler) {
            function::<*const __policy_storage, *const Graph>::call_3(&raw const (*this).handler, graph);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecPhase {
    pub _empty: u8,
}

impl WasmRevecPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftWasmRevec".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftWasmRevec".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for WasmRevecPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { WasmRevecPhase::phase_name() }
}

impl SynchronizationPointName for WasmRevecPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        WasmRevecPhase::synchronization_point_name()
    }
}

impl WasmRevecPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::object!(analyzer = WasmRevecAnalyzer::construct(data, temp_zone, PipelineData::graph(data)));
        if WasmRevecAnalyzer::should_reduce(analyzer) {
            PipelineData::set_wasm_revec_percent(data, WasmRevecAnalyzer::revectorized_percent(analyzer));
            PipelineData::set_wasm_revec_analyzer(data, analyzer);
            rt::object!(
                scope = UnparkedScopeIfNeeded::construct(
                    PipelineData::broker(data),
                    FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool()
                )
            );
            CopyingPhase_5::run_wasm_revec_reducer(data, temp_zone);
            let isolate = Isolate::try_get_current();
            let revec_observer_for_test: *mut WasmRevecVerifier = if !isolate.is_null() {
                Isolate::wasm_revec_verifier_for_test(isolate)
            } else {
                std::ptr::null_mut::<WasmRevecVerifier>()
            };
            if !revec_observer_for_test.is_null() {
                WasmRevecVerifier::verify(revec_observer_for_test, PipelineData::graph(data));
            }
            PipelineData::clear_wasm_revec_analyzer(data);
        }
    }
}

impl Run for WasmRevecPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        WasmRevecPhase::run(this, data, temp_zone)
    }
}
