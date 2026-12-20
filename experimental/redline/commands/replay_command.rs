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
use crate::experimental::redline::copies::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunner_Result_, ScriptRunner_Stats};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{fclose, fopen};
use crate::lib::__algorithm::set_difference::set_difference_99f2;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u32_ptr;
use crate::src::copies::lib::__vector::vector::vector_u32;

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

// Re-runs `script` `attempts` times and drops the edges of `new_edges` that
// are not reached by every run from the coverage state. Returns the number
// of edges dropped.
pub unsafe fn CheckDeterminism(
    runner: *mut ScriptRunner,
    script: *const string,
    new_edges: *mut vector_u32,
    attempts: i32,
    error: *mut string,
) -> usize {
    let mut flaky = vector_u32::new();
    let _flaky = rt::guard(&raw mut flaky);
    let mut i: i32 = 0;
    'outer: while i < attempts && !vector_u32::empty(new_edges) {
        'next: {
            let mut execution = rt::room!(Execution);
            Execution::ctor(&raw mut execution);
            let _execution = rt::guard(&raw mut execution);
            if !ScriptRunner::RunWithoutEvaluation(
                runner,
                string::to_string_view(script),
                (*ScriptRunner::options(runner)).timeout_us,
                &raw mut execution,
                error,
            ) {
                break 'outer;
            }
            let mut missing = vector_u32::new();
            let _missing = rt::guard(&raw mut missing);
            if !Execution::succeeded(&raw const execution) {
                // A program that does not reliably succeed does not reliably cover
                // anything either.
                vector_u32::__Cr_op_assign_vector_u32_ref_45721(&raw mut missing, new_edges);
            } else {
                {
                    rt::temp!(t_1, vector_u32);
                    CoverageMap::MissingEdges(t_1.p(), ScriptRunner::coverage(runner), new_edges);
                    vector_u32::__Cr_op_assign_vector_u32_ref_1d971(&raw mut missing, t_1.live())
                };
            }
            if vector_u32::empty(&raw const missing) {
                break 'next;
            }
            let mut kept = vector_u32::new();
            let _kept = rt::guard(&raw mut kept);
            set_difference_99f2(
                vector_u32::begin(new_edges),
                vector_u32::end(new_edges),
                vector_u32::begin(&raw mut missing),
                vector_u32::end(&raw mut missing),
                back_inserter_vector_u32(&raw mut kept),
            );
            vector_u32::swap(new_edges, &raw mut kept);
            vector_u32::insert___wrap_iter_u32_ptr_0(
                &raw mut flaky,
                __wrap_iter_const_u32_ptr::new_u32_ptr_0(vector_u32::end(&raw mut flaky)),
                vector_u32::begin(&raw mut missing),
                vector_u32::end(&raw mut missing),
            );
        }
        i = i.wrapping_add(1);
    }
    if !vector_u32::empty(&raw const flaky) {
        CoverageMap::ForgetEdges(ScriptRunner::coverage(runner), &raw const flaky);
    }
    vector_u32::size(&raw const flaky)
}

