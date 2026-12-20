// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-statistics.cc, src/compiler/pipeline-statistics.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_StatsScope, unique_ptr_i8_array};
use crate::lib::string::string;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_StatsScope};
use crate::src::diagnostics::compilation_statistics::{CompilationStatistics, CompilationStatistics_BasicStats};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;

impl PipelineStatisticsBase_CommonStats {
    pub unsafe fn Begin(this: *mut Self, pipeline_stats: *mut PipelineStatisticsBase) {
        let p_1 = rt::operator_new(size_of::<ZoneStats_StatsScope>()) as *mut ZoneStats_StatsScope;
        ZoneStats_StatsScope::ctor(p_1, (*pipeline_stats).zone_stats_);
        unique_ptr_StatsScope::reset_StatsScope_ptr(&raw mut (*this).scope_, p_1);
        (*this).outer_zone_initial_size_ = PipelineStatisticsBase::OuterZoneSize(pipeline_stats);
        (*this).allocated_bytes_at_start_ = (*this)
            .outer_zone_initial_size_
            .wrapping_sub((*pipeline_stats).total_stats_.outer_zone_initial_size_)
            .wrapping_add(ZoneStats::GetCurrentAllocatedBytes((*pipeline_stats).zone_stats_));
        // TODO(pthier): Move turboshaft specifics out of common class.
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::HasScope()) {
        //   graph_size_at_start_ =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        ElapsedTimer::Start(&raw mut (*this).timer_);
    }

    pub unsafe fn End(
        this: *mut Self,
        pipeline_stats: *mut PipelineStatisticsBase,
        diff: *mut CompilationStatistics_BasicStats,
    ) {
        string::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*diff).function_name_,
            &raw const (*pipeline_stats).function_name_,
        );
        (*diff).delta_ = ElapsedTimer::Elapsed(&raw const (*this).timer_);
        let outer_zone_diff =
            PipelineStatisticsBase::OuterZoneSize(pipeline_stats).wrapping_sub((*this).outer_zone_initial_size_);
        (*diff).max_allocated_bytes_ =
            outer_zone_diff.wrapping_add(ZoneStats_StatsScope::GetMaxAllocatedBytes((*this).scope_.op_arrow()));
        (*diff).absolute_max_allocated_bytes_ =
            (*diff).max_allocated_bytes_.wrapping_add((*this).allocated_bytes_at_start_);
        (*diff).total_allocated_bytes_ =
            outer_zone_diff.wrapping_add(ZoneStats_StatsScope::GetTotalAllocatedBytes((*this).scope_.op_arrow()));
        (*diff).input_graph_size_ = (*this).graph_size_at_start_;
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::HasScope()) {
        //   diff->output_graph_size_ =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        unique_ptr_StatsScope::reset_StatsScope_ptr(
            &raw mut (*this).scope_,
            std::ptr::null_mut::<ZoneStats_StatsScope>(),
        );
        ElapsedTimer::Stop(&raw mut (*this).timer_);
    }
}

impl PipelineStatisticsBase {
    pub unsafe fn ctor(
        this: *mut Self,
        outer_zone: *mut Zone,
        zone_stats: *mut ZoneStats,
        mut compilation_stats: shared_ptr<CompilationStatistics, *mut CompilationStatistics>,
        code_kind: CodeKind,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        (*this).outer_zone_ = outer_zone;
        (*this).zone_stats_ = zone_stats;
        (*this).compilation_stats_ =
            shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::__Cr_new_T_d58d3(compilation_stats);
        (*this).code_kind_ = code_kind;
        string::ctor(&raw mut (*this).function_name_);
        (*this).total_stats_ = PipelineStatisticsBase_CommonStats::new();
        (*this).phase_kind_name_ = std::ptr::null::<i8>();
        (*this).phase_kind_stats_ = PipelineStatisticsBase_CommonStats::new();
        (*this).phase_name_ = std::ptr::null::<i8>();
        (*this).phase_stats_ = PipelineStatisticsBase_CommonStats::new();
        PipelineStatisticsBase_CommonStats::Begin(&raw mut (*this).total_stats_, this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::local!(diff, CompilationStatistics_BasicStats);
            CompilationStatistics_BasicStats::ctor(diff);
            let _diff = rt::guard(diff);
            PipelineStatisticsBase_CommonStats::End(&raw mut (*this).total_stats_, this, diff);
            CompilationStatistics::RecordTotalStats((*this).compilation_stats_.op_arrow(), diff);
        }
        PipelineStatisticsBase_CommonStats::dtor(&raw mut (*this).phase_stats_);
        PipelineStatisticsBase_CommonStats::dtor(&raw mut (*this).phase_kind_stats_);
        PipelineStatisticsBase_CommonStats::dtor(&raw mut (*this).total_stats_);
        string::__Cr_dtor_8796b(&raw mut (*this).function_name_);
        shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::dtor(&raw mut (*this).compilation_stats_);
    }

    pub unsafe fn BeginPhaseKind(this: *mut Self, phase_kind_name: *const i8) {
        (*this).phase_kind_name_ = phase_kind_name;
        PipelineStatisticsBase_CommonStats::Begin(&raw mut (*this).phase_kind_stats_, this);
    }

    pub unsafe fn EndPhaseKind(this: *mut Self, diff: *mut CompilationStatistics_BasicStats) {
        PipelineStatisticsBase_CommonStats::End(&raw mut (*this).phase_kind_stats_, this, diff);
        CompilationStatistics::RecordPhaseKindStats(
            (*this).compilation_stats_.op_arrow(),
            (*this).phase_kind_name_,
            diff,
        );
    }

