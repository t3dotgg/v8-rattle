// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/replay_command.cc

use crate::experimental::redline::base::file_util::{ListFiles, ReadFileToString};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::{Stopwatch, WallClockNowMs};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::copies::lib::__algorithm::shuffle::shuffle_82f6;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{fclose, fopen};
use crate::lib::__algorithm::set_difference::set_difference_99f2;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_string};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

// "redline replay": executes a directory of JavaScript files through the
// target exactly like the fuzzer would import a corpus, and reports the
// coverage reached. This is the Phase 0 acceptance tool: for the same
// corpus and the same d8 the edge counts must match Fuzzilli's.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"replay".as_ptr());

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
pub unsafe fn CheckDeterminism(
    runner: *mut ScriptRunner,
    script: *const basic_string<i8>,
    new_edges: *mut vector_BigO,
    attempts: i32,
    error: *mut basic_string<i8>,
) -> usize {
    let mut flaky = vector_BigO::new();
    let _flaky = rt::guard(&raw mut flaky);
    let mut i: i32 = 0;
    'outer: while i < attempts && !vector_BigO::empty(new_edges) {
        'next: {
            rt::local!(execution, Execution);
            Execution::ctor(execution);
            let _execution = rt::guard(execution);
            if !ScriptRunner::RunWithoutEvaluation(
                runner,
                <basic_string<i8>>::to_string_view(script),
                (*ScriptRunner::options(runner)).timeout_us,
                execution,
                error,
            ) {
                break 'outer;
            }
            let mut missing = vector_BigO::new();
            let _missing = rt::guard(&raw mut missing);
            if !Execution::succeeded(execution) {
                // A program that does not reliably succeed does not reliably cover
                // anything either.
                vector_BigO::__Cr_op_assign_T_d372b(&raw mut missing, new_edges);
            } else {
                {
                    rt::temp!(t_1, vector_BigO);
                    CoverageMap::MissingEdges(t_1.p(), ScriptRunner::coverage(runner), new_edges);
                    vector_BigO::__Cr_op_assign_T_3184f(&raw mut missing, t_1.live());
                }
            }
            if vector_BigO::empty(&raw const missing) {
                break 'next;
            }
            let mut kept = vector_BigO::new();
            let _kept = rt::guard(&raw mut kept);
            set_difference_99f2(
                vector_BigO::begin(new_edges),
                vector_BigO::end(new_edges),
                vector_BigO::begin(&raw mut missing),
                vector_BigO::end(&raw mut missing),
                back_inserter::<vector_BigO>(&raw mut kept),
            );
            vector_BigO::swap(new_edges, &raw mut kept);
            vector_BigO::__Cr_insert_T_T_T_542_c4e87(
                &raw mut flaky,
                __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(&raw mut flaky)),
                vector_BigO::begin(&raw mut missing),
                vector_BigO::end(&raw mut missing),
            );
        }
        i = i.wrapping_add(1);
    }
    if !vector_BigO::empty(&raw const flaky) {
        CoverageMap::ForgetEdges(ScriptRunner::coverage(runner), &raw const flaky);
    }
    vector_BigO::size(&raw const flaky)
}

