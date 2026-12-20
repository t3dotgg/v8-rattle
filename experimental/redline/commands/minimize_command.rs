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
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::imports::{fputs, stderr};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::functional::{NewMoveReduceClosure, function_3};
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_x, shared_ptr, unique_ptr};
use crate::lib::string::{add_copy, add_copy_copy_str, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithSeed;
use crate::lib::vector::{VectorReducer, vector};

// redline minimize: run the minimizer (or single reducers) on a program
// against a chosen oracle, outside of a fuzzing session.

pub static LOG: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"minimize"));

pub static USAGE: rt::Const<[i8; 1626]> = rt::Const::new(rt::chars(b"usage: redline minimize --d8=PATH [options] FILE.js\n\nMinimizes FILE.js while an oracle keeps holding, and prints the result\n(or writes it with --out=FILE). Oracles:\n  --oracle=edges      (default) the edges the program reaches on its\n                      first run and that survive --reruns re-executions\n                      must still be reached, by a successful execution.\n                      With --baseline=FILE,... only the edges that none\n                      of the baseline programs reach count (this is what\n                      the fuzzer preserves: the edges new w.r.t. the\n                      parent)\n  --oracle=crash      the program must still crash\n  --oracle=fail       the program must still fail (uncaught exception)\n  --oracle=output     stdout of the program must stay identical\n\noptions:\n  --baseline=FILE,... programs whose edges are subtracted (edges oracle)\n  --reducer=NAME,...  run only these reducers, in this order (see --list)\n  --max-tests=N       oracle executions (default 300)\n  --max-time-ms=N     wall-clock bound (default 30000)\n  --reruns=N          re-runs to settle the edge set (default 2)\n  --probe-timeout-ms=N  timeout for the reduced candidates (default:\n                      5x the program's run time + 20 ms, at least 50 ms;\n                      a reduction can create an endless loop)\n  --prelude=FILE|none JS prepended at execution time (default: the\n                      mjsunit shim)\n  --out=FILE          write the result to FILE instead of stdout\n  --list              list the reducers and exit\n  --v8-flags=\"...\"    flags for the in-process V8 syntax oracle\n\n"));

