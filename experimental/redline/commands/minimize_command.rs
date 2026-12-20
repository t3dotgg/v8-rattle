// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/minimize_command.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::stderr;
use crate::lib::functional::function_3;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, eq_x, shared_ptr};
use crate::lib::string::{CharTraitsI8, add_move, add_str_string, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU32Allocator, VectorWasmType};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::file_util::{read_file_to_string, write_string_to_file};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::flags::Flags;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, redline_warn};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm::set_difference;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::{Component, format_stats_table};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::{Lineage, Program};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::prelude::default_prelude;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::CoverageMap;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::execution::{Execution, Outcome};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::runner::ScriptRunner;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::target_options::TargetOptions;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::{Minimizer, Reducer};
#[cfg(feature = "redline")]
use crate::lib::memory::{UniquePtrScriptRunner, UniquePtrTree};
#[cfg(feature = "redline")]
use crate::lib::vector::{VectorComponent, VectorReducerPtrAllocator, VectorReducerUniquePtrAllocator};
#[cfg(feature = "v8")]
use crate::experimental::redline::minimizer::minimizer::MinimizerOptions;
#[cfg(feature = "v8")]
use crate::imports::fputs;

// redline minimize: run the minimizer (or single reducers) on a program
// against a chosen oracle, outside of a fuzzing session.

pub static LOG: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"minimize"));

pub static USAGE: rt::Const<[i8; 1626]> = rt::Const::new(rt::chars(b"usage: redline minimize --d8=PATH [options] FILE.js\n\nMinimizes FILE.js while an oracle keeps holding, and prints the result\n(or writes it with --out=FILE). Oracles:\n  --oracle=edges      (default) the edges the program reaches on its\n                      first run and that survive --reruns re-executions\n                      must still be reached, by a successful execution.\n                      With --baseline=FILE,... only the edges that none\n                      of the baseline programs reach count (this is what\n                      the fuzzer preserves: the edges new w.r.t. the\n                      parent)\n  --oracle=crash      the program must still crash\n  --oracle=fail       the program must still fail (uncaught exception)\n  --oracle=output     stdout of the program must stay identical\n\noptions:\n  --baseline=FILE,... programs whose edges are subtracted (edges oracle)\n  --reducer=NAME,...  run only these reducers, in this order (see --list)\n  --max-tests=N       oracle executions (default 300)\n  --max-time-ms=N     wall-clock bound (default 30000)\n  --reruns=N          re-runs to settle the edge set (default 2)\n  --probe-timeout-ms=N  timeout for the reduced candidates (default:\n                      5x the program's run time + 20 ms, at least 50 ms;\n                      a reduction can create an endless loop)\n  --prelude=FILE|none JS prepended at execution time (default: the\n                      mjsunit shim)\n  --out=FILE          write the result to FILE instead of stdout\n  --list              list the reducers and exit\n  --v8-flags=\"...\"    flags for the in-process V8 syntax oracle\n\n"));

