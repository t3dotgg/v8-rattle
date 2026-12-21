// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/fuzzer.cc, experimental/redline/engine/fuzzer.h

use std::marker::PhantomData;
use crate::experimental::redline::base::file_util::{
    base_name, list_files, make_directories, read_file_to_string, write_string_to_file,
};
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{LogLevel, get_log_level, log, redline_error, redline_warn, string_printf};
use crate::experimental::redline::base::time_util::{Stopwatch, monotonic_now_us, wall_clock_now_ms};
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::copies::lib::algorithm::{min_element, remove_if_u32, set_difference};
use crate::experimental::redline::copies::lib::memory::{
    make_unique_minimizer, make_unique_syntax_checker, make_unique_with_2_args, make_unique_worker,
};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::{Component, ComponentStats, format_stats_table};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    SelectionConfig, SelectionOutcome, SelectionOutcomeKind, Selector, SelectorRegistry,
};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, read_targets_file};
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::engine::amplifier::{
    AmplifyRequest, AmplifyResult, AmplifyStrategy, create_amplify_strategy,
};
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
use crate::experimental::redline::engine::crash::{CrashSignature, make_reprl_bundle};
use crate::experimental::redline::engine::d8_flags::{
    D8FlagProfile, combine_d8_flags, effective_target_guided_chance, parse_d8_flag_profile, random_d8_flags,
    target_mutate_chance, target_probe_execs, target_tournament,
};
use crate::experimental::redline::engine::importer::{ImportInfo, ImportOptions, import_source};
use crate::experimental::redline::engine::shared_coverage::SharedCoverage;
use crate::experimental::redline::engine::stages::{
    CaptureTrigger, NUM_STAGES, Stage, StageOptions, StageStats, StageTable, capture_trigger_name, stage_name,
};
use crate::experimental::redline::exec::coverage::{CoverageMap, FeatureKind};
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::count_nodes;
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{begin_generator_usage, generators_used};
use crate::experimental::redline::minimizer::minimizer::{MinimizationResult, Minimizer, MinimizerOptions, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreProbe, RuntimeAssistedMutator};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet};
use crate::experimental::redline::mutators::mutators::apply_mutation;
use crate::imports::{dispose_46, fputs, join, remove, stderr};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::{count_if, replace, set_intersection, sort_wrap_iter};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::bit::popcount;
use crate::lib::chrono::milliseconds;
use crate::lib::deque::deque;
use crate::lib::functional::{function_2, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter};
use crate::lib::map::{MapSignatureInfo, ne};
use crate::lib::memory::{
    ProgramPtr, UniquePtrGeneratorSelector, UniquePtrMutatorSelector, UniquePtrProgram, allocator, default_delete,
    eq_unique_ptr, eq_value_ptrrtcvoid, unique_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::string::{
    BasicStringShortI8, CharTraitsI8, add, add_str_copy, add_string, add_string_copy, add_string_string, string, swap,
};
use crate::lib::string_view::string_view;
use crate::lib::thread::{sleep_for, thread};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::{VectorStringPairString, VectorU32PairF64, VectorU32PairU32, VectorWorker, eq_2, vector};
use crate::src::copies::lib::bit::bit_width;
use rt::{Place as _, Ptr, Text as _};

/// Session-wide counters. Everything a worker does is accounted here (and,
/// per component, in the ComponentStats of mutators/generators/reducers).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStats {
    /// all target executions
    pub executions: atomic<usize, __atomic_base<usize>>,
    /// ... of fresh mutation results
    pub fuzz_executions: atomic<usize, __atomic_base<usize>>,
    /// outcome of fuzz executions
    pub succeeded: atomic<usize, __atomic_base<usize>>,
    pub failed: atomic<usize, __atomic_base<usize>>,
    pub timed_out: atomic<usize, __atomic_base<usize>>,
    pub crashed: atomic<usize, __atomic_base<usize>>,
    /// rejected by the V8 parser
    pub invalid: atomic<usize, __atomic_base<usize>>,
    /// mutator found nothing to do
    pub noop: atomic<usize, __atomic_base<usize>>,
    /// executions with new edges
    pub candidates: atomic<usize, __atomic_base<usize>>,
    /// candidates that failed determinism
    pub flaky: atomic<usize, __atomic_base<usize>>,
    pub corpus_added: atomic<usize, __atomic_base<usize>>,
    pub imports_total: atomic<usize, __atomic_base<usize>>,
    pub imports_added: atomic<usize, __atomic_base<usize>>,
    /// parse error / failed / timed out
    pub imports_failed: atomic<usize, __atomic_base<usize>>,
    /// ran fine, no new edges
    pub imports_redundant: atomic<usize, __atomic_base<usize>>,
    /// crashes reaching new crash edges
    pub unique_crashes: atomic<usize, __atomic_base<usize>>,
    pub duplicate_crashes: atomic<usize, __atomic_base<usize>>,
    /// Crashes of minimizer probes and determinism reruns (--harvest-crashes).
    pub harvested_crashes: atomic<usize, __atomic_base<usize>>,
    /// distinct signatures so far
    pub crash_signatures: atomic<usize, __atomic_base<usize>>,
    /// reproduced in a fresh target
    pub crashes_reproduced: atomic<usize, __atomic_base<usize>>,
    /// only with history
    pub crashes_state_dependent: atomic<usize, __atomic_base<usize>>,
    /// reproduced by the amplify step
    pub crashes_amplified: atomic<usize, __atomic_base<usize>>,
    /// plain d8 runs of the amplify step
    pub amplify_processes: atomic<usize, __atomic_base<usize>>,
    /// State-dependent crashes whose NAME.bundle.js crashed in a plain d8 run.
    pub crashes_bundled: atomic<usize, __atomic_base<usize>>,
    /// plain d8 runs of the bundles
    pub bundle_processes: atomic<usize, __atomic_base<usize>>,
    /// spent on history replays
    pub crash_replay_executions: atomic<usize, __atomic_base<usize>>,
    pub minimizer_tests: atomic<usize, __atomic_base<usize>>,
    pub minimizer_time_us: atomic<usize, __atomic_base<usize>>,
    pub minimizer_nodes_removed: atomic<usize, __atomic_base<usize>>,
    /// result failed verification
    pub minimizer_rejected: atomic<usize, __atomic_base<usize>>,
    pub rerun_executions: atomic<usize, __atomic_base<usize>>,
    /// instrumented runs
    pub explore_executions: atomic<usize, __atomic_base<usize>>,
    /// ... that produced a mutation
    pub explore_applied: atomic<usize, __atomic_base<usize>>,
    pub explore_timeouts: atomic<usize, __atomic_base<usize>>,
    pub exec_time_us: atomic<usize, __atomic_base<usize>>,
    /// AST nodes of executed mutants
    pub fuzz_nodes: atomic<usize, __atomic_base<usize>>,
    /// AST nodes of added corpus programs
    pub corpus_nodes: atomic<usize, __atomic_base<usize>>,
    pub mutation_time_us: atomic<usize, __atomic_base<usize>>,
    pub infrastructure_failures: atomic<usize, __atomic_base<usize>>,
}

impl FuzzerStats {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().executions = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().fuzz_executions = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().succeeded = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().failed = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().timed_out = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crashed = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().invalid = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().noop = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().candidates = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().flaky = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().corpus_added = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().imports_total = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().imports_added = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().imports_failed = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().imports_redundant = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().unique_crashes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().duplicate_crashes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().harvested_crashes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crash_signatures = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crashes_reproduced = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crashes_state_dependent = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crashes_amplified = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().amplify_processes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crashes_bundled = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().bundle_processes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().crash_replay_executions = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().minimizer_tests = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().minimizer_time_us = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().minimizer_nodes_removed = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().minimizer_rejected = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().rerun_executions = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().explore_executions = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().explore_applied = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().explore_timeouts = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().exec_time_us = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().fuzz_nodes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().corpus_nodes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().mutation_time_us = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().infrastructure_failures = atomic::<usize, __atomic_base<usize>>::from_value(0);
    }
}

/// The coordinator of one fuzzing session: owns the configuration, the
/// shared state (corpus, coverage, components, event log) and the worker
/// threads. Each worker owns a target process and mutates/executes
/// independently; the only shared mutable state is the corpus (mutex), the
/// coverage bits (atomics) and the counters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer {
    pub config: FuzzConfig,
    pub stats: FuzzerStats,
    /// per-stage counters
    pub stages: StageTable,
    /// files written per stage
    pub captures: [atomic<usize, __atomic_base<usize>>; NUM_STAGES as usize],
    pub stop: AtomicBool,
    pub failed: AtomicBool,
    pub failure: string,
    pub failure_mutex: mutex,
    pub coverage: SharedCoverage,
    /// Coverage counters and change-based fuzzing (exec/coverage.h): the targets
    /// of --targets, the weight table that the rarity strategy reads, and the
    /// feature ranges for the statistics. Empty without coverage counters.
    pub targets: VectorU32PairF64,
    pub focus: VectorU32PairU32,
    pub feature_weights: unique_ptr<FeatureWeights, default_delete<FeatureWeights>>,
    /// Programs and features that keep_focused() removed.
    pub unfocused_programs: atomic<usize, __atomic_base<usize>>,
    pub unfocused_features: atomic<usize, __atomic_base<usize>>,
    pub geometry: CoverageGeometry,
    pub target_flags_mutex: mutex,
    pub target_flags: vector<TargetFlagEntry, allocator<TargetFlagEntry>>,
    pub has_target_flags: AtomicBool,
    pub target_children_completed: atomic<usize, __atomic_base<usize>>,
    pub target_children_hit: atomic<usize, __atomic_base<usize>>,
    pub corpus: unique_ptr<Corpus, default_delete<Corpus>>,
    pub mutators: unique_ptr<MutatorSet, default_delete<MutatorSet>>,
    pub generators: unique_ptr<GeneratorSet, default_delete<GeneratorSet>>,
    pub minimizer: unique_ptr<Minimizer, default_delete<Minimizer>>,
    /// The configured reducer order (stages.minimize.reducers); empty: the
    /// default order.
    pub minimizer_reducers: vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>,
    pub env: Ptr<Environment>,
    /// owns env when introspected
    pub discovered_env: unique_ptr<Environment, default_delete<Environment>>,
    pub codegen_mutator: Ptr<Mutator>,
    pub prefix_mutator: Ptr<Mutator>,
    pub empty_program: ProgramPtr,
    pub events: JsonlWriter,
    pub start_ms: usize,
    /// Import work queue, drained by the workers before they start fuzzing.
    pub import_files: vector<string, allocator<string>>,
    pub next_import: atomic<usize, __atomic_base<usize>>,
    pub workers_importing: atomic<i32, __atomic_base<i32>>,
    pub crash_mutex: mutex,
    pub crash_hashes: UnorderedSetUsize,
    pub crash_signatures: MapSignatureInfo,
    /// the amplify step (5.8)
    pub amplifier: unique_ptr<AmplifyStrategy, default_delete<AmplifyStrategy>>,
    pub workers: VectorWorker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageGeometry {
    pub counters: bool,
    pub optimized_first: u32,
    pub optimized_count: u32,
    pub bucket_first: u32,
    pub features: u32,
    pub watched: u32,
}

/// Target-guided d8 flag pool for change-based fuzzing with
/// randomize_d8_flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TargetFlagEntry {
    pub args: vector<string, allocator<string>>,
    pub score: f64,
}

impl rt::Destroy for TargetFlagEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetFlagEntry) { TargetFlagEntry::destroy(&*this) }
}

/// Crash bookkeeping, by signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureInfo {
    pub text: string,
    /// crashes seen with this signature
    pub count: i32,
    /// ... whose program was written to disk
    pub saved: i32,
    /// ... that were minimized
    pub minimized: i32,
    /// ... that reproduced in a fresh target
    pub reproduced: i32,
    /// ... that ran the amplify step
    pub amplify: i32,
    pub first_path: string,
    pub first_seen_sec: f64,
}

/// What process_crash should do with a crash, decided under crash_mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashDecision {
    /// this exact program was not seen crashing before
    pub new_source: bool,
    /// write the files
    pub save: bool,
    /// spend minimization budget on it
    pub minimize: bool,
    /// including this crash
    pub signature_count: i32,
}

impl Fuzzer {
    /// Asks all workers to stop after their current step (signal-safe).
    #[inline]
    pub unsafe fn request_stop(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.stop, true, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn stop_requested(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.stop, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn config(&self) -> Ptr<FuzzConfig> { self.config.p() }

    #[inline]
    pub unsafe fn corpus(&self) -> Ptr<Corpus> { self.corpus.deref() }

    #[inline]
    pub unsafe fn mutators(&self) -> Ptr<MutatorSet> { self.mutators.deref() }

    #[inline]
    pub unsafe fn generators(&self) -> Ptr<GeneratorSet> { self.generators.deref() }

    /// Target-guided `d8` flag state for change-based fuzzing.
    #[inline]
    pub unsafe fn set_targets_for_test(&self, targets: Ptr<VectorU32PairF64>) { self.targets.assign_move(targets); }

    #[inline]
    pub unsafe fn target_children_completed(&self) -> usize {
        self.target_children_completed.load(MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn target_children_hit(&self) -> usize { self.target_children_hit.load(MEMORY_ORDER_ACQUIRE) }
}

impl CoverageGeometry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { counters: false, optimized_first: 0, optimized_count: 0, bucket_first: 0, features: 0, watched: 0 }
    }
}

impl TargetFlagEntry {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { args: vector::new_move(other.args.p()), score: other.score }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.args.assign_move_move(other.args.p());
        self.m().score = other.score;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.args.destroy_2(); }
}

impl SignatureInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            text: string::new(),
            count: 0,
            saved: 0,
            minimized: 0,
            reproduced: 0,
            amplify: 0,
            first_path: string::new(),
            first_seen_sec: 0.0,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.first_path.destroy();
        self.text.destroy();
    }
}

impl CrashDecision {
    #[inline]
    pub unsafe fn new() -> Self { Self { new_source: false, save: false, minimize: false, signature_count: 0 } }
}

impl rt::Destroy for Fuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Fuzzer) { Fuzzer::destroy(&*this) }
}

rt::forward!(TargetFlagEntry as NewWithZone<Ptr<TargetFlagEntry>, false, (), (), (), false>: new(other: Ptr<TargetFlagEntry>) -> Self = Self::new_move);
rt::forward!(SignatureInfo as New: new() -> Self = Self::new);

pub static LOG: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub const MAX_SAVED_OUTPUT: usize = 64 * 1024;

/// Keeps the random d8 flags of a target while it lives: a new target
/// process gets the flags of the last one. The reruns, the minimization and
/// the crash triage of a program run with the flags that ran it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagPin {
    pub child: Ptr<ReprlChild>,
    pub was: bool,
}

impl FlagPin {
    #[inline]
    pub unsafe fn construct(&self, child: Ptr<ReprlChild>) {
        self.m().child = child;
        self.m().was = child.pinned();
        self.child.pin_(true);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.child.pin_(self.was); }
}

impl rt::Destroy for FlagPin {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagPin) { FlagPin::destroy(&*this) }
}

/// Runs a function when the scope ends (all exits of a loop iteration).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeExit {
    pub fn_: function_6,
}

impl ScopeExit {
    #[inline]
    pub unsafe fn new(fn_: Ptr<function_6>) -> Self { Self { fn_: function_6::new_move(fn_) } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.fn_.call();
        self.fn_.destroy();
    }
}

impl rt::Destroy for ScopeExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeExit) { ScopeExit::destroy(&*this) }
}

pub trait Name: Sized {
    unsafe fn name(&self) -> string_view;
}

/// {"strategy": NAME, "params": {...}} of a selector as built, for the
/// `start` event.
pub unsafe fn effective_selector<T: Copy, U: Copy>(ret: Ptr<string>, selector: Ptr<Selector<T>>)
where
    Selector<T>: Name,
{
    rt::scoped!(JsonObject, o = JsonObject::new());
    o.add(string_view::of(c"strategy"), <Selector<T> as Name>::name(&selector));
    {
        let a = string_view::of(c"params");
        rt::temp!(t, JsonObject);
        selector.params::<U>(t.p());
        rt::object!(string, t_2 = t.live().to_string());
        o.add_raw(a, t_2.to_basic_string_view());
    }
    o.to_string(ret);
}

pub unsafe fn format_duration(ret: Ptr<string>, seconds: usize) {
    string_printf(
        ret,
        c"%02llu:%02llu:%02llu".p(),
        rt::va!((seconds / 3600) as u64, (seconds / 60 % 60) as u64, (seconds % 60) as u64),
    );
}

pub unsafe fn percent(part: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { 100.0 * part as f64 / total as f64 }
}

pub unsafe fn truncate(ret: Ptr<string>, text: Ptr<string>, limit: usize) {
    if text.size() <= limit {
        *ret.m() = string::new_copy(text);
        return;
    }
    rt::object!(string, t = text.substr(0, limit));
    add_string(ret, t, c"\n... (truncated)\n".p());
}

// ---------------------------------------------------------------------------
// Worker: one thread, one target process.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub fuzzer: Ptr<Fuzzer>,
    pub id: i32,
    pub rng: Random,
    /// random d8 flags (randomize_d8_flags)
    pub flags_rng: Random,
    pub runner: unique_ptr<ScriptRunner, default_delete<ScriptRunner>>,
    pub checker: unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>>,
    pub thread: thread,
    pub consecutive_failures: i32,
    /// target executions of this worker
    pub executions: usize,
    pub history: deque<string>,
    pub history_bytes: usize,
    pub child_target_buckets: vector<u8, allocator<u8>>,
    pub child_target_hits: u32,
    pub child_execs: u32,
}

impl Worker {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.child_target_buckets.destroy();
        self.history.destroy_2::<21, 21>();
        dispose_46(self.thread.p().raw());
        self.checker.destroy::<(), (), (), ()>();
        self.runner.destroy::<(), (), (), ()>();
    }
}

/// Everything learned about one crash, for the report and the event log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashInfo {
    pub signature: CrashSignature,
    /// executions of the target before the crash
    pub child_age: i32,
    /// fresh-target re-executions
    pub reruns: i32,
    /// ... that crashed again
    pub reproduced: i32,
    /// ... with the same signature
    pub same_signature: i32,
    /// the history replay was attempted
    pub replayed: bool,
    /// crashes only behind (part of) the history
    pub state_dependent: bool,
    /// shortest history suffix that reproduces it
    pub history_needed: usize,
    pub history_available: usize,
    pub replay_executions: usize,
    pub minimized: bool,
    pub minimization: MinimizationResult,
    /// the amplify step ran (5.8)
    pub amplify_ran: bool,
    pub amplify: AmplifyResult,
    /// The one-file reproducer of a state-dependent crash (NAME.bundle.js).
    /// empty if Redline did not write it
    pub bundle_path: string,
    /// why there is no bundle, or why the runs stopped
    pub bundle_note: string,
    /// plain d8 runs of the bundle
    pub bundle_runs: i32,
    /// ... that crashed with the same signature
    pub bundle_hits: i32,
}

impl CrashInfo {
    #[inline]
    pub unsafe fn reproducible(&self) -> bool { self.reproduced > 0 }
}

impl rt::Destroy for CrashInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashInfo) { CrashInfo::destroy(&*this) }
}

