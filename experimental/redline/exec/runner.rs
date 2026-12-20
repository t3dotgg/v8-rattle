// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/runner.cc, experimental/redline/exec/runner.h

use crate::experimental::redline::base::log::{LogLevel, log, redline_warn, string_printf};
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMapWatch};
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::reprl::{ReprlChild, ReprlChildOptions};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::usleep;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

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
    pub options: TargetOptions,
    pub id: i32,
    pub coverage: unique_ptr<CoverageMap, default_delete<CoverageMap>>,
    pub child: unique_ptr<ReprlChild, default_delete<ReprlChild>>,
    pub stats: ScriptRunnerStats,
    pub initialized: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptRunnerResult {
    pub execution: Execution,
    /// Edges that this execution reached for the first time (only filled for
    /// successful executions).
    pub new_edges: vector<u32, allocator<u32>>,
    /// For crashes: whether the crash reached edges no earlier crash reached.
    pub new_crash_edges: bool,
    /// Number of edges set in the bitmap by this execution, whatever the
    /// outcome (informational).
    pub edges_hit: u32,
}

impl rt::Destroy for ScriptRunnerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptRunnerResult) { ScriptRunnerResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptRunnerStats {
    pub executions: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub crashed: usize,
    pub timed_out: usize,
    pub total_exec_time_us: usize,
    pub infrastructure_failures: usize,
}

impl ScriptRunnerResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            execution: Execution::new(),
            new_edges: vector::<u32, allocator<u32>>::new(),
            new_crash_edges: false,
            edges_hit: 0,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Execution::assign_move(&raw mut (*this).execution, &raw mut (*other).execution);
        vector::<u32, allocator<u32>>::assign_move(&raw mut (*this).new_edges, &raw mut (*other).new_edges);
        (*this).new_crash_edges = (*other).new_crash_edges;
        (*this).edges_hit = (*other).edges_hit;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).new_edges);
        Execution::destroy(&raw mut (*this).execution);
    }
}

impl ScriptRunnerStats {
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
    pub unsafe fn coverage(this: *mut Self) -> *mut CoverageMap { (*this).coverage.deref() }

    #[inline]
    pub unsafe fn child(this: *mut Self) -> *mut ReprlChild { (*this).child.deref() }

    #[inline]
    pub unsafe fn options(this: *const Self) -> *const TargetOptions { &raw const (*this).options }

    #[inline]
    pub unsafe fn stats(this: *const Self) -> *const ScriptRunnerStats { &raw const (*this).stats }
}

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"runner".as_ptr());

impl ScriptRunner {
    /// `id` must be unique per process (it names the shared memory object).
    pub unsafe fn create(
        options: *const TargetOptions,
        id: i32,
        error: *mut string,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, runner = {
            rt::temp!(t, TargetOptions);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            TargetOptions::construct_copy(t.p(), options);
            Self::construct(p, t.live(), id);
            unique_ptr::<Self, default_delete<Self>>::with_p(p)
        });
        {
            rt::temp!(t, unique_ptr<CoverageMap, default_delete<CoverageMap>>);
            *t.p() = CoverageMap::create(id, error);
            let a = t.live();
            unique_ptr::<CoverageMap, default_delete<CoverageMap>>::assign_move_unique_ptr(
                &raw mut (*runner.arrow()).coverage,
                a,
            );
        }
        if !(*runner.arrow()).coverage.to_bool() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(CoverageMapWatch, watch = CoverageMapWatch::new());
        vector::<u32, allocator<u32>>::assign_x(&raw mut watch.edges, &raw const (*options).watch_edges);
        watch.optimized = (*options).watch_optimized;
        CoverageMap::set_watch(
            (*runner.arrow()).coverage.arrow(),
            &mut rt::scoped(CoverageMapWatch::new_move(&raw mut watch)).0,
        );
        {
            rt::temp!(t, ReprlChildOptions);
            rt::temp!(t_2, unique_ptr<ReprlChild, default_delete<ReprlChild>>);
            TargetOptions::to_reprl_options(t.p(), options, CoverageMap::shm_name((*runner.arrow()).coverage.arrow()));
            *t_2.p() = ReprlChild::create(t.live(), error);
            let a = t_2.live();
            unique_ptr::<ReprlChild, default_delete<ReprlChild>>::assign_move_unique_ptr(
                &raw mut (*runner.arrow()).child,
                a,
            );
        }
        if !(*runner.arrow()).child.to_bool() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::new_move(&raw mut runner)
    }

    pub unsafe fn construct(this: *mut Self, options: *mut TargetOptions, id: i32) {
        TargetOptions::construct_move(&raw mut (*this).options, options);
        (*this).id = id;
        (*this).coverage = unique_ptr::<CoverageMap, default_delete<CoverageMap>>::new();
        (*this).child = unique_ptr::<ReprlChild, default_delete<ReprlChild>>::new();
        (*this).stats = ScriptRunnerStats::new();
        (*this).initialized = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ReprlChild, default_delete<ReprlChild>>::destroy_2::<()>(&raw mut (*this).child);
        unique_ptr::<CoverageMap, default_delete<CoverageMap>>::destroy_2::<()>(&raw mut (*this).coverage);
        TargetOptions::destroy(&raw mut (*this).options);
    }
}