#[cfg(feature = "redline")]
pub unsafe fn run(flags: *const Flags) -> i32 {
    rt::object!(minimizer = Minimizer::construct(MinimizerOptions::new()));
    if Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"list".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        false,
    ) {
        rt::printf(c"reducers (default order):\n".as_ptr(), rt::va!());
        let range = Minimizer::reducers(minimizer);
        for reducer in rt::each(
            VectorReducerUniquePtrAllocator::begin_const(range).__i,
            VectorReducerUniquePtrAllocator::end_const(range).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"  %-12s %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(Component::name((*reducer).arrow() as *const Component)),
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::construct_with_t(
                                t.p(),
                                {
                                    let object = (*reducer).arrow() as *const Reducer;
                                    Reducer::description(object)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        })
                    ),
                );
            }
        }
        return EXIT_OK;
    }
    if VectorStringAllocator::size(Flags::positional(flags)) != 1 {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    let path = VectorStringAllocator::index_const(Flags::positional(flags), 0);
    rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !read_file_to_string(path, source, error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::object!(lineage = Lineage::construct());
    <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"import".as_ptr());
    <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, path);
    rt::scoped!(
        shared_ptr<Program>,
        program = {
            rt::temp!(t, Lineage);
            Program::parse(
                <basic_string<i8>>::to_string_view(source),
                {
                    Lineage::construct_copy(t.p(), lineage);
                    t.live()
                },
                error,
            )
        }
    );
    if eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        log(
            LogLevel::Error,
            LOG.p() as *const i8,
            c"%s: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(path), <basic_string<i8>>::c_str(error)),
        );
        return EXIT_FAILURE;
    }
    rt::scoped!(VectorReducerPtrAllocator, reducers = VectorReducerPtrAllocator::new());
    {
        rt::object!(
            VectorStringAllocator,
            range = Flags::get_list(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reducer".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData
                },
                b',' as i8
            )
        );
        for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
            let reducer = Minimizer::find(minimizer, <basic_string<i8>>::to_string_view(name));
            if reducer.is_null() {
                redline_error!(
                    LOG.p() as *const i8,
                    c"unknown reducer '%s' (see --list)".as_ptr(),
                    <basic_string<i8>>::c_str(name)
                );
                return EXIT_USAGE;
            }
            VectorReducerPtrAllocator::push_back(&raw mut reducers, reducer);
        }
    }
    if VectorReducerPtrAllocator::empty(&raw const reducers) {
        let range = Minimizer::reducers(minimizer);
        for reducer in rt::each(
            VectorReducerUniquePtrAllocator::begin_const(range).__i,
            VectorReducerUniquePtrAllocator::end_const(range).__i,
        ) {
            VectorReducerPtrAllocator::push_back_move_move(&raw mut reducers, (*reducer).get());
        }
    }
    let mut options = MinimizerOptions::new();
    options.max_tests = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max-tests".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        options.max_tests as isize,
    ) as i32;
    options.max_time_ms = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max-time-ms".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        options.max_time_ms as isize,
    ) as usize;
    rt::object!(configured = Minimizer::construct(options));
    // Use the reducers of `minimizer` (which carry the stats) with the
    // configured budget.
    rt::local!(oracle_name, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            oracle_name,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"oracle".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"edges".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _oracle_name = rt::guard(oracle_name);
    rt::object!(basic_string<i8>, prelude = <basic_string<i8>>::construct());
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            prelude_flag,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prelude".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _prelude_flag = rt::guard(prelude_flag);
    if <basic_string<i8>>::empty(prelude_flag) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(prelude, t.live());
        }
    } else if !eq_str(prelude_flag, c"none".as_ptr()) && !read_file_to_string(prelude_flag, prelude, error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8-flags".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
        );
        !initialize_v8(t_2.live(), error)
    } {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    rt::object!(checker = SyntaxChecker::construct());
    rt::object!(target = TargetOptions::construct());
    if !TargetOptions::from_flags(flags, target, error) {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    rt::scoped!(UniquePtrScriptRunner, runner = ScriptRunner::create(target, 0, error));
    if eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
        || !ScriptRunner::initialize(runner.arrow(), error)
    {
        redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    let mut execute = RunClosure_5 { prelude, runner: &raw mut runner };
    let execute_full = RunClosure_6 { execute: &raw mut execute, target };
    // Establish the property on the original program.
    rt::object!(first = Execution::construct());
    if !RunClosure_6::call(&raw const execute_full, Program::source(program.arrow()), first) {
        return EXIT_FAILURE;
    }
    let mut probe_timeout_us = (Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probe-timeout-ms".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        0,
    ) as usize)
        .wrapping_mul(1000);
    if probe_timeout_us == 0 {
        probe_timeout_us = 5usize.wrapping_mul((*first).exec_time_us).wrapping_add(20_000).max(50_000);
    }
    probe_timeout_us = probe_timeout_us.min((*target).timeout_us);
    rt::scoped!(VectorU32Allocator, edges = VectorU32Allocator::new());
    rt::object!(basic_string<i8>, expected_output = <basic_string<i8>>::construct());
    rt::scoped!(function_3<*const basic_string<i8>>, oracle = <function_3<*const basic_string<i8>>>::new());
    if eq_str(oracle_name, c"edges".as_ptr()) {
        if !Execution::succeeded(first) {
            redline_error!(
                LOG.p() as *const i8,
                c"the program does not run successfully (outcome %s); use --oracle=crash/fail".as_ptr(),
                if Execution::crashed(first) {
                    c"crashed".as_ptr()
                } else if Execution::timed_out(first) {
                    c"timed out".as_ptr()
                } else {
                    c"failed".as_ptr()
                }
            );
            return EXIT_FAILURE;
        }
        {
            rt::temp!(t, VectorU32Allocator);
            CoverageMap::current_edges(t.p(), ScriptRunner::coverage(runner.arrow()));
            VectorU32Allocator::assign_move(&raw mut edges, t.live());
        }
        let reruns = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reruns".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            2,
        ) as i32;
        for i in 0..reruns {
            rt::object!(again = Execution::construct());
            if !RunClosure_6::call(&raw const execute_full, Program::source(program.arrow()), again)
                || !Execution::succeeded(again)
            {
                redline_error!(
                    LOG.p() as *const i8,
                    c"the program is not deterministic (re-run %d did not succeed)".as_ptr(),
                    i + 1
                );
                return EXIT_FAILURE;
            }
            rt::object!(
                VectorU32Allocator,
                missing = CoverageMap::missing_edges(ScriptRunner::coverage(runner.arrow()), &raw const edges)
            );
            if !VectorU32Allocator::empty(missing) {
                rt::scoped!(VectorU32Allocator, kept = VectorU32Allocator::new());
                set_difference(
                    VectorU32Allocator::begin(&raw mut edges),
                    VectorU32Allocator::end(&raw mut edges),
                    VectorU32Allocator::begin(missing),
                    VectorU32Allocator::end(missing),
                    back_inserter::<VectorU32Allocator>(&raw mut kept),
                );
                VectorU32Allocator::swap(&raw mut edges, &raw mut kept);
            }
        }
        let settled = VectorU32Allocator::size(&raw const edges);
        // Subtract everything the baseline programs reach in any of their runs.
        rt::object!(
            VectorStringAllocator,
            baselines = Flags::get_list(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"baseline".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData
                },
                b',' as i8
            )
        );
        if !VectorStringAllocator::empty(baselines) {
            rt::object!(
                seen = VectorWasmType::construct_with_x_2(
                    CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())).wrapping_add(1) as usize,
                    &0
                )
            );
            for baseline_path in
                rt::each(VectorStringAllocator::begin(baselines).__i, VectorStringAllocator::end(baselines).__i)
            {
                rt::object!(basic_string<i8>, baseline = <basic_string<i8>>::construct());
                if !read_file_to_string(baseline_path, baseline, error) {
                    redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
                    return EXIT_FAILURE;
                }
                let mut i: i32 = 0;
                while i <= reruns {
                    {
                        rt::object!(run = Execution::construct());
                        if !RunClosure_6::call(&raw const execute_full, baseline, run) {
                            return EXIT_FAILURE;
                        }
                        {
                            rt::object!(
                                VectorU32Allocator,
                                range = CoverageMap::current_edges(ScriptRunner::coverage(runner.arrow()))
                            );
                            for edge in
                                rt::values(VectorU32Allocator::begin(range).__i, VectorU32Allocator::end(range).__i)
                            {
                                if (edge as usize) < VectorWasmType::size(seen) {
                                    *VectorWasmType::index(seen, edge as usize) = 1;
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            rt::scoped!(VectorU32Allocator, remaining = VectorU32Allocator::new());
            for edge in
                rt::values(VectorU32Allocator::begin(&raw mut edges).__i, VectorU32Allocator::end(&raw mut edges).__i)
            {
                if edge as usize >= VectorWasmType::size(seen) || *VectorWasmType::index(seen, edge as usize) == 0 {
                    VectorU32Allocator::push_back(&raw mut remaining, edge);
                }
            }
            VectorU32Allocator::swap(&raw mut edges, &raw mut remaining);
            if VectorU32Allocator::empty(&raw const edges) {
                redline_error!(
                    LOG.p() as *const i8,
                    c"the program reaches no edge beyond the %zu baseline program(s)".as_ptr(),
                    VectorStringAllocator::size(baselines)
                );
                return EXIT_FAILURE;
            }
        }
        log(
            LogLevel::Info,
            LOG.p() as *const i8,
            c"preserving %zu edges (%zu settled over %d re-runs%s); probe timeout %llu ms".as_ptr(),
            rt::va!(
                VectorU32Allocator::size(&raw const edges),
                settled,
                reruns,
                if VectorStringAllocator::empty(baselines) {
                    rt::EMPTY.as_ptr()
                } else {
                    c", minus the baseline".as_ptr()
                },
                (probe_timeout_us / 1000) as u64
            ),
        );
        <function_3<*const basic_string<i8>>>::assign_move_::<RunClosure_2>(
            &raw mut oracle,
            &mut RunClosure_2 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                runner: &raw mut runner,
                edges: &raw mut edges,
            },
        );
    } else if eq_str(oracle_name, c"crash".as_ptr()) {
        if !Execution::crashed(first) {
            redline_error!(
                LOG.p() as *const i8,
                c"the program does not crash (exit code %d)".as_ptr(),
                (*first).exit_code
            );
            return EXIT_FAILURE;
        }
        <function_3<*const basic_string<i8>>>::assign_move_::<RunClosure_4>(
            &raw mut oracle,
            &mut RunClosure_4 { execute: &raw mut execute, probe_timeout_us: &raw mut probe_timeout_us },
        );
    } else if eq_str(oracle_name, c"fail".as_ptr()) {
        if !matches!((*first).outcome, Outcome::Failed) {
            log(LogLevel::Error, LOG.p() as *const i8, c"the program does not fail".as_ptr(), rt::va!());
            return EXIT_FAILURE;
        }
        rt::object!(basic_string<i8>, signature = Execution::exception_signature(first));
        if <basic_string<i8>>::empty(signature) {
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
                rt::va!(<basic_string<i8>>::c_str(signature)),
            );
        }
        {
            rt::temp!(t, RunClosure);
            let v = t.p();
            <basic_string<i8>>::construct_copy(&raw mut (*v).signature, signature);
            (*v).execute = &raw mut execute;
            (*v).probe_timeout_us = &raw mut probe_timeout_us;
            <function_3<*const basic_string<i8>>>::assign_move__2::<RunClosure>(&raw mut oracle, t.live());
        }
    } else if eq_str(oracle_name, c"output".as_ptr()) {
        <basic_string<i8>>::assign_str_str_2(expected_output, &raw const (*first).stdout_output);
        <function_3<*const basic_string<i8>>>::assign_move_::<RunClosure_3>(
            &raw mut oracle,
            &mut RunClosure_3 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                first,
                expected_output,
            },
        );
    } else {
        redline_error!(LOG.p() as *const i8, c"unknown oracle '%s'".as_ptr(), <basic_string<i8>>::c_str(oracle_name));
        return EXIT_USAGE;
    }
    rt::scoped!(UniquePtrTree, tree = Program::copy_tree(program.arrow()));
    let result = Minimizer::minimize_with(configured, &raw const reducers, tree.get(), &raw const oracle, checker);
    rt::object!(basic_string<i8>, minimized = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new()));
    // Verify the result once more (a few attempts: the target is not fully
    // deterministic, see the fuzzer's determinism check).
    let mut holds = false;
    let mut attempt: i32 = 0;
    while attempt < 3 && !holds {
        holds = <function_3<*const basic_string<i8>>>::call(&raw const oracle, minimized);
        attempt += 1;
    }
    rt::local!(out_path, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            out_path,
            flags,
            basic_string_view::<i8, CharTraitsI8> { __data: c"out".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _out_path = rt::guard(out_path);
    if !<basic_string<i8>>::empty(out_path) {
        if !write_string_to_file(out_path, <basic_string<i8>>::to_string_view(minimized), error) {
            redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return EXIT_FAILURE;
        }
    } else {
        rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(minimized)));
    }
    rt::scoped!(VectorComponent, components = VectorComponent::new());
    VectorComponent::reserve(&raw mut components, VectorReducerPtrAllocator::size(&raw const reducers));
    for reducer in rt::values(
        VectorReducerPtrAllocator::begin(&raw mut reducers).__i,
        VectorReducerPtrAllocator::end(&raw mut reducers).__i,
    ) {
        VectorComponent::push_back_move_move(&raw mut components, reducer as *const Component);
    }
    {
        rt::temp!(t, basic_string<i8>);
        format_stats_table(
            t.p(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reducers".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw const components,
        );
        fputs(<basic_string<i8>>::c_str(t.live()), *stderr.p());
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

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_5 {
    pub prelude: *mut basic_string<i8>,
    pub runner: *mut UniquePtrScriptRunner,
}

#[cfg(feature = "redline")]
impl RunClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        candidate: *const basic_string<i8>,
        execution: *mut Execution,
        timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            if <basic_string<i8>>::empty((*this).prelude) {
                <basic_string<i8>>::construct_copy(&raw mut script, candidate);
            } else {
                add_str_string(t.p(), (*this).prelude, c"\n".as_ptr());
                add_move(&raw mut script, t.live(), candidate);
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::object!(basic_string<i8>, exec_error = <basic_string<i8>>::construct());
        if !ScriptRunner::run_without_evaluation(
            (*(*this).runner).arrow(),
            <basic_string<i8>>::to_string_view(&raw const script),
            timeout_us,
            execution,
            exec_error,
        ) {
            redline_warn!(
                LOG.p() as *const i8,
                c"execution failed: %s".as_ptr(),
                <basic_string<i8>>::c_str(exec_error)
            );
            return false;
        }
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_6 {
    pub execute: *mut RunClosure_5,
    pub target: *mut TargetOptions,
}

#[cfg(feature = "redline")]
impl RunClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>, execution: *mut Execution) -> bool {
        RunClosure_5::call((*this).execute, candidate, execution, (*(*this).target).timeout_us)
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_2 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
    pub runner: *mut UniquePtrScriptRunner,
    pub edges: *mut VectorU32Allocator,
}

#[cfg(feature = "redline")]
impl RunClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(execution = Execution::construct());
        RunClosure_5::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && Execution::succeeded(execution)
            && CoverageMap::all_edges_set(ScriptRunner::coverage((*(*this).runner).arrow()), (*this).edges)
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_4 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
}

#[cfg(feature = "redline")]
impl RunClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(execution = Execution::construct());
        RunClosure_5::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && Execution::crashed(execution)
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure {
    pub signature: basic_string<i8>,
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
}

#[cfg(feature = "redline")]
impl RunClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).signature, &raw const (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).signature, &raw mut (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(execution = Execution::construct());
        {
            rt::temp!(t, basic_string<i8>);
            RunClosure_5::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
                && matches!((*execution).outcome, Outcome::Failed)
                && eq(
                    {
                        Execution::exception_signature(t.p(), execution);
                        t.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).signature); }
}