impl Worker {
    #[inline]
    pub unsafe fn construct(&self, fuzzer: Ptr<Fuzzer>, id: i32) {
        self.m().fuzzer = fuzzer;
        self.m().id = id;
        self.m().rng = Random::new(
            fuzzer.config().seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1),
        );
        self.m().flags_rng = Random::new(
            fuzzer.config().seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1)
                ^ Self::FLAGS_SEED_SALT,
        );
        self.m().runner = unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>::new();
        self.m().checker = unique_ptr::<SyntaxChecker, default_delete<SyntaxChecker>>::new();
        self.m().thread = thread::new();
        self.m().consecutive_failures = 0;
        self.m().executions = 0;
        self.m().history = deque::<string>::new();
        self.m().history_bytes = 0;
        self.m().child_target_buckets = vector::<u8, allocator<u8>>::new();
        self.m().child_target_hits = 0;
        self.m().child_execs = 0;
    }

    /// Starts the target synchronously so that configuration problems are
    /// reported before any thread runs.
    #[inline]
    pub unsafe fn start(&self, error: Ptr<string>) -> bool {
        rt::object!(target = TargetOptions::construct_copy(self.fuzzer.config().target.p()));
        if self.config().randomize_d8_flags {
            // Each new target process gets new random flags (DESIGN.md 5.4).
            target.random_args.assign_move_(Ptr::to(&mut StartClosure { this_: self.p() }));
        }
        self.runner.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ScriptRunner::create(target, self.id, error)).0));
        if eq_unique_ptr(self.runner, Ptr::null()) {
            return false;
        }
        if !self.runner.initialize(error) {
            return false;
        }
        let coverage = self.runner.coverage();
        self.fuzzer.coverage.initialize(
            coverage.num_edges(),
            coverage.bitmap_size(),
            error,
            coverage.counted_edges(),
            coverage.real_edges(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartClosure {
    pub this_: Ptr<Worker>,
}

impl StartClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<vector<string, allocator<string>>>) {
        if !self.this_.fuzzer.targets.empty() && self.this_.child_execs > 0 {
            self.this_.fuzzer.record_target_child(self.this_.child_target_hits > 0);
        }
        self.this_.child_target_buckets.assign_usize(self.this_.fuzzer.targets.size(), Ptr::to(&mut 0));
        self.this_.m().child_target_hits = 0;
        self.this_.m().child_execs = 0;
        self.this_.fuzzer.draw_d8_flags(ret, self.this_.flags_rng.p());
    }
}

impl Worker {
    #[inline]
    pub unsafe fn coverage(&self) -> Ptr<CoverageMap> { self.runner.coverage() }

    #[inline]
    pub unsafe fn launch(&self) {
        let mut t = rt::room!(LaunchClosure);
        rt::object!(
            t_2 = thread::construct_from_launch_closure({
                t = LaunchClosure { this_: self.p() };
                t.p()
            })
        );
        self.thread.assign_move(t_2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LaunchClosure {
    pub this_: Ptr<Worker>,
}

impl LaunchClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.run(); }
}

impl Worker {
    /// Runs the environment introspection script in this worker's target and
    /// returns what it printed on fuzzout. Called before launch().
    #[inline]
    pub unsafe fn introspect(&self, json: Ptr<string>, error: Ptr<string>) -> bool {
        rt::scoped!(Execution, execution = Execution::new());
        let timeout_us: usize = rt::f64_to_usize(self.config().introspect_timeout_ms * 1000.0);
        if !self.runner.run_without_evaluation(Environment::introspection_script(), timeout_us, execution.p(), error) {
            return false;
        }
        if !execution.succeeded() {
            {
                let a = outcome_name(execution.outcome);
                rt::object!(string, t = Self::first_lines(execution.stderr_output.p()));
                rt::object!(string, t_2 = string_printf(c"introspection script %s: %s".p(), rt::va!(a, t.c_str())));
                error.assign_move(t_2);
            }
            return false;
        }
        json.assign_str_str_2(execution.fuzzout.p());
        true
    }

    #[inline]
    pub unsafe fn join(&self) {
        if self.thread.joinable() {
            join(self.thread.p().raw());
        }
    }

    #[inline]
    pub unsafe fn config(&self) -> Ptr<FuzzConfig> { self.fuzzer.config() }

    #[inline]
    pub unsafe fn stats(&self) -> Ptr<FuzzerStats> { self.fuzzer.stats.p() }

    #[inline]
    pub unsafe fn stopping(&self) -> bool { self.fuzzer.stop_requested() }

    /// The syntax checker for minimizer probes: only with syntax_check on
    /// (nullptr makes the minimizer skip the in-process parse).
    #[inline]
    pub unsafe fn probe_checker(&self) -> Ptr<SyntaxChecker> {
        if self.config().syntax_check { self.checker.get() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.checker.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_syntax_checker()).0));
        self.import_phase();
        while !self.stopping() {
            self.fuzz_one();
        }
        if self.config().randomize_d8_flags && !self.fuzzer.targets.empty() && self.child_execs > 0 {
            self.fuzzer.record_target_child(self.child_target_hits > 0);
            self.m().child_execs = 0;
        }
        // Let the target go now; the main thread only joins.
        self.runner.reset::<(), (), (), ()>(Ptr::null());
    }

    // --- execution --------------------------------------------------------

    /// The script that the target runs for `source`: the prelude, then the
    /// program.
    #[inline]
    pub unsafe fn script_for(&self, ret: Ptr<string>, source: Ptr<string>) {
        let prelude = self.config().prelude.p();
        if prelude.empty() {
            *ret.m() = string::new_copy(source);
            return;
        }
        *ret.m() = string::new();
        let _script = rt::guard(ret);
        ret.reserve(prelude.size().wrapping_add(1).wrapping_add(source.size()));
        ret.append(prelude).append_i8(c"\n".p()).append(source);
        core::mem::forget(_script);
    }

    /// Runs `source` behind the prelude without touching per-runner coverage
    /// bookkeeping. Returns false on an infrastructure failure.
    #[inline]
    pub unsafe fn execute(&self, source: Ptr<string>, execution: Ptr<Execution>, mut timeout_us: usize) -> bool {
        if timeout_us == 0 {
            timeout_us = self.config().target.timeout_us;
        }
        rt::scoped!(string, error = string::new());
        let ok: bool = if self.config().prelude.empty() {
            self.runner.run_without_evaluation(source.to_basic_string_view(), timeout_us, execution, error.p())
        } else {
            rt::temp!(t, string);
            self.runner.run_without_evaluation(
                ({
                    self.script_for(t.p(), source);
                    t.live()
                })
                .to_basic_string_view(),
                timeout_us,
                execution,
                error.p(),
            )
        };
        if !ok {
            self.stats().infrastructure_failures.post_inc(0);
            self.history.clear::<21, 21>();
            self.m().consecutive_failures = self.consecutive_failures.wrapping_add(1);
            if self.consecutive_failures >= 10 {
                rt::temp!(t, string);
                self.fuzzer.fail({
                    string_printf(t.p(), c"worker %d: target keeps failing: %s".p(), rt::va!(self.id, error.c_str()));
                    t.live()
                });
            } else {
                log(
                    LogLevel::Warning,
                    LOG.p().cast(),
                    c"worker %d: execution failed: %s".p(),
                    rt::va!(self.id, error.c_str()),
                );
            }
            return false;
        }
        self.m().consecutive_failures = 0;
        self.m().executions = self.executions.wrapping_add(1);
        self.m().child_execs = self.child_execs.wrapping_add(1);
        self.stats().executions.post_inc(0);
        self.stats().exec_time_us.add_assign(execution.exec_time_us);
        self.remember_execution(source);
        if execution.succeeded() {
            self.observe_target_coverage();
        }
        true
    }

    /// The number of target features in `edges` (0 outside change-based fuzzing).
    #[inline]
    pub unsafe fn target_features(edges: Ptr<vector<u32, allocator<u32>>>) -> usize {
        let weights = FeatureWeights::active();
        if weights.is_null() {
            return 0;
        }
        count_if(edges.begin(), edges.end(), move |edge: u32| weights.is_target(edge)) as usize
    }

    /// Tracks per-child target bucket coverage in change-based fuzzing and records
    /// flag combinations that reach target edges or higher hit-count buckets.
    #[inline]
    pub unsafe fn observe_target_coverage(&self) {
        if self.fuzzer.targets.empty() || !self.config().randomize_d8_flags {
            return;
        }
        if self.child_target_buckets.size() != self.fuzzer.targets.size() {
            self.child_target_buckets.assign_usize(self.fuzzer.targets.size(), Ptr::to(&mut 0));
        }
        let mut hit_any = false;
        let mut new_bucket = false;
        let mut i: usize = 0;
        while i < self.fuzzer.targets.size() {
            'next: {
                let count = self.runner.coverage().hit_count(self.fuzzer.targets.index_mut(i).first);
                if count == 0 {
                    break 'next;
                }
                hit_any = true;
                let bit = 1u32.wrapping_shl(CoverageMap::bucket(count.min(255) as u8)) as u8;
                if (*self.child_target_buckets.index_mut(i) & bit) == 0 {
                    *self.child_target_buckets.index_mut(i).m() |= bit;
                    new_bucket = true;
                }
            }
            i += 1;
        }
        if !hit_any {
            return;
        }
        self.m().child_target_hits = self.child_target_hits.wrapping_add(1);
        if !new_bucket {
            return;
        }
        let mut score: f64 = 0.0;
        for i in 0..self.fuzzer.targets.size() {
            let bits = *self.child_target_buckets.index_mut(i);
            if bits != 0 {
                score +=
                    self.fuzzer.targets.index_mut(i).second * (4.0 + popcount(bits) as f64 + bit_width(bits) as f64);
            }
        }
        self.fuzzer.record_target_flags(self.runner.child().random_args(), score);
    }

    /// Respawns an unpinned child in change-based fuzzing when it has run
    /// target_probe_execs executions without reaching a single target edge.
    #[inline]
    pub unsafe fn maybe_respawn_for_targets(&self) {
        if self.fuzzer.targets.empty() || !self.config().randomize_d8_flags {
            return;
        }
        if self.runner.child().pinned() || self.child_target_hits > 0 {
            return;
        }
        let probe = target_probe_execs();
        if probe > 0 && self.runner.child().execs_since_draw() >= probe {
            self.runner.child().kill();
        }
    }

    /// The programs the current target process executed, oldest first (bounded
    /// by crash_history entries and HISTORY_BYTES). A fresh process starts an
    /// empty history; the entry for the execution that killed a process stays
    /// at the end until the next execution.
    #[inline]
    pub unsafe fn remember_execution(&self, source: Ptr<string>) {
        if self.config().crash_history <= 0 {
            return;
        }
        if self.runner.child().execs_since_spawn() <= 1 {
            self.history.clear::<21, 21>();
            self.m().history_bytes = 0;
        }
        self.history.push_back_copy_string(source);
        self.m().history_bytes = self.history_bytes.wrapping_add(source.size());
        while self.history.size() > self.config().crash_history as usize
            || (self.history_bytes > Self::HISTORY_BYTES && self.history.size() > 1)
        {
            self.m().history_bytes = self.history_bytes.wrapping_sub(self.history.front::<21>().size());
            self.history.pop_front::<21>();
        }
    }

    pub const HISTORY_BYTES: usize = 8 * 1024 * 1024;

    /// Timeout for minimizer probes, derived from the execution time of the
    /// program being reduced (stages.minimize.probe_timeout*): generous
    /// enough for JIT-tier variance, short enough that a probe which runs
    /// forever is cheap.
    #[inline]
    pub unsafe fn probe_timeout(&self, exec_time_us: usize) -> usize {
        let c = self.config();
        let mut probe: usize =
            rt::f64_to_usize(c.probe_timeout_factor * exec_time_us as f64 + c.probe_timeout_extra_ms * 1000.0);
        probe = probe.max(rt::f64_to_usize(c.probe_timeout_min_ms * 1000.0));
        probe.min(c.target.timeout_us)
    }

    /// Bookkeeping for a mutant that is not valid JavaScript: per-mutator and
    /// global counters, the verbose event, the capture and the mutant event.
    /// Without the in-process syntax check the verdict comes from the target
    /// (Execution::is_parse_error()).
    #[inline]
    pub unsafe fn count_invalid(
        &self,
        mutator: Ptr<Mutator>,
        detail: Ptr<string>,
        ancestor_id: u32,
        parent: Ptr<Program>,
        source: Ptr<string>,
        message: Ptr<string>,
    ) {
        mutator.stats_mut().invalid.post_inc(0);
        self.stats().invalid.post_inc(0);
        if matches!(get_log_level(), LogLevel::Verbose) {
            rt::scoped!(JsonObject, event = JsonObject::new());
            (*(*event.add_str(string_view::of(c"event"), c"invalid".p()))
                .add(string_view::of(c"mutator"), mutator.name().to_basic_string_view()))
            .add(string_view::of(c"detail"), detail.to_basic_string_view());
            (*(*event.add(string_view::of(c"error"), message.to_basic_string_view()))
                .add_u32(string_view::of(c"parent"), ancestor_id))
            .add_i32(string_view::of(c"worker"), self.id);
            self.fuzzer.log_event(event.p());
        }
        rt::scoped!(JsonObject, why = JsonObject::new());
        why.add(string_view::of(c"error"), message.to_basic_string_view());
        self.capture(
            Stage::Mutate,
            CaptureTrigger::Invalid,
            mutator.name().to_basic_string_view(),
            parent,
            source,
            why.p(),
        );
        self.log_mutant(mutator, detail, ancestor_id, c"invalid".p(), Ptr::null(), 0);
    }

    /// Feedback for the mutator strategy (core/selection.h). "interesting"
    /// is only known after the determinism check, so it is reported as false
    /// here; the strategy can read it later from the mutator's stats.
    #[inline]
    pub unsafe fn report_to_selector(&self, mutator: Ptr<Mutator>, execution: Ptr<Execution>) {
        let mut outcome = SelectionOutcome::new();
        outcome.time_us = execution.exec_time_us;
        match execution.outcome {
            Outcome::Succeeded => {
                outcome.kind = SelectionOutcomeKind::Succeeded;
            }
            Outcome::Failed => {
                outcome.kind = SelectionOutcomeKind::Failed;
            }
            Outcome::TimedOut => {
                outcome.kind = SelectionOutcomeKind::TimedOut;
            }
            Outcome::Crashed => {
                outcome.kind = SelectionOutcomeKind::Crashed;
            }
        }
        self.fuzzer.mutators().selector().on_outcome(mutator, outcome.p());
    }

    #[inline]
    pub unsafe fn account(stats: Ptr<ComponentStats>, execution: Ptr<Execution>) {
        stats.executed.post_inc(0);
        stats.time_us.add_assign(execution.exec_time_us);
        match execution.outcome {
            Outcome::Succeeded => {
                stats.succeeded.post_inc(0);
            }
            Outcome::Failed => {
                stats.failed.post_inc(0);
            }
            Outcome::TimedOut => {
                stats.timed_out.post_inc(0);
            }
            Outcome::Crashed => {
                stats.crashed.post_inc(0);
            }
        }
    }

    #[inline]
    pub unsafe fn account_fuzz_execution(&self, execution: Ptr<Execution>) {
        self.stats().fuzz_executions.post_inc(0);
        match execution.outcome {
            Outcome::Succeeded => {
                self.stats().succeeded.post_inc(0);
            }
            Outcome::Failed => {
                self.stats().failed.post_inc(0);
            }
            Outcome::TimedOut => {
                self.stats().timed_out.post_inc(0);
            }
            Outcome::Crashed => {
                self.stats().crashed.post_inc(0);
            }
        }
    }

    // --- import -----------------------------------------------------------

    #[inline]
    pub unsafe fn import_phase(&self) {
        self.fuzzer.workers_importing.post_inc(0);
        rt::scoped!(ImportOptions, options = ImportOptions::new());
        options.root.assign_str_str_2(self.config().import_root.p());
        while !self.stopping() {
            let index = self.fuzzer.next_import.fetch_add(1, MEMORY_ORDER_SEQ_CST);
            if index >= self.fuzzer.import_files.size() {
                break;
            }
            self.import_file(self.fuzzer.import_files.index_mut(index), options.p());
        }
        self.fuzzer.workers_importing.post_dec(0);
    }

    #[inline]
    pub unsafe fn import_file(&self, path: Ptr<string>, options: Ptr<ImportOptions>) {
        self.maybe_respawn_for_targets();
        self.stats().imports_total.post_inc(0);
        rt::scoped!(JsonObject, event = JsonObject::new());
        (*(*event.add_str(string_view::of(c"event"), c"import".p()))
            .add(string_view::of(c"file"), path.to_basic_string_view()))
        .add_i32(string_view::of(c"worker"), self.id);
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(path, source.p(), error.p()) {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(
                (*event.add_str(string_view::of(c"result"), c"unreadable".p()))
                    .add(string_view::of(c"error"), error.to_basic_string_view()),
            );
            return;
        }
        rt::scoped!(ImportInfo, info = ImportInfo::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = import_source(source.to_basic_string_view(), path, options, info.p(), error.p()));
        if eq_unique_ptr(tree, Ptr::null()) {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(
                (*event.add_str(string_view::of(c"result"), c"parse_error".p()))
                    .add(string_view::of(c"error"), error.to_basic_string_view()),
            );
            return;
        }
        if !info.inlined.empty() {
            event.add_array_string(string_view::of(c"inlined"), info.inlined.p());
        }
        if !info.dropped.empty() {
            event.add_array_string(string_view::of(c"dropped_loads"), info.dropped.p());
        }
        rt::scoped!(Lineage, lineage = Lineage::new());
        lineage.origin.assign_str_2(c"import".p());
        lineage.detail.assign_str_str_2(path);
        lineage.worker = self.id;
        rt::scoped!(
            ProgramPtr,
            program = Program::from_tree(
                unique_ptr::new_move(tree.p()),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0)
            )
        );
        rt::scoped!(string, message = string::new());
        if !self.checker.accepts(program.source().to_basic_string_view(), message.p()) {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(
                (*event.add_str(string_view::of(c"result"), c"syntax_error".p()))
                    .add(string_view::of(c"error"), message.to_basic_string_view()),
            );
            return;
        }
        rt::scoped!(Execution, execution = Execution::new());
        if !self.execute(program.source(), execution.p(), 0) {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(event.add_str(string_view::of(c"result"), c"infrastructure_failure".p()));
            return;
        }
        event.add_f64(string_view::of(c"exec_time_ms"), execution.exec_time_us as f64 / 1000.0);
        if execution.crashed() {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(event.add_str(string_view::of(c"result"), c"crashed".p()));
            self.process_crash(program.source(), program.deref(), execution.p(), lineage.p());
            return;
        }
        if !execution.succeeded() {
            self.stats().imports_failed.post_inc(0);
            event.add_str(
                string_view::of(c"result"),
                if execution.timed_out() { c"timed_out".p() } else { c"failed".p() },
            );
            {
                let a = string_view::of(c"stderr");
                rt::object!(
                    string,
                    t = Self::first_lines(if execution.stderr_output.empty() {
                        execution.stdout_output.p()
                    } else {
                        execution.stderr_output.p()
                    })
                );
                event.add(a, t.to_basic_string_view());
            }
            self.fuzzer.log_event(event.p());
            return;
        }
        rt::object!(vector<u32, allocator<u32>>, claimed = self.fuzzer.coverage.claim_new_edges(self.runner.coverage().bitmap()));
        self.fuzzer.keep_focused(claimed);
        if claimed.empty() && !self.config().import_all {
            self.stats().imports_redundant.post_inc(0);
            self.fuzzer.log_event(event.add_str(string_view::of(c"result"), c"redundant".p()));
            return;
        }
        rt::scoped!(
            ProgramPtr,
            added = self.commit(
                ProgramPtr::new_copy(program),
                Ptr::to(&mut rt::scoped(vector::new_move(claimed)).0),
                execution.p(),
                self.config().minimize_imports,
                /* mutator= */ Ptr::null()
            )
        );
        if eq_value_ptrrtcvoid(added, Ptr::null()) {
            self.stats().imports_failed.post_inc(0);
            self.fuzzer.log_event(event.add_str(string_view::of(c"result"), c"flaky".p()));
            return;
        }
        self.stats().imports_added.post_inc(0);
        self.fuzzer.log_event(
            (*(*event.add_str(string_view::of(c"result"), c"added".p()))
                .add_u32(string_view::of(c"id"), added.arrow().id))
            .add_usize(string_view::of(c"edges"), added.arrow().edges.size()),
        );
    }

    #[inline]
    pub unsafe fn first_lines(ret: Ptr<string>, text: Ptr<string>) {
        let mut end: usize = 0;
        let mut lines: i32 = 0;
        while lines < 3 && end < text.size() {
            let nl = text.find_2(b'\n' as i8, end);
            end = if nl == usize::MAX { text.size() } else { nl.wrapping_add(1) };
            lines += 1;
        }
        text.substr(ret, 0, end.min(400));
        let _out = rt::guard(ret);
        while !ret.empty() && (*ret.back_mut() as u8 == b'\n' || *ret.back_mut() == 13) {
            ret.pop_back();
        }
        core::mem::forget(_out);
    }

    // --- fuzzing ----------------------------------------------------------

    #[inline]
    pub unsafe fn fuzz_one(&self) {
        self.maybe_respawn_for_targets();
        let corpus = self.fuzzer.corpus();
        let pick_time = Stopwatch::new();
        rt::scoped!(ProgramPtr, parent = corpus.pick(self.rng.p()));
        let mut from_empty = false;
        if eq_value_ptrrtcvoid(parent, Ptr::null())
            || (corpus.size() < self.config().initial_programs as usize && self.rng.coin())
        {
            parent.assign(self.fuzzer.empty_program);
            from_empty = true;
        }
        let st = self.stage(Stage::Pick);
        st.invocations.post_inc(0);
        st.time_us.add_assign(pick_time.elapsed_us());
        if !from_empty {
            st.successes.post_inc(0);
        }
        if self.config().stage(Stage::Pick).events {
            rt::scoped!(JsonObject, event = JsonObject::new());
            (*(*event.add_str(string_view::of(c"event"), c"pick".p())).add_i32(string_view::of(c"worker"), self.id))
                .add_u32(string_view::of(c"program"), if from_empty { 0 } else { parent.arrow().id });
            self.fuzzer.log_event(event.p());
        }
        // The corpus program the chain of consecutive mutations started from
        // (the scheduler's feedback and the lineage refer to it), and the
        // number of mutations applied since.
        rt::scoped!(ProgramPtr, ancestor = ProgramPtr::new_copy(parent));
        let mut chain: i32 = 0;
        let env = self.fuzzer.env;
        let mutators = self.fuzzer.mutators();
        let generators = self.fuzzer.generators();
        // Fresh values at the top of the parent give every mutation of the chain
        // something new to work with (Fuzzilli's buildPrefix()). The prefix is
        // not a mutation of its own: it is only executed as part of the first
        // child, and the minimizer drops whatever ends up unused. The empty
        // program gets a prefix too, unless `prefix_from_scratch` is false.
        if (!from_empty || self.config().prefix_from_scratch)
            && self.config().value_prefix
            && !self.fuzzer.prefix_mutator.is_null()
        {
            let prefix_time = Stopwatch::new();
            rt::scoped!(string, detail = string::new());
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, prefixed = apply_mutation(self.fuzzer.prefix_mutator, parent.deref(), Ptr::to(&mut rt::scoped(ProgramPtr::from_ptrrtcvoid(Ptr::null())).0), self.rng.p(), env, generators, 1, detail.p(), Ptr::null()));
            let st = self.stage(Stage::Prefix);
            st.invocations.post_inc(0);
            st.time_us.add_assign(prefix_time.elapsed_us());
            if !eq_unique_ptr(prefixed, Ptr::null()) {
                st.successes.post_inc(0);
                parent.assign_shared_ptr(Ptr::to(
                    &mut rt::scoped(Program::from_tree(
                        unique_ptr::new_move(prefixed.p()),
                        Ptr::to(&mut rt::scoped(Lineage::new_copy(parent.arrow().lineage())).0),
                    ))
                    .0,
                ));
            } else {
                self.capture(
                    Stage::Prefix,
                    CaptureTrigger::Noop,
                    string_view::of(c"Prefix"),
                    parent.get(),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                    ),
                    Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                );
            }
            if self.config().stage(Stage::Prefix).events {
                rt::scoped!(JsonObject, event = JsonObject::new());
                (*(*event.add_str(string_view::of(c"event"), c"prefix".p()))
                    .add_i32(string_view::of(c"worker"), self.id))
                .add_u32(string_view::of(c"program"), ancestor.arrow().id);
                (*event.add_bool(string_view::of(c"applied"), !eq_unique_ptr(prefixed, Ptr::null())))
                    .add(string_view::of(c"detail"), detail.to_basic_string_view());
                self.fuzzer.log_event(event.p());
            }
        }
        // A chain from the empty program uses only CodeGen for its first
        // `scratch_codegen_links` links that run without an error.
        let mut scratch_links: i32 = if from_empty { self.config().scratch_codegen_links } else { 0 };
        let mut round: i32 = 0;
        while round < self.config().consecutive_mutations && !self.stopping() {
            'next: {
                let mut mutator: Ptr<Mutator> = if scratch_links > 0 {
                    self.fuzzer.codegen_mutator
                } else {
                    mutators.pick(self.rng.p(), corpus.size() >= 2)
                };
                if mutator.is_null() {
                    return;
                }
                rt::scoped!(ProgramPtr, partner = ProgramPtr::new());
                if mutator.needs_partner() {
                    partner.assign_move(Ptr::to(&mut rt::scoped(corpus.pick_partner(parent.deref(), self.rng.p())).0));
                    if eq_value_ptrrtcvoid(partner, Ptr::null()) {
                        break 'next;
                    }
                }
                let mutation_time = Stopwatch::new();
                let stage_time = Stopwatch::new(); // the whole mutate stage: mutate, check syntax, execute
                let mutate_stage = self.stage(Stage::Mutate);
                mutate_stage.invocations.post_inc(0);
                rt::scoped!(string, detail = string::new());
                rt::scoped!(vector<ExploreProbe, allocator<ExploreProbe>>, probes = vector::<ExploreProbe, allocator<ExploreProbe>>::new());
                // Sub-mutations per application: a fixed number if configured,
                // otherwise 1..max_simultaneous() like Fuzzilli's
                // BaseInstructionMutator (Int.random(in: 1...maxSimultaneousMutations)).
                let mut rounds = self.config().mutation_rounds;
                if rounds <= 0 {
                    rounds = 1i32.wrapping_add(self.rng.index(mutator.max_simultaneous().max(1) as usize) as i32);
                }
                begin_generator_usage();
                let spent_before = self.executions;
                rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = apply_mutation(mutator, parent.deref(), partner.p(), self.rng.p(), env, generators, rounds, detail.p(), probes.p()));
                // The generators this mutation used share the credit for its result.
                rt::object!(vector<Ptr<Generator>, allocator<Ptr<Generator>>>, used_generators = generators_used());
                // Every target execution of this step (the mutant, instrumented
                // probe runs, determinism reruns, minimizer runs, crash triage)
                // counts as spent by the mutator and by the generators it used.
                let _credit_spent = rt::scoped({
                    rt::object!(
                        function_6,
                        t = function_6::construct::<FuzzOneClosure>(FuzzOneClosure {
                            this_: self.p(),
                            spent_before: spent_before.p(),
                            mutator: mutator.p(),
                            used_generators
                        })
                    );
                    ScopeExit::new(t)
                });
                let a = mutation_time.elapsed_us();
                self.stats().mutation_time_us.add_assign(a);
                if eq_unique_ptr(tree, Ptr::null()) {
                    self.stats().noop.post_inc(0);
                    mutate_stage.time_us.add_assign(stage_time.elapsed_us());
                    self.capture(
                        Stage::Mutate,
                        CaptureTrigger::Noop,
                        mutator.name().to_basic_string_view(),
                        parent.get(),
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                Ptr::new(rt::EMPTY.as_ptr()),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                    );
                    self.log_mutant(mutator, detail.p(), ancestor.arrow().id, c"noop".p(), Ptr::null(), 0);
                    break 'next;
                }
                if mutator.dyn_runtime_assisted() {
                    let mut crashed = false;
                    if !self.complete_runtime_assisted(mutator, tree.get(), probes.p(), detail.p(), crashed.p()) {
                        mutate_stage.time_us.add_assign(stage_time.elapsed_us());
                        if crashed {
                            return;
                        }
                        self.stats().noop.post_inc(0);
                        self.capture(
                            Stage::Mutate,
                            CaptureTrigger::Noop,
                            mutator.name().to_basic_string_view(),
                            parent.get(),
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    Ptr::new(rt::EMPTY.as_ptr()),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                            Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                        );
                        self.log_mutant(mutator, detail.p(), ancestor.arrow().id, c"noop".p(), Ptr::null(), 0);
                        break 'next;
                    }
                }
                rt::object!(string, source = print(tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
                rt::scoped!(string, message = string::new());
                if self.config().syntax_check && !self.checker.accepts(source.to_basic_string_view(), message.p()) {
                    self.count_invalid(mutator, detail.p(), ancestor.arrow().id, parent.get(), source, message.p());
                    mutate_stage.time_us.add_assign(stage_time.elapsed_us());
                    break 'next;
                }
                rt::scoped!(Execution, execution = Execution::new());
                if !self.execute(source, execution.p(), 0) {
                    if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
                        &self.fuzzer.failed,
                        MEMORY_ORDER_SEQ_CST,
                    ) {
                        return;
                    }
                    break 'next;
                }
                if !self.config().syntax_check && execution.is_parse_error() {
                    // The target did the parsing: same verdict, no in-process V8.
                    {
                        rt::temp!(t, string);
                        self.count_invalid(mutator, detail.p(), ancestor.arrow().id, parent.get(), source, {
                            execution.exception_signature(t.p());
                            t.live()
                        });
                    }
                    mutate_stage.time_us.add_assign(stage_time.elapsed_us());
                    break 'next;
                }
                Self::account(mutator.stats_mut(), execution.p());
                for g in rt::values(used_generators.begin().__i, used_generators.end().__i) {
                    Self::account(g.stats_mut(), execution.p());
                }
                self.account_fuzz_execution(execution.p());
                self.report_to_selector(mutator, execution.p());
                let a_2 = count_nodes(tree.root().cast());
                self.stats().fuzz_nodes.add_assign(a_2);
                mutate_stage.executions.post_inc(0);
                mutate_stage.exec_time_us.add_assign(execution.exec_time_us);
                mutate_stage.time_us.add_assign(stage_time.elapsed_us());
                if matches!(execution.outcome, Outcome::TimedOut) {
                    mutate_stage.timeouts.post_inc(0);
                    self.capture(
                        Stage::Mutate,
                        CaptureTrigger::Timeout,
                        mutator.name().to_basic_string_view(),
                        parent.get(),
                        source,
                        Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                    );
                } else if matches!(execution.outcome, Outcome::Failed) {
                    self.capture(
                        Stage::Mutate,
                        CaptureTrigger::Failed,
                        mutator.name().to_basic_string_view(),
                        parent.get(),
                        source,
                        Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                    );
                } else if matches!(execution.outcome, Outcome::Crashed) {
                    self.capture(
                        Stage::Mutate,
                        CaptureTrigger::Crash,
                        mutator.name().to_basic_string_view(),
                        parent.get(),
                        source,
                        Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                    );
                }
                rt::scoped!(Lineage, lineage = Lineage::new());
                lineage.origin.assign_str_str_2(mutator.name());
                lineage.detail.assign_str_str_2(detail.p());
                lineage.parent_hash = parent.arrow().hash();
                lineage.parent_id = ancestor.arrow().id;
                lineage.chain = chain.wrapping_add(1);
                lineage.partner_hash =
                    if !eq_value_ptrrtcvoid(partner, Ptr::null()) { partner.arrow().hash() } else { 0 };
                lineage.generation = parent.arrow().lineage().generation.wrapping_add(1);
                lineage.worker = self.id;
                match execution.outcome {
                    Outcome::Succeeded => {
                        rt::object!(vector<u32, allocator<u32>>, claimed = self.fuzzer.coverage.claim_new_edges(self.runner.coverage().bitmap()));
                        self.fuzzer.keep_focused(claimed);
                        rt::scoped!(
                            ProgramPtr,
                            child = Program::from_tree_with_source(
                                unique_ptr::new_move(tree.p()),
                                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                                Ptr::to(&mut rt::scoped(string::new_copy(source)).0)
                            )
                        );
                        rt::scoped!(ProgramPtr, added = ProgramPtr::new());
                        let new_edges = claimed.size();
                        if !claimed.empty() {
                            self.stats().candidates.post_inc(0);
                            mutate_stage.successes.post_inc(0);
                            rt::scoped!(JsonObject, why = JsonObject::new());
                            why.add_usize(string_view::of(c"new_edges"), new_edges);
                            self.capture(
                                Stage::Mutate,
                                CaptureTrigger::Interesting,
                                mutator.name().to_basic_string_view(),
                                parent.get(),
                                source,
                                why.p(),
                            );
                            added.assign_move(Ptr::to(
                                &mut rt::scoped(self.commit(
                                    ProgramPtr::new_copy(child),
                                    Ptr::to(&mut rt::scoped(vector::new_move(claimed)).0),
                                    execution.p(),
                                    self.config().minimize,
                                    mutator,
                                ))
                                .0,
                            ));
                            if !eq_value_ptrrtcvoid(added, Ptr::null()) {
                                // Each generator the mutant used gets the full credit.
                                let targets = Self::target_features(added.arrow().edges.p());
                                for g in rt::values(used_generators.begin().__i, used_generators.end().__i) {
                                    g.stats_mut().interesting.post_inc(0);
                                    g.stats_mut().new_edges.add_assign(added.arrow().edges.size());
                                    g.stats_mut().new_targets.add_assign(targets);
                                }
                            }
                        }
                        self.log_mutant(
                            mutator,
                            detail.p(),
                            ancestor.arrow().id,
                            outcome_name(execution.outcome),
                            execution.p(),
                            new_edges,
                        );
                        if ancestor.arrow().id != 0 {
                            corpus.on_result(ancestor.deref(), !eq_value_ptrrtcvoid(added, Ptr::null()));
                        }
                        // The chain continues from the child as it ran, not from its
                        // minimized copy. Minimization can remove material that the next
                        // mutations can use (DESIGN.md 4.2). Fuzzilli's MutationEngine also
                        // minimizes on the side. The lineage of the next links has the id
                        // of the published program.
                        parent.assign_shared_ptr_copy(child);
                        if !eq_value_ptrrtcvoid(added, Ptr::null()) {
                            ancestor.assign(added);
                            chain = 0;
                        } else {
                            chain = chain.wrapping_add(1);
                        }
                        if scratch_links > 0 {
                            scratch_links -= 1;
                        }
                    }
                    Outcome::Crashed => {
                        self.log_mutant(
                            mutator,
                            detail.p(),
                            ancestor.arrow().id,
                            outcome_name(execution.outcome),
                            execution.p(),
                            0,
                        );
                        rt::scoped!(
                            ProgramPtr,
                            child = Program::from_tree_with_source(
                                unique_ptr::new_move(tree.p()),
                                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                                Ptr::to(&mut rt::scoped(string::new_copy(source)).0)
                            )
                        );
                        self.process_crash(source, child.deref(), execution.p(), lineage.p());
                        return;
                    }
                    Outcome::Failed | Outcome::TimedOut => {
                        self.log_mutant(
                            mutator,
                            detail.p(),
                            ancestor.arrow().id,
                            outcome_name(execution.outcome),
                            execution.p(),
                            0,
                        );
                        if ancestor.arrow().id != 0 {
                            corpus.on_result(ancestor.deref(), false);
                        }
                    }
                }
            }
            round += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzOneClosure {
    pub this_: Ptr<Worker>,
    pub spent_before: Ptr<usize>,
    pub mutator: Ptr<Ptr<Mutator>>,
    pub used_generators: Ptr<vector<Ptr<Generator>, allocator<Ptr<Generator>>>>,
}

