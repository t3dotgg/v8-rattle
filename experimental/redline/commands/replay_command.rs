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
use crate::lib::algorithm::{shuffle_string, sort_wrap_iter};
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::random::Mt19937_64;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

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
    script: *const string,
    new_edges: *mut vector<u32, allocator<u32>>,
    attempts: i32,
    error: *mut string,
) -> usize {
    rt::scoped!(vector<u32, allocator<u32>>, flaky = vector::<u32, allocator<u32>>::new());
    let mut i: i32 = 0;
    'outer: while i < attempts && !vector::<u32, allocator<u32>>::empty(new_edges) {
        'next: {
            rt::scoped!(Execution, execution = Execution::new());
            if !ScriptRunner::run_without_evaluation(
                runner,
                string::to_string_view(script),
                (*ScriptRunner::options(runner)).timeout_us,
                &raw mut execution,
                error,
            ) {
                break 'outer;
            }
            rt::scoped!(vector<u32, allocator<u32>>, missing = vector::<u32, allocator<u32>>::new());
            if !Execution::succeeded(&raw const execution) {
                // A program that does not reliably succeed does not reliably cover
                // anything either.
                vector::<u32, allocator<u32>>::assign_x(&raw mut missing, new_edges);
            } else {
                {
                    rt::temp!(t, vector<u32, allocator<u32>>);
                    CoverageMap::missing_edges(t.p(), ScriptRunner::coverage(runner), new_edges);
                    vector::<u32, allocator<u32>>::assign_move(&raw mut missing, t.live());
                }
            }
            if vector::<u32, allocator<u32>>::empty(&raw const missing) {
                break 'next;
            }
            rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
            set_difference(
                vector::<u32, allocator<u32>>::begin_mut(new_edges),
                vector::<u32, allocator<u32>>::end_mut(new_edges),
                vector::<u32, allocator<u32>>::begin_mut(&raw mut missing),
                vector::<u32, allocator<u32>>::end_mut(&raw mut missing),
                back_inserter::<vector<u32, allocator<u32>>>(&raw mut kept),
            );
            vector::<u32, allocator<u32>>::swap(new_edges, &raw mut kept);
            vector::<u32, allocator<u32>>::insert_copy_with_last(
                &raw mut flaky,
                __wrap_iter::<*const u32>::from_ptr(vector::<u32, allocator<u32>>::end_mut(&raw mut flaky)),
                vector::<u32, allocator<u32>>::begin_mut(&raw mut missing),
                vector::<u32, allocator<u32>>::end_mut(&raw mut missing),
            );
        }
        i += 1;
    }
    if !vector::<u32, allocator<u32>>::empty(&raw const flaky) {
        CoverageMap::forget_edges(ScriptRunner::coverage(runner), &raw const flaky);
    }
    vector::<u32, allocator<u32>>::size(&raw const flaky)
}

