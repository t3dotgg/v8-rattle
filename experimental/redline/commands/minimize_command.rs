// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/minimize_command.cc

use crate::experimental::redline::base::file_util::{ReadFileToString, WriteStringToFile};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::base::v8_runtime::{InitializeV8, SyntaxChecker};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::core_::component::{Component, FormatStatsTable};
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::engine::prelude::DefaultPrelude;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, outcome};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions, Reducer};
use crate::imports::{fputs, stderr};
use crate::lib::__algorithm::set_difference::set_difference_99f2;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_ScriptRunner};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_BigO, vector_JsType, vector_Reducer_ptr, vector_const_Component_ptr, vector_string,
    vector_unique_ptr_Reducer,
};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;

// redline minimize: run the minimizer (or single reducers) on a program
// against a chosen oracle, outside of a fuzzing session.

pub static kLog: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"minimize"));

pub static kUsage: rt::Const<[i8; 1626]> = rt::Const::new(rt::chars(b"usage: redline minimize --d8=PATH [options] FILE.js\n\nMinimizes FILE.js while an oracle keeps holding, and prints the result\n(or writes it with --out=FILE). Oracles:\n  --oracle=edges      (default) the edges the program reaches on its\n                      first run and that survive --reruns re-executions\n                      must still be reached, by a successful execution.\n                      With --baseline=FILE,... only the edges that none\n                      of the baseline programs reach count (this is what\n                      the fuzzer preserves: the edges new w.r.t. the\n                      parent)\n  --oracle=crash      the program must still crash\n  --oracle=fail       the program must still fail (uncaught exception)\n  --oracle=output     stdout of the program must stay identical\n\noptions:\n  --baseline=FILE,... programs whose edges are subtracted (edges oracle)\n  --reducer=NAME,...  run only these reducers, in this order (see --list)\n  --max-tests=N       oracle executions (default 300)\n  --max-time-ms=N     wall-clock bound (default 30000)\n  --reruns=N          re-runs to settle the edge set (default 2)\n  --probe-timeout-ms=N  timeout for the reduced candidates (default:\n                      5x the program's run time + 20 ms, at least 50 ms;\n                      a reduction can create an endless loop)\n  --prelude=FILE|none JS prepended at execution time (default: the\n                      mjsunit shim)\n  --out=FILE          write the result to FILE instead of stdout\n  --list              list the reducers and exit\n  --v8-flags=\"...\"    flags for the in-process V8 syntax oracle\n\n"));