impl FuzzOneClosure {
    #[inline]
    pub unsafe fn call(&self) {
        let spent = self.this_.executions.wrapping_sub(*self.spent_before);
        (*self.mutator).stats_mut().spent.add_assign(spent);
        for g in rt::values(self.used_generators.begin().__i, self.used_generators.end().__i) {
            g.stats_mut().spent.add_assign(spent);
        }
    }
}

impl Worker {
    // --- stages: statistics, events and captures ---------------------------

    #[inline]
    pub unsafe fn stage(&self, s: Stage) -> Ptr<StageStats> { self.fuzzer.stages.index(s) }

    /// One "mutant" event per executed (or dropped) mutation result when the
    /// mutate stage logs events.
    #[inline]
    pub unsafe fn log_mutant(
        &self,
        mutator: Ptr<Mutator>,
        detail: Ptr<string>,
        parent_id: u32,
        outcome: Ptr<i8>,
        execution: Ptr<Execution>,
        new_edges: usize,
    ) {
        if !self.config().stage(Stage::Mutate).events {
            return;
        }
        rt::scoped!(JsonObject, event = JsonObject::new());
        (*(*(*event.add_str(string_view::of(c"event"), c"mutant".p())).add_i32(string_view::of(c"worker"), self.id))
            .add(string_view::of(c"origin"), mutator.name().to_basic_string_view()))
        .add(string_view::of(c"detail"), detail.to_basic_string_view());
        (*event.add_u32(string_view::of(c"parent"), parent_id)).add_str(string_view::of(c"outcome"), outcome);
        if !execution.is_null() {
            event.add_f64(string_view::of(c"exec_ms"), execution.exec_time_us as f64 / 1000.0);
        }
        event.add_usize(string_view::of(c"new_edges"), new_edges);
        self.fuzzer.log_event(event.p());
    }

    /// Saves `parent` (if any) and `child` (if not empty) under
    /// OUT/captures/<stage>/ when the stage's capture rule matches `trigger`
    /// for `mutator`, within the rule's cap. `details` go to the JSON sidecar.
    #[inline]
    pub unsafe fn capture(
        &self,
        s: Stage,
        trigger: CaptureTrigger,
        mutator: string_view,
        parent: Ptr<Program>,
        child: Ptr<string>,
        details: Ptr<JsonObject>,
    ) {
        let rule = self.config().stage(s).capture.p();
        if !rule.enabled() || !rule.matches(trigger, mutator) {
            return;
        }
        self.fuzzer.write_capture(s, trigger, mutator, parent, child, details, self.id);
    }

