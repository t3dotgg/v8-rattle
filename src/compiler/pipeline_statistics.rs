// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-statistics.cc, src/compiler/pipeline-statistics.h

use crate::lib::memory::{UniquePtrI8Array, UniquePtrStatsScope, allocator, shared_ptr};
use crate::lib::string::basic_string;
use crate::src::api::api::Destroy;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::zone_stats::{StatsScope, ZoneStats};
use crate::src::diagnostics::compilation_statistics::{BasicStats, CompilationStatistics};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineStatisticsBase {
    pub outer_zone: *mut Zone,
    pub zone_stats: *mut ZoneStats,
    pub compilation_stats: shared_ptr<CompilationStatistics>,
    pub code_kind: CodeKind,
    pub function_name: basic_string<i8>,
    /// Stats for the entire compilation.
    pub total_stats: CommonStats,
    /// Stats for phase kind.
    pub phase_kind_name: *const i8,
    pub phase_kind_stats: CommonStats,
    /// Stats for phase.
    pub phase_name: *const i8,
    pub phase_stats: CommonStats,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonStats {
    pub scope: UniquePtrStatsScope,
    pub timer: ElapsedTimer,
    pub outer_zone_initial_size: usize,
    pub allocated_bytes_at_start: usize,
    pub graph_size_at_start: usize,
}

impl CommonStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope: UniquePtrStatsScope::new(),
            timer: ElapsedTimer::new(),
            outer_zone_initial_size: 0,
            allocated_bytes_at_start: 0,
            graph_size_at_start: 0,
        }
    }
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn outer_zone_size(this: *mut Self) -> usize { Zone::allocation_size((*this).outer_zone) }
}

impl CommonStats {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrStatsScope::destroy_2::<()>(&raw mut (*this).scope); }
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn in_phase_kind(this: *mut Self) -> bool { (*this).phase_kind_stats.scope.to_bool() }

    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, function_name: *mut basic_string<i8>) {
        <basic_string<i8>>::assign_string(&raw mut (*this).function_name, function_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

/// We log detailed phase information about the pipeline
/// in both the v8.turbofan and the v8.wasm.turbofan categories.
pub static TRACE_CATEGORY: rt::Const<[i8; 69]> =
    rt::Const::new(rt::chars(b"disabled-by-default-v8.turbofan,disabled-by-default-v8.wasm.turbofan"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScope {
    pub pipeline_stats: *mut TurbofanPipelineStatistics,
}

impl PhaseScope {
    #[inline]
    pub unsafe fn new(pipeline_stats: *mut TurbofanPipelineStatistics, name: *const i8) -> Self {
        let this = Self { pipeline_stats };
        if !this.pipeline_stats.is_null() {
            TurbofanPipelineStatistics::begin_phase(this.pipeline_stats, name);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).pipeline_stats.is_null() {
            TurbofanPipelineStatistics::end_phase((*this).pipeline_stats);
        }
    }
}

impl rt::Destroy for PhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScope) { PhaseScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScopeKind {
    pub pipeline_stats: *mut TurbofanPipelineStatistics,
}

impl PhaseScopeKind {
    #[inline]
    pub unsafe fn new(pipeline_stats: *mut TurbofanPipelineStatistics, name: *const i8) -> Self {
        let this = Self { pipeline_stats };
        if !this.pipeline_stats.is_null() {
            TurbofanPipelineStatistics::begin_phase_kind(this.pipeline_stats, name);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).pipeline_stats.is_null() {
            TurbofanPipelineStatistics::end_phase_kind((*this).pipeline_stats);
        }
    }
}

impl rt::Destroy for PhaseScopeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScopeKind) { PhaseScopeKind::destroy(this) }
}

impl CommonStats {
    pub unsafe fn begin(this: *mut Self, pipeline_stats: *mut PipelineStatisticsBase) {
        let p = rt::operator_new(size_of::<StatsScope>()) as *mut StatsScope;
        StatsScope::construct(p, (*pipeline_stats).zone_stats);
        UniquePtrStatsScope::reset::<()>(&raw mut (*this).scope, p);
        (*this).outer_zone_initial_size = PipelineStatisticsBase::outer_zone_size(pipeline_stats);
        (*this).allocated_bytes_at_start = (*this)
            .outer_zone_initial_size
            .wrapping_sub((*pipeline_stats).total_stats.outer_zone_initial_size)
            .wrapping_add(ZoneStats::get_current_allocated_bytes((*pipeline_stats).zone_stats));
        // TODO(pthier): Move turboshaft specifics out of common class.
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::has_scope()) {
        //   graph_size_at_start =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        ElapsedTimer::start(&raw mut (*this).timer);
    }

    pub unsafe fn end(this: *mut Self, pipeline_stats: *mut PipelineStatisticsBase, diff: *mut BasicStats) {
        <basic_string<i8>>::assign_str_str_2(
            &raw mut (*diff).function_name,
            &raw const (*pipeline_stats).function_name,
        );
        (*diff).delta = ElapsedTimer::elapsed(&raw const (*this).timer);
        let outer_zone_diff =
            PipelineStatisticsBase::outer_zone_size(pipeline_stats).wrapping_sub((*this).outer_zone_initial_size);
        (*diff).max_allocated_bytes =
            outer_zone_diff.wrapping_add(StatsScope::get_max_allocated_bytes((*this).scope.arrow()));
        (*diff).absolute_max_allocated_bytes =
            (*diff).max_allocated_bytes.wrapping_add((*this).allocated_bytes_at_start);
        (*diff).total_allocated_bytes =
            outer_zone_diff.wrapping_add(StatsScope::get_total_allocated_bytes((*this).scope.arrow()));
        (*diff).input_graph_size = (*this).graph_size_at_start;
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::has_scope()) {
        //   diff->output_graph_size =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        UniquePtrStatsScope::reset::<()>(&raw mut (*this).scope, std::ptr::null_mut::<StatsScope>());
        ElapsedTimer::stop(&raw mut (*this).timer);
    }
}

impl PipelineStatisticsBase {
    pub unsafe fn construct(
        this: *mut Self,
        outer_zone: *mut Zone,
        zone_stats: *mut ZoneStats,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        code_kind: CodeKind,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        (*this).outer_zone = outer_zone;
        (*this).zone_stats = zone_stats;
        (*this).compilation_stats = <shared_ptr<CompilationStatistics>>::new_copy(compilation_stats);
        (*this).code_kind = code_kind;
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
        (*this).total_stats = CommonStats::new();
        (*this).phase_kind_name = std::ptr::null::<i8>();
        (*this).phase_kind_stats = CommonStats::new();
        (*this).phase_name = std::ptr::null::<i8>();
        (*this).phase_stats = CommonStats::new();
        CommonStats::begin(&raw mut (*this).total_stats, this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::object!(diff = BasicStats::construct());
            CommonStats::end(&raw mut (*this).total_stats, this, diff);
            CompilationStatistics::record_total_stats((*this).compilation_stats.arrow(), diff);
        }
        CommonStats::destroy(&raw mut (*this).phase_stats);
        CommonStats::destroy(&raw mut (*this).phase_kind_stats);
        CommonStats::destroy(&raw mut (*this).total_stats);
        <basic_string<i8>>::destroy(&raw mut (*this).function_name);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).compilation_stats);
    }

    pub unsafe fn begin_phase_kind(this: *mut Self, phase_kind_name: *const i8) {
        (*this).phase_kind_name = phase_kind_name;
        CommonStats::begin(&raw mut (*this).phase_kind_stats, this);
    }

    pub unsafe fn end_phase_kind(this: *mut Self, diff: *mut BasicStats) {
        CommonStats::end(&raw mut (*this).phase_kind_stats, this, diff);
        CompilationStatistics::record_phase_kind_stats(
            (*this).compilation_stats.arrow(),
            (*this).phase_kind_name,
            diff,
        );
    }

    pub unsafe fn begin_phase(this: *mut Self, phase_name: *const i8) {
        (*this).phase_name = phase_name;
        CommonStats::begin(&raw mut (*this).phase_stats, this);
    }

    pub unsafe fn end_phase(this: *mut Self, diff: *mut BasicStats) {
        CommonStats::end(&raw mut (*this).phase_stats, this, diff);
        CompilationStatistics::record_phase_stats(
            (*this).compilation_stats.arrow(),
            (*this).phase_kind_name,
            (*this).phase_name,
            diff,
        );
    }
}

