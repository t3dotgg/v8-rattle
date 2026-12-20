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
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_59488;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{op_eq_Program, shared_ptr_Program};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{op_eq_ScriptRunner_0dd2, unique_ptr_ScriptRunner};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Reducer_ptr, vector_const_Component_ptr, vector_unique_ptr_Reducer,
};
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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_u32;
use crate::src::copies::lib::__vector::vector::{vector_u32, vector_u8};

pub static kLog: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"minimize"));

pub static kUsage: rt::Const<[i8; 1626]> = rt::Const::new(rt::chars(b"usage: redline minimize --d8=PATH [options] FILE.js\n\nMinimizes FILE.js while an oracle keeps holding, and prints the result\n(or writes it with --out=FILE). Oracles:\n  --oracle=edges      (default) the edges the program reaches on its\n                      first run and that survive --reruns re-executions\n                      must still be reached, by a successful execution.\n                      With --baseline=FILE,... only the edges that none\n                      of the baseline programs reach count (this is what\n                      the fuzzer preserves: the edges new w.r.t. the\n                      parent)\n  --oracle=crash      the program must still crash\n  --oracle=fail       the program must still fail (uncaught exception)\n  --oracle=output     stdout of the program must stay identical\n\noptions:\n  --baseline=FILE,... programs whose edges are subtracted (edges oracle)\n  --reducer=NAME,...  run only these reducers, in this order (see --list)\n  --max-tests=N       oracle executions (default 300)\n  --max-time-ms=N     wall-clock bound (default 30000)\n  --reruns=N          re-runs to settle the edge set (default 2)\n  --probe-timeout-ms=N  timeout for the reduced candidates (default:\n                      5x the program's run time + 20 ms, at least 50 ms;\n                      a reduction can create an endless loop)\n  --prelude=FILE|none JS prepended at execution time (default: the\n                      mjsunit shim)\n  --out=FILE          write the result to FILE instead of stdout\n  --list              list the reducers and exit\n  --v8-flags=\"...\"    flags for the in-process V8 syntax oracle\n\n"));