    /// Second half of a runtime-assisted mutation (see mutators/explore.h):
    /// runs the instrumented tree with the runtime helper prepended and turns
    /// the target's answers into ordinary code in `tree`. Returns false if
    /// nothing came of it (the caller treats the mutation as a no-op).
    #[inline]
    pub unsafe fn complete_runtime_assisted(
        &self,
        base: Ptr<Mutator>,
        tree: Ptr<Tree>,
        probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
        detail: Ptr<string>,
        crashed: Ptr<bool>,
    ) -> bool {
        *crashed.m() = false;
        if probes.empty() {
            return false;
        }
        let mutator = base.cast::<RuntimeAssistedMutator>();
        let mut instrumented = rt::room!(string);
        {
            rt::temp!(t, string);
            let mut t_2 = rt::room!(PrintOptions);
            *t.p().m() = string::with_string_view(mutator.runtime(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            rt::object!(
                string,
                t_3 = print(tree.root().cast(), {
                    t_2 = PrintOptions::new();
                    t_2.p()
                })
            );
            add_string_string(instrumented.p(), a, t_3);
        }
        let _instrumented = rt::guard(instrumented.p());
        rt::scoped!(string, message = string::new());
        if self.config().syntax_check && !self.checker.accepts(instrumented.to_basic_string_view(), message.p()) {
            mutator.stats_mut().invalid.post_inc(0);
            return false;
        }
        rt::scoped!(Execution, execution = Execution::new());
        if !self.execute(instrumented.p(), execution.p(), 0) {
            return false;
        }
        self.stats().explore_executions.post_inc(0);
        self.stage(Stage::Mutate).executions.post_inc(0);
        self.stage(Stage::Mutate).exec_time_us.add_assign(execution.exec_time_us);
        if execution.crashed() {
            // Crashes of the instrumented program count like any other crash; the
            // saved program includes the runtime so that it reproduces.
            *crashed.m() = true;
            Self::account(mutator.stats_mut(), execution.p());
            self.account_fuzz_execution(execution.p());
            self.report_to_selector(mutator.cast(), execution.p());
            rt::scoped!(Lineage, lineage = Lineage::new());
            lineage.origin.assign_str_str_2(mutator.name());
            lineage.detail.assign_str_2(c"instrumented program".p());
            lineage.worker = self.id;
            rt::scoped!(
                ProgramPtr,
                program = Program::parse(
                    instrumented.to_basic_string_view(),
                    Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                    message.p()
                )
            );
            if !eq_value_ptrrtcvoid(program, Ptr::null()) {
                self.process_crash(instrumented.p(), program.deref(), execution.p(), lineage.p());
            }
            return false;
        }
        if execution.timed_out() {
            self.stats().explore_timeouts.post_inc(0);
            self.stage(Stage::Mutate).timeouts.post_inc(0);
        }
        if execution.fuzzout.empty() {
            return false;
        }
        let mutation_time = Stopwatch::new();
        rt::object!(builder = Builder::construct(tree, self.rng.p()));
        rt::object!(ctx = MutationContext::construct());
        ctx.m().env = self.fuzzer.env;
        ctx.m().generators = self.fuzzer.generators();
        let applied = mutator.apply(builder, probes, execution.fuzzout.p(), ctx, detail);
        let a = mutation_time.elapsed_us();
        self.stats().mutation_time_us.add_assign(a);
        if applied > 0 {
            self.stats().explore_applied.post_inc(0);
        }
        applied > 0
    }

    /// Determinism check, minimization and publication of a program that
    /// reached `claimed` new edges. Returns the published program, or nullptr
    /// if the program was dropped (edges released or suppressed as flaky).
    #[inline]
    pub unsafe fn commit(
        &self,
        mut program: ProgramPtr,
        claimed: Ptr<vector<u32, allocator<u32>>>,
        first_execution: Ptr<Execution>,
        minimize: bool,
        mutator: Ptr<Mutator>,
    ) -> ProgramPtr {
        let _program = rt::guard(program.p());
        rt::object!(pin_ = FlagPin::construct(self.runner.child()));
        let shared = self.fuzzer.coverage.p();
        let claimed_was_empty = claimed.empty();
        rt::scoped!(vector<u32, allocator<u32>>, edges = vector::new_move(claimed));
        rt::scoped!(vector<u32, allocator<u32>>, release = vector::<u32, allocator<u32>>::new());
        let drop_ = {
            let release = release.p();
            move |dropped: Ptr<vector<u32, allocator<u32>>>| {
                for edge in rt::values(dropped.begin().__i, dropped.end().__i) {
                    if !shared.record_flaky(edge, self.config().flaky_threshold) {
                        release.push_back_copy(edge);
                    }
                }
            }
        };
        // 1. Determinism (Fuzzilli's processMaybeInteresting): every edge that
        //    is kept must be reached by all of the re-executions; edges that
        //    disappear are dropped from the set. There are at least min_reruns
        //    re-executions, and the loop ends once the set survived
        //    min_stable_reruns re-runs unchanged. A candidate that still loses
        //    edges after max_reruns re-executions has not converged and is
        //    dropped.
        let mut stable: i32 = 0;
        let mut reruns: i32 = 0;
        let mut dropped: usize = 0;
        let mut deterministic = true;
        let mut converged = false;
        let mut rerun_timeout = false;
        let mut exec_time_us = first_execution.exec_time_us;
        let mut edges_hit = self.runner.coverage().count_current_edges();
        let check_time = Stopwatch::new();
        let check_stage = self.stage(Stage::Check);
        check_stage.invocations.post_inc(0);
        // (A program imported with --import-all may have no new edges at all;
        // it is still re-run so that only reliable programs are published.)
        while deterministic && (!edges.empty() || claimed_was_empty) {
            if stable >= self.config().min_stable_reruns && reruns >= self.config().min_reruns {
                converged = true;
                break;
            }
            if reruns >= self.config().max_reruns {
                break;
            }
            rt::scoped!(Execution, execution = Execution::new());
            if !self.execute(program.source(), execution.p(), 0) {
                deterministic = false;
                break;
            }
            reruns += 1;
            self.stats().rerun_executions.post_inc(0);
            check_stage.executions.post_inc(0);
            check_stage.exec_time_us.add_assign(execution.exec_time_us);
            if matches!(execution.outcome, Outcome::TimedOut) {
                check_stage.timeouts.post_inc(0);
                rerun_timeout = true;
            }
            if execution.crashed() {
                self.harvest_crash(program.source(), execution.p(), program.lineage(), c"determinism rerun".p());
            }
            if !execution.succeeded() {
                deterministic = false;
                break;
            }
            exec_time_us = exec_time_us.min(execution.exec_time_us);
            rt::object!(vector<u32, allocator<u32>>, missing = self.runner.coverage().missing_edges(edges.p()));
            if missing.empty() {
                stable = stable.wrapping_add(1);
                continue;
            }
            stable = 0;
            dropped = dropped.wrapping_add(missing.size());
            drop_(missing);
            rt::scoped!(vector<u32, allocator<u32>>, kept = vector::<u32, allocator<u32>>::new());
            set_difference(
                edges.begin_mut(),
                edges.end_mut(),
                missing.begin_mut(),
                missing.end_mut(),
                back_inserter(kept.p()),
            );
            edges.swap(kept.p());
        }
        // A program without new edges is only published for --import-all; it
        // still had to run reliably.
        let keep_without_edges = edges.empty() && claimed_was_empty && self.config().import_all;
        let survived = deterministic && converged && (!edges.empty() || keep_without_edges);
        check_stage.time_us.add_assign(check_time.elapsed_us());
        if survived {
            check_stage.successes.post_inc(0);
        }
        if self.config().stage(Stage::Check).events {
            rt::scoped!(JsonObject, event = JsonObject::new());
            (*(*event.add_str(string_view::of(c"event"), c"check".p())).add_i32(string_view::of(c"worker"), self.id))
                .add(string_view::of(c"origin"), program.lineage().origin.to_basic_string_view());
            (*event.add_i32(string_view::of(c"reruns"), reruns)).add_usize(string_view::of(c"dropped_edges"), dropped);
            (*event.add_usize(string_view::of(c"kept_edges"), edges.size()))
                .add_bool(string_view::of(c"survived"), survived);
            (*event.add_bool(string_view::of(c"deterministic_outcome"), deterministic))
                .add_bool(string_view::of(c"converged"), converged);
            self.fuzzer.log_event(event.p());
        }
        if !survived || rerun_timeout {
            rt::scoped!(JsonObject, why = JsonObject::new());
            (*why.add_i32(string_view::of(c"reruns"), reruns)).add_usize(string_view::of(c"dropped_edges"), dropped);
            (*why.add_bool(string_view::of(c"deterministic_outcome"), deterministic))
                .add_bool(string_view::of(c"converged"), converged);
            self.capture(
                Stage::Check,
                if rerun_timeout { CaptureTrigger::Timeout } else { CaptureTrigger::Flaky },
                program.lineage().origin.to_basic_string_view(),
                Ptr::null(),
                program.source(),
                why.p(),
            );
        }
        if !survived {
            drop_(edges.p());
            shared.release(release.p());
            self.stats().flaky.post_inc(0);
            rt::scoped!(JsonObject, event = JsonObject::new());
            (*event.add_str(string_view::of(c"event"), c"flaky".p()))
                .add(string_view::of(c"origin"), program.lineage().origin.to_basic_string_view());
            (*event.add_bool(string_view::of(c"deterministic_outcome"), deterministic))
                .add_i32(string_view::of(c"worker"), self.id);
            (*event.add_i32(string_view::of(c"reruns"), reruns)).add_usize(string_view::of(c"dropped_edges"), dropped);
            self.fuzzer.log_event(event.p());
            return ProgramPtr::from_ptrrtcvoid(Ptr::null());
        }
        shared.release(release.p());
        // 2. Minimization against the surviving edges.
        let mut minimization = MinimizationResult::new();
        let mut minimized = false;
        if minimize && !edges.empty() && !self.stopping() {
            let minimize_time = Stopwatch::new();
            let minimize_stage = self.stage(Stage::Minimize);
            let nodes_before = program.node_count();
            minimize_stage.invocations.post_inc(0);
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, work = program.copy_tree());
            // A reduction can turn a terminating loop into an infinite one; such
            // probes must not pay the full target timeout (plus a child respawn).
            let probe_timeout_us = self.probe_timeout(exec_time_us);
            // The property that the minimizer keeps (see minimization_property).
            let mut fragile_only = false;
            rt::object!(vector<u32, allocator<u32>>, mut property = self.minimization_property(edges.p(), fragile_only.p()));
            rt::scoped!(
                function_2<*const string>,
                oracle = rt::function!({
                    let program = program.p();
                    let property = property.p();
                    move |candidate: Ptr<string>| -> bool {
                        if self.stopping() {
                            return false;
                        }
                        rt::scoped!(Execution, execution = Execution::new());
                        if !self.execute(candidate, execution.p(), probe_timeout_us) {
                            return false;
                        }
                        minimize_stage.executions.post_inc(0);
                        minimize_stage.exec_time_us.add_assign(execution.exec_time_us);
                        if matches!(execution.outcome, Outcome::TimedOut) {
                            minimize_stage.timeouts.post_inc(0);
                            self.capture(
                                Stage::Minimize,
                                CaptureTrigger::Timeout,
                                program.lineage().origin.to_basic_string_view(),
                                program.get(),
                                candidate,
                                Ptr::to(&mut rt::scoped(JsonObject::new()).0),
                            );
                        }
                        if execution.crashed() {
                            self.harvest_crash(candidate, execution.p(), program.lineage(), c"minimizer probe".p());
                            return false;
                        }
                        execution.succeeded() && self.runner.coverage().all_edges_set(property)
                    }
                })
            );
            let mut budget = self.config().minimizer.for_program(exec_time_us);
            if fragile_only {
                budget.max_tests = budget.max_tests.min(Self::FRAGILE_MINIMIZER_TESTS);
            }
            minimization = self.fuzzer.minimize(work.get(), oracle.p(), self.probe_checker(), budget.p());
            self.stats().minimizer_tests.add_assign(minimization.tests as usize);
            self.stats().minimizer_time_us.add_assign(minimization.time_us);
            if minimization.accepted > 0 {
                // Guard against a flaky oracle: the result must still qualify. The
                // verification itself is retried a few times because target-inherent
                // non-determinism (concurrent GC and compilation) occasionally hides
                // an edge that is reached deterministically otherwise.
                rt::scoped!(
                    ProgramPtr,
                    candidate = Program::from_tree(
                        unique_ptr::new_move(work.p()),
                        Ptr::to(&mut rt::scoped(Lineage::new_copy(program.lineage())).0)
                    )
                );
                let mut attempt: i32 = 0;
                'outer: while attempt < self.config().verify_attempts && !self.stopping() {
                    'next: {
                        rt::scoped!(Execution, execution = Execution::new());
                        if !self.execute(candidate.source(), execution.p(), 0) {
                            break 'outer;
                        }
                        self.stats().rerun_executions.post_inc(0);
                        if !execution.succeeded() {
                            break 'outer;
                        }
                        if !self.runner.coverage().all_edges_set(property.p()) {
                            break 'next;
                        }
                        self.stats()
                            .minimizer_nodes_removed
                            .add_assign(program.node_count().wrapping_sub(candidate.node_count()));
                        program.assign(candidate); // a copy: `candidate` is reported below if rejected
                        exec_time_us = execution.exec_time_us;
                        edges_hit = self.runner.coverage().count_current_edges();
                        minimized = true;
                        break 'outer;
                    }
                    attempt += 1;
                }
                if !minimized {
                    self.stats().minimizer_rejected.post_inc(0);
                    rt::scoped!(JsonObject, why = JsonObject::new());
                    why.add_i32(string_view::of(c"tests"), minimization.tests);
                    self.capture(
                        Stage::Minimize,
                        CaptureTrigger::Rejected,
                        program.lineage().origin.to_basic_string_view(),
                        program.get(),
                        candidate.source(),
                        why.p(),
                    );
                }
            }
            minimize_stage.time_us.add_assign(minimize_time.elapsed_us());
            if minimized {
                minimize_stage.successes.post_inc(0);
            }
            if self.config().stage(Stage::Minimize).events {
                rt::scoped!(JsonObject, event = JsonObject::new());
                (*(*event.add_str(string_view::of(c"event"), c"minimize".p()))
                    .add_i32(string_view::of(c"worker"), self.id))
                .add(string_view::of(c"origin"), program.lineage().origin.to_basic_string_view());
                (*event.add_i32(string_view::of(c"tests"), minimization.tests))
                    .add_i32(string_view::of(c"accepted"), minimization.accepted);
                event.add_usize(string_view::of(c"nodes_before"), nodes_before);
                event.add_usize(string_view::of(c"nodes_after"), program.node_count());
                (*event.add_bool(string_view::of(c"minimized"), minimized))
                    .add_f64(string_view::of(c"time_ms"), minimization.time_us as f64 / 1000.0);
                self.fuzzer.log_event(event.p());
            }
        }
        // 3. Publish.
        let publish_time = Stopwatch::new();
        let publish_stage = self.stage(Stage::Publish);
        publish_stage.invocations.post_inc(0);
        program.edges.assign_value(edges.p());
        program.m().edges_hit = edges_hit;
        program.m().exec_time_us = exec_time_us;
        if self.fuzzer.corpus().wants_hit_edges() && !self.stopping() {
            // Every edge the final program reaches in two runs (Fuzzilli's
            // RarityCorpus does the same two executions).
            rt::scoped!(vector<u32, allocator<u32>>, hit = vector::<u32, allocator<u32>>::new());
            for run in 0..2i32 {
                rt::scoped!(Execution, execution = Execution::new());
                if !self.execute(program.source(), execution.p(), 0) || !execution.succeeded() {
                    hit.clear();
                    break;
                }
                self.stats().rerun_executions.post_inc(0);
                rt::object!(vector<u32, allocator<u32>>, current = self.runner.coverage().current_edges());
                sort_wrap_iter(current.begin_mut(), current.end_mut());
                if run == 0 {
                    hit.swap(current);
                    continue;
                }
                rt::scoped!(vector<u32, allocator<u32>>, both = vector::<u32, allocator<u32>>::new());
                set_intersection(
                    hit.begin_mut(),
                    hit.end_mut(),
                    current.begin_mut(),
                    current.end_mut(),
                    back_inserter(both.p()),
                );
                hit.swap(both.p());
            }
            program.hit_edges.assign_move(hit.p());
        }
        let mut added = (*self.fuzzer.corpus()).add(ProgramPtr::new_copy(program));
        let _added = rt::guard(added.p());
        self.stats().corpus_added.post_inc(0);
        self.stats().corpus_nodes.add_assign(program.node_count());
        if !mutator.is_null() {
            mutator.stats_mut().interesting.post_inc(0);
            mutator.stats_mut().new_edges.add_assign(added.arrow().edges.size());
            let a = Self::target_features(added.arrow().edges.p());
            mutator.stats_mut().new_targets.add_assign(a);
        }
        if self.config().save_corpus {
            self.fuzzer.save_corpus_program(added.deref());
        }
        publish_stage.successes.post_inc(0);
        publish_stage.time_us.add_assign(publish_time.elapsed_us());
        rt::scoped!(JsonObject, event = JsonObject::new());
        (*event.add_str(string_view::of(c"event"), c"corpus_add".p()))
            .add_u32(string_view::of(c"id"), added.arrow().id);
        (*event.add_usize(string_view::of(c"edges"), edges.size())).add_u32(string_view::of(c"edges_hit"), edges_hit);
        (*event.add(string_view::of(c"origin"), added.arrow().lineage().origin.to_basic_string_view()))
            .add(string_view::of(c"detail"), added.arrow().lineage().detail.to_basic_string_view());
        (*event.add_u32(string_view::of(c"parent"), added.arrow().lineage().parent_id))
            .add_i32(string_view::of(c"chain"), added.arrow().lineage().chain);
        event.add_i32(string_view::of(c"generation"), added.arrow().lineage().generation);
        event.add_usize(string_view::of(c"nodes"), added.arrow().node_count());
        (*event.add_i32(string_view::of(c"reruns"), reruns)).add_usize(string_view::of(c"dropped_edges"), dropped);
        event.add_f64(string_view::of(c"exec_time_ms"), exec_time_us as f64 / 1000.0);
        event.add_i32(string_view::of(c"worker"), self.id);
        if self.config().randomize_d8_flags {
            let a = string_view::of(c"d8_random_args");
            rt::object!(string, t = self.random_args_text());
            event.add(a, t.to_basic_string_view());
        }
        if minimize {
            (*event.add_bool(string_view::of(c"minimized"), minimized))
                .add_i32(string_view::of(c"min_tests"), minimization.tests);
            event.add_usize(string_view::of(c"min_nodes_before"), minimization.nodes_before);
            event.add_usize(string_view::of(c"min_nodes_after"), minimization.nodes_after);
            event.add_f64(string_view::of(c"min_time_ms"), minimization.time_us as f64 / 1000.0);
        }
        event.add_f64(string_view::of(c"coverage"), shared.coverage_fraction());
        self.fuzzer.log_event(event.p());
        core::mem::forget(_added);
        added
    }

    // --- crashes ----------------------------------------------------------

    /// Replays the last `count` programs of `history` in a fresh target, then
    /// `source`. Returns true if `source` then crashes (its execution is left
    /// in *execution). A history program that itself crashes or hangs resets
    /// the state being rebuilt, so the replay cannot answer the question then.
    #[inline]
    pub unsafe fn replay_crash(
        &self,
        history: Ptr<vector<string, allocator<string>>>,
        count: usize,
        source: Ptr<string>,
        execution: Ptr<Execution>,
    ) -> bool {
        self.runner.child().kill();
        let mut i = history.size().wrapping_sub(count);
        while i < history.size() {
            {
                rt::scoped!(Execution, e = Execution::new());
                if self.stopping() || !self.execute(history.index(i), e.p(), 0) {
                    return false;
                }
                self.stats().crash_replay_executions.post_inc(0);
                if e.crashed() || e.timed_out() {
                    return false;
                }
            }
            i += 1;
        }
        if self.stopping() || !self.execute(source, execution, 0) {
            return false;
        }
        self.stats().crash_replay_executions.post_inc(0);
        execution.crashed()
    }

    /// The path of the files of a saved crash, without the extension.
    #[inline]
    pub unsafe fn crash_base(&self, ret: Ptr<string>, signal: i32, hash: usize) {
        string_printf(
            ret,
            c"%s/crashes/crash_sig%d_%016llx".p(),
            rt::va!(self.config().out_dir.c_str(), signal, hash as u64),
        );
    }

    /// The target of this worker as it runs now, with its random flags.
    #[inline]
    pub unsafe fn current_target(&self, ret: Ptr<TargetOptions>) {
        ret.construct_copy(self.config().target.p());
        let _target = rt::guard(ret);
        {
            rt::object!(vector<string, allocator<string>>, t = self.runner.child().current_args());
            ret.args.assign_move_move(t);
        }
        ret.random_args.assign_ptrrtcvoid(Ptr::null());
        core::mem::forget(_target);
    }

    /// The random flags of the current target, separated by spaces.
    #[inline]
    pub unsafe fn random_args_text(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _text = rt::guard(ret);
        let range = self.runner.child().random_args();
        for arg in rt::each(range.begin().__i, range.end().__i) {
            rt::object!(
                string,
                t = add_str_copy(if ret.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c" ".p() }, arg)
            );
            ret.add_assign(t);
        }
        core::mem::forget(_text);
    }
}

impl CrashInfo {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().signature = CrashSignature::new();
        self.m().child_age = 0;
        self.m().reruns = 0;
        self.m().reproduced = 0;
        self.m().same_signature = 0;
        self.m().replayed = false;
        self.m().state_dependent = false;
        self.m().history_needed = 0;
        self.m().history_available = 0;
        self.m().replay_executions = 0;
        self.m().minimized = false;
        self.m().minimization = MinimizationResult::new();
        self.m().amplify_ran = false;
        self.m().amplify = AmplifyResult::new();
        self.m().bundle_path = string::new();
        self.m().bundle_note = string::new();
        self.m().bundle_runs = 0;
        self.m().bundle_hits = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.bundle_note.destroy();
        self.bundle_path.destroy();
        self.amplify.destroy();
        self.signature.destroy();
    }
}

