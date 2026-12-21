// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/build-graph-phase.cc, src/compiler/turboshaft/build-graph-phase.h

use crate::lib::optional::optional_2;
use crate::lib::string_view::string_view;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turboshaft::graph_builder::build_graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildGraphPhase {
    pub _empty: u8,
}

impl BuildGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftBuildGraph".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildGraph") }

    pub unsafe fn run(
        &self,
        data: Ptr<PipelineData>,
        temp_zone: Ptr<Zone>,
        schedule: Ptr<Schedule>,
        linkage: Ptr<Linkage>,
    ) -> optional_2<BailoutReason> {
        rt::dcheck!(!schedule.is_null());
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        let bailout = build_graph(data, schedule, temp_zone, linkage);
        if bailout.to_bool() {
            return bailout;
        }
        optional_2::new()
    }
}
