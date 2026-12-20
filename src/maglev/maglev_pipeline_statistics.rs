// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pipeline-statistics.cc, src/maglev/maglev-pipeline-statistics.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string::string;
use crate::src::compiler::pipeline_statistics::PipelineStatisticsBase;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::diagnostics::compilation_statistics::{CompilationStatistics, CompilationStatistics_BasicStats};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;

impl MaglevPipelineStatistics {
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        mut compilation_stats: shared_ptr<CompilationStatistics, *mut CompilationStatistics>,
        zone_stats: *mut ZoneStats,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        PipelineStatisticsBase::ctor(
            this as *mut PipelineStatisticsBase,
            MaglevCompilationInfo::zone(info),
            zone_stats,
            shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::__Cr_new_T_d58d3(compilation_stats),
            code_kind::MAGLEV,
        );
        {
            rt::temp!(t_2, unique_ptr_i8_array);
            rt::temp!(t_1, string);
            string::ctor_0(
                t_1.p(),
                (*{
                    *t_2.p() = SharedFunctionInfo::DebugNameCStr(
                        JSFunction::shared(
                            MaglevCompilationInfo::toplevel_function(info).internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow(),
                    );
                    t_2.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            PipelineStatisticsBase::set_function_name(this as *mut PipelineStatisticsBase, t_1.live());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if PipelineStatisticsBase::InPhaseKind(this as *mut PipelineStatisticsBase) {
            Self::EndPhaseKind(this);
        }
        PipelineStatisticsBase::dtor(this as *mut PipelineStatisticsBase);
    }

    pub unsafe fn BeginPhaseKind(this: *mut Self, name: *const i8) {
        if PipelineStatisticsBase::InPhaseKind(this as *mut PipelineStatisticsBase) {
            Self::EndPhaseKind(this);
        }
        PipelineStatisticsBase::BeginPhaseKind(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn EndPhaseKind(this: *mut Self) {
        rt::local!(diff, CompilationStatistics_BasicStats);
        CompilationStatistics_BasicStats::ctor(diff);
        let _diff = rt::guard(diff);
        PipelineStatisticsBase::EndPhaseKind(this as *mut PipelineStatisticsBase, diff);
    }

    pub unsafe fn BeginPhase(this: *mut Self, name: *const i8) {
        PipelineStatisticsBase::BeginPhase(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn EndPhase(this: *mut Self) {
        rt::local!(diff, CompilationStatistics_BasicStats);
        CompilationStatistics_BasicStats::ctor(diff);
        let _diff = rt::guard(diff);
        PipelineStatisticsBase::EndPhase(this as *mut PipelineStatisticsBase, diff);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

pub static MaglevPipelineStatistics_kTraceCategory: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"disabled-by-default-v8.maglev"));