impl Worker {
    /// The amplify lines of the crash report (read by the uploader).
    /// `amplified_program` names the file of the changed program, if any.
    #[inline]
    pub unsafe fn amplify_report_lines(ret: Ptr<string>, info: Ptr<CrashInfo>, amplified_program: Ptr<string>) {
        if !info.amplify_ran {
            *ret.m() = string::with_value(c"amplified: skipped\n".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        string_printf(ret, c"amplified: %s\namplified_args: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\namplify_note: %s\n%s".p(), rt::va!(if info.amplify.amplified { c"yes".p() } else { c"no".p() }, if info.amplify.amplified { info.amplify.args.c_str() } else { Ptr::new(rt::EMPTY.as_ptr()) }, info.amplify.hits, info.amplify.processes, info.amplify.total_processes, info.amplify.time_sec, info.amplify.note.c_str(), if amplified_program.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else {
            add_str_copy(t.p(), c"amplified_program: ".p(), amplified_program);
            add_string(t_2.p(), t.live(), c"\n".p());
            t_2.live().c_str()
        }));
    }

    /// The bundle lines of the crash report (read by the uploader).
    /// `bundle_rate` gives the plain d8 runs of NAME.bundle.js that crashed
    /// with the same signature.
    #[inline]
    pub unsafe fn bundle_report_lines(ret: Ptr<string>, info: Ptr<CrashInfo>) {
        if !info.state_dependent {
            *ret.m() = string::with_value(c"bundle: skipped\n".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if info.bundle_path.empty() {
            {
                rt::object!(string, t = add_str_copy(c"bundle: no\nbundle_note: ".p(), info.bundle_note.p()));
                add_string(ret, t, c"\n".p());
            }
            return;
        }
        rt::object!(string, t = base_name(info.bundle_path.p()));
        string_printf(
            ret,
            c"bundle: %s\nbundle_rate: %d/%d\nbundle_note: %s\n".p(),
            rt::va!(t.c_str(), info.bundle_hits, info.bundle_runs, info.bundle_note.c_str()),
        );
    }

    /// The time that a plain d8 process needs to start and to stop, in addition
    /// to the time of its scripts.
    pub const BUNDLE_STARTUP_US: usize = 10_000_000;

    /// Writes BASE.bundle.js for a state-dependent crash: one part for each
    /// program of `history`, then one part for `source`. `d8 --bundle-reprl`
    /// runs each part in the same way as the REPRL loop runs one program. Thus
    /// ClusterFuzz can reproduce the crash from this one file. Then the bundle
    /// runs in up to crash_bundle_runs plain d8 processes, and the runs that
    /// crash with the signature of the crash are counted.
    #[inline]
    pub unsafe fn write_reprl_bundle(
        &self,
        history: Ptr<vector<string, allocator<string>>>,
        source: Ptr<string>,
        base: Ptr<string>,
        info: Ptr<CrashInfo>,
    ) {
        rt::scoped!(vector<string, allocator<string>>, scripts = vector::<string, allocator<string>>::new());
        scripts.reserve(history.size().wrapping_add(1));
        for program in rt::each(history.begin().__i, history.end().__i) {
            rt::object!(string, t = self.script_for(program));
            scripts.push_back(t);
        }
        {
            rt::object!(string, t = self.script_for(source));
            scripts.push_back(t);
        }
        rt::object!(TargetOptions, target = self.current_target());
        rt::object!(string, mut path = add_string_copy(base, c".bundle.js".p()));
        rt::scoped!(string, signature = string::new_copy(info.signature.text.p()));
        replace(signature.begin_mut(), signature.end_mut(), Ptr::to(&mut (b'\n' as i8)), Ptr::to(&mut (b' ' as i8)));
        rt::local!(header, string);
        {
            let a = history.size();
            let a_2 = signature.c_str();
            rt::object!(string, t = target.command_line());
            let a_3 = t.c_str();
            rt::object!(string, t_2 = base_name(path.p()));
            string_printf(header, c"// redline state-dependent crash: %zu program(s), then the crash program\n// signature: %s\n// run: %s --bundle-reprl %s\n".p(), rt::va!(a, a_2, a_3, t_2.c_str()));
        }
        let _header = rt::guard(header);
        rt::scoped!(string, bundle = string::new());
        if !make_reprl_bundle(header, scripts.p(), bundle.p()) {
            info.bundle_note.assign_str_2(c"a program contains the bundle marker".p());
            return;
        }
        rt::scoped!(string, error = string::new());
        if !write_string_to_file(path.p(), bundle.to_basic_string_view(), error.p()) {
            info.bundle_note.assign_str_str_2(error.p());
            return;
        }
        info.bundle_path.assign_str_str_2(path.p());
        rt::scoped!(vector<string, allocator<string>>, args = vector::new_copy_vector(target.args.p()));
        args.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"--bundle-reprl".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        args.push_back_copy_3(path.p());
        rt::object!(VectorStringPairString, env = target.plain_environment());
        let timeout_us =
            self.config().target.timeout_us.wrapping_mul(scripts.size()).wrapping_add(Self::BUNDLE_STARTUP_US);
        let budget_us: usize = rt::f64_to_usize(self.config().crash_history_budget_sec * 1e6);
        let clock = Stopwatch::new();
        while info.bundle_runs < self.config().crash_bundle_runs && !self.stopping() {
            if clock.elapsed_us() > budget_us {
                info.bundle_note.assign_str_2(c"time budget used up".p());
                break;
            }
            rt::object!(ProcessResult, run = run_process(target.executable.p(), args.p(), env, timeout_us, 256 * 1024));
            if !run.started {
                {
                    rt::object!(string, t = add_str_copy(c"cannot start d8: ".p(), run.error.p()));
                    info.bundle_note.assign_move(t);
                }
                break;
            }
            info.m().bundle_runs = info.bundle_runs.wrapping_add(1);
            if !run.timed_out && {
                rt::object!(t = CrashSignature::from_output(run.signal, run.exit_code, run.stderr_text.p()));
                (*t).eq(info.signature.p())
            } {
                info.m().bundle_hits = info.bundle_hits.wrapping_add(1);
            }
        }
        self.stats().bundle_processes.add_assign(info.bundle_runs as usize);
        if info.bundle_hits > 0 {
            self.stats().crashes_bundled.post_inc(0);
        }
    }

    /// The test budget of a minimization that keeps only fragile features.
    pub const FRAGILE_MINIMIZER_TESTS: i32 = 60;

    /// The features that the minimizer must keep. By default, all new features
    /// of the program. With --minimize-code-edges, only the new code edges, the
    /// new builtins edges and the target features. Optimized code features and
    /// hit count buckets change with most edits of a program. A minimization
    /// that keeps them spends its budget and removes little. If the program has
    /// none of the stable features, the property is all its new features,
    /// `*fragile_only` is true, and the budget is small.
    #[inline]
    pub unsafe fn minimization_property(
        &self,
        ret: Ptr<vector<u32, allocator<u32>>>,
        edges: Ptr<vector<u32, allocator<u32>>>,
        fragile_only: Ptr<bool>,
    ) {
        *fragile_only.m() = false;
        let weights = self.fuzzer.feature_weights.get();
        let coverage = self.runner.coverage();
        if !self.config().minimize_code_edges {
            *ret.m() = vector::new_copy(edges);
            return;
        }
        rt::scoped!(vector<u32, allocator<u32>>, robust = vector::<u32, allocator<u32>>::new());
        for feature in rt::values(edges.begin().__i, edges.end().__i) {
            let kind = coverage.kind_of(feature);
            if matches!(kind, FeatureKind::Code | FeatureKind::Builtins)
                || (!weights.is_null() && weights.is_target(feature))
            {
                robust.push_back_copy(feature);
            }
        }
        if robust.empty() {
            *fragile_only.m() = true;
            *ret.m() = vector::new_copy(edges);
            return;
        }
        *ret.m() = vector::new_move(robust.p());
    }

    /// With --harvest-crashes, a crash of a minimizer probe or of a
    /// determinism rerun counts like a crash of the mutate stage. These stages
    /// run most of the executions, and their programs are close relatives of
    /// the programs that reached new coverage.
    #[inline]
    pub unsafe fn harvest_crash(
        &self,
        source: Ptr<string>,
        execution: Ptr<Execution>,
        parent: Ptr<Lineage>,
        detail: Ptr<i8>,
    ) {
        if !self.config().harvest_crashes {
            return;
        }
        rt::scoped!(Lineage, lineage = Lineage::new_copy(parent));
        lineage.detail.assign_str_2(detail);
        rt::scoped!(string, error = string::new());
        rt::scoped!(
            ProgramPtr,
            program = Program::parse(
                source.to_basic_string_view(),
                Ptr::to(&mut rt::scoped(Lineage::new_copy(lineage.p())).0),
                error.p()
            )
        );
        if eq_value_ptrrtcvoid(program, Ptr::null()) {
            return;
        }
        self.stats().harvested_crashes.post_inc(0);
        self.process_crash(source, program.deref(), execution, lineage.p());
    }

    #[inline]
    pub unsafe fn process_crash(
        &self,
        source: Ptr<string>,
        program: Ptr<Program>,
        execution: Ptr<Execution>,
        lineage: Ptr<Lineage>,
    ) {
        rt::object!(pin_ = FlagPin::construct(self.runner.child()));
        let shared = self.fuzzer.coverage.p();
        let unique = shared.claim_new_crash_edges(self.runner.coverage().bitmap());
        let hash = Program::hash_source(source.to_basic_string_view());
        // The crash's edges, for a seed strategy that wants them (taken now:
        // the reruns below overwrite the coverage map).
        let mut crash_edges = rt::room!(vector<u32, allocator<u32>>);
        if self.fuzzer.corpus().wants_hit_edges() {
            self.runner.coverage().current_edges(crash_edges.p());
        } else {
            crash_edges = vector::<u32, allocator<u32>>::new();
        }
        let _crash_edges = rt::guard(crash_edges.p());
        rt::object!(info = CrashInfo::construct());
        {
            rt::object!(t = CrashSignature::from_execution(execution));
            info.signature.assign_move(t);
        }
        // Executions of this target before the crashing one, and those programs
        // (execute() appended the crasher itself; drop it).
        info.m().child_age = self.runner.child().execs_since_spawn().wrapping_sub(1).max(0);
        rt::scoped!(vector<string, allocator<string>>, history = vector::<string, allocator<string>>::with_first_first_4(self.history.begin_mut::<21>(), self.history.end_mut::<21>()));
        if !history.empty() {
            history.pop_back_2();
        }
        info.m().history_available = history.size();
        let decision = self.fuzzer.register_crash(hash, info.signature.p());
        if unique {
            self.stats().unique_crashes.post_inc(0);
        } else {
            self.stats().duplicate_crashes.post_inc(0);
        }
        log(
            LogLevel::Info,
            LOG.p().cast(),
            c"worker %d: crash #%d of signature \"%s\" (%s, %s)".p(),
            rt::va!(
                self.id,
                decision.signature_count,
                info.signature.text.c_str(),
                if unique { c"new crash edges".p() } else { c"known crash edges".p() },
                if decision.save { c"saving".p() } else { c"only counted".p() }
            ),
        );
        // 1. Does it reproduce in a fresh target? The crash killed the target,
        //    so the first re-execution already runs in a new process.
        //    crash_reruns_stop_after crashes are deterministic enough to stop
        //    early.
        let mut exec_time_us = execution.exec_time_us;
        'outer: while info.reruns < self.config().crash_reruns && !self.stopping() {
            'next: {
                rt::scoped!(Execution, again = Execution::new());
                if !self.execute(source, again.p(), 0) {
                    break 'outer;
                }
                self.stats().rerun_executions.post_inc(0);
                exec_time_us = exec_time_us.max(again.exec_time_us);
                if !again.crashed() {
                    break 'next;
                }
                info.m().reproduced = info.reproduced.wrapping_add(1);
                if {
                    rt::object!(t = CrashSignature::from_execution(again.p()));
                    (*t).eq(info.signature.p())
                } {
                    info.m().same_signature = info.same_signature.wrapping_add(1);
                }
                if info.reproduced >= self.config().crash_reruns_stop_after {
                    info.m().reruns = info.reruns.wrapping_add(1);
                    break 'outer;
                }
            }
            info.m().reruns = info.reruns.wrapping_add(1);
        }
        if info.reproducible() {
            self.stats().crashes_reproduced.post_inc(0);
            if !crash_edges.empty() {
                self.fuzzer.corpus().record_crash_edges(crash_edges.p());
            }
        }
        // 2. If not: does it reproduce behind the programs the same target ran
        //    before it? If so, the shortest suffix of that history that still
        //    reproduces it is determined by binary search (every probe replays
        //    the suffix in a fresh target). Only worth doing for crashes that
        //    are saved, within the time budget.
        let replay_start_us = monotonic_now_us();
        let replay_budget_us: usize = rt::f64_to_usize(self.config().crash_history_budget_sec * 1e6);
        let over_budget = move || monotonic_now_us().wrapping_sub(replay_start_us) > replay_budget_us;
        if !info.reproducible() && decision.save && !history.empty() && replay_budget_us > 0 && !self.stopping() {
            info.m().replayed = true;
            let replay_execs_before = self.stats().crash_replay_executions.load(MEMORY_ORDER_SEQ_CST);
            rt::scoped!(Execution, e = Execution::new());
            if self.replay_crash(history.p(), history.size(), source, e.p()) {
                info.m().state_dependent = true;
                let mut low: usize = 0; // known not to reproduce (fresh target)
                let mut high = history.size(); // known to reproduce
                while high.wrapping_sub(low) > 1 && !over_budget() && !self.stopping() {
                    let mid = low.wrapping_add(high.wrapping_sub(low) / 2);
                    if self.replay_crash(history.p(), mid, source, e.p()) {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                info.m().history_needed = high;
                history.erase_wrap_iter_ptr___wrap_iter(
                    __wrap_iter::from_ptr(history.begin_mut()),
                    __wrap_iter::from_ptr(history.end_mut().sub(high as isize)),
                );
                self.stats().crashes_state_dependent.post_inc(0);
            }
            info.m().replay_executions =
                self.stats().crash_replay_executions.load(MEMORY_ORDER_SEQ_CST).wrapping_sub(replay_execs_before);
        }
        // 2a. A state-dependent crash also gets a one-file reproducer: a d8
        //     bundle of the needed history and the crash program. A plain d8
        //     with --bundle-reprl runs it like the REPRL loop (DESIGN.md 5.8).
        if info.state_dependent && !self.stopping() {
            rt::object!(string, t = self.crash_base(execution.signal, hash));
            self.write_reprl_bundle(history.p(), source, t, info);
        }
        // 2b. If it does not reproduce alone: the amplify step searches for a
        //     plain d8 command line (extra flags, --stress-runs) that
        //     reproduces the program alone, reliably (DESIGN.md 5.8). This
        //     also runs for state-dependent crashes: an earlier program may
        //     have switched on a feature (for example the CPU profiler) that
        //     a flag can switch on as well. Once per signature.
        if !info.reproducible() && decision.save && !self.stopping() && self.fuzzer.claim_amplify(info.signature.p()) {
            rt::object!(request = AmplifyRequest::construct());
            {
                rt::object!(TargetOptions, t = self.current_target());
                request.target.assign_move(t);
            }
            request.program.assign_str_str_2(source);
            request.prelude.assign_str_str_2(self.config().prelude.p());
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"%s/crashes/amplify_%016llx.js".p(),
                        rt::va!(self.config().out_dir.c_str(), hash as u64)
                    )
                );
                request.script_path.assign_move(t);
            }
            request.signature.assign(info.signature.p());
            request.stderr_text.assign_str_str_2(execution.stderr_output.p());
            request.m().exec_time_us = exec_time_us;
            request.stopping.assign_move_(Ptr::to(&mut ProcessCrashClosure { this_: self.p() }));
            {
                rt::temp!(t, AmplifyResult);
                info.amplify.assign_move({
                    self.fuzzer.amplifier.amplify(t.p(), request, self.rng.p());
                    t.live()
                });
            }
            info.m().amplify_ran = true;
            remove(request.script_path.c_str().raw());
            self.stats().amplify_processes.add_assign(info.amplify.total_processes as usize);
            if info.amplify.amplified {
                self.stats().crashes_amplified.post_inc(0);
            }
            log(
                LogLevel::Info,
                LOG.p().cast(),
                c"worker %d: signature \"%s\" %s (%d/%d with \"%s\")".p(),
                rt::va!(
                    self.id,
                    info.signature.text.c_str(),
                    if info.amplify.amplified { c"amplified".p() } else { c"not amplified".p() },
                    info.amplify.hits,
                    info.amplify.processes,
                    info.amplify.args.c_str()
                ),
            );
        }
        // 3. Minimization, against the same signature so that the reduction
        //    cannot wander off into a different bug. Crashes are rare, so they
        //    get their own, larger budget.
        rt::scoped!(string, final_source = string::new_copy(source));
        if info.reproducible() && self.config().minimize_crashes && decision.minimize && !self.stopping() {
            rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, work = program.copy_tree());
            let probe_timeout_us = self.probe_timeout(exec_time_us);
            let wanted = info.signature.p();
            rt::scoped!(
                function_2<*const string>,
                oracle = rt::function!(move |candidate: Ptr<string>| -> bool {
                    if self.stopping() {
                        return false;
                    }
                    rt::scoped!(Execution, e = Execution::new());
                    if !self.execute(candidate, e.p(), probe_timeout_us) || !e.crashed() {
                        return false;
                    }
                    rt::object!(t = CrashSignature::from_execution(e.p()));
                    (*t).eq(wanted)
                })
            );
            let budget = self.config().crash_minimizer.for_program(exec_time_us);
            info.m().minimization = self.fuzzer.minimize(work.get(), oracle.p(), self.probe_checker(), budget.p());
            self.stats().minimizer_tests.add_assign(info.minimization.tests as usize);
            self.stats().minimizer_time_us.add_assign(info.minimization.time_us);
            if info.minimization.accepted > 0 {
                rt::object!(string, candidate = print(work.root().cast(), Ptr::to(&mut PrintOptions::new())));
                let mut attempt: i32 = 0;
                'outer: while attempt < self.config().verify_attempts && !self.stopping() {
                    'next: {
                        rt::scoped!(Execution, e = Execution::new());
                        if !self.execute(candidate, e.p(), 0) {
                            break 'outer;
                        }
                        self.stats().rerun_executions.post_inc(0);
                        if !e.crashed() || {
                            rt::object!(t = CrashSignature::from_execution(e.p()));
                            (*t).ne(wanted)
                        } {
                            break 'next;
                        }
                        final_source.assign_str_str_2(candidate);
                        info.m().minimized = true;
                        break 'outer;
                    }
                    attempt += 1;
                }
                if !info.minimized {
                    self.stats().minimizer_rejected.post_inc(0);
                }
            }
        }
        // 4. Store.
        rt::scoped!(string, path = string::new());
        if decision.save {
            rt::object!(
                string,
                t = self.save_crash(source, final_source.p(), execution, lineage, info, unique, hash, history.p())
            );
            path.assign_move(t);
        }
        self.fuzzer.record_crash_outcome(
            info.signature.p(),
            decision.save,
            info.minimized,
            info.reproducible() || info.state_dependent,
            path.p(),
        );
        rt::scoped!(JsonObject, event = JsonObject::new());
        {
            rt::temp!(t, string);
            (*event.add_str(string_view::of(c"event"), c"crash".p())).add(
                string_view::of(c"hash"),
                ({
                    string_printf(t.p(), c"%016llx".p(), rt::va!(hash as u64));
                    t.live()
                })
                .to_basic_string_view(),
            );
        }
        event.add(string_view::of(c"signature"), info.signature.text.to_basic_string_view());
        {
            let a = string_view::of(c"signature_hash");
            rt::object!(string, t = string_printf(c"%016llx".p(), rt::va!(info.signature.hash as u64)));
            event.add(a, t.to_basic_string_view());
        }
        event.add_i32(string_view::of(c"signature_count"), decision.signature_count);
        (*(*event.add_i32(string_view::of(c"signal"), execution.signal))
            .add_bool(string_view::of(c"unique_edges"), unique))
        .add_bool(string_view::of(c"saved"), decision.save);
        (*event.add_bool(string_view::of(c"reproducible"), info.reproducible()))
            .add_i32(string_view::of(c"reruns"), info.reruns);
        (*event.add_i32(string_view::of(c"reproduced"), info.reproduced))
            .add_i32(string_view::of(c"same_signature"), info.same_signature);
        (*event.add_i32(string_view::of(c"child_age"), info.child_age))
            .add_bool(string_view::of(c"replayed"), info.replayed);
        event.add_bool(string_view::of(c"state_dependent"), info.state_dependent);
        event.add_usize(string_view::of(c"history_needed"), info.history_needed);
        event.add_usize(string_view::of(c"history_available"), info.history_available);
        event.add_usize(string_view::of(c"replay_executions"), info.replay_executions);
        (*event.add_bool(string_view::of(c"minimized"), info.minimized))
            .add_i32(string_view::of(c"min_tests"), info.minimization.tests);
        event.add_usize(string_view::of(c"min_nodes_before"), info.minimization.nodes_before);
        event.add_usize(string_view::of(c"min_nodes_after"), info.minimization.nodes_after);
        event.add_str(
            string_view::of(c"amplify"),
            if info.amplify_ran { if info.amplify.amplified { c"yes".p() } else { c"no".p() } } else { c"skipped".p() },
        );
        if info.state_dependent {
            (*(*event.add(string_view::of(c"bundle"), info.bundle_path.to_basic_string_view()))
                .add_i32(string_view::of(c"bundle_runs"), info.bundle_runs))
            .add_i32(string_view::of(c"bundle_hits"), info.bundle_hits);
        }
        if info.amplify_ran {
            event.add(string_view::of(c"amplified_args"), info.amplify.args.to_basic_string_view());
            (*event.add_i32(string_view::of(c"amplified_hits"), info.amplify.hits))
                .add_i32(string_view::of(c"amplified_processes"), info.amplify.processes);
            event.add_i32(string_view::of(c"amplify_processes"), info.amplify.total_processes);
            (*event.add_f64(string_view::of(c"amplify_time_sec"), info.amplify.time_sec))
                .add(string_view::of(c"amplify_note"), info.amplify.note.to_basic_string_view());
        }
        (*(*event.add(string_view::of(c"origin"), lineage.origin.to_basic_string_view()))
            .add(string_view::of(c"detail"), lineage.detail.to_basic_string_view()))
        .add_u32(string_view::of(c"parent"), lineage.parent_id);
        (*event.add(string_view::of(c"path"), path.to_basic_string_view()))
            .add_i32(string_view::of(c"worker"), self.id);
        if self.config().randomize_d8_flags {
            let a = string_view::of(c"d8_random_args");
            rt::object!(string, t = self.random_args_text());
            event.add(a, t.to_basic_string_view());
        }
        {
            let a = string_view::of(c"stderr");
            rt::object!(string, t = Self::first_lines(execution.stderr_output.p()));
            event.add(a, t.to_basic_string_view());
        }
        self.fuzzer.log_event(event.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessCrashClosure {
    pub this_: Ptr<Worker>,
}

impl ProcessCrashClosure {
    #[inline]
    pub unsafe fn call(&self) -> bool { self.this_.stopping() }
}

impl Worker {
    /// Writes NAME.js (the minimized program, or the original), NAME.orig.js
    /// (if minimized), NAME.txt (the report) and NAME.history/NNN.js (the
    /// programs a state-dependent crash needs first). Returns the .js path.
    #[inline]
    pub unsafe fn save_crash(
        &self,
        ret: Ptr<string>,
        source: Ptr<string>,
        final_source: Ptr<string>,
        execution: Ptr<Execution>,
        lineage: Ptr<Lineage>,
        info: Ptr<CrashInfo>,
        unique: bool,
        hash: usize,
        history: Ptr<vector<string, allocator<string>>>,
    ) {
        rt::object!(string, mut base = self.crash_base(execution.signal, hash));
        rt::scoped!(string, status = string::new());
        if info.reproducible() {
            rt::object!(
                string,
                t = string_printf(
                    c"reproducible (%d/%d fresh-target runs crashed)".p(),
                    rt::va!(info.reproduced, info.reruns)
                )
            );
            status.assign_move(t);
        } else if info.state_dependent {
            {
                let history_needed = info.history_needed;
                rt::object!(string, t = base.substr(base.rfind_2(b'/' as i8, usize::MAX).wrapping_add(1), usize::MAX));
                rt::object!(string, t_2 = string_printf(c"STATE-DEPENDENT: does not crash alone, crashes after the %zu program(s) in %s.history/ ran in the same d8 (replay them in order first)".p(), rt::va!(history_needed, t.c_str())));
                status.assign_move(t_2);
            }
            if !info.bundle_path.empty() {
                rt::object!(string, t = base_name(info.bundle_path.p()));
                rt::object!(
                    string,
                    t_2 = string_printf(
                        c", or run %s with d8 --bundle-reprl (%d/%d plain d8 runs crashed)".p(),
                        rt::va!(t.c_str(), info.bundle_hits, info.bundle_runs)
                    )
                );
                status.add_assign(t_2);
            }
        } else if info.amplify.amplified {
            rt::object!(string, t = string_printf(c"AMPLIFIED: not reproduced in %d fresh-target runs, but %d/%d plain d8 processes crashed with the extra flags: %s".p(), rt::va!(info.reruns, info.amplify.hits, info.amplify.processes, info.amplify.args.c_str())));
            status.assign_move(t);
        } else {
            rt::object!(
                string,
                t = string_printf(
                    c"NOT reproduced (%d fresh-target runs%s)".p(),
                    rt::va!(
                        info.reruns,
                        if info.replayed {
                            c", nor behind the target's history".p()
                        } else {
                            Ptr::new(rt::EMPTY.as_ptr())
                        }
                    )
                )
            );
            status.assign_move(t);
        }
        rt::local!(header, string);
        {
            rt::temp!(t, TargetOptions);
            rt::temp!(t_2, string);
            string_printf(header, c"// redline crash: signal %d, %s\n// signature: %s\n// %s, worker %d (target had run %d programs), origin %s (%s), parent #%u, generation %d\n// d8 %s\n".p(), rt::va!(execution.signal, if info.minimized { c"minimized".p() } else { c"not minimized".p() }, info.signature.text.c_str(), status.c_str(), self.id, info.child_age, lineage.origin.c_str(), lineage.detail.c_str(), lineage.parent_id, lineage.generation, ({
                self.current_target(t.p());
                t.live().command_line(t_2.p());
                t_2.live()
            }).c_str()));
        }
        let _header = rt::guard(header);
        rt::scoped!(string, error = string::new());
        add_string_copy(ret, base.p(), c".js".p());
        let _path = rt::guard(ret);
        if {
            rt::object!(string, t = add::<i8, CharTraitsI8, BasicStringShortI8>(header, final_source));
            !write_string_to_file(ret, t.to_basic_string_view(), error.p())
        } {
            redline_warn!(LOG.p().cast(), c"%s".p(), error.c_str());
        }
        if info.minimized {
            rt::object!(string, t = add_string_copy(base.p(), c".orig.js".p()));
            rt::object!(string, t_2 = add::<i8, CharTraitsI8, BasicStringShortI8>(header, source));
            write_string_to_file(t, t_2.to_basic_string_view(), error.p());
        }
        // The program the amplified flags reproduce, if the amplify step
        // changed it (wrapped in try/catch).
        rt::scoped!(string, amplified_program = string::new());
        if info.amplify.amplified && !info.amplify.program.empty() {
            {
                rt::object!(string, t = base.substr(base.rfind_2(b'/' as i8, usize::MAX).wrapping_add(1), usize::MAX));
                rt::object!(string, t_2 = add_string(t, c".amplified.js".p()));
                amplified_program.assign_move(t_2);
            }
            rt::object!(string, t = add_string_copy(base.p(), c".amplified.js".p()));
            rt::object!(string, t_2 = add::<i8, CharTraitsI8, BasicStringShortI8>(header, info.amplify.program.p()));
            write_string_to_file(t, t_2.to_basic_string_view(), error.p());
        }
        if info.state_dependent {
            rt::object!(string, mut dir = add_string_copy(base.p(), c".history".p()));
            if make_directories(dir.p(), error.p()) {
                let mut i: usize = 0;
                while i < history.size() {
                    {
                        rt::object!(string, t = string_printf(c"%s/%03zu.js".p(), rt::va!(dir.c_str(), i)));
                        write_string_to_file(t, history.index(i).to_basic_string_view(), error.p());
                    }
                    i += 1;
                }
            } else {
                redline_warn!(LOG.p().cast(), c"%s".p(), error.c_str());
            }
        }
        rt::local!(report, string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            string_printf(report, c"signal: %d\nexit_code: %d\nsignature: %s\nunique_crash_edges: %s\nreproducible: %s\nfresh_target_runs: %d\nfresh_target_crashes: %d\nsame_signature_crashes: %d\ntarget_age: %d executions before the crash\nhistory_replayed: %s\nstate_dependent: %s\nhistory_needed: %zu of %zu\nminimized: %s (%d tests, %zu -> %zu nodes)\nd8_random_args: %s\n%s%s\n--- stderr ---\n%s\n--- stdout ---\n%s\n--- fuzzout ---\n%s\n".p(), rt::va!(execution.signal, execution.exit_code, info.signature.text.c_str(), if unique { c"yes".p() } else { c"no".p() }, if info.reproducible() { c"yes".p() } else { c"no".p() }, info.reruns, info.reproduced, info.same_signature, info.child_age, if info.replayed { c"yes".p() } else { c"no".p() }, if info.state_dependent { c"yes".p() } else { c"no".p() }, info.history_needed, info.history_available, if info.minimized { c"yes".p() } else { c"no".p() }, info.minimization.tests, info.minimization.nodes_before, info.minimization.nodes_after, ({
                self.random_args_text(t.p());
                t.live()
            }).c_str(), ({
                Self::amplify_report_lines(t_2.p(), info, amplified_program.p());
                t_2.live()
            }).c_str(), ({
                Self::bundle_report_lines(t_3.p(), info);
                t_3.live()
            }).c_str(), ({
                truncate(t_4.p(), execution.stderr_output.p(), MAX_SAVED_OUTPUT);
                t_4.live()
            }).c_str(), ({
                truncate(t_5.p(), execution.stdout_output.p(), MAX_SAVED_OUTPUT);
                t_5.live()
            }).c_str(), ({
                truncate(t_6.p(), execution.fuzzout.p(), MAX_SAVED_OUTPUT);
                t_6.live()
            }).c_str()));
        }
        let _report = rt::guard(report);
        {
            rt::object!(string, t = add_string_copy(base.p(), c".txt".p()));
            write_string_to_file(t, report.to_basic_string_view(), error.p());
        }
        log(
            LogLevel::Warning,
            LOG.p().cast(),
            c"CRASH [%s] (%s%s%s) saved to %s".p(),
            rt::va!(
                info.signature.text.c_str(),
                if unique { c"new crash edges".p() } else { c"known crash edges".p() },
                if info.reproducible() {
                    Ptr::new(rt::EMPTY.as_ptr())
                } else if info.state_dependent {
                    c", state-dependent".p()
                } else {
                    c", not reproducible".p()
                },
                if info.minimized { c", minimized".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                ret.c_str()
            ),
        );
        core::mem::forget(_path);
    }

    /// Separates the random flags from the other random decisions: a change
    /// of the flags does not change the programs.
    pub const FLAGS_SEED_SALT: usize = 0x5DEECE66D;
}

impl Fuzzer {
    // ---------------------------------------------------------------------------
    // Fuzzer

    pub unsafe fn construct(&self, config: Ptr<FuzzConfig>) {
        self.config.construct_move(config);
        self.stats.construct();
        self.stages.construct();
        self.m().captures = [
            atomic::<usize, __atomic_base<usize>>::new(),
            atomic::<usize, __atomic_base<usize>>::new(),
            atomic::<usize, __atomic_base<usize>>::new(),
            atomic::<usize, __atomic_base<usize>>::new(),
            atomic::<usize, __atomic_base<usize>>::new(),
            atomic::<usize, __atomic_base<usize>>::new(),
        ];
        self.m().stop = AtomicBool::from_value(false);
        self.m().failed = AtomicBool::from_value(false);
        self.m().failure = string::new();
        self.m().failure_mutex = mutex::new();
        self.m().coverage = SharedCoverage::new();
        self.m().targets = VectorU32PairF64::new();
        self.m().focus = VectorU32PairU32::new();
        self.m().feature_weights = unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>::new();
        self.m().unfocused_programs = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().unfocused_features = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().geometry = CoverageGeometry::new();
        self.m().target_flags_mutex = mutex::new();
        self.m().target_flags = vector::<TargetFlagEntry, allocator<TargetFlagEntry>>::new();
        self.m().has_target_flags = AtomicBool::from_value(false);
        self.m().target_children_completed = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().target_children_hit = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().corpus = unique_ptr::<Corpus, default_delete<Corpus>>::new();
        self.m().mutators = unique_ptr::<MutatorSet, default_delete<MutatorSet>>::new();
        self.m().generators = unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::new();
        self.m().minimizer = unique_ptr::<Minimizer, default_delete<Minimizer>>::new();
        self.m().minimizer_reducers = vector::<Ptr<Reducer>, allocator<Ptr<Reducer>>>::new();
        self.m().env = Ptr::null();
        self.m().discovered_env = unique_ptr::<Environment, default_delete<Environment>>::new();
        self.m().codegen_mutator = Ptr::null();
        self.m().prefix_mutator = Ptr::null();
        self.m().empty_program = ProgramPtr::new();
        self.m().events = JsonlWriter::new();
        self.m().start_ms = 0;
        self.m().import_files = vector::<string, allocator<string>>::new();
        self.m().next_import = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().workers_importing = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().crash_mutex = mutex::new();
        self.m().crash_hashes = UnorderedSetUsize::new();
        self.crash_signatures.construct();
        self.m().amplifier = unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>::new();
        self.m().workers = VectorWorker::new();
    }

    pub unsafe fn destroy(&self) {
        for worker in rt::each(self.workers.begin_mut().__i, self.workers.end_mut().__i) {
            worker.join();
        }
        if !eq_unique_ptr(self.feature_weights, Ptr::null()) && FeatureWeights::active() == self.feature_weights.get() {
            FeatureWeights::set_active(Ptr::null());
        }
        self.workers.destroy_2();
        self.amplifier.destroy::<(), (), (), ()>();
        self.crash_signatures.destroy();
        self.crash_hashes.destroy();
        self.import_files.destroy_2();
        self.events.destroy();
        self.empty_program.destroy();
        self.discovered_env.destroy::<(), (), (), ()>();
        self.minimizer_reducers.destroy();
        self.minimizer.destroy::<(), (), (), ()>();
        self.generators.destroy::<(), (), (), ()>();
        self.mutators.destroy::<(), (), (), ()>();
        self.corpus.destroy::<(), (), (), ()>();
        self.target_flags.destroy_2();
        self.feature_weights.destroy::<(), (), (), ()>();
        self.focus.destroy();
        self.targets.destroy();
        self.coverage.destroy();
        self.failure.destroy();
        self.config.destroy();
    }

    /// Creates the output directory, the event log and the components, and
    /// initializes the in-process V8. Returns false with a message on failure.
    pub unsafe fn initialize(&self, error: Ptr<string>) -> bool {
        if {
            rt::object!(string, t = add_string_copy(self.config.out_dir.p(), c"/crashes".p()));
            !make_directories(t, error)
        } {
            return false;
        }
        if self.config.save_corpus && {
            rt::object!(string, t = add_string_copy(self.config.out_dir.p(), c"/corpus".p()));
            !make_directories(t, error)
        } {
            return false;
        }
        rt::object!(string, mut events_path = add_string_copy(self.config.out_dir.p(), c"/events.jsonl".p()));
        if !self.events.open(events_path.p(), /* truncate= */ false) {
            {
                rt::object!(string, t = add_str_copy(c"cannot open ".p(), events_path.p()));
                error.assign_move(t);
            }
            return false;
        }
        if !initialize_v8(self.config.v8_flags.p(), error) {
            return false;
        }
        // The amplify step (DESIGN.md 5.8); FuzzConfig::load validated it.
        {
            rt::scoped!(JsonValue, amplify_params = JsonValue::new());
            if !JsonValue::parse(self.config.amplify_params.to_basic_string_view(), amplify_params.p(), error) {
                return false;
            }
            self.amplifier.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_amplify_strategy(
                    self.config.amplify_strategy.to_basic_string_view(),
                    amplify_params.p(),
                    error,
                ))
                .0,
            ));
            if eq_unique_ptr(self.amplifier, Ptr::null()) {
                return false;
            }
        }
        // The selection strategies (core/selection.h). The configuration was
        // validated by FuzzConfig::load, so errors here are unexpected.
        rt::scoped!(
            UniquePtrProgram,
            seeds = SelectorRegistry::<Program>::instance().create(self.config.selection.seeds.p(), error)
        );
        if eq_unique_ptr(seeds, Ptr::null()) {
            return false;
        }
        rt::scoped!(SelectionConfig, partner_config = SelectionConfig::new_copy(self.config.selection.partners.p()));
        if partner_config.strategy.empty() {
            partner_config.strategy.assign_str_2(c"uniform-partner".p());
        }
        rt::scoped!(
            UniquePtrProgram,
            partners = SelectorRegistry::<Program>::instance().create(partner_config.p(), error)
        );
        if eq_unique_ptr(partners, Ptr::null()) {
            return false;
        }
        self.corpus
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_with_2_args(seeds.p(), partners.p())).0));
        self.mutators.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(MutatorSet::create_default()).0));
        self.generators.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(GeneratorSet::create_default()).0));
        self.minimizer
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_minimizer(self.config.minimizer)).0));
        for name in
            rt::each(self.config.minimizer_reducers.begin_mut().__i, self.config.minimizer_reducers.end_mut().__i)
        {
            self.minimizer_reducers.push_back_move(self.minimizer.find(name.to_basic_string_view())); // names validated by FuzzConfig::load
        }
        self.m().env = Environment::default();
        rt::scoped!(
            UniquePtrMutatorSelector,
            mutator_selector =
                SelectorRegistry::<Mutator>::instance().create(self.config.selection.mutators.p(), error)
        );
        if eq_unique_ptr(mutator_selector, Ptr::null())
            || !self.mutators.set_selector(UniquePtrMutatorSelector::new_move(mutator_selector.p()), error)
        {
            return false;
        }
        rt::scoped!(
            UniquePtrGeneratorSelector,
            generator_selector =
                SelectorRegistry::<Generator>::instance().create(self.config.selection.generators.p(), error)
        );
        if eq_unique_ptr(generator_selector, Ptr::null())
            || !self.generators.set_selector(UniquePtrGeneratorSelector::new_move(generator_selector.p()), error)
        {
            return false;
        }
        self.mutators.configure_prefix(self.config.prefix_min_values, self.config.prefix_extra_values);
        self.m().codegen_mutator = self.mutators.find(string_view::of(c"CodeGen"));
        if self.codegen_mutator.is_null() {
            error.assign_str_2(c"the CodeGen mutator is required for bootstrapping".p());
            return false;
        }
        self.m().prefix_mutator = self.mutators.find(string_view::of(c"Prefix"));
        rt::scoped!(Lineage, empty = Lineage::new());
        empty.origin.assign_str_2(c"empty".p());
        self.empty_program.assign_shared_ptr(Ptr::to(
            &mut rt::scoped(Program::parse(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(Lineage::new_copy(empty.p())).0),
                error,
            ))
            .0,
        ));
        if eq_value_ptrrtcvoid(self.empty_program, Ptr::null()) {
            return false;
        }
        self.collect_imports();
        // Coverage counters and change-based fuzzing: the targets become watched
        // edges.
        self.m().config.target.watch_optimized = self.config.watch_optimized;
        let mut targets_code_edges: u32 = 0;
        if !self.config.targets_file.empty() {
            if !read_targets_file(
                self.config.targets_file.p(),
                self.targets.p(),
                self.focus.p(),
                targets_code_edges.p(),
                error,
            ) {
                return false;
            }
            if !self.config.focus {
                self.focus.clear();
            }
            self.config.target.watch_edges.clear();
            for target in rt::each(self.targets.begin_mut().__i, self.targets.end_mut().__i) {
                self.config.target.watch_edges.push_back_copy(target.first);
            }
        }
        let mut i: i32 = 0;
        while i < self.config.jobs {
            {
                rt::scoped!(unique_ptr<Worker, default_delete<Worker>>, worker = make_unique_worker(self.p(), i));
                if !worker.start(error) {
                    {
                        rt::object!(string, t = string_printf(c"worker %d: %s".p(), rt::va!(i, error.c_str())));
                        error.assign_move(t);
                    }
                    return false;
                }
                self.workers.push_back(worker.p());
            }
            i += 1;
        }
        if !self.initialize_feature_weights(targets_code_edges, error) {
            return false;
        }
        // Ask the target what it offers beyond the hand-written model.
        if self.config.introspect {
            rt::scoped!(string, json = string::new());
            rt::scoped!(string, problem = string::new());
            if !self.workers.index_mut(0).introspect(json.p(), problem.p()) {
                redline_warn!(
                    LOG.p().cast(),
                    c"environment introspection failed (%s); using the built-in model only".p(),
                    problem.c_str()
                );
            } else {
                self.discovered_env.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Environment::with_discovered(json.p(), problem.p())).0,
                ));
                if eq_unique_ptr(self.discovered_env, Ptr::null()) {
                    redline_warn!(
                        LOG.p().cast(),
                        c"environment introspection unusable (%s); using the built-in model only".p(),
                        problem.c_str()
                    );
                } else {
                    self.m().env = self.discovered_env.get();
                    log(
                        LogLevel::Info,
                        LOG.p().cast(),
                        c"environment: %zu globals/namespaces with %zu members discovered in the target".p(),
                        rt::va!(self.env.discovered().size(), self.env.discovered_member_count()),
                    );
                }
            }
        }
        true
    }

    /// Builds the feature weights after the workers started (coverage counters
    /// only). `targets_code_edges` is the code edge count of the targets file.
    pub unsafe fn initialize_feature_weights(&self, targets_code_edges: u32, error: Ptr<string>) -> bool {
        let coverage = self.workers.index_mut(0).coverage();
        let mut code_edges: u32 = 0;
        let range = coverage.regions();
        for region in rt::each(range.begin().__i, range.end().__i) {
            if region.kind == region_kind::CODE {
                code_edges = code_edges.wrapping_add(region.count);
            } else if region.kind == region_kind::OPTIMIZED {
                self.m().geometry.optimized_first = region.first;
                self.m().geometry.optimized_count = region.count;
            }
        }
        // The weights and the admission rule of the optimized code features apply
        // in both layouts. Without coverage counters and without optimized code
        // features, all features keep the weight 1.
        if !coverage.counters_mode() && self.geometry.optimized_count == 0 {
            return true;
        }
        if targets_code_edges != 0 && targets_code_edges != code_edges {
            {
                rt::object!(string, t = string_printf(c"%s was made for a d8 with %u code edges, but the target has %u. Run tools/change_targets.py again for this d8.".p(), rt::va!(self.config.targets_file.c_str(), targets_code_edges, code_edges)));
                error.assign_move(t);
            }
            return false;
        }
        self.m().geometry.counters = coverage.counters_mode();
        self.m().geometry.bucket_first = coverage.bucket_base();
        self.m().geometry.features = coverage.num_edges();
        self.m().geometry.watched = coverage.watched().size() as u32;
        self.feature_weights.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(FeatureWeights::build(
                coverage,
                self.config.feature_weights.p(),
                self.targets.p(),
                self.focus.p(),
            ))
            .0,
        ));
        FeatureWeights::set_active(self.feature_weights.get());
        log(LogLevel::Info, LOG.p().cast(), c"coverage %s: %u edges (%u code), %u optimized code features, %u watched edges, %zu target edges, %u focus edges".p(), rt::va!(if self.geometry.counters { c"counters".p() } else { c"bits".p() }, coverage.real_edges(), code_edges, self.geometry.optimized_count, self.geometry.watched, self.feature_weights.target_edges().size(), self.feature_weights.focus_edges()));
        true
    }

    /// Change-based fuzzing with a focus: removes the features outside the focus
    /// from the new features of a program. They stay claimed, so they do not
    /// count again. Returns false if no feature is left (the program is not kept).
    pub unsafe fn keep_focused(&self, claimed: Ptr<vector<u32, allocator<u32>>>) -> bool {
        let weights = self.feature_weights.get();
        if claimed.empty() || weights.is_null() || !weights.filters_admission() {
            return !claimed.empty();
        }
        let before = claimed.size();
        claimed.erase_wrap_iter(
            __wrap_iter::from_ptr(remove_if_u32(claimed.begin_mut(), claimed.end_mut(), move |feature: u32| {
                !weights.in_focus(feature)
            })),
            __wrap_iter::from_ptr(claimed.end_mut()),
        );
        self.unfocused_features.fetch_add(before.wrapping_sub(claimed.size()), MEMORY_ORDER_RELAXED);
        if claimed.empty() {
            self.unfocused_programs.fetch_add(1, MEMORY_ORDER_RELAXED);
            return false;
        }
        true
    }

    pub unsafe fn record_target_flags(&self, args: Ptr<vector<string, allocator<string>>>, score: f64) {
        if score <= 0.0 {
            return;
        }
        rt::object!(lock = scoped_lock::construct(self.target_flags_mutex.p()));
        for entry in rt::each(self.target_flags.begin_mut().__i, self.target_flags.end_mut().__i) {
            if eq_2(entry.args.p(), args) {
                entry.m().score = rt::max(entry.score, score);
                return;
            }
        }
        if self.target_flags.size() < 64 {
            self.target_flags.push_back_move_2(Ptr::to(
                &mut rt::scoped(TargetFlagEntry { args: vector::new_copy_vector(args), score }).0,
            ));
        } else {
            let worst = min_element(
                self.target_flags.begin_mut(),
                self.target_flags.end_mut(),
                |a: Ptr<TargetFlagEntry>, b: Ptr<TargetFlagEntry>| a.score < b.score,
            );
            if score > worst.score {
                rt::scoped!(TargetFlagEntry, t = TargetFlagEntry { args: vector::new_copy_vector(args), score });
                worst.deref().assign_move(t.p());
            }
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.has_target_flags,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn record_target_child(&self, hit: bool) {
        if hit {
            self.target_children_hit.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
        self.target_children_completed.fetch_add(1, MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn draw_d8_flags(&self, ret: Ptr<vector<string, allocator<string>>>, rng: Ptr<Random>) {
        let mut profile = D8FlagProfile::Maglev;
        parse_d8_flag_profile(self.config.d8_flag_profile.p(), profile.p());
        let fixed = self.config.target.args.p();
        rt::object!(vector<string, allocator<string>>, fresh = random_d8_flags(rng, profile, fixed));
        if self.targets.empty()
            || !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
                &self.has_target_flags,
                MEMORY_ORDER_RELAXED,
            )
        {
            *ret.m() = vector::new_move(fresh);
            return;
        }
        // When most children reach target edges, `effective_target_guided_chance` lowers
        // the guided probability so that new children get fresh random flags.
        let completed = self.target_children_completed.load(MEMORY_ORDER_ACQUIRE);
        let hit = self.target_children_hit.load(MEMORY_ORDER_RELAXED);
        let effective_guided_chance = effective_target_guided_chance(completed, hit);
        if !rng.chance(effective_guided_chance) {
            *ret.m() = vector::new_move(fresh);
            return;
        }
        rt::scoped!(vector<string, allocator<string>>, base = vector::<string, allocator<string>>::new());
        {
            rt::object!(lock = scoped_lock::construct(self.target_flags_mutex.p()));
            if self.target_flags.empty() {
                *ret.m() = vector::new_move(fresh);
                return;
            }
            let mut best = rng.index(self.target_flags.size());
            let k = target_tournament();
            for _ in 1..k {
                let candidate = rng.index(self.target_flags.size());
                if self.target_flags.index_mut(candidate).score > self.target_flags.index_mut(best).score {
                    best = candidate;
                }
            }
            base.assign_value_vector(self.target_flags.index_mut(best).args.p());
        }
        if rng.chance(target_mutate_chance()) {
            combine_d8_flags(ret, base.p(), fresh, rng, fixed);
            return;
        }
        *ret.m() = vector::new_move(base.p());
    }

    /// " | focus x/y | target x/y | opt n | buckets n" for the status line.
    /// Empty without coverage counters and without optimized code features.
    /// add_coverage_stats() adds the same numbers to an event.
    pub unsafe fn coverage_status(&self, ret: Ptr<string>) {
        if eq_unique_ptr(self.feature_weights, Ptr::null()) {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        if !eq_unique_ptr(self.feature_weights, Ptr::null()) && self.feature_weights.has_focus() {
            rt::object!(
                string,
                t = string_printf(
                    c" | focus %u/%u".p(),
                    rt::va!(self.focus_seen(), self.feature_weights.focus_edges())
                )
            );
            ret.add_assign(t);
        }
        if !eq_unique_ptr(self.feature_weights, Ptr::null()) && !self.feature_weights.target_edges().empty() {
            let count = move |edges: Ptr<vector<u32, allocator<u32>>>| -> u32 {
                let mut found: u32 = 0;
                for edge in rt::values(edges.begin().__i, edges.end().__i) {
                    if self.coverage.is_seen(edge) {
                        found = found.wrapping_add(1);
                    }
                }
                found
            };
            rt::object!(
                string,
                t = string_printf(
                    c" | target %u/%zu (line %u/%zu)".p(),
                    rt::va!(
                        count(self.feature_weights.target_edges()),
                        self.feature_weights.target_edges().size(),
                        count(self.feature_weights.line_target_edges()),
                        self.feature_weights.line_target_edges().size()
                    )
                )
            );
            ret.add_assign(t);
        }
        if self.geometry.optimized_count != 0 {
            rt::object!(
                string,
                t = string_printf(
                    c" | opt %u".p(),
                    rt::va!(self.coverage.count_seen(
                        self.geometry.optimized_first,
                        self.geometry.optimized_first.wrapping_add(self.geometry.optimized_count).wrapping_sub(1)
                    ))
                )
            );
            ret.add_assign(t);
        }
        if self.geometry.watched != 0 {
            rt::object!(
                string,
                t = string_printf(
                    c" | buckets %u".p(),
                    rt::va!(self.coverage.count_seen(self.geometry.bucket_first, self.geometry.features))
                )
            );
            ret.add_assign(t);
        }
        core::mem::forget(_out);
    }

    /// Number of focus edges that the session reached.
    pub unsafe fn focus_seen(&self) -> u32 {
        let mut found: u32 = 0;
        let range = self.feature_weights.focus();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let first = parts.first.p();
            let last = parts.second.p();
            found = found.wrapping_add(self.coverage.count_seen(*first, *last));
            begin.inc();
        }
        found
    }

    pub unsafe fn add_coverage_stats(&self, event: Ptr<JsonObject>) {
        if eq_unique_ptr(self.feature_weights, Ptr::null()) {
            return;
        }
        if self.feature_weights.has_focus() {
            (*(*event).add_u32(string_view::of(c"focus_found"), self.focus_seen()))
                .add_u32(string_view::of(c"focus_total"), self.feature_weights.focus_edges());
            (*event)
                .add_usize(string_view::of(c"unfocused_programs"), self.unfocused_programs.load(MEMORY_ORDER_RELAXED));
        }
        if self.geometry.counters {
            let mut found: u32 = 0;
            let range = self.feature_weights.target_edges();
            for edge in rt::values(range.begin().__i, range.end().__i) {
                if self.coverage.is_seen(edge) {
                    found = found.wrapping_add(1);
                }
            }
            (*(*event).add_u32(string_view::of(c"target_found"), found))
                .add_usize(string_view::of(c"target_total"), self.feature_weights.target_edges().size());
            if !self.targets.empty() && self.config.randomize_d8_flags {
                (*(*event).add_usize(string_view::of(c"target_children_completed"), self.target_children_completed()))
                    .add_usize(string_view::of(c"target_children_hit"), self.target_children_hit());
            }
        }
        if self.geometry.optimized_count != 0 {
            (*event).add_u32(
                string_view::of(c"opt_found"),
                self.coverage.count_seen(
                    self.geometry.optimized_first,
                    self.geometry.optimized_first.wrapping_add(self.geometry.optimized_count).wrapping_sub(1),
                ),
            );
        }
        if self.geometry.counters {
            (*event).add_u32(
                string_view::of(c"bucket_found"),
                self.coverage.count_seen(self.geometry.bucket_first, self.geometry.features),
            );
        }
    }

    pub unsafe fn collect_imports(&self) {
        for path in rt::each(self.config.imports.begin_mut().__i, self.config.imports.end_mut().__i) {
            rt::object!(vector<string, allocator<string>>, files = list_files(path, Ptr::to(&mut rt::scoped(string::with_value(c".js".p(), rt::zeroed!(allocator<i8>))).0)));
            if files.empty() {
                redline_warn!(LOG.p().cast(), c"--import=%s: no .js files found".p(), path.c_str());
            }
            self.import_files.insert_copy_with_last_wrap_iter_ptr_2(
                __wrap_iter::from_ptr(self.import_files.end_mut()),
                files.begin_mut(),
                files.end_mut(),
            );
        }
        // Spread big directories over the workers in a reproducible order that
        // does not put all the slow tests of one directory on one worker.
        let rng = Random::new(self.config.seed);
        let mut i = self.import_files.size();
        while i > 1 {
            swap(self.import_files.index_mut(i - 1), self.import_files.index_mut(rng.index(i)));
            i -= 1;
        }
    }

    /// Records a fatal problem and stops the session.
    pub unsafe fn fail(&self, message: Ptr<string>) {
        {
            rt::object!(lock = scoped_lock::construct(self.failure_mutex.p()));
            if self.failure.empty() {
                self.failure.assign_str_str_2(message);
            }
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.failed, true, MEMORY_ORDER_SEQ_CST);
        self.request_stop();
    }

    /// True if the amplify step may run for this signature now (reserves it).
    pub unsafe fn claim_amplify(&self, signature: Ptr<CrashSignature>) -> bool {
        rt::object!(lock = scoped_lock::construct(self.crash_mutex.p()));
        let info = self.crash_signatures.index_copy(signature.hash.p());
        if eq_unique_ptr(self.amplifier, Ptr::null()) || info.amplify >= self.amplifier.dyn_per_signature() {
            return false;
        }
        info.m().amplify = info.amplify.wrapping_add(1);
        true
    }

    pub unsafe fn register_crash(&self, source_hash: usize, signature: Ptr<CrashSignature>) -> CrashDecision {
        rt::object!(lock = scoped_lock::construct(self.crash_mutex.p()));
        let mut decision = CrashDecision::new();
        let info = self.crash_signatures.index_copy(signature.hash.p());
        if info.count == 0 {
            info.text.assign_str_str_2(signature.text.p());
            info.m().first_seen_sec = wall_clock_now_ms().wrapping_sub(self.start_ms) as f64 / 1000.0;
            self.stats.crash_signatures.assign(self.crash_signatures.size());
        }
        info.m().count = info.count.wrapping_add(1);
        decision.signature_count = info.count;
        decision.new_source = self.crash_hashes.insert_copy(source_hash.p()).second;
        decision.save = decision.new_source && info.saved < self.config.max_crashes_per_signature;
        decision.minimize = decision.save && info.minimized < self.config.minimize_crashes_per_signature;
        // Reserve the slots now so that concurrent crashes of the same signature
        // do not all get saved/minimized; record_crash_outcome corrects the counts.
        if decision.save {
            info.m().saved = info.saved.wrapping_add(1);
        }
        if decision.minimize {
            info.m().minimized = info.minimized.wrapping_add(1);
        }
        decision
    }

    pub unsafe fn record_crash_outcome(
        &self,
        signature: Ptr<CrashSignature>,
        saved: bool,
        minimized: bool,
        reproduced: bool,
        path: Ptr<string>,
    ) {
        rt::object!(lock = scoped_lock::construct(self.crash_mutex.p()));
        let info = self.crash_signatures.index_copy(signature.hash.p());
        // register_crash reserved a save slot and a minimize slot; give back the
        // minimize slot if the minimization did not happen or failed, so the
        // next crash of this signature gets a chance.
        if saved && !minimized && info.minimized > 0 {
            info.m().minimized = info.minimized.wrapping_sub(1);
        }
        if reproduced {
            info.m().reproduced = info.reproduced.wrapping_add(1);
        }
        if saved && info.first_path.empty() {
            info.first_path.assign_str_str_2(path);
        }
        self.write_signature_summary();
    }

    /// Rewrites DIR/crashes/signatures.txt.
    /// Called with crash_mutex held.
    pub unsafe fn write_signature_summary(&self) {
        rt::scoped!(
            string,
            text = string::with_value(
                c"# signature | crashes | saved | minimized | reproduced | first seen (s) | first file\n".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let begin = self.crash_signatures.begin_mut();
        let end = self.crash_signatures.end_mut();
        while ne(begin, end) {
            {
                let parts = begin.deref();
                let info = parts.second.p();
                rt::object!(
                    string,
                    t = string_printf(
                        c"%s | %d | %d | %d | %d | %.0f | %s\n".p(),
                        rt::va!(
                            info.text.c_str(),
                            info.count,
                            info.saved,
                            info.minimized,
                            info.reproduced,
                            info.first_seen_sec,
                            info.first_path.c_str()
                        )
                    )
                );
                text.add_assign(t);
            }
            begin.inc();
        }
        rt::scoped!(string, error = string::new());
        if {
            rt::object!(string, t = add_string_copy(self.config.out_dir.p(), c"/crashes/signatures.txt".p()));
            !write_string_to_file(t, text.to_basic_string_view(), error.p())
        } {
            redline_warn!(LOG.p().cast(), c"%s".p(), error.c_str());
        }
    }

    pub unsafe fn save_corpus_program(&self, program: Ptr<Program>) -> bool {
        let lineage = program.lineage();
        rt::object!(string, header = string_printf(c"// redline corpus #%u | origin %s | parent #%u +%d | generation %d | %zu new edges | %zu nodes | worker %d%s%s\n".p(), rt::va!(program.id, lineage.origin.c_str(), lineage.parent_id, lineage.chain, lineage.generation, program.edges.size(), program.node_count(), lineage.worker, if lineage.detail.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c" | ".p() }, lineage.detail.c_str())));
        rt::object!(
            string,
            path = string_printf(c"%s/corpus/%06u.js".p(), rt::va!(self.config.out_dir.c_str(), program.id))
        );
        rt::scoped!(string, error = string::new());
        if {
            rt::object!(string, t = add::<i8, CharTraitsI8, BasicStringShortI8>(header, program.source()));
            !write_string_to_file(path, t.to_basic_string_view(), error.p())
        } {
            redline_warn!(LOG.p().cast(), c"%s".p(), error.c_str());
            return false;
        }
        true
    }

    pub unsafe fn log_event(&self, event: Ptr<JsonObject>) {
        // Every event carries the session time so logs of different runs can be
        // aligned.
        rt::scoped!(JsonObject, stamped = JsonObject::new());
        stamped.add_f64(string_view::of(c"t"), wall_clock_now_ms().wrapping_sub(self.start_ms) as f64 / 1000.0);
        rt::object!(string, line = stamped.to_string());
        rt::object!(string, body = event.to_string());
        // {"t":1.5} + {"event":...} -> {"t":1.5,"event":...}
        line.pop_back();
        line.add_assign_i8(b',' as i8);
        {
            rt::object!(string, t = body.substr(1, usize::MAX));
            line.add_assign(t);
        }
        self.events.write_line(line.to_basic_string_view());
    }

    pub unsafe fn should_stop(&self) -> bool {
        if self.stop_requested() {
            return true;
        }
        if self.config.duration_sec > 0.0
            && wall_clock_now_ms().wrapping_sub(self.start_ms) as f64 / 1000.0 >= self.config.duration_sec
        {
            return true;
        }
        if self.config.max_execs > 0 && self.stats.executions.load(MEMORY_ORDER_SEQ_CST) >= self.config.max_execs {
            return true;
        }
        false
    }

    /// One line summarizing the session so far.
    pub unsafe fn status_line(&self, ret: Ptr<string>) {
        let elapsed_ms = wall_clock_now_ms().wrapping_sub(self.start_ms);
        let elapsed_s: f64 = rt::max(0.001f64, elapsed_ms as f64 / 1000.0);
        let execs = self.stats.executions.load(MEMORY_ORDER_SEQ_CST);
        let fuzz = self.stats.fuzz_executions.load(MEMORY_ORDER_SEQ_CST);
        let produced = fuzz.wrapping_add(self.stats.invalid.load(MEMORY_ORDER_SEQ_CST));
        let exec_share = percent(
            self.stats.exec_time_us.load(MEMORY_ORDER_SEQ_CST),
            rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul(self.config.jobs as usize),
        );
        {
            rt::object!(string, t = format_duration(elapsed_ms / 1000));
            rt::temp!(t_2, string);
            string_printf(ret, c"%s | execs %llu (%.0f/s) | cov %.3f%% (%u edges)%s | corpus %zu | ok %.1f%% fail %.1f%% timeout %.1f%% | invalid %.2f%% noop %llu | crashes %llu (%llu sigs, %llu repro) | cands %llu flaky %llu | min %llu tests (%.1f%% of execs, %.1f%% of time) | exec %.0f%% busy | avg exec %.1f ms | avg nodes %.0f (corpus %.0f)".p(), rt::va!(t.c_str(), execs as u64, execs as f64 / elapsed_s, 100.0 * self.coverage.coverage_fraction(), self.coverage.found_edges(), ({
                self.coverage_status(t_2.p());
                t_2.live()
            }).c_str(), self.corpus.size(), percent(self.stats.succeeded.load(MEMORY_ORDER_SEQ_CST), fuzz), percent(self.stats.failed.load(MEMORY_ORDER_SEQ_CST), fuzz), percent(self.stats.timed_out.load(MEMORY_ORDER_SEQ_CST), fuzz), percent(self.stats.invalid.load(MEMORY_ORDER_SEQ_CST), produced), self.stats.noop.load(MEMORY_ORDER_SEQ_CST) as u64, self.stats.crashed.load(MEMORY_ORDER_SEQ_CST) as u64, self.stats.crash_signatures.load(MEMORY_ORDER_SEQ_CST) as u64, (self.stats.crashes_reproduced.load(MEMORY_ORDER_SEQ_CST) as u64).wrapping_add(self.stats.crashes_state_dependent.load(MEMORY_ORDER_SEQ_CST) as u64), self.stats.candidates.load(MEMORY_ORDER_SEQ_CST) as u64, self.stats.flaky.load(MEMORY_ORDER_SEQ_CST) as u64, self.stats.minimizer_tests.load(MEMORY_ORDER_SEQ_CST) as u64, percent(self.stats.minimizer_tests.load(MEMORY_ORDER_SEQ_CST), execs), percent(self.stats.minimizer_time_us.load(MEMORY_ORDER_SEQ_CST), rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul(self.config.jobs as usize)), exec_share, if execs == 0 { 0.0f64 } else { self.stats.exec_time_us.load(MEMORY_ORDER_SEQ_CST) as f64 / 1000.0 / execs as f64 }, if fuzz == 0 { 0.0f64 } else { self.stats.fuzz_nodes.load(MEMORY_ORDER_SEQ_CST) as f64 / fuzz as f64 }, if self.stats.corpus_added.load(MEMORY_ORDER_SEQ_CST) == 0 { 0.0f64 } else { self.stats.corpus_nodes.load(MEMORY_ORDER_SEQ_CST) as f64 / self.stats.corpus_added.load(MEMORY_ORDER_SEQ_CST) as f64 }));
        }
        let _line = rt::guard(ret);
        core::mem::forget(_line);
    }

    /// The per-component tables (mutators, reducers, scheduler, generators).
    pub unsafe fn component_tables(&self, ret: Ptr<string>, include_generators: bool) {
        {
            let a = string_view::of(c"mutators");
            rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.mutators.components());
            format_stats_table(ret, a, t);
        }
        let _out = rt::guard(ret);
        {
            let a = string_view::of(c"reducers");
            rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.minimizer.components());
            rt::object!(string, t_2 = format_stats_table(a, t));
            ret.add_assign(t_2);
        }
        rt::local!(enabled, [bool; NUM_STAGES as usize]);
        for i in 0..NUM_STAGES {
            *enabled.cast::<bool>().offset(i as isize).m() =
                self.config.stages.p().cast::<StageOptions>().offset(i as isize).stats;
        }
        {
            rt::object!(string, t = self.stages.format(enabled.cast()));
            ret.add_assign(t);
        }
        {
            let a = string_view::of(c"seeds");
            let mut t: [Ptr<Component>; 1] = [self.corpus.seed_stats()];
            rt::scoped!(
                vector<Ptr<Component>, allocator<Ptr<Component>>>,
                t_2 = vector::from_initializer_list(initializer_list::<Ptr<Component>>::of(t.p().raw()))
            );
            rt::object!(string, t_3 = format_stats_table(a, t_2.p()));
            ret.add_assign(t_3);
        }
        if include_generators {
            let a = string_view::of(c"generators");
            rt::object!(vector<Ptr<Component>, allocator<Ptr<Component>>>, t = self.generators.components());
            rt::object!(string, t_2 = format_stats_table(a, t));
            ret.add_assign(t_2);
        }
        core::mem::forget(_out);
    }

    pub unsafe fn write_stats_event(&self) {
        rt::scoped!(JsonObject, event = JsonObject::new());
        event.add_str(string_view::of(c"event"), c"stats".p());
        event.add_usize(string_view::of(c"executions"), self.stats.executions.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"fuzz_executions"), self.stats.fuzz_executions.load(MEMORY_ORDER_SEQ_CST));
        (*event.add_usize(string_view::of(c"succeeded"), self.stats.succeeded.load(MEMORY_ORDER_SEQ_CST)))
            .add_usize(string_view::of(c"failed"), self.stats.failed.load(MEMORY_ORDER_SEQ_CST));
        (*event.add_usize(string_view::of(c"timed_out"), self.stats.timed_out.load(MEMORY_ORDER_SEQ_CST)))
            .add_usize(string_view::of(c"crashed"), self.stats.crashed.load(MEMORY_ORDER_SEQ_CST));
        (*event.add_usize(string_view::of(c"invalid"), self.stats.invalid.load(MEMORY_ORDER_SEQ_CST)))
            .add_usize(string_view::of(c"noop"), self.stats.noop.load(MEMORY_ORDER_SEQ_CST));
        (*event.add_usize(string_view::of(c"candidates"), self.stats.candidates.load(MEMORY_ORDER_SEQ_CST)))
            .add_usize(string_view::of(c"flaky"), self.stats.flaky.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"corpus"), self.corpus.size());
        event.add_usize(string_view::of(c"corpus_added"), self.stats.corpus_added.load(MEMORY_ORDER_SEQ_CST));
        event.add_f64(string_view::of(c"coverage"), self.coverage.coverage_fraction());
        (*event.add_u32(string_view::of(c"found_edges"), self.coverage.found_edges()))
            .add_u32(string_view::of(c"num_edges"), self.coverage.num_edges());
        event.add_usize(string_view::of(c"suppressed_flaky_edges"), self.coverage.suppressed_flaky_edges());
        self.add_coverage_stats(event.p());
        event.add_usize(string_view::of(c"unique_crashes"), self.stats.unique_crashes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"duplicate_crashes"), self.stats.duplicate_crashes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"harvested_crashes"), self.stats.harvested_crashes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"crash_signatures"), self.stats.crash_signatures.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(
            string_view::of(c"crashes_reproduced"),
            self.stats.crashes_reproduced.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(
            string_view::of(c"crashes_state_dependent"),
            self.stats.crashes_state_dependent.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(string_view::of(c"crashes_amplified"), self.stats.crashes_amplified.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"amplify_processes"), self.stats.amplify_processes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"crashes_bundled"), self.stats.crashes_bundled.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"bundle_processes"), self.stats.bundle_processes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(
            string_view::of(c"crash_replay_executions"),
            self.stats.crash_replay_executions.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(string_view::of(c"imports_total"), self.stats.imports_total.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"imports_added"), self.stats.imports_added.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"imports_failed"), self.stats.imports_failed.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"imports_redundant"), self.stats.imports_redundant.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"minimizer_tests"), self.stats.minimizer_tests.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"minimizer_time_us"), self.stats.minimizer_time_us.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(
            string_view::of(c"minimizer_nodes_removed"),
            self.stats.minimizer_nodes_removed.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(
            string_view::of(c"minimizer_rejected"),
            self.stats.minimizer_rejected.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(string_view::of(c"rerun_executions"), self.stats.rerun_executions.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(
            string_view::of(c"explore_executions"),
            self.stats.explore_executions.load(MEMORY_ORDER_SEQ_CST),
        );
        event.add_usize(string_view::of(c"explore_applied"), self.stats.explore_applied.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"explore_timeouts"), self.stats.explore_timeouts.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"exec_time_us"), self.stats.exec_time_us.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"fuzz_nodes"), self.stats.fuzz_nodes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"corpus_nodes"), self.stats.corpus_nodes.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(string_view::of(c"mutation_time_us"), self.stats.mutation_time_us.load(MEMORY_ORDER_SEQ_CST));
        event.add_usize(
            string_view::of(c"infrastructure_failures"),
            self.stats.infrastructure_failures.load(MEMORY_ORDER_SEQ_CST),
        );
        {
            let a = string_view::of(c"stages");
            rt::object!(string, t = self.stages.to_json());
            event.add_raw(a, t.to_basic_string_view());
        }
        self.log_event(event.p());
    }

    /// Saves the programs of a stage that matched its capture rule (see
    /// engine/stages.h) under out_dir/captures/<stage>/. Returns false once
    /// the rule's cap is reached.
    pub unsafe fn write_capture(
        &self,
        stage: Stage,
        trigger: CaptureTrigger,
        mutator: string_view,
        parent: Ptr<Program>,
        child: Ptr<string>,
        details: Ptr<JsonObject>,
        worker: i32,
    ) -> bool {
        let rule = self.config.stage_mut(stage).capture.p();
        let index = self
            .captures
            .p()
            .cast::<atomic<usize, __atomic_base<usize>>>()
            .offset(stage as isize)
            .fetch_add(1, MEMORY_ORDER_RELAXED);
        if index >= rule.max as usize {
            return false;
        }
        let mut dir = rt::room!(string);
        {
            rt::object!(string, t = add_string_copy(self.config.out_dir.p(), c"/captures/".p()));
            rt::scoped!(string, t_2 = string::with_string_view(stage_name(stage), rt::zeroed!(allocator<i8>)));
            add_string_string(dir.p(), t, t_2.p());
        }
        let _dir = rt::guard(dir.p());
        rt::scoped!(string, error = string::new());
        if !make_directories(dir.p(), error.p()) {
            redline_warn!(LOG.p().cast(), c"capture: %s".p(), error.c_str());
            return false;
        }
        rt::object!(
            string,
            base = string_printf(
                c"%s/%04llu-%.*s%s%.*s".p(),
                rt::va!(
                    dir.c_str(),
                    index as u64,
                    capture_trigger_name(trigger).size() as i32,
                    capture_trigger_name(trigger).data(),
                    if mutator.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c"-".p() },
                    mutator.size() as i32,
                    mutator.data()
                )
            )
        );
        if !parent.is_null() {
            rt::object!(string, t = add_string_copy(base, c".parent.js".p()));
            write_string_to_file(t, parent.source().to_basic_string_view(), error.p());
        }
        if !child.empty() {
            rt::object!(string, t = add_string_copy(base, c".child.js".p()));
            write_string_to_file(t, child.to_basic_string_view(), error.p());
        }
        rt::scoped!(JsonObject, sidecar = JsonObject::new());
        (*sidecar.add(string_view::of(c"stage"), stage_name(stage)))
            .add(string_view::of(c"trigger"), capture_trigger_name(trigger));
        (*sidecar.add(string_view::of(c"mutator"), mutator)).add_i32(string_view::of(c"worker"), worker);
        sidecar
            .add_f64(string_view::of(c"elapsed_sec"), wall_clock_now_ms().wrapping_sub(self.start_ms) as f64 / 1000.0);
        if !parent.is_null() {
            (*sidecar.add_u32(string_view::of(c"parent_id"), parent.id))
                .add(string_view::of(c"parent_origin"), parent.lineage().origin.to_basic_string_view());
            sidecar.add(string_view::of(c"parent_detail"), parent.lineage().detail.to_basic_string_view());
        }
        {
            let a = string_view::of(c"details");
            rt::object!(string, t = details.to_string());
            sidecar.add_raw(a, t.to_basic_string_view());
        }
        {
            rt::object!(string, t = add_string_copy(base, c".json".p()));
            rt::object!(string, t_2 = sidecar.to_string());
            rt::object!(string, t_3 = add_string(t_2, c"\n".p()));
            write_string_to_file(t, t_3.to_basic_string_view(), error.p());
        }
        if index + 1 == rule.max as usize {
            log(
                LogLevel::Info,
                LOG.p().cast(),
                c"capture: %s reached its cap of %d, no more files for this stage".p(),
                rt::va!(dir.c_str(), rule.max),
            );
        }
        true
    }

    /// Minimizes with the configured reducer order (stages.minimize.reducers).
    pub unsafe fn minimize(
        &self,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
        options: Ptr<MinimizerOptions>,
    ) -> MinimizationResult {
        if self.minimizer_reducers.empty() {
            return self.minimizer.minimize_with_options(tree, oracle, checker, options);
        }
        self.minimizer.minimize_with_with_options(self.minimizer_reducers.p(), tree, oracle, checker, options)
    }

    /// Runs the session until a stop condition (duration, max_execs, stop
    /// request) is met. Returns a process exit code.
    pub unsafe fn run(&self) -> i32 {
        self.m().start_ms = wall_clock_now_ms();
        {
            rt::scoped!(JsonObject, event = JsonObject::new());
            {
                rt::temp!(t, string);
                event.add_str(string_view::of(c"event"), c"start".p()).add_raw(
                    string_view::of(c"config"),
                    ({
                        self.config.to_json(t.p(), FuzzConfigDetail::Compact);
                        t.live()
                    })
                    .to_basic_string_view(),
                );
            }
            // The strategies as built, with every parameter filled in.
            rt::scoped!(JsonObject, selectors = JsonObject::new());
            {
                let a = string_view::of(c"seeds");
                rt::object!(string, t = effective_selector::<Program, *const Program>(self.corpus.seeds()));
                selectors.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"partners");
                rt::object!(string, t = effective_selector::<Program, *const Program>(self.corpus.partners()));
                selectors.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"mutators");
                rt::object!(string, t = effective_selector::<Mutator, *mut Mutator>(self.mutators.selector()));
                selectors.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"generators");
                rt::object!(string, t = effective_selector::<Generator, *mut Generator>(self.generators.selector()));
                selectors.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"selectors");
                rt::object!(string, t = selectors.to_string());
                event.add_raw(a, t.to_basic_string_view());
            }
            event.add_usize(string_view::of(c"imports"), self.import_files.size());
            event.add_u32(string_view::of(c"num_edges"), self.coverage.num_edges());
            event.add_str(
                string_view::of(c"coverage_mode"),
                if self.geometry.counters { c"counters".p() } else { c"bits".p() },
            );
            if self.geometry.counters {
                (*event.add_u32(string_view::of(c"watched_edges"), self.geometry.watched))
                    .add_u32(string_view::of(c"optimized_features"), self.geometry.optimized_count);
                event.add_usize(
                    string_view::of(c"target_edges"),
                    if !eq_unique_ptr(self.feature_weights, Ptr::null()) {
                        self.feature_weights.target_edges().size()
                    } else {
                        0
                    },
                );
                event.add_u32(
                    string_view::of(c"focus_edges"),
                    if !eq_unique_ptr(self.feature_weights, Ptr::null()) {
                        self.feature_weights.focus_edges()
                    } else {
                        0
                    },
                );
            } else if self.geometry.optimized_count != 0 {
                event.add_u32(string_view::of(c"optimized_features"), self.geometry.optimized_count);
            }
            self.log_event(event.p());
        }
        log(LogLevel::Info, LOG.p().cast(), c"session: %d worker(s), seed %llu, %u edges in target, %zu file(s) to import, seeds %.*s, partners %.*s, mutators %.*s, generators %.*s, output %s".p(), rt::va!(self.config.jobs, self.config.seed as u64, self.coverage.num_edges(), self.import_files.size(), self.corpus.seeds().name_program().size() as i32, self.corpus.seeds().name_program().data(), self.corpus.partners().name_program().size() as i32, self.corpus.partners().name_program().data(), self.mutators.selector().name().size() as i32, self.mutators.selector().name().data(), self.generators.selector().name().size() as i32, self.generators.selector().name().data(), self.config.out_dir.c_str()));
        for worker in rt::each(self.workers.begin_mut().__i, self.workers.end_mut().__i) {
            worker.launch();
        }
        let mut last_stats_ms = self.start_ms;
        let mut last_corpus: usize = 0;
        let mut intervals: i32 = 0;
        let mut import_reported = self.import_files.empty();
        while !self.should_stop() {
            sleep_for::<_, 1000, 1000000, 1000000>(milliseconds::from_i32(200));
            let now = wall_clock_now_ms();
            if !import_reported
                && self.workers_importing.load(MEMORY_ORDER_SEQ_CST) == 0
                && self.next_import.load(MEMORY_ORDER_SEQ_CST) >= self.import_files.size()
            {
                import_reported = true;
                log(
                    LogLevel::Info,
                    LOG.p().cast(),
                    c"import done: %llu files, %llu added, %llu redundant, %llu failed; coverage %.3f%%, corpus %zu"
                        .p(),
                    rt::va!(
                        self.stats.imports_total.load(MEMORY_ORDER_SEQ_CST) as u64,
                        self.stats.imports_added.load(MEMORY_ORDER_SEQ_CST) as u64,
                        self.stats.imports_redundant.load(MEMORY_ORDER_SEQ_CST) as u64,
                        self.stats.imports_failed.load(MEMORY_ORDER_SEQ_CST) as u64,
                        100.0 * self.coverage.coverage_fraction(),
                        self.corpus.size()
                    ),
                );
                rt::scoped!(JsonObject, event = JsonObject::new());
                (*event.add_str(string_view::of(c"event"), c"import_done".p()))
                    .add_usize(string_view::of(c"total"), self.stats.imports_total.load(MEMORY_ORDER_SEQ_CST));
                event.add_usize(string_view::of(c"added"), self.stats.imports_added.load(MEMORY_ORDER_SEQ_CST));
                event.add_usize(string_view::of(c"redundant"), self.stats.imports_redundant.load(MEMORY_ORDER_SEQ_CST));
                event.add_usize(string_view::of(c"failed"), self.stats.imports_failed.load(MEMORY_ORDER_SEQ_CST));
                event.add_f64(string_view::of(c"coverage"), self.coverage.coverage_fraction());
                self.log_event(event.p());
            }
            if self.config.stats_interval_sec > 0.0
                && now.wrapping_sub(last_stats_ms) as f64 / 1000.0 >= self.config.stats_interval_sec
            {
                last_stats_ms = now;
                intervals = intervals.wrapping_add(1);
                self.write_stats_event();
                if !self.config.quiet {
                    let corpus_size = self.corpus.size();
                    {
                        rt::temp!(t, string);
                        self.status_line(t.p());
                        log(
                            LogLevel::Info,
                            LOG.p().cast(),
                            c"%s (+%zu)".p(),
                            rt::va!(t.live().c_str(), corpus_size.wrapping_sub(last_corpus)),
                        );
                    }
                    last_corpus = corpus_size;
                    if self.config.component_stats {
                        rt::object!(string, t = self.component_tables(intervals % 10 == 0));
                        fputs(t.c_str().raw(), (*stderr.p()).raw());
                    }
                }
            }
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.stop, true, MEMORY_ORDER_SEQ_CST);
        for worker in rt::each(self.workers.begin_mut().__i, self.workers.end_mut().__i) {
            worker.join();
        }
        self.write_stats_event();
        {
            rt::scoped!(JsonObject, event = JsonObject::new());
            (*event.add_str(string_view::of(c"event"), c"end".p())).add_str(
                string_view::of(c"reason"),
                if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.failed, MEMORY_ORDER_SEQ_CST) {
                    c"failure".p()
                } else {
                    c"stop".p()
                },
            );
            event.add_f64(
                string_view::of(c"elapsed_sec"),
                wall_clock_now_ms().wrapping_sub(self.start_ms) as f64 / 1000.0,
            );
            self.log_event(event.p());
        }
        self.events.flush();
        {
            rt::temp!(t, string);
            self.status_line(t.p());
            log(LogLevel::Info, LOG.p().cast(), c"final: %s".p(), rt::va!(t.live().c_str()));
        }
        if self.config.component_stats {
            rt::object!(string, t = self.component_tables(true));
            fputs(t.c_str().raw(), (*stderr.p()).raw());
        }
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.failed, MEMORY_ORDER_SEQ_CST) {
            redline_error!(LOG.p().cast(), c"%s".p(), self.failure.c_str());
            return 1;
        }
        0
    }
}
