// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/exec_command.cc

use crate::experimental::redline::base::file_util::read_file_to_string;
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, string_printf};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Outcome, outcome_name};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::lib::algorithm::set_intersection;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

// "redline exec": runs one or more JavaScript files through the target and
// reports outcome, timing and coverage for each. The simplest way to check
// what the fuzzer sees for a given program.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"exec".as_ptr());

pub unsafe fn print_output(label: *const i8, text: *const string) {
    if string::empty(text) {
        return;
    }
    rt::printf(
        c"---- %s (%zu bytes) ----\n%s%s".as_ptr(),
        rt::va!(
            label,
            string::size(text),
            string::c_str(text),
            if *string::back(text) as u8 == b'\n' { rt::EMPTY.as_ptr() } else { c"\n".as_ptr() }
        ),
    );
}

pub unsafe fn run_exec(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, &raw mut error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_USAGE;
    }
    let repeat = Flags::get_int(flags, string_view::of(c"repeat"), 1) as i32;
    let print_output = Flags::get_bool(flags, string_view::of(c"print-output"), false);
    let print_edges = Flags::get_bool(flags, string_view::of(c"print-edges"), false);
    rt::object!(
        string,
        events_path = Flags::get_string(
            flags,
            string_view::of(c"events"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if vector::<string, allocator<string>>::empty(Flags::positional(flags)) {
        log(LogLevel::Error, *LOG.p(), c"No JavaScript files given".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    if !string::empty(events_path) && !JsonlWriter::open(&raw mut events, events_path, /* truncate= */ true) {
        return EXIT_FAILURE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, &raw mut error));
    if !runner.to_bool() || !ScriptRunner::initialize(runner.arrow(), &raw mut error) {
        redline_error!(*LOG.p(), c"Cannot start target: %s".as_ptr(), string::c_str(&raw const error));
        return EXIT_FAILURE;
    }
    {
        rt::temp!(t, string);
        log(
            LogLevel::Info,
            *LOG.p(),
            c"Target: %s".as_ptr(),
            rt::va!(string::c_str({
                TargetOptions::command_line(t.p(), target);
                t.live()
            })),
        );
    }
    log(
        LogLevel::Info,
        *LOG.p(),
        c"%u edges instrumented".as_ptr(),
        rt::va!(CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow()))),
    );
    let mut exit_code = EXIT_OK;
    let range = Flags::positional(flags);
    for path in rt::each(
        vector::<string, allocator<string>>::begin(range).__i,
        vector::<string, allocator<string>>::end(range).__i,
    ) {
        rt::scoped!(string, script = string::new());
        if !read_file_to_string(path, &raw mut script, &raw mut error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
            exit_code = EXIT_FAILURE;
            continue;
        }
        // For --repeat we track which edges were hit in every run vs. in any
        // run, which is what the fuzzer's determinism check looks at.
        rt::scoped!(vector<u32, allocator<u32>>, edges_in_all_runs = vector::<u32, allocator<u32>>::new());
        rt::object!(edges_in_any_run = SetU32Allocator::construct());
        for run in 0..repeat {
            rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
            if !ScriptRunner::run(
                runner.arrow(),
                string::to_string_view(&raw const script),
                &raw mut result,
                &raw mut error,
            ) {
                log(
                    LogLevel::Error,
                    *LOG.p(),
                    c"%s: execution failed: %s".as_ptr(),
                    rt::va!(string::c_str(path), string::c_str(&raw const error)),
                );
                exit_code = EXIT_FAILURE;
                break;
            }
            let execution = &raw const result.execution;
            rt::object!(vector<u32, allocator<u32>>, current = CoverageMap::current_edges(ScriptRunner::coverage(runner.arrow())));
            if run == 0 {
                vector::<u32, allocator<u32>>::assign_x(&raw mut edges_in_all_runs, current);
            } else {
                rt::scoped!(vector<u32, allocator<u32>>, intersection = vector::<u32, allocator<u32>>::new());
                set_intersection::<__wrap_iter<*mut u32>, u32>(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut edges_in_all_runs),
                    vector::<u32, allocator<u32>>::end_mut(&raw mut edges_in_all_runs),
                    vector::<u32, allocator<u32>>::begin_mut(current),
                    vector::<u32, allocator<u32>>::end_mut(current),
                    back_inserter::<vector<u32, allocator<u32>>>(&raw mut intersection),
                );
                vector::<u32, allocator<u32>>::swap(&raw mut edges_in_all_runs, &raw mut intersection);
            }
            SetU32Allocator::insert_copy_with_last::<__wrap_iter<*mut u32>>(
                edges_in_any_run,
                vector::<u32, allocator<u32>>::begin_mut(current),
                vector::<u32, allocator<u32>>::end_mut(current),
            );
            {
                rt::temp!(t, string);
                rt::printf(
                    c"%s%s: %s".as_ptr(),
                    rt::va!(
                        string::c_str(path),
                        if repeat > 1 {
                            string_printf(t.p(), c" [run %d]".as_ptr(), rt::va!(run + 1));
                            string::c_str(t.live())
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        outcome_name((*execution).outcome)
                    ),
                );
            }
            if matches!((*execution).outcome, Outcome::Failed) {
                rt::printf(c" (exit code %d)".as_ptr(), rt::va!((*execution).exit_code));
            } else if matches!((*execution).outcome, Outcome::Crashed) {
                rt::printf(c" (signal %d)".as_ptr(), rt::va!((*execution).signal));
            }
            rt::printf(
                c" in %.1f ms, %u edges hit, %zu new, %u found total (%.3f%%)\n".as_ptr(),
                rt::va!(
                    (*execution).exec_time_us as f64 / 1000.0,
                    result.edges_hit,
                    vector::<u32, allocator<u32>>::size(&raw const result.new_edges),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                    CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.arrow())) * 100.0
                ),
            );
            if print_output {
                self::print_output(c"stdout".as_ptr(), &raw const (*execution).stdout_output);
                self::print_output(c"stderr".as_ptr(), &raw const (*execution).stderr_output);
                self::print_output(c"fuzzout".as_ptr(), &raw const (*execution).fuzzout);
            }
            if print_edges && !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges) {
                rt::printf(c"new edges:".as_ptr(), rt::va!());
                for edge in rt::values(
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut result.new_edges).__i,
                    vector::<u32, allocator<u32>>::end_mut(&raw mut result.new_edges).__i,
                ) {
                    rt::printf(c" %u".as_ptr(), rt::va!(edge));
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::scoped!(JsonObject, event = JsonObject::new());
                JsonObject::add_u32(
                    JsonObject::add_usize(
                        JsonObject::add_u32(
                            JsonObject::add_usize(
                                JsonObject::add_i32(
                                    JsonObject::add_i32(
                                        JsonObject::add_str(
                                            JsonObject::add_i32(
                                                JsonObject::add(
                                                    JsonObject::add_str(
                                                        &raw mut event,
                                                        string_view::of(c"event"),
                                                        c"exec".as_ptr(),
                                                    ),
                                                    string_view::of(c"file"),
                                                    string::to_string_view(path),
                                                ),
                                                string_view::of(c"run"),
                                                run,
                                            ),
                                            string_view::of(c"outcome"),
                                            outcome_name((*execution).outcome),
                                        ),
                                        string_view::of(c"exit_code"),
                                        (*execution).exit_code,
                                    ),
                                    string_view::of(c"signal"),
                                    (*execution).signal,
                                ),
                                string_view::of(c"exec_us"),
                                (*execution).exec_time_us,
                            ),
                            string_view::of(c"edges_hit"),
                            result.edges_hit,
                        ),
                        string_view::of(c"new_edges"),
                        vector::<u32, allocator<u32>>::size(&raw const result.new_edges),
                    ),
                    string_view::of(c"found_edges"),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                );
                if print_edges {
                    JsonObject::add_array(
                        &raw mut event,
                        string_view::of(c"new_edge_list"),
                        &raw const result.new_edges,
                    );
                }
                JsonlWriter::write(&raw mut events, &raw const event);
            }
        }
        if repeat > 1 {
            rt::printf(
                c"%s: %zu edges hit in every run, %zu in at least one run (%zu non-deterministic)\n".as_ptr(),
                rt::va!(
                    string::c_str(path),
                    vector::<u32, allocator<u32>>::size(&raw const edges_in_all_runs),
                    SetU32Allocator::size(edges_in_any_run),
                    SetU32Allocator::size(edges_in_any_run)
                        .wrapping_sub(vector::<u32, allocator<u32>>::size(&raw const edges_in_all_runs))
                ),
            );
        }
    }
    let stats = ScriptRunner::stats(runner.arrow());
    log(
        LogLevel::Info,
        *LOG.p(),
        c"%llu executions: %llu succeeded, %llu failed, %llu crashed, %llu timed out; %llu spawns".as_ptr(),
        rt::va!(
            (*stats).executions as u64,
            (*stats).succeeded as u64,
            (*stats).failed as u64,
            (*stats).crashed as u64,
            (*stats).timed_out as u64,
            ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())) as u64
        ),
    );
    exit_code
}

pub static EXEC_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"exec".as_ptr(), summary: c"Run JavaScript files through the target and report coverage".as_ptr(), usage: c"usage: redline exec --d8=PATH [options] FILE.js...\n\nRuns each file (in order, in the same target process, like the fuzzer\nwould) and prints outcome, execution time and the number of new edges.\n\noptions:\n  --repeat=N         run each file N times and report edge stability\n  --print-output     dump the target's stdout, stderr and fuzzout\n  --print-edges      list the indices of newly found edges\n  --events=FILE      write one JSON object per execution to FILE\n".as_ptr(), run: Some(run_exec) });
