// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/minimize_command.cc

use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, redline_warn};
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::copies::lib::algorithm::set_difference;
use crate::experimental::redline::core_::component::{Component, format_stats_table};
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::imports::{fputs, stderr};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::{NewMoveReduceClosure, function_2};
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{ProgramPtr, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, unique_ptr};
use crate::lib::string::{add_string_copy, add_string_string_copy, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// redline minimize: run the minimizer (or single reducers) on a program
// against a chosen oracle, outside of a fuzzing session.

pub static LOG: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"minimize"));

pub static USAGE: rt::Const<[i8; 1626]> = rt::Const::new(rt::chars(b"usage: redline minimize --d8=PATH [options] FILE.js\n\nMinimizes FILE.js while an oracle keeps holding, and prints the result\n(or writes it with --out=FILE). Oracles:\n  --oracle=edges      (default) the edges the program reaches on its\n                      first run and that survive --reruns re-executions\n                      must still be reached, by a successful execution.\n                      With --baseline=FILE,... only the edges that none\n                      of the baseline programs reach count (this is what\n                      the fuzzer preserves: the edges new w.r.t. the\n                      parent)\n  --oracle=crash      the program must still crash\n  --oracle=fail       the program must still fail (uncaught exception)\n  --oracle=output     stdout of the program must stay identical\n\noptions:\n  --baseline=FILE,... programs whose edges are subtracted (edges oracle)\n  --reducer=NAME,...  run only these reducers, in this order (see --list)\n  --max-tests=N       oracle executions (default 300)\n  --max-time-ms=N     wall-clock bound (default 30000)\n  --reruns=N          re-runs to settle the edge set (default 2)\n  --probe-timeout-ms=N  timeout for the reduced candidates (default:\n                      5x the program's run time + 20 ms, at least 50 ms;\n                      a reduction can create an endless loop)\n  --prelude=FILE|none JS prepended at execution time (default: the\n                      mjsunit shim)\n  --out=FILE          write the result to FILE instead of stdout\n  --list              list the reducers and exit\n  --v8-flags=\"...\"    flags for the in-process V8 syntax oracle\n\n"));