pub unsafe fn Run(flags: *const Flags) -> i32 {
    rt::local!(minimizer, Minimizer);
    Minimizer::ctor(minimizer, MinimizerOptions::new());
    let _minimizer = rt::guard(minimizer);
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"list".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        rt::printf(c"reducers (default order):\n".as_ptr(), rt::va!());
        let range_1 = Minimizer::reducers(minimizer);
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(range_1).__i_,
            vector_unique_ptr_Reducer::end_const(range_1).__i_,
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::printf(
                    c"  %-12s %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(
                            (*reducer).op_arrow() as *const Component
                        )),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(
                                t_1.p(),
                                {
                                    let this_2 = (*reducer).op_arrow() as *const Reducer;
                                    Reducer::description(this_2)
                                },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_1.live()
                        })
                    ),
                );
            }
        }
        return kExitOk;
    }
    if vector_string::size(Flags::positional(flags)) != 1 {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    let path = vector_string::op_index_const(Flags::positional(flags), 0);
    rt::local!(source, basic_string<i8>);
    <basic_string<i8>>::ctor(source);
    let _source = rt::guard(source);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !ReadFileToString(path, source, error) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    rt::local!(lineage, Lineage);
    Lineage::ctor(lineage);
    let _lineage = rt::guard(lineage);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"import".as_ptr());
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, path);
    let mut program: shared_ptr<Program> = {
        rt::temp!(t_3, Lineage);
        Program::Parse(
            <basic_string<i8>>::to_string_view(source),
            {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_3.p(), lineage);
                t_3.live()
            },
            error,
        )
    };
    let _program = rt::guard(&raw mut program);
    if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s: %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                <basic_string<i8>>::__Cr_c_str_const_e0295(error)
            ),
        );
        return kExitFailure;
    }
    let mut reducers = vector_Reducer_ptr::new();
    let _reducers = rt::guard(&raw mut reducers);
    {
        rt::local!(range_2, vector_string);
        Flags::GetList(
            range_2,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reducer".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            b',' as i8,
        );
        let _range_2 = rt::guard(range_2);
        for name in rt::each(vector_string::begin(range_2).__i_, vector_string::end(range_2).__i_) {
            let reducer = Minimizer::Find(minimizer, <basic_string<i8>>::to_string_view(name));
            if reducer.is_null() {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"unknown reducer '%s' (see --list)".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name)),
                );
                return kExitUsage;
            }
            vector_Reducer_ptr::__Cr_push_back_T_7444b(&raw mut reducers, reducer);
        }
    }
    if vector_Reducer_ptr::empty(&raw const reducers) {
        let range_3 = Minimizer::reducers(minimizer);
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(range_3).__i_,
            vector_unique_ptr_Reducer::end_const(range_3).__i_,
        ) {
            vector_Reducer_ptr::__Cr_push_back_T_780bf(&raw mut reducers, (*reducer).get());
        }
    }
    let mut options = MinimizerOptions::new();
    options.max_tests = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-tests".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        options.max_tests as isize,
    ) as i32;
    options.max_time_ms = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-time-ms".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        options.max_time_ms as isize,
    ) as usize;
    rt::local!(configured, Minimizer);
    Minimizer::ctor(configured, options);
    let _configured = rt::guard(configured);
    // Use the reducers of `minimizer` (which carry the stats) with the
    // configured budget.
    rt::local!(oracle_name, basic_string<i8>);
    {
        rt::temp!(t_4, basic_string<i8>);
        Flags::GetString(
            oracle_name,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"oracle".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"edges".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
    }
    let _oracle_name = rt::guard(oracle_name);
    rt::local!(prelude, basic_string<i8>);
    <basic_string<i8>>::ctor(prelude);
    let _prelude = rt::guard(prelude);
    rt::local!(prelude_flag, basic_string<i8>);
    {
        rt::temp!(t_5, basic_string<i8>);
        Flags::GetString(
            prelude_flag,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prelude".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
        );
    }
    let _prelude_flag = rt::guard(prelude_flag);
    if <basic_string<i8>>::__Cr_empty_const_672c8(prelude_flag) {
        {
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_6.p(), DefaultPrelude(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(prelude, t_6.live());
        }
    } else if !op_eq_i8_char_traits_i8_allocator_i8(prelude_flag, c"none".as_ptr())
        && !ReadFileToString(prelude_flag, prelude, error)
    {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    if {
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        Flags::GetString(
            t_7.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8-flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_8.live()
            },
        );
        !InitializeV8(t_7.live(), error)
    } {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    rt::local!(checker, SyntaxChecker);
    SyntaxChecker::ctor(checker);
    let _checker = rt::guard(checker);
    rt::local!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    if !TargetOptions::FromFlags(flags, target, error) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitUsage;
    }
    let mut runner = ScriptRunner::Create(target, 0, error);
    let _runner = rt::guard(&raw mut runner);
    if op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(runner, std::ptr::null_mut::<rt::c_void>())
        || !ScriptRunner::Initialize(runner.op_arrow(), error)
    {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    let mut execute = Run_Lambda_149 { prelude, runner: &raw mut runner };
    let execute_full = Run_Lambda_161 { execute: &raw mut execute, target };
    // Establish the property on the original program.
    rt::local!(first, Execution);
    Execution::ctor(first);
    let _first = rt::guard(first);
    if !Run_Lambda_161::call(&raw const execute_full, Program::source(program.op_arrow()), first) {
        return kExitFailure;
    }
    let mut probe_timeout_us = (Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probe-timeout-ms".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
        0,
    ) as usize)
        .wrapping_mul(1000);
    if probe_timeout_us == 0 {
        probe_timeout_us = 5usize.wrapping_mul((*first).exec_time_us).wrapping_add(20_000).max(50_000);
    }
    probe_timeout_us = probe_timeout_us.min((*target).timeout_us);
    let mut edges = vector_BigO::new();
    let _edges = rt::guard(&raw mut edges);
    rt::local!(expected_output, basic_string<i8>);
    <basic_string<i8>>::ctor(expected_output);
    let _expected_output = rt::guard(expected_output);
    let mut oracle = <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_new_5d296();
    let _oracle = rt::guard(&raw mut oracle);
    if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"edges".as_ptr()) {
        if !Execution::succeeded(first) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"the program does not run successfully (outcome %s); use --oracle=crash/fail".as_ptr(),
                rt::va!(if Execution::crashed(first) {
                    c"crashed".as_ptr()
                } else if Execution::timed_out(first) {
                    c"timed out".as_ptr()
                } else {
                    c"failed".as_ptr()
                }),
            );
            return kExitFailure;
        }
        {
            rt::temp!(t_9, vector_BigO);
            CoverageMap::CurrentEdges(t_9.p(), ScriptRunner::coverage(runner.op_arrow()));
            vector_BigO::__Cr_op_assign_T_3184f(&raw mut edges, t_9.live());
        }
        let reruns = Flags::GetInt(
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reruns".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            2,
        ) as i32;
        for i in 0..reruns {
            rt::local!(again, Execution);
            Execution::ctor(again);
            let _again = rt::guard(again);
            if !Run_Lambda_161::call(&raw const execute_full, Program::source(program.op_arrow()), again)
                || !Execution::succeeded(again)
            {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"the program is not deterministic (re-run %d did not succeed)".as_ptr(),
                    rt::va!(i.wrapping_add(1)),
                );
                return kExitFailure;
            }
            rt::local!(missing, vector_BigO);
            CoverageMap::MissingEdges(missing, ScriptRunner::coverage(runner.op_arrow()), &raw const edges);
            let _missing = rt::guard(missing);
            if !vector_BigO::empty(missing) {
                let mut kept = vector_BigO::new();
                let _kept = rt::guard(&raw mut kept);
                set_difference_99f2(
                    vector_BigO::begin(&raw mut edges),
                    vector_BigO::end(&raw mut edges),
                    vector_BigO::begin(missing),
                    vector_BigO::end(missing),
                    back_inserter::<vector_BigO>(&raw mut kept),
                );
                vector_BigO::swap(&raw mut edges, &raw mut kept);
            }
        }
        let settled = vector_BigO::size(&raw const edges);
        // Subtract everything the baseline programs reach in any of their runs.
        rt::local!(baselines, vector_string);
        Flags::GetList(
            baselines,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"baseline".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            b',' as i8,
        );
        let _baselines = rt::guard(baselines);
        if !vector_string::empty(baselines) {
            rt::local!(seen, vector_JsType);
            vector_JsType::__Cr_ctor_usize_T_653eb(
                seen,
                CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow())).wrapping_add(1) as usize,
                &0,
            );
            let _seen = rt::guard(seen);
            for baseline_path in rt::each(vector_string::begin(baselines).__i_, vector_string::end(baselines).__i_) {
                rt::local!(baseline, basic_string<i8>);
                <basic_string<i8>>::ctor(baseline);
                let _baseline = rt::guard(baseline);
                if !ReadFileToString(baseline_path, baseline, error) {
                    Log(
                        log_level::kError,
                        kLog.p() as *const i8,
                        c"%s".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                    );
                    return kExitFailure;
                }
                let mut i: i32 = 0;
                while i <= reruns {
                    {
                        rt::local!(run, Execution);
                        Execution::ctor(run);
                        let _run = rt::guard(run);
                        if !Run_Lambda_161::call(&raw const execute_full, baseline, run) {
                            return kExitFailure;
                        }
                        {
                            rt::local!(range_5, vector_BigO);
                            CoverageMap::CurrentEdges(range_5, ScriptRunner::coverage(runner.op_arrow()));
                            let _range_5 = rt::guard(range_5);
                            for edge in rt::values(vector_BigO::begin(range_5).__i_, vector_BigO::end(range_5).__i_) {
                                if (edge as usize) < vector_JsType::size(seen) {
                                    *vector_JsType::op_index(seen, edge as usize) = 1;
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            let mut remaining = vector_BigO::new();
            let _remaining = rt::guard(&raw mut remaining);
            for edge in rt::values(vector_BigO::begin(&raw mut edges).__i_, vector_BigO::end(&raw mut edges).__i_) {
                if edge as usize >= vector_JsType::size(seen) || *vector_JsType::op_index(seen, edge as usize) == 0 {
                    vector_BigO::__Cr_push_back_T_7444b(&raw mut remaining, edge);
                }
            }
            vector_BigO::swap(&raw mut edges, &raw mut remaining);
            if vector_BigO::empty(&raw const edges) {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"the program reaches no edge beyond the %zu baseline program(s)".as_ptr(),
                    rt::va!(vector_string::size(baselines)),
                );
                return kExitFailure;
            }
        }
        Log(
            log_level::kInfo,
            kLog.p() as *const i8,
            c"preserving %zu edges (%zu settled over %d re-runs%s); probe timeout %llu ms".as_ptr(),
            rt::va!(
                vector_BigO::size(&raw const edges),
                settled,
                reruns,
                if vector_string::empty(baselines) { rt::EMPTY.as_ptr() } else { c", minus the baseline".as_ptr() },
                (probe_timeout_us / 1000) as u64
            ),
        );
        <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_3e1bf(
            &raw mut oracle,
            &mut Run_Lambda_254 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                runner: &raw mut runner,
                edges: &raw mut edges,
            },
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"crash".as_ptr()) {
        if !Execution::crashed(first) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"the program does not crash (exit code %d)".as_ptr(),
                rt::va!((*first).exit_code),
            );
            return kExitFailure;
        }
        <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_56900(
            &raw mut oracle,
            &mut Run_Lambda_265 { execute: &raw mut execute, probe_timeout_us: &raw mut probe_timeout_us },
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"fail".as_ptr()) {
        if (*first).outcome != outcome::kFailed {
            Log(log_level::kError, kLog.p() as *const i8, c"the program does not fail".as_ptr(), rt::va!());
            return kExitFailure;
        }
        rt::local!(signature, basic_string<i8>);
        Execution::ExceptionSignature(signature, first);
        let _signature = rt::guard(signature);
        if <basic_string<i8>>::__Cr_empty_const_672c8(signature) {
            Log(
                log_level::kInfo,
                kLog.p() as *const i8,
                c"preserving the failure (no exception message captured)".as_ptr(),
                rt::va!(),
            );
        } else {
            Log(
                log_level::kInfo,
                kLog.p() as *const i8,
                c"preserving the failure `%s`".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(signature)),
            );
        }
        {
            rt::temp!(t_10, Run_Lambda_282);
            let v_11 = t_10.p();
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_11).signature, signature);
            (*v_11).execute = &raw mut execute;
            (*v_11).probe_timeout_us = &raw mut probe_timeout_us;
            <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_68b21(
                &raw mut oracle,
                t_10.live(),
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(oracle_name, c"output".as_ptr()) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(expected_output, &raw const (*first).stdout_output);
        <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_1687d(
            &raw mut oracle,
            &mut Run_Lambda_290 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                first,
                expected_output,
            },
        );
    } else {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"unknown oracle '%s'".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(oracle_name)),
        );
        return kExitUsage;
    }
    let mut tree = Program::CopyTree(program.op_arrow());
    let _tree = rt::guard(&raw mut tree);
    let result = Minimizer::MinimizeWith(configured, &raw const reducers, tree.get(), &raw const oracle, checker);
    rt::local!(minimized, basic_string<i8>);
    Print(minimized, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
    let _minimized = rt::guard(minimized);
    // Verify the result once more (a few attempts: the target is not fully
    // deterministic, see the fuzzer's determinism check).
    let mut holds = false;
    let mut attempt: i32 = 0;
    while attempt < 3 && !holds {
        holds = <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_call_T_const_a7ced(&raw const oracle, minimized);
        attempt = attempt.wrapping_add(1);
    }
    rt::local!(out_path, basic_string<i8>);
    {
        rt::temp!(t_12, basic_string<i8>);
        Flags::GetString(
            out_path,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_12.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            },
        );
    }
    let _out_path = rt::guard(out_path);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(out_path) {
        if !WriteStringToFile(out_path, <basic_string<i8>>::to_string_view(minimized), error) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return kExitFailure;
        }
    } else {
        rt::printf(c"%s\n".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(minimized)));
    }
    let mut components = vector_const_Component_ptr::new();
    let _components = rt::guard(&raw mut components);
    vector_const_Component_ptr::__Cr_reserve_usize_4df19(
        &raw mut components,
        vector_Reducer_ptr::size(&raw const reducers),
    );
    for reducer in
        rt::values(vector_Reducer_ptr::begin(&raw mut reducers).__i_, vector_Reducer_ptr::end(&raw mut reducers).__i_)
    {
        vector_const_Component_ptr::__Cr_push_back_T_780bf(&raw mut components, reducer as *const Component);
    }
    {
        rt::temp!(t_13, basic_string<i8>);
        FormatStatsTable(
            t_13.p(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reducers".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw const components,
        );
        fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_13.live()), *stderr.p());
    }
    Log(
        log_level::kInfo,
        kLog.p() as *const i8,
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
    if holds { kExitOk } else { kExitFailure }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_149 {
    pub prelude: *mut basic_string<i8>,
    pub runner: *mut unique_ptr_ScriptRunner,
}

impl Run_Lambda_149 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        candidate: *const basic_string<i8>,
        execution: *mut Execution,
        timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            if <basic_string<i8>>::__Cr_empty_const_672c8((*this).prelude) {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut script, candidate);
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), (*this).prelude, c"\n".as_ptr());
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    &raw mut script,
                    t_1.live(),
                    candidate,
                );
            }
        }
        let _script = rt::guard(&raw mut script);
        rt::local!(exec_error, basic_string<i8>);
        <basic_string<i8>>::ctor(exec_error);
        let _exec_error = rt::guard(exec_error);
        if !ScriptRunner::RunWithoutEvaluation(
            (*(*this).runner).op_arrow(),
            <basic_string<i8>>::to_string_view(&raw const script),
            timeout_us,
            execution,
            exec_error,
        ) {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"execution failed: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(exec_error)),
            );
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_161 {
    pub execute: *mut Run_Lambda_149,
    pub target: *mut TargetOptions,
}