pub unsafe fn run(flags: *const Flags) -> i32 {
    rt::object!(minimizer = Minimizer::construct(MinimizerOptions::new()));
    if Flags::get_bool(flags, string_view::of(c"list"), false) {
        rt::printf(c"reducers (default order):\n".as_ptr(), rt::va!());
        let range = Minimizer::reducers(minimizer);
        for reducer in rt::each(VectorReducer::begin(range).__i, VectorReducer::end(range).__i) {
            rt::printf(
                c"  %-12s %s\n".as_ptr(),
                rt::va!(
                    string::c_str(Component::name((*reducer).arrow() as *const Component)),
                    string::c_str(
                        &rt::scoped(string::with_t(
                            Reducer::description((*reducer).arrow()),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    )
                ),
            );
        }
        return EXIT_OK;
    }
    if vector::<string, allocator<string>>::size(Flags::positional(flags)) != 1 {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    let path = vector::<string, allocator<string>>::index(Flags::positional(flags), 0);
    rt::scoped!(string, source = string::new());
    rt::scoped!(string, error = string::new());
    if !read_file_to_string(path, &raw mut source, &raw mut error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::scoped!(Lineage, lineage = Lineage::new());
    string::assign_str_2(&raw mut lineage.origin, c"import".as_ptr());
    string::assign_str_str_2(&raw mut lineage.detail, path);
    rt::scoped!(
        shared_ptr<Program>,
        program = Program::parse(
            string::to_string_view(&raw const source),
            &mut rt::scoped(Lineage::new_copy(&raw const lineage)).0,
            &raw mut error
        )
    );
    if eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        log(
            LogLevel::Error,
            LOG.p() as *const i8,
            c"%s: %s".as_ptr(),
            rt::va!(string::c_str(path), string::c_str(&raw const error)),
        );
        return EXIT_FAILURE;
    }
    rt::scoped!(
        vector<*mut Reducer, allocator<*mut Reducer>>,
        reducers = vector::<*mut Reducer, allocator<*mut Reducer>>::new()
    );
    {
        rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"reducer"), b',' as i8));
        for name in rt::each(
            vector::<string, allocator<string>>::begin_mut(range).__i,
            vector::<string, allocator<string>>::end_mut(range).__i,
        ) {
            let reducer = Minimizer::find(minimizer, string::to_string_view(name));
            if reducer.is_null() {
                redline_error!(
                    LOG.p() as *const i8,
                    c"unknown reducer '%s' (see --list)".as_ptr(),
                    string::c_str(name)
                );
                return EXIT_USAGE;
            }
            vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_copy(&raw mut reducers, reducer);
        }
    }
    if vector::<*mut Reducer, allocator<*mut Reducer>>::empty(&raw const reducers) {
        let range = Minimizer::reducers(minimizer);
        for reducer in rt::each(VectorReducer::begin(range).__i, VectorReducer::end(range).__i) {
            vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_move(&raw mut reducers, (*reducer).get());
        }
    }
    let mut options = MinimizerOptions::new();
    options.max_tests = Flags::get_int(flags, string_view::of(c"max-tests"), options.max_tests as isize) as i32;
    options.max_time_ms = Flags::get_int(flags, string_view::of(c"max-time-ms"), options.max_time_ms as isize) as usize;
    rt::object!(configured = Minimizer::construct(options));
    // Use the reducers of `minimizer` (which carry the stats) with the
    // configured budget.
    rt::object!(
        string,
        oracle_name = Flags::get_string(
            flags,
            string_view::of(c"oracle"),
            &mut rt::scoped(string::with_s(c"edges".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    rt::scoped!(string, prelude = string::new());
    rt::object!(
        string,
        prelude_flag = Flags::get_string(
            flags,
            string_view::of(c"prelude"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if string::empty(prelude_flag) {
        string::assign_move(
            &raw mut prelude,
            &mut rt::scoped(string::with_t(default_prelude(), rt::zeroed!(allocator<i8>))).0,
        );
    } else if !eq_str(prelude_flag, c"none".as_ptr())
        && !read_file_to_string(prelude_flag, &raw mut prelude, &raw mut error)
    {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        Flags::get_string(t_2.p(), flags, string_view::of(c"v8-flags"), {
            *t.p() = string::with_s(
                c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
        !initialize_v8(t_2.live(), &raw mut error)
    } {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::object!(target = TargetOptions::construct());
    if !TargetOptions::from_flags(flags, target, &raw mut error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, &raw mut error));
    if eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
        || !ScriptRunner::initialize(runner.arrow(), &raw mut error)
    {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    let mut execute = RunClosure_5 { prelude: &raw mut prelude, runner: &raw mut runner };
    let execute_full = {
        let execute = &raw mut execute;
        move |candidate: *const string, execution: *mut Execution| {
            RunClosure_5::call(execute, candidate, execution, (*target).timeout_us)
        }
    };
    // Establish the property on the original program.
    rt::scoped!(Execution, first = Execution::new());
    if !execute_full(Program::source(program.arrow()), &raw mut first) {
        return EXIT_FAILURE;
    }
    let mut probe_timeout_us =
        (Flags::get_int(flags, string_view::of(c"probe-timeout-ms"), 0) as usize).wrapping_mul(1000);
    if probe_timeout_us == 0 {
        probe_timeout_us = 5usize.wrapping_mul(first.exec_time_us).wrapping_add(20_000).max(50_000);
    }
    probe_timeout_us = probe_timeout_us.min((*target).timeout_us);
    rt::scoped!(vector<u32, allocator<u32>>, edges = vector::<u32, allocator<u32>>::new());
    rt::scoped!(string, expected_output = string::new());
    rt::scoped!(function_3<*const string>, oracle = <function_3<*const string>>::new());
    if eq_str(oracle_name, c"edges".as_ptr()) {
        if !Execution::succeeded(&raw const first) {
            redline_error!(
                LOG.p() as *const i8,
                c"the program does not run successfully (outcome %s); use --oracle=crash/fail".as_ptr(),
                (if Execution::crashed(&raw const first) {
                    c"crashed".as_ptr()
                } else if Execution::timed_out(&raw const first) {
                    c"timed out".as_ptr()
                } else {
                    c"failed".as_ptr()
                })
            );
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, vector<u32, allocator<u32>>);
            CoverageMap::current_edges(t.p(), ScriptRunner::coverage(runner.arrow()));
            vector::<u32, allocator<u32>>::assign_move(&raw mut edges, t.live());
        }
        let reruns = Flags::get_int(flags, string_view::of(c"reruns"), 2) as i32;
        for i in 0..reruns {
            rt::scoped!(Execution, again = Execution::new());
            if !execute_full(Program::source(program.arrow()), &raw mut again)
                || !Execution::succeeded(&raw const again)
            {
                redline_error!(
                    LOG.p() as *const i8,
                    c"the program is not deterministic (re-run %d did not succeed)".as_ptr(),
                    i + 1
                );
                return EXIT_FAILURE;
            }
            rt::object!(vector<u32, allocator<u32>>, missing = CoverageMap::missing_edges(ScriptRunner::coverage(runner.arrow()), &raw const edges));
            if !vector::<u32, allocator<u32>>::empty(missing) {
                rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
                set_difference(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut edges),
                    vector::<u32, allocator<u32>>::end_mut(&raw mut edges),
                    vector::<u32, allocator<u32>>::begin_mut(missing),
                    vector::<u32, allocator<u32>>::end_mut(missing),
                    back_inserter::<vector<u32, allocator<u32>>>(&raw mut kept),
                );
                vector::<u32, allocator<u32>>::swap(&raw mut edges, &raw mut kept);
            }
        }
        let settled = vector::<u32, allocator<u32>>::size(&raw const edges);
        // Subtract everything the baseline programs reach in any of their runs.
        rt::object!(vector<string, allocator<string>>, baselines = Flags::get_list(flags, string_view::of(c"baseline"), b',' as i8));
        if !vector::<string, allocator<string>>::empty(baselines) {
            rt::scoped!(vector<u8, allocator<u8>>, seen = vector::<u8, allocator<u8>>::with_n_and_x_2(CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())).wrapping_add(1) as usize, &0));
            for baseline_path in rt::each(
                vector::<string, allocator<string>>::begin_mut(baselines).__i,
                vector::<string, allocator<string>>::end_mut(baselines).__i,
            ) {
                rt::scoped!(string, baseline = string::new());
                if !read_file_to_string(baseline_path, &raw mut baseline, &raw mut error) {
                    redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
                    return EXIT_FAILURE;
                }
                let mut i: i32 = 0;
                while i <= reruns {
                    {
                        rt::scoped!(Execution, run = Execution::new());
                        if !execute_full(&raw const baseline, &raw mut run) {
                            return EXIT_FAILURE;
                        }
                        {
                            rt::object!(vector<u32, allocator<u32>>, range = CoverageMap::current_edges(ScriptRunner::coverage(runner.arrow())));
                            for edge in rt::values(
                                vector::<u32, allocator<u32>>::begin_mut(range).__i,
                                vector::<u32, allocator<u32>>::end_mut(range).__i,
                            ) {
                                if (edge as usize) < vector::<u8, allocator<u8>>::size(&raw const seen) {
                                    *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, edge as usize) = 1;
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            rt::scoped!(vector<u32, allocator<u32>>, remaining = vector::<u32, allocator<u32>>::new());
            for edge in rt::values(
                vector::<u32, allocator<u32>>::begin_mut(&raw mut edges).__i,
                vector::<u32, allocator<u32>>::end_mut(&raw mut edges).__i,
            ) {
                if edge as usize >= vector::<u8, allocator<u8>>::size(&raw const seen)
                    || *vector::<u8, allocator<u8>>::index_mut(&raw mut seen, edge as usize) == 0
                {
                    vector::<u32, allocator<u32>>::push_back_copy(&raw mut remaining, edge);
                }
            }
            vector::<u32, allocator<u32>>::swap(&raw mut edges, &raw mut remaining);
            if vector::<u32, allocator<u32>>::empty(&raw const edges) {
                redline_error!(
                    LOG.p() as *const i8,
                    c"the program reaches no edge beyond the %zu baseline program(s)".as_ptr(),
                    vector::<string, allocator<string>>::size(baselines)
                );
                return EXIT_FAILURE;
            }
        }
        log(
            LogLevel::Info,
            LOG.p() as *const i8,
            c"preserving %zu edges (%zu settled over %d re-runs%s); probe timeout %llu ms".as_ptr(),
            rt::va!(
                vector::<u32, allocator<u32>>::size(&raw const edges),
                settled,
                reruns,
                if vector::<string, allocator<string>>::empty(baselines) {
                    rt::EMPTY.as_ptr()
                } else {
                    c", minus the baseline".as_ptr()
                },
                (probe_timeout_us / 1000) as u64
            ),
        );
        <function_3<*const string>>::assign_move_::<RunClosure_2>(
            &raw mut oracle,
            &mut RunClosure_2 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                runner: &raw mut runner,
                edges: &raw mut edges,
            },
        );
    } else if eq_str(oracle_name, c"crash".as_ptr()) {
        if !Execution::crashed(&raw const first) {
            redline_error!(
                LOG.p() as *const i8,
                c"the program does not crash (exit code %d)".as_ptr(),
                first.exit_code
            );
            return EXIT_FAILURE;
        }
        <function_3<*const string>>::assign_move_::<RunClosure_4>(
            &raw mut oracle,
            &mut RunClosure_4 { execute: &raw mut execute, probe_timeout_us: &raw mut probe_timeout_us },
        );
    } else if eq_str(oracle_name, c"fail".as_ptr()) {
        if !matches!(first.outcome, Outcome::Failed) {
            log(LogLevel::Error, LOG.p() as *const i8, c"the program does not fail".as_ptr(), rt::va!());
            return EXIT_FAILURE;
        }
        rt::object!(string, signature = Execution::exception_signature(&raw const first));
        if string::empty(signature) {
            log(
                LogLevel::Info,
                LOG.p() as *const i8,
                c"preserving the failure (no exception message captured)".as_ptr(),
                rt::va!(),
            );
        } else {
            log(
                LogLevel::Info,
                LOG.p() as *const i8,
                c"preserving the failure `%s`".as_ptr(),
                rt::va!(string::c_str(signature)),
            );
        }
        <function_3<*const string>>::assign_move__2::<RunClosure>(
            &raw mut oracle,
            &mut rt::scoped(RunClosure {
                signature: string::new_copy(signature),
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
            })
            .0,
        );
    } else if eq_str(oracle_name, c"output".as_ptr()) {
        string::assign_str_str_2(&raw mut expected_output, &raw const first.stdout_output);
        <function_3<*const string>>::assign_move_::<RunClosure_3>(
            &raw mut oracle,
            &mut RunClosure_3 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                first: &raw mut first,
                expected_output: &raw mut expected_output,
            },
        );
    } else {
        redline_error!(LOG.p() as *const i8, c"unknown oracle '%s'".as_ptr(), string::c_str(oracle_name));
        return EXIT_USAGE;
    }
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Program::copy_tree(program.arrow()));
    let result = Minimizer::minimize_with(configured, &raw const reducers, tree.get(), &raw const oracle, checker);
    rt::object!(string, minimized = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new()));
    // Verify the result once more (a few attempts: the target is not fully
    // deterministic, see the fuzzer's determinism check).
    let mut holds = false;
    let mut attempt: i32 = 0;
    while attempt < 3 && !holds {
        holds = <function_3<*const string>>::call(&raw const oracle, minimized);
        attempt += 1;
    }
    rt::object!(
        string,
        out_path = Flags::get_string(
            flags,
            string_view::of(c"out"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if !string::empty(out_path) {
        if !write_string_to_file(out_path, string::to_string_view(minimized), &raw mut error) {
            redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), string::c_str(&raw const error));
            return EXIT_FAILURE;
        }
    } else {
        rt::printf(c"%s\n".as_ptr(), rt::va!(string::c_str(minimized)));
    }
    rt::scoped!(
        vector<*const Component, allocator<*const Component>>,
        components = vector::<*const Component, allocator<*const Component>>::new()
    );
    vector::<*const Component, allocator<*const Component>>::reserve(
        &raw mut components,
        vector::<*mut Reducer, allocator<*mut Reducer>>::size(&raw const reducers),
    );
    for reducer in rt::values(
        vector::<*mut Reducer, allocator<*mut Reducer>>::begin_mut(&raw mut reducers).__i,
        vector::<*mut Reducer, allocator<*mut Reducer>>::end_mut(&raw mut reducers).__i,
    ) {
        vector::<*const Component, allocator<*const Component>>::push_back_move(
            &raw mut components,
            reducer as *const Component,
        );
    }
    {
        rt::temp!(t, string);
        format_stats_table(t.p(), string_view::of(c"reducers"), &raw const components);
        fputs(string::c_str(t.live()), *stderr.p());
    }
    log(
        LogLevel::Info,
        LOG.p() as *const i8,
        c"%zu -> %zu nodes (%.1f%%), %d tests (%d accepted, %d syntax-rejected) in %.1f s%s; property %s on the result"
            .as_ptr(),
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
            if result.budget_exhausted { c" (budget exhausted)".as_ptr() } else { rt::EMPTY.as_ptr() },
            if holds { c"HOLDS".as_ptr() } else { c"DOES NOT HOLD".as_ptr() }
        ),
    );
    if holds { EXIT_OK } else { EXIT_FAILURE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_5 {
    pub prelude: *mut string,
    pub runner: *mut unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
}

impl RunClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        candidate: *const string,
        execution: *mut Execution,
        timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(string);
        {
            rt::temp!(t, string);
            if string::empty((*this).prelude) {
                script = string::new_copy(candidate);
            } else {
                add_copy_copy_str(t.p(), (*this).prelude, c"\n".as_ptr());
                add_copy(&raw mut script, t.live(), candidate);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::scoped!(string, exec_error = string::new());
        if !ScriptRunner::run_without_evaluation(
            (*(*this).runner).arrow(),
            string::to_string_view(&raw const script),
            timeout_us,
            execution,
            &raw mut exec_error,
        ) {
            redline_warn!(LOG.p() as *const i8, c"execution failed: %s".as_ptr(), string::c_str(&raw const exec_error));
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_2 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
    pub runner: *mut unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
    pub edges: *mut vector<u32, allocator<u32>>,
}

impl RunClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        RunClosure_5::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && Execution::succeeded(&raw const execution)
            && CoverageMap::all_edges_set(ScriptRunner::coverage((*(*this).runner).arrow()), (*this).edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_4 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
}

impl RunClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        RunClosure_5::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && Execution::crashed(&raw const execution)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure {
    pub signature: string,
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
}

impl RunClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            signature: string::new_copy(&raw const (*other).signature),
            execute: (*other).execute,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            signature: string::new_move(&raw mut (*other).signature),
            execute: (*other).execute,
            probe_timeout_us: (*other).probe_timeout_us,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        {
            rt::temp!(t, string);
            RunClosure_5::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
                && matches!(execution.outcome, Outcome::Failed)
                && eq(
                    {
                        Execution::exception_signature(t.p(), &raw const execution);
                        t.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).signature); }
}

impl rt::Destroy for RunClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunClosure) { RunClosure::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_3 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
    pub first: *mut Execution,
    pub expected_output: *mut string,
}

impl RunClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        RunClosure_5::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && execution.outcome == (*(*this).first).outcome
            && eq(&raw const execution.stdout_output, (*this).expected_output)
    }
}

rt::forward!(RunClosure_2 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(RunClosure_4 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(RunClosure as NewWithZone<*const RunClosure, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(RunClosure as NewMoveReduceClosure: new_move(other: *mut Self) -> Self = Self::new_move);
rt::forward!(RunClosure as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);
rt::forward!(RunClosure as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(RunClosure_3 as CallWithSeed<*const string, bool, 0, 0>: call(this: *const Self, candidate: *const string) -> bool = Self::call);

pub static MINIMIZE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"minimize".as_ptr(),
    summary: c"Minimize a program while an oracle (edges, crash, fail, output) holds".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run),
});
