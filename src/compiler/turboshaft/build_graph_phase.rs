// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/build-graph-phase.cc, src/compiler/turboshaft/build-graph-phase.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turboshaft::graph_builder::BuildGraph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;

impl BuildGraphPhase {
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        schedule: *mut Schedule,
        linkage: *mut Linkage,
    ) -> __Cr_optional_15d95<u8> {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, PipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        let bailout = BuildGraph(data, schedule, temp_zone, linkage);
        if bailout.__Cr_to_bool_const_b2e93() {
            return bailout;
        }
        __Cr_optional_15d95::<u8>::__Cr_new_7944d()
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftBuildGraph".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        }
    }
}
