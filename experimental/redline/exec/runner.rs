// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/runner.cc, experimental/redline/exec/runner.h

use std::marker::PhantomData;
use crate::experimental::redline::base::log::{LogLevel, log, redline_warn, string_printf};
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMapWatch};
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::reprl::{ReprlChild, ReprlChildOptions};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::usleep;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut ScriptRunnerResult) { ScriptRunnerResult::destroy(&*this) }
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
        Self { execution: Execution::new(), new_edges: vector::new(), new_crash_edges: false, edges_hit: 0 }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.execution.assign_move(other.execution.p());
        self.new_edges.assign_move(other.new_edges.p());
        self.m().new_crash_edges = other.new_crash_edges;
        self.m().edges_hit = other.edges_hit;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.new_edges.destroy();
        self.execution.destroy();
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
    pub unsafe fn coverage(&self) -> Ptr<CoverageMap> { self.coverage.deref() }

    #[inline]
    pub unsafe fn child(&self) -> Ptr<ReprlChild> { self.child.deref() }

    #[inline]
    pub unsafe fn options(&self) -> Ptr<TargetOptions> { self.options.p() }

    #[inline]
    pub unsafe fn stats(&self) -> Ptr<ScriptRunnerStats> { self.stats.p() }
}

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"runner".as_ptr()));

