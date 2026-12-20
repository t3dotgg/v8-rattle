// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/build-graph-phase.cc, src/compiler/turboshaft/build-graph-phase.h

use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turboshaft::graph_builder::build_graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildGraphPhase {
    pub _empty: u8,
}

impl BuildGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftBuildGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftBuildGraph") }

    pub unsafe fn run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        schedule: *mut Schedule,
        linkage: *mut Linkage,
    ) -> optional<BailoutReason> {
        rt::dcheck!(!schedule.is_null());
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        let bailout = build_graph(data, schedule, temp_zone, linkage);
        if bailout.to_bool() {
            return bailout;
        }
        optional::<BailoutReason>::new_bailout_reason()
    }
}
