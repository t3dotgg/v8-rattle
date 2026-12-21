// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pipeline-statistics.cc, src/maglev/maglev-pipeline-statistics.h

use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::string::string;
use crate::src::compiler::pipeline_statistics::PipelineStatisticsBase;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::diagnostics::compilation_statistics::{BasicStats, CompilationStatistics};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::code_kind::CodeKind;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPipelineStatistics {
    pub base: PipelineStatisticsBase,
}

rt::derives!(MaglevPipelineStatistics, base: PipelineStatisticsBase);

pub static TRACE_CATEGORY: rt::Const<[i8; 30]> = rt::Const::new(rt::chars(b"disabled-by-default-v8.maglev"));

impl MaglevPipelineStatistics {
    pub unsafe fn construct(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        mut compilation_stats: shared_ptr<CompilationStatistics>,
        zone_stats: Ptr<ZoneStats>,
    ) {
        let _compilation_stats = rt::guard(compilation_stats.p());
        PipelineStatisticsBase::construct(
            self,
            info.zone(),
            zone_stats,
            shared_ptr::new_copy(compilation_stats),
            CodeKind::MAGLEV,
        );
        self.set_function_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                rt::scoped(info.toplevel_function().shared().debug_name_c_str()).0.get(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