impl TurbofanPipelineStatistics {
    pub unsafe fn construct(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        zone_stats: *mut ZoneStats,
    ) {
        let _compilation_stats = rt::guard(&raw mut compilation_stats);
        PipelineStatisticsBase::construct(
            this as *mut PipelineStatisticsBase,
            OptimizedCompilationInfo::zone(info),
            zone_stats,
            <shared_ptr<CompilationStatistics>>::new_copy(compilation_stats),
            OptimizedCompilationInfo::code_kind(info),
        );
        if OptimizedCompilationInfo::has_shared_info(info) {
            {
                rt::temp!(t, UniquePtrI8Array);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    (*{
                        *t.p() = SharedFunctionInfo::debug_name_c_str(
                            OptimizedCompilationInfo::shared_info(info).arrow().arrow(),
                        );
                        t.live()
                    })
                    .get(),
                    rt::zeroed!(allocator<i8>),
                );
                PipelineStatisticsBase::set_function_name(this as *mut PipelineStatisticsBase, t_2.live());
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if PipelineStatisticsBase::in_phase_kind(this as *mut PipelineStatisticsBase) {
            Self::end_phase_kind(this);
        }
        PipelineStatisticsBase::destroy(this as *mut PipelineStatisticsBase);
    }
}

impl Destroy for TurbofanPipelineStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TurbofanPipelineStatistics::destroy(this) }
}

impl TurbofanPipelineStatistics {
    pub unsafe fn begin_phase_kind(this: *mut Self, name: *const i8) {
        if PipelineStatisticsBase::in_phase_kind(this as *mut PipelineStatisticsBase) {
            Self::end_phase_kind(this);
        }
        PipelineStatisticsBase::begin_phase_kind(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn end_phase_kind(this: *mut Self) {
        rt::object!(diff = BasicStats::construct());
        PipelineStatisticsBase::end_phase_kind(this as *mut PipelineStatisticsBase, diff);
    }

    pub unsafe fn begin_phase(this: *mut Self, name: *const i8) {
        PipelineStatisticsBase::begin_phase(this as *mut PipelineStatisticsBase, name);
    }

    pub unsafe fn end_phase(this: *mut Self) {
        rt::object!(diff = BasicStats::construct());
        PipelineStatisticsBase::end_phase(this as *mut PipelineStatisticsBase, diff);
    }
}
