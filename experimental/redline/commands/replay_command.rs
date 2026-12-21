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
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::runner::{ScriptRunner, ScriptRunnerResult};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::imports::{fclose, fopen};
use crate::lib::algorithm;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::random::Mt19937_64;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// "redline replay": executes a directory of JavaScript files through the
// target exactly like the fuzzer would import a corpus, and reports the
// coverage reached. This is the Phase 0 acceptance tool: for the same
// corpus and the same d8 the edge counts must match Fuzzilli's.

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"replay".as_ptr()));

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
    runner: Ptr<ScriptRunner>,
    script: Ptr<string>,
    new_edges: Ptr<vector<u32, allocator<u32>>>,
    attempts: i32,
    error: Ptr<string>,
) -> usize {
    rt::scoped!(vector<u32, allocator<u32>>, flaky = vector::<u32, allocator<u32>>::new());
    let mut i: i32 = 0;
    'outer: while i < attempts && !new_edges.empty() {
        'next: {
            rt::scoped!(Execution, execution = Execution::new());
            if !runner.run_without_evaluation(
                script.to_basic_string_view(),
                runner.options().timeout_us,
                execution.p(),
                error,
            ) {
                break 'outer;
            }
            rt::scoped!(vector<u32, allocator<u32>>, missing = vector::<u32, allocator<u32>>::new());
            if !execution.succeeded() {
                // A program that does not reliably succeed does not reliably cover
                // anything either.
                missing.assign_value(new_edges);
            } else {
                rt::object!(vector<u32, allocator<u32>>, t = runner.coverage().missing_edges(new_edges));
                missing.assign_move(t);
            }
            if missing.empty() {
                break 'next;
            }
            rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
            set_difference(
                new_edges.begin_mut(),
                new_edges.end_mut(),
                missing.begin_mut(),
                missing.end_mut(),
                back_inserter(kept.p()),
            );
            new_edges.swap(kept.p());
            flaky.insert_copy_with_last(__wrap_iter::from_ptr(flaky.end_mut()), missing.begin_mut(), missing.end_mut());
        }
        i += 1;
    }
    if !flaky.empty() {
        runner.coverage().forget_edges(flaky.p());
    }
    flaky.size()
}

