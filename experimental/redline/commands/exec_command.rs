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
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_, ScriptRunner_Stats};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_u32;
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::set::set_u32;

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"exec".as_ptr());

pub unsafe fn PrintOutput(label: *const i8, text: *const string) {
    if string::empty(text) {
        return;
    }
    rt::printf(
        c"---- %s (%zu bytes) ----\n%s%s".as_ptr(),
        rt::va!(
            label,
            string::size(text),
            string::c_str(text),
            if *string::back_const(text) as u8 == b'\n' { rt::EMPTY.as_ptr() } else { c"\n".as_ptr() }
        ),
    );
}

pub unsafe fn RunExec(flags: *const Flags) -> i32 {
    rt::large!(target, TargetOptions);
    TargetOptions::ctor(target);
    let _target = rt::guard(target);
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if !TargetOptions::FromFlags(flags, target, &raw mut error) {
        Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
        return kExitUsage;
    }
    let repeat = Flags::GetInt(flags, string_view { __data_: c"repeat".as_ptr(), __size_: 6 }, 1) as i32;
    let print_output = Flags::GetBool(flags, string_view { __data_: c"print-output".as_ptr(), __size_: 12 }, false);
    let print_edges = Flags::GetBool(flags, string_view { __data_: c"print-edges".as_ptr(), __size_: 11 }, false);
    let mut events_path = rt::room!(string);
    {
        rt::temp!(t_1, string);
        Flags::GetString(&raw mut events_path, flags, string_view { __data_: c"events".as_ptr(), __size_: 6 }, {
            string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        });
    }
    let _events_path = rt::guard(&raw mut events_path);
    if vector_string::__Cr_empty_const_18faa(Flags::positional(flags)) {
        Log(log_level::kError, *kLog.p(), c"No JavaScript files given".as_ptr(), rt::va!());
        return kExitUsage;
    }
    let mut events = JsonlWriter::new();
    let _events = rt::guard(&raw mut events);
    if !string::empty(&raw const events_path) && !JsonlWriter::Open(&raw mut events, &raw const events_path, true) {
        return kExitFailure;
    }
    let mut runner = ScriptRunner::Create(target, 0, &raw mut error);
    let _runner = rt::guard(&raw mut runner);
    if !runner.to_bool() || !ScriptRunner::Initialize(runner.op_arrow(), &raw mut error) {
        Log(
            log_level::kError,
            *kLog.p(),
            c"Cannot start target: %s".as_ptr(),
            rt::va!(string::c_str(&raw const error)),
        );
        return kExitFailure;
    }
    {
        rt::temp!(t_2, string);
        Log(
            log_level::kInfo,
            *kLog.p(),
            c"Target: %s".as_ptr(),
            rt::va!(string::c_str({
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
    let mut exit_code: i32 = kExitOk;
    let range_1: *const vector_string = Flags::positional(flags);
    for path in
        rt::each(vector_string::__Cr_begin_const_912fb(range_1).__i_, vector_string::__Cr_end_const_a4519(range_1).__i_)
    {
        let mut script = rt::room!(string);
        string::ctor(&raw mut script);
        let _script = rt::guard(&raw mut script);
        if !ReadFileToString(path, &raw mut script, &raw mut error) {
            Log(log_level::kError, *kLog.p(), c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
            exit_code = kExitFailure;
            continue;
        }
        // For --repeat we track which edges were hit in every run vs. in any
        // run, which is what the fuzzer's determinism check looks at.
        let mut edges_in_all_runs = vector_u32::new();
        let _edges_in_all_runs = rt::guard(&raw mut edges_in_all_runs);
        let mut edges_in_any_run = rt::room!(set_u32);
        set_u32::ctor(&raw mut edges_in_any_run);
        let _edges_in_any_run = rt::guard(&raw mut edges_in_any_run);
        for run in 0..repeat {
            let mut result = rt::room!(ScriptRunner_Result_);
            ScriptRunner_Result_::ctor(&raw mut result);
            let _result = rt::guard(&raw mut result);
            if !ScriptRunner::Run(
                runner.op_arrow(),
                string::to_string_view(&raw const script),
                &raw mut result,
                &raw mut error,
            ) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s: execution failed: %s".as_ptr(),
                    rt::va!(string::c_str(path), string::c_str(&raw const error)),
                );
                exit_code = kExitFailure;
                break;
            }
            let execution: *const Execution = &raw const result.execution;
            let mut current = rt::room!(vector_u32);
            CoverageMap::CurrentEdges(&raw mut current, ScriptRunner::coverage(runner.op_arrow()));
            let _current = rt::guard(&raw mut current);
            if run == 0 {
                vector_u32::__Cr_op_assign_vector_u32_ref_45721(&raw mut edges_in_all_runs, &raw const current);
            } else {
                let mut intersection = vector_u32::new();
                let _intersection = rt::guard(&raw mut intersection);
                set_intersection_8470(
                    vector_u32::begin(&raw mut edges_in_all_runs),
                    vector_u32::end(&raw mut edges_in_all_runs),
                    vector_u32::begin(&raw mut current),
                    vector_u32::end(&raw mut current),
                    back_inserter_vector_u32(&raw mut intersection),
                );
                vector_u32::swap(&raw mut edges_in_all_runs, &raw mut intersection);
            }
            set_u32::insert___wrap_iter_u32_ptr(
                &raw mut edges_in_any_run,
                vector_u32::begin(&raw mut current),
                vector_u32::end(&raw mut current),
            );
            {
                rt::temp!(t_3, string);
                rt::printf(
                    c"%s%s: %s".as_ptr(),
                    rt::va!(
                        string::c_str(path),
                        if repeat > 1 {
                            StringPrintf(t_3.p(), c" [run %d]".as_ptr(), rt::va!(run.wrapping_add(1)));
                            string::c_str(t_3.live())
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        OutcomeName((*execution).outcome)
                    ),
                )
            };
            if (*execution).outcome == outcome::kFailed {
                rt::printf(c" (exit code %d)".as_ptr(), rt::va!((*execution).exit_code));
            } else if (*execution).outcome == outcome::kCrashed {
                rt::printf(c" (signal %d)".as_ptr(), rt::va!((*execution).signal));
            }
            rt::printf(
                c" in %.1f ms, %u edges hit, %zu new, %u found total (%.3f%%)\n".as_ptr(),
                rt::va!(
                    (*execution).exec_time_us as f64 / 1000.0,
                    result.edges_hit,
                    vector_u32::size(&raw const result.new_edges),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                    CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.op_arrow())) * 100.0
                ),
            );
            if print_output {
                PrintOutput(c"stdout".as_ptr(), &raw const (*execution).stdout_output);
                PrintOutput(c"stderr".as_ptr(), &raw const (*execution).stderr_output);
                PrintOutput(c"fuzzout".as_ptr(), &raw const (*execution).fuzzout);
            }
            if print_edges && !vector_u32::empty(&raw const result.new_edges) {
                rt::printf(c"new edges:".as_ptr(), rt::va!());
                for edge in rt::values(
                    vector_u32::begin(&raw mut result.new_edges).__i_,
                    vector_u32::end(&raw mut result.new_edges).__i_,
                ) {
                    rt::printf(c" %u".as_ptr(), rt::va!(edge));
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            if JsonlWriter::is_open(&raw const events) {
                let mut event = rt::room!(JsonObject);
                JsonObject::ctor(&raw mut event);
                let _event = rt::guard(&raw mut event);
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
                                                        &raw mut event,
                                                        string_view { __data_: c"event".as_ptr(), __size_: 5 },
                                                        c"exec".as_ptr(),
                                                    ),
                                                    string_view { __data_: c"file".as_ptr(), __size_: 4 },
                                                    string::to_string_view(path),
                                                ),
                                                string_view { __data_: c"run".as_ptr(), __size_: 3 },
                                                run,
                                            ),
                                            string_view { __data_: c"outcome".as_ptr(), __size_: 7 },
                                            OutcomeName((*execution).outcome),
                                        ),
                                        string_view { __data_: c"exit_code".as_ptr(), __size_: 9 },
                                        (*execution).exit_code,
                                    ),
                                    string_view { __data_: c"signal".as_ptr(), __size_: 6 },
                                    (*execution).signal,
                                ),
                                string_view { __data_: c"exec_us".as_ptr(), __size_: 7 },
                                (*execution).exec_time_us,
                            ),
                            string_view { __data_: c"edges_hit".as_ptr(), __size_: 9 },
                            result.edges_hit,
                        ),
                        string_view { __data_: c"new_edges".as_ptr(), __size_: 9 },
                        vector_u32::size(&raw const result.new_edges),
                    ),
                    string_view { __data_: c"found_edges".as_ptr(), __size_: 11 },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                );
                if print_edges {
                    JsonObject::AddArray(
                        &raw mut event,
                        string_view { __data_: c"new_edge_list".as_ptr(), __size_: 13 },
                        &raw const result.new_edges,
                    );
                }
                JsonlWriter::Write(&raw mut events, &raw const event);
            }
        }
        if repeat > 1 {
            rt::printf(
                c"%s: %zu edges hit in every run, %zu in at least one run (%zu non-deterministic)\n".as_ptr(),
                rt::va!(
                    string::c_str(path),
                    vector_u32::size(&raw const edges_in_all_runs),
                    set_u32::size(&raw const edges_in_any_run),
                    set_u32::size(&raw const edges_in_any_run)
                        .wrapping_sub(vector_u32::size(&raw const edges_in_all_runs))
                ),
            );
        }
    }
    let stats: *const ScriptRunner_Stats = ScriptRunner::stats(runner.op_arrow());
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
