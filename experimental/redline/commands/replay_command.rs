// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/replay_command.cc

use crate::experimental::redline::base::file_util::{list_files, read_file_to_string};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, redline_warn, string_printf};
use crate::experimental::redline::base::time_util::{Stopwatch, wall_clock_now_ms};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::copies::lib::algorithm::set_difference;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{fclose, fopen};
use crate::lib::algorithm;
use crate::lib::algorithm::sort_ptr___wrap_iter;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{UniquePtrScriptRunner, allocator};
use crate::lib::random::MersenneTwisterEngine64;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU32Allocator};

// "redline replay": executes a directory of JavaScript files through the
// target exactly like the fuzzer would import a corpus, and reports the
// coverage reached. This is the Phase 0 acceptance tool: for the same
// corpus and the same d8 the edge counts must match Fuzzilli's.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"replay".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplayTotals {
    pub files: usize,
    pub unreadable: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub crashed: usize,
    pub timed_out: usize,
    pub with_new_edges: usize,
    pub new_edges: usize,
    pub nondeterministic_edges: usize,
    pub determinism_runs: usize,
}

impl ReplayTotals {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            files: 0,
            unreadable: 0,
            succeeded: 0,
            failed: 0,
            crashed: 0,
            timed_out: 0,
            with_new_edges: 0,
            new_edges: 0,
            nondeterministic_edges: 0,
            determinism_runs: 0,
        }
    }
}

/// Re-runs `script` `attempts` times and drops the edges of `new_edges` that
/// are not reached by every run from the coverage state. Returns the number
/// of edges dropped.
pub unsafe fn check_determinism(
    runner: *mut ScriptRunner,
    script: *const basic_string<i8>,
    new_edges: *mut VectorU32Allocator,
    attempts: i32,
    error: *mut basic_string<i8>,
) -> usize {
    rt::scoped!(VectorU32Allocator, flaky = VectorU32Allocator::new());
    let mut i: i32 = 0;
    'outer: while i < attempts && !VectorU32Allocator::empty(new_edges) {
        'next: {
            rt::object!(execution = Execution::construct());
            if !ScriptRunner::run_without_evaluation(
                runner,
                <basic_string<i8>>::to_string_view(script),
                (*ScriptRunner::options(runner)).timeout_us,
                execution,
                error,
            ) {
                break 'outer;
            }
            rt::scoped!(VectorU32Allocator, missing = VectorU32Allocator::new());
            if !Execution::succeeded(execution) {
                // A program that does not reliably succeed does not reliably cover
                // anything either.
                VectorU32Allocator::assign_x(&raw mut missing, new_edges);
            } else {
                {
                    rt::temp!(t, VectorU32Allocator);
                    CoverageMap::missing_edges(t.p(), ScriptRunner::coverage(runner), new_edges);
                    VectorU32Allocator::assign_move(&raw mut missing, t.live());
                }
            }
            if VectorU32Allocator::empty(&raw const missing) {
                break 'next;
            }
            rt::scoped!(VectorU32Allocator, kept = VectorU32Allocator::new());
            set_difference(
                VectorU32Allocator::begin(new_edges),
                VectorU32Allocator::end(new_edges),
                VectorU32Allocator::begin(&raw mut missing),
                VectorU32Allocator::end(&raw mut missing),
                back_inserter::<VectorU32Allocator>(&raw mut kept),
            );
            VectorU32Allocator::swap(new_edges, &raw mut kept);
            VectorU32Allocator::insert_with_last(
                &raw mut flaky,
                __wrap_iter::<*const u32>::from_ptr(VectorU32Allocator::end(&raw mut flaky)),
                VectorU32Allocator::begin(&raw mut missing),
                VectorU32Allocator::end(&raw mut missing),
            );
        }
        i += 1;
    }
    if !VectorU32Allocator::empty(&raw const flaky) {
        CoverageMap::forget_edges(ScriptRunner::coverage(runner), &raw const flaky);
    }
    VectorU32Allocator::size(&raw const flaky)
}