pub unsafe fn run_replay(flags: Ptr<Flags>) -> i32 {
    rt::object!(target = TargetOptions::construct());
    rt::scoped!(string, error = string::new());
    if !TargetOptions::from_flags(flags, target, error.p()) {
        redline_error!(*LOG.p(), c"%s".p(), error.c_str());
        return EXIT_USAGE;
    }
    rt::object!(vector<string, allocator<string>>, inputs = flags.get_list(string_view::of(c"corpus"), b',' as i8));
    let range = flags.positional();
    for p in rt::each(range.begin().__i, range.end().__i) {
        inputs.push_back_copy_3(p);
    }
    if inputs.empty() {
        log(LogLevel::Error, *LOG.p(), c"No corpus given: pass --corpus=DIR or directories".p(), rt::va!());
        return EXIT_USAGE;
    }
    rt::object!(
        string,
        suffix = flags.get_string(
            string_view::of(c"suffix"),
            Ptr::to(&mut rt::scoped(string::with_value(c".js".p(), rt::zeroed!(allocator<i8>))).0)
        )
    );
    let max_files = flags.get_int(string_view::of(c"max-files"), 0);
    let shuffle = flags.get_bool(string_view::of(c"shuffle"), false);
    let seed = flags.get_int(string_view::of(c"seed"), 1) as usize;
    let determinism = flags.get_int(string_view::of(c"determinism"), 0) as i32;
    rt::object!(
        string,
        events_path = flags.get_string(
            string_view::of(c"events"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    rt::object!(
        string,
        dump_edges_path = flags.get_string(
            string_view::of(c"dump-edges"),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0)
        )
    );
    let progress_every = flags.get_int(string_view::of(c"progress-every"), 500);
    rt::scoped!(vector<string, allocator<string>>, files = vector::<string, allocator<string>>::new());
    for input in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
        rt::object!(vector<string, allocator<string>>, listed = list_files(input, suffix));
        if listed.empty() {
            log(LogLevel::Warning, *LOG.p(), c"No *%s files found in %s".p(), rt::va!(suffix.c_str(), input.c_str()));
        }
        files.insert_copy_with_last_wrap_iter_ptr_2(
            __wrap_iter::from_ptr(files.end_mut()),
            listed.begin_mut(),
            listed.end_mut(),
        );
    }
    if shuffle {
        rt::local!(rng = Mt19937_64::construct(seed));
        algorithm::shuffle::<_, _, usize>(files.begin_mut(), files.end_mut(), rng);
    }
    if max_files > 0 && files.size() as isize > max_files {
        files.resize_usize(max_files as usize);
    }
    if files.empty() {
        log(LogLevel::Error, *LOG.p(), c"Nothing to replay".p(), rt::va!());
        return EXIT_FAILURE;
    }
    rt::scoped!(JsonlWriter, events = JsonlWriter::new());
    rt::scoped!(vector<u32, allocator<u32>>, all_covered_edges = vector::<u32, allocator<u32>>::new());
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
    log(
        LogLevel::Info,
        *LOG.p(),
        c"%u edges instrumented; replaying %zu files".p(),
        rt::va!(runner.coverage().num_edges(), files.size()),
    );
    if events.is_open() {
        rt::scoped!(JsonObject, header = JsonObject::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            (*(*(*(*(*(*(*(*header.add_str(string_view::of(c"event"), c"start".p()))
                .add_str(string_view::of(c"command"), c"replay".p()))
            .add(
                string_view::of(c"target"),
                ({
                    target.command_line(t.p());
                    t.live()
                })
                .to_basic_string_view(),
            ))
            .add_u32(string_view::of(c"num_edges"), runner.coverage().num_edges()))
            .add_usize(string_view::of(c"files"), files.size()))
            .add_usize(string_view::of(c"timeout_us"), target.timeout_us))
            .add_i32(string_view::of(c"determinism"), determinism))
            .add(
                string_view::of(c"flags"),
                ({
                    flags.to_string(t_2.p());
                    t_2.live()
                })
                .to_basic_string_view(),
            ))
            .add_usize(string_view::of(c"wall_ms"), wall_clock_now_ms());
        }
        events.write(header.p());
    }
    let stopwatch = Stopwatch::new();
    let mut totals = ReplayTotals::new();
    let mut i: usize = 0;
    while i < files.size() {
        'next: {
            let path = files.index_mut(i);
            totals.files = totals.files.wrapping_add(1);
            rt::scoped!(string, script = string::new());
            if !read_file_to_string(path, script.p(), error.p()) {
                redline_warn!(*LOG.p(), c"%s".p(), error.c_str());
                totals.unreadable = totals.unreadable.wrapping_add(1);
                break 'next;
            }
            rt::scoped!(ScriptRunnerResult, result = ScriptRunnerResult::new());
            if !runner.run(script.to_basic_string_view(), result.p(), error.p()) {
                log(LogLevel::Error, *LOG.p(), c"%s: %s".p(), rt::va!(path.c_str(), error.c_str()));
                return EXIT_FAILURE;
            }
            let execution = result.execution.p();
            match execution.outcome {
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
                        c"%s crashed the target (signal %d)".p(),
                        rt::va!(path.c_str(), execution.signal),
                    );
                }
                Outcome::TimedOut => {
                    totals.timed_out = totals.timed_out.wrapping_add(1);
                }
            }
            let mut flaky: usize = 0;
            if !result.new_edges.empty() && determinism > 0 {
                flaky = check_determinism(runner.get(), script.p(), result.new_edges.p(), determinism, error.p());
                totals.determinism_runs = totals.determinism_runs.wrapping_add(determinism as usize);
                totals.nondeterministic_edges = totals.nondeterministic_edges.wrapping_add(flaky);
            }
            if !result.new_edges.empty() {
                all_covered_edges.insert_copy_with_last(
                    __wrap_iter::from_ptr(all_covered_edges.end_mut()),
                    result.new_edges.begin_mut(),
                    result.new_edges.end_mut(),
                );
                totals.with_new_edges = totals.with_new_edges.wrapping_add(1);
                totals.new_edges = totals.new_edges.wrapping_add(result.new_edges.size());
            }
            if events.is_open() {
                rt::scoped!(JsonObject, event = JsonObject::new());
                (*(*(*(*(*(*(*(*(*(*event.add_str(string_view::of(c"event"), c"file".p()))
                    .add_usize(string_view::of(c"index"), i))
                .add(string_view::of(c"file"), path.to_basic_string_view()))
                .add_str(string_view::of(c"outcome"), outcome_name(execution.outcome)))
                .add_i32(string_view::of(c"exit_code"), execution.exit_code))
                .add_i32(string_view::of(c"signal"), execution.signal))
                .add_usize(string_view::of(c"exec_us"), execution.exec_time_us))
                .add_u32(string_view::of(c"edges_hit"), result.edges_hit))
                .add_usize(string_view::of(c"new_edges"), result.new_edges.size()))
                .add_usize(string_view::of(c"flaky_edges"), flaky))
                .add_u32(string_view::of(c"found_edges"), runner.coverage().found_edges());
                events.write(event.p());
            }
            if progress_every > 0 && (i + 1) % progress_every as usize == 0 {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%zu/%zu files, %u edges (%.3f%%), %.1f execs/s".p(),
                    rt::va!(
                        i + 1,
                        files.size(),
                        runner.coverage().found_edges(),
                        runner.coverage().coverage_fraction() * 100.0,
                        runner.stats().executions as f64 / rt::max(stopwatch.elapsed_seconds(), 1e-9f64)
                    ),
                );
            }
        }
        i += 1;
    }
    let wall_s = stopwatch.elapsed_seconds();
    let stats = runner.stats();
    let coverage = runner.coverage();
    {
        rt::temp!(t, string);
        rt::printf(c"replay: %llu files (%llu unreadable): %llu succeeded, %llu failed, %llu crashed, %llu timed out\nreplay: %llu files found new edges; %llu edges found of %u (%.4f%%)%s\nreplay: %llu executions in %.1f s (%.1f execs/s, %.1f ms avg target time), %llu target spawns, %llu infrastructure failures\n".p(), rt::va!(totals.files as u64, totals.unreadable as u64, totals.succeeded as u64, totals.failed as u64, totals.crashed as u64, totals.timed_out as u64, totals.with_new_edges as u64, coverage.found_edges() as u64, coverage.num_edges(), coverage.coverage_fraction() * 100.0, if determinism > 0 {
            string_printf(t.p(), c" after dropping %llu non-deterministic edges".p(), rt::va!(totals.nondeterministic_edges as u64));
            t.live().c_str()
        } else { Ptr::new(rt::EMPTY.as_ptr()) }, stats.executions as u64, wall_s, stats.executions as f64 / rt::max(wall_s, 1e-9f64), if stats.executions == 0 { 0.0f64 } else { stats.total_exec_time_us as f64 / stats.executions as f64 / 1000.0 }, runner.child().total_spawns() as u64, stats.infrastructure_failures as u64));
    }
    if events.is_open() {
        rt::scoped!(JsonObject, summary = JsonObject::new());
        (*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*summary.add_str(string_view::of(c"event"), c"summary".p()))
            .add_usize(string_view::of(c"files"), totals.files))
        .add_usize(string_view::of(c"unreadable"), totals.unreadable))
        .add_usize(string_view::of(c"succeeded"), totals.succeeded))
        .add_usize(string_view::of(c"failed"), totals.failed))
        .add_usize(string_view::of(c"crashed"), totals.crashed))
        .add_usize(string_view::of(c"timed_out"), totals.timed_out))
        .add_usize(string_view::of(c"files_with_new_edges"), totals.with_new_edges))
        .add_u32(string_view::of(c"found_edges"), coverage.found_edges()))
        .add_u32(string_view::of(c"num_edges"), coverage.num_edges()))
        .add_f64(string_view::of(c"coverage"), coverage.coverage_fraction()))
        .add_usize(string_view::of(c"nondeterministic_edges"), totals.nondeterministic_edges))
        .add_usize(string_view::of(c"executions"), stats.executions))
        .add_usize(string_view::of(c"spawns"), runner.child().total_spawns()))
        .add_usize(string_view::of(c"infrastructure_failures"), stats.infrastructure_failures))
        .add_usize(string_view::of(c"total_exec_us"), stats.total_exec_time_us))
        .add_f64(string_view::of(c"wall_s"), wall_s);
        events.write(summary.p());
        events.flush();
    }
    if !dump_edges_path.empty() {
        sort_wrap_iter(all_covered_edges.begin_mut(), all_covered_edges.end_mut());
        let f = Ptr::new(fopen(dump_edges_path.c_str().raw(), c"w".as_ptr()));
        if !f.is_null() {
            for e in rt::values(all_covered_edges.begin_mut().__i, all_covered_edges.end_mut().__i) {
                rt::fprintf(f, c"%u\n".p(), rt::va!(e));
            }
            fclose(f.raw());
        }
    }
    EXIT_OK
}

pub unsafe fn run_replay_plain(p0: *const Flags) -> i32 { run_replay(Ptr::new(p0)) }

pub static REPLAY_COMMAND: rt::Const<Command> = rt::Const::new(Command { name: Ptr::new(c"replay".as_ptr()), summary: Ptr::new(c"Execute a corpus directory and report the coverage it reaches".as_ptr()), usage: Ptr::new(c"usage: redline replay --d8=PATH --corpus=DIR[,DIR...] [options]\n\nRuns every *.js file below the given directories (sorted by path)\nthrough one target process, tracking new edges exactly like the\nfuzzer does when importing a corpus, and prints a summary.\n\noptions:\n  --suffix=.js         file name suffix to replay\n  --max-files=N        stop after N files\n  --shuffle --seed=N   randomize the file order\n  --determinism=N      re-run programs that found new edges N times and\n                       drop edges that are not reached every time\n  --events=FILE        write one JSON object per file to FILE\n  --dump-edges=FILE    write the union of all covered edge indices to FILE\n  --progress-every=N   log progress every N files (default 500)\n".as_ptr()), run: Some(run_replay_plain) });
