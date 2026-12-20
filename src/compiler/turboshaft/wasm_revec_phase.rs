// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-phase.cc, src/compiler/turboshaft/wasm-revec-phase.h

use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::copying_phase::turboshaft_CopyingPhase_383cb;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;

impl WasmRevecPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        rt::local!(analyzer, WasmRevecAnalyzer);
        WasmRevecAnalyzer::ctor(analyzer, data, temp_zone, PipelineData::graph(data));
        let _analyzer = rt::guard(analyzer);
        if WasmRevecAnalyzer::ShouldReduce(analyzer) {
            PipelineData::set_wasm_revec_percent(data, WasmRevecAnalyzer::revectorized_percent(analyzer));
            PipelineData::set_wasm_revec_analyzer(data, analyzer);
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(
                scope,
                PipelineData::broker(data),
                FlagValues::turboshaft_trace_reduction.to_bool(),
            );
            let _scope = rt::guard(scope);
            turboshaft_CopyingPhase_383cb::turboshaft_Run_PipelineData_ptr_Zone_ptr_69a02(data, temp_zone);
            let isolate = Isolate::TryGetCurrent();
            let revec_observer_for_test: *mut WasmRevecVerifier = if !isolate.is_null() {
                Isolate::wasm_revec_verifier_for_test(isolate)
            } else {
                std::ptr::null_mut::<WasmRevecVerifier>()
            };
            if !revec_observer_for_test.is_null() {
                WasmRevecVerifier::Verify(revec_observer_for_test, PipelineData::graph(data));
            }
            PipelineData::clear_wasm_revec_analyzer(data);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecVerifier {
    pub handler_: __Cr_function_703b7<*const __policy_storage, *const Graph>,
}

impl WasmRevecVerifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, *const Graph>::__Cr_dtor_38cdc(&raw mut (*this).handler_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(handler: *mut __Cr_function_703b7<*const __policy_storage, *const Graph>) -> Self {
        Self {
            handler_: __Cr_function_703b7::<*const __policy_storage, *const Graph>::__Cr_new_function_fn_ref_1357f(
                handler,
            ),
        }
    }

    #[inline]
    pub unsafe fn Verify(this: *mut Self, graph: *const Graph) {
        if __Cr_function_703b7::<*const __policy_storage, *const Graph>::to_bool(&raw const (*this).handler_) {
            __Cr_function_703b7::<*const __policy_storage, *const Graph>::__Cr_call_T_const_fdabb(
                &raw const (*this).handler_,
                graph,
            );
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftWasmRevec".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        }
    }
}
