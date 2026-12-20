// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler-compilation-job.h

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_101aa, __policy_storage};
use crate::lib::__memory::unique_ptr::{unique_ptr_JumpOptimizationInfo, unique_ptr_TurbofanPipelineStatistics};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_NodeOriginTable_0};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::{CompilationJob_Status, TurbofanCompilationJob};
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
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator_: __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    pub installer_: __Cr_function_fn_101aa,
    pub profile_data_: *const ProfileDataFromFile,
    pub initial_graph_hash_: i32,
    pub zone_: Zone,
    pub zone_stats_: ZoneStats,
    pub code_assembler_state_: CodeAssemblerState,
    pub assembler_options_: AssemblerOptions,
    pub compilation_info_: OptimizedCompilationInfo,
    pub node_origins_: __Cr_optional_695cf<NodeOriginTable, __optional_move_base_NodeOriginTable_0>,
    /// Conditionally allocated, depending on flags.
    pub jump_opt_: unique_ptr_JumpOptimizationInfo,
    pub pipeline_statistics_: unique_ptr_TurbofanPipelineStatistics,
    /// Used to deterministically order finalization.
    pub finalize_order_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerCompilationJob),
    pub delete: unsafe fn(*mut CodeAssemblerCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut CodeAssemblerCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const CodeAssemblerCompilationJob) -> i32,
    pub EmplacePipeline: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub FinalizeCode: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> Handle<Code>,
}

pub static CodeAssemblerCompilationJob_VTABLE: rt::Const<(rt::VTable<CodeAssemblerCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeAssemblerCompilationJob_vtable {
            destroy: CodeAssemblerCompilationJob::dtor,
            delete: |p0| unsafe {
                CodeAssemblerCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: CodeAssemblerCompilationJob::PrepareJobImpl,
            ExecuteJobImpl: |p0, p1, p2| rt::pure_virtual(),
            FinalizeJobImpl: CodeAssemblerCompilationJob::FinalizeJobImpl,
            FinalizeOrder: CodeAssemblerCompilationJob::FinalizeOrder,
            EmplacePipeline: |p0, p1| rt::pure_virtual(),
            FinalizeCode: |p0, p1| rt::pure_virtual(),
        },
    },));

impl CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const CodeAssemblerCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_TurbofanPipelineStatistics::__Cr_dtor_cffd1(&raw mut (*this).pipeline_statistics_);
        unique_ptr_JumpOptimizationInfo::__Cr_dtor_1222d(&raw mut (*this).jump_opt_);
        __Cr_optional_695cf::<NodeOriginTable, __optional_move_base_NodeOriginTable_0>::__Cr_dtor_c5995(
            &raw mut (*this).node_origins_,
        );
        OptimizedCompilationInfo::dtor(&raw mut (*this).compilation_info_);
        CodeAssemblerState::dtor(&raw mut (*this).code_assembler_state_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        Zone::dtor(&raw mut (*this).zone_);
        __Cr_function_fn_101aa::__Cr_dtor_49a6a(&raw mut (*this).installer_);
        __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_dtor_52931(
            &raw mut (*this).generator_,
        );
        TurbofanCompilationJob::dtor(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn FinalizeOrder(this: *const Self) -> i32 { (*this).finalize_order_ }

    #[inline]
    pub unsafe fn raw_assembler(this: *mut Self) -> *mut RawMachineAssembler {
        (*this).code_assembler_state_.raw_assembler_.get()
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).code_assembler_state_.jsgraph_ }
}