pub unsafe fn run(flags: Ptr<Flags>) -> i32 {
    rt::object!(minimizer = Minimizer::construct(MinimizerOptions::new()));
    if flags.get_bool(string_view::of(c"list"), false) {
        rt::printf(c"reducers (default order):\n".p(), rt::va!());
        let range = minimizer.reducers();
        for reducer in rt::each(range.begin().__i, range.end().__i) {
            rt::printf(
                c"  %-12s %s\n".p(),
                rt::va!(
                    reducer.name().c_str(),
                    rt::scoped(string::with_string_view(reducer.description(), rt::zeroed!(allocator<i8>))).0.c_str()
                ),
            );
        }
        return EXIT_OK;
    }
    if flags.positional().size() != 1 {
        fputs(USAGE.p().raw() as *const i8, (*stderr.p()).raw());
        return EXIT_USAGE;
    }
    let path = flags.positional().index(0);
    rt::scoped!(string, source = string::new());
    rt::scoped!(string, error = string::new());
    if !read_file_to_string(path, source.p(), error.p()) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::scoped!(Lineage, lineage = Lineage::new());
    lineage.origin.assign_str_2(c"import".p());
    lineage.detail.assign_str_str_2(path);
    rt::scoped!(
        ProgramPtr,
        program = Program::parse(
            source.to_basic_string_view(),
            Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
            error.p()
        )
    );
    if eq_value_ptrrtcvoid(program, Ptr::null()) {
        log(LogLevel::Error, LOG.p().cast(), c"%s: %s".p(), rt::va!(path.c_str(), error.c_str()));
        return EXIT_FAILURE;
    }
    rt::scoped!(
        vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>,
        reducers = vector::<Ptr<Reducer>, allocator<Ptr<Reducer>>>::new()
    );
    {
        rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"reducer"), b',' as i8));
        for name in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            let reducer = minimizer.find(name.to_basic_string_view());
            if reducer.is_null() {
                redline_error!(LOG.p().cast(), c"unknown reducer '%s' (see --list)".p(), name.c_str());
                return EXIT_USAGE;
            }
            reducers.push_back_copy(reducer);
        }
    }
    if reducers.empty() {
        let range = minimizer.reducers();
        for reducer in rt::each(range.begin().__i, range.end().__i) {
            reducers.push_back_move(reducer.get());
        }
    }
    let mut options = MinimizerOptions::new();
    options.max_tests = flags.get_int(string_view::of(c"max-tests"), options.max_tests as isize) as i32;
    options.max_time_ms = flags.get_int(string_view::of(c"max-time-ms"), options.max_time_ms as isize) as usize;
    rt::object!(configured = Minimizer::construct(options));
    // Use the reducers of `minimizer` (which carry the stats) with the
    // configured budget.
    rt::object!(
        string,
        oracle_name = flags.get_string(
            string_view::of(c"oracle"),
            Ptr::to(&mut rt::scoped(string::with_value(c"edges".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = flags.get_string(
            string_view::of(c"prelude"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if prelude_flag.empty() {
        prelude.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        ));
    } else if !eq_str(prelude_flag, c"none".p()) && !read_file_to_string(prelude_flag, prelude.p(), error.p()) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    if {
        let a = string_view::of(c"v8-flags");
        rt::scoped!(
            string,
            t = string::with_value(
                c"--allow-natives-syntax --js-staging --js-decorators".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        !initialize_v8(t_2, error.p())
    } {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::object!(target = TargetOptions::construct());
    if !TargetOptions::from_flags(flags, target, error.p()) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, error.p()));
    if eq_unique_ptr(runner, Ptr::null()) || !runner.initialize(error.p()) {
        redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    let mut execute = RunClosure_5 { prelude: prelude.p(), runner: runner.p() };
    let execute_full = {
        let execute = execute.p();
        move |candidate: Ptr<string>, execution: Ptr<Execution>| execute.call(candidate, execution, target.timeout_us)
    };
    // Establish the property on the original program.
    rt::scoped!(Execution, first = Execution::new());
    if !execute_full(program.source(), first.p()) {
        return EXIT_FAILURE;
    }
    let mut probe_timeout_us = (flags.get_int(string_view::of(c"probe-timeout-ms"), 0) as usize).wrapping_mul(1000);
    if probe_timeout_us == 0 {
        probe_timeout_us = 5usize.wrapping_mul(first.exec_time_us).wrapping_add(20_000).max(50_000);
    }
    probe_timeout_us = probe_timeout_us.min(target.timeout_us);
    rt::scoped!(vector<u32, allocator<u32>>, edges = vector::<u32, allocator<u32>>::new());
    rt::scoped!(string, expected_output = string::new());
    rt::scoped!(function_2<*const string>, oracle = <function_2<*const string>>::new());
    if eq_str(oracle_name, c"edges".p()) {
        if !first.succeeded() {
            redline_error!(
                LOG.p().cast(),
                c"the program does not run successfully (outcome %s); use --oracle=crash/fail".p(),
                (if first.crashed() {
                    c"crashed".p()
                } else if first.timed_out() {
                    c"timed out".p()
                } else {
                    c"failed".p()
                })
            );
            return EXIT_FAILURE;
        }
        {
            rt::object!(vector<u32, allocator<u32>>, t = runner.coverage().current_edges());
            edges.assign_move(t);
        }
        let reruns = flags.get_int(string_view::of(c"reruns"), 2) as i32;
        for i in 0..reruns {
            rt::scoped!(Execution, again = Execution::new());
            if !execute_full(program.source(), again.p()) || !again.succeeded() {
                redline_error!(
                    LOG.p().cast(),
                    c"the program is not deterministic (re-run %d did not succeed)".p(),
                    i + 1
                );
                return EXIT_FAILURE;
            }
            rt::object!(vector<u32, allocator<u32>>, missing = runner.coverage().missing_edges(edges.p()));
            if !missing.empty() {
                rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
                set_difference(
                    edges.begin_mut(),
                    edges.end_mut(),
                    missing.begin_mut(),
                    missing.end_mut(),
                    back_inserter(kept.p()),
                );
                edges.swap(kept.p());
            }
        }
        let settled = edges.size();
        // Subtract everything the baseline programs reach in any of their runs.
        rt::object!(vector<string, allocator<string>>, baselines = flags.get_list(string_view::of(c"baseline"), b',' as i8));
        if !baselines.empty() {
            rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_value_2(runner.coverage().num_edges().wrapping_add(1) as usize, Ptr::to(&mut 0)));
            for baseline_path in rt::each(baselines.begin_mut().__i, baselines.end_mut().__i) {
                rt::scoped!(string, baseline = string::new());
                if !read_file_to_string(baseline_path, baseline.p(), error.p()) {
                    redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
                    return EXIT_FAILURE;
                }
                let mut i: i32 = 0;
                while i <= reruns {
                    {
                        rt::scoped!(Execution, run = Execution::new());
                        if !execute_full(baseline.p(), run.p()) {
                            return EXIT_FAILURE;
                        }
                        rt::object!(vector<u32, allocator<u32>>, range = runner.coverage().current_edges());
                        for edge in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                            if (edge as usize) < seen.size() {
                                *seen.index_mut(edge as usize).m() = 1;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            rt::scoped!(vector<u32, allocator<u32>>, remaining = vector::<u32, allocator<u32>>::new());
            for edge in rt::values(edges.begin_mut().__i, edges.end_mut().__i) {
                if edge as usize >= seen.size() || *seen.index_mut(edge as usize) == 0 {
                    remaining.push_back_copy(edge);
                }
            }
            edges.swap(remaining.p());
            if edges.empty() {
                redline_error!(
                    LOG.p().cast(),
                    c"the program reaches no edge beyond the %zu baseline program(s)".p(),
                    baselines.size()
                );
                return EXIT_FAILURE;
            }
        }
        log(
            LogLevel::Info,
            LOG.p().cast(),
            c"preserving %zu edges (%zu settled over %d re-runs%s); probe timeout %llu ms".p(),
            rt::va!(
                edges.size(),
                settled,
                reruns,
                if baselines.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c", minus the baseline".p() },
                (probe_timeout_us / 1000) as u64
            ),
        );
        oracle.assign_move_(Ptr::to(&mut RunClosure_2 {
            execute: execute.p(),
            probe_timeout_us: probe_timeout_us.p(),
            runner: runner.p(),
            edges: edges.p(),
        }));
    } else if eq_str(oracle_name, c"crash".p()) {
        if !first.crashed() {
            redline_error!(LOG.p().cast(), c"the program does not crash (exit code %d)".p(), first.exit_code);
            return EXIT_FAILURE;
        }
        oracle
            .assign_move_(Ptr::to(&mut RunClosure_4 { execute: execute.p(), probe_timeout_us: probe_timeout_us.p() }));
    } else if eq_str(oracle_name, c"fail".p()) {
        if !matches!(first.outcome, Outcome::Failed) {
            log(LogLevel::Error, LOG.p().cast(), c"the program does not fail".p(), rt::va!());
            return EXIT_FAILURE;
        }
        rt::object!(string, signature = first.exception_signature());
        if signature.empty() {
            log(
                LogLevel::Info,
                LOG.p().cast(),
                c"preserving the failure (no exception message captured)".p(),
                rt::va!(),
            );
        } else {
            log(LogLevel::Info, LOG.p().cast(), c"preserving the failure `%s`".p(), rt::va!(signature.c_str()));
        }
        oracle.assign_move__2(Ptr::to(
            &mut rt::scoped(RunClosure {
                signature: string::new_copy(signature),
                execute: execute.p(),
                probe_timeout_us: probe_timeout_us.p(),
            })
            .0,
        ));
    } else if eq_str(oracle_name, c"output".p()) {
        expected_output.assign_str_str_2(first.stdout_output.p());
        oracle.assign_move_(Ptr::to(&mut RunClosure_3 {
            execute: execute.p(),
            probe_timeout_us: probe_timeout_us.p(),
            first: first.p(),
            expected_output: expected_output.p(),
        }));
    } else {
        redline_error!(LOG.p().cast(), c"unknown oracle '%s'".p(), oracle_name.c_str());
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = program.copy_tree());
    let result = configured.minimize_with(reducers.p(), tree.get(), oracle.p(), checker);
    rt::object!(string, minimized = print(tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
    // Verify the result once more (a few attempts: the target is not fully
    // deterministic, see the fuzzer's determinism check).
    let mut holds = false;
    let mut attempt: i32 = 0;
    while attempt < 3 && !holds {
        holds = oracle.call_2::<_, bool>(minimized);
        attempt += 1;
    }
    rt::object!(
        string,
        out_path = flags.get_string(
            string_view::of(c"out"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if !out_path.empty() {
        if !write_string_to_file(out_path, minimized.to_basic_string_view(), error.p()) {
            redline_error!(LOG.p().cast(), c"%s".p(), error.c_str());
            return EXIT_FAILURE;
        }
    } else {
        rt::printf(c"%s\n".p(), rt::va!(minimized.c_str()));
    }
    rt::scoped!(
        vector<Ptr<Component>, allocator<Ptr<Component>>>,
        components = vector::<Ptr<Component>, allocator<Ptr<Component>>>::new()
    );
    components.reserve(reducers.size());
    for reducer in rt::values(reducers.begin_mut().__i, reducers.end_mut().__i) {
        components.push_back_move(reducer.cast());
    }
    {
        rt::object!(string, t = format_stats_table(string_view::of(c"reducers"), components.p()));
        fputs(t.c_str().raw(), (*stderr.p()).raw());
    }
    log(
        LogLevel::Info,
        LOG.p().cast(),
        c"%zu -> %zu nodes (%.1f%%), %d tests (%d accepted, %d syntax-rejected) in %.1f s%s; property %s on the result"
            .p(),
        rt::va!(
            result.nodes_before,
            result.nodes_after,
            if result.nodes_before != 0 {
                100.0 * result.nodes_after as f64 / result.nodes_before as f64
            } else {
                0.0f64
            },
            result.tests,
            result.accepted,
            result.syntax_rejected,
            result.time_us as f64 / 1e6,
            if result.budget_exhausted { c" (budget exhausted)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            if holds { c"HOLDS".p() } else { c"DOES NOT HOLD".p() }
        ),
    );
    if holds { EXIT_OK } else { EXIT_FAILURE }
}

pub unsafe fn run_plain(p0: *const Flags) -> i32 { run(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_5 {
    pub prelude: Ptr<string>,
    pub runner: Ptr<unique_ptr<ScriptRunner, default_delete<ScriptRunner>>>,
}

impl RunClosure_5 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>, execution: Ptr<Execution>, timeout_us: usize) -> bool {
        let mut script = rt::room!(string);
        if self.prelude.empty() {
            script = string::new_copy(candidate);
        } else {
            rt::object!(string, t = add_string_copy(self.prelude, c"\n".p()));
            add_string_string_copy(script.p(), t, candidate);
        }
        let _script = rt::guard(script.p());
        rt::scoped!(string, exec_error = string::new());
        if !self.runner.run_without_evaluation(script.to_basic_string_view(), timeout_us, execution, exec_error.p()) {
            redline_warn!(LOG.p().cast(), c"execution failed: %s".p(), exec_error.c_str());
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_2 {
    pub execute: Ptr<RunClosure_5>,
    pub probe_timeout_us: Ptr<usize>,
    pub runner: Ptr<unique_ptr<ScriptRunner, default_delete<ScriptRunner>>>,
    pub edges: Ptr<vector<u32, allocator<u32>>>,
}

impl RunClosure_2 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        self.execute.call(candidate, execution.p(), *self.probe_timeout_us)
            && execution.succeeded()
            && self.runner.coverage().all_edges_set(self.edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_4 {
    pub execute: Ptr<RunClosure_5>,
    pub probe_timeout_us: Ptr<usize>,
}

impl RunClosure_4 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        self.execute.call(candidate, execution.p(), *self.probe_timeout_us) && execution.crashed()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure {
    pub signature: string,
    pub execute: Ptr<RunClosure_5>,
    pub probe_timeout_us: Ptr<usize>,
}

impl RunClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            signature: string::new_copy(other.signature.p()),
            execute: other.execute,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            signature: string::new_move(other.signature.p()),
            execute: other.execute,
            probe_timeout_us: other.probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        self.execute.call(candidate, execution.p(), *self.probe_timeout_us)
            && matches!(execution.outcome, Outcome::Failed)
            && {
                rt::object!(string, t = execution.exception_signature());
                eq(t, self.signature.p())
            }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.signature.destroy(); }
}

impl rt::Destroy for RunClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunClosure) { RunClosure::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_3 {
    pub execute: Ptr<RunClosure_5>,
    pub probe_timeout_us: Ptr<usize>,
    pub first: Ptr<Execution>,
    pub expected_output: Ptr<string>,
}

impl RunClosure_3 {
    #[inline]
    pub unsafe fn call(&self, candidate: Ptr<string>) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        self.execute.call(candidate, execution.p(), *self.probe_timeout_us)
            && execution.outcome == self.first.outcome
            && eq(execution.stdout_output.p(), self.expected_output)
    }
}

rt::forward!(RunClosure as NewWithZone<Ptr<RunClosure>, false, (), (), (), false>: new(other: Ptr<RunClosure>) -> Self = Self::new_copy);
rt::forward!(RunClosure as NewMoveReduceClosure: new_move(other: Ptr<RunClosure>) -> Self = Self::new_move);

pub static MINIMIZE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"minimize".as_ptr()),
    summary: Ptr::new(c"Minimize a program while an oracle (edges, crash, fail, output) holds".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_plain),
});
