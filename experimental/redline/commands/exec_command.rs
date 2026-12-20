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
use crate::lib::memory::{UniquePtrScriptRunner, allocator};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU32Allocator};

// "redline exec": runs one or more JavaScript files through the target and
// reports outcome, timing and coverage for each. The simplest way to check
// what the fuzzer sees for a given program.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"exec".as_ptr());

pub unsafe fn print_output(label: *const i8, text: *const basic_string<i8>) {
    if <basic_string<i8>>::empty(text) {
        return;
    }
    rt::printf(
        c"---- %s (%zu bytes) ----\n%s%s".as_ptr(),
        rt::va!(
            label,
            <basic_string<i8>>::size(text),
            <basic_string<i8>>::c_str(text),
            if *<basic_string<i8>>::back_const(text) as u8 == b'\n' { rt::EMPTY.as_ptr() } else { c"\n".as_ptr() }
        ),
    );
}

pub unsafe fn run_exec(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !TargetOptions::from_flags(flags, target, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    let repeat = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"repeat".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        1,
    ) as i32;
    let print_output = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"print-output".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let print_edges = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"print-edges".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        false,
    );
    rt::local!(events_path, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            events_path,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"events".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _events_path = rt::guard(events_path);
    if VectorStringAllocator::empty(Flags::positional(flags)) {
        log(LogLevel::Error, *LOG.p(), c"No JavaScript files given".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    if !<basic_string<i8>>::empty(events_path)
        && !JsonlWriter::open(&raw mut events, events_path, /* truncate= */ true)
    {
        return EXIT_FAILURE;
    }
    rt::scoped!(UniquePtrScriptRunner, runner = ScriptRunner::create(target, 0, error));
    if !runner.to_bool() || !ScriptRunner::initialize(runner.arrow(), error) {
        redline_error!(*LOG.p(), c"Cannot start target: %s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_FAILURE;
    }
    {
        rt::temp!(t, basic_string<i8>);
        log(
            LogLevel::Info,
            *LOG.p(),
            c"Target: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str({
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
    for path in rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i) {
        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct());
        if !read_file_to_string(path, script, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            exit_code = EXIT_FAILURE;
            continue;
        }
        // For --repeat we track which edges were hit in every run vs. in any
        // run, which is what the fuzzer's determinism check looks at.
        rt::scoped!(VectorU32Allocator, edges_in_all_runs = VectorU32Allocator::new());
        rt::object!(edges_in_any_run = SetU32Allocator::construct());
        for run in 0..repeat {
            rt::object!(result = ScriptRunnerResult::construct());
            if !ScriptRunner::run(runner.arrow(), <basic_string<i8>>::to_string_view(script), result, error) {
                log(
                    LogLevel::Error,
                    *LOG.p(),
                    c"%s: execution failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(path), <basic_string<i8>>::c_str(error)),
                );
                exit_code = EXIT_FAILURE;
                break;
            }
            let execution = &raw const (*result).execution;
            rt::object!(
                VectorU32Allocator,
                current = CoverageMap::current_edges(ScriptRunner::coverage(runner.arrow()))
            );
            if run == 0 {
                VectorU32Allocator::assign_x(&raw mut edges_in_all_runs, current);
            } else {
                rt::scoped!(VectorU32Allocator, intersection = VectorU32Allocator::new());
                set_intersection::<__wrap_iter<*mut u32>, u32>(
                    VectorU32Allocator::begin(&raw mut edges_in_all_runs),
                    VectorU32Allocator::end(&raw mut edges_in_all_runs),
                    VectorU32Allocator::begin(current),
                    VectorU32Allocator::end(current),
                    back_inserter::<VectorU32Allocator>(&raw mut intersection),
                );
                VectorU32Allocator::swap(&raw mut edges_in_all_runs, &raw mut intersection);
            }
            SetU32Allocator::insert_with_last::<__wrap_iter<*mut u32>, (), ()>(
                edges_in_any_run,
                VectorU32Allocator::begin(current),
                VectorU32Allocator::end(current),
            );
            {
                rt::temp!(t, basic_string<i8>);
                rt::printf(
                    c"%s%s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(path),
                        if repeat > 1 {
                            string_printf(t.p(), c" [run %d]".as_ptr(), rt::va!(run + 1));
                            <basic_string<i8>>::c_str(t.live())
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
                    (*result).edges_hit,
                    VectorU32Allocator::size(&raw const (*result).new_edges),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                    CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.arrow())) * 100.0
                ),
            );
            if print_output {
                self::print_output(c"stdout".as_ptr(), &raw const (*execution).stdout_output);
                self::print_output(c"stderr".as_ptr(), &raw const (*execution).stderr_output);
                self::print_output(c"fuzzout".as_ptr(), &raw const (*execution).fuzzout);
            }
            if print_edges && !VectorU32Allocator::empty(&raw const (*result).new_edges) {
                rt::printf(c"new edges:".as_ptr(), rt::va!());
                for edge in rt::values(
                    VectorU32Allocator::begin(&raw mut (*result).new_edges).__i,
                    VectorU32Allocator::end(&raw mut (*result).new_edges).__i,
                ) {
                    rt::printf(c" %u".as_ptr(), rt::va!(edge));
                }
                rt::printf(c"\n".as_ptr(), rt::va!());
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::object!(event = JsonObject::construct());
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
                                                        event,
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"event".as_ptr(),
                                                            __size: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        c"exec".as_ptr(),
                                                    ),
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"file".as_ptr(),
                                                        __size: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(path),
                                                ),
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"run".as_ptr(),
                                                    __size: 3,
                                                    _of: std::marker::PhantomData,
                                                },
                                                run,
                                            ),
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"outcome".as_ptr(),
                                                __size: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                            outcome_name((*execution).outcome),
                                        ),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"exit_code".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        (*execution).exit_code,
                                    ),
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"signal".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    (*execution).signal,
                                ),
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"exec_us".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                (*execution).exec_time_us,
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"edges_hit".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                            (*result).edges_hit,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"new_edges".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        VectorU32Allocator::size(&raw const (*result).new_edges),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"found_edges".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                );
                if print_edges {
                    JsonObject::add_array(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"new_edge_list".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        &raw const (*result).new_edges,
                    );
                }
                JsonlWriter::write(&raw mut events, event);
            }
        }
        if repeat > 1 {
            rt::printf(
                c"%s: %zu edges hit in every run, %zu in at least one run (%zu non-deterministic)\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(path),
                    VectorU32Allocator::size(&raw const edges_in_all_runs),
                    SetU32Allocator::size(edges_in_any_run),
                    SetU32Allocator::size(edges_in_any_run)
                        .wrapping_sub(VectorU32Allocator::size(&raw const edges_in_all_runs))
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
