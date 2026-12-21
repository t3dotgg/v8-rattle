// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline-statistics.cc, src/compiler/pipeline-statistics.h

use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::zone_stats::{StatsScope, ZoneStats};
use crate::src::diagnostics::compilation_statistics::{BasicStats, CompilationStatistics};
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineStatisticsBase {
    pub outer_zone: Ptr<Zone>,
    pub zone_stats: Ptr<ZoneStats>,
    pub compilation_stats: shared_ptr<CompilationStatistics>,
    pub code_kind: CodeKind,
    pub function_name: string,
    /// Stats for the entire compilation.
    pub total_stats: CommonStats,
    /// Stats for phase kind.
    pub phase_kind_name: Ptr<i8>,
    pub phase_kind_stats: CommonStats,
    /// Stats for phase.
    pub phase_name: Ptr<i8>,
    pub phase_stats: CommonStats,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonStats {
    pub scope: unique_ptr<StatsScope, default_delete<StatsScope>>,
    pub timer: ElapsedTimer,
    pub outer_zone_initial_size: usize,
    pub allocated_bytes_at_start: usize,
    pub graph_size_at_start: usize,
}

impl CommonStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope: unique_ptr::new(),
            timer: ElapsedTimer::new(),
            outer_zone_initial_size: 0,
            allocated_bytes_at_start: 0,
            graph_size_at_start: 0,
        }
    }
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn outer_zone_size(&self) -> usize { self.outer_zone.allocation_size() }
}

impl CommonStats {
    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy::<(), (), (), ()>(); }
}

impl PipelineStatisticsBase {
    #[inline]
    pub unsafe fn in_phase_kind(&self) -> bool { self.phase_kind_stats.scope.to_bool() }