    pub unsafe fn BeginPhase(this: *mut Self, phase_name: *const i8) {
        (*this).phase_name_ = phase_name;
        PipelineStatisticsBase_CommonStats::Begin(&raw mut (*this).phase_stats_, this);
    }

    pub unsafe fn EndPhase(this: *mut Self, diff: *mut CompilationStatistics_BasicStats) {
        PipelineStatisticsBase_CommonStats::End(&raw mut (*this).phase_stats_, this, diff);
        CompilationStatistics::RecordPhaseStats(
            (*this).compilation_stats_.op_arrow(),
            (*this).phase_kind_name_,
            (*this).phase_name_,
            diff,
        );
    }
}

impl TurbofanPipelineStatistics {
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
        mut compilation_stats: shared_ptr<CompilationStatistics, *mut CompilationStatistics>,
        zone_stats: *mut ZoneStats,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        PipelineStatisticsBase::ctor(
            this as *mut PipelineStatisticsBase,
            OptimizedCompilationInfo::zone(info),
            zone_stats,
            shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::__Cr_new_T_d58d3(compilation_stats),
            OptimizedCompilationInfo::code_kind(info),
        );
        if OptimizedCompilationInfo::has_shared_info(info) {
            {
                rt::temp!(t_2, unique_ptr_i8_array);
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    (*{
                        *t_2.p() = SharedFunctionInfo::DebugNameCStr(
                            OptimizedCompilationInfo::shared_info(info).internal_op_arrow_const_e867b().op_arrow(),
                        );
                        t_2.live()
                    })
                    .get(),
                    rt::zeroed!(allocator<i8>),
                );
                PipelineStatisticsBase::set_function_name(this as *mut PipelineStatisticsBase, t_1.live());
            }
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
pub struct PipelineStatisticsBase {
    pub outer_zone_: *mut Zone,
    pub zone_stats_: *mut ZoneStats,
    pub compilation_stats_: shared_ptr<CompilationStatistics, *mut CompilationStatistics>,
    pub code_kind_: CodeKind,
    pub function_name_: string,
    /// Stats for the entire compilation.
    pub total_stats_: PipelineStatisticsBase_CommonStats,
    /// Stats for phase kind.
    pub phase_kind_name_: *const i8,
    pub phase_kind_stats_: PipelineStatisticsBase_CommonStats,
    /// Stats for phase.
    pub phase_name_: *const i8,
    pub phase_stats_: PipelineStatisticsBase_CommonStats,
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn OuterZoneSize(this: *mut Self) -> usize { Zone::allocation_size((*this).outer_zone_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineStatisticsBase_CommonStats {
    pub scope_: unique_ptr_StatsScope,
    pub timer_: ElapsedTimer,
    pub outer_zone_initial_size_: usize,
    pub allocated_bytes_at_start_: usize,
    pub graph_size_at_start_: usize,
}

impl PipelineStatisticsBase_CommonStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_StatsScope::__Cr_dtor_bf382(&raw mut (*this).scope_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope_: unique_ptr_StatsScope::new_157(),
            timer_: ElapsedTimer::new(),
            outer_zone_initial_size_: 0,
            allocated_bytes_at_start_: 0,
            graph_size_at_start_: 0,
        }
    }
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn InPhaseKind(this: *mut Self) -> bool { (*this).phase_kind_stats_.scope_.to_bool() }

    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, function_name: *mut string) {
        string::assign_string_ref(&raw mut (*this).function_name_, function_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

/// We log detailed phase information about the pipeline
/// in both the v8.turbofan and the v8.wasm.turbofan categories.
pub static TurbofanPipelineStatistics_kTraceCategory: rt::Const<[i8; 69]> =
    rt::Const::new(rt::chars(b"disabled-by-default-v8.turbofan,disabled-by-default-v8.wasm.turbofan"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScope {
    pub pipeline_stats_: *mut TurbofanPipelineStatistics,
}

impl rt::Destroy for PhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScope) { PhaseScope::dtor(this) }
}

impl PhaseScope {
    #[inline]
    pub unsafe fn new(pipeline_stats: *mut TurbofanPipelineStatistics, name: *const i8) -> Self {
        let this = Self { pipeline_stats_: pipeline_stats };
        if !this.pipeline_stats_.is_null() {
            TurbofanPipelineStatistics::BeginPhase(this.pipeline_stats_, name);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).pipeline_stats_.is_null() {
            TurbofanPipelineStatistics::EndPhase((*this).pipeline_stats_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScopeKind {
    pub pipeline_stats_: *mut TurbofanPipelineStatistics,
}

impl rt::Destroy for PhaseScopeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScopeKind) { PhaseScopeKind::dtor(this) }
}

impl PhaseScopeKind {
    #[inline]
    pub unsafe fn new(pipeline_stats: *mut TurbofanPipelineStatistics, name: *const i8) -> Self {
        let this = Self { pipeline_stats_: pipeline_stats };
        if !this.pipeline_stats_.is_null() {
            TurbofanPipelineStatistics::BeginPhaseKind(this.pipeline_stats_, name);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).pipeline_stats_.is_null() {
            TurbofanPipelineStatistics::EndPhaseKind((*this).pipeline_stats_);
        }
    }
}