impl ScriptRunner {
    /// `id` must be unique per process (it names the shared memory object).
    pub unsafe fn create(
        options: Ptr<TargetOptions>,
        id: i32,
        error: Ptr<string>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, runner = {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            rt::object!(t = TargetOptions::construct_copy(options));
            p.construct(t, id);
            unique_ptr::<Self, default_delete<Self>>::with_ptr(p)
        });
        {
            rt::scoped!(unique_ptr<CoverageMap, default_delete<CoverageMap>>, t = CoverageMap::create(id, error));
            runner.coverage.assign_move::<(), (), ()>(t.p());
        }
        if !runner.coverage.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(CoverageMapWatch, watch = CoverageMapWatch::new());
        watch.edges.assign_value(options.watch_edges.p());
        watch.optimized = options.watch_optimized;
        runner.coverage.set_watch(Ptr::to(&mut rt::scoped(CoverageMapWatch::new_move(watch.p())).0));
        {
            rt::object!(ReprlChildOptions, t = options.to_reprl_options(runner.coverage.shm_name()));
            rt::scoped!(unique_ptr<ReprlChild, default_delete<ReprlChild>>, t_2 = ReprlChild::create(t, error));
            runner.child.assign_move::<(), (), ()>(t_2.p());
        }
        if !runner.child.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(runner.p())
    }

    pub unsafe fn construct(&self, options: Ptr<TargetOptions>, id: i32) {
        self.options.construct_move(options);
        self.m().id = id;
        self.m().coverage = unique_ptr::<CoverageMap, default_delete<CoverageMap>>::new();
        self.m().child = unique_ptr::<ReprlChild, default_delete<ReprlChild>>::new();
        self.m().stats = ScriptRunnerStats::new();
        self.m().initialized = false;
    }

    pub unsafe fn destroy(&self) {
        self.child.destroy::<(), (), (), ()>();
        self.coverage.destroy::<(), (), (), ()>();
        self.options.destroy();
    }

    /// Starts the target, verifies the REPRL handshake and that the target
    /// publishes coverage information. Must be called once before Run().
    pub unsafe fn initialize(&self, error: Ptr<string>) -> bool {
        if self.initialized {
            return true;
        }
        // An empty script lets the target start up and publish its edge count.
        rt::scoped!(Execution, execution = Execution::new());
        if !self.child.execute(
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            self.options.timeout_us,
            execution.p(),
            error,
        ) {
            return false;
        }
        if !execution.succeeded() {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"The target cannot even run an empty script (%s, exit code %d, signal %d). stderr: %s".p(),
                        rt::va!(
                            outcome_name(execution.outcome),
                            execution.exit_code,
                            execution.signal,
                            execution.stderr_output.c_str()
                        )
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        if !self.coverage.finish_initialization(error) {
            return false;
        }
        self.m().initialized = true;
        log(
            LogLevel::Verbose,
            *LOG.p(),
            c"Runner %d ready: %u edges instrumented, target pid %d".p(),
            rt::va!(self.id, self.coverage.num_edges(), self.child.pid()),
        );
        true
    }

    pub unsafe fn account(&self, execution: Ptr<Execution>) {
        self.m().stats.executions = self.stats.executions.wrapping_add(1);
        self.m().stats.total_exec_time_us = self.stats.total_exec_time_us.wrapping_add(execution.exec_time_us);
        match execution.outcome {
            Outcome::Succeeded => {
                self.m().stats.succeeded = self.stats.succeeded.wrapping_add(1);
            }
            Outcome::Failed => {
                self.m().stats.failed = self.stats.failed.wrapping_add(1);
            }
            Outcome::Crashed => {
                self.m().stats.crashed = self.stats.crashed.wrapping_add(1);
            }
            Outcome::TimedOut => {
                self.m().stats.timed_out = self.stats.timed_out.wrapping_add(1);
            }
        }
    }

    pub unsafe fn execute_with_retry(
        &self,
        script: string_view,
        timeout_us: usize,
        execution: Ptr<Execution>,
        error: Ptr<string>,
    ) -> bool {
        if self.child.execute(script, timeout_us, execution, error) {
            self.coverage.refresh();
            return true;
        }
        // Like Fuzzilli: retry once with a fresh instance after a short pause;
        // transient failures (e.g. a child that died between executions) are
        // expected now and then.
        self.m().stats.infrastructure_failures = self.stats.infrastructure_failures.wrapping_add(1);
        redline_warn!(*LOG.p(), c"Script execution failed: %s. Retrying with a fresh target.".p(), error.c_str());
        usleep((100i32 * 1000) as u32);
        self.child.kill();
        self.coverage.clear_bitmap();
        if self.child.execute(script, timeout_us, execution, error) {
            // A respawned child publishes its edge count again; make sure it is
            // the same binary.
            if !self.coverage.finish_initialization(error) {
                return false;
            }
            self.coverage.refresh();
            return true;
        }
        self.m().stats.infrastructure_failures = self.stats.infrastructure_failures.wrapping_add(1);
        false
    }

    /// Runs `script` with the default timeout and evaluates coverage.
    pub unsafe fn run(&self, script: string_view, result: Ptr<ScriptRunnerResult>, error: Ptr<string>) -> bool {
        self.run_usize(script, self.options.timeout_us, result, error)
    }

    pub unsafe fn run_usize(
        &self,
        script: string_view,
        timeout_us: usize,
        result: Ptr<ScriptRunnerResult>,
        error: Ptr<string>,
    ) -> bool {
        result.assign_move(Ptr::to(&mut rt::scoped(ScriptRunnerResult::new()).0));
        self.coverage.clear_bitmap();
        if !self.execute_with_retry(script, timeout_us, result.execution.p(), error) {
            return false;
        }
        self.account(result.execution.p());
        result.m().edges_hit = self.coverage.count_current_edges();
        match result.execution.outcome {
            Outcome::Succeeded => {
                rt::object!(vector<u32, allocator<u32>>, t = self.coverage.evaluate_new_edges());
                result.new_edges.assign_move(t);
            }
            Outcome::Crashed => {
                result.m().new_crash_edges = self.coverage.evaluate_crash();
            }
            Outcome::Failed | Outcome::TimedOut => {}
        }
        true
    }

    /// Runs `script` without touching the coverage bookkeeping. The bitmap is
    /// cleared before and left as is afterwards, so callers can inspect it via
    /// coverage() (determinism checks, minimization probes).
    pub unsafe fn run_without_evaluation(
        &self,
        script: string_view,
        timeout_us: usize,
        execution: Ptr<Execution>,
        error: Ptr<string>,
    ) -> bool {
        self.coverage.clear_bitmap();
        if !self.execute_with_retry(script, timeout_us, execution, error) {
            return false;
        }
        self.account(execution);
        true
    }
}
