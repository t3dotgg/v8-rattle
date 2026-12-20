// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/operations.h

use crate::experimental::redline::commands::minimize_command::{RunClosure, RunClosure_2, RunClosure_3, RunClosure_4};
use crate::experimental::redline::commands::selftest_command::{RunCoverageCounterChecksClosure, RunSelftestClosure};
use crate::experimental::redline::commands::selftest_selection::{
    CheckAdaptiveWindowClosure, CheckAdaptiveWindowClosure_2, CheckAdaptiveWindowClosure_3, FakeComponent,
};
use crate::experimental::redline::commands::shell_command::{
    ShellReduceClosure, ShellReduceClosure_2, ShellReduceClosure_3, ShellReduceClosure_4,
};
use crate::experimental::redline::copies::lib::type_traits;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::PickRelatedClosure;
use crate::experimental::redline::corpus::corpus::{CorpusPickClosure, PickPartnerClosure, RarityStateEntry};
use crate::experimental::redline::engine::fuzzer::{
    FuzzOneClosure, WorkerCommitClosure, WorkerProcessCrashClosure, WorkerProcessCrashClosure_2, WorkerStartClosure,
};
use crate::experimental::redline::fast::ast::{Expression, Node};
use crate::experimental::redline::fast::scope::{DumpClosure, Scope};
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{
    GenJitOptimizeClosure, GenLazyDeoptClosure, GeneratorSetCreateDefaultClosure, GeneratorSetPickClosure,
};
use crate::experimental::redline::mutators::explore::FindProbeClosure;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::{
    CallMutatorMutateClosure, InputMutatorMutateClosure, MutateAccessorClosure, MutatorSetPickClosure,
    OperationMutatorMutateClosure, PickGeneratorClosure, RemoveElementClosure, SpliceMutatorMutateClosure,
};
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure;
use crate::lib::functional;
use crate::lib::functional::{
    EqualToStringView, __is_null, __policy, __policy_func, __policy_func_119, __policy_func_121, __policy_func_13,
    __policy_func_3, __policy_func_4, __policy_func_5, __policy_func_6, __policy_func_7, __policy_storage,
    __throw_bad_function_call_2, function_2, function_3, less,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::type_traits::{
    __invoke_r, __invoke_r_3, __invoke_r_vector, __invoke_r_void, __invoke_r_void_ref_2, integral_constant,
};
use crate::lib::typeinfo::type_info;
use crate::lib::vector::{VectorExpressionPtrAllocator, VectorStatementPtrAllocator, VectorStringAllocator};

pub static CREATE_POLICY_RUN_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure_2),
    __destroy: Some(__policy::__large_destroy_c_run_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_RUN_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure),
    __destroy: Some(__policy::__large_destroy_c_run_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COMMIT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_commit_closure),
    __destroy: Some(__policy::__large_destroy_c_commit_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_GEN_JIT_OPTIMIZE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_gen_jit_optimize_closure),
    __destroy: Some(__policy::__large_destroy_c_gen_jit_optimize_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_MUTATE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_mutate_closure),
    __destroy: Some(__policy::__large_destroy_c_mutate_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_PROCESS_CRASH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_process_crash_closure),
    __destroy: Some(__policy::__large_destroy_c_process_crash_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_2),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_3),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_4),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_FUZZ_ONE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fuzz_one_closure),
    __destroy: Some(__policy::__large_destroy_c_fuzz_one_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_RUN_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure_3),
    __destroy: Some(__policy::__large_destroy_c_run_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_run_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RunClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_run_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<RunClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_run_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RunClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ShellReduceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<ShellReduceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ShellReduceClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Generator>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<FakeComponent>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Mutator>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Program, *const Program>>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_commit_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<WorkerCommitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_process_crash_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<WorkerProcessCrashClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_fuzz_one_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FuzzOneClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_gen_jit_optimize_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<GenJitOptimizeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_mutate_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<InputMutatorMutateClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RunClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<RunClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<RunClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ShellReduceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ShellReduceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<ShellReduceClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Mutator>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<FakeComponent>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Generator>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Program, *const Program>>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_commit_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<WorkerCommitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_process_crash_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<WorkerProcessCrashClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_fuzz_one_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FuzzOneClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_gen_jit_optimize_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenJitOptimizeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_mutate_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<InputMutatorMutateClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage) -> bool { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_process_crash_closure(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut WorkerProcessCrashClosure_2;
        __invoke_r::<*mut WorkerProcessCrashClosure_2, bool, WorkerProcessCrashClosure_2>(func)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_crash_closure(this: *mut Self, __f: *mut WorkerProcessCrashClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WorkerProcessCrashClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_process_crash_closure);
        (*this).__policy = __policy::__create::<WorkerProcessCrashClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WorkerProcessCrashClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WorkerProcessCrashClosure_2>()) as *mut WorkerProcessCrashClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_7 {
    #[inline]
    pub unsafe fn __empty_func_string(p1: *const __policy_storage, p2: *const basic_string<i8>) -> bool {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_run_closure(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = *(*__buf).__large() as *mut RunClosure_2;
        __invoke_r_3::<*mut RunClosure_2, *const basic_string<i8>, bool, RunClosure_2, *const basic_string<i8>, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_closure_2(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunClosure_4;
        __invoke_r_3::<*mut RunClosure_4, *const basic_string<i8>, bool, RunClosure_4, *const basic_string<i8>, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_closure_3(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = *(*__buf).__large() as *mut RunClosure;
        __invoke_r_3::<*mut RunClosure, *const basic_string<i8>, bool, RunClosure, *const basic_string<i8>, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_closure_4(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = *(*__buf).__large() as *mut RunClosure_3;
        __invoke_r_3::<*mut RunClosure_3, *const basic_string<i8>, bool, RunClosure_3, *const basic_string<i8>, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_run_coverage_counter_checks_closure(
        __buf: *const __policy_storage,
        __args: *const basic_string<i8>,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunCoverageCounterChecksClosure;
        __invoke_r_3::<
            *mut RunCoverageCounterChecksClosure,
            *const basic_string<i8>,
            bool,
            RunCoverageCounterChecksClosure,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_closure(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = *(*__buf).__large() as *mut ShellReduceClosure;
        __invoke_r_3::<
            *mut ShellReduceClosure,
            *const basic_string<i8>,
            bool,
            ShellReduceClosure,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_closure_2(
        __buf: *const __policy_storage,
        __args: *const basic_string<i8>,
    ) -> bool {
        let func = *(*__buf).__large() as *mut ShellReduceClosure_2;
        __invoke_r_3::<
            *mut ShellReduceClosure_2,
            *const basic_string<i8>,
            bool,
            ShellReduceClosure_2,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_closure_3(
        __buf: *const __policy_storage,
        __args: *const basic_string<i8>,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ShellReduceClosure_4;
        __invoke_r_3::<
            *mut ShellReduceClosure_4,
            *const basic_string<i8>,
            bool,
            ShellReduceClosure_4,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_closure_4(
        __buf: *const __policy_storage,
        __args: *const basic_string<i8>,
    ) -> bool {
        let func = *(*__buf).__large() as *mut ShellReduceClosure_3;
        __invoke_r_3::<
            *mut ShellReduceClosure_3,
            *const basic_string<i8>,
            bool,
            ShellReduceClosure_3,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_commit_closure(__buf: *const __policy_storage, __args: *const basic_string<i8>) -> bool {
        let func = *(*__buf).__large() as *mut WorkerCommitClosure;
        __invoke_r_3::<
            *mut WorkerCommitClosure,
            *const basic_string<i8>,
            bool,
            WorkerCommitClosure,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_process_crash_closure(
        __buf: *const __policy_storage,
        __args: *const basic_string<i8>,
    ) -> bool {
        let func = *(*__buf).__large() as *mut WorkerProcessCrashClosure;
        __invoke_r_3::<
            *mut WorkerProcessCrashClosure,
            *const basic_string<i8>,
            bool,
            WorkerProcessCrashClosure,
            *const basic_string<i8>,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_string),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure(this: *mut Self, __f: *mut RunClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_closure);
        (*this).__policy = __policy::__create::<RunClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunClosure_2, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_2>()) as *mut RunClosure_2, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_2(this: *mut Self, __f: *mut RunClosure_4) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_closure_2);
        (*this).__policy = __policy::__create::<RunClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunClosure_4, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_4>()) as *mut RunClosure_4, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_3(this: *mut Self, __f: *mut RunClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_closure_3);
        (*this).__policy = __policy::__create::<RunClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            RunClosure::construct_move(&raw mut (*this).__buf.__small as *mut RunClosure, __f);
        } else {
            let p = rt::operator_new(size_of::<RunClosure>()) as *mut RunClosure;
            RunClosure::construct_move(p, __f);
            *(*this).__buf.__large() = p as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_4(this: *mut Self, __f: *mut RunClosure_3) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_closure_4);
        (*this).__policy = __policy::__create::<RunClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunClosure_3, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_3>()) as *mut RunClosure_3, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_coverage_counter_checks_closure(
        this: *mut Self,
        __f: *mut RunCoverageCounterChecksClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunCoverageCounterChecksClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_coverage_counter_checks_closure);
        (*this).__policy = __policy::__create::<RunCoverageCounterChecksClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunCoverageCounterChecksClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunCoverageCounterChecksClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure(this: *mut Self, __f: *mut ShellReduceClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellReduceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_closure);
        (*this).__policy = __policy::__create::<ShellReduceClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            ShellReduceClosure::construct_move(&raw mut (*this).__buf.__small as *mut ShellReduceClosure, __f);
        } else {
            let p = rt::operator_new(size_of::<ShellReduceClosure>()) as *mut ShellReduceClosure;
            ShellReduceClosure::construct_move(p, __f);
            *(*this).__buf.__large() = p as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_2(this: *mut Self, __f: *mut ShellReduceClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellReduceClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_closure_2);
        (*this).__policy = __policy::__create::<ShellReduceClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            ShellReduceClosure_2::construct_move(&raw mut (*this).__buf.__small as *mut ShellReduceClosure_2, __f);
        } else {
            let p = rt::operator_new(size_of::<ShellReduceClosure_2>()) as *mut ShellReduceClosure_2;
            ShellReduceClosure_2::construct_move(p, __f);
            *(*this).__buf.__large() = p as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_3(this: *mut Self, __f: *mut ShellReduceClosure_4) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellReduceClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_closure_3);
        (*this).__policy = __policy::__create::<ShellReduceClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ShellReduceClosure_4, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ShellReduceClosure_4>()) as *mut ShellReduceClosure_4, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_4(this: *mut Self, __f: *mut ShellReduceClosure_3) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellReduceClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_closure_4);
        (*this).__policy = __policy::__create::<ShellReduceClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ShellReduceClosure_3, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ShellReduceClosure_3>()) as *mut ShellReduceClosure_3, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_commit_closure(this: *mut Self, __f: *mut WorkerCommitClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WorkerCommitClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_commit_closure);
        (*this).__policy = __policy::__create::<WorkerCommitClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WorkerCommitClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<WorkerCommitClosure>()) as *mut WorkerCommitClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_crash_closure(this: *mut Self, __f: *mut WorkerProcessCrashClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WorkerProcessCrashClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_process_crash_closure);
        (*this).__policy = __policy::__create::<WorkerProcessCrashClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WorkerProcessCrashClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WorkerProcessCrashClosure>()) as *mut WorkerProcessCrashClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_3 {
    #[inline]
    pub unsafe fn __call_func_check_adaptive_window_closure_fake_component(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindowClosure_2;
        __invoke_r_3::<
            *mut CheckAdaptiveWindowClosure_2,
            *const FakeComponent,
            bool,
            CheckAdaptiveWindowClosure_2,
            *const FakeComponent,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_check_adaptive_window_closure_fake_component_2(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindowClosure_3;
        __invoke_r_3::<
            *mut CheckAdaptiveWindowClosure_3,
            *const FakeComponent,
            bool,
            CheckAdaptiveWindowClosure_3,
            *const FakeComponent,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_pick_related_closure(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = *(*__buf).__large() as *mut PickRelatedClosure<FakeComponent>;
        __invoke_r_3::<
            *mut PickRelatedClosure<FakeComponent>,
            *const FakeComponent,
            bool,
            PickRelatedClosure<FakeComponent>,
            *const FakeComponent,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_check_adaptive_window_closure(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindowClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CheckAdaptiveWindowClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_check_adaptive_window_closure_fake_component);
        (*this).__policy = __policy::__create::<CheckAdaptiveWindowClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CheckAdaptiveWindowClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CheckAdaptiveWindowClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_check_adaptive_window_closure_2(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindowClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CheckAdaptiveWindowClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_check_adaptive_window_closure_fake_component_2);
        (*this).__policy = __policy::__create::<CheckAdaptiveWindowClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CheckAdaptiveWindowClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CheckAdaptiveWindowClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure(this: *mut Self, __f: *mut PickRelatedClosure<FakeComponent>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickRelatedClosure<FakeComponent>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_related_closure);
        (*this).__policy = __policy::__create::<PickRelatedClosure<FakeComponent>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PickRelatedClosure<FakeComponent>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<FakeComponent>>())
                    as *mut PickRelatedClosure<FakeComponent>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_4 {
    #[inline]
    pub unsafe fn __call_func_pick_related_closure(__buf: *const __policy_storage, __args: *const Generator) -> bool {
        let func = *(*__buf).__large() as *mut PickRelatedClosure<Generator>;
        __invoke_r_3::<
            *mut PickRelatedClosure<Generator>,
            *const Generator,
            bool,
            PickRelatedClosure<Generator>,
            *const Generator,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_pick_closure(__buf: *const __policy_storage, __args: *const Generator) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GeneratorSetPickClosure;
        __invoke_r_3::<
            *mut GeneratorSetPickClosure,
            *const Generator,
            bool,
            GeneratorSetPickClosure,
            *const Generator,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_pick_generator_closure(__buf: *const __policy_storage, __args: *const Generator) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PickGeneratorClosure;
        __invoke_r_3::<*mut PickGeneratorClosure, *const Generator, bool, PickGeneratorClosure, *const Generator, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure(this: *mut Self, __f: *mut PickRelatedClosure<Generator>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickRelatedClosure<Generator>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_related_closure);
        (*this).__policy = __policy::__create::<PickRelatedClosure<Generator>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PickRelatedClosure<Generator>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Generator>>()) as *mut PickRelatedClosure<Generator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_closure(this: *mut Self, __f: *mut GeneratorSetPickClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GeneratorSetPickClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_closure);
        (*this).__policy = __policy::__create::<GeneratorSetPickClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GeneratorSetPickClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GeneratorSetPickClosure>()) as *mut GeneratorSetPickClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_generator_closure(this: *mut Self, __f: *mut PickGeneratorClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickGeneratorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_generator_closure);
        (*this).__policy = __policy::__create::<PickGeneratorClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PickGeneratorClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<PickGeneratorClosure>()) as *mut PickGeneratorClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_5 {
    #[inline]
    pub unsafe fn __call_func_pick_related_closure(__buf: *const __policy_storage, __args: *const Mutator) -> bool {
        let func = *(*__buf).__large() as *mut PickRelatedClosure<Mutator>;
        __invoke_r_3::<
            *mut PickRelatedClosure<Mutator>,
            *const Mutator,
            bool,
            PickRelatedClosure<Mutator>,
            *const Mutator,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_pick_closure(__buf: *const __policy_storage, __args: *const Mutator) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MutatorSetPickClosure;
        __invoke_r_3::<*mut MutatorSetPickClosure, *const Mutator, bool, MutatorSetPickClosure, *const Mutator, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure(this: *mut Self, __f: *mut PickRelatedClosure<Mutator>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickRelatedClosure<Mutator>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_related_closure);
        (*this).__policy = __policy::__create::<PickRelatedClosure<Mutator>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PickRelatedClosure<Mutator>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Mutator>>()) as *mut PickRelatedClosure<Mutator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_closure(this: *mut Self, __f: *mut MutatorSetPickClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MutatorSetPickClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_closure);
        (*this).__policy = __policy::__create::<MutatorSetPickClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MutatorSetPickClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<MutatorSetPickClosure>()) as *mut MutatorSetPickClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_6 {
    #[inline]
    pub unsafe fn __call_func_pick_related_closure(__buf: *const __policy_storage, __args: *const Program) -> bool {
        let func = *(*__buf).__large() as *mut PickRelatedClosure<Program, *const Program>;
        __invoke_r_3::<
            *mut PickRelatedClosure<Program, *const Program>,
            *const Program,
            bool,
            PickRelatedClosure<Program, *const Program>,
            *const Program,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_pick_closure(__buf: *const __policy_storage, __args: *const Program) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CorpusPickClosure;
        __invoke_r_3::<*mut CorpusPickClosure, *const Program, bool, CorpusPickClosure, *const Program, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_pick_partner_closure(__buf: *const __policy_storage, __args: *const Program) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PickPartnerClosure;
        __invoke_r_3::<*mut PickPartnerClosure, *const Program, bool, PickPartnerClosure, *const Program, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure(
        this: *mut Self,
        __f: *mut PickRelatedClosure<Program, *const Program>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickRelatedClosure<Program, *const Program>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_related_closure);
        (*this).__policy = __policy::__create::<PickRelatedClosure<Program, *const Program>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PickRelatedClosure<Program, *const Program>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Program, *const Program>>())
                    as *mut PickRelatedClosure<Program, *const Program>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_closure(this: *mut Self, __f: *mut CorpusPickClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CorpusPickClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_closure);
        (*this).__policy = __policy::__create::<CorpusPickClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CorpusPickClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CorpusPickClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_partner_closure(this: *mut Self, __f: *mut PickPartnerClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const PickPartnerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_pick_partner_closure);
        (*this).__policy = __policy::__create::<PickPartnerClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PickPartnerClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PickPartnerClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_13 {
    #[inline]
    pub unsafe fn __call_func_find_probe_closure(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FindProbeClosure;
        __invoke_r_3::<*mut FindProbeClosure, *mut Node, bool, FindProbeClosure, *mut Node, (), 0>(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_mutate_accessor_closure(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MutateAccessorClosure;
        __invoke_r_3::<*mut MutateAccessorClosure, *mut Node, bool, MutateAccessorClosure, *mut Node, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_mutate_closure(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallMutatorMutateClosure;
        __invoke_r_3::<*mut CallMutatorMutateClosure, *mut Node, bool, CallMutatorMutateClosure, *mut Node, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_mutate_closure_2(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SpliceMutatorMutateClosure;
        __invoke_r_3::<*mut SpliceMutatorMutateClosure, *mut Node, bool, SpliceMutatorMutateClosure, *mut Node, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_mutate_closure_3(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut OperationMutatorMutateClosure;
        __invoke_r_3::<
            *mut OperationMutatorMutateClosure,
            *mut Node,
            bool,
            OperationMutatorMutateClosure,
            *mut Node,
            (),
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_mutate_closure_4(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = *(*__buf).__large() as *mut InputMutatorMutateClosure;
        __invoke_r_3::<*mut InputMutatorMutateClosure, *mut Node, bool, InputMutatorMutateClosure, *mut Node, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn __call_func_remove_element_closure(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RemoveElementClosure;
        __invoke_r_3::<*mut RemoveElementClosure, *mut Node, bool, RemoveElementClosure, *mut Node, (), 0>(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_mutate_closure_5(__buf: *const __policy_storage, __args: *mut Node) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ProbingMutatorMutateClosure;
        __invoke_r_3::<*mut ProbingMutatorMutateClosure, *mut Node, bool, ProbingMutatorMutateClosure, *mut Node, (), 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn construct_from_find_probe_closure(this: *mut Self, __f: *mut FindProbeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const FindProbeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_find_probe_closure);
        (*this).__policy = __policy::__create::<FindProbeClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FindProbeClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<FindProbeClosure>()) as *mut FindProbeClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_accessor_closure(this: *mut Self, __f: *mut MutateAccessorClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const MutateAccessorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_accessor_closure);
        (*this).__policy = __policy::__create::<MutateAccessorClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MutateAccessorClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<MutateAccessorClosure>()) as *mut MutateAccessorClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_closure(this: *mut Self, __f: *mut CallMutatorMutateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallMutatorMutateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_closure);
        (*this).__policy = __policy::__create::<CallMutatorMutateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CallMutatorMutateClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CallMutatorMutateClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_closure_2(this: *mut Self, __f: *mut SpliceMutatorMutateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SpliceMutatorMutateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_closure_2);
        (*this).__policy = __policy::__create::<SpliceMutatorMutateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SpliceMutatorMutateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SpliceMutatorMutateClosure>()) as *mut SpliceMutatorMutateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_closure_3(this: *mut Self, __f: *mut OperationMutatorMutateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const OperationMutatorMutateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_closure_3);
        (*this).__policy = __policy::__create::<OperationMutatorMutateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OperationMutatorMutateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<OperationMutatorMutateClosure>()) as *mut OperationMutatorMutateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_closure_4(this: *mut Self, __f: *mut InputMutatorMutateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InputMutatorMutateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_closure_4);
        (*this).__policy = __policy::__create::<InputMutatorMutateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InputMutatorMutateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InputMutatorMutateClosure>()) as *mut InputMutatorMutateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_remove_element_closure(this: *mut Self, __f: *mut RemoveElementClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RemoveElementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_remove_element_closure);
        (*this).__policy = __policy::__create::<RemoveElementClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RemoveElementClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RemoveElementClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_mutate_closure_5(this: *mut Self, __f: *mut ProbingMutatorMutateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ProbingMutatorMutateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_mutate_closure_5);
        (*this).__policy = __policy::__create::<ProbingMutatorMutateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ProbingMutatorMutateClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ProbingMutatorMutateClosure>()) as *mut ProbingMutatorMutateClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut VectorExpressionPtrAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_gen_jit_optimize_closure(
        ret: *mut VectorExpressionPtrAllocator,
        __buf: *const __policy_storage,
    ) {
        let func = *(*__buf).__large() as *mut GenJitOptimizeClosure;
        __invoke_r_vector::<*mut Expression, GenJitOptimizeClosure>(ret, func);
    }

    #[inline]
    pub unsafe fn __call_func_gen_lazy_deopt_closure(
        ret: *mut VectorExpressionPtrAllocator,
        __buf: *const __policy_storage,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenLazyDeoptClosure;
        __invoke_r_vector::<*mut Expression, GenLazyDeoptClosure>(ret, func);
    }

    #[inline]
    pub unsafe fn construct_from_gen_jit_optimize_closure(this: *mut Self, __f: *mut GenJitOptimizeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GenJitOptimizeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_gen_jit_optimize_closure);
        (*this).__policy = __policy::__create::<GenJitOptimizeClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenJitOptimizeClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<GenJitOptimizeClosure>()) as *mut GenJitOptimizeClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_gen_lazy_deopt_closure(this: *mut Self, __f: *mut GenLazyDeoptClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GenLazyDeoptClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_gen_lazy_deopt_closure);
        (*this).__policy = __policy::__create::<GenLazyDeoptClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GenLazyDeoptClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<GenLazyDeoptClosure>()) as *mut GenLazyDeoptClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut VectorStringAllocator, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_run_selftest_closure(ret: *mut VectorStringAllocator, __buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunSelftestClosure;
        __invoke_r_vector::<basic_string<i8>, RunSelftestClosure>(ret, func);
    }

    #[inline]
    pub unsafe fn __call_func_start_closure(ret: *mut VectorStringAllocator, __buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut WorkerStartClosure;
        __invoke_r_vector::<basic_string<i8>, WorkerStartClosure>(ret, func);
    }

    #[inline]
    pub unsafe fn construct_from_run_selftest_closure(this: *mut Self, __f: *mut RunSelftestClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const RunSelftestClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_run_selftest_closure);
        (*this).__policy = __policy::__create::<RunSelftestClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RunSelftestClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RunSelftestClosure>()) as *mut RunSelftestClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_start_closure(this: *mut Self, __f: *mut WorkerStartClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WorkerStartClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_start_closure);
        (*this).__policy = __policy::__create::<WorkerStartClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WorkerStartClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<WorkerStartClosure>()) as *mut WorkerStartClosure, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __call_func_check_adaptive_window_closure(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindowClosure;
        __invoke_r::<*mut CheckAdaptiveWindowClosure, usize, CheckAdaptiveWindowClosure>(func)
    }

    #[inline]
    pub unsafe fn construct_from_check_adaptive_window_closure(this: *mut Self, __f: *mut CheckAdaptiveWindowClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CheckAdaptiveWindowClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_check_adaptive_window_closure);
        (*this).__policy = __policy::__create::<CheckAdaptiveWindowClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CheckAdaptiveWindowClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CheckAdaptiveWindowClosure>()) as *mut CheckAdaptiveWindowClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf = (*__f).__buf;
        (*this).__func = (*__f).__func;
        (*this).__policy = (*__f).__policy;
        (*__f).__policy = __policy::__create_empty_2();
        (*__f).__func = None;
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_fuzz_one_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut FuzzOneClosure;
        __invoke_r_void::<*mut FuzzOneClosure, FuzzOneClosure>(func);
    }

    #[inline]
    pub unsafe fn construct_from_fuzz_one_closure(this: *mut Self, __f: *mut FuzzOneClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const FuzzOneClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fuzz_one_closure);
        (*this).__policy = __policy::__create::<FuzzOneClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FuzzOneClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<FuzzOneClosure>()) as *mut FuzzOneClosure, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __policy_func_119 {
    #[inline]
    pub unsafe fn __call_func_create_default_closure(
        __buf: *const __policy_storage,
        __args: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GeneratorSetCreateDefaultClosure;
        type_traits::__invoke_r(func, __args, __args_3, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_from_create_default_closure(this: *mut Self, __f: *mut GeneratorSetCreateDefaultClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const GeneratorSetCreateDefaultClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_default_closure);
        (*this).__policy = __policy::__create::<GeneratorSetCreateDefaultClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GeneratorSetCreateDefaultClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GeneratorSetCreateDefaultClosure>())
                    as *mut GeneratorSetCreateDefaultClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_str(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl __policy_func_121 {
    #[inline]
    pub unsafe fn __call_func_dump_closure(__buf: *const __policy_storage, __args: *const Scope, __args_3: i32) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DumpClosure;
        __invoke_r_void_ref_2::<DumpClosure, *const Scope, i32>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn construct_from_dump_closure(this: *mut Self, __f: *mut DumpClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DumpClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_dump_closure);
        (*this).__policy = __policy::__create::<DumpClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut DumpClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<DumpClosure>()) as *mut DumpClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function {
    pub __f: __policy_func_119,
}

impl function_3<*const basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_from_run_closure(this: *mut Self, __f: *mut RunClosure) {
        __policy_func_7::construct_from_run_closure_3(&raw mut (*this).__f, __f);
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure(this: *mut Self, __f: *mut ShellReduceClosure) {
        __policy_func_7::construct_from_reduce_closure(&raw mut (*this).__f, __f);
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_2(this: *mut Self, __f: *mut ShellReduceClosure_2) {
        __policy_func_7::construct_from_reduce_closure_2(&raw mut (*this).__f, __f);
    }
}

impl function {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __f: GeneratorSetCreateDefaultClosure) {
        __policy_func_119::construct_from_create_default_closure(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __policy_func_119::destroy(&raw mut (*this).__f); }

    /// function invocation:
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        __policy_func_119::call_str(&raw const (*this).__f, __args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl functional::function<*mut VectorStringAllocator> {
    #[inline]
    pub unsafe fn assign_move_fn(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*mut VectorStringAllocator, *const __policy_storage)>::assign_move(
            &raw mut (*this).__f,
            &raw mut (*__f).__f,
        );
        this
    }
}

impl function_2<usize> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::assign_move_fn(
            &raw mut (*this).__f,
            &raw mut (*__f).__f,
        );
        this
    }
}

impl rt::Destroy for functional::function<*mut VectorExpressionPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*mut VectorExpressionPtrAllocator>) {
        <functional::function<*mut VectorExpressionPtrAllocator>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*mut VectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*mut VectorStringAllocator>) {
        <functional::function<*mut VectorStringAllocator>>::destroy(this)
    }
}

impl rt::Destroy for function {
    #[inline(always)]
    unsafe fn destroy(this: *mut function) { function::destroy(this) }
}

impl EqualToStringView {
    #[inline]
    pub unsafe fn call_string_view(
        self,
        __x: basic_string_view<i8, CharTraitsI8>,
        __y: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        eq(__x, __y)
    }
}

impl less<RarityStateEntry> {
    #[inline]
    pub unsafe fn call_rarity_state_entry(self, __x: RarityStateEntry, __y: RarityStateEntry) -> bool { __x.lt(__y) }
}