    #[inline]
    pub unsafe fn set_function_name(&self, function_name: Ptr<string>) {
        self.function_name.assign_string(function_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

rt::derives!(TurbofanPipelineStatistics, base: PipelineStatisticsBase);

/// We log detailed phase information about the pipeline
/// in both the v8.turbofan and the v8.wasm.turbofan categories.
pub static TRACE_CATEGORY: rt::Const<[i8; 69]> =
    rt::Const::new(rt::chars(b"disabled-by-default-v8.turbofan,disabled-by-default-v8.wasm.turbofan"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScope {
    pub pipeline_stats: Ptr<TurbofanPipelineStatistics>,
}

impl PhaseScope {
    #[inline]
    pub unsafe fn new(pipeline_stats: Ptr<TurbofanPipelineStatistics>, name: Ptr<i8>) -> Self {
        let this = Self { pipeline_stats };
        if !this.pipeline_stats.is_null() {
            this.pipeline_stats.begin_phase(name);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.pipeline_stats.is_null() {
            self.pipeline_stats.end_phase();
        }
    }
}

impl rt::Destroy for PhaseScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScope) { PhaseScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseScopeKind {
    pub pipeline_stats: Ptr<TurbofanPipelineStatistics>,
}

impl PhaseScopeKind {
    #[inline]
    pub unsafe fn new(pipeline_stats: Ptr<TurbofanPipelineStatistics>, name: Ptr<i8>) -> Self {
        let this = Self { pipeline_stats };
        if !this.pipeline_stats.is_null() {
            this.pipeline_stats.begin_phase_kind(name);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.pipeline_stats.is_null() {
            self.pipeline_stats.end_phase_kind();
        }
    }
}

impl rt::Destroy for PhaseScopeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseScopeKind) { PhaseScopeKind::destroy(&*this) }
}

impl CommonStats {
    pub unsafe fn begin(&self, pipeline_stats: Ptr<PipelineStatisticsBase>) {
        // DCHECK(!scope);
        self.scope.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<StatsScope>()).cast::<StatsScope>();
            p.construct(pipeline_stats.zone_stats);
            p
        });
        self.m().outer_zone_initial_size = pipeline_stats.outer_zone_size();
        self.m().allocated_bytes_at_start = self
            .outer_zone_initial_size
            .wrapping_sub(pipeline_stats.total_stats.outer_zone_initial_size)
            .wrapping_add(pipeline_stats.zone_stats.get_current_allocated_bytes());
        // TODO(pthier): Move turboshaft specifics out of common class.
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::has_scope()) {
        //   graph_size_at_start =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        self.timer.start();
    }

    pub unsafe fn end(&self, pipeline_stats: Ptr<PipelineStatisticsBase>, diff: Ptr<BasicStats>) {
        // DCHECK(scope);
        diff.function_name.assign_str_str_2(pipeline_stats.function_name.p());
        diff.m().delta = self.timer.elapsed();
        let outer_zone_diff = pipeline_stats.outer_zone_size().wrapping_sub(self.outer_zone_initial_size);
        diff.m().max_allocated_bytes = outer_zone_diff.wrapping_add(self.scope.get_max_allocated_bytes());
        diff.m().absolute_max_allocated_bytes = diff.max_allocated_bytes.wrapping_add(self.allocated_bytes_at_start);
        diff.m().total_allocated_bytes = outer_zone_diff.wrapping_add(self.scope.get_total_allocated_bytes());
        diff.m().input_graph_size = self.graph_size_at_start;
        // TODO(nicohartmann): This is a bit more difficult to do cleanly here without
        // the use of contextual variables. Add proper Turboshaft statistics in a
        // follow up CL.
        //
        // if (turboshaft::PipelineData::has_scope()) {
        //   diff->output_graph_size =
        //       turboshaft::PipelineData::Get().graph().number_of_operations();
        // }
        self.scope.reset::<(), (), (), ()>(Ptr::null());
        self.timer.stop();
    }
}

impl PipelineStatisticsBase {
    pub unsafe fn construct(
        &self,
        outer_zone: Ptr<Zone>,
        zone_stats: Ptr<ZoneStats>,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        code_kind: CodeKind,
    ) {
        let _compilation_stats = rt::guard(compilation_stats.p());
        self.m().outer_zone = outer_zone;
        self.m().zone_stats = zone_stats;
        self.m().compilation_stats = shared_ptr::new_copy(compilation_stats);
        self.m().code_kind = code_kind;
        self.m().function_name = string::new();
        self.m().total_stats = CommonStats::new();
        self.m().phase_kind_name = Ptr::null();
        self.m().phase_kind_stats = CommonStats::new();
        self.m().phase_name = Ptr::null();
        self.m().phase_stats = CommonStats::new();
        self.total_stats.begin(self.p());
    }

    pub unsafe fn destroy(&self) {
        {
            rt::scoped!(BasicStats, diff = BasicStats::new());
            self.total_stats.end(self.p(), diff.p());
            self.compilation_stats.record_total_stats(diff.p());
        }
        self.phase_stats.destroy();
        self.phase_kind_stats.destroy();
        self.total_stats.destroy();
        self.function_name.destroy();
        self.compilation_stats.destroy();
    }

    pub unsafe fn begin_phase_kind(&self, phase_kind_name: Ptr<i8>) {
        // DCHECK(!InPhase());
        self.m().phase_kind_name = phase_kind_name;
        self.phase_kind_stats.begin(self.p());
    }

    pub unsafe fn end_phase_kind(&self, diff: Ptr<BasicStats>) {
        // DCHECK(!InPhase());
        self.phase_kind_stats.end(self.p(), diff);
        self.compilation_stats.record_phase_kind_stats(self.phase_kind_name, diff);
    }

    pub unsafe fn begin_phase(&self, phase_name: Ptr<i8>) {
        rt::dcheck!(self.in_phase_kind());
        self.m().phase_name = phase_name;
        self.phase_stats.begin(self.p());
    }

    pub unsafe fn end_phase(&self, diff: Ptr<BasicStats>) {
        rt::dcheck!(self.in_phase_kind());
        self.phase_stats.end(self.p(), diff);
        self.compilation_stats.record_phase_stats(self.phase_kind_name, self.phase_name, diff);
    }
}

impl TurbofanPipelineStatistics {
    pub unsafe fn construct(
        &self,
        info: Ptr<OptimizedCompilationInfo>,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        zone_stats: Ptr<ZoneStats>,
    ) {
        let _compilation_stats = rt::guard(compilation_stats.p());
        PipelineStatisticsBase::construct(
            self,
            info.zone(),
            zone_stats,
            shared_ptr::new_copy(compilation_stats),
            info.code_kind(),
        );
        if info.has_shared_info() {
            self.set_function_name(Ptr::to(
                &mut rt::scoped(string::with_value(
                    rt::scoped(info.shared_info().debug_name_c_str()).0.get(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
        }
    }

    pub unsafe fn destroy(&self) {
        if self.in_phase_kind() {
            self.end_phase_kind();
        }
        PipelineStatisticsBase::destroy(self);
    }

    pub unsafe fn begin_phase_kind(&self, name: Ptr<i8>) {
        if self.in_phase_kind() {
            self.end_phase_kind();
        }
        PipelineStatisticsBase::begin_phase_kind(self, name);
    }

    pub unsafe fn end_phase_kind(&self) {
        rt::scoped!(BasicStats, diff = BasicStats::new());
        PipelineStatisticsBase::end_phase_kind(self, diff.p());
    }

    pub unsafe fn begin_phase(&self, name: Ptr<i8>) { PipelineStatisticsBase::begin_phase(self, name); }

    pub unsafe fn end_phase(&self) {
        rt::scoped!(BasicStats, diff = BasicStats::new());
        PipelineStatisticsBase::end_phase(self, diff.p());
    }
}
