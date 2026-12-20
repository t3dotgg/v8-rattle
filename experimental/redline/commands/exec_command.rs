// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/exec_command.cc

use crate::experimental::redline::base::file_util::ReadFileToString;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::copies::lib::__algorithm::set_intersection::set_intersection_8470;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_string};
use crate::lib::set::set_u32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

// "redline exec": runs one or more JavaScript files through the target and
// reports outcome, timing and coverage for each. The simplest way to check
// what the fuzzer sees for a given program.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"exec".as_ptr());

pub unsafe fn PrintOutput(label: *const i8, text: *const basic_string<i8>) {
    if <basic_string<i8>>::__Cr_empty_const_672c8(text) {
        return;
    }
    rt::printf(
        c"---- %s (%zu bytes) ----\n%s%s".as_ptr(),
        rt::va!(
            label,
            <basic_string<i8>>::__Cr_size_const_a6eef(text),
            <basic_string<i8>>::__Cr_c_str_const_e0295(text),
            if *<basic_string<i8>>::back_const(text) as u8 == b'\n' { rt::EMPTY.as_ptr() } else { c"\n".as_ptr() }
        ),
    );
}

pub unsafe fn RunExec(flags: *const Flags) -> i32 {
    rt::local!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    rt::local!(error, basic_string<i8>);
    <basic_string<i8>>::ctor(error);
    let _error = rt::guard(error);
    if !TargetOptions::FromFlags(flags, target, error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)));
        return kExitUsage;
    }
    let repeat = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"repeat".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        1,
    ) as i32;
    let print_output = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print-output".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let print_edges = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"print-edges".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        false,
    );
    rt::local!(events_path, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            events_path,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"events".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            },
        );
    }
    let _events_path = rt::guard(events_path);
    if vector_string::empty(Flags::positional(flags)) {
        Log(log_level::kError, *kLog.p(), c"No JavaScript files given".as_ptr(), rt::va!());
        return kExitUsage;
    }
    let mut events = JsonlWriter::new();
    let _events = rt::guard(&raw mut events);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(events_path)
        && !JsonlWriter::Open(&raw mut events, events_path, /* truncate= */ true)
    {
        return kExitFailure;
    }
    let mut runner = ScriptRunner::Create(target, 0, error);
    let _runner = rt::guard(&raw mut runner);
    if !runner.to_bool() || !ScriptRunner::Initialize(runner.op_arrow(), error) {
        Log(
            log_level::kError,
            *kLog.p(),
            c"Cannot start target: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
        );
        return kExitFailure;
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        Log(
            log_level::kInfo,
            *kLog.p(),
            c"Target: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                TargetOptions::CommandLine(t_2.p(), target);
                t_2.live()
            })),
        );
    }
    Log(
        log_level::kInfo,
        *kLog.p(),
        c"%u edges instrumented".as_ptr(),
        rt::va!(CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow()))),
    );
    let mut exit_code = kExitOk;
    let range_1 = Flags::positional(flags);
    for path in rt::each(vector_string::begin_const(range_1).__i_, vector_string::end_const(range_1).__i_) {
        rt::local!(script, basic_string<i8>);
        <basic_string<i8>>::ctor(script);
        let _script = rt::guard(script);
        if !ReadFileToString(path, script, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            exit_code = kExitFailure;
            continue;
        }
        // For --repeat we track which edges were hit in every run vs. in any
        // run, which is what the fuzzer's determinism check looks at.
        let mut edges_in_all_runs = vector_BigO::new();
        let _edges_in_all_runs = rt::guard(&raw mut edges_in_all_runs);
        rt::local!(edges_in_any_run, set_u32);
        set_u32::ctor(edges_in_any_run);
        let _edges_in_any_run = rt::guard(edges_in_any_run);
        for run in 0..repeat {
            rt::local!(result, ScriptRunner_Result_);
            ScriptRunner_Result_::ctor(result);
            let _result = rt::guard(result);
            if !ScriptRunner::Run(runner.op_arrow(), <basic_string<i8>>::to_string_view(script), result, error) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s: execution failed: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(error)
                    ),
                );
                exit_code = kExitFailure;
                break;
            }
            let execution = &raw const (*result).execution;
            rt::local!(current, vector_BigO);
            CoverageMap::CurrentEdges(current, ScriptRunner::coverage(runner.op_arrow()));
            let _current = rt::guard(current);
            if run == 0 {
                vector_BigO::__Cr_op_assign_T_d372b(&raw mut edges_in_all_runs, current);
            } else {
                let mut intersection = vector_BigO::new();
                let _intersection = rt::guard(&raw mut intersection);
                set_intersection_8470(
                    vector_BigO::begin(&raw mut edges_in_all_runs),
                    vector_BigO::end(&raw mut edges_in_all_runs),
                    vector_BigO::begin(current),
                    vector_BigO::end(current),
                    back_inserter::<vector_BigO>(&raw mut intersection),
                );
                vector_BigO::swap(&raw mut edges_in_all_runs, &raw mut intersection);
            }
            set_u32::insert___wrap_iter_u32_ptr(
                edges_in_any_run,
                vector_BigO::begin(current),
                vector_BigO::end(current),
            );
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::printf(
                    c"%s%s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                        if repeat > 1 {
                            StringPrintf(t_3.p(), c" [run %d]".as_ptr(), rt::va!(run.wrapping_add(1)));
                            <basic_string<i8>>::__Cr_c_str_const_e0295(t_3.live())
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        OutcomeName((*execution).outcome)
                    ),
                );
            }
            if (*execution).outcome == outcome::kFailed {
                rt::printf(c" (exit code %d)".as_ptr(), rt::va!((*execution).exit_code));
            } else if (*execution).outcome == outcome::kCrashed {
                rt::printf(c" (signal %d)".as_ptr(), rt::va!((*execution).signal));
            }
            rt::printf(
                c" in %.1f ms, %u edges hit, %zu new, %u found total (%.3f%%)\n".as_ptr(),
                rt::va!(
                    (*execution).exec_time_us as f64 / 1000.0,
                    (*result).edges_hit,
                    vector_BigO::size(&raw const (*result).new_edges),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                    CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.op_arrow())) * 100.0
                ),
            );
            if print_output {
                PrintOutput(c"stdout".as_ptr(), &raw const (*execution).stdout_output);
                PrintOutput(c"stderr".as_ptr(), &raw const (*execution).stderr_output);
                PrintOutput(c"fuzzout".as_ptr(), &raw const (*execution).fuzzout);
            }
            if print_edges && !vector_BigO::empty(&raw const (*result).new_edges) {
                rt::printf(c"new edges:".as_ptr(), rt::va!());
                for edge in rt::values(
                    vector_BigO::begin(&raw mut (*result).new_edges).__i_,
                    vector_BigO::end(&raw mut (*result).new_edges).__i_,
                ) {
                    rt::printf(c" %u".as_ptr(), rt::va!(edge));
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::local!(event, JsonObject);
                JsonObject::ctor(event);
                let _event = rt::guard(event);
                JsonObject::Add_u32(
                    JsonObject::Add_usize(
                        JsonObject::Add_u32(
                            JsonObject::Add_usize(
                                JsonObject::Add_i32(
                                    JsonObject::Add_i32(
                                        JsonObject::Add_i8_ptr(
                                            JsonObject::Add_i32(
                                                JsonObject::Add_string_view(
                                                    JsonObject::Add_i8_ptr(
                                                        event,
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"event".as_ptr(),
                                                            __size_: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        c"exec".as_ptr(),
                                                    ),
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"file".as_ptr(),
                                                        __size_: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(path),
                                                ),
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"run".as_ptr(),
                                                    __size_: 3,
                                                    _of: std::marker::PhantomData,
                                                },
                                                run,
                                            ),
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"outcome".as_ptr(),
                                                __size_: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                            OutcomeName((*execution).outcome),
                                        ),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"exit_code".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        (*execution).exit_code,
                                    ),
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"signal".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    (*execution).signal,
                                ),
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"exec_us".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                (*execution).exec_time_us,
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"edges_hit".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                            (*result).edges_hit,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"new_edges".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                        vector_BigO::size(&raw const (*result).new_edges),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"found_edges".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                );
                if print_edges {
                    JsonObject::AddArray(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"new_edge_list".as_ptr(),
                            __size_: 13,
                            _of: std::marker::PhantomData,
                        },
                        &raw const (*result).new_edges,
                    );
                }
                JsonlWriter::Write(&raw mut events, event);
            }
        }
        if repeat > 1 {
            rt::printf(
                c"%s: %zu edges hit in every run, %zu in at least one run (%zu non-deterministic)\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                    vector_BigO::size(&raw const edges_in_all_runs),
                    set_u32::__Cr_size_const_35003(edges_in_any_run),
                    set_u32::__Cr_size_const_35003(edges_in_any_run)
                        .wrapping_sub(vector_BigO::size(&raw const edges_in_all_runs))
                ),
            );
        }
    }
    let stats = ScriptRunner::stats(runner.op_arrow());
    Log(
        log_level::kInfo,
        *kLog.p(),
        c"%llu executions: %llu succeeded, %llu failed, %llu crashed, %llu timed out; %llu spawns".as_ptr(),
        rt::va!(
            (*stats).executions as u64,
            (*stats).succeeded as u64,
            (*stats).failed as u64,
            (*stats).crashed as u64,
            (*stats).timed_out as u64,
            ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())) as u64
        ),
    );
    exit_code
}

pub static kExecCommand: rt::Const<Command> = rt::Const::new(Command { name: c"exec".as_ptr(), summary: c"Run JavaScript files through the target and report coverage".as_ptr(), usage: c"usage: redline exec --d8=PATH [options] FILE.js...\n\nRuns each file (in order, in the same target process, like the fuzzer\nwould) and prints outcome, execution time and the number of new edges.\n\noptions:\n  --repeat=N         run each file N times and report edge stability\n  --print-output     dump the target's stdout, stderr and fuzzout\n  --print-edges      list the indices of newly found edges\n  --events=FILE      write one JSON object per execution to FILE\n".as_ptr(), run: Some(RunExec) });