pub unsafe fn Run(flags: *const Flags) -> i32 {
    let mut minimizer = rt::room!(Minimizer);
    Minimizer::ctor(&raw mut minimizer, MinimizerOptions::new());
    let _minimizer = rt::guard(&raw mut minimizer);
    if Flags::GetBool(flags, string_view { __data_: c"list".as_ptr(), __size_: 4 }, false) {
        rt::printf(c"reducers (default order):\n".as_ptr(), rt::va!());
        let range_1: *const vector_unique_ptr_Reducer = Minimizer::reducers(&raw const minimizer);
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(range_1).__i_,
            vector_unique_ptr_Reducer::end_const(range_1).__i_,
        ) {
            {
                rt::temp!(t_1, string);
                rt::printf(
                    c"  %-12s %s\n".as_ptr(),
                    rt::va!(
                        string::c_str(Component::name((*reducer).op_arrow() as *const Component)),
                        string::c_str({
                            string::ctor_string_view_0(
                                t_1.p(),
                                {
                                    let this_2 = (*reducer).op_arrow() as *const Reducer;
                                    Reducer::description(this_2)
                                },
                                rt::zeroed!(allocator_i8),
                            );
                            t_1.live()
                        })
                    ),
                )
            };
        }
        return kExitOk;
    }
    if vector_string::__Cr_size_const_b1cb9(Flags::positional(flags)) != 1 {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    let path: *const string = vector_string::__Cr_op_index_usize_const_b1690(Flags::positional(flags), 0);
    let mut source = rt::room!(string);
    string::ctor(&raw mut source);
    let _source = rt::guard(&raw mut source);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if !ReadFileToString(path, &raw mut source, &raw mut error) {
        Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitFailure;
    }
    let mut lineage = rt::room!(Lineage);
    Lineage::ctor(&raw mut lineage);
    let _lineage = rt::guard(&raw mut lineage);
    string::op_assign_i8_ptr(&raw mut lineage.origin, c"import".as_ptr());
    string::__Cr_op_assign_string_ref_d0e05(&raw mut lineage.detail, path);
    let mut program: shared_ptr_Program = {
        rt::temp!(t_3, Lineage);
        Program::Parse(
            string::to_string_view(&raw const source),
            {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_3.p(), &raw const lineage);
                t_3.live()
            },
            &raw mut error,
        )
    };
    let _program = rt::guard(&raw mut program);
    if op_eq_Program(program, std::ptr::null_mut::<rt::c_void>()) {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"%s: %s".as_ptr(),
            rt::va!(string::c_str(path), string::c_str(&raw const error)),
        );
        return kExitFailure;
    }
    let mut reducers = vector_Reducer_ptr::new();
    let _reducers = rt::guard(&raw mut reducers);
    {
        let mut range_2 = rt::room!(vector_string);
        Flags::GetList(&raw mut range_2, flags, string_view { __data_: c"reducer".as_ptr(), __size_: 7 }, b',' as i8);
        let ___range2 = rt::guard(&raw mut range_2);
        for name in rt::each(
            vector_string::__Cr_begin_03773(&raw mut range_2).__i_,
            vector_string::__Cr_end_a9b74(&raw mut range_2).__i_,
        ) {
            let reducer = Minimizer::Find(&raw const minimizer, string::to_string_view(name));
            if reducer.is_null() {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"unknown reducer '%s' (see --list)".as_ptr(),
                    rt::va!(string::c_str(name)),
                );
                return kExitUsage;
            }
            vector_Reducer_ptr::__Cr_push_back_Reducer_ptr_ref_fdece(&raw mut reducers, &raw const reducer);
        }
    }
    if vector_Reducer_ptr::empty(&raw const reducers) {
        let range_3: *const vector_unique_ptr_Reducer = Minimizer::reducers(&raw const minimizer);
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(range_3).__i_,
            vector_unique_ptr_Reducer::end_const(range_3).__i_,
        ) {
            vector_Reducer_ptr::__Cr_push_back_Reducer_ptr_ref_9a472(&raw mut reducers, &mut (*reducer).get());
        }
    }
    let mut options = MinimizerOptions::new();
    options.max_tests =
        Flags::GetInt(flags, string_view { __data_: c"max-tests".as_ptr(), __size_: 9 }, options.max_tests as isize)
            as i32;
    options.max_time_ms = Flags::GetInt(
        flags,
        string_view { __data_: c"max-time-ms".as_ptr(), __size_: 11 },
        options.max_time_ms as isize,
    ) as usize;
    let mut configured = rt::room!(Minimizer);
    Minimizer::ctor(&raw mut configured, options);
    let _configured = rt::guard(&raw mut configured);
    // Use the reducers of `minimizer` (which carry the stats) with the
    // configured budget.
    let mut oracle_name = rt::room!(string);
    {
        rt::temp!(t_4, string);
        Flags::GetString(&raw mut oracle_name, flags, string_view { __data_: c"oracle".as_ptr(), __size_: 6 }, {
            string::ctor_0(t_4.p(), c"edges".as_ptr(), rt::zeroed!(allocator_i8));
            t_4.live()
        });
    }
    let _oracle_name = rt::guard(&raw mut oracle_name);
    let mut prelude = rt::room!(string);
    string::ctor(&raw mut prelude);
    let _prelude = rt::guard(&raw mut prelude);
    let mut prelude_flag = rt::room!(string);
    {
        rt::temp!(t_5, string);
        Flags::GetString(&raw mut prelude_flag, flags, string_view { __data_: c"prelude".as_ptr(), __size_: 7 }, {
            string::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            t_5.live()
        });
    }
    let _prelude_flag = rt::guard(&raw mut prelude_flag);
    if string::empty(&raw const prelude_flag) {
        {
            rt::temp!(t_6, string);
            string::ctor_string_view_0(t_6.p(), DefaultPrelude(), rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut prelude, t_6.live())
        };
    } else if !op_eq_i8_char_traits_i8_allocator_i8(&raw const prelude_flag, c"none".as_ptr())
        && !ReadFileToString(&raw const prelude_flag, &raw mut prelude, &raw mut error)
    {
        Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitFailure;
    }
    if {
        rt::temp!(t_8, string);
        rt::temp!(t_7, string);
        Flags::GetString(t_7.p(), flags, string_view { __data_: c"v8-flags".as_ptr(), __size_: 8 }, {
            string::ctor_0(
                t_8.p(),
                c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            t_8.live()
        });
        !InitializeV8(t_7.live(), &raw mut error)
    } {
        Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitFailure;
    }
    let mut checker = rt::room!(SyntaxChecker);
    SyntaxChecker::ctor(&raw mut checker);
    let _checker = rt::guard(&raw mut checker);
    rt::large!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    if !TargetOptions::FromFlags(flags, target, &raw mut error) {
        Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitUsage;
    }
    let mut runner = ScriptRunner::Create(target, 0, &raw mut error);
    let _runner = rt::guard(&raw mut runner);
    if op_eq_ScriptRunner_0dd2(runner, std::ptr::null_mut::<rt::c_void>())
        || !ScriptRunner::Initialize(runner.op_arrow(), &raw mut error)
    {
        Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitFailure;
    }
    let mut execute = Run_Lambda_149 { prelude: &raw mut prelude, runner: &raw mut runner };
    let execute_full = Run_Lambda_161 { execute: &raw mut execute, target };
    // Establish the property on the original program.
    let mut first = rt::room!(Execution);
    Execution::ctor(&raw mut first);
    let _first = rt::guard(&raw mut first);
    if !Run_Lambda_161::call(&raw const execute_full, Program::source(program.op_arrow()), &raw mut first) {
        return kExitFailure;
    }
    let mut probe_timeout_us: usize =
        (Flags::GetInt(flags, string_view { __data_: c"probe-timeout-ms".as_ptr(), __size_: 16 }, 0) as usize)
            .wrapping_mul(1000);
    if probe_timeout_us == 0 {
        probe_timeout_us = 5usize.wrapping_mul(first.exec_time_us).wrapping_add(20_000).max(50_000);
    }
    probe_timeout_us = probe_timeout_us.min((*target).timeout_us);
    let mut edges = vector_u32::new();
    let _edges = rt::guard(&raw mut edges);
    let mut expected_output = rt::room!(string);
    string::ctor(&raw mut expected_output);
    let _expected_output = rt::guard(&raw mut expected_output);
    let mut oracle = __Cr_function_fn_59488::new();
    let _oracle = rt::guard(&raw mut oracle);
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const oracle_name, c"edges".as_ptr()) {
        if !Execution::succeeded(&raw const first) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"the program does not run successfully (outcome %s); use --oracle=crash/fail".as_ptr(),
                rt::va!(if Execution::crashed(&raw const first) {
                    c"crashed".as_ptr()
                } else if Execution::timed_out(&raw const first) {
                    c"timed out".as_ptr()
                } else {
                    c"failed".as_ptr()
                }),
            );
            return kExitFailure;
        }
        {
            rt::temp!(t_9, vector_u32);
            CoverageMap::CurrentEdges(t_9.p(), ScriptRunner::coverage(runner.op_arrow()));
            vector_u32::__Cr_op_assign_vector_u32_ref_1d971(&raw mut edges, t_9.live())
        };
        let reruns = Flags::GetInt(flags, string_view { __data_: c"reruns".as_ptr(), __size_: 6 }, 2) as i32;
        for i in 0..reruns {
            let mut again = rt::room!(Execution);
            Execution::ctor(&raw mut again);
            let _again = rt::guard(&raw mut again);
            if !Run_Lambda_161::call(&raw const execute_full, Program::source(program.op_arrow()), &raw mut again)
                || !Execution::succeeded(&raw const again)
            {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"the program is not deterministic (re-run %d did not succeed)".as_ptr(),
                    rt::va!(i.wrapping_add(1)),
                );
                return kExitFailure;
            }
            let mut missing = rt::room!(vector_u32);
            CoverageMap::MissingEdges(&raw mut missing, ScriptRunner::coverage(runner.op_arrow()), &raw const edges);
            let _missing = rt::guard(&raw mut missing);
            if !vector_u32::empty(&raw const missing) {
                let mut kept = vector_u32::new();
                let _kept = rt::guard(&raw mut kept);
                set_difference_99f2(
                    vector_u32::begin(&raw mut edges),
                    vector_u32::end(&raw mut edges),
                    vector_u32::begin(&raw mut missing),
                    vector_u32::end(&raw mut missing),
                    back_inserter_vector_u32(&raw mut kept),
                );
                vector_u32::swap(&raw mut edges, &raw mut kept);
            }
        }
        let settled = vector_u32::size(&raw const edges);
        // Subtract everything the baseline programs reach in any of their runs.
        let mut baselines = rt::room!(vector_string);
        Flags::GetList(
            &raw mut baselines,
            flags,
            string_view { __data_: c"baseline".as_ptr(), __size_: 8 },
            b',' as i8,
        );
        let _baselines = rt::guard(&raw mut baselines);
        if !vector_string::__Cr_empty_const_18faa(&raw const baselines) {
            let mut seen = rt::room!(vector_u8);
            vector_u8::ctor_u8_ref(
                &raw mut seen,
                CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow())).wrapping_add(1) as usize,
                &0,
            );
            let _seen = rt::guard(&raw mut seen);
            for baseline_path in rt::each(
                vector_string::__Cr_begin_03773(&raw mut baselines).__i_,
                vector_string::__Cr_end_a9b74(&raw mut baselines).__i_,
            ) {
                let mut baseline = rt::room!(string);
                string::ctor(&raw mut baseline);
                let _baseline = rt::guard(&raw mut baseline);
                if !ReadFileToString(baseline_path, &raw mut baseline, &raw mut error) {
                    Log(
                        log_level::kError,
                        kLog.p() as *const i8,
                        c"%s".as_ptr(),
                        rt::va!(string::c_str(&raw const error)),
                    );
                    return kExitFailure;
                }
                let mut i: i32 = 0;
                while i <= reruns {
                    {
                        let mut run = rt::room!(Execution);
                        Execution::ctor(&raw mut run);
                        let _run = rt::guard(&raw mut run);
                        if !Run_Lambda_161::call(&raw const execute_full, &raw const baseline, &raw mut run) {
                            return kExitFailure;
                        }
                        {
                            let mut range_5 = rt::room!(vector_u32);
                            CoverageMap::CurrentEdges(&raw mut range_5, ScriptRunner::coverage(runner.op_arrow()));
                            let ___range6 = rt::guard(&raw mut range_5);
                            for edge in rt::values(
                                vector_u32::begin(&raw mut range_5).__i_,
                                vector_u32::end(&raw mut range_5).__i_,
                            ) {
                                if (edge as usize) < vector_u8::size(&raw const seen) {
                                    *vector_u8::op_index(&raw mut seen, edge as usize) = 1;
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            let mut remaining = vector_u32::new();
            let _remaining = rt::guard(&raw mut remaining);
            for edge in rt::values(vector_u32::begin(&raw mut edges).__i_, vector_u32::end(&raw mut edges).__i_) {
                if edge as usize >= vector_u8::size(&raw const seen)
                    || *vector_u8::op_index(&raw mut seen, edge as usize) == 0
                {
                    vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut remaining, &raw const edge);
                }
            }
            vector_u32::swap(&raw mut edges, &raw mut remaining);
            if vector_u32::empty(&raw const edges) {
                Log(
                    log_level::kError,
                    kLog.p() as *const i8,
                    c"the program reaches no edge beyond the %zu baseline program(s)".as_ptr(),
                    rt::va!(vector_string::__Cr_size_const_b1cb9(&raw const baselines)),
                );
                return kExitFailure;
            }
        }
        Log(
            log_level::kInfo,
            kLog.p() as *const i8,
            c"preserving %zu edges (%zu settled over %d re-runs%s); probe timeout %llu ms".as_ptr(),
            rt::va!(
                vector_u32::size(&raw const edges),
                settled,
                reruns,
                if vector_string::__Cr_empty_const_18faa(&raw const baselines) {
                    rt::EMPTY.as_ptr()
                } else {
                    c", minus the baseline".as_ptr()
                },
                (probe_timeout_us / 1000) as u64
            ),
        );
        __Cr_function_fn_59488::__Cr_op_assign_Lambda_void_Lambda_ref_675_3e1bf(
            &raw mut oracle,
            &mut Run_Lambda_254 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                runner: &raw mut runner,
                edges: &raw mut edges,
            },
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const oracle_name, c"crash".as_ptr()) {
        if !Execution::crashed(&raw const first) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"the program does not crash (exit code %d)".as_ptr(),
                rt::va!(first.exit_code),
            );
            return kExitFailure;
        }
        __Cr_function_fn_59488::__Cr_op_assign_Lambda_void_Lambda_ref_675_56900(
            &raw mut oracle,
            &mut Run_Lambda_265 { execute: &raw mut execute, probe_timeout_us: &raw mut probe_timeout_us },
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const oracle_name, c"fail".as_ptr()) {
        if first.outcome != outcome::kFailed {
            Log(log_level::kError, kLog.p() as *const i8, c"the program does not fail".as_ptr(), rt::va!());
            return kExitFailure;
        }
        let mut signature = rt::room!(string);
        Execution::ExceptionSignature(&raw mut signature, &raw const first);
        let _signature = rt::guard(&raw mut signature);
        if string::empty(&raw const signature) {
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
                rt::va!(string::c_str(&raw const signature)),
            );
        }
        {
            rt::temp!(t_10, Run_Lambda_282);
            let v_11 = t_10.p();
            string::__Cr_ctor_string_ref_366d5(&raw mut (*v_11).signature, &raw const signature);
            (*v_11).execute = &raw mut execute;
            (*v_11).probe_timeout_us = &raw mut probe_timeout_us;
            __Cr_function_fn_59488::__Cr_op_assign_Lambda_void_Lambda_ref_675_68b21(&raw mut oracle, t_10.live())
        };
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const oracle_name, c"output".as_ptr()) {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut expected_output, &raw const first.stdout_output);
        __Cr_function_fn_59488::__Cr_op_assign_Lambda_void_Lambda_ref_675_1687d(
            &raw mut oracle,
            &mut Run_Lambda_290 {
                execute: &raw mut execute,
                probe_timeout_us: &raw mut probe_timeout_us,
                first: &raw mut first,
                expected_output: &raw mut expected_output,
            },
        );
    } else {
        Log(
            log_level::kError,
            kLog.p() as *const i8,
            c"unknown oracle '%s'".as_ptr(),
            rt::va!(string::c_str(&raw const oracle_name)),
        );
        return kExitUsage;
    }
    let mut tree = Program::CopyTree(program.op_arrow());
    let _tree = rt::guard(&raw mut tree);
    let result = Minimizer::MinimizeWith(
        &raw const configured,
        &raw const reducers,
        tree.get(),
        &raw const oracle,
        &raw mut checker,
    );
    let mut minimized = rt::room!(string);
    Print(&raw mut minimized, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
    let _minimized = rt::guard(&raw mut minimized);
    // Verify the result once more (a few attempts: the target is not fully
    // deterministic, see the fuzzer's determinism check).
    let mut holds: bool = false;
    let mut attempt: i32 = 0;
    while attempt < 3 && !holds {
        holds = __Cr_function_fn_59488::call(&raw const oracle, &raw const minimized);
        attempt = attempt.wrapping_add(1);
    }
    let mut out_path = rt::room!(string);
    {
        rt::temp!(t_12, string);
        Flags::GetString(&raw mut out_path, flags, string_view { __data_: c"out".as_ptr(), __size_: 3 }, {
            string::ctor_0(t_12.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            t_12.live()
        });
    }
    let _out_path = rt::guard(&raw mut out_path);
    if !string::empty(&raw const out_path) {
        if !WriteStringToFile(&raw const out_path, string::to_string_view(&raw const minimized), &raw mut error) {
            Log(log_level::kError, kLog.p() as *const i8, c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
            return kExitFailure;
        }
    } else {
        rt::printf(c"%s\n".as_ptr(), rt::va!(string::c_str(&raw const minimized)));
    }
    let mut components = vector_const_Component_ptr::new();
    let _components = rt::guard(&raw mut components);
    vector_const_Component_ptr::reserve(&raw mut components, vector_Reducer_ptr::size(&raw const reducers));
    for reducer in
        rt::values(vector_Reducer_ptr::begin(&raw mut reducers).__i_, vector_Reducer_ptr::end(&raw mut reducers).__i_)
    {
        vector_const_Component_ptr::push_back(&raw mut components, &mut (reducer as *const Component));
    }
    {
        rt::temp!(t_13, string);
        FormatStatsTable(t_13.p(), string_view { __data_: c"reducers".as_ptr(), __size_: 8 }, &raw const components);
        fputs(string::c_str(t_13.live()), *stderr.p())
    };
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
    pub prelude: *mut string,
    pub runner: *mut unique_ptr_ScriptRunner,
}

impl Run_Lambda_149 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        candidate: *const string,
        execution: *mut Execution,
        timeout_us: usize,
    ) -> bool {
        let mut script = rt::room!(string);
        {
            rt::temp!(t_1, string);
            if string::empty((*this).prelude) {
                string::__Cr_ctor_string_ref_366d5(&raw mut script, candidate);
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
        let mut exec_error = rt::room!(string);
        string::ctor(&raw mut exec_error);
        let _exec_error = rt::guard(&raw mut exec_error);
        if !ScriptRunner::RunWithoutEvaluation(
            (*(*this).runner).op_arrow(),
            string::to_string_view(&raw const script),
            timeout_us,
            execution,
            &raw mut exec_error,
        ) {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"execution failed: %s".as_ptr(),
                rt::va!(string::c_str(&raw const exec_error)),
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
    pub unsafe fn call(this: *const Self, candidate: *const string, execution: *mut Execution) -> bool {
        Run_Lambda_149::call((*this).execute, candidate, execution, (*(*this).target).timeout_us)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_254 {
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
    pub runner: *mut unique_ptr_ScriptRunner,
    pub edges: *mut vector_u32,
}

impl Run_Lambda_254 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        let mut execution = rt::room!(Execution);
        Execution::ctor(&raw mut execution);
        let _execution = rt::guard(&raw mut execution);
        Run_Lambda_149::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && Execution::succeeded(&raw const execution)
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
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        let mut execution = rt::room!(Execution);
        Execution::ctor(&raw mut execution);
        let _execution = rt::guard(&raw mut execution);
        Run_Lambda_149::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && Execution::crashed(&raw const execution)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_282 {
    pub signature: string,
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
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).signature, &raw const (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_ref_0a12d(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).signature, &raw mut (*p1).signature);
        (*this).execute = (*p1).execute;
        (*this).probe_timeout_us = (*p1).probe_timeout_us;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        let mut execution = rt::room!(Execution);
        Execution::ctor(&raw mut execution);
        let _execution = rt::guard(&raw mut execution);
        {
            rt::temp!(t_1, string);
            Run_Lambda_149::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
                && execution.outcome == outcome::kFailed
                && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    {
                        Execution::ExceptionSignature(t_1.p(), &raw const execution);
                        t_1.live()
                    },
                    &raw const (*this).signature,
                )
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).signature); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run_Lambda_290 {
    pub execute: *mut Run_Lambda_149,
    pub probe_timeout_us: *mut usize,
    pub first: *mut Execution,
    pub expected_output: *mut string,
}

impl Run_Lambda_290 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const string) -> bool {
        let mut execution = rt::room!(Execution);
        Execution::ctor(&raw mut execution);
        let _execution = rt::guard(&raw mut execution);
        Run_Lambda_149::call((*this).execute, candidate, &raw mut execution, *(*this).probe_timeout_us)
            && execution.outcome == (*(*this).first).outcome
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const execution.stdout_output,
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
