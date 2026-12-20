// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/runner.cc, experimental/redline/exec/runner.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMap_Watch};
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::{ReprlChild, ReprlChild_Options};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::usleep;
use crate::lib::__memory::unique_ptr::{unique_ptr_CoverageMap, unique_ptr_ReprlChild, unique_ptr_ScriptRunner};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"runner".as_ptr());

impl ScriptRunner {
    /// `id` must be unique per process (it names the shared memory object).
    pub unsafe fn Create(
        options: *const TargetOptions,
        id: i32,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_ScriptRunner {
        let mut runner: unique_ptr_ScriptRunner = {
            rt::temp!(t_2, TargetOptions);
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            TargetOptions::redline_ctor_TargetOptions_ref_5ac21(t_2.p(), options);
            Self::ctor(p_1, t_2.live(), id);
            unique_ptr_ScriptRunner::new_165(p_1)
        };
        let _runner = rt::guard(&raw mut runner);
        {
            rt::temp!(t_4, unique_ptr_CoverageMap);
            *t_4.p() = CoverageMap::Create(id, error);
            let a_3 = t_4.live();
            unique_ptr_CoverageMap::op_assign_unique_ptr_CoverageMap_ref(&raw mut (*runner.op_arrow()).coverage_, a_3);
        }
        if !(*runner.op_arrow()).coverage_.to_bool() {
            return unique_ptr_ScriptRunner::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut watch = CoverageMap_Watch::new();
        let _watch = rt::guard(&raw mut watch);
        vector_BigO::__Cr_op_assign_T_d372b(&raw mut watch.edges, &raw const (*options).watch_edges);
        watch.optimized = (*options).watch_optimized;
        CoverageMap::SetWatch(
            (*runner.op_arrow()).coverage_.op_arrow(),
            &mut rt::scoped(CoverageMap_Watch::new_Watch_ref(&raw mut watch)).0,
        );
        {
            rt::temp!(t_5, ReprlChild_Options);
            rt::temp!(t_7, unique_ptr_ReprlChild);
            TargetOptions::ToReprlOptions(
                t_5.p(),
                options,
                CoverageMap::shm_name((*runner.op_arrow()).coverage_.op_arrow()),
            );
            *t_7.p() = ReprlChild::Create(t_5.live(), error);
            let a_6 = t_7.live();
            unique_ptr_ReprlChild::op_assign_unique_ptr_ReprlChild_ref(&raw mut (*runner.op_arrow()).child_, a_6);
        }
        if !(*runner.op_arrow()).child_.to_bool() {
            return unique_ptr_ScriptRunner::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_ScriptRunner::new(&raw mut runner)
    }

    pub unsafe fn ctor(this: *mut Self, options: *mut TargetOptions, id: i32) {
        TargetOptions::redline_ctor_TargetOptions_ref_c0f63(&raw mut (*this).options_, options);
        (*this).id_ = id;
        (*this).coverage_ = unique_ptr_CoverageMap::new_157();
        (*this).child_ = unique_ptr_ReprlChild::new_157();
        (*this).stats_ = ScriptRunner_Stats::new();
        (*this).initialized_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ReprlChild::__Cr_dtor_f390d(&raw mut (*this).child_);
        unique_ptr_CoverageMap::__Cr_dtor_28462(&raw mut (*this).coverage_);
        TargetOptions::dtor(&raw mut (*this).options_);
    }

    /// Starts the target, verifies the REPRL handshake and that the target
    /// publishes coverage information. Must be called once before Run().
    pub unsafe fn Initialize(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        if (*this).initialized_ {
            return true;
        }
        // An empty script lets the target start up and publish its edge count.
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        if !ReprlChild::Execute(
            (*this).child_.op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            (*this).options_.timeout_us,
            execution,
            error,
        ) {
            return false;
        }
        if !Execution::succeeded(execution) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"The target cannot even run an empty script (%s, exit code %d, signal %d). stderr: %s".as_ptr(),
                    rt::va!(
                        OutcomeName((*execution).outcome),
                        (*execution).exit_code,
                        (*execution).signal,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*execution).stderr_output)
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        if !CoverageMap::FinishInitialization((*this).coverage_.op_arrow(), error) {
            return false;
        }
        (*this).initialized_ = true;
        Log(
            log_level::kVerbose,
            *kLog.p(),
            c"Runner %d ready: %u edges instrumented, target pid %d".as_ptr(),
            rt::va!(
                (*this).id_,
                CoverageMap::num_edges((*this).coverage_.op_arrow()),
                ReprlChild::pid((*this).child_.op_arrow())
            ),
        );
        true
    }

    pub unsafe fn Account(this: *mut Self, execution: *const Execution) {
        (*this).stats_.executions = (*this).stats_.executions.wrapping_add(1);
        (*this).stats_.total_exec_time_us = (*this).stats_.total_exec_time_us.wrapping_add((*execution).exec_time_us);
        match (*execution).outcome {
            outcome::kSucceeded => {
                (*this).stats_.succeeded = (*this).stats_.succeeded.wrapping_add(1);
            }
            outcome::kFailed => {
                (*this).stats_.failed = (*this).stats_.failed.wrapping_add(1);
            }
            outcome::kCrashed => {
                (*this).stats_.crashed = (*this).stats_.crashed.wrapping_add(1);
            }
            outcome::kTimedOut => {
                (*this).stats_.timed_out = (*this).stats_.timed_out.wrapping_add(1);
            }
            _ => {}
        }
    }

    pub unsafe fn ExecuteWithRetry(
        this: *mut Self,
        script: basic_string_view<i8, char_traits_i8>,
        timeout_us: usize,
        execution: *mut Execution,
        error: *mut basic_string<i8>,
    ) -> bool {
        if ReprlChild::Execute((*this).child_.op_arrow(), script, timeout_us, execution, error) {
            CoverageMap::Refresh((*this).coverage_.op_arrow());
            return true;
        }
        // Like Fuzzilli: retry once with a fresh instance after a short pause;
        // transient failures (e.g. a child that died between executions) are
        // expected now and then.
        (*this).stats_.infrastructure_failures = (*this).stats_.infrastructure_failures.wrapping_add(1);
        Log(
            log_level::kWarning,
            *kLog.p(),
            c"Script execution failed: %s. Retrying with a fresh target.".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        usleep((100i32 * 1000) as u32);
        ReprlChild::Kill((*this).child_.op_arrow());
        CoverageMap::ClearBitmap((*this).coverage_.op_arrow());
        if ReprlChild::Execute((*this).child_.op_arrow(), script, timeout_us, execution, error) {
            // A respawned child publishes its edge count again; make sure it is
            // the same binary.
            if !CoverageMap::FinishInitialization((*this).coverage_.op_arrow(), error) {
                return false;
            }
            CoverageMap::Refresh((*this).coverage_.op_arrow());
            return true;
        }
        (*this).stats_.infrastructure_failures = (*this).stats_.infrastructure_failures.wrapping_add(1);
        false
    }

    /// Runs `script` with the default timeout and evaluates coverage.
    pub unsafe fn Run(
        this: *mut Self,
        script: basic_string_view<i8, char_traits_i8>,
        result: *mut ScriptRunner_Result_,
        error: *mut basic_string<i8>,
    ) -> bool {
        Self::Run_usize(this, script, (*this).options_.timeout_us, result, error)
    }

    pub unsafe fn Run_usize(
        this: *mut Self,
        script: basic_string_view<i8, char_traits_i8>,
        timeout_us: usize,
        result: *mut ScriptRunner_Result_,
        error: *mut basic_string<i8>,
    ) -> bool {
        {
            rt::temp!(t_1, ScriptRunner_Result_);
            ScriptRunner_Result_::ctor(t_1.p());
            ScriptRunner_Result_::op_assign(result, t_1.live());
        }
        CoverageMap::ClearBitmap((*this).coverage_.op_arrow());
        if !Self::ExecuteWithRetry(this, script, timeout_us, &raw mut (*result).execution, error) {
            return false;
        }
        Self::Account(this, &raw const (*result).execution);
        (*result).edges_hit = CoverageMap::CountCurrentEdges((*this).coverage_.op_arrow());
        match (*result).execution.outcome {
            outcome::kSucceeded => {
                rt::temp!(t_2, vector_BigO);
                CoverageMap::EvaluateNewEdges(t_2.p(), (*this).coverage_.op_arrow());
                vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*result).new_edges, t_2.live());
            }
            outcome::kCrashed => {
                (*result).new_crash_edges = CoverageMap::EvaluateCrash((*this).coverage_.op_arrow());
            }
            outcome::kFailed | outcome::kTimedOut => {}
            _ => {}
        }
        true
    }

    /// Runs `script` without touching the coverage bookkeeping. The bitmap is
    /// cleared before and left as is afterwards, so callers can inspect it via
    /// coverage() (determinism checks, minimization probes).
    pub unsafe fn RunWithoutEvaluation(
        this: *mut Self,
        script: basic_string_view<i8, char_traits_i8>,
        timeout_us: usize,
        execution: *mut Execution,
        error: *mut basic_string<i8>,
    ) -> bool {
        CoverageMap::ClearBitmap((*this).coverage_.op_arrow());
        if !Self::ExecuteWithRetry(this, script, timeout_us, execution, error) {
            return false;
        }
        Self::Account(this, execution);
        true
    }
}

/// One target process plus its coverage bitmap: the unit a worker thread
/// owns. Runs scripts and reports which edges were new.
///
/// Policy (identical to Fuzzilli's): only executions that *succeed* are
/// evaluated for new coverage; crashes are checked against a separate set of
/// crash bits; failed and timed out executions never advance the coverage
/// state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptRunner {
    pub options_: TargetOptions,
    pub id_: i32,
    pub coverage_: unique_ptr_CoverageMap,
    pub child_: unique_ptr_ReprlChild,
    pub stats_: ScriptRunner_Stats,
    pub initialized_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptRunner_Result_ {
    pub execution: Execution,
    /// Edges that this execution reached for the first time (only filled for
    /// successful executions).
    pub new_edges: vector_BigO,
    /// For crashes: whether the crash reached edges no earlier crash reached.
    pub new_crash_edges: bool,
    /// Number of edges set in the bitmap by this execution, whatever the
    /// outcome (informational).
    pub edges_hit: u32,
}

impl rt::Destroy for ScriptRunner_Result_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptRunner_Result_) { ScriptRunner_Result_::dtor(this) }
}

