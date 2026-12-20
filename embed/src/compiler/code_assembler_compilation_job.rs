// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler-compilation-job.h
// What libv8.so has in another form than src/compiler/code_assembler_compilation_job.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, function_30};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
    pub installer: function_30,
    pub profile_data: *const ProfileDataFromFile,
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

impl CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE);
        unique_ptr::destroy_6::<Malloced>(&raw mut (*this).pipeline_statistics);
        unique_ptr::<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>::destroy_2::<()>(
            &raw mut (*this).jump_opt,
        );
        OptionalNodeOriginTable::destroy_2(&raw mut (*this).node_origins);
        OptimizedCompilationInfo::destroy(&raw mut (*this).compilation_info);
        CodeAssemblerState::destroy(&raw mut (*this).code_assembler_state);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        Zone::destroy(&raw mut (*this).zone);
        function_30::destroy(&raw mut (*this).installer);
        function::destroy(&raw mut (*this).generator);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }
}
