// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pipeline-statistics.cc, src/maglev/maglev-pipeline-statistics.h

use crate::lib::memory::{Destroy, allocator, shared_ptr};
use crate::lib::string::string;
use crate::src::compiler::pipeline_statistics::PipelineStatisticsBase;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::diagnostics::compilation_statistics::{BasicStats, CompilationStatistics};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

pub static TRACE_CATEGORY: rt::Const<[i8; 30]> = rt::Const::new(rt::chars(b"disabled-by-default-v8.maglev"));

impl MaglevPipelineStatistics {
    pub unsafe fn construct(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        zone_stats: *mut ZoneStats,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        PipelineStatisticsBase::construct(
            this as *mut PipelineStatisticsBase,
            MaglevCompilationInfo::zone(info),
            zone_stats,
            <shared_ptr<CompilationStatistics>>::new_copy(compilation_stats),
            CodeKind::MAGLEV,
        );
        PipelineStatisticsBase::set_function_name(
            this as *mut PipelineStatisticsBase,
            &mut rt::scoped(string::with_s(
                rt::scoped(SharedFunctionInfo::debug_name_c_str(
                    JSFunction::shared(MaglevCompilationInfo::toplevel_function(info).arrow().arrow()).arrow(),
                ))
                .0
                .get(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        if PipelineStatisticsBase::in_phase_kind(this as *mut PipelineStatisticsBase) {
            Self::end_phase_kind(this);
        }
        PipelineStatisticsBase::destroy(this as *mut PipelineStatisticsBase);
    }
}

rt::forward!(MaglevPipelineStatistics as Destroy: destroy(this: *mut Self) = Self::destroy);

impl MaglevPipelineStatistics {
    pub unsafe fn begin_phase_kind(this: *mut Self, name: *const i8) {
        if PipelineStatisticsBase::in_phase_kind(this as *mut PipelineStatisticsBase) {
            Self::end_phase_kind(this);
        }
        PipelineStatisticsBase::begin_phase_kind(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn end_phase_kind(this: *mut Self) {
        rt::scoped!(BasicStats, diff = BasicStats::new());
        PipelineStatisticsBase::end_phase_kind(this as *mut PipelineStatisticsBase, &raw mut diff);
    }

    pub unsafe fn begin_phase(this: *mut Self, name: *const i8) {
        PipelineStatisticsBase::begin_phase(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn end_phase(this: *mut Self) {
        rt::scoped!(BasicStats, diff = BasicStats::new());
        PipelineStatisticsBase::end_phase(this as *mut PipelineStatisticsBase, &raw mut diff);
    }
}