#[cfg(feature = "redline")]
impl rt::Destroy for RunClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunClosure) { RunClosure::destroy(this) }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunClosure_3 {
    pub execute: *mut RunClosure_5,
    pub probe_timeout_us: *mut usize,
    pub first: *mut Execution,
    pub expected_output: *mut basic_string<i8>,
}

#[cfg(feature = "redline")]
impl RunClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::object!(execution = Execution::construct());
        RunClosure_5::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && (*execution).outcome == (*(*this).first).outcome
            && eq(&raw const (*execution).stdout_output, (*this).expected_output)
    }
}

pub trait Call<T, U, const N: usize, V, const M: i32>: Sized {
    unsafe fn call(this: *const Self, seed: T) -> U;
}

#[cfg(feature = "redline")]
impl Call<*const basic_string<i8>, bool, 0, (), 0> for RunClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        RunClosure_2::call(this, candidate)
    }
}

#[cfg(feature = "redline")]
impl Call<*const basic_string<i8>, bool, 0, (), 0> for RunClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        RunClosure_4::call(this, candidate)
    }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

#[cfg(feature = "redline")]
impl ConstructCopy for RunClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { RunClosure::construct_copy(this, p1) }
}

#[cfg(feature = "redline")]
impl ConstructMove for RunClosure {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { RunClosure::construct_move(this, p1) }
}

#[cfg(feature = "redline")]
impl Call<*const basic_string<i8>, bool, 0, (), 0> for RunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool { RunClosure::call(this, candidate) }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for RunClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RunClosure::destroy(this) }
}

#[cfg(feature = "redline")]
impl Call<*const basic_string<i8>, bool, 0, (), 0> for RunClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        RunClosure_3::call(this, candidate)
    }
}

#[cfg(feature = "redline")]
pub static MINIMIZE_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"minimize".as_ptr(),
    summary: c"Minimize a program while an oracle (edges, crash, fail, output) holds".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run),
});
