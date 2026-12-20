// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-turboshaft-compiler.cc, src/compiler/turboshaft/wasm-turboshaft-compiler.h

use crate::lib::__memory::unique_ptr::unique_ptr_AssumptionsJournal;
use crate::src::codegen::compiler::{CompilationJob_State, CompilationJob_Status, OptimizedCompilationJob};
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

// TODO(14108): Remove.

pub unsafe fn ExecuteTurboshaftWasmCompilation(
    ret: *mut WasmCompilationResult,
    env: *mut CompilationEnv,
    data: *mut WasmCompilationData,
    detected: *mut WasmDetectedFeatures,
    counter_updates: *mut DelayedCounterUpdates,
) {
    Pipeline::GenerateWasmCode(ret, env, data, detected, counter_updates);
    let _result = rt::guard(ret);
    unique_ptr_AssumptionsJournal::op_assign_unique_ptr_AssumptionsJournal_ref(
        &raw mut (*ret).assumptions,
        &raw mut (*data).assumptions,
    );
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompilationJob {
    pub base: OptimizedCompilationJob,
    pub compilation_info_: *mut OptimizedCompilationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompilationJob_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompilationJob),
    pub delete: unsafe fn(*mut TurboshaftCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut TurboshaftCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut TurboshaftCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut TurboshaftCompilationJob, *mut Isolate) -> CompilationJob_Status,
}

pub static TurboshaftCompilationJob_VTABLE: rt::Const<(rt::VTable<TurboshaftCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftCompilationJob_vtable {
            destroy: TurboshaftCompilationJob::dtor,
            delete: |p0| unsafe {
                TurboshaftCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: |p0, p1| rt::pure_virtual(),
            ExecuteJobImpl: |p0, p1, p2| rt::pure_virtual(),
            FinalizeJobImpl: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TurboshaftCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OptimizedCompilationJob::dtor(this as *mut OptimizedCompilationJob); }

    #[inline]
    pub unsafe fn new(compilation_info: *mut OptimizedCompilationInfo, initial_state: CompilationJob_State) -> Self {
        let mut this = Self {
            base: OptimizedCompilationJob::new(c"Turboshaft".as_ptr(), initial_state),
            compilation_info_: compilation_info,
        };
        this.base.base.vptr = &raw const TurboshaftCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).compilation_info_ }
}
