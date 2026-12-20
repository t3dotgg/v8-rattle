// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler-compilation-job.h

use crate::lib::functional::{__policy_storage, function, function_82};
use crate::lib::memory::{UniquePtrJumpOptimizationInfo, UniquePtrTurbofanPipelineStatistics};
use crate::lib::optional::{OptionalMoveBaseNodeOriginTable, optional_2};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::pipeline::PipelineImpl;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::utils::allocation::Malloced;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function<*const __policy_storage, *mut CodeAssemblerState>,
    pub installer: function_82,
    pub profile_data: *const ProfileDataFromFile,
    pub initial_graph_hash: i32,
    pub zone: Zone,
    pub zone_stats: ZoneStats,
    pub code_assembler_state: CodeAssemblerState,
    pub assembler_options: AssemblerOptions,
    pub compilation_info: OptimizedCompilationInfo,
    pub node_origins: optional_2<NodeOriginTable, OptionalMoveBaseNodeOriginTable>,
    /// Conditionally allocated, depending on flags.
    pub jump_opt: UniquePtrJumpOptimizationInfo,
    pub pipeline_statistics: UniquePtrTurbofanPipelineStatistics,
    /// Used to deterministically order finalization.
    pub finalize_order: i32,
}

impl CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTurbofanPipelineStatistics::destroy_8::<Malloced>(&raw mut (*this).pipeline_statistics);
        UniquePtrJumpOptimizationInfo::destroy_2::<()>(&raw mut (*this).jump_opt);
        optional_2::<NodeOriginTable, OptionalMoveBaseNodeOriginTable>::destroy_8(&raw mut (*this).node_origins);
        OptimizedCompilationInfo::destroy(&raw mut (*this).compilation_info);
        CodeAssemblerState::destroy(&raw mut (*this).code_assembler_state);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        Zone::destroy(&raw mut (*this).zone);
        function_82::destroy(&raw mut (*this).installer);
        function::<*const __policy_storage, *mut CodeAssemblerState>::destroy(&raw mut (*this).generator);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn finalize_order(this: *const Self) -> i32 { (*this).finalize_order }

    #[inline]
    pub unsafe fn raw_assembler(this: *mut Self) -> *mut RawMachineAssembler {
        (*this).code_assembler_state.raw_assembler.get()
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).code_assembler_state.jsgraph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJobVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerCompilationJob),
    pub delete: unsafe fn(*mut CodeAssemblerCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut CodeAssemblerCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const CodeAssemblerCompilationJob) -> i32,
    pub emplace_pipeline: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub finalize_code: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> Handle<Code>,
}

pub static CODE_ASSEMBLER_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<CodeAssemblerCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeAssemblerCompilationJobVtable {
            destroy: CodeAssemblerCompilationJob::destroy,
            delete: |p0| unsafe {
                CodeAssemblerCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| unsafe { CodeAssemblerCompilationJob::prepare_job_impl(p0, p1) as u32 },
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| unsafe { CodeAssemblerCompilationJob::finalize_job_impl(p0, p1) as u32 },
            finalize_order: CodeAssemblerCompilationJob::finalize_order,
            emplace_pipeline: |p0, p1| rt::pure_virtual(),
            finalize_code: |p0, p1| rt::pure_virtual(),
        },
    },));