pub unsafe fn run_replay(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
    if !TargetOptions::from_flags(flags, target, error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        return EXIT_USAGE;
    }
    rt::object!(
        VectorStringAllocator,
        inputs = Flags::get_list(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"corpus".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData
            },
            b',' as i8
        )
    );
    let range = Flags::positional(flags);
    for p in rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i) {
        VectorStringAllocator::push_back_string_basic_string_2(inputs, p);
    }
    if VectorStringAllocator::empty(inputs) {
        log(LogLevel::Error, *LOG.p(), c"No corpus given: pass --corpus=DIR or directories".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::local!(suffix, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            suffix,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"suffix".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _suffix = rt::guard(suffix);
    let max_files = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max-files".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        0,
    );
    let shuffle = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"shuffle".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        false,
    );
    let seed = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"seed".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        1,
    ) as usize;
    let determinism = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"determinism".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        0,
    ) as i32;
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
    rt::local!(dump_edges_path, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            dump_edges_path,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dump-edges".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _dump_edges_path = rt::guard(dump_edges_path);
    let progress_every = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"progress-every".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        500,
    );
    rt::scoped!(VectorStringAllocator, files = VectorStringAllocator::new());
    for input in rt::each(VectorStringAllocator::begin(inputs).__i, VectorStringAllocator::end(inputs).__i) {
        rt::object!(VectorStringAllocator, listed = list_files(input, suffix));
        if VectorStringAllocator::empty(listed) {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"No *%s files found in %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(suffix), <basic_string<i8>>::c_str(input)),
            );
        }
        VectorStringAllocator::insert_with_last_string_ptr___wrap_iter_2(
            &raw mut files,
            __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(&raw mut files)),
            VectorStringAllocator::begin(listed),
            VectorStringAllocator::end(listed),
        );
    }
    if shuffle {
        rt::local!(rng = MersenneTwisterEngine64::construct(seed));
        algorithm::shuffle::<basic_string<i8>, MersenneTwisterEngine64, usize>(
            VectorStringAllocator::begin(&raw mut files),
            VectorStringAllocator::end(&raw mut files),
            rng,
        );
    }
    if max_files > 0 && VectorStringAllocator::size(&raw const files) as isize > max_files {
        VectorStringAllocator::resize_usize_3(&raw mut files, max_files as usize);
    }
    if VectorStringAllocator::empty(&raw const files) {
        log(LogLevel::Error, *LOG.p(), c"Nothing to replay".as_ptr(), rt::va!());
        return EXIT_FAILURE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    rt::scoped!(VectorU32Allocator, all_covered_edges = VectorU32Allocator::new());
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
        c"%u edges instrumented; replaying %zu files".as_ptr(),
        rt::va!(
            CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())),
            VectorStringAllocator::size(&raw const files)
        ),
    );
    if JsonlWriter::is_open(&raw const events) {
        rt::object!(header = JsonObject::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            JsonObject::add_usize(
                JsonObject::add(
                    JsonObject::add_i32(
                        JsonObject::add_usize(
                            JsonObject::add_usize(
                                JsonObject::add_u32(
                                    JsonObject::add(
                                        JsonObject::add_str(
                                            JsonObject::add_str(
                                                header,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"event".as_ptr(),
                                                    __size: 5,
                                                    _of: std::marker::PhantomData,
                                                },
                                                c"start".as_ptr(),
                                            ),
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"command".as_ptr(),
                                                __size: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                            c"replay".as_ptr(),
                                        ),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"target".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        <basic_string<i8>>::to_string_view({
                                            TargetOptions::command_line(t.p(), target);
                                            t.live()
                                        }),
                                    ),
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"num_edges".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())),
                                ),
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"files".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                VectorStringAllocator::size(&raw const files),
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"timeout_us".as_ptr(),
                                __size: 10,
                                _of: std::marker::PhantomData,
                            },
                            (*target).timeout_us,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"determinism".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        determinism,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"flags".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Flags::to_string(t_2.p(), flags);
                        t_2.live()
                    }),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"wall_ms".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                wall_clock_now_ms(),
            );
        }
        JsonlWriter::write(&raw mut events, header);
    }
    let stopwatch = Stopwatch::new();
    let mut totals = ReplayTotals::new();
    let mut i: usize = 0;
    while i < VectorStringAllocator::size(&raw const files) {
        'next: {
            let path = VectorStringAllocator::index(&raw mut files, i) as *const basic_string<i8>;
            totals.files = totals.files.wrapping_add(1);
            rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct());
            if !read_file_to_string(path, script, error) {
                redline_warn!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
                totals.unreadable = totals.unreadable.wrapping_add(1);
                break 'next;
            }
            rt::object!(result = ScriptRunnerResult::construct());
            if !ScriptRunner::run(runner.arrow(), <basic_string<i8>>::to_string_view(script), result, error) {
                log(
                    LogLevel::Error,
                    *LOG.p(),
                    c"%s: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(path), <basic_string<i8>>::c_str(error)),
                );
                return EXIT_FAILURE;
            }
            let execution = &raw const (*result).execution;
            match (*execution).outcome {
                Outcome::Succeeded => {
                    totals.succeeded = totals.succeeded.wrapping_add(1);
                }
                Outcome::Failed => {
                    totals.failed = totals.failed.wrapping_add(1);
                }
                Outcome::Crashed => {
                    totals.crashed = totals.crashed.wrapping_add(1);
                    log(
                        LogLevel::Warning,
                        *LOG.p(),
                        c"%s crashed the target (signal %d)".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(path), (*execution).signal),
                    );
                }
                Outcome::TimedOut => {
                    totals.timed_out = totals.timed_out.wrapping_add(1);
                }
            }
            let mut flaky: usize = 0;
            if !VectorU32Allocator::empty(&raw const (*result).new_edges) && determinism > 0 {
                flaky = check_determinism(runner.get(), script, &raw mut (*result).new_edges, determinism, error);
                totals.determinism_runs = totals.determinism_runs.wrapping_add(determinism as usize);
                totals.nondeterministic_edges = totals.nondeterministic_edges.wrapping_add(flaky);
            }
            if !VectorU32Allocator::empty(&raw const (*result).new_edges) {
                VectorU32Allocator::insert_with_last(
                    &raw mut all_covered_edges,
                    __wrap_iter::<*const u32>::from_ptr(VectorU32Allocator::end(&raw mut all_covered_edges)),
                    VectorU32Allocator::begin(&raw mut (*result).new_edges),
                    VectorU32Allocator::end(&raw mut (*result).new_edges),
                );
                totals.with_new_edges = totals.with_new_edges.wrapping_add(1);
                totals.new_edges =
                    totals.new_edges.wrapping_add(VectorU32Allocator::size(&raw const (*result).new_edges));
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::object!(event = JsonObject::construct());
                JsonObject::add_u32(
                    JsonObject::add_usize(
                        JsonObject::add_usize(
                            JsonObject::add_u32(
                                JsonObject::add_usize(
                                    JsonObject::add_i32(
                                        JsonObject::add_i32(
                                            JsonObject::add_str(
                                                JsonObject::add(
                                                    JsonObject::add_usize(
                                                        JsonObject::add_str(
                                                            event,
                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"event".as_ptr(),
                                                                __size: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                            c"file".as_ptr(),
                                                        ),
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"index".as_ptr(),
                                                            __size: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        i,
                                                    ),
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"file".as_ptr(),
                                                        __size: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(path),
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
                            __data: c"flaky_edges".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        flaky,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"found_edges".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                );
                JsonlWriter::write(&raw mut events, event);
            }
            if progress_every > 0 && (i + 1) % progress_every as usize == 0 {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%zu/%zu files, %u edges (%.3f%%), %.1f execs/s".as_ptr(),
                    rt::va!(
                        i + 1,
                        VectorStringAllocator::size(&raw const files),
                        CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                        CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.arrow())) * 100.0,
                        (*ScriptRunner::stats(runner.arrow())).executions as f64
                            / rt::max(Stopwatch::elapsed_seconds(&raw const stopwatch), 1e-9f64)
                    ),
                );
            }
        }
        i += 1;
    }
    let wall_s = Stopwatch::elapsed_seconds(&raw const stopwatch);
    let stats = ScriptRunner::stats(runner.arrow());
    let coverage = ScriptRunner::coverage(runner.arrow()) as *const CoverageMap;
    {
        rt::temp!(t, basic_string<i8>);
        rt::printf(c"replay: %llu files (%llu unreadable): %llu succeeded, %llu failed, %llu crashed, %llu timed out\nreplay: %llu files found new edges; %llu edges found of %u (%.4f%%)%s\nreplay: %llu executions in %.1f s (%.1f execs/s, %.1f ms avg target time), %llu target spawns, %llu infrastructure failures\n".as_ptr(), rt::va!(totals.files as u64, totals.unreadable as u64, totals.succeeded as u64, totals.failed as u64, totals.crashed as u64, totals.timed_out as u64, totals.with_new_edges as u64, CoverageMap::found_edges(coverage) as u64, CoverageMap::num_edges(coverage), CoverageMap::coverage_fraction(coverage) * 100.0, if determinism > 0 {
            string_printf(t.p(), c" after dropping %llu non-deterministic edges".as_ptr(), rt::va!(totals.nondeterministic_edges as u64));
            <basic_string<i8>>::c_str(t.live())
        } else { rt::EMPTY.as_ptr() }, (*stats).executions as u64, wall_s, (*stats).executions as f64 / rt::max(wall_s, 1e-9f64), if (*stats).executions == 0 { 0.0f64 } else { (*stats).total_exec_time_us as f64 / (*stats).executions as f64 / 1000.0 }, ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())) as u64, (*stats).infrastructure_failures as u64));
    }
    if JsonlWriter::is_open(&raw const events) {
        rt::object!(summary = JsonObject::construct());
        JsonObject::add_f64(
            JsonObject::add_usize(
                JsonObject::add_usize(
                    JsonObject::add_usize(
                        JsonObject::add_usize(
                            JsonObject::add_usize(
                                JsonObject::add_f64(
                                    JsonObject::add_u32(
                                        JsonObject::add_u32(
                                            JsonObject::add_usize(
                                                JsonObject::add_usize(
                                                    JsonObject::add_usize(
                                                        JsonObject::add_usize(
                                                            JsonObject::add_usize(
                                                                JsonObject::add_usize(
                                                                    JsonObject::add_usize(
                                                                        JsonObject::add_str(
                                                                            summary,
                                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                                __data: c"event".as_ptr(),
                                                                                __size: 5,
                                                                                _of: std::marker::PhantomData,
                                                                            },
                                                                            c"summary".as_ptr(),
                                                                        ),
                                                                        basic_string_view::<i8, CharTraitsI8> {
                                                                            __data: c"files".as_ptr(),
                                                                            __size: 5,
                                                                            _of: std::marker::PhantomData,
                                                                        },
                                                                        totals.files,
                                                                    ),
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"unreadable".as_ptr(),
                                                                        __size: 10,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    totals.unreadable,
                                                                ),
                                                                basic_string_view::<i8, CharTraitsI8> {
                                                                    __data: c"succeeded".as_ptr(),
                                                                    __size: 9,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                totals.succeeded,
                                                            ),
                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"failed".as_ptr(),
                                                                __size: 6,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                            totals.failed,
                                                        ),
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"crashed".as_ptr(),
                                                            __size: 7,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        totals.crashed,
                                                    ),
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"timed_out".as_ptr(),
                                                        __size: 9,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    totals.timed_out,
                                                ),
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"files_with_new_edges".as_ptr(),
                                                    __size: 20,
                                                    _of: std::marker::PhantomData,
                                                },
                                                totals.with_new_edges,
                                            ),
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"found_edges".as_ptr(),
                                                __size: 11,
                                                _of: std::marker::PhantomData,
                                            },
                                            CoverageMap::found_edges(coverage),
                                        ),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"num_edges".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        CoverageMap::num_edges(coverage),
                                    ),
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"coverage".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    CoverageMap::coverage_fraction(coverage),
                                ),
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"nondeterministic_edges".as_ptr(),
                                    __size: 22,
                                    _of: std::marker::PhantomData,
                                },
                                totals.nondeterministic_edges,
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"executions".as_ptr(),
                                __size: 10,
                                _of: std::marker::PhantomData,
                            },
                            (*stats).executions,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"spawns".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"infrastructure_failures".as_ptr(),
                        __size: 23,
                        _of: std::marker::PhantomData,
                    },
                    (*stats).infrastructure_failures,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"total_exec_us".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                (*stats).total_exec_time_us,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"wall_s".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            wall_s,
        );
        JsonlWriter::write(&raw mut events, summary);
        JsonlWriter::flush(&raw mut events);
    }
    if !<basic_string<i8>>::empty(dump_edges_path) {
        sort_ptr___wrap_iter::<u32>(
            VectorU32Allocator::begin(&raw mut all_covered_edges),
            VectorU32Allocator::end(&raw mut all_covered_edges),
        );
        let f = fopen(<basic_string<i8>>::c_str(dump_edges_path), c"w".as_ptr());
        if !f.is_null() {
            for e in rt::values(
                VectorU32Allocator::begin(&raw mut all_covered_edges).__i,
                VectorU32Allocator::end(&raw mut all_covered_edges).__i,
            ) {
                rt::fprintf(f, c"%u\n".as_ptr(), rt::va!(e));
            }
            fclose(f);
        }
    }
    EXIT_OK
}

pub static REPLAY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"replay".as_ptr(), summary: c"Execute a corpus directory and report the coverage it reaches".as_ptr(), usage: c"usage: redline replay --d8=PATH --corpus=DIR[,DIR...] [options]\n\nRuns every *.js file below the given directories (sorted by path)\nthrough one target process, tracking new edges exactly like the\nfuzzer does when importing a corpus, and prints a summary.\n\noptions:\n  --suffix=.js         file name suffix to replay\n  --max-files=N        stop after N files\n  --shuffle --seed=N   randomize the file order\n  --determinism=N      re-run programs that found new edges N times and\n                       drop edges that are not reached every time\n  --events=FILE        write one JSON object per file to FILE\n  --dump-edges=FILE    write the union of all covered edge indices to FILE\n  --progress-every=N   log progress every N files (default 500)\n".as_ptr(), run: Some(run_replay) });