impl Run_Lambda_161 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>, execution: *mut Execution) -> bool {
        Run_Lambda_149::call((*this).execute, candidate, execution, (*(*this).target).timeout_us)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_254 {
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
    pub runner: *mut unique_ptr_ScriptRunner,
    pub edges: *mut vector_BigO,
}

impl Run_Lambda_254 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        Run_Lambda_149::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && Execution::succeeded(execution)
            && CoverageMap::AllEdgesSet(ScriptRunner::coverage((*(*this).runner).op_arrow()), (*this).edges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_265 {
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
}

impl Run_Lambda_265 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        Run_Lambda_149::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && Execution::crashed(execution)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_282 {
    pub signature: basic_string<i8>,
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
}

impl rt::Destroy for Run_Lambda_282 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Run_Lambda_282) { Run_Lambda_282::dtor(this) }
}

impl Run_Lambda_282 {
    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_ff48b(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).signature, &raw const (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_0a12d(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).signature, &raw mut (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        {
            rt::temp!(t_1, basic_string<i8>);
            Run_Lambda_149::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
                && (*execution).outcome == outcome::kFailed
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        Execution::ExceptionSignature(t_1.p(), execution);
                        t_1.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).signature); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_290 {
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
    pub first: *mut Execution,
    pub expected_output: *mut basic_string<i8>,
}

impl Run_Lambda_290 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        Run_Lambda_149::call((*this).execute, candidate, execution, *(*this).probe_timeout_us)
            && (*execution).outcome == (*(*this).first).outcome
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*execution).stdout_output,
                (*this).expected_output,
            )
    }
}

pub static kMinimizeCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"minimize".as_ptr(),
    summary: c"Minimize a program while an oracle (edges, crash, fail, output) holds".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(Run),
});
