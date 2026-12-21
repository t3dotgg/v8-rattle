// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-turboshaft-compiler.cc, src/compiler/turboshaft/wasm-turboshaft-compiler.h

use std::ptr;
use crate::src::codegen::compiler::{CompilationJobState, OptimizedCompilationJob};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::wasm_compiler::WasmCompilationData;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::logging::counters::DelayedCounterUpdates;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompilationJob {
    pub base: OptimizedCompilationJob,
    pub compilation_info: Ptr<OptimizedCompilationInfo>,
}

rt::derives!(TurboshaftCompilationJob, base: OptimizedCompilationJob);

impl TurboshaftCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TurboshaftCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OptimizedCompilationJob::destroy(self); }

    #[inline]
    pub unsafe fn new(compilation_info: Ptr<OptimizedCompilationInfo>, initial_state: CompilationJobState) -> Self {
        let mut this = Self { base: OptimizedCompilationJob::new(c"Turboshaft".p(), initial_state), compilation_info };
        this.vptr = Ptr::new(rt::table!(TURBOSHAFT_COMPILATION_JOB_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<OptimizedCompilationInfo> { self.compilation_info }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompilationJobVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompilationJob),
    pub delete: unsafe fn(*mut TurboshaftCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut TurboshaftCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut TurboshaftCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut TurboshaftCompilationJob, *mut Isolate) -> u32,
}

pub static TURBOSHAFT_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<TurboshaftCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| rt::pure_virtual(),
            execute_job_impl: |p0, p1, p2| rt::pure_virtual(),
            finalize_job_impl: |p0, p1| rt::pure_virtual(),
        },
    },));

// TODO(14108): Remove.

pub unsafe fn execute_turboshaft_wasm_compilation(
    ret: Ptr<WasmCompilationResult>,
    env: Ptr<CompilationEnv>,
    data: Ptr<WasmCompilationData>,
    detected: Ptr<WasmDetectedFeatures>,
    counter_updates: Ptr<DelayedCounterUpdates>,
) {
    Pipeline::generate_wasm_code(ret, env, data, detected, counter_updates);
    let _result = rt::guard(ret);
    // DCHECK(result.succeeded());
    // DCHECK_EQ(wasm::ExecutionTier::Turbofan, result.result_tier);
    // DCHECK_NULL(result.assumptions);
    ret.assumptions.assign_move::<(), (), ()>(data.assumptions.p());
    // DCHECK_IMPLIES(result.assumptions, !result.assumptions->empty());
    core::mem::forget(_result);
}