rt::forward!(ScriptRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ScriptRunner {
    /// Starts the target, verifies the REPRL handshake and that the target
    /// publishes coverage information. Must be called once before Run().
    pub unsafe fn initialize(this: *mut Self, error: *mut string) -> bool {
        if (*this).initialized {
            return true;
        }
        // An empty script lets the target start up and publish its edge count.
        rt::scoped!(Execution, execution = Execution::new());
        if !ReprlChild::execute(
            (*this).child.arrow(),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            (*this).options.timeout_us,
            &raw mut execution,
            error,
        ) {
            return false;
        }
        if !Execution::succeeded(&raw const execution) {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"The target cannot even run an empty script (%s, exit code %d, signal %d). stderr: %s".as_ptr(),
                    rt::va!(
                        outcome_name(execution.outcome),
                        execution.exit_code,
                        execution.signal,
                        string::c_str(&raw const execution.stderr_output)
                    ),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
        if !CoverageMap::finish_initialization((*this).coverage.arrow(), error) {
            return false;
        }
        (*this).initialized = true;
        log(
            LogLevel::Verbose,
            *LOG.p(),
            c"Runner %d ready: %u edges instrumented, target pid %d".as_ptr(),
            rt::va!(
                (*this).id,
                CoverageMap::num_edges((*this).coverage.arrow()),
                ReprlChild::pid((*this).child.arrow())
            ),
        );
        true
    }

    pub unsafe fn account(this: *mut Self, execution: *const Execution) {
        (*this).stats.executions = (*this).stats.executions.wrapping_add(1);
        (*this).stats.total_exec_time_us = (*this).stats.total_exec_time_us.wrapping_add((*execution).exec_time_us);
        match (*execution).outcome {
            Outcome::Succeeded => {
                (*this).stats.succeeded = (*this).stats.succeeded.wrapping_add(1);
            }
            Outcome::Failed => {
                (*this).stats.failed = (*this).stats.failed.wrapping_add(1);
            }
            Outcome::Crashed => {
                (*this).stats.crashed = (*this).stats.crashed.wrapping_add(1);
            }
            Outcome::TimedOut => {
                (*this).stats.timed_out = (*this).stats.timed_out.wrapping_add(1);
            }
        }
    }

    pub unsafe fn execute_with_retry(
        this: *mut Self,
        script: string_view,
        timeout_us: usize,
        execution: *mut Execution,
        error: *mut string,
    ) -> bool {
        if ReprlChild::execute((*this).child.arrow(), script, timeout_us, execution, error) {
            CoverageMap::refresh((*this).coverage.arrow());
            return true;
        }
        // Like Fuzzilli: retry once with a fresh instance after a short pause;
        // transient failures (e.g. a child that died between executions) are
        // expected now and then.
        (*this).stats.infrastructure_failures = (*this).stats.infrastructure_failures.wrapping_add(1);
        redline_warn!(
            *LOG.p(),
            c"Script execution failed: %s. Retrying with a fresh target.".as_ptr(),
            string::c_str(error)
        );
        usleep((100i32 * 1000) as u32);
        ReprlChild::kill((*this).child.arrow());
        CoverageMap::clear_bitmap((*this).coverage.arrow());
        if ReprlChild::execute((*this).child.arrow(), script, timeout_us, execution, error) {
            // A respawned child publishes its edge count again; make sure it is
            // the same binary.
            if !CoverageMap::finish_initialization((*this).coverage.arrow(), error) {
                return false;
            }
            CoverageMap::refresh((*this).coverage.arrow());
            return true;
        }
        (*this).stats.infrastructure_failures = (*this).stats.infrastructure_failures.wrapping_add(1);
        false
    }

    /// Runs `script` with the default timeout and evaluates coverage.
    pub unsafe fn run(
        this: *mut Self,
        script: string_view,
        result: *mut ScriptRunnerResult,
        error: *mut string,
    ) -> bool {
        Self::run_usize(this, script, (*this).options.timeout_us, result, error)
    }

    pub unsafe fn run_usize(
        this: *mut Self,
        script: string_view,
        timeout_us: usize,
        result: *mut ScriptRunnerResult,
        error: *mut string,
    ) -> bool {
        ScriptRunnerResult::assign_move(result, &mut rt::scoped(ScriptRunnerResult::new()).0);
        CoverageMap::clear_bitmap((*this).coverage.arrow());
        if !Self::execute_with_retry(this, script, timeout_us, &raw mut (*result).execution, error) {
            return false;
        }
        Self::account(this, &raw const (*result).execution);
        (*result).edges_hit = CoverageMap::count_current_edges((*this).coverage.arrow());
        match (*result).execution.outcome {
            Outcome::Succeeded => {
                rt::temp!(t, vector<u32, allocator<u32>>);
                CoverageMap::evaluate_new_edges(t.p(), (*this).coverage.arrow());
                vector::<u32, allocator<u32>>::assign_move(&raw mut (*result).new_edges, t.live());
            }
            Outcome::Crashed => {
                (*result).new_crash_edges = CoverageMap::evaluate_crash((*this).coverage.arrow());
            }
            Outcome::Failed | Outcome::TimedOut => {}
        }
        true
    }

    /// Runs `script` without touching the coverage bookkeeping. The bitmap is
    /// cleared before and left as is afterwards, so callers can inspect it via
    /// coverage() (determinism checks, minimization probes).
    pub unsafe fn run_without_evaluation(
        this: *mut Self,
        script: string_view,
        timeout_us: usize,
        execution: *mut Execution,
        error: *mut string,
    ) -> bool {
        CoverageMap::clear_bitmap((*this).coverage.arrow());
        if !Self::execute_with_retry(this, script, timeout_us, execution, error) {
            return false;
        }
        Self::account(this, execution);
        true
    }
}