pub unsafe fn RunReplay(flags: *const Flags) -> i32 {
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
    let mut inputs = rt::room!(vector_string);
    Flags::GetList(&raw mut inputs, flags, string_view { __data_: c"corpus".as_ptr(), __size_: 6 }, b',' as i8);
    let _inputs = rt::guard(&raw mut inputs);
    let range_1: *const vector_string = Flags::positional(flags);
    for p in
        rt::each(vector_string::__Cr_begin_const_912fb(range_1).__i_, vector_string::__Cr_end_const_a4519(range_1).__i_)
    {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut inputs, p);
    }
    if vector_string::__Cr_empty_const_18faa(&raw const inputs) {
        Log(log_level::kError, *kLog.p(), c"No corpus given: pass --corpus=DIR or directories".as_ptr(), rt::va!());
        return kExitUsage;
    }
    let mut suffix = rt::room!(string);
    {
        rt::temp!(t_1, string);
        Flags::GetString(&raw mut suffix, flags, string_view { __data_: c"suffix".as_ptr(), __size_: 6 }, {
            string::ctor_0(t_1.p(), c".js".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        });
    }
    let _suffix = rt::guard(&raw mut suffix);
    let max_files = Flags::GetInt(flags, string_view { __data_: c"max-files".as_ptr(), __size_: 9 }, 0);
    let shuffle = Flags::GetBool(flags, string_view { __data_: c"shuffle".as_ptr(), __size_: 7 }, false);
    let seed = Flags::GetInt(flags, string_view { __data_: c"seed".as_ptr(), __size_: 4 }, 1) as usize;
    let determinism = Flags::GetInt(flags, string_view { __data_: c"determinism".as_ptr(), __size_: 11 }, 0) as i32;
    let mut events_path = rt::room!(string);
    {
        rt::temp!(t_2, string);
        Flags::GetString(&raw mut events_path, flags, string_view { __data_: c"events".as_ptr(), __size_: 6 }, {
            string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            t_2.live()
        });
    }
    let _events_path = rt::guard(&raw mut events_path);
    let mut dump_edges_path = rt::room!(string);
    {
        rt::temp!(t_3, string);
        Flags::GetString(
            &raw mut dump_edges_path,
            flags,
            string_view { __data_: c"dump-edges".as_ptr(), __size_: 10 },
            {
                string::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            },
        );
    }
    let _dump_edges_path = rt::guard(&raw mut dump_edges_path);
    let progress_every = Flags::GetInt(flags, string_view { __data_: c"progress-every".as_ptr(), __size_: 14 }, 500);
    let mut files = vector_string::__Cr_new_5aa64();
    let _files = rt::guard(&raw mut files);
    for input in rt::each(
        vector_string::__Cr_begin_03773(&raw mut inputs).__i_,
        vector_string::__Cr_end_a9b74(&raw mut inputs).__i_,
    ) {
        let mut listed = rt::room!(vector_string);
        ListFiles(&raw mut listed, input, &raw const suffix);
        let _listed = rt::guard(&raw mut listed);
        if vector_string::__Cr_empty_const_18faa(&raw const listed) {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"No *%s files found in %s".as_ptr(),
                rt::va!(string::c_str(&raw const suffix), string::c_str(input)),
            );
        }
        vector_string::insert___wrap_iter_string_ptr_0(
            &raw mut files,
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
                vector_string::__Cr_end_a9b74(&raw mut files),
            ),
            vector_string::__Cr_begin_03773(&raw mut listed),
            vector_string::__Cr_end_a9b74(&raw mut listed),
        );
    }
    if shuffle {
        rt::large!(rng, mt19937_64);
        mt19937_64::ctor(rng, seed);
        shuffle_82f6(
            vector_string::__Cr_begin_03773(&raw mut files),
            vector_string::__Cr_end_a9b74(&raw mut files),
            rng,
        );
    }
    if max_files > 0 && vector_string::__Cr_size_const_b1cb9(&raw const files) as isize > max_files {
        vector_string::__Cr_resize_usize_6cdf6(&raw mut files, max_files as usize);
    }
    if vector_string::__Cr_empty_const_18faa(&raw const files) {
        Log(log_level::kError, *kLog.p(), c"Nothing to replay".as_ptr(), rt::va!());
        return kExitFailure;
    }
    let mut events = JsonlWriter::new();
    let _events = rt::guard(&raw mut events);
    let mut all_covered_edges = vector_u32::new();
    let _all_covered_edges = rt::guard(&raw mut all_covered_edges);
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
        rt::temp!(t_4, string);
        Log(
            log_level::kInfo,
            *kLog.p(),
            c"Target: %s".as_ptr(),
            rt::va!(string::c_str({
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
            vector_string::__Cr_size_const_b1cb9(&raw const files)
        ),
    );
    if JsonlWriter::is_open(&raw const events) {
        let mut header = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut header);
        let _header = rt::guard(&raw mut header);
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            JsonObject::Add_usize(
                JsonObject::Add_string_view(
                    JsonObject::Add_i32(
                        JsonObject::Add_usize(
                            JsonObject::Add_usize(
                                JsonObject::Add_u32(
                                    JsonObject::Add_string_view(
                                        JsonObject::Add_i8_ptr(
                                            JsonObject::Add_i8_ptr(
                                                &raw mut header,
                                                string_view { __data_: c"event".as_ptr(), __size_: 5 },
                                                c"start".as_ptr(),
                                            ),
                                            string_view { __data_: c"command".as_ptr(), __size_: 7 },
                                            c"replay".as_ptr(),
                                        ),
                                        string_view { __data_: c"target".as_ptr(), __size_: 6 },
                                        string::to_string_view({
                                            TargetOptions::CommandLine(t_5.p(), target);
                                            t_5.live()
                                        }),
                                    ),
                                    string_view { __data_: c"num_edges".as_ptr(), __size_: 9 },
                                    CoverageMap::num_edges(ScriptRunner::coverage(runner.op_arrow())),
                                ),
                                string_view { __data_: c"files".as_ptr(), __size_: 5 },
                                vector_string::__Cr_size_const_b1cb9(&raw const files),
                            ),
                            string_view { __data_: c"timeout_us".as_ptr(), __size_: 10 },
                            (*target).timeout_us,
                        ),
                        string_view { __data_: c"determinism".as_ptr(), __size_: 11 },
                        determinism,
                    ),
                    string_view { __data_: c"flags".as_ptr(), __size_: 5 },
                    string::to_string_view({
                        Flags::ToString(t_6.p(), flags);
                        t_6.live()
                    }),
                ),
                string_view { __data_: c"wall_ms".as_ptr(), __size_: 7 },
                WallClockNowMs(),
            )
        };
        JsonlWriter::Write(&raw mut events, &raw const header);
    }
    let stopwatch = Stopwatch::new();
    let mut totals = ReplayTotals::new();
    let mut i: usize = 0;
    while i < vector_string::__Cr_size_const_b1cb9(&raw const files) {
        'next: {
            let path: *const string = vector_string::__Cr_op_index_usize_63c67(&raw mut files, i);
            totals.files = totals.files.wrapping_add(1);
            let mut script = rt::room!(string);
            string::ctor(&raw mut script);
            let _script = rt::guard(&raw mut script);
            if !ReadFileToString(path, &raw mut script, &raw mut error) {
                Log(log_level::kWarning, *kLog.p(), c"%s".as_ptr(), rt::va!(string::c_str(&raw const error)));
                totals.unreadable = totals.unreadable.wrapping_add(1);
                break 'next;
            }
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
                    c"%s: %s".as_ptr(),
                    rt::va!(string::c_str(path), string::c_str(&raw const error)),
                );
                return kExitFailure;
            }
            let execution: *const Execution = &raw const result.execution;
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
                        rt::va!(string::c_str(path), (*execution).signal),
                    );
                }
                outcome::kTimedOut => {
                    totals.timed_out = totals.timed_out.wrapping_add(1);
                }
                _ => {}
            }
            let mut flaky: usize = 0;
            if !vector_u32::empty(&raw const result.new_edges) && determinism > 0 {
                flaky = CheckDeterminism(
                    runner.get(),
                    &raw const script,
                    &raw mut result.new_edges,
                    determinism,
                    &raw mut error,
                );
                totals.determinism_runs = totals.determinism_runs.wrapping_add(determinism as usize);
                totals.nondeterministic_edges = totals.nondeterministic_edges.wrapping_add(flaky);
            }
            if !vector_u32::empty(&raw const result.new_edges) {
                vector_u32::insert___wrap_iter_u32_ptr_0(
                    &raw mut all_covered_edges,
                    __wrap_iter_const_u32_ptr::new_u32_ptr_0(vector_u32::end(&raw mut all_covered_edges)),
                    vector_u32::begin(&raw mut result.new_edges),
                    vector_u32::end(&raw mut result.new_edges),
                );
                totals.with_new_edges = totals.with_new_edges.wrapping_add(1);
                totals.new_edges = totals.new_edges.wrapping_add(vector_u32::size(&raw const result.new_edges));
            }
            if JsonlWriter::is_open(&raw const events) {
                let mut event = rt::room!(JsonObject);
                JsonObject::ctor(&raw mut event);
                let _event = rt::guard(&raw mut event);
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
                                                            &raw mut event,
                                                            string_view { __data_: c"event".as_ptr(), __size_: 5 },
                                                            c"file".as_ptr(),
                                                        ),
                                                        string_view { __data_: c"index".as_ptr(), __size_: 5 },
                                                        i,
                                                    ),
                                                    string_view { __data_: c"file".as_ptr(), __size_: 4 },
                                                    string::to_string_view(path),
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
                        string_view { __data_: c"flaky_edges".as_ptr(), __size_: 11 },
                        flaky,
                    ),
                    string_view { __data_: c"found_edges".as_ptr(), __size_: 11 },
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.op_arrow())),
                );
                JsonlWriter::Write(&raw mut events, &raw const event);
            }
            if progress_every > 0 && rt::rem(i.wrapping_add(1), progress_every as usize) == 0 {
                Log(
                    log_level::kInfo,
                    *kLog.p(),
                    c"%zu/%zu files, %u edges (%.3f%%), %.1f execs/s".as_ptr(),
                    rt::va!(
                        i.wrapping_add(1),
                        vector_string::__Cr_size_const_b1cb9(&raw const files),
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
    let stats: *const ScriptRunner_Stats = ScriptRunner::stats(runner.op_arrow());
    let coverage: *const CoverageMap = ScriptRunner::coverage(runner.op_arrow());
    {
        rt::temp!(t_7, string);
        rt::printf(c"replay: %llu files (%llu unreadable): %llu succeeded, %llu failed, %llu crashed, %llu timed out\nreplay: %llu files found new edges; %llu edges found of %u (%.4f%%)%s\nreplay: %llu executions in %.1f s (%.1f execs/s, %.1f ms avg target time), %llu target spawns, %llu infrastructure failures\n".as_ptr(), rt::va!(totals.files as u64, totals.unreadable as u64, totals.succeeded as u64, totals.failed as u64, totals.crashed as u64, totals.timed_out as u64, totals.with_new_edges as u64, CoverageMap::found_edges(coverage) as u64, CoverageMap::num_edges(coverage), CoverageMap::coverage_fraction(coverage) * 100.0, if determinism > 0 {
            StringPrintf(t_7.p(), c" after dropping %llu non-deterministic edges".as_ptr(), rt::va!(totals.nondeterministic_edges as u64));
            string::c_str(t_7.live())
        } else { rt::EMPTY.as_ptr() }, (*stats).executions as u64, wall_s, (*stats).executions as f64 / rt::max(wall_s, 1e-9f64), if (*stats).executions == 0 { 0.0f64 } else { (*stats).total_exec_time_us as f64 / (*stats).executions as f64 / 1000.0 }, ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())) as u64, (*stats).infrastructure_failures as u64))
    };
    if JsonlWriter::is_open(&raw const events) {
        let mut summary = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut summary);
        let _summary = rt::guard(&raw mut summary);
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
                                                                            &raw mut summary,
                                                                            string_view {
                                                                                __data_: c"event".as_ptr(),
                                                                                __size_: 5,
                                                                            },
                                                                            c"summary".as_ptr(),
                                                                        ),
                                                                        string_view {
                                                                            __data_: c"files".as_ptr(),
                                                                            __size_: 5,
                                                                        },
                                                                        totals.files,
                                                                    ),
                                                                    string_view {
                                                                        __data_: c"unreadable".as_ptr(),
                                                                        __size_: 10,
                                                                    },
                                                                    totals.unreadable,
                                                                ),
                                                                string_view {
                                                                    __data_: c"succeeded".as_ptr(),
                                                                    __size_: 9,
                                                                },
                                                                totals.succeeded,
                                                            ),
                                                            string_view { __data_: c"failed".as_ptr(), __size_: 6 },
                                                            totals.failed,
                                                        ),
                                                        string_view { __data_: c"crashed".as_ptr(), __size_: 7 },
                                                        totals.crashed,
                                                    ),
                                                    string_view { __data_: c"timed_out".as_ptr(), __size_: 9 },
                                                    totals.timed_out,
                                                ),
                                                string_view { __data_: c"files_with_new_edges".as_ptr(), __size_: 20 },
                                                totals.with_new_edges,
                                            ),
                                            string_view { __data_: c"found_edges".as_ptr(), __size_: 11 },
                                            CoverageMap::found_edges(coverage),
                                        ),
                                        string_view { __data_: c"num_edges".as_ptr(), __size_: 9 },
                                        CoverageMap::num_edges(coverage),
                                    ),
                                    string_view { __data_: c"coverage".as_ptr(), __size_: 8 },
                                    CoverageMap::coverage_fraction(coverage),
                                ),
                                string_view { __data_: c"nondeterministic_edges".as_ptr(), __size_: 22 },
                                totals.nondeterministic_edges,
                            ),
                            string_view { __data_: c"executions".as_ptr(), __size_: 10 },
                            (*stats).executions,
                        ),
                        string_view { __data_: c"spawns".as_ptr(), __size_: 6 },
                        ReprlChild::total_spawns(ScriptRunner::child(runner.op_arrow())),
                    ),
                    string_view { __data_: c"infrastructure_failures".as_ptr(), __size_: 23 },
                    (*stats).infrastructure_failures,
                ),
                string_view { __data_: c"total_exec_us".as_ptr(), __size_: 13 },
                (*stats).total_exec_time_us,
            ),
            string_view { __data_: c"wall_s".as_ptr(), __size_: 6 },
            wall_s,
        );
        JsonlWriter::Write(&raw mut events, &raw const summary);
        JsonlWriter::Flush(&raw mut events);
    }
    if !string::empty(&raw const dump_edges_path) {
        sort___wrap_iter_u32_ptr(
            vector_u32::begin(&raw mut all_covered_edges),
            vector_u32::end(&raw mut all_covered_edges),
        );
        let f = fopen(string::c_str(&raw const dump_edges_path), c"w".as_ptr());
        if !f.is_null() {
            for e in rt::values(
                vector_u32::begin(&raw mut all_covered_edges).__i_,
                vector_u32::end(&raw mut all_covered_edges).__i_,
            ) {
                rt::fprintf(f, c"%u\n".as_ptr(), rt::va!(e));
            }
            fclose(f);
        }
    }
    kExitOk
}

pub static kReplayCommand: rt::Const<Command> = rt::Const::new(Command { name: c"replay".as_ptr(), summary: c"Execute a corpus directory and report the coverage it reaches".as_ptr(), usage: c"usage: redline replay --d8=PATH --corpus=DIR[,DIR...] [options]\n\nRuns every *.js file below the given directories (sorted by path)\nthrough one target process, tracking new edges exactly like the\nfuzzer does when importing a corpus, and prints a summary.\n\noptions:\n  --suffix=.js         file name suffix to replay\n  --max-files=N        stop after N files\n  --shuffle --seed=N   randomize the file order\n  --determinism=N      re-run programs that found new edges N times and\n                       drop edges that are not reached every time\n  --events=FILE        write one JSON object per file to FILE\n  --dump-edges=FILE    write the union of all covered edge indices to FILE\n  --progress-every=N   log progress every N files (default 500)\n".as_ptr(), run: Some(RunReplay) });
