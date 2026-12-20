// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/build-graph-phase.cc, src/compiler/turboshaft/build-graph-phase.h

use crate::lib::string_view::string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turboshaft::graph_builder::BuildGraph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::__optional::optional::optional_BailoutReason;
use crate::src::zone::zone::Zone;

impl BuildGraphPhase {
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        schedule: *mut Schedule,
        linkage: *mut Linkage,
    ) -> optional_BailoutReason {
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(data), true);
        let _scope = rt::guard(&raw mut scope);
        let bailout = BuildGraph(data, schedule, temp_zone, linkage);
        if bailout.to_bool() {
            return bailout;
        }
        optional_BailoutReason::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildGraphPhase {
    pub _empty: u8,
}

impl BuildGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftBuildGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftBuildGraph".as_ptr(), __size_: 20 }
    }
}