pub unsafe fn run_replay(flags: *const Flags) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, &raw mut error) {
        redline_error!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
        return EXIT_USAGE;
    }
    rt::object!(vector<string, allocator<string>>, inputs = Flags::get_list(flags, string_view::of(c"corpus"), b',' as i8));
    let range = Flags::positional(flags);
    for p in rt::each(
        vector::<string, allocator<string>>::begin(range).__i,
        vector::<string, allocator<string>>::end(range).__i,
    ) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(inputs, p);
    }
    if vector::<string, allocator<string>>::empty(inputs) {
        log(LogLevel::Error, *LOG.p(), c"No corpus given: pass --corpus=DIR or directories".as_ptr(), rt::va!());
        return EXIT_USAGE;
    }
    rt::object!(
        string,
        suffix = Flags::get_string(
            flags,
            string_view::of(c"suffix"),
            &mut rt::scoped(string::with_s(c".js".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    let max_files = Flags::get_int(flags, string_view::of(c"max-files"), 0);
    let shuffle = Flags::get_bool(flags, string_view::of(c"shuffle"), false);
    let seed = Flags::get_int(flags, string_view::of(c"seed"), 1) as usize;
    let determinism = Flags::get_int(flags, string_view::of(c"determinism"), 0) as i32;
    rt::object!(
        string,
        events_path = Flags::get_string(
            flags,
            string_view::of(c"events"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    rt::object!(
        string,
        dump_edges_path = Flags::get_string(
            flags,
            string_view::of(c"dump-edges"),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    let progress_every = Flags::get_int(flags, string_view::of(c"progress-every"), 500);
    rt::scoped!(vector<string, allocator<string>>, files = vector::<string, allocator<string>>::new());
    for input in rt::each(
        vector::<string, allocator<string>>::begin_mut(inputs).__i,
        vector::<string, allocator<string>>::end_mut(inputs).__i,
    ) {
        rt::object!(vector<string, allocator<string>>, listed = list_files(input, suffix));
        if vector::<string, allocator<string>>::empty(listed) {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"No *%s files found in %s".as_ptr(),
                rt::va!(string::c_str(suffix), string::c_str(input)),
            );
        }
        vector::<string, allocator<string>>::insert_copy_with_last_string_2(
            &raw mut files,
            __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(&raw mut files)),
            vector::<string, allocator<string>>::begin_mut(listed),
            vector::<string, allocator<string>>::end_mut(listed),
        );
    }
    if shuffle {
        rt::local!(rng = Mt19937_64::construct(seed));
        shuffle_string::<Mt19937_64>(
            vector::<string, allocator<string>>::begin_mut(&raw mut files),
            vector::<string, allocator<string>>::end_mut(&raw mut files),
            rng,
        );
    }
    if max_files > 0 && vector::<string, allocator<string>>::size(&raw const files) as isize > max_files {
        vector::<string, allocator<string>>::resize_usize_2(&raw mut files, max_files as usize);
    }
    if vector::<string, allocator<string>>::empty(&raw const files) {
        log(LogLevel::Error, *LOG.p(), c"Nothing to replay".as_ptr(), rt::va!());
        return EXIT_FAILURE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    rt::scoped!(vector<u32, allocator<u32>>, all_covered_edges = vector::<u32, allocator<u32>>::new());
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
        c"%u edges instrumented; replaying %zu files".as_ptr(),
        rt::va!(
            CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())),
            vector::<string, allocator<string>>::size(&raw const files)
        ),
    );
    if JsonlWriter::is_open(&raw const events) {
        rt::scoped!(JsonObject, header = JsonObject::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            JsonObject::add_usize(
                JsonObject::add(
                    JsonObject::add_i32(
                        JsonObject::add_usize(
                            JsonObject::add_usize(
                                JsonObject::add_u32(
                                    JsonObject::add(
                                        JsonObject::add_str(
                                            JsonObject::add_str(
                                                &raw mut header,
                                                string_view::of(c"event"),
                                                c"start".as_ptr(),
                                            ),
                                            string_view::of(c"command"),
                                            c"replay".as_ptr(),
                                        ),
                                        string_view::of(c"target"),
                                        string::to_string_view({
                                            TargetOptions::command_line(t.p(), target);
                                            t.live()
                                        }),
                                    ),
                                    string_view::of(c"num_edges"),
                                    CoverageMap::num_edges(ScriptRunner::coverage(runner.arrow())),
                                ),
                                string_view::of(c"files"),
                                vector::<string, allocator<string>>::size(&raw const files),
                            ),
                            string_view::of(c"timeout_us"),
                            (*target).timeout_us,
                        ),
                        string_view::of(c"determinism"),
                        determinism,
                    ),
                    string_view::of(c"flags"),
                    string::to_string_view({
                        Flags::to_string(t_2.p(), flags);
                        t_2.live()
                    }),
                ),
                string_view::of(c"wall_ms"),
                wall_clock_now_ms(),
            );
        }
        JsonlWriter::write(&raw mut events, &raw const header);
    }
    let stopwatch = Stopwatch::new();
    let mut totals = ReplayTotals::new();
    let mut i: usize = 0;
    while i < vector::<string, allocator<string>>::size(&raw const files) {
        'next: {
            let path = vector::<string, allocator<string>>::index_mut(&raw mut files, i) as *const string;
            totals.files = totals.files.wrapping_add(1);
            rt::scoped!(string, script = string::new());
            if !read_file_to_string(path, &raw mut script, &raw mut error) {
                redline_warn!(*LOG.p(), c"%s".as_ptr(), string::c_str(&raw const error));
                totals.unreadable = totals.unreadable.wrapping_add(1);
                break 'next;
            }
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
                    c"%s: %s".as_ptr(),
                    rt::va!(string::c_str(path), string::c_str(&raw const error)),
                );
                return EXIT_FAILURE;
            }
            let execution = &raw const result.execution;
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
                        rt::va!(string::c_str(path), (*execution).signal),
                    );
                }
                Outcome::TimedOut => {
                    totals.timed_out = totals.timed_out.wrapping_add(1);
                }
            }
            let mut flaky: usize = 0;
            if !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges) && determinism > 0 {
                flaky = check_determinism(
                    runner.get(),
                    &raw const script,
                    &raw mut result.new_edges,
                    determinism,
                    &raw mut error,
                );
                totals.determinism_runs = totals.determinism_runs.wrapping_add(determinism as usize);
                totals.nondeterministic_edges = totals.nondeterministic_edges.wrapping_add(flaky);
            }
            if !vector::<u32, allocator<u32>>::empty(&raw const result.new_edges) {
                vector::<u32, allocator<u32>>::insert_copy_with_last(
                    &raw mut all_covered_edges,
                    __wrap_iter::<*const u32>::from_ptr(vector::<u32, allocator<u32>>::end_mut(
                        &raw mut all_covered_edges,
                    )),
                    vector::<u32, allocator<u32>>::begin_mut(&raw mut result.new_edges),
                    vector::<u32, allocator<u32>>::end_mut(&raw mut result.new_edges),
                );
                totals.with_new_edges = totals.with_new_edges.wrapping_add(1);
                totals.new_edges =
                    totals.new_edges.wrapping_add(vector::<u32, allocator<u32>>::size(&raw const result.new_edges));
            }
            if JsonlWriter::is_open(&raw const events) {
                rt::scoped!(JsonObject, event = JsonObject::new());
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
                                                            &raw mut event,
                                                            string_view::of(c"event"),
                                                            c"file".as_ptr(),
                                                        ),
                                                        string_view::of(c"index"),
                                                        i,
                                                    ),
                                                    string_view::of(c"file"),
                                                    string::to_string_view(path),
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
                        string_view::of(c"flaky_edges"),
                        flaky,
                    ),
                    string_view::of(c"found_edges"),
                    CoverageMap::found_edges(ScriptRunner::coverage(runner.arrow())),
                );
                JsonlWriter::write(&raw mut events, &raw const event);
            }
            if progress_every > 0 && (i + 1) % progress_every as usize == 0 {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%zu/%zu files, %u edges (%.3f%%), %.1f execs/s".as_ptr(),
                    rt::va!(
                        i + 1,
                        vector::<string, allocator<string>>::size(&raw const files),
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
        rt::temp!(t, string);
        rt::printf(c"replay: %llu files (%llu unreadable): %llu succeeded, %llu failed, %llu crashed, %llu timed out\nreplay: %llu files found new edges; %llu edges found of %u (%.4f%%)%s\nreplay: %llu executions in %.1f s (%.1f execs/s, %.1f ms avg target time), %llu target spawns, %llu infrastructure failures\n".as_ptr(), rt::va!(totals.files as u64, totals.unreadable as u64, totals.succeeded as u64, totals.failed as u64, totals.crashed as u64, totals.timed_out as u64, totals.with_new_edges as u64, CoverageMap::found_edges(coverage) as u64, CoverageMap::num_edges(coverage), CoverageMap::coverage_fraction(coverage) * 100.0, if determinism > 0 {
            string_printf(t.p(), c" after dropping %llu non-deterministic edges".as_ptr(), rt::va!(totals.nondeterministic_edges as u64));
            string::c_str(t.live())
        } else { rt::EMPTY.as_ptr() }, (*stats).executions as u64, wall_s, (*stats).executions as f64 / rt::max(wall_s, 1e-9f64), if (*stats).executions == 0 { 0.0f64 } else { (*stats).total_exec_time_us as f64 / (*stats).executions as f64 / 1000.0 }, ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())) as u64, (*stats).infrastructure_failures as u64));
    }
    if JsonlWriter::is_open(&raw const events) {
        rt::scoped!(JsonObject, summary = JsonObject::new());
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
                                                                            &raw mut summary,
                                                                            string_view::of(c"event"),
                                                                            c"summary".as_ptr(),
                                                                        ),
                                                                        string_view::of(c"files"),
                                                                        totals.files,
                                                                    ),
                                                                    string_view::of(c"unreadable"),
                                                                    totals.unreadable,
                                                                ),
                                                                string_view::of(c"succeeded"),
                                                                totals.succeeded,
                                                            ),
                                                            string_view::of(c"failed"),
                                                            totals.failed,
                                                        ),
                                                        string_view::of(c"crashed"),
                                                        totals.crashed,
                                                    ),
                                                    string_view::of(c"timed_out"),
                                                    totals.timed_out,
                                                ),
                                                string_view::of(c"files_with_new_edges"),
                                                totals.with_new_edges,
                                            ),
                                            string_view::of(c"found_edges"),
                                            CoverageMap::found_edges(coverage),
                                        ),
                                        string_view::of(c"num_edges"),
                                        CoverageMap::num_edges(coverage),
                                    ),
                                    string_view::of(c"coverage"),
                                    CoverageMap::coverage_fraction(coverage),
                                ),
                                string_view::of(c"nondeterministic_edges"),
                                totals.nondeterministic_edges,
                            ),
                            string_view::of(c"executions"),
                            (*stats).executions,
                        ),
                        string_view::of(c"spawns"),
                        ReprlChild::total_spawns(ScriptRunner::child(runner.arrow())),
                    ),
                    string_view::of(c"infrastructure_failures"),
                    (*stats).infrastructure_failures,
                ),
                string_view::of(c"total_exec_us"),
                (*stats).total_exec_time_us,
            ),
            string_view::of(c"wall_s"),
            wall_s,
        );
        JsonlWriter::write(&raw mut events, &raw const summary);
        JsonlWriter::flush(&raw mut events);
    }
    if !string::empty(dump_edges_path) {
        sort_wrap_iter::<u32>(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut all_covered_edges),
            vector::<u32, allocator<u32>>::end_mut(&raw mut all_covered_edges),
        );
        let f = fopen(string::c_str(dump_edges_path), c"w".as_ptr());
        if !f.is_null() {
            for e in rt::values(
                vector::<u32, allocator<u32>>::begin_mut(&raw mut all_covered_edges).__i,
                vector::<u32, allocator<u32>>::end_mut(&raw mut all_covered_edges).__i,
            ) {
                rt::fprintf(f, c"%u\n".as_ptr(), rt::va!(e));
            }
            fclose(f);
        }
    }
    EXIT_OK
}

pub static REPLAY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: c"replay".as_ptr(), summary: c"Execute a corpus directory and report the coverage it reaches".as_ptr(), usage: c"usage: redline replay --d8=PATH --corpus=DIR[,DIR...] [options]\n\nRuns every *.js file below the given directories (sorted by path)\nthrough one target process, tracking new edges exactly like the\nfuzzer does when importing a corpus, and prints a summary.\n\noptions:\n  --suffix=.js         file name suffix to replay\n  --max-files=N        stop after N files\n  --shuffle --seed=N   randomize the file order\n  --determinism=N      re-run programs that found new edges N times and\n                       drop edges that are not reached every time\n  --events=FILE        write one JSON object per file to FILE\n  --dump-edges=FILE    write the union of all covered edge indices to FILE\n  --progress-every=N   log progress every N files (default 500)\n".as_ptr(), run: Some(run_replay) });