impl ScriptRunner_Result_ {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Execution::ctor(&raw mut (*this).execution);
        (*this).new_edges = vector_BigO::new();
        (*this).new_crash_edges = false;
        (*this).edges_hit = 0;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Execution::op_assign(&raw mut (*this).execution, &raw mut (*p1).execution);
        vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*this).new_edges, &raw mut (*p1).new_edges);
        (*this).new_crash_edges = (*p1).new_crash_edges;
        (*this).edges_hit = (*p1).edges_hit;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).new_edges);
        Execution::dtor(&raw mut (*this).execution);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptRunner_Stats {
    pub executions: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub crashed: usize,
    pub timed_out: usize,
    pub total_exec_time_us: usize,
    pub infrastructure_failures: usize,
}

impl ScriptRunner_Stats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            executions: 0,
            succeeded: 0,
            failed: 0,
            crashed: 0,
            timed_out: 0,
            total_exec_time_us: 0,
            infrastructure_failures: 0,
        }
    }
}

impl ScriptRunner {
    #[inline]
    pub unsafe fn coverage(this: *mut Self) -> *mut CoverageMap { (*this).coverage_.op_deref() }

    #[inline]
    pub unsafe fn child(this: *mut Self) -> *mut ReprlChild { (*this).child_.op_deref() }

    #[inline]
    pub unsafe fn options(this: *const Self) -> *const TargetOptions { &raw const (*this).options_ }

    #[inline]
    pub unsafe fn stats(this: *const Self) -> *const ScriptRunner_Stats { &raw const (*this).stats_ }
}