pub unsafe fn RunReplay(flags: *const Flags) -> i32 {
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
    rt::local!(inputs, vector_string);
    Flags::GetList(
        inputs,
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"corpus".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        b',' as i8,
    );
    let _inputs = rt::guard(inputs);
    let range_1 = Flags::positional(flags);
    for p in rt::each(vector_string::begin_const(range_1).__i_, vector_string::end_const(range_1).__i_) {
        vector_string::__Cr_push_back_string_ref_ccded(inputs, p);
    }
    if vector_string::empty(inputs) {
        Log(log_level::kError, *kLog.p(), c"No corpus given: pass --corpus=DIR or directories".as_ptr(), rt::va!());
        return kExitUsage;
    }
    rt::local!(suffix, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            suffix,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"suffix".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_1.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            },
        );
    }
    let _suffix = rt::guard(suffix);
    let max_files = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-files".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        0,
    );
    let shuffle = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"shuffle".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        false,
    );
    let seed = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seed".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        1,
    ) as usize;
    let determinism = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"determinism".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        0,
    ) as i32;
    rt::local!(events_path, basic_string<i8>);
    {
        rt::temp!(t_2, basic_string<i8>);
        Flags::GetString(
            events_path,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"events".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
        );
    }
    let _events_path = rt::guard(events_path);
    rt::local!(dump_edges_path, basic_string<i8>);
    {
        rt::temp!(t_3, basic_string<i8>);
        Flags::GetString(
            dump_edges_path,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dump-edges".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        );
    }
    let _dump_edges_path = rt::guard(dump_edges_path);
    let progress_every = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"progress-every".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        500,
    );
    let mut files = vector_string::new();
    let _files = rt::guard(&raw mut files);
    for input in rt::each(vector_string::begin(inputs).__i_, vector_string::end(inputs).__i_) {
        rt::local!(listed, vector_string);
        ListFiles(listed, input, suffix);
        let _listed = rt::guard(listed);
        if vector_string::empty(listed) {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"No *%s files found in %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(suffix),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(input)
                ),
            );
        }
        vector_string::insert___wrap_iter_string_ptr_0(
            &raw mut files,
            __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(&raw mut files)),
            vector_string::begin(listed),
            vector_string::end(listed),
        );
    }
    if shuffle {
        rt::local!(rng, mt19937_64);
        mt19937_64::__Cr_ctor_usize_bebf5(rng, seed);
        shuffle_82f6(vector_string::begin(&raw mut files), vector_string::end(&raw mut files), rng);
    }
    if max_files > 0 && vector_string::size(&raw const files) as isize > max_files {
        vector_string::__Cr_resize_usize_6cdf6(&raw mut files, max_files as usize);
    }
    if vector_string::empty(&raw const files) {
        Log(log_level::kError, *kLog.p(), c"Nothing to replay".as_ptr(), rt::va!());
        return kExitFailure;
    }
    let mut events = JsonlWriter::new();
    let _events = rt::guard(&raw mut events);
    let mut all_covered_edges = vector_BigO::new();
    let _all_covered_edges = rt::guard(&raw mut all_covered_edges);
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
        rt::temp!(t_4, basic_string<i8>);
        Log(
            log_level::kInfo,
            *kLog.p(),
            c"Target: %s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                TargetOptions::CommandLine(t_4.p(), target);
                t_4.live()
            })),
        );
    }
    Log(
        log_level::kInfo,
        *kLog.p(),
        c"%u edges instrumented; replaying %zu files".as_ptr(),
        rt::va!(
            CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow())),
            vector_string::size(&raw const files)
        ),
    );
    if JsonlWriter::is_open(&raw const events) {
        rt::local!(header, JsonObject);
        JsonObject::ctor(header);
        let _header = rt::guard(header);
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            JsonObject::Add_usize(
                JsonObject::Add_string_view(
                    JsonObject::Add_i32(
                        JsonObject::Add_usize(
                            JsonObject::Add_usize(
                                JsonObject::Add_u32(
                                    JsonObject::Add_string_view(
                                        JsonObject::Add_i8_ptr(
                                            JsonObject::Add_i8_ptr(
                                                header,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"event".as_ptr(),
                                                    __size_: 5,
                                                    _of: std::marker::PhantomData,
                                                },
                                                c"start".as_ptr(),
                                            ),
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"command".as_ptr(),
                                                __size_: 7,
                                                _of: std::marker::PhantomData,
                                            },
                                            c"replay".as_ptr(),
                                        ),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"target".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        <basic_string<i8>>::to_string_view({
                                            TargetOptions::CommandLine(t_5.p(), target);
                                            t_5.live()
                                        }),
                                    ),
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"num_edges".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow())),
                                ),
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"files".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                vector_string::size(&raw const files),
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"timeout_us".as_ptr(),
                                __size_: 10,
                                _of: std::marker::PhantomData,
                            },
                            (*target).timeout_us,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"determinism".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                        determinism,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"flags".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Flags::ToString(t_6.p(), flags);
                        t_6.live()
                    }),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"wall_ms".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                WallClockNowMs(),
            );
        }
        JsonlWriter::Write(&raw mut events, header);
    }
    let stopwatch = Stopwatch::new();
    let mut totals = ReplayTotals::new();
    let mut i: usize = 0;
    while i < vector_string::size(&raw const files) {
        'next: {
            let path = vector_string::op_index(&raw mut files, i) as *const basic_string<i8>;
            totals.files = totals.files.wrapping_add(1);
            rt::local!(script, basic_string<i8>);
            <basic_string<i8>>::ctor(script);
            let _script = rt::guard(script);
            if !ReadFileToString(path, script, error) {
                Log(
                    log_level::kWarning,
                    *kLog.p(),
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
                totals.unreadable = totals.unreadable.wrapping_add(1);
                break 'next;
            }
            rt::local!(result, ScriptRunner_Result_);
            ScriptRunner_Result_::ctor(result);
            let _result = rt::guard(result);
            if !ScriptRunner::Run(runner.op_arrow(), <basic_string<i8>>::to_string_view(script), result, error) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(error)
                    ),
                );
                return kExitFailure;
            }
            let execution = &raw const (*result).execution;
            match (*execution).outcome {
                outcome::kSucceeded => {
                    totals.succeeded = totals.succeeded.wrapping_add(1);
                }
                outcome::kFailed => {
                    totals.failed = totals.failed.wrapping_add(1);
                }
                outcome::kCrashed => {
                    totals.crashed = totals.crashed.wrapping_add(1);
                    Log(
                        log_level::kWarning,
                        *kLog.p(),
                        c"%s crashed the target (signal %d)".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path), (*execution).signal),
                    );
                }
                outcome::kTimedOut => {
                    totals.timed_out = totals.timed_out.wrapping_add(1);
                }
                _ => {}
            }
            let mut flaky: usize = 0;
            if !vector_BigO::empty(&raw const (*result).new_edges) && determinism > 0 {
                flaky = CheckDeterminism(runner.get(), script, &raw mut (*result).new_edges, determinism, error);
                totals.determinism_runs = totals.determinism_runs.wrapping_add(determinism as usize);
                totals.nondeterministic_edges = totals.nondeterministic_edges.wrapping_add(flaky);
            }
            if !vector_BigO::empty(&raw const (*result).new_edges) {
                vector_BigO::__Cr_insert_T_T_T_542_c4e87(
                    &raw mut all_covered_edges,
                    __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(&raw mut all_covered_edges)),
                    vector_BigO::begin(&raw mut (*result).new_edges),
                    vector_BigO::end(&raw mut (*result).new_edges),
                );
                totals.with_new_edges = totals.with_new_edges.wrapping_add(1);
                totals.new_edges = totals.new_edges.wrapping_add(vector_BigO::size(&raw const (*result).new_edges));
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::local!(event, JsonObject);
                JsonObject::ctor(event);
                let _event = rt::guard(event);
                JsonObject::Add_u32(
                    JsonObject::Add_usize(
                        JsonObject::Add_usize(
                            JsonObject::Add_u32(
                                JsonObject::Add_usize(
                                    JsonObject::Add_i32(
                                        JsonObject::Add_i32(
                                            JsonObject::Add_i8_ptr(
                                                JsonObject::Add_string_view(
                                                    JsonObject::Add_usize(
                                                        JsonObject::Add_i8_ptr(
                                                            event,
                                                            basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"event".as_ptr(),
                                                                __size_: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                            c"file".as_ptr(),
                                                        ),
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"index".as_ptr(),
                                                            __size_: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        i,
                                                    ),
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"file".as_ptr(),
                                                        __size_: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(path),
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
                            __data_: c"flaky_edges".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                        flaky,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"found_edges".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                );
                JsonlWriter::Write(&raw mut events, event);
            }
            if progress_every > 0 && rt::rem(i.wrapping_add(1), progress_every as usize) == 0 {
                Log(
                    log_level::kInfo,
                    *kLog.p(),
                    c"%zu/%zu files, %u edges (%.3f%%), %.1f execs/s".as_ptr(),
                    rt::va!(
                        i.wrapping_add(1),
                        vector_string::size(&raw const files),
                        CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                        CoverageMap::coverage_fraction(ScriptRunner::coverage(runner.op_arrow())) * 100.0,
                        (*ScriptRunner::stats(runner.op_arrow())).executions as f64
                            / rt::max(Stopwatch::ElapsedSeconds(&raw const stopwatch), 1e-9f64)
                    ),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    let wall_s = Stopwatch::ElapsedSeconds(&raw const stopwatch);
    let stats = ScriptRunner::stats(runner.op_arrow());
    let coverage = ScriptRunner::coverage(runner.op_arrow()) as *const CoverageMap;
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::printf(c"replay: %llu files (%llu unreadable): %llu succeeded, %llu failed, %llu crashed, %llu timed out\nreplay: %llu files found new edges; %llu edges found of %u (%.4f%%)%s\nreplay: %llu executions in %.1f s (%.1f execs/s, %.1f ms avg target time), %llu target spawns, %llu infrastructure failures\n".as_ptr(), rt::va!(totals.files as u64, totals.unreadable as u64, totals.succeeded as u64, totals.failed as u64, totals.crashed as u64, totals.timed_out as u64, totals.with_new_edges as u64, CoverageMap::found_edges(coverage) as u64, CoverageMap::num_edges(coverage), CoverageMap::coverage_fraction(coverage) * 100.0, if determinism > 0 {
            StringPrintf(t_7.p(), c" after dropping %llu non-deterministic edges".as_ptr(), rt::va!(totals.nondeterministic_edges as u64));
            <basic_string<i8>>::__Cr_c_str_const_e0295(t_7.live())
        } else { rt::EMPTY.as_ptr() }, (*stats).executions as u64, wall_s, (*stats).executions as f64 / rt::max(wall_s, 1e-9f64), if (*stats).executions == 0 { 0.0f64 } else { (*stats).total_exec_time_us as f64 / (*stats).executions as f64 / 1000.0 }, ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())) as u64, (*stats).infrastructure_failures as u64));
    }
    if JsonlWriter::is_open(&raw const events) {
        rt::local!(summary, JsonObject);
        JsonObject::ctor(summary);
        let _summary = rt::guard(summary);
        JsonObject::Add(
            JsonObject::Add_usize(
                JsonObject::Add_usize(
                    JsonObject::Add_usize(
                        JsonObject::Add_usize(
                            JsonObject::Add_usize(
                                JsonObject::Add(
                                    JsonObject::Add_u32(
                                        JsonObject::Add_u32(
                                            JsonObject::Add_usize(
                                                JsonObject::Add_usize(
                                                    JsonObject::Add_usize(
                                                        JsonObject::Add_usize(
                                                            JsonObject::Add_usize(
                                                                JsonObject::Add_usize(
                                                                    JsonObject::Add_usize(
                                                                        JsonObject::Add_i8_ptr(
                                                                            summary,
                                                                            basic_string_view::<i8, char_traits_i8> {
                                                                                __data_: c"event".as_ptr(),
                                                                                __size_: 5,
                                                                                _of: std::marker::PhantomData,
                                                                            },
                                                                            c"summary".as_ptr(),
                                                                        ),
                                                                        basic_string_view::<i8, char_traits_i8> {
                                                                            __data_: c"files".as_ptr(),
                                                                            __size_: 5,
                                                                            _of: std::marker::PhantomData,
                                                                        },
                                                                        totals.files,
                                                                    ),
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"unreadable".as_ptr(),
                                                                        __size_: 10,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    totals.unreadable,
                                                                ),
                                                                basic_string_view::<i8, char_traits_i8> {
                                                                    __data_: c"succeeded".as_ptr(),
                                                                    __size_: 9,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                totals.succeeded,
                                                            ),
                                                            basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"failed".as_ptr(),
                                                                __size_: 6,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                            totals.failed,
                                                        ),
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"crashed".as_ptr(),
                                                            __size_: 7,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        totals.crashed,
                                                    ),
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"timed_out".as_ptr(),
                                                        __size_: 9,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    totals.timed_out,
                                                ),
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"files_with_new_edges".as_ptr(),
                                                    __size_: 20,
                                                    _of: std::marker::PhantomData,
                                                },
                                                totals.with_new_edges,
                                            ),
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"found_edges".as_ptr(),
                                                __size_: 11,
                                                _of: std::marker::PhantomData,
                                            },
                                            CoverageMap::found_edges(coverage),
                                        ),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"num_edges".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        CoverageMap::num_edges(coverage),
                                    ),
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"coverage".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    CoverageMap::coverage_fraction(coverage),
                                ),
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"nondeterministic_edges".as_ptr(),
                                    __size_: 22,
                                    _of: std::marker::PhantomData,
                                },
                                totals.nondeterministic_edges,
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"executions".as_ptr(),
                                __size_: 10,
                                _of: std::marker::PhantomData,
                            },
                            (*stats).executions,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"spawns".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"infrastructure_failures".as_ptr(),
                        __size_: 23,
                        _of: std::marker::PhantomData,
                    },
                    (*stats).infrastructure_failures,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"total_exec_us".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                (*stats).total_exec_time_us,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"wall_s".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            wall_s,
        );
        JsonlWriter::Write(&raw mut events, summary);
        JsonlWriter::Flush(&raw mut events);
    }
    if !<basic_string<i8>>::__Cr_empty_const_672c8(dump_edges_path) {
        sort___wrap_iter_u32_ptr(
            vector_BigO::begin(&raw mut all_covered_edges),
            vector_BigO::end(&raw mut all_covered_edges),
        );
        let f = fopen(<basic_string<i8>>::__Cr_c_str_const_e0295(dump_edges_path), c"w".as_ptr());
        if !f.is_null() {
            for e in rt::values(
                vector_BigO::begin(&raw mut all_covered_edges).__i_,
                vector_BigO::end(&raw mut all_covered_edges).__i_,
            ) {
                rt::fprintf(f, c"%u\n".as_ptr(), rt::va!(e));
            }
            fclose(f);
        }
    }
    kExitOk
}

pub static kReplayCommand: rt::Const<Command> = rt::Const::new(Command { name: c"replay".as_ptr(), summary: c"Execute a corpus directory and report the coverage it reaches".as_ptr(), usage: c"usage: redline replay --d8=PATH --corpus=DIR[,DIR...] [options]\n\nRuns every *.js file below the given directories (sorted by path)\nthrough one target process, tracking new edges exactly like the\nfuzzer does when importing a corpus, and prints a summary.\n\noptions:\n  --suffix=.js         file name suffix to replay\n  --max-files=N        stop after N files\n  --shuffle --seed=N   randomize the file order\n  --determinism=N      re-run programs that found new edges N times and\n                       drop edges that are not reached every time\n  --events=FILE        write one JSON object per file to FILE\n  --dump-edges=FILE    write the union of all covered edge indices to FILE\n  --progress-every=N   log progress every N files (default 500)\n".as_ptr(), run: Some(RunReplay) });
