// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler-compilation-job.h

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::OptionalNodeOriginTable;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::pipeline::PipelineImpl;
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_2;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function<*const __policy_storage, *mut CodeAssemblerState>,
    pub installer: function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
    pub profile_data: Ptr<ProfileDataFromFile>,
    pub initial_graph_hash: i32,
    pub zone: Zone,
    pub zone_stats: ZoneStats,
    pub code_assembler_state: CodeAssemblerState,
    pub assembler_options: AssemblerOptions,
    pub compilation_info: OptimizedCompilationInfo,
    pub node_origins: OptionalNodeOriginTable,
    /// Conditionally allocated, depending on flags.
    pub jump_opt: unique_ptr<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>,
    pub pipeline_statistics: unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>,
    /// Used to deterministically order finalization.
    pub finalize_order: i32,
}

rt::derives!(CodeAssemblerCompilationJob, base: TurbofanCompilationJob);

impl CodeAssemblerCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CodeAssemblerCompilationJobVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE));
        self.pipeline_statistics.destroy::<(), (), (), ()>();
        self.jump_opt.destroy::<(), (), (), ()>();
        self.node_origins.destroy_2();
        self.compilation_info.destroy();
        self.code_assembler_state.destroy();
        self.zone_stats.destroy();
        self.zone.destroy();
        self.installer.destroy();
        self.generator.destroy();
        TurbofanCompilationJob::destroy(self);
    }

    #[inline]
    // DCHECK_NE(kNoFinalizeOrder, finalize_order);
    pub unsafe fn finalize_order(&self) -> i32 { self.finalize_order }

    #[inline]
    pub unsafe fn raw_assembler(&self) -> Ptr<RawMachineAssembler> { self.code_assembler_state.raw_assembler.get() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.code_assembler_state.jsgraph }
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
    pub dispose_on_main_thread: unsafe fn(*mut CodeAssemblerCompilationJob),
    pub emplace_pipeline: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub finalize_code: unsafe fn(*mut CodeAssemblerCompilationJob, *mut Isolate) -> Handle_2<Code>,
}

pub static CODE_ASSEMBLER_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<CodeAssemblerCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CodeAssemblerCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
            finalize_order: |p0| unsafe { (*p0).finalize_order() },
            dispose_on_main_thread: |p0| unsafe {
                Ptr::new(p0 as *mut TurbofanCompilationJob).dispose_on_main_thread()
            },
            emplace_pipeline: |p0, p1| rt::pure_virtual(),
            finalize_code: |p0, p1| rt::pure_virtual(),
        },
    },));
