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
use crate::experimental::redline::exec::execution::{Outcome, outcome_name};
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::lib::algorithm::set_intersection;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// "redline exec": runs one or more JavaScript files through the target and
// reports outcome, timing and coverage for each. The simplest way to check
// what the fuzzer sees for a given program.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"exec".as_ptr()));

pub unsafe fn print_output(label: Ptr<i8>, text: Ptr<string>) {
    if text.empty() {
        return;
    }
    rt::printf(
        c"---- %s (%zu bytes) ----\n%s%s".p(),
        rt::va!(
            label,
            text.size(),
            text.c_str(),
            if *text.back() as u8 == b'\n' { Ptr::new(rt::EMPTY.as_ptr()) } else { c"\n".p() }
        ),
    );
}

pub unsafe fn run_exec(flags: Ptr<Flags>) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    let repeat = flags.get_int(string_view::of(c"repeat"), 1) as i32;
    let print_output = flags.get_bool(string_view::of(c"print-output"), false);
    let print_edges = flags.get_bool(string_view::of(c"print-edges"), false);
    rt::object!(
        string,
        events_path = flags.get_string(
            string_view::of(c"events"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    if flags.positional().empty() {
        log(LogLevel::Error, *LOG.p(), c"No JavaScript files given".p(), rt::va!());
        return EXIT_USAGE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    if !events_path.empty() && !events.open(events_path, /* truncate= */ true) {
        return EXIT_FAILURE;
    }
    rt::scoped!(unique_ptr<ScriptRunner, default_delete<ScriptRunner>>, runner = ScriptRunner::create(target, 0, error.p()));
    if !runner.to_bool() || !runner.initialize(error.p()) {
        redline_error!(*LOG.p(), c"Cannot start target: %s".p(), error.c_str());
        return EXIT_FAILURE;
    }
    {
        let a = *LOG.p();
        rt::temp!(t, string);
        target.command_line(t.p());
        log(LogLevel::Info, a, c"Target: %s".p(), rt::va!(t.live().c_str()));
    }
    log(LogLevel::Info, *LOG.p(), c"%u edges instrumented".p(), rt::va!(runner.coverage().num_edges()));
    let mut exit_code = EXIT_OK;
    let range = flags.positional();
    for path in rt::each(range.begin().__i, range.end().__i) {
        rt::scoped!(string, script = string::new());
        if !read_file_to_string(path, script.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            exit_code = EXIT_FAILURE;
            continue;
        }
        // For --repeat we track which edges were hit in every run vs. in any
        // run, which is what the fuzzer's determinism check looks at.
        rt::scoped!(vector<u32, allocator<u32>>, edges_in_all_runs = vector::<u32, allocator<u32>>::new());
        rt::object!(edges_in_any_run = SetU32Allocator::construct());
        for run in 0..repeat {
            rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
            if !runner.run(script.to_basic_string_view(), result.p(), error.p()) {
                log(LogLevel::Error, *LOG.p(), c"%s: execution failed: %s".p(), rt::va!(path.c_str(), error.c_str()));
                exit_code = EXIT_FAILURE;
                break;
            }
            let execution = result.execution.p();
            rt::object!(vector<u32, allocator<u32>>, current = runner.coverage().current_edges());
            if run == 0 {
                edges_in_all_runs.assign_value(current);
            } else {
                rt::scoped!(vector<u32, allocator<u32>>, intersection = vector::<u32, allocator<u32>>::new());
                set_intersection(
                    edges_in_all_runs.begin_mut(),
                    edges_in_all_runs.end_mut(),
                    current.begin_mut(),
                    current.end_mut(),
                    back_inserter(intersection.p()),
                );
                edges_in_all_runs.swap(intersection.p());
            }
            edges_in_any_run.insert_copy_with_last(current.begin_mut(), current.end_mut());
            {
                rt::temp!(t, string);
                rt::printf(
                    c"%s%s: %s".p(),
                    rt::va!(
                        path.c_str(),
                        if repeat > 1 {
                            string_printf(t.p(), c" [run %d]".p(), rt::va!(run + 1));
                            t.live().c_str()
                        } else {
                            Ptr::new(rt::EMPTY.as_ptr())
                        },
                        outcome_name(execution.outcome)
                    ),
                );
            }
            if matches!(execution.outcome, Outcome::Failed) {
                rt::printf(c" (exit code %d)".p(), rt::va!(execution.exit_code));
            } else if matches!(execution.outcome, Outcome::Crashed) {
                rt::printf(c" (signal %d)".p(), rt::va!(execution.signal));
            }
            rt::printf(
                c" in %.1f ms, %u edges hit, %zu new, %u found total (%.3f%%)\n".p(),
                rt::va!(
                    execution.exec_time_us as f64 / 1000.0,
                    result.edges_hit,
                    result.new_edges.size(),
                    runner.coverage().found_edges(),
                    runner.coverage().coverage_fraction() * 100.0
                ),
            );
            if print_output {
                self::print_output(c"stdout".p(), execution.stdout_output.p());
                self::print_output(c"stderr".p(), execution.stderr_output.p());
                self::print_output(c"fuzzout".p(), execution.fuzzout.p());
            }
            if print_edges && !result.new_edges.empty() {
                rt::printf(c"new edges:".p(), rt::va!());
                for edge in rt::values(result.new_edges.begin_mut().__i, result.new_edges.end_mut().__i) {
                    rt::printf(c" %u".p(), rt::va!(edge));
                }
                rt::printf(c"\n".p(), rt::va!());
            }
            if events.is_open() {
                rt::scoped!(JsonObject, event = JsonObject::new());
                (*(*(*(*(*(*(*(*(*event.add_str(string_view::of(c"event"), c"exec".p()))
                    .add(string_view::of(c"file"), path.to_basic_string_view()))
                .add_i32(string_view::of(c"run"), run))
                .add_str(string_view::of(c"outcome"), outcome_name(execution.outcome)))
                .add_i32(string_view::of(c"exit_code"), execution.exit_code))
                .add_i32(string_view::of(c"signal"), execution.signal))
                .add_usize(string_view::of(c"exec_us"), execution.exec_time_us))
                .add_u32(string_view::of(c"edges_hit"), result.edges_hit))
                .add_usize(string_view::of(c"new_edges"), result.new_edges.size()))
                .add_u32(string_view::of(c"found_edges"), runner.coverage().found_edges());
                if print_edges {
                    event.add_array(string_view::of(c"new_edge_list"), result.new_edges.p());
                }
                events.write(event.p());
            }
        }
        if repeat > 1 {
            rt::printf(
                c"%s: %zu edges hit in every run, %zu in at least one run (%zu non-deterministic)\n".p(),
                rt::va!(
                    path.c_str(),
                    edges_in_all_runs.size(),
                    edges_in_any_run.size(),
                    edges_in_any_run.size().wrapping_sub(edges_in_all_runs.size())
                ),
            );
        }
    }
    let stats = runner.stats();
    log(
        LogLevel::Info,
        *LOG.p(),
        c"%llu executions: %llu succeeded, %llu failed, %llu crashed, %llu timed out; %llu spawns".p(),
        rt::va!(
            stats.executions as u64,
            stats.succeeded as u64,
            stats.failed as u64,
            stats.crashed as u64,
            stats.timed_out as u64,
            runner.child().total_spawns() as u64
        ),
    );
    exit_code
}

pub unsafe fn run_exec_plain(p0: *const Flags) -> i32 { run_exec(Ptr::new(p0)) }

pub static EXEC_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: Ptr::new(c"exec".as_ptr()), summary: Ptr::new(c"Run JavaScript files through the target and report coverage".as_ptr()), usage: Ptr::new(c"usage: redline exec --d8=PATH [options] FILE.js...\n\nRuns each file (in order, in the same target process, like the fuzzer\nwould) and prints outcome, execution time and the number of new edges.\n\noptions:\n  --repeat=N         run each file N times and report edge stability\n  --print-output     dump the target's stdout, stderr and fuzzout\n  --print-edges      list the indices of newly found edges\n  --events=FILE      write one JSON object per execution to FILE\n".as_ptr()), run: Some(run_exec_plain) });
