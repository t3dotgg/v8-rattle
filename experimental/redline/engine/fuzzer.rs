// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/fuzzer.cc, experimental/redline/engine/fuzzer.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::{Construct, JsonValue};
use crate::experimental::redline::commands::{minimize_command, roundtrip_command, selftest_command, selftest_selection};
use crate::experimental::redline::engine::amplifier::{AmplifyResult, AmplifyStrategy};
use crate::experimental::redline::minimizer::minimizer::{MinimizationResult, MinimizerOptions};
use crate::imports::{destroy_47, fputs, join, remove, stderr};
use crate::lib::algorithm::{count_if, remove_if, replace, set_intersection, sort_ptr___wrap_iter};
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseI32, AtomicBaseTrue, AtomicBaseUsize, AtomicI32, AtomicUsize, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::bit::popcount;
use crate::lib::chrono::DurationI64Milli;
use crate::lib::deque::{DequeIteratorString_2, deque};
use crate::lib::functional::{function, function_2, function_3, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{WrapIterU32PairPtr_4, __wrap_iter, back_inserter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{__map_iterator, ne};
use crate::lib::memory::{
    allocator, default_delete, eq_unique_ptr, eq_x, eq_x_const, make_unique_2, make_unique_6, shared_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::string::{CharTraitsI8, add, add_move_move, add_move_str, add_str, add_str_string, basic_string, swap};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::{sleep_for, thread};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorStringAllocator, VectorStringPairAllocatorString, VectorU32Allocator, VectorU32PairAllocatorF64,
    VectorU32PairAllocatorU32, VectorWasmType,
};
use crate::src::copies::lib::bit::bit_width;
use crate::src::copies::lib::vector::eq;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::file_util::{
    base_name, list_files, make_directories, read_file_to_string, write_string_to_file,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{LogLevel, get_log_level, log, redline_error, redline_warn, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::time_util::{Stopwatch, monotonic_now_us, wall_clock_now_ms};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm::{min_element, set_difference};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::memory::{make_unique, make_unique_fuzzer};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::{Component, ComponentStats, format_stats_table};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::Environment;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::{Lineage, Program};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::{
    SelectionConfig, SelectionOutcome, SelectionOutcomeKind, Selector, SelectorRegistry, Selector_2,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::Corpus;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, read_targets_file};
#[cfg(feature = "redline")]
use crate::experimental::redline::d8::cov::region_kind;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::{AmplifyRequest, AmplifyStrategyVtable, create_amplify_strategy};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::config::{FuzzConfig, FuzzConfigDetail};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::crash::{CrashSignature, make_reprl_bundle};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::d8_flags::{
    D8FlagProfile, combine_d8_flags, effective_target_guided_chance, parse_d8_flag_profile, random_d8_flags,
    target_mutate_chance, target_probe_execs, target_tournament,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::importer::{ImportInfo, ImportOptions, import_source};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::shared_coverage::SharedCoverage;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::stages::{
    CaptureRule, CaptureTrigger, NUM_STAGES, Stage, StageOptions, StageStats, StageTable, capture_trigger_name,
    stage_name,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::{CoverageMap, FeatureKind};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::execution::{Execution, Outcome, outcome_name};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::process_run::{ProcessResult, run_process};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::reprl::ReprlChild;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::runner::ScriptRunner;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::target_options::TargetOptions;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Node, count_nodes};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{begin_generator_usage, generators_used};
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::Minimizer;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::{RuntimeAssistedMutator, RuntimeAssistedMutatorVtable};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet, MutatorVtable};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutators::apply_mutation;
#[cfg(feature = "redline")]
use crate::lib::map::MapSignatureInfo;
#[cfg(feature = "redline")]
use crate::lib::memory::{
    UniquePtrAmplifyStrategy, UniquePtrCorpus, UniquePtrEnvironment, UniquePtrFeatureWeights,
    UniquePtrGeneratorSelector, UniquePtrGeneratorSet, UniquePtrMinimizer, UniquePtrMutatorSelector,
    UniquePtrMutatorSet, UniquePtrProgramSelector, UniquePtrScriptRunner, UniquePtrSyntaxChecker, UniquePtrTree,
    UniquePtrWorker,
};
#[cfg(feature = "redline")]
use crate::lib::tree::{TreeIteratorSignatureInfo, TreeNodeSignatureInfo};
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorComponent, VectorCoverageMapRegion, VectorDiscoveredApi, VectorExploreProbe, VectorGeneratorPtrAllocator,
    VectorReducerPtrAllocator, VectorTargetFlagEntry, VectorWorker,
};

/// Session-wide counters. Everything a worker does is accounted here (and,
/// per component, in the ComponentStats of mutators/generators/reducers).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStats {
    /// all target executions
    pub executions: AtomicUsize,
    /// ... of fresh mutation results
    pub fuzz_executions: AtomicUsize,
    /// outcome of fuzz executions
    pub succeeded: AtomicUsize,
    pub failed: AtomicUsize,
    pub timed_out: AtomicUsize,
    pub crashed: AtomicUsize,
    /// rejected by the V8 parser
    pub invalid: AtomicUsize,
    /// mutator found nothing to do
    pub noop: AtomicUsize,
    /// executions with new edges
    pub candidates: AtomicUsize,
    /// candidates that failed determinism
    pub flaky: AtomicUsize,
    pub corpus_added: AtomicUsize,
    pub imports_total: AtomicUsize,
    pub imports_added: AtomicUsize,
    /// parse error / failed / timed out
    pub imports_failed: AtomicUsize,
    /// ran fine, no new edges
    pub imports_redundant: AtomicUsize,
    /// crashes reaching new crash edges
    pub unique_crashes: AtomicUsize,
    pub duplicate_crashes: AtomicUsize,
    /// Crashes of minimizer probes and determinism reruns (--harvest-crashes).
    pub harvested_crashes: AtomicUsize,
    /// distinct signatures so far
    pub crash_signatures: AtomicUsize,
    /// reproduced in a fresh target
    pub crashes_reproduced: AtomicUsize,
    /// only with history
    pub crashes_state_dependent: AtomicUsize,
    /// reproduced by the amplify step
    pub crashes_amplified: AtomicUsize,
    /// plain d8 runs of the amplify step
    pub amplify_processes: AtomicUsize,
    /// State-dependent crashes whose NAME.bundle.js crashed in a plain d8 run.
    pub crashes_bundled: AtomicUsize,
    /// plain d8 runs of the bundles
    pub bundle_processes: AtomicUsize,
    /// spent on history replays
    pub crash_replay_executions: AtomicUsize,
    pub minimizer_tests: AtomicUsize,
    pub minimizer_time_us: AtomicUsize,
    pub minimizer_nodes_removed: AtomicUsize,
    /// result failed verification
    pub minimizer_rejected: AtomicUsize,
    pub rerun_executions: AtomicUsize,
    /// instrumented runs
    pub explore_executions: AtomicUsize,
    /// ... that produced a mutation
    pub explore_applied: AtomicUsize,
    pub explore_timeouts: AtomicUsize,
    pub exec_time_us: AtomicUsize,
    /// AST nodes of executed mutants
    pub fuzz_nodes: AtomicUsize,
    /// AST nodes of added corpus programs
    pub corpus_nodes: AtomicUsize,
    pub mutation_time_us: AtomicUsize,
    pub infrastructure_failures: AtomicUsize,
}

impl FuzzerStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).executions = AtomicUsize::from_d(0);
        (*this).fuzz_executions = AtomicUsize::from_d(0);
        (*this).succeeded = AtomicUsize::from_d(0);
        (*this).failed = AtomicUsize::from_d(0);
        (*this).timed_out = AtomicUsize::from_d(0);
        (*this).crashed = AtomicUsize::from_d(0);
        (*this).invalid = AtomicUsize::from_d(0);
        (*this).noop = AtomicUsize::from_d(0);
        (*this).candidates = AtomicUsize::from_d(0);
        (*this).flaky = AtomicUsize::from_d(0);
        (*this).corpus_added = AtomicUsize::from_d(0);
        (*this).imports_total = AtomicUsize::from_d(0);
        (*this).imports_added = AtomicUsize::from_d(0);
        (*this).imports_failed = AtomicUsize::from_d(0);
        (*this).imports_redundant = AtomicUsize::from_d(0);
        (*this).unique_crashes = AtomicUsize::from_d(0);
        (*this).duplicate_crashes = AtomicUsize::from_d(0);
        (*this).harvested_crashes = AtomicUsize::from_d(0);
        (*this).crash_signatures = AtomicUsize::from_d(0);
        (*this).crashes_reproduced = AtomicUsize::from_d(0);
        (*this).crashes_state_dependent = AtomicUsize::from_d(0);
        (*this).crashes_amplified = AtomicUsize::from_d(0);
        (*this).amplify_processes = AtomicUsize::from_d(0);
        (*this).crashes_bundled = AtomicUsize::from_d(0);
        (*this).bundle_processes = AtomicUsize::from_d(0);
        (*this).crash_replay_executions = AtomicUsize::from_d(0);
        (*this).minimizer_tests = AtomicUsize::from_d(0);
        (*this).minimizer_time_us = AtomicUsize::from_d(0);
        (*this).minimizer_nodes_removed = AtomicUsize::from_d(0);
        (*this).minimizer_rejected = AtomicUsize::from_d(0);
        (*this).rerun_executions = AtomicUsize::from_d(0);
        (*this).explore_executions = AtomicUsize::from_d(0);
        (*this).explore_applied = AtomicUsize::from_d(0);
        (*this).explore_timeouts = AtomicUsize::from_d(0);
        (*this).exec_time_us = AtomicUsize::from_d(0);
        (*this).fuzz_nodes = AtomicUsize::from_d(0);
        (*this).corpus_nodes = AtomicUsize::from_d(0);
        (*this).mutation_time_us = AtomicUsize::from_d(0);
        (*this).infrastructure_failures = AtomicUsize::from_d(0);
    }
}

/// The coordinator of one fuzzing session: owns the configuration, the
/// shared state (corpus, coverage, components, event log) and the worker
/// threads. Each worker owns a target process and mutates/executes
/// independently; the only shared mutable state is the corpus (mutex), the
/// coverage bits (atomics) and the counters.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer {
    pub config: FuzzConfig,
    pub stats: FuzzerStats,
    /// per-stage counters
    pub stages: StageTable,
    /// files written per stage
    pub captures: [AtomicUsize; NUM_STAGES as usize],
    pub stop: atomic<bool, AtomicBaseBool>,
    pub failed: atomic<bool, AtomicBaseBool>,
    pub failure: basic_string<i8>,
    pub failure_mutex: mutex,
    pub coverage: SharedCoverage,
    /// Coverage counters and change-based fuzzing (exec/coverage.h): the targets
    /// of --targets, the weight table that the rarity strategy reads, and the
    /// feature ranges for the statistics. Empty without coverage counters.
    pub targets: VectorU32PairAllocatorF64,
    pub focus: VectorU32PairAllocatorU32,
    pub feature_weights: UniquePtrFeatureWeights,
    /// Programs and features that keep_focused() removed.
    pub unfocused_programs: AtomicUsize,
    pub unfocused_features: AtomicUsize,
    pub geometry: CoverageGeometry,
    pub target_flags_mutex: mutex,
    pub target_flags: VectorTargetFlagEntry,
    pub has_target_flags: atomic<bool, AtomicBaseBool>,
    pub target_children_completed: AtomicUsize,
    pub target_children_hit: AtomicUsize,
    pub corpus: UniquePtrCorpus,
    pub mutators: UniquePtrMutatorSet,
    pub generators: UniquePtrGeneratorSet,
    pub minimizer: UniquePtrMinimizer,
    /// The configured reducer order (stages.minimize.reducers); empty: the
    /// default order.
    pub minimizer_reducers: VectorReducerPtrAllocator,
    pub env: *const Environment,
    /// owns env when introspected
    pub discovered_env: UniquePtrEnvironment,
    pub codegen_mutator: *mut Mutator,
    pub prefix_mutator: *mut Mutator,
    pub empty_program: shared_ptr<Program, *const Program>,
    pub events: JsonlWriter,
    pub start_ms: usize,
    /// Import work queue, drained by the workers before they start fuzzing.
    pub import_files: VectorStringAllocator,
    pub next_import: AtomicUsize,
    pub workers_importing: AtomicI32,
    pub crash_mutex: mutex,
    pub crash_hashes: UnorderedSetUsize,
    pub crash_signatures: MapSignatureInfo,
    /// the amplify step (5.8)
    pub amplifier: UniquePtrAmplifyStrategy,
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
    pub args: VectorStringAllocator,
    pub score: f64,
}

impl rt::Destroy for TargetFlagEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut TargetFlagEntry) { TargetFlagEntry::destroy(this) }
}

/// Crash bookkeeping, by signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureInfo {
    pub text: basic_string<i8>,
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
    pub first_path: basic_string<i8>,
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

#[cfg(feature = "redline")]
impl Fuzzer {
    /// Asks all workers to stop after their current step (signal-safe).
    #[inline]
    pub unsafe fn request_stop(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).stop.base, true, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn stop_requested(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).stop.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const FuzzConfig { &raw const (*this).config }

    #[inline]
    pub unsafe fn corpus(this: *mut Self) -> *mut Corpus { (*this).corpus.deref() }

    #[inline]
    pub unsafe fn mutators(this: *mut Self) -> *mut MutatorSet { (*this).mutators.deref() }

    #[inline]
    pub unsafe fn generators(this: *mut Self) -> *mut GeneratorSet { (*this).generators.deref() }

    /// Target-guided `d8` flag state for change-based fuzzing.
    #[inline]
    pub unsafe fn set_targets_for_test(this: *mut Self, targets: *mut VectorU32PairAllocatorF64) {
        VectorU32PairAllocatorF64::assign_move(&raw mut (*this).targets, targets);
    }

    #[inline]
    pub unsafe fn target_children_completed(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).target_children_completed.base.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn target_children_hit(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).target_children_hit.base.base, MEMORY_ORDER_ACQUIRE)
    }
}

impl CoverageGeometry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { counters: false, optimized_first: 0, optimized_count: 0, bucket_first: 0, features: 0, watched: 0 }
    }
}

impl TargetFlagEntry {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { args: VectorStringAllocator::new_move(&raw mut (*p1).args), score: (*p1).score }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorStringAllocator::assign_move_move(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).score = (*p1).score;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringAllocator::destroy_2(&raw mut (*this).args); }
}

impl SignatureInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).text);
        (*this).count = 0;
        (*this).saved = 0;
        (*this).minimized = 0;
        (*this).reproduced = 0;
        (*this).amplify = 0;
        <basic_string<i8>>::construct(&raw mut (*this).first_path);
        (*this).first_seen_sec = 0.0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).first_path);
        <basic_string<i8>>::destroy(&raw mut (*this).text);
    }
}

impl CrashDecision {
    #[inline]
    pub unsafe fn new() -> Self { Self { new_source: false, save: false, minimize: false, signature_count: 0 } }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Fuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Fuzzer) { Fuzzer::destroy(this) }
}

impl New<*mut TargetFlagEntry, false, (), (), (), false> for TargetFlagEntry {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { TargetFlagEntry::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TargetFlagEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TargetFlagEntry::destroy(this) }
}

impl Construct for SignatureInfo {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SignatureInfo::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for SignatureInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SignatureInfo::destroy(this) }
}

pub static LOG: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub const MAX_SAVED_OUTPUT: usize = 64 * 1024;

/// Keeps the random d8 flags of a target while it lives: a new target
/// process gets the flags of the last one. The reruns, the minimization and
/// the crash triage of a program run with the flags that ran it.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagPin {
    pub child: *mut ReprlChild,
    pub was: bool,
}

#[cfg(feature = "redline")]
impl FlagPin {
    #[inline]
    pub unsafe fn construct(this: *mut Self, child: *mut ReprlChild) {
        (*this).child = child;
        (*this).was = ReprlChild::pinned(child);
        ReprlChild::pin_((*this).child, true);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReprlChild::pin_((*this).child, (*this).was); }
}

#[cfg(feature = "redline")]
impl rt::Destroy for FlagPin {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagPin) { FlagPin::destroy(this) }
}

/// Runs a function when the scope ends (all exits of a loop iteration).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeExit {
    pub fn_: function_6,
}

impl ScopeExit {
    #[inline]
    pub unsafe fn new(fn_: *mut function_6) -> Self { Self { fn_: function_6::new_move(fn_) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::call(&raw const (*this).fn_);
        function_6::destroy(&raw mut (*this).fn_);
    }
}

impl rt::Destroy for ScopeExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeExit) { ScopeExit::destroy(this) }
}

/// {"strategy": NAME, "params": {...}} of a selector as built, for the
/// `start` event.
#[cfg(feature = "redline")]
pub unsafe fn effective_selector<T: Copy, U: Copy>(ret: *mut basic_string<i8>, selector: *const Selector<T>) {
    rt::object!(o = JsonObject::construct());
    JsonObject::add(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"strategy".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        ((**(selector as *const *const Selector_2<T, U>)).name)(selector),
    );
    {
        rt::temp!(t, JsonObject);
        rt::temp!(t_2, basic_string<i8>);
        JsonObject::add_raw(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"params".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                JsonObject::to_string(t_2.p(), {
                    ((**(selector as *const *const Selector_2<T, U>)).params)(t.p(), selector);
                    t.live()
                });
                t_2.live()
            }),
        );
    }
    JsonObject::to_string(ret, o);
}

#[cfg(feature = "redline")]
pub unsafe fn format_duration(ret: *mut basic_string<i8>, seconds: usize) {
    string_printf(
        ret,
        c"%02llu:%02llu:%02llu".as_ptr(),
        rt::va!((seconds / 3600) as u64, (seconds / 60 % 60) as u64, (seconds % 60) as u64),
    );
}

pub unsafe fn percent(part: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { 100.0 * part as f64 / total as f64 }
}

pub unsafe fn truncate(ret: *mut basic_string<i8>, text: *const basic_string<i8>, limit: usize) {
    if <basic_string<i8>>::size(text) <= limit {
        <basic_string<i8>>::construct_copy(ret, text);
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::substr(t.p(), text, 0, limit);
        add_move_str(ret, t.live(), c"\n... (truncated)\n".as_ptr());
    }
}

// ---------------------------------------------------------------------------
// Worker: one thread, one target process.

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub fuzzer: *mut Fuzzer,
    pub id: i32,
    pub rng: Random,
    /// random d8 flags (randomize_d8_flags)
    pub flags_rng: Random,
    pub runner: UniquePtrScriptRunner,
    pub checker: UniquePtrSyntaxChecker,
    pub thread: thread,
    pub consecutive_failures: i32,
    /// target executions of this worker
    pub executions: usize,
    pub history: deque<basic_string<i8>>,
    pub history_bytes: usize,
    pub child_target_buckets: VectorWasmType,
    pub child_target_hits: u32,
    pub child_execs: u32,
}

#[cfg(feature = "redline")]
impl Worker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmType::destroy(&raw mut (*this).child_target_buckets);
        deque::<basic_string<i8>>::destroy_2::<21, 21>(&raw mut (*this).history);
        destroy_47(&raw mut (*this).thread);
        UniquePtrSyntaxChecker::destroy_2::<()>(&raw mut (*this).checker);
        UniquePtrScriptRunner::destroy_2::<()>(&raw mut (*this).runner);
    }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Worker::destroy(this) }
}

/// Everything learned about one crash, for the report and the event log.
#[cfg(feature = "redline")]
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
    pub bundle_path: basic_string<i8>,
    /// why there is no bundle, or why the runs stopped
    pub bundle_note: basic_string<i8>,
    /// plain d8 runs of the bundle
    pub bundle_runs: i32,
    /// ... that crashed with the same signature
    pub bundle_hits: i32,
}

#[cfg(feature = "redline")]
impl CrashInfo {
    #[inline]
    pub unsafe fn reproducible(this: *const Self) -> bool { (*this).reproduced > 0 }
}

#[cfg(feature = "redline")]
impl rt::Destroy for CrashInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashInfo) { CrashInfo::destroy(this) }
}

#[cfg(feature = "redline")]
impl Worker {
    #[inline]
    pub unsafe fn construct(this: *mut Self, fuzzer: *mut Fuzzer, id: i32) {
        (*this).fuzzer = fuzzer;
        (*this).id = id;
        (*this).rng = Random::new(
            (*Fuzzer::config(fuzzer)).seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1),
        );
        (*this).flags_rng = Random::new(
            (*Fuzzer::config(fuzzer)).seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1)
                ^ Self::FLAGS_SEED_SALT,
        );
        (*this).runner = UniquePtrScriptRunner::new();
        (*this).checker = UniquePtrSyntaxChecker::new();
        (*this).thread = thread::new();
        (*this).consecutive_failures = 0;
        (*this).executions = 0;
        (*this).history = deque::<basic_string<i8>>::new();
        (*this).history_bytes = 0;
        (*this).child_target_buckets = VectorWasmType::new();
        (*this).child_target_hits = 0;
        (*this).child_execs = 0;
    }

    /// Starts the target synchronously so that configuration problems are
    /// reported before any thread runs.
    #[inline]
    pub unsafe fn start(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        rt::object!(target = TargetOptions::construct_copy(&raw const (*Fuzzer::config((*this).fuzzer)).target));
        if (*Self::config(this)).randomize_d8_flags {
            // Each new target process gets new random flags (DESIGN.md 5.4).
            <function<*mut VectorStringAllocator>>::assign_move_::<WorkerStartClosure>(
                &raw mut (*target).random_args,
                &mut WorkerStartClosure { this_: this },
            );
        }
        UniquePtrScriptRunner::assign_move_unique_ptr_move(
            &raw mut (*this).runner,
            &mut rt::scoped(ScriptRunner::create(target, (*this).id, error)).0,
        );
        if eq_unique_ptr::<ScriptRunner, default_delete<ScriptRunner>>(
            (*this).runner,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        if !ScriptRunner::initialize((*this).runner.arrow(), error) {
            return false;
        }
        let coverage = ScriptRunner::coverage((*this).runner.arrow()) as *const CoverageMap;
        SharedCoverage::initialize(
            &raw mut (*(*this).fuzzer).coverage,
            CoverageMap::num_edges(coverage),
            CoverageMap::bitmap_size(coverage),
            error,
            CoverageMap::counted_edges(coverage),
            CoverageMap::real_edges(coverage),
        )
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerStartClosure {
    pub this_: *mut Worker,
}

#[cfg(feature = "redline")]
impl WorkerStartClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorStringAllocator, this: *const Self) {
        if !VectorU32PairAllocatorF64::empty(&raw const (*(*(*this).this_).fuzzer).targets)
            && (*(*this).this_).child_execs > 0
        {
            Fuzzer::record_target_child((*(*this).this_).fuzzer, (*(*this).this_).child_target_hits > 0);
        }
        VectorWasmType::assign_usize_usize(
            &raw mut (*(*this).this_).child_target_buckets,
            VectorU32PairAllocatorF64::size(&raw const (*(*(*this).this_).fuzzer).targets),
            &0,
        );
        (*(*this).this_).child_target_hits = 0;
        (*(*this).this_).child_execs = 0;
        Fuzzer::draw_d8_flags(ret, (*(*this).this_).fuzzer, &raw mut (*(*this).this_).flags_rng);
    }
}

#[cfg(feature = "redline")]
impl Worker {
    #[inline]
    pub unsafe fn coverage(this: *const Self) -> *const CoverageMap { ScriptRunner::coverage((*this).runner.arrow()) }

    #[inline]
    pub unsafe fn launch(this: *mut Self) {
        {
            let mut t = rt::room!(LaunchClosure);
            rt::temp!(t_2, thread);
            thread::construct_from_launch_closure(t_2.p(), {
                t = LaunchClosure { this_: this };
                &raw mut t
            });
            thread::assign_move(&raw mut (*this).thread, t_2.live());
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LaunchClosure {
    pub this_: *mut Worker,
}

#[cfg(feature = "redline")]
impl LaunchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Worker::run((*this).this_); }
}

#[cfg(feature = "redline")]
impl Worker {
    /// Runs the environment introspection script in this worker's target and
    /// returns what it printed on fuzzout. Called before launch().
    #[inline]
    pub unsafe fn introspect(this: *mut Self, json: *mut basic_string<i8>, error: *mut basic_string<i8>) -> bool {
        rt::object!(execution = Execution::construct());
        let timeout_us: usize = rt::f64_to_usize((*Self::config(this)).introspect_timeout_ms * 1000.0);
        if !ScriptRunner::run_without_evaluation(
            (*this).runner.arrow(),
            Environment::introspection_script(),
            timeout_us,
            execution,
            error,
        ) {
            return false;
        }
        if !Execution::succeeded(execution) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                string_printf(
                    t_2.p(),
                    c"introspection script %s: %s".as_ptr(),
                    rt::va!(
                        outcome_name((*execution).outcome),
                        <basic_string<i8>>::c_str({
                            Self::first_lines(t.p(), &raw const (*execution).stderr_output);
                            t.live()
                        })
                    ),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        <basic_string<i8>>::assign_str_str_2(json, &raw const (*execution).fuzzout);
        true
    }

    #[inline]
    pub unsafe fn join(this: *mut Self) {
        if thread::joinable(&raw const (*this).thread) {
            join(&raw mut (*this).thread);
        }
    }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const FuzzConfig { Fuzzer::config((*this).fuzzer) }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut FuzzerStats { &raw mut (*(*this).fuzzer).stats }

    #[inline]
    pub unsafe fn stopping(this: *const Self) -> bool { Fuzzer::stop_requested((*this).fuzzer) }

    /// The syntax checker for minimizer probes: only with syntax_check on
    /// (nullptr makes the minimizer skip the in-process parse).
    #[inline]
    pub unsafe fn probe_checker(this: *const Self) -> *mut SyntaxChecker {
        if (*Self::config(this)).syntax_check { (*this).checker.get() } else { std::ptr::null_mut::<SyntaxChecker>() }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        UniquePtrSyntaxChecker::assign_move_unique_ptr_move(
            &raw mut (*this).checker,
            &mut rt::scoped(make_unique_2::<SyntaxChecker>()).0,
        );
        Self::import_phase(this);
        while !Self::stopping(this) {
            Self::fuzz_one(this);
        }
        if (*Self::config(this)).randomize_d8_flags
            && !VectorU32PairAllocatorF64::empty(&raw const (*(*this).fuzzer).targets)
            && (*this).child_execs > 0
        {
            Fuzzer::record_target_child((*this).fuzzer, (*this).child_target_hits > 0);
            (*this).child_execs = 0;
        }
        // Let the target go now; the main thread only joins.
        UniquePtrScriptRunner::reset::<()>(&raw mut (*this).runner, std::ptr::null_mut::<ScriptRunner>());
    }

    // --- execution --------------------------------------------------------

    /// The script that the target runs for `source`: the prelude, then the
    /// program.
    #[inline]
    pub unsafe fn script_for(ret: *mut basic_string<i8>, this: *const Self, source: *const basic_string<i8>) {
        let prelude = &raw const (*Self::config(this)).prelude;
        if <basic_string<i8>>::empty(prelude) {
            <basic_string<i8>>::construct_copy(ret, source);
            return;
        }
        <basic_string<i8>>::construct(ret);
        let _script = rt::guard(ret);
        <basic_string<i8>>::reserve(
            ret,
            <basic_string<i8>>::size(prelude).wrapping_add(1).wrapping_add(<basic_string<i8>>::size(source)),
        );
        <basic_string<i8>>::append(
            <basic_string<i8>>::append_i8(<basic_string<i8>>::append(ret, prelude), c"\n".as_ptr()),
            source,
        );
        core::mem::forget(_script);
    }

    /// Runs `source` behind the prelude without touching per-runner coverage
    /// bookkeeping. Returns false on an infrastructure failure.
    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        source: *const basic_string<i8>,
        execution: *mut Execution,
        mut timeout_us: usize,
    ) -> bool {
        if timeout_us == 0 {
            timeout_us = (*Self::config(this)).target.timeout_us;
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        let ok: bool = if <basic_string<i8>>::empty(&raw const (*Self::config(this)).prelude) {
            ScriptRunner::run_without_evaluation(
                (*this).runner.arrow(),
                <basic_string<i8>>::to_string_view(source),
                timeout_us,
                execution,
                error,
            )
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                ScriptRunner::run_without_evaluation(
                    (*this).runner.arrow(),
                    <basic_string<i8>>::to_string_view({
                        Self::script_for(t.p(), this, source);
                        t.live()
                    }),
                    timeout_us,
                    execution,
                    error,
                )
            }
        };
        if !ok {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).infrastructure_failures.base, 0);
            deque::<basic_string<i8>>::clear::<21, 21>(&raw mut (*this).history);
            (*this).consecutive_failures = (*this).consecutive_failures.wrapping_add(1);
            if (*this).consecutive_failures >= 10 {
                {
                    rt::temp!(t, basic_string<i8>);
                    Fuzzer::fail((*this).fuzzer, {
                        string_printf(
                            t.p(),
                            c"worker %d: target keeps failing: %s".as_ptr(),
                            rt::va!((*this).id, <basic_string<i8>>::c_str(error)),
                        );
                        t.live()
                    });
                }
            } else {
                log(
                    LogLevel::Warning,
                    LOG.p() as *const i8,
                    c"worker %d: execution failed: %s".as_ptr(),
                    rt::va!((*this).id, <basic_string<i8>>::c_str(error)),
                );
            }
            return false;
        }
        (*this).consecutive_failures = 0;
        (*this).executions = (*this).executions.wrapping_add(1);
        (*this).child_execs = (*this).child_execs.wrapping_add(1);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).executions.base, 0);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*Self::stats(this)).exec_time_us.base, (*execution).exec_time_us);
        Self::remember_execution(this, source);
        if Execution::succeeded(execution) {
            Self::observe_target_coverage(this);
        }
        true
    }

    /// The number of target features in `edges` (0 outside change-based fuzzing).
    #[inline]
    pub unsafe fn target_features(edges: *const VectorU32Allocator) -> usize {
        let mut weights = FeatureWeights::active();
        if weights.is_null() {
            return 0;
        }
        count_if::<__wrap_iter<*const u32>, TargetFeaturesClosure>(
            VectorU32Allocator::begin_const(edges),
            VectorU32Allocator::end_const(edges),
            TargetFeaturesClosure { weights: &raw mut weights },
        ) as usize
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TargetFeaturesClosure {
    pub weights: *mut *const FeatureWeights,
}

#[cfg(feature = "redline")]
impl TargetFeaturesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, edge: u32) -> bool { FeatureWeights::is_target(*(*this).weights, edge) }
}

#[cfg(feature = "redline")]
impl Worker {
    /// Tracks per-child target bucket coverage in change-based fuzzing and records
    /// flag combinations that reach target edges or higher hit-count buckets.
    #[inline]
    pub unsafe fn observe_target_coverage(this: *mut Self) {
        if VectorU32PairAllocatorF64::empty(&raw const (*(*this).fuzzer).targets)
            || !(*Self::config(this)).randomize_d8_flags
        {
            return;
        }
        if VectorWasmType::size(&raw const (*this).child_target_buckets)
            != VectorU32PairAllocatorF64::size(&raw const (*(*this).fuzzer).targets)
        {
            VectorWasmType::assign_usize_usize(
                &raw mut (*this).child_target_buckets,
                VectorU32PairAllocatorF64::size(&raw const (*(*this).fuzzer).targets),
                &0,
            );
        }
        let mut hit_any = false;
        let mut new_bucket = false;
        let mut i: usize = 0;
        while i < VectorU32PairAllocatorF64::size(&raw const (*(*this).fuzzer).targets) {
            'next: {
                let count = CoverageMap::hit_count(
                    ScriptRunner::coverage((*this).runner.arrow()),
                    (*VectorU32PairAllocatorF64::index(&raw mut (*(*this).fuzzer).targets, i)).first,
                );
                if count == 0 {
                    break 'next;
                }
                hit_any = true;
                let bit = 1u32.wrapping_shl(CoverageMap::bucket(count.min(255) as u8)) as u8;
                if (*VectorWasmType::index(&raw mut (*this).child_target_buckets, i) & bit) == 0 {
                    *VectorWasmType::index(&raw mut (*this).child_target_buckets, i) |= bit;
                    new_bucket = true;
                }
            }
            i += 1;
        }
        if !hit_any {
            return;
        }
        (*this).child_target_hits = (*this).child_target_hits.wrapping_add(1);
        if !new_bucket {
            return;
        }
        let mut score: f64 = 0.0;
        for i in 0..VectorU32PairAllocatorF64::size(&raw const (*(*this).fuzzer).targets) {
            let bits = *VectorWasmType::index(&raw mut (*this).child_target_buckets, i);
            if bits != 0 {
                score += (*VectorU32PairAllocatorF64::index(&raw mut (*(*this).fuzzer).targets, i)).second
                    * (4.0 + popcount::<u8>(bits) as f64 + bit_width(bits) as f64);
            }
        }
        Fuzzer::record_target_flags(
            (*this).fuzzer,
            ReprlChild::random_args(ScriptRunner::child((*this).runner.arrow())),
            score,
        );
    }

    /// Respawns an unpinned child in change-based fuzzing when it has run
    /// target_probe_execs executions without reaching a single target edge.
    #[inline]
    pub unsafe fn maybe_respawn_for_targets(this: *mut Self) {
        if VectorU32PairAllocatorF64::empty(&raw const (*(*this).fuzzer).targets)
            || !(*Self::config(this)).randomize_d8_flags
        {
            return;
        }
        if ReprlChild::pinned(ScriptRunner::child((*this).runner.arrow())) || (*this).child_target_hits > 0 {
            return;
        }
        let probe = target_probe_execs();
        if probe > 0 && ReprlChild::execs_since_draw(ScriptRunner::child((*this).runner.arrow())) >= probe {
            ReprlChild::kill(ScriptRunner::child((*this).runner.arrow()));
        }
    }

    /// The programs the current target process executed, oldest first (bounded
    /// by crash_history entries and HISTORY_BYTES). A fresh process starts an
    /// empty history; the entry for the execution that killed a process stays
    /// at the end until the next execution.
    #[inline]
    pub unsafe fn remember_execution(this: *mut Self, source: *const basic_string<i8>) {
        if (*Self::config(this)).crash_history <= 0 {
            return;
        }
        if ReprlChild::execs_since_spawn(ScriptRunner::child((*this).runner.arrow())) <= 1 {
            deque::<basic_string<i8>>::clear::<21, 21>(&raw mut (*this).history);
            (*this).history_bytes = 0;
        }
        deque::<basic_string<i8>>::push_back_string(&raw mut (*this).history, source);
        (*this).history_bytes = (*this).history_bytes.wrapping_add(<basic_string<i8>>::size(source));
        while deque::<basic_string<i8>>::size(&raw const (*this).history) > (*Self::config(this)).crash_history as usize
            || ((*this).history_bytes > Self::HISTORY_BYTES
                && deque::<basic_string<i8>>::size(&raw const (*this).history) > 1)
        {
            (*this).history_bytes =
                (*this).history_bytes.wrapping_sub(<basic_string<i8>>::size(deque::<basic_string<i8>>::front::<21>(
                    &raw mut (*this).history,
                )));
            deque::<basic_string<i8>>::pop_front_2::<21>(&raw mut (*this).history);
        }
    }

    pub const HISTORY_BYTES: usize = 8 * 1024 * 1024;

    /// Timeout for minimizer probes, derived from the execution time of the
    /// program being reduced (stages.minimize.probe_timeout*): generous
    /// enough for JIT-tier variance, short enough that a probe which runs
    /// forever is cheap.
    #[inline]
    pub unsafe fn probe_timeout(this: *const Self, exec_time_us: usize) -> usize {
        let c = Self::config(this);
        let mut probe: usize =
            rt::f64_to_usize((*c).probe_timeout_factor * exec_time_us as f64 + (*c).probe_timeout_extra_ms * 1000.0);
        probe = probe.max(rt::f64_to_usize((*c).probe_timeout_min_ms * 1000.0));
        probe.min((*c).target.timeout_us)
    }

    /// Bookkeeping for a mutant that is not valid JavaScript: per-mutator and
    /// global counters, the verbose event, the capture and the mutant event.
    /// Without the in-process syntax check the verdict comes from the target
    /// (Execution::is_parse_error()).
    #[inline]
    pub unsafe fn count_invalid(
        this: *mut Self,
        mutator: *mut Mutator,
        detail: *const basic_string<i8>,
        ancestor_id: u32,
        parent: *const Program,
        source: *const basic_string<i8>,
        message: *const basic_string<i8>,
    ) {
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(mutator as *mut Component)).invalid.base, 0);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).invalid.base, 0);
        if matches!(get_log_level(), LogLevel::Verbose) {
            rt::object!(event = JsonObject::construct());
            JsonObject::add(
                JsonObject::add(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"invalid".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutator".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"detail".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(detail),
            );
            JsonObject::add_i32(
                JsonObject::add_u32(
                    JsonObject::add(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"error".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        <basic_string<i8>>::to_string_view(message),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parent".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    ancestor_id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"worker".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).id,
            );
            Fuzzer::log_event((*this).fuzzer, event);
        }
        rt::object!(why = JsonObject::construct());
        JsonObject::add(
            why,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"error".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(message),
        );
        Self::capture(
            this,
            Stage::Mutate,
            CaptureTrigger::Invalid,
            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
            parent,
            source,
            why,
        );
        Self::log_mutant(this, mutator, detail, ancestor_id, c"invalid".as_ptr(), std::ptr::null::<Execution>(), 0);
    }

    /// Feedback for the mutator strategy (core/selection.h). "interesting"
    /// is only known after the determinism check, so it is reported as false
    /// here; the strategy can read it later from the mutator's stats.
    #[inline]
    pub unsafe fn report_to_selector(this: *mut Self, mutator: *mut Mutator, execution: *const Execution) {
        let mut outcome = SelectionOutcome::new();
        outcome.time_us = (*execution).exec_time_us;
        match (*execution).outcome {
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
        let object = MutatorSet::selector(Fuzzer::mutators((*this).fuzzer));
        Selector::<Mutator>::on_outcome(object, mutator, &raw const outcome);
    }

    #[inline]
    pub unsafe fn account(stats: *mut ComponentStats, execution: *const Execution) {
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).executed.base, 0);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*stats).time_us.base, (*execution).exec_time_us);
        match (*execution).outcome {
            Outcome::Succeeded => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).succeeded.base, 0);
            }
            Outcome::Failed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).failed.base, 0);
            }
            Outcome::TimedOut => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).timed_out.base, 0);
            }
            Outcome::Crashed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).crashed.base, 0);
            }
        }
    }

    #[inline]
    pub unsafe fn account_fuzz_execution(this: *mut Self, execution: *const Execution) {
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).fuzz_executions.base, 0);
        match (*execution).outcome {
            Outcome::Succeeded => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).succeeded.base, 0);
            }
            Outcome::Failed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).failed.base, 0);
            }
            Outcome::TimedOut => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).timed_out.base, 0);
            }
            Outcome::Crashed => {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crashed.base, 0);
            }
        }
    }

    // --- import -----------------------------------------------------------

    #[inline]
    pub unsafe fn import_phase(this: *mut Self) {
        AtomicBaseTrue::<i32>::post_inc(&raw mut (*(*this).fuzzer).workers_importing.base, 0);
        rt::object!(options = ImportOptions::construct());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*options).root, &raw const (*Self::config(this)).import_root);
        while !Self::stopping(this) {
            let index = AtomicBaseTrue::<usize>::fetch_add(
                &raw mut (*(*this).fuzzer).next_import.base,
                1,
                MEMORY_ORDER_SEQ_CST,
            );
            if index >= VectorStringAllocator::size(&raw const (*(*this).fuzzer).import_files) {
                break;
            }
            Self::import_file(
                this,
                VectorStringAllocator::index(&raw mut (*(*this).fuzzer).import_files, index),
                options,
            );
        }
        AtomicBaseTrue::<i32>::post_dec(&raw mut (*(*this).fuzzer).workers_importing.base, 0);
    }

    #[inline]
    pub unsafe fn import_file(this: *mut Self, path: *const basic_string<i8>, options: *const ImportOptions) {
        Self::maybe_respawn_for_targets(this);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_total.base, 0);
        rt::object!(event = JsonObject::construct());
        JsonObject::add_i32(
            JsonObject::add(
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"event".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"import".as_ptr(),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"file".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(path),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"worker".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id,
        );
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(path, source, error) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"result".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"unreadable".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"error".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(error),
                ),
            );
            return;
        }
        rt::scoped!(ImportInfo, info = ImportInfo::new());
        rt::scoped!(
            UniquePtrTree,
            tree = import_source(<basic_string<i8>>::to_string_view(source), path, options, &raw mut info, error)
        );
        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"result".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"parse_error".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"error".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(error),
                ),
            );
            return;
        }
        if !VectorStringAllocator::empty(&raw const info.inlined) {
            JsonObject::add_array_string(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"inlined".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                &raw const info.inlined,
            );
        }
        if !VectorStringAllocator::empty(&raw const info.dropped) {
            JsonObject::add_array_string(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dropped_loads".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                &raw const info.dropped,
            );
        }
        rt::object!(lineage = Lineage::construct());
        <basic_string<i8>>::assign_str_2(&raw mut (*lineage).origin, c"import".as_ptr());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, path);
        (*lineage).worker = (*this).id;
        rt::scoped!(
            shared_ptr<Program>,
            program = {
                rt::temp!(t, Lineage);
                Program::from_tree(UniquePtrTree::new_move(&raw mut tree), {
                    Lineage::construct_copy(t.p(), lineage);
                    t.live()
                })
            }
        );
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        if !SyntaxChecker::accepts(
            (*this).checker.arrow(),
            <basic_string<i8>>::to_string_view(Program::source(program.arrow())),
            message,
        ) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"result".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"syntax_error".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"error".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(message),
                ),
            );
            return;
        }
        rt::object!(execution = Execution::construct());
        if !Self::execute(this, Program::source(program.arrow()), execution, 0) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"result".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"infrastructure_failure".as_ptr(),
                ),
            );
            return;
        }
        JsonObject::add_f64(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"exec_time_ms".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*execution).exec_time_us as f64 / 1000.0,
        );
        if Execution::crashed(execution) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"result".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"crashed".as_ptr(),
                ),
            );
            Self::process_crash(this, Program::source(program.arrow()), program.deref(), execution, lineage);
            return;
        }
        if !Execution::succeeded(execution) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            JsonObject::add_str(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"result".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                if Execution::timed_out(execution) { c"timed_out".as_ptr() } else { c"failed".as_ptr() },
            );
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stderr".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::first_lines(
                            t.p(),
                            if <basic_string<i8>>::empty(&raw const (*execution).stderr_output) {
                                &raw mut (*execution).stdout_output
                            } else {
                                &raw mut (*execution).stderr_output
                            },
                        );
                        t.live()
                    }),
                );
            }
            Fuzzer::log_event((*this).fuzzer, event);
            return;
        }
        rt::object!(
            VectorU32Allocator,
            claimed = SharedCoverage::claim_new_edges(
                &raw mut (*(*this).fuzzer).coverage,
                CoverageMap::bitmap(ScriptRunner::coverage((*this).runner.arrow()))
            )
        );
        Fuzzer::keep_focused((*this).fuzzer, claimed);
        if VectorU32Allocator::empty(claimed) && !(*Self::config(this)).import_all {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_redundant.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"result".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"redundant".as_ptr(),
                ),
            );
            return;
        }
        rt::scoped!(shared_ptr<Program, *const Program>, added = Self::commit(this, <shared_ptr<Program>>::new_copy(program), &mut rt::scoped(VectorU32Allocator::new_move(claimed)).0, execution, (*Self::config(this)).minimize_imports, /* mutator= */ std::ptr::null_mut::<Mutator>()));
        if eq_x_const::<Program>(added, std::ptr::null_mut::<rt::c_void>()) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_failed.base, 0);
            Fuzzer::log_event(
                (*this).fuzzer,
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"result".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"flaky".as_ptr(),
                ),
            );
            return;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).imports_added.base, 0);
        Fuzzer::log_event(
            (*this).fuzzer,
            JsonObject::add_usize(
                JsonObject::add_u32(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"result".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"added".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"id".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    (*added.arrow()).id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"edges".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                VectorU32Allocator::size(&raw const (*added.arrow()).edges),
            ),
        );
    }

    #[inline]
    pub unsafe fn first_lines(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
        let mut end: usize = 0;
        let mut lines: i32 = 0;
        while lines < 3 && end < <basic_string<i8>>::size(text) {
            let nl = <basic_string<i8>>::find_2(text, b'\n' as i8, end);
            end = if nl == usize::MAX { <basic_string<i8>>::size(text) } else { nl + 1 };
            lines += 1;
        }
        <basic_string<i8>>::substr(ret, text, 0, end.min(400));
        let _out = rt::guard(ret);
        while !<basic_string<i8>>::empty(ret)
            && (*<basic_string<i8>>::back(ret) as u8 == b'\n' || *<basic_string<i8>>::back(ret) == 13)
        {
            <basic_string<i8>>::pop_back(ret);
        }
        core::mem::forget(_out);
    }

    // --- fuzzing ----------------------------------------------------------

    #[inline]
    pub unsafe fn fuzz_one(this: *mut Self) {
        Self::maybe_respawn_for_targets(this);
        let corpus = Fuzzer::corpus((*this).fuzzer);
        let pick_time = Stopwatch::new();
        rt::scoped!(shared_ptr<Program, *const Program>, parent = Corpus::pick(corpus, &raw mut (*this).rng));
        let mut from_empty = false;
        if eq_x_const::<Program>(parent, std::ptr::null_mut::<rt::c_void>())
            || (Corpus::size(corpus) < (*Self::config(this)).initial_programs as usize
                && Random::coin(&raw mut (*this).rng))
        {
            shared_ptr::<Program, *const Program>::assign(&raw mut parent, (*(*this).fuzzer).empty_program);
            from_empty = true;
        }
        let st = Self::stage(this, Stage::Pick);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*st).invocations.base, 0);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*st).time_us.base, Stopwatch::elapsed_us(&raw const pick_time));
        if !from_empty {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*st).successes.base, 0);
        }
        if (*FuzzConfig::stage_const(Self::config(this), Stage::Pick)).events {
            rt::object!(event = JsonObject::construct());
            JsonObject::add_u32(
                JsonObject::add_i32(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"pick".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"worker".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"program".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                if from_empty { 0 } else { (*parent.arrow()).id },
            );
            Fuzzer::log_event((*this).fuzzer, event);
        }
        // The corpus program the chain of consecutive mutations started from
        // (the scheduler's feedback and the lineage refer to it), and the
        // number of mutations applied since.
        rt::scoped!(shared_ptr<Program, *const Program>, ancestor = shared_ptr::<Program, *const Program>::new_copy(parent));
        let mut chain: i32 = 0;
        let env = (*(*this).fuzzer).env;
        let mutators = Fuzzer::mutators((*this).fuzzer);
        let generators = Fuzzer::generators((*this).fuzzer);
        // Fresh values at the top of the parent give every mutation of the chain
        // something new to work with (Fuzzilli's buildPrefix()). The prefix is
        // not a mutation of its own: it is only executed as part of the first
        // child, and the minimizer drops whatever ends up unused. The empty
        // program gets a prefix too, unless `prefix_from_scratch` is false.
        if (!from_empty || (*Self::config(this)).prefix_from_scratch)
            && (*Self::config(this)).value_prefix
            && !(*(*this).fuzzer).prefix_mutator.is_null()
        {
            let prefix_time = Stopwatch::new();
            rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
            rt::scoped!(
                UniquePtrTree,
                prefixed = apply_mutation(
                    (*(*this).fuzzer).prefix_mutator,
                    parent.deref(),
                    &rt::scoped(shared_ptr::<Program, *const Program>::from_mutrtcvoid_2(std::ptr::null_mut::<
                        rt::c_void,
                    >()))
                    .0,
                    &raw mut (*this).rng,
                    env,
                    generators,
                    1,
                    detail,
                    std::ptr::null_mut::<VectorExploreProbe>()
                )
            );
            let st = Self::stage(this, Stage::Prefix);
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*st).invocations.base, 0);
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*st).time_us.base,
                Stopwatch::elapsed_us(&raw const prefix_time),
            );
            if !eq_unique_ptr::<Tree, default_delete<Tree>>(prefixed, std::ptr::null_mut::<rt::c_void>()) {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*st).successes.base, 0);
                {
                    rt::temp!(t, Lineage);
                    rt::temp!(t_2, shared_ptr<Program>);
                    *t_2.p() = Program::from_tree(UniquePtrTree::new_move(&raw mut prefixed), {
                        Lineage::construct_copy(t.p(), Program::lineage(parent.arrow()));
                        t.live()
                    });
                    shared_ptr::<Program, *const Program>::assign_shared_ptr_move::<Program>(
                        &raw mut parent,
                        t_2.live(),
                    );
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, JsonObject);
                    Self::capture(
                        this,
                        Stage::Prefix,
                        CaptureTrigger::Noop,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Prefix".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        parent.get(),
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            JsonObject::construct(t_2.p());
                            t_2.live()
                        },
                    );
                }
            }
            if (*FuzzConfig::stage_const(Self::config(this), Stage::Prefix)).events {
                rt::object!(event = JsonObject::construct());
                JsonObject::add_u32(
                    JsonObject::add_i32(
                        JsonObject::add_str(
                            event,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"event".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            c"prefix".as_ptr(),
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"worker".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*this).id,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"program".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*ancestor.arrow()).id,
                );
                JsonObject::add(
                    JsonObject::add_bool(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"applied".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        !eq_unique_ptr::<Tree, default_delete<Tree>>(prefixed, std::ptr::null_mut::<rt::c_void>()),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"detail".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(detail),
                );
                Fuzzer::log_event((*this).fuzzer, event);
            }
        }
        // A chain from the empty program uses only CodeGen for its first
        // `scratch_codegen_links` links that run without an error.
        let mut scratch_links: i32 = if from_empty { (*Self::config(this)).scratch_codegen_links } else { 0 };
        let mut round: i32 = 0;
        while round < (*Self::config(this)).consecutive_mutations && !Self::stopping(this) {
            'next: {
                let mut mutator: *mut Mutator = if scratch_links > 0 {
                    (*(*this).fuzzer).codegen_mutator
                } else {
                    MutatorSet::pick(mutators, &raw mut (*this).rng, Corpus::size(corpus) >= 2)
                };
                if mutator.is_null() {
                    return;
                }
                rt::scoped!(shared_ptr<Program, *const Program>, partner = shared_ptr::<Program, *const Program>::new_2());
                if Mutator::needs_partner(mutator) {
                    shared_ptr::<Program, *const Program>::assign_move(
                        &raw mut partner,
                        &mut rt::scoped(Corpus::pick_partner(corpus, parent.deref(), &raw mut (*this).rng)).0,
                    );
                    if eq_x_const::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                        break 'next;
                    }
                }
                let mutation_time = Stopwatch::new();
                let stage_time = Stopwatch::new(); // the whole mutate stage: mutate, check syntax, execute
                let mutate_stage = Self::stage(this, Stage::Mutate);
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*mutate_stage).invocations.base, 0);
                rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
                rt::scoped!(VectorExploreProbe, probes = VectorExploreProbe::new());
                // Sub-mutations per application: a fixed number if configured,
                // otherwise 1..max_simultaneous() like Fuzzilli's
                // BaseInstructionMutator (Int.random(in: 1...maxSimultaneousMutations)).
                let mut rounds = (*Self::config(this)).mutation_rounds;
                if rounds <= 0 {
                    rounds = 1i32.wrapping_add(Random::index(
                        &raw mut (*this).rng,
                        Mutator::max_simultaneous(mutator).max(1) as usize,
                    ) as i32);
                }
                begin_generator_usage();
                let spent_before = (*this).executions;
                rt::scoped!(
                    UniquePtrTree,
                    tree = apply_mutation(
                        mutator,
                        parent.deref(),
                        &raw const partner,
                        &raw mut (*this).rng,
                        env,
                        generators,
                        rounds,
                        detail,
                        &raw mut probes
                    )
                );
                // The generators this mutation used share the credit for its result.
                rt::object!(VectorGeneratorPtrAllocator, used_generators = generators_used());
                // Every target execution of this step (the mutant, instrumented
                // probe runs, determinism reruns, minimizer runs, crash triage)
                // counts as spent by the mutator and by the generators it used.
                let _credit_spent = rt::scoped({
                    rt::temp!(t, function_6);
                    function_6::construct::<FuzzOneClosure>(
                        t.p(),
                        FuzzOneClosure {
                            this_: this,
                            spent_before: &raw const spent_before,
                            mutator: &raw mut mutator,
                            used_generators: used_generators,
                        },
                    );
                    ScopeExit::new(t.live())
                });
                let a = Stopwatch::elapsed_us(&raw const mutation_time);
                AtomicBaseTrue::<usize>::add_assign(&raw mut (*Self::stats(this)).mutation_time_us.base, a);
                if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                    AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).noop.base, 0);
                    AtomicBaseTrue::<usize>::add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::elapsed_us(&raw const stage_time),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, JsonObject);
                        Self::capture(
                            this,
                            Stage::Mutate,
                            CaptureTrigger::Noop,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    rt::EMPTY.as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                JsonObject::construct(t_2.p());
                                t_2.live()
                            },
                        );
                    }
                    Self::log_mutant(
                        this,
                        mutator,
                        detail,
                        (*ancestor.arrow()).id,
                        c"noop".as_ptr(),
                        std::ptr::null::<Execution>(),
                        0,
                    );
                    break 'next;
                }
                if ((**(mutator as *const *const MutatorVtable)).runtime_assisted)(mutator) {
                    let mut crashed = false;
                    if !Self::complete_runtime_assisted(
                        this,
                        mutator,
                        tree.get(),
                        &raw const probes,
                        detail,
                        &raw mut crashed,
                    ) {
                        AtomicBaseTrue::<usize>::add_assign(
                            &raw mut (*mutate_stage).time_us.base,
                            Stopwatch::elapsed_us(&raw const stage_time),
                        );
                        if crashed {
                            return;
                        }
                        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).noop.base, 0);
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, JsonObject);
                            Self::capture(
                                this,
                                Stage::Mutate,
                                CaptureTrigger::Noop,
                                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                                parent.get(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        rt::EMPTY.as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    JsonObject::construct(t_2.p());
                                    t_2.live()
                                },
                            );
                        }
                        Self::log_mutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.arrow()).id,
                            c"noop".as_ptr(),
                            std::ptr::null::<Execution>(),
                            0,
                        );
                        break 'next;
                    }
                }
                rt::object!(
                    basic_string<i8>,
                    source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new())
                );
                rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
                if (*Self::config(this)).syntax_check
                    && !SyntaxChecker::accepts(
                        (*this).checker.arrow(),
                        <basic_string<i8>>::to_string_view(source),
                        message,
                    )
                {
                    Self::count_invalid(this, mutator, detail, (*ancestor.arrow()).id, parent.get(), source, message);
                    AtomicBaseTrue::<usize>::add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::elapsed_us(&raw const stage_time),
                    );
                    break 'next;
                }
                rt::object!(execution = Execution::construct());
                if !Self::execute(this, source, execution, 0) {
                    if AtomicBaseBool::load(&raw const (*(*this).fuzzer).failed.base, MEMORY_ORDER_SEQ_CST) {
                        return;
                    }
                    break 'next;
                }
                if !(*Self::config(this)).syntax_check && Execution::is_parse_error(execution) {
                    // The target did the parsing: same verdict, no in-process V8.
                    {
                        rt::temp!(t, basic_string<i8>);
                        Self::count_invalid(this, mutator, detail, (*ancestor.arrow()).id, parent.get(), source, {
                            Execution::exception_signature(t.p(), execution);
                            t.live()
                        });
                    }
                    AtomicBaseTrue::<usize>::add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::elapsed_us(&raw const stage_time),
                    );
                    break 'next;
                }
                Self::account(Component::stats(mutator as *mut Component), execution);
                for g in rt::values(
                    VectorGeneratorPtrAllocator::begin_const(used_generators).__i,
                    VectorGeneratorPtrAllocator::end_const(used_generators).__i,
                ) {
                    Self::account(Component::stats(g as *mut Component), execution);
                }
                Self::account_fuzz_execution(this, execution);
                Self::report_to_selector(this, mutator, execution);
                let a_2 = count_nodes(Tree::root(tree.arrow()) as *const Node);
                AtomicBaseTrue::<usize>::add_assign(&raw mut (*Self::stats(this)).fuzz_nodes.base, a_2);
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*mutate_stage).executions.base, 0);
                AtomicBaseTrue::<usize>::add_assign(
                    &raw mut (*mutate_stage).exec_time_us.base,
                    (*execution).exec_time_us,
                );
                AtomicBaseTrue::<usize>::add_assign(
                    &raw mut (*mutate_stage).time_us.base,
                    Stopwatch::elapsed_us(&raw const stage_time),
                );
                if matches!((*execution).outcome, Outcome::TimedOut) {
                    AtomicBaseTrue::<usize>::post_inc(&raw mut (*mutate_stage).timeouts.base, 0);
                    {
                        rt::temp!(t, JsonObject);
                        Self::capture(
                            this,
                            Stage::Mutate,
                            CaptureTrigger::Timeout,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::construct(t.p());
                                t.live()
                            },
                        );
                    }
                } else if matches!((*execution).outcome, Outcome::Failed) {
                    {
                        rt::temp!(t, JsonObject);
                        Self::capture(
                            this,
                            Stage::Mutate,
                            CaptureTrigger::Failed,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::construct(t.p());
                                t.live()
                            },
                        );
                    }
                } else if matches!((*execution).outcome, Outcome::Crashed) {
                    {
                        rt::temp!(t, JsonObject);
                        Self::capture(
                            this,
                            Stage::Mutate,
                            CaptureTrigger::Crash,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::construct(t.p());
                                t.live()
                            },
                        );
                    }
                }
                rt::object!(lineage = Lineage::construct());
                <basic_string<i8>>::assign_str_str_2(
                    &raw mut (*lineage).origin,
                    Component::name(mutator as *const Component),
                );
                <basic_string<i8>>::assign_str_str_2(&raw mut (*lineage).detail, detail);
                (*lineage).parent_hash = Program::hash(parent.arrow());
                (*lineage).parent_id = (*ancestor.arrow()).id;
                (*lineage).chain = chain.wrapping_add(1);
                (*lineage).partner_hash = if !eq_x_const::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                    Program::hash(partner.arrow())
                } else {
                    0
                };
                (*lineage).generation = (*Program::lineage(parent.arrow())).generation.wrapping_add(1);
                (*lineage).worker = (*this).id;
                match (*execution).outcome {
                    Outcome::Succeeded => {
                        rt::object!(
                            VectorU32Allocator,
                            claimed = SharedCoverage::claim_new_edges(
                                &raw mut (*(*this).fuzzer).coverage,
                                CoverageMap::bitmap(ScriptRunner::coverage((*this).runner.arrow()))
                            )
                        );
                        Fuzzer::keep_focused((*this).fuzzer, claimed);
                        rt::scoped!(
                            shared_ptr<Program>,
                            child = {
                                rt::temp!(t, Lineage);
                                rt::temp!(t_2, basic_string<i8>);
                                Program::from_tree_with_source(
                                    UniquePtrTree::new_move(&raw mut tree),
                                    {
                                        Lineage::construct_copy(t.p(), lineage);
                                        t.live()
                                    },
                                    {
                                        <basic_string<i8>>::construct_copy(t_2.p(), source);
                                        t_2.live()
                                    },
                                )
                            }
                        );
                        rt::scoped!(shared_ptr<Program, *const Program>, added = shared_ptr::<Program, *const Program>::new_2());
                        let new_edges = VectorU32Allocator::size(claimed);
                        if !VectorU32Allocator::empty(claimed) {
                            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).candidates.base, 0);
                            AtomicBaseTrue::<usize>::post_inc(&raw mut (*mutate_stage).successes.base, 0);
                            rt::object!(why = JsonObject::construct());
                            JsonObject::add_usize(
                                why,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"new_edges".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                                new_edges,
                            );
                            Self::capture(
                                this,
                                Stage::Mutate,
                                CaptureTrigger::Interesting,
                                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                                parent.get(),
                                source,
                                why,
                            );
                            shared_ptr::<Program, *const Program>::assign_move(
                                &raw mut added,
                                &mut rt::scoped(Self::commit(
                                    this,
                                    <shared_ptr<Program>>::new_copy(child),
                                    &mut rt::scoped(VectorU32Allocator::new_move(claimed)).0,
                                    execution,
                                    (*Self::config(this)).minimize,
                                    mutator,
                                ))
                                .0,
                            );
                            if !eq_x_const::<Program>(added, std::ptr::null_mut::<rt::c_void>()) {
                                // Each generator the mutant used gets the full credit.
                                let targets = Self::target_features(&raw const (*added.arrow()).edges);
                                for g in rt::values(
                                    VectorGeneratorPtrAllocator::begin_const(used_generators).__i,
                                    VectorGeneratorPtrAllocator::end_const(used_generators).__i,
                                ) {
                                    AtomicBaseTrue::<usize>::post_inc(
                                        &raw mut (*Component::stats(g as *mut Component)).interesting.base,
                                        0,
                                    );
                                    AtomicBaseTrue::<usize>::add_assign(
                                        &raw mut (*Component::stats(g as *mut Component)).new_edges.base,
                                        VectorU32Allocator::size(&raw const (*added.arrow()).edges),
                                    );
                                    AtomicBaseTrue::<usize>::add_assign(
                                        &raw mut (*Component::stats(g as *mut Component)).new_targets.base,
                                        targets,
                                    );
                                }
                            }
                        }
                        Self::log_mutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.arrow()).id,
                            outcome_name((*execution).outcome),
                            execution,
                            new_edges,
                        );
                        if (*ancestor.arrow()).id != 0 {
                            Corpus::on_result(
                                corpus,
                                ancestor.deref(),
                                !eq_x_const::<Program>(added, std::ptr::null_mut::<rt::c_void>()),
                            );
                        }
                        // The chain continues from the child as it ran, not from its
                        // minimized copy. Minimization can remove material that the next
                        // mutations can use (DESIGN.md 4.2). Fuzzilli's MutationEngine also
                        // minimizes on the side. The lineage of the next links has the id
                        // of the published program.
                        shared_ptr::<Program, *const Program>::assign_shared_ptr::<Program>(&raw mut parent, child);
                        if !eq_x_const::<Program>(added, std::ptr::null_mut::<rt::c_void>()) {
                            shared_ptr::<Program, *const Program>::assign(&raw mut ancestor, added);
                            chain = 0;
                        } else {
                            chain = chain.wrapping_add(1);
                        }
                        if scratch_links > 0 {
                            scratch_links -= 1;
                        }
                    }
                    Outcome::Crashed => {
                        Self::log_mutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.arrow()).id,
                            outcome_name((*execution).outcome),
                            execution,
                            0,
                        );
                        rt::scoped!(
                            shared_ptr<Program>,
                            child = {
                                rt::temp!(t, Lineage);
                                rt::temp!(t_2, basic_string<i8>);
                                Program::from_tree_with_source(
                                    UniquePtrTree::new_move(&raw mut tree),
                                    {
                                        Lineage::construct_copy(t.p(), lineage);
                                        t.live()
                                    },
                                    {
                                        <basic_string<i8>>::construct_copy(t_2.p(), source);
                                        t_2.live()
                                    },
                                )
                            }
                        );
                        Self::process_crash(this, source, child.deref(), execution, lineage);
                        return;
                    }
                    Outcome::Failed | Outcome::TimedOut => {
                        Self::log_mutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.arrow()).id,
                            outcome_name((*execution).outcome),
                            execution,
                            0,
                        );
                        if (*ancestor.arrow()).id != 0 {
                            Corpus::on_result(corpus, ancestor.deref(), false);
                        }
                    }
                }
            }
            round += 1;
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzOneClosure {
    pub this_: *mut Worker,
    pub spent_before: *const usize,
    pub mutator: *mut *mut Mutator,
    pub used_generators: *const VectorGeneratorPtrAllocator,
}

#[cfg(feature = "redline")]
impl FuzzOneClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let spent = (*(*this).this_).executions.wrapping_sub(*(*this).spent_before);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*Component::stats(*(*this).mutator as *mut Component)).spent.base,
            spent,
        );
        for g in rt::values(
            VectorGeneratorPtrAllocator::begin_const((*this).used_generators).__i,
            VectorGeneratorPtrAllocator::end_const((*this).used_generators).__i,
        ) {
            AtomicBaseTrue::<usize>::add_assign(&raw mut (*Component::stats(g as *mut Component)).spent.base, spent);
        }
    }
}

#[cfg(feature = "redline")]
impl Worker {
    // --- stages: statistics, events and captures ---------------------------

    #[inline]
    pub unsafe fn stage(this: *mut Self, s: Stage) -> *mut StageStats {
        StageTable::index(&raw mut (*(*this).fuzzer).stages, s)
    }

    /// One "mutant" event per executed (or dropped) mutation result when the
    /// mutate stage logs events.
    #[inline]
    pub unsafe fn log_mutant(
        this: *mut Self,
        mutator: *const Mutator,
        detail: *const basic_string<i8>,
        parent_id: u32,
        outcome: *const i8,
        execution: *const Execution,
        new_edges: usize,
    ) {
        if !(*FuzzConfig::stage_const(Self::config(this), Stage::Mutate)).events {
            return;
        }
        rt::object!(event = JsonObject::construct());
        JsonObject::add(
            JsonObject::add(
                JsonObject::add_i32(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"mutant".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"worker".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"origin".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"detail".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(detail),
        );
        JsonObject::add_str(
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parent".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                parent_id,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"outcome".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            outcome,
        );
        if !execution.is_null() {
            JsonObject::add_f64(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"exec_ms".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                (*execution).exec_time_us as f64 / 1000.0,
            );
        }
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"new_edges".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            new_edges,
        );
        Fuzzer::log_event((*this).fuzzer, event);
    }

    /// Saves `parent` (if any) and `child` (if not empty) under
    /// OUT/captures/<stage>/ when the stage's capture rule matches `trigger`
    /// for `mutator`, within the rule's cap. `details` go to the JSON sidecar.
    #[inline]
    pub unsafe fn capture(
        this: *mut Self,
        s: Stage,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, CharTraitsI8>,
        parent: *const Program,
        child: *const basic_string<i8>,
        details: *const JsonObject,
    ) {
        let rule = &raw const (*FuzzConfig::stage_const(Self::config(this), s)).capture;
        if !CaptureRule::enabled(rule) || !CaptureRule::matches(rule, trigger, mutator) {
            return;
        }
        Fuzzer::write_capture((*this).fuzzer, s, trigger, mutator, parent, child, details, (*this).id);
    }

    /// Second half of a runtime-assisted mutation (see mutators/explore.h):
    /// runs the instrumented tree with the runtime helper prepended and turns
    /// the target's answers into ordinary code in `tree`. Returns false if
    /// nothing came of it (the caller treats the mutation as a no-op).
    #[inline]
    pub unsafe fn complete_runtime_assisted(
        this: *mut Self,
        base: *mut Mutator,
        tree: *mut Tree,
        probes: *const VectorExploreProbe,
        detail: *mut basic_string<i8>,
        crashed: *mut bool,
    ) -> bool {
        *crashed = false;
        if VectorExploreProbe::empty(probes) {
            return false;
        }
        let mutator = base as *mut RuntimeAssistedMutator;
        let mut instrumented = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_3 = rt::room!(PrintOptions);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(
                t.p(),
                ((**(mutator as *const *const RuntimeAssistedMutatorVtable)).runtime)(mutator),
                rt::zeroed!(allocator<i8>),
            );
            add_move_move(&raw mut instrumented, t.live(), {
                print(t_2.p(), Tree::root(tree) as *const Node, {
                    t_3 = PrintOptions::new();
                    &raw const t_3
                });
                t_2.live()
            });
        }
        let _instrumented = rt::guard(&raw mut instrumented);
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        if (*Self::config(this)).syntax_check
            && !SyntaxChecker::accepts(
                (*this).checker.arrow(),
                <basic_string<i8>>::to_string_view(&raw const instrumented),
                message,
            )
        {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(mutator as *mut Component)).invalid.base, 0);
            return false;
        }
        rt::object!(execution = Execution::construct());
        if !Self::execute(this, &raw const instrumented, execution, 0) {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).explore_executions.base, 0);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stage(this, Stage::Mutate)).executions.base, 0);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*Self::stage(this, Stage::Mutate)).exec_time_us.base,
            (*execution).exec_time_us,
        );
        if Execution::crashed(execution) {
            // Crashes of the instrumented program count like any other crash; the
            // saved program includes the runtime so that it reproduces.
            *crashed = true;
            Self::account(Component::stats(mutator as *mut Component), execution);
            Self::account_fuzz_execution(this, execution);
            Self::report_to_selector(this, mutator as *mut Mutator, execution);
            rt::object!(lineage = Lineage::construct());
            <basic_string<i8>>::assign_str_str_2(
                &raw mut (*lineage).origin,
                Component::name(mutator as *const Component),
            );
            <basic_string<i8>>::assign_str_2(&raw mut (*lineage).detail, c"instrumented program".as_ptr());
            (*lineage).worker = (*this).id;
            rt::scoped!(
                shared_ptr<Program>,
                program = {
                    rt::temp!(t, Lineage);
                    Program::parse(
                        <basic_string<i8>>::to_string_view(&raw const instrumented),
                        {
                            Lineage::construct_copy(t.p(), lineage);
                            t.live()
                        },
                        message,
                    )
                }
            );
            if !eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
                Self::process_crash(this, &raw const instrumented, program.deref(), execution, lineage);
            }
            return false;
        }
        if Execution::timed_out(execution) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).explore_timeouts.base, 0);
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stage(this, Stage::Mutate)).timeouts.base, 0);
        }
        if <basic_string<i8>>::empty(&raw const (*execution).fuzzout) {
            return false;
        }
        let mutation_time = Stopwatch::new();
        rt::object!(builder = Builder::construct(tree, &raw mut (*this).rng));
        rt::object!(ctx = MutationContext::construct());
        (*ctx).env = (*(*this).fuzzer).env;
        (*ctx).generators = Fuzzer::generators((*this).fuzzer);
        let applied: i32 = ((**(mutator as *const *const RuntimeAssistedMutatorVtable)).apply)(
            mutator,
            builder,
            probes,
            &raw const (*execution).fuzzout,
            ctx,
            detail,
        );
        let a = Stopwatch::elapsed_us(&raw const mutation_time);
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*Self::stats(this)).mutation_time_us.base, a);
        if applied > 0 {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).explore_applied.base, 0);
        }
        applied > 0
    }

    /// Determinism check, minimization and publication of a program that
    /// reached `claimed` new edges. Returns the published program, or nullptr
    /// if the program was dropped (edges released or suppressed as flaky).
    #[inline]
    pub unsafe fn commit(
        this: *mut Self,
        mut program: shared_ptr<Program>,
        claimed: *mut VectorU32Allocator,
        first_execution: *const Execution,
        minimize: bool,
        mutator: *mut Mutator,
    ) -> shared_ptr<Program, *const Program> {
        let _program = rt::guard(&raw mut program);
        rt::object!(pin_ = FlagPin::construct(ScriptRunner::child((*this).runner.arrow())));
        let shared = &raw mut (*(*this).fuzzer).coverage;
        let claimed_was_empty = VectorU32Allocator::empty(claimed);
        rt::scoped!(VectorU32Allocator, edges = VectorU32Allocator::new_move(claimed));
        rt::scoped!(VectorU32Allocator, release = VectorU32Allocator::new());
        let drop_ = WorkerCommitClosure_2 { shared, this_: this, release: &raw mut release };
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
        let mut exec_time_us = (*first_execution).exec_time_us;
        let mut edges_hit = CoverageMap::count_current_edges(ScriptRunner::coverage((*this).runner.arrow()));
        let check_time = Stopwatch::new();
        let check_stage = Self::stage(this, Stage::Check);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*check_stage).invocations.base, 0);
        // (A program imported with --import-all may have no new edges at all;
        // it is still re-run so that only reliable programs are published.)
        while deterministic && (!VectorU32Allocator::empty(&raw const edges) || claimed_was_empty) {
            if stable >= (*Self::config(this)).min_stable_reruns && reruns >= (*Self::config(this)).min_reruns {
                converged = true;
                break;
            }
            if reruns >= (*Self::config(this)).max_reruns {
                break;
            }
            rt::object!(execution = Execution::construct());
            if !Self::execute(this, Program::source(program.arrow()), execution, 0) {
                deterministic = false;
                break;
            }
            reruns += 1;
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).rerun_executions.base, 0);
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*check_stage).executions.base, 0);
            AtomicBaseTrue::<usize>::add_assign(&raw mut (*check_stage).exec_time_us.base, (*execution).exec_time_us);
            if matches!((*execution).outcome, Outcome::TimedOut) {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*check_stage).timeouts.base, 0);
                rerun_timeout = true;
            }
            if Execution::crashed(execution) {
                Self::harvest_crash(
                    this,
                    Program::source(program.arrow()),
                    execution,
                    Program::lineage(program.arrow()),
                    c"determinism rerun".as_ptr(),
                );
            }
            if !Execution::succeeded(execution) {
                deterministic = false;
                break;
            }
            exec_time_us = exec_time_us.min((*execution).exec_time_us);
            rt::object!(
                VectorU32Allocator,
                missing = CoverageMap::missing_edges(ScriptRunner::coverage((*this).runner.arrow()), &raw const edges)
            );
            if VectorU32Allocator::empty(missing) {
                stable = stable.wrapping_add(1);
                continue;
            }
            stable = 0;
            dropped = dropped.wrapping_add(VectorU32Allocator::size(missing));
            WorkerCommitClosure_2::call(&raw const drop_, missing);
            rt::scoped!(VectorU32Allocator, kept = VectorU32Allocator::new());
            set_difference(
                VectorU32Allocator::begin(&raw mut edges),
                VectorU32Allocator::end(&raw mut edges),
                VectorU32Allocator::begin(missing),
                VectorU32Allocator::end(missing),
                back_inserter::<VectorU32Allocator>(&raw mut kept),
            );
            VectorU32Allocator::swap(&raw mut edges, &raw mut kept);
        }
        // A program without new edges is only published for --import-all; it
        // still had to run reliably.
        let keep_without_edges =
            VectorU32Allocator::empty(&raw const edges) && claimed_was_empty && (*Self::config(this)).import_all;
        let survived =
            deterministic && converged && (!VectorU32Allocator::empty(&raw const edges) || keep_without_edges);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*check_stage).time_us.base,
            Stopwatch::elapsed_us(&raw const check_time),
        );
        if survived {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*check_stage).successes.base, 0);
        }
        if (*FuzzConfig::stage_const(Self::config(this), Stage::Check)).events {
            rt::object!(event = JsonObject::construct());
            JsonObject::add(
                JsonObject::add_i32(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"check".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"worker".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"origin".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.arrow())).origin),
            );
            JsonObject::add_usize(
                JsonObject::add_i32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reruns".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dropped_edges".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            JsonObject::add_bool(
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"kept_edges".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    VectorU32Allocator::size(&raw const edges),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"survived".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                survived,
            );
            JsonObject::add_bool(
                JsonObject::add_bool(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"deterministic_outcome".as_ptr(),
                        __size: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"converged".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                converged,
            );
            Fuzzer::log_event((*this).fuzzer, event);
        }
        if !survived || rerun_timeout {
            rt::object!(why = JsonObject::construct());
            JsonObject::add_usize(
                JsonObject::add_i32(
                    why,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reruns".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dropped_edges".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            JsonObject::add_bool(
                JsonObject::add_bool(
                    why,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"deterministic_outcome".as_ptr(),
                        __size: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"converged".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                converged,
            );
            Self::capture(
                this,
                Stage::Check,
                if rerun_timeout { CaptureTrigger::Timeout } else { CaptureTrigger::Flaky },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.arrow())).origin),
                std::ptr::null::<Program>(),
                Program::source(program.arrow()),
                why,
            );
        }
        if !survived {
            WorkerCommitClosure_2::call(&raw const drop_, &raw const edges);
            SharedCoverage::release(shared, &raw const release);
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).flaky.base, 0);
            rt::object!(event = JsonObject::construct());
            JsonObject::add(
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"event".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"flaky".as_ptr(),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"origin".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.arrow())).origin),
            );
            JsonObject::add_i32(
                JsonObject::add_bool(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"deterministic_outcome".as_ptr(),
                        __size: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"worker".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).id,
            );
            JsonObject::add_usize(
                JsonObject::add_i32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reruns".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dropped_edges".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            Fuzzer::log_event((*this).fuzzer, event);
            return shared_ptr::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>());
        }
        SharedCoverage::release(shared, &raw const release);
        // 2. Minimization against the surviving edges.
        let mut minimization = MinimizationResult::new();
        let mut minimized = false;
        if minimize && !VectorU32Allocator::empty(&raw const edges) && !Self::stopping(this) {
            let minimize_time = Stopwatch::new();
            let minimize_stage = Self::stage(this, Stage::Minimize);
            let nodes_before = Program::node_count(program.arrow());
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*minimize_stage).invocations.base, 0);
            rt::scoped!(UniquePtrTree, work = Program::copy_tree(program.arrow()));
            // A reduction can turn a terminating loop into an infinite one; such
            // probes must not pay the full target timeout (plus a child respawn).
            let probe_timeout_us = Self::probe_timeout(this, exec_time_us);
            // The property that the minimizer keeps (see minimization_property).
            let mut fragile_only = false;
            let mut property = rt::room!(VectorU32Allocator);
            Self::minimization_property(&raw mut property, this, &raw const edges, &raw mut fragile_only);
            let _property = rt::guard(&raw mut property);
            rt::object!(
                function_3<*const basic_string<i8>>,
                oracle =
                    <function_3<*const basic_string<i8>>>::construct_2::<WorkerCommitClosure>(WorkerCommitClosure {
                        this_: this,
                        probe_timeout_us: &raw const probe_timeout_us,
                        minimize_stage,
                        program: &raw mut program,
                        property: &raw const property
                    })
            );
            let mut budget = MinimizerOptions::for_program(&raw const (*Self::config(this)).minimizer, exec_time_us);
            if fragile_only {
                budget.max_tests = budget.max_tests.min(Self::FRAGILE_MINIMIZER_TESTS);
            }
            minimization =
                Fuzzer::minimize((*this).fuzzer, work.get(), oracle, Self::probe_checker(this), &raw const budget);
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Self::stats(this)).minimizer_tests.base,
                minimization.tests as usize,
            );
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Self::stats(this)).minimizer_time_us.base,
                minimization.time_us,
            );
            if minimization.accepted > 0 {
                // Guard against a flaky oracle: the result must still qualify. The
                // verification itself is retried a few times because target-inherent
                // non-determinism (concurrent GC and compilation) occasionally hides
                // an edge that is reached deterministically otherwise.
                rt::scoped!(
                    shared_ptr<Program>,
                    candidate = {
                        rt::temp!(t, Lineage);
                        Program::from_tree(UniquePtrTree::new_move(&raw mut work), {
                            Lineage::construct_copy(t.p(), Program::lineage(program.arrow()));
                            t.live()
                        })
                    }
                );
                let mut attempt: i32 = 0;
                'outer: while attempt < (*Self::config(this)).verify_attempts && !Self::stopping(this) {
                    'next: {
                        rt::object!(execution = Execution::construct());
                        if !Self::execute(this, Program::source(candidate.arrow()), execution, 0) {
                            break 'outer;
                        }
                        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).rerun_executions.base, 0);
                        if !Execution::succeeded(execution) {
                            break 'outer;
                        }
                        if !CoverageMap::all_edges_set(
                            ScriptRunner::coverage((*this).runner.arrow()),
                            &raw const property,
                        ) {
                            break 'next;
                        }
                        AtomicBaseTrue::<usize>::add_assign(
                            &raw mut (*Self::stats(this)).minimizer_nodes_removed.base,
                            Program::node_count(program.arrow()).wrapping_sub(Program::node_count(candidate.arrow())),
                        );
                        <shared_ptr<Program>>::assign(&raw mut program, candidate); // a copy: `candidate` is reported below if rejected
                        exec_time_us = (*execution).exec_time_us;
                        edges_hit = CoverageMap::count_current_edges(ScriptRunner::coverage((*this).runner.arrow()));
                        minimized = true;
                        break 'outer;
                    }
                    attempt += 1;
                }
                if !minimized {
                    AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).minimizer_rejected.base, 0);
                    rt::object!(why = JsonObject::construct());
                    JsonObject::add_i32(
                        why,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"tests".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        minimization.tests,
                    );
                    Self::capture(
                        this,
                        Stage::Minimize,
                        CaptureTrigger::Rejected,
                        <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.arrow())).origin),
                        program.get(),
                        Program::source(candidate.arrow()),
                        why,
                    );
                }
            }
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*minimize_stage).time_us.base,
                Stopwatch::elapsed_us(&raw const minimize_time),
            );
            if minimized {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*minimize_stage).successes.base, 0);
            }
            if (*FuzzConfig::stage_const(Self::config(this), Stage::Minimize)).events {
                rt::object!(event = JsonObject::construct());
                JsonObject::add(
                    JsonObject::add_i32(
                        JsonObject::add_str(
                            event,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"event".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            c"minimize".as_ptr(),
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"worker".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*this).id,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"origin".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.arrow())).origin),
                );
                JsonObject::add_i32(
                    JsonObject::add_i32(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"tests".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        minimization.tests,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"accepted".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    minimization.accepted,
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"nodes_before".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    nodes_before,
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"nodes_after".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    Program::node_count(program.arrow()),
                );
                JsonObject::add_f64(
                    JsonObject::add_bool(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"minimized".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        minimized,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"time_ms".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    minimization.time_us as f64 / 1000.0,
                );
                Fuzzer::log_event((*this).fuzzer, event);
            }
        }
        // 3. Publish.
        let publish_time = Stopwatch::new();
        let publish_stage = Self::stage(this, Stage::Publish);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*publish_stage).invocations.base, 0);
        VectorU32Allocator::assign_x(&raw mut (*program.arrow()).edges, &raw const edges);
        (*program.arrow()).edges_hit = edges_hit;
        (*program.arrow()).exec_time_us = exec_time_us;
        if Corpus::wants_hit_edges(Fuzzer::corpus((*this).fuzzer)) && !Self::stopping(this) {
            // Every edge the final program reaches in two runs (Fuzzilli's
            // RarityCorpus does the same two executions).
            rt::scoped!(VectorU32Allocator, hit = VectorU32Allocator::new());
            for run in 0..2i32 {
                rt::object!(execution = Execution::construct());
                if !Self::execute(this, Program::source(program.arrow()), execution, 0)
                    || !Execution::succeeded(execution)
                {
                    VectorU32Allocator::clear(&raw mut hit);
                    break;
                }
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).rerun_executions.base, 0);
                rt::object!(
                    VectorU32Allocator,
                    current = CoverageMap::current_edges(ScriptRunner::coverage((*this).runner.arrow()))
                );
                sort_ptr___wrap_iter::<u32>(VectorU32Allocator::begin(current), VectorU32Allocator::end(current));
                if run == 0 {
                    VectorU32Allocator::swap(&raw mut hit, current);
                    continue;
                }
                rt::scoped!(VectorU32Allocator, both = VectorU32Allocator::new());
                set_intersection::<__wrap_iter<*mut u32>, u32>(
                    VectorU32Allocator::begin(&raw mut hit),
                    VectorU32Allocator::end(&raw mut hit),
                    VectorU32Allocator::begin(current),
                    VectorU32Allocator::end(current),
                    back_inserter::<VectorU32Allocator>(&raw mut both),
                );
                VectorU32Allocator::swap(&raw mut hit, &raw mut both);
            }
            VectorU32Allocator::assign_move(&raw mut (*program.arrow()).hit_edges, &raw mut hit);
        }
        let mut added = Corpus::add(Fuzzer::corpus((*this).fuzzer), <shared_ptr<Program>>::new_copy(program));
        let _added = rt::guard(&raw mut added);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).corpus_added.base, 0);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*Self::stats(this)).corpus_nodes.base,
            Program::node_count(program.arrow()),
        );
        if !mutator.is_null() {
            AtomicBaseTrue::<usize>::post_inc(
                &raw mut (*Component::stats(mutator as *mut Component)).interesting.base,
                0,
            );
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Component::stats(mutator as *mut Component)).new_edges.base,
                VectorU32Allocator::size(&raw const (*added.arrow()).edges),
            );
            let a = Self::target_features(&raw const (*added.arrow()).edges);
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Component::stats(mutator as *mut Component)).new_targets.base,
                a,
            );
        }
        if (*Self::config(this)).save_corpus {
            Fuzzer::save_corpus_program((*this).fuzzer, added.deref());
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*publish_stage).successes.base, 0);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*publish_stage).time_us.base,
            Stopwatch::elapsed_us(&raw const publish_time),
        );
        rt::object!(event = JsonObject::construct());
        JsonObject::add_u32(
            JsonObject::add_str(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"event".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                c"corpus_add".as_ptr(),
            ),
            basic_string_view::<i8, CharTraitsI8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            (*added.arrow()).id,
        );
        JsonObject::add_u32(
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"edges".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                VectorU32Allocator::size(&raw const edges),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"edges_hit".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            edges_hit,
        );
        JsonObject::add(
            JsonObject::add(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"origin".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(added.arrow())).origin),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"detail".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(added.arrow())).detail),
        );
        JsonObject::add_i32(
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parent".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*Program::lineage(added.arrow())).parent_id,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"chain".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*Program::lineage(added.arrow())).chain,
        );
        JsonObject::add_i32(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"generation".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*Program::lineage(added.arrow())).generation,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"nodes".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            Program::node_count(added.arrow()),
        );
        JsonObject::add_usize(
            JsonObject::add_i32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reruns".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                reruns,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dropped_edges".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            dropped,
        );
        JsonObject::add_f64(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"exec_time_ms".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            exec_time_us as f64 / 1000.0,
        );
        JsonObject::add_i32(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"worker".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id,
        );
        if (*Self::config(this)).randomize_d8_flags {
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8_random_args".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::random_args_text(t.p(), this);
                        t.live()
                    }),
                );
            }
        }
        if minimize {
            JsonObject::add_i32(
                JsonObject::add_bool(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"minimized".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    minimized,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_tests".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                minimization.tests,
            );
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_nodes_before".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                minimization.nodes_before,
            );
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_nodes_after".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                minimization.nodes_after,
            );
            JsonObject::add_f64(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_time_ms".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                minimization.time_us as f64 / 1000.0,
            );
        }
        JsonObject::add_f64(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"coverage".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::coverage_fraction(shared),
        );
        Fuzzer::log_event((*this).fuzzer, event);
        core::mem::forget(_added);
        added
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCommitClosure_2 {
    pub shared: *mut SharedCoverage,
    pub this_: *mut Worker,
    pub release: *mut VectorU32Allocator,
}

#[cfg(feature = "redline")]
impl WorkerCommitClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, dropped: *const VectorU32Allocator) {
        for edge in rt::values(VectorU32Allocator::begin_const(dropped).__i, VectorU32Allocator::end_const(dropped).__i)
        {
            if !SharedCoverage::record_flaky((*this).shared, edge, (*Worker::config((*this).this_)).flaky_threshold) {
                VectorU32Allocator::push_back((*this).release, edge);
            }
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCommitClosure {
    pub this_: *mut Worker,
    pub probe_timeout_us: *const usize,
    pub minimize_stage: *mut StageStats,
    pub program: *mut shared_ptr<Program>,
    pub property: *const VectorU32Allocator,
}

#[cfg(feature = "redline")]
impl WorkerCommitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        if Worker::stopping((*this).this_) {
            return false;
        }
        rt::object!(execution = Execution::construct());
        if !Worker::execute((*this).this_, candidate, execution, *(*this).probe_timeout_us) {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*(*this).minimize_stage).executions.base, 0);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*(*this).minimize_stage).exec_time_us.base,
            (*execution).exec_time_us,
        );
        if matches!((*execution).outcome, Outcome::TimedOut) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*(*this).minimize_stage).timeouts.base, 0);
            {
                rt::temp!(t, JsonObject);
                Worker::capture(
                    (*this).this_,
                    Stage::Minimize,
                    CaptureTrigger::Timeout,
                    <basic_string<i8>>::to_string_view(
                        &raw const (*Program::lineage((*(*this).program).arrow())).origin,
                    ),
                    (*(*this).program).get(),
                    candidate,
                    {
                        JsonObject::construct(t.p());
                        t.live()
                    },
                );
            }
        }
        if Execution::crashed(execution) {
            Worker::harvest_crash(
                (*this).this_,
                candidate,
                execution,
                Program::lineage((*(*this).program).arrow()),
                c"minimizer probe".as_ptr(),
            );
            return false;
        }
        Execution::succeeded(execution)
            && CoverageMap::all_edges_set(ScriptRunner::coverage((*(*this).this_).runner.arrow()), (*this).property)
    }
}

#[cfg(feature = "redline")]
impl Worker {
    // --- crashes ----------------------------------------------------------

    /// Replays the last `count` programs of `history` in a fresh target, then
    /// `source`. Returns true if `source` then crashes (its execution is left
    /// in *execution). A history program that itself crashes or hangs resets
    /// the state being rebuilt, so the replay cannot answer the question then.
    #[inline]
    pub unsafe fn replay_crash(
        this: *mut Self,
        history: *const VectorStringAllocator,
        count: usize,
        source: *const basic_string<i8>,
        execution: *mut Execution,
    ) -> bool {
        ReprlChild::kill(ScriptRunner::child((*this).runner.arrow()));
        let mut i = VectorStringAllocator::size(history).wrapping_sub(count);
        while i < VectorStringAllocator::size(history) {
            {
                rt::object!(e = Execution::construct());
                if Self::stopping(this) || !Self::execute(this, VectorStringAllocator::index_const(history, i), e, 0) {
                    return false;
                }
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crash_replay_executions.base, 0);
                if Execution::crashed(e) || Execution::timed_out(e) {
                    return false;
                }
            }
            i += 1;
        }
        if Self::stopping(this) || !Self::execute(this, source, execution, 0) {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crash_replay_executions.base, 0);
        Execution::crashed(execution)
    }

    /// The path of the files of a saved crash, without the extension.
    #[inline]
    pub unsafe fn crash_base(ret: *mut basic_string<i8>, this: *const Self, signal: i32, hash: usize) {
        string_printf(
            ret,
            c"%s/crashes/crash_sig%d_%016llx".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(&raw const (*Self::config(this)).out_dir), signal, hash as u64),
        );
    }

    /// The target of this worker as it runs now, with its random flags.
    #[inline]
    pub unsafe fn current_target(ret: *mut TargetOptions, this: *const Self) {
        TargetOptions::construct_copy(ret, &raw const (*Self::config(this)).target);
        let _target = rt::guard(ret);
        {
            rt::temp!(t, VectorStringAllocator);
            ReprlChild::current_args(t.p(), ScriptRunner::child((*this).runner.arrow()));
            VectorStringAllocator::assign_move_move(&raw mut (*ret).args, t.live());
        }
        <function<*mut VectorStringAllocator>>::assign_mutrtcvoid(
            &raw mut (*ret).random_args,
            std::ptr::null_mut::<rt::c_void>(),
        );
        core::mem::forget(_target);
    }

    /// The random flags of the current target, separated by spaces.
    #[inline]
    pub unsafe fn random_args_text(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _text = rt::guard(ret);
        let range = ReprlChild::random_args(ScriptRunner::child((*this).runner.arrow()));
        for arg in rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), if <basic_string<i8>>::empty(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() }, arg);
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_text);
    }
}

#[cfg(feature = "redline")]
impl CrashInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CrashSignature::construct(&raw mut (*this).signature);
        (*this).child_age = 0;
        (*this).reruns = 0;
        (*this).reproduced = 0;
        (*this).same_signature = 0;
        (*this).replayed = false;
        (*this).state_dependent = false;
        (*this).history_needed = 0;
        (*this).history_available = 0;
        (*this).replay_executions = 0;
        (*this).minimized = false;
        (*this).minimization = MinimizationResult::new();
        (*this).amplify_ran = false;
        AmplifyResult::construct(&raw mut (*this).amplify);
        <basic_string<i8>>::construct(&raw mut (*this).bundle_path);
        <basic_string<i8>>::construct(&raw mut (*this).bundle_note);
        (*this).bundle_runs = 0;
        (*this).bundle_hits = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).bundle_note);
        <basic_string<i8>>::destroy(&raw mut (*this).bundle_path);
        AmplifyResult::destroy(&raw mut (*this).amplify);
        CrashSignature::destroy(&raw mut (*this).signature);
    }
}

#[cfg(feature = "redline")]
impl Worker {
    /// The amplify lines of the crash report (read by the uploader).
    /// `amplified_program` names the file of the changed program, if any.
    #[inline]
    pub unsafe fn amplify_report_lines(
        ret: *mut basic_string<i8>,
        info: *const CrashInfo,
        amplified_program: *const basic_string<i8>,
    ) {
        if !(*info).amplify_ran {
            <basic_string<i8>>::construct_with_s(ret, c"amplified: skipped\n".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            string_printf(ret, c"amplified: %s\namplified_args: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\namplify_note: %s\n%s".as_ptr(), rt::va!(if (*info).amplify.amplified { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*info).amplify.amplified { <basic_string<i8>>::c_str(&raw const (*info).amplify.args) } else { rt::EMPTY.as_ptr() }, (*info).amplify.hits, (*info).amplify.processes, (*info).amplify.total_processes, (*info).amplify.time_sec, <basic_string<i8>>::c_str(&raw const (*info).amplify.note), if <basic_string<i8>>::empty(amplified_program) { rt::EMPTY.as_ptr() } else {
                add_move_str(t_2.p(), {
                    add_str(t.p(), c"amplified_program: ".as_ptr(), amplified_program);
                    t.live()
                }, c"\n".as_ptr());
                <basic_string<i8>>::c_str(t_2.live())
            }));
        }
    }

    /// The bundle lines of the crash report (read by the uploader).
    /// `bundle_rate` gives the plain d8 runs of NAME.bundle.js that crashed
    /// with the same signature.
    #[inline]
    pub unsafe fn bundle_report_lines(ret: *mut basic_string<i8>, info: *const CrashInfo) {
        if !(*info).state_dependent {
            <basic_string<i8>>::construct_with_s(ret, c"bundle: skipped\n".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if <basic_string<i8>>::empty(&raw const (*info).bundle_path) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"bundle: no\nbundle_note: ".as_ptr(), &raw const (*info).bundle_note);
                add_move_str(ret, t.live(), c"\n".as_ptr());
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                ret,
                c"bundle: %s\nbundle_rate: %d/%d\nbundle_note: %s\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str({
                        base_name(t.p(), &raw const (*info).bundle_path);
                        t.live()
                    }),
                    (*info).bundle_hits,
                    (*info).bundle_runs,
                    <basic_string<i8>>::c_str(&raw const (*info).bundle_note)
                ),
            );
        }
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
        this: *mut Self,
        history: *const VectorStringAllocator,
        source: *const basic_string<i8>,
        base: *const basic_string<i8>,
        info: *mut CrashInfo,
    ) {
        rt::scoped!(VectorStringAllocator, scripts = VectorStringAllocator::new());
        VectorStringAllocator::reserve(&raw mut scripts, VectorStringAllocator::size(history).wrapping_add(1));
        for program in
            rt::each(VectorStringAllocator::begin_const(history).__i, VectorStringAllocator::end_const(history).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                Self::script_for(t.p(), this, program);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut scripts, t.live());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::script_for(t.p(), this, source);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut scripts, t.live());
        }
        rt::object!(TargetOptions, target = Self::current_target(this));
        let mut path = rt::room!(basic_string<i8>);
        add_str_string(&raw mut path, base, c".bundle.js".as_ptr());
        let _path = rt::guard(&raw mut path);
        rt::object!(
            basic_string<i8>,
            signature = <basic_string<i8>>::construct_copy(&raw const (*info).signature.text)
        );
        replace(
            <basic_string<i8>>::begin(signature),
            <basic_string<i8>>::end(signature),
            &(b'\n' as i8),
            &(b' ' as i8),
        );
        rt::local!(header, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            string_printf(header, c"// redline state-dependent crash: %zu program(s), then the crash program\n// signature: %s\n// run: %s --bundle-reprl %s\n".as_ptr(), rt::va!(VectorStringAllocator::size(history), <basic_string<i8>>::c_str(signature), <basic_string<i8>>::c_str({
                TargetOptions::command_line(t.p(), target);
                t.live()
            }), <basic_string<i8>>::c_str({
                base_name(t_2.p(), &raw const path);
                t_2.live()
            })));
        }
        let _header = rt::guard(header);
        rt::object!(basic_string<i8>, bundle = <basic_string<i8>>::construct());
        if !make_reprl_bundle(header, &raw const scripts, bundle) {
            <basic_string<i8>>::assign_str_2(
                &raw mut (*info).bundle_note,
                c"a program contains the bundle marker".as_ptr(),
            );
            return;
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !write_string_to_file(&raw const path, <basic_string<i8>>::to_string_view(bundle), error) {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*info).bundle_note, error);
            return;
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*info).bundle_path, &raw const path);
        rt::object!(args = VectorStringAllocator::construct_copy_string(&raw const (*target).args));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"--bundle-reprl".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::push_back_move_string_basic_string(args, t.live());
        }
        VectorStringAllocator::push_back_string_basic_string_2(args, &raw const path);
        rt::object!(VectorStringPairAllocatorString, env = TargetOptions::plain_environment(target));
        let timeout_us = (*Self::config(this))
            .target
            .timeout_us
            .wrapping_mul(VectorStringAllocator::size(&raw const scripts))
            .wrapping_add(Self::BUNDLE_STARTUP_US);
        let budget_us: usize = rt::f64_to_usize((*Self::config(this)).crash_history_budget_sec * 1e6);
        let clock = Stopwatch::new();
        while (*info).bundle_runs < (*Self::config(this)).crash_bundle_runs && !Self::stopping(this) {
            if Stopwatch::elapsed_us(&raw const clock) > budget_us {
                <basic_string<i8>>::assign_str_2(&raw mut (*info).bundle_note, c"time budget used up".as_ptr());
                break;
            }
            rt::object!(
                ProcessResult,
                run = run_process(&raw const (*target).executable, args, env, timeout_us, 256 * 1024)
            );
            if !(*run).started {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"cannot start d8: ".as_ptr(), &raw const (*run).error);
                    <basic_string<i8>>::assign_move(&raw mut (*info).bundle_note, t.live());
                }
                break;
            }
            (*info).bundle_runs = (*info).bundle_runs.wrapping_add(1);
            if {
                rt::temp!(t, CrashSignature);
                !(*run).timed_out
                    && CrashSignature::eq(
                        {
                            CrashSignature::from_output(
                                t.p(),
                                (*run).signal,
                                (*run).exit_code,
                                &raw const (*run).stderr_text,
                            );
                            t.live()
                        },
                        &raw const (*info).signature,
                    )
            } {
                (*info).bundle_hits = (*info).bundle_hits.wrapping_add(1);
            }
        }
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*Self::stats(this)).bundle_processes.base,
            (*info).bundle_runs as usize,
        );
        if (*info).bundle_hits > 0 {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crashes_bundled.base, 0);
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
        ret: *mut VectorU32Allocator,
        this: *const Self,
        edges: *const VectorU32Allocator,
        fragile_only: *mut bool,
    ) {
        *fragile_only = false;
        let weights = (*(*this).fuzzer).feature_weights.get() as *const FeatureWeights;
        let coverage = ScriptRunner::coverage((*this).runner.arrow()) as *const CoverageMap;
        if !(*Self::config(this)).minimize_code_edges {
            VectorU32Allocator::construct_copy(ret, edges);
            return;
        }
        rt::scoped!(VectorU32Allocator, robust = VectorU32Allocator::new());
        for feature in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i)
        {
            let kind = CoverageMap::kind_of(coverage, feature);
            if matches!(kind, FeatureKind::Code | FeatureKind::Builtins)
                || (!weights.is_null() && FeatureWeights::is_target(weights, feature))
            {
                VectorU32Allocator::push_back(&raw mut robust, feature);
            }
        }
        if VectorU32Allocator::empty(&raw const robust) {
            *fragile_only = true;
            VectorU32Allocator::construct_copy(ret, edges);
            return;
        }
        *ret = VectorU32Allocator::new_move(&raw mut robust);
    }

    /// With --harvest-crashes, a crash of a minimizer probe or of a
    /// determinism rerun counts like a crash of the mutate stage. These stages
    /// run most of the executions, and their programs are close relatives of
    /// the programs that reached new coverage.
    #[inline]
    pub unsafe fn harvest_crash(
        this: *mut Self,
        source: *const basic_string<i8>,
        execution: *const Execution,
        parent: *const Lineage,
        detail: *const i8,
    ) {
        if !(*Self::config(this)).harvest_crashes {
            return;
        }
        rt::object!(lineage = Lineage::construct_copy(parent));
        <basic_string<i8>>::assign_str_2(&raw mut (*lineage).detail, detail);
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        rt::scoped!(
            shared_ptr<Program>,
            program = {
                rt::temp!(t, Lineage);
                Program::parse(
                    <basic_string<i8>>::to_string_view(source),
                    {
                        Lineage::construct_copy(t.p(), lineage);
                        t.live()
                    },
                    error,
                )
            }
        );
        if eq_x::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
            return;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).harvested_crashes.base, 0);
        Self::process_crash(this, source, program.deref(), execution, lineage);
    }

    #[inline]
    pub unsafe fn process_crash(
        this: *mut Self,
        source: *const basic_string<i8>,
        program: *const Program,
        execution: *const Execution,
        lineage: *const Lineage,
    ) {
        rt::object!(pin_ = FlagPin::construct(ScriptRunner::child((*this).runner.arrow())));
        let shared = &raw mut (*(*this).fuzzer).coverage;
        let unique = SharedCoverage::claim_new_crash_edges(
            shared,
            CoverageMap::bitmap(ScriptRunner::coverage((*this).runner.arrow())),
        );
        let hash = Program::hash_source(<basic_string<i8>>::to_string_view(source));
        // The crash's edges, for a seed strategy that wants them (taken now:
        // the reruns below overwrite the coverage map).
        let mut crash_edges = rt::room!(VectorU32Allocator);
        if Corpus::wants_hit_edges(Fuzzer::corpus((*this).fuzzer)) {
            CoverageMap::current_edges(&raw mut crash_edges, ScriptRunner::coverage((*this).runner.arrow()));
        } else {
            crash_edges = VectorU32Allocator::new();
        }
        let _crash_edges = rt::guard(&raw mut crash_edges);
        rt::object!(info = CrashInfo::construct());
        {
            rt::temp!(t, CrashSignature);
            CrashSignature::from_execution(t.p(), execution);
            CrashSignature::assign_move(&raw mut (*info).signature, t.live());
        }
        // Executions of this target before the crashing one, and those programs
        // (execute() appended the crasher itself; drop it).
        (*info).child_age =
            ReprlChild::execs_since_spawn(ScriptRunner::child((*this).runner.arrow())).wrapping_sub(1).max(0);
        rt::object!(
            VectorStringAllocator,
            history = VectorStringAllocator::construct_with_first_first_3::<DequeIteratorString_2, DequeIteratorString_2>(
                deque::<basic_string<i8>>::begin::<21>(&raw mut (*this).history),
                deque::<basic_string<i8>>::end::<21>(&raw mut (*this).history)
            )
        );
        if !VectorStringAllocator::empty(history) {
            VectorStringAllocator::pop_back_2(history);
        }
        (*info).history_available = VectorStringAllocator::size(history);
        let decision = Fuzzer::register_crash((*this).fuzzer, hash, &raw const (*info).signature);
        if unique {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).unique_crashes.base, 0);
        } else {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).duplicate_crashes.base, 0);
        }
        log(
            LogLevel::Info,
            LOG.p() as *const i8,
            c"worker %d: crash #%d of signature \"%s\" (%s, %s)".as_ptr(),
            rt::va!(
                (*this).id,
                decision.signature_count,
                <basic_string<i8>>::c_str(&raw const (*info).signature.text),
                if unique { c"new crash edges".as_ptr() } else { c"known crash edges".as_ptr() },
                if decision.save { c"saving".as_ptr() } else { c"only counted".as_ptr() }
            ),
        );
        // 1. Does it reproduce in a fresh target? The crash killed the target,
        //    so the first re-execution already runs in a new process.
        //    crash_reruns_stop_after crashes are deterministic enough to stop
        //    early.
        let mut exec_time_us = (*execution).exec_time_us;
        'outer: while (*info).reruns < (*Self::config(this)).crash_reruns && !Self::stopping(this) {
            'next: {
                rt::object!(again = Execution::construct());
                if !Self::execute(this, source, again, 0) {
                    break 'outer;
                }
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).rerun_executions.base, 0);
                exec_time_us = exec_time_us.max((*again).exec_time_us);
                if !Execution::crashed(again) {
                    break 'next;
                }
                (*info).reproduced = (*info).reproduced.wrapping_add(1);
                if {
                    rt::temp!(t, CrashSignature);
                    CrashSignature::from_execution(t.p(), again);
                    CrashSignature::eq(t.live(), &raw const (*info).signature)
                } {
                    (*info).same_signature = (*info).same_signature.wrapping_add(1);
                }
                if (*info).reproduced >= (*Self::config(this)).crash_reruns_stop_after {
                    (*info).reruns = (*info).reruns.wrapping_add(1);
                    break 'outer;
                }
            }
            (*info).reruns = (*info).reruns.wrapping_add(1);
        }
        if CrashInfo::reproducible(info) {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crashes_reproduced.base, 0);
            if !VectorU32Allocator::empty(&raw const crash_edges) {
                Corpus::record_crash_edges(Fuzzer::corpus((*this).fuzzer), &raw const crash_edges);
            }
        }
        // 2. If not: does it reproduce behind the programs the same target ran
        //    before it? If so, the shortest suffix of that history that still
        //    reproduces it is determined by binary search (every probe replays
        //    the suffix in a fresh target). Only worth doing for crashes that
        //    are saved, within the time budget.
        let replay_start_us = monotonic_now_us();
        let replay_budget_us: usize = rt::f64_to_usize((*Self::config(this)).crash_history_budget_sec * 1e6);
        let over_budget = WorkerProcessCrashClosure_3 {
            replay_start_us: &raw const replay_start_us,
            replay_budget_us: &raw const replay_budget_us,
        };
        if !CrashInfo::reproducible(info)
            && decision.save
            && !VectorStringAllocator::empty(history)
            && replay_budget_us > 0
            && !Self::stopping(this)
        {
            (*info).replayed = true;
            let replay_execs_before = AtomicBaseUsize::load(
                &raw const (*Self::stats(this)).crash_replay_executions.base.base,
                MEMORY_ORDER_SEQ_CST,
            );
            rt::object!(e = Execution::construct());
            if Self::replay_crash(this, history, VectorStringAllocator::size(history), source, e) {
                (*info).state_dependent = true;
                let mut low: usize = 0; // known not to reproduce (fresh target)
                let mut high = VectorStringAllocator::size(history); // known to reproduce
                while high.wrapping_sub(low) > 1
                    && !WorkerProcessCrashClosure_3::call(&raw const over_budget)
                    && !Self::stopping(this)
                {
                    let mid = low.wrapping_add(high.wrapping_sub(low) / 2);
                    if Self::replay_crash(this, history, mid, source, e) {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                (*info).history_needed = high;
                VectorStringAllocator::erase_wrap_iter_ptr___wrap_iter(
                    history,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(history)),
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(
                        VectorStringAllocator::end(history).sub(high as isize),
                    ),
                );
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crashes_state_dependent.base, 0);
            }
            (*info).replay_executions = AtomicBaseUsize::load(
                &raw const (*Self::stats(this)).crash_replay_executions.base.base,
                MEMORY_ORDER_SEQ_CST,
            )
            .wrapping_sub(replay_execs_before);
        }
        // 2a. A state-dependent crash also gets a one-file reproducer: a d8
        //     bundle of the needed history and the crash program. A plain d8
        //     with --bundle-reprl runs it like the REPRL loop (DESIGN.md 5.8).
        if (*info).state_dependent && !Self::stopping(this) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::crash_base(t.p(), this, (*execution).signal, hash);
                Self::write_reprl_bundle(this, history, source, t.live(), info);
            }
        }
        // 2b. If it does not reproduce alone: the amplify step searches for a
        //     plain d8 command line (extra flags, --stress-runs) that
        //     reproduces the program alone, reliably (DESIGN.md 5.8). This
        //     also runs for state-dependent crashes: an earlier program may
        //     have switched on a feature (for example the CPU profiler) that
        //     a flag can switch on as well. Once per signature.
        if !CrashInfo::reproducible(info)
            && decision.save
            && !Self::stopping(this)
            && Fuzzer::claim_amplify((*this).fuzzer, &raw const (*info).signature)
        {
            rt::object!(request = AmplifyRequest::construct());
            {
                rt::temp!(t, TargetOptions);
                Self::current_target(t.p(), this);
                TargetOptions::assign_move(&raw mut (*request).target, t.live());
            }
            <basic_string<i8>>::assign_str_str_2(&raw mut (*request).program, source);
            <basic_string<i8>>::assign_str_str_2(&raw mut (*request).prelude, &raw const (*Self::config(this)).prelude);
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"%s/crashes/amplify_%016llx.js".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(&raw const (*Self::config(this)).out_dir), hash as u64),
                );
                <basic_string<i8>>::assign_move(&raw mut (*request).script_path, t.live());
            }
            CrashSignature::assign(&raw mut (*request).signature, &raw const (*info).signature);
            <basic_string<i8>>::assign_str_str_2(
                &raw mut (*request).stderr_text,
                &raw const (*execution).stderr_output,
            );
            (*request).exec_time_us = exec_time_us;
            function_2::<bool>::assign_move_::<WorkerProcessCrashClosure_2>(
                &raw mut (*request).stopping,
                &mut WorkerProcessCrashClosure_2 { this_: this },
            );
            {
                rt::temp!(t, AmplifyResult);
                let object = (*(*this).fuzzer).amplifier.arrow();
                ((**(object as *const *const AmplifyStrategyVtable)).amplify)(
                    t.p(),
                    object,
                    request,
                    &raw mut (*this).rng,
                );
                AmplifyResult::assign_move(&raw mut (*info).amplify, t.live());
            }
            (*info).amplify_ran = true;
            remove(<basic_string<i8>>::c_str(&raw const (*request).script_path));
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Self::stats(this)).amplify_processes.base,
                (*info).amplify.total_processes as usize,
            );
            if (*info).amplify.amplified {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).crashes_amplified.base, 0);
            }
            log(
                LogLevel::Info,
                LOG.p() as *const i8,
                c"worker %d: signature \"%s\" %s (%d/%d with \"%s\")".as_ptr(),
                rt::va!(
                    (*this).id,
                    <basic_string<i8>>::c_str(&raw const (*info).signature.text),
                    if (*info).amplify.amplified { c"amplified".as_ptr() } else { c"not amplified".as_ptr() },
                    (*info).amplify.hits,
                    (*info).amplify.processes,
                    <basic_string<i8>>::c_str(&raw const (*info).amplify.args)
                ),
            );
        }
        // 3. Minimization, against the same signature so that the reduction
        //    cannot wander off into a different bug. Crashes are rare, so they
        //    get their own, larger budget.
        rt::object!(basic_string<i8>, final_source = <basic_string<i8>>::construct_copy(source));
        if CrashInfo::reproducible(info)
            && (*Self::config(this)).minimize_crashes
            && decision.minimize
            && !Self::stopping(this)
        {
            rt::scoped!(UniquePtrTree, work = Program::copy_tree(program));
            let probe_timeout_us = Self::probe_timeout(this, exec_time_us);
            let wanted = &raw const (*info).signature;
            rt::object!(
                function_3<*const basic_string<i8>>,
                oracle = <function_3<*const basic_string<i8>>>::construct_2::<WorkerProcessCrashClosure>(
                    WorkerProcessCrashClosure { this_: this, probe_timeout_us: &raw const probe_timeout_us, wanted }
                )
            );
            let budget = MinimizerOptions::for_program(&raw const (*Self::config(this)).crash_minimizer, exec_time_us);
            (*info).minimization =
                Fuzzer::minimize((*this).fuzzer, work.get(), oracle, Self::probe_checker(this), &raw const budget);
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Self::stats(this)).minimizer_tests.base,
                (*info).minimization.tests as usize,
            );
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*Self::stats(this)).minimizer_time_us.base,
                (*info).minimization.time_us,
            );
            if (*info).minimization.accepted > 0 {
                rt::object!(
                    basic_string<i8>,
                    candidate = print(Tree::root(work.arrow()) as *const Node, &PrintOptions::new())
                );
                let mut attempt: i32 = 0;
                'outer: while attempt < (*Self::config(this)).verify_attempts && !Self::stopping(this) {
                    'next: {
                        rt::object!(e = Execution::construct());
                        if !Self::execute(this, candidate, e, 0) {
                            break 'outer;
                        }
                        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).rerun_executions.base, 0);
                        if {
                            rt::temp!(t, CrashSignature);
                            !Execution::crashed(e)
                                || CrashSignature::ne(
                                    {
                                        CrashSignature::from_execution(t.p(), e);
                                        t.live()
                                    },
                                    wanted,
                                )
                        } {
                            break 'next;
                        }
                        <basic_string<i8>>::assign_str_str_2(final_source, candidate);
                        (*info).minimized = true;
                        break 'outer;
                    }
                    attempt += 1;
                }
                if !(*info).minimized {
                    AtomicBaseTrue::<usize>::post_inc(&raw mut (*Self::stats(this)).minimizer_rejected.base, 0);
                }
            }
        }
        // 4. Store.
        rt::object!(basic_string<i8>, path = <basic_string<i8>>::construct());
        if decision.save {
            {
                rt::temp!(t, basic_string<i8>);
                Self::save_crash(t.p(), this, source, final_source, execution, lineage, info, unique, hash, history);
                <basic_string<i8>>::assign_move(path, t.live());
            }
        }
        Fuzzer::record_crash_outcome(
            (*this).fuzzer,
            &raw const (*info).signature,
            decision.save,
            (*info).minimized,
            CrashInfo::reproducible(info) || (*info).state_dependent,
            path,
        );
        rt::object!(event = JsonObject::construct());
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add(
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"event".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"crash".as_ptr(),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hash".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    string_printf(t.p(), c"%016llx".as_ptr(), rt::va!(hash as u64));
                    t.live()
                }),
            );
        }
        JsonObject::add(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"signature".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*info).signature.text),
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"signature_hash".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    string_printf(t.p(), c"%016llx".as_ptr(), rt::va!((*info).signature.hash as u64));
                    t.live()
                }),
            );
        }
        JsonObject::add_i32(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"signature_count".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            decision.signature_count,
        );
        JsonObject::add_bool(
            JsonObject::add_bool(
                JsonObject::add_i32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"signal".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*execution).signal,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unique_edges".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                unique,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"saved".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            decision.save,
        );
        JsonObject::add_i32(
            JsonObject::add_bool(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reproducible".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                CrashInfo::reproducible(info),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reruns".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*info).reruns,
        );
        JsonObject::add_i32(
            JsonObject::add_i32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reproduced".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*info).reproduced,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"same_signature".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            (*info).same_signature,
        );
        JsonObject::add_bool(
            JsonObject::add_i32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"child_age".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*info).child_age,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"replayed".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*info).replayed,
        );
        JsonObject::add_bool(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"state_dependent".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*info).state_dependent,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"history_needed".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            (*info).history_needed,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"history_available".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*info).history_available,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"replay_executions".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*info).replay_executions,
        );
        JsonObject::add_i32(
            JsonObject::add_bool(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"minimized".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*info).minimized,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_tests".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.tests,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_nodes_before".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.nodes_before,
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_nodes_after".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.nodes_after,
        );
        JsonObject::add_str(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"amplify".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            if (*info).amplify_ran {
                if (*info).amplify.amplified { c"yes".as_ptr() } else { c"no".as_ptr() }
            } else {
                c"skipped".as_ptr()
            },
        );
        if (*info).state_dependent {
            JsonObject::add_i32(
                JsonObject::add_i32(
                    JsonObject::add(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"bundle".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        <basic_string<i8>>::to_string_view(&raw const (*info).bundle_path),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bundle_runs".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*info).bundle_runs,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"bundle_hits".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                (*info).bundle_hits,
            );
        }
        if (*info).amplify_ran {
            JsonObject::add(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"amplified_args".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*info).amplify.args),
            );
            JsonObject::add_i32(
                JsonObject::add_i32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"amplified_hits".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    (*info).amplify.hits,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"amplified_processes".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                (*info).amplify.processes,
            );
            JsonObject::add_i32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"amplify_processes".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                (*info).amplify.total_processes,
            );
            JsonObject::add(
                JsonObject::add_f64(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"amplify_time_sec".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    },
                    (*info).amplify.time_sec,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"amplify_note".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*info).amplify.note),
            );
        }
        JsonObject::add_u32(
            JsonObject::add(
                JsonObject::add(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"origin".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*lineage).origin),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"detail".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*lineage).detail),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"parent".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*lineage).parent_id,
        );
        JsonObject::add_i32(
            JsonObject::add(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"path".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(path),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"worker".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id,
        );
        if (*Self::config(this)).randomize_d8_flags {
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8_random_args".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::random_args_text(t.p(), this);
                        t.live()
                    }),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stderr".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    Self::first_lines(t.p(), &raw const (*execution).stderr_output);
                    t.live()
                }),
            );
        }
        Fuzzer::log_event((*this).fuzzer, event);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerProcessCrashClosure_3 {
    pub replay_start_us: *const usize,
    pub replay_budget_us: *const usize,
}

impl WorkerProcessCrashClosure_3 {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        monotonic_now_us().wrapping_sub(*(*this).replay_start_us) > *(*this).replay_budget_us
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerProcessCrashClosure_2 {
    pub this_: *mut Worker,
}

#[cfg(feature = "redline")]
impl WorkerProcessCrashClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { Worker::stopping((*this).this_) }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerProcessCrashClosure {
    pub this_: *mut Worker,
    pub probe_timeout_us: *const usize,
    pub wanted: *const CrashSignature,
}

#[cfg(feature = "redline")]
impl WorkerProcessCrashClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        if Worker::stopping((*this).this_) {
            return false;
        }
        rt::object!(e = Execution::construct());
        if !Worker::execute((*this).this_, candidate, e, *(*this).probe_timeout_us) || !Execution::crashed(e) {
            return false;
        }
        {
            rt::temp!(t, CrashSignature);
            CrashSignature::from_execution(t.p(), e);
            CrashSignature::eq(t.live(), (*this).wanted)
        }
    }
}

#[cfg(feature = "redline")]
impl Worker {
    /// Writes NAME.js (the minimized program, or the original), NAME.orig.js
    /// (if minimized), NAME.txt (the report) and NAME.history/NNN.js (the
    /// programs a state-dependent crash needs first). Returns the .js path.
    #[inline]
    pub unsafe fn save_crash(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        source: *const basic_string<i8>,
        final_source: *const basic_string<i8>,
        execution: *const Execution,
        lineage: *const Lineage,
        info: *const CrashInfo,
        unique: bool,
        hash: usize,
        history: *const VectorStringAllocator,
    ) {
        let mut base = rt::room!(basic_string<i8>);
        Self::crash_base(&raw mut base, this, (*execution).signal, hash);
        let _base = rt::guard(&raw mut base);
        rt::object!(basic_string<i8>, status = <basic_string<i8>>::construct());
        if CrashInfo::reproducible(info) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"reproducible (%d/%d fresh-target runs crashed)".as_ptr(),
                    rt::va!((*info).reproduced, (*info).reruns),
                );
                <basic_string<i8>>::assign_move(status, t.live());
            }
        } else if (*info).state_dependent {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                string_printf(t_2.p(), c"STATE-DEPENDENT: does not crash alone, crashes after the %zu program(s) in %s.history/ ran in the same d8 (replay them in order first)".as_ptr(), rt::va!((*info).history_needed, <basic_string<i8>>::c_str({
                    <basic_string<i8>>::substr(t.p(), &raw const base, <basic_string<i8>>::rfind_2(&raw const base, b'/' as i8, usize::MAX).wrapping_add(1), usize::MAX);
                    t.live()
                })));
                <basic_string<i8>>::assign_move(status, t_2.live());
            }
            if !<basic_string<i8>>::empty(&raw const (*info).bundle_path) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    string_printf(
                        t_2.p(),
                        c", or run %s with d8 --bundle-reprl (%d/%d plain d8 runs crashed)".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                base_name(t.p(), &raw const (*info).bundle_path);
                                t.live()
                            }),
                            (*info).bundle_hits,
                            (*info).bundle_runs
                        ),
                    );
                    <basic_string<i8>>::add_assign(status, t_2.live());
                }
            }
        } else if (*info).amplify.amplified {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"AMPLIFIED: not reproduced in %d fresh-target runs, but %d/%d plain d8 processes crashed with the extra flags: %s".as_ptr(), rt::va!((*info).reruns, (*info).amplify.hits, (*info).amplify.processes, <basic_string<i8>>::c_str(&raw const (*info).amplify.args)));
                <basic_string<i8>>::assign_move(status, t.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"NOT reproduced (%d fresh-target runs%s)".as_ptr(),
                    rt::va!(
                        (*info).reruns,
                        if (*info).replayed {
                            c", nor behind the target's history".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
                <basic_string<i8>>::assign_move(status, t.live());
            }
        }
        rt::local!(header, basic_string<i8>);
        {
            rt::temp!(t, TargetOptions);
            rt::temp!(t_2, basic_string<i8>);
            string_printf(header, c"// redline crash: signal %d, %s\n// signature: %s\n// %s, worker %d (target had run %d programs), origin %s (%s), parent #%u, generation %d\n// d8 %s\n".as_ptr(), rt::va!((*execution).signal, if (*info).minimized { c"minimized".as_ptr() } else { c"not minimized".as_ptr() }, <basic_string<i8>>::c_str(&raw const (*info).signature.text), <basic_string<i8>>::c_str(status), (*this).id, (*info).child_age, <basic_string<i8>>::c_str(&raw const (*lineage).origin), <basic_string<i8>>::c_str(&raw const (*lineage).detail), (*lineage).parent_id, (*lineage).generation, <basic_string<i8>>::c_str({
                TargetOptions::command_line(t_2.p(), {
                    Self::current_target(t.p(), this);
                    t.live()
                });
                t_2.live()
            })));
        }
        let _header = rt::guard(header);
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        add_str_string(ret, &raw const base, c".js".as_ptr());
        let _path = rt::guard(ret);
        if {
            rt::temp!(t, basic_string<i8>);
            add(t.p(), header, final_source);
            !write_string_to_file(ret, <basic_string<i8>>::to_string_view(t.live()), error)
        } {
            redline_warn!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        }
        if (*info).minimized {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_string(t.p(), &raw const base, c".orig.js".as_ptr());
                write_string_to_file(
                    t.live(),
                    <basic_string<i8>>::to_string_view({
                        add(t_2.p(), header, source);
                        t_2.live()
                    }),
                    error,
                );
            }
        }
        // The program the amplified flags reproduce, if the amplify step
        // changed it (wrapped in try/catch).
        rt::object!(basic_string<i8>, amplified_program = <basic_string<i8>>::construct());
        if (*info).amplify.amplified && !<basic_string<i8>>::empty(&raw const (*info).amplify.program) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        <basic_string<i8>>::substr(
                            t.p(),
                            &raw const base,
                            <basic_string<i8>>::rfind_2(&raw const base, b'/' as i8, usize::MAX).wrapping_add(1),
                            usize::MAX,
                        );
                        t.live()
                    },
                    c".amplified.js".as_ptr(),
                );
                <basic_string<i8>>::assign_move(amplified_program, t_2.live());
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_string(t.p(), &raw const base, c".amplified.js".as_ptr());
                write_string_to_file(
                    t.live(),
                    <basic_string<i8>>::to_string_view({
                        add(t_2.p(), header, &raw const (*info).amplify.program);
                        t_2.live()
                    }),
                    error,
                );
            }
        }
        if (*info).state_dependent {
            let mut dir = rt::room!(basic_string<i8>);
            add_str_string(&raw mut dir, &raw const base, c".history".as_ptr());
            let _dir = rt::guard(&raw mut dir);
            if make_directories(&raw const dir, error) {
                let mut i: usize = 0;
                while i < VectorStringAllocator::size(history) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"%s/%03zu.js".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str(&raw const dir), i),
                        );
                        write_string_to_file(
                            t.live(),
                            <basic_string<i8>>::to_string_view(VectorStringAllocator::index_const(history, i)),
                            error,
                        );
                    }
                    i += 1;
                }
            } else {
                redline_warn!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            }
        }
        rt::local!(report, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            string_printf(report, c"signal: %d\nexit_code: %d\nsignature: %s\nunique_crash_edges: %s\nreproducible: %s\nfresh_target_runs: %d\nfresh_target_crashes: %d\nsame_signature_crashes: %d\ntarget_age: %d executions before the crash\nhistory_replayed: %s\nstate_dependent: %s\nhistory_needed: %zu of %zu\nminimized: %s (%d tests, %zu -> %zu nodes)\nd8_random_args: %s\n%s%s\n--- stderr ---\n%s\n--- stdout ---\n%s\n--- fuzzout ---\n%s\n".as_ptr(), rt::va!((*execution).signal, (*execution).exit_code, <basic_string<i8>>::c_str(&raw const (*info).signature.text), if unique { c"yes".as_ptr() } else { c"no".as_ptr() }, if CrashInfo::reproducible(info) { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).reruns, (*info).reproduced, (*info).same_signature, (*info).child_age, if (*info).replayed { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*info).state_dependent { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).history_needed, (*info).history_available, if (*info).minimized { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).minimization.tests, (*info).minimization.nodes_before, (*info).minimization.nodes_after, <basic_string<i8>>::c_str({
                Self::random_args_text(t.p(), this);
                t.live()
            }), <basic_string<i8>>::c_str({
                Self::amplify_report_lines(t_2.p(), info, amplified_program);
                t_2.live()
            }), <basic_string<i8>>::c_str({
                Self::bundle_report_lines(t_3.p(), info);
                t_3.live()
            }), <basic_string<i8>>::c_str({
                truncate(t_4.p(), &raw const (*execution).stderr_output, MAX_SAVED_OUTPUT);
                t_4.live()
            }), <basic_string<i8>>::c_str({
                truncate(t_5.p(), &raw const (*execution).stdout_output, MAX_SAVED_OUTPUT);
                t_5.live()
            }), <basic_string<i8>>::c_str({
                truncate(t_6.p(), &raw const (*execution).fuzzout, MAX_SAVED_OUTPUT);
                t_6.live()
            })));
        }
        let _report = rt::guard(report);
        {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const base, c".txt".as_ptr());
            write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(report), error);
        }
        log(
            LogLevel::Warning,
            LOG.p() as *const i8,
            c"CRASH [%s] (%s%s%s) saved to %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str(&raw const (*info).signature.text),
                if unique { c"new crash edges".as_ptr() } else { c"known crash edges".as_ptr() },
                if CrashInfo::reproducible(info) {
                    rt::EMPTY.as_ptr()
                } else if (*info).state_dependent {
                    c", state-dependent".as_ptr()
                } else {
                    c", not reproducible".as_ptr()
                },
                if (*info).minimized { c", minimized".as_ptr() } else { rt::EMPTY.as_ptr() },
                <basic_string<i8>>::c_str(ret)
            ),
        );
        core::mem::forget(_path);
    }

    /// Separates the random flags from the other random decisions: a change
    /// of the flags does not change the programs.
    pub const FLAGS_SEED_SALT: usize = 0x5DEECE66D;
}

#[cfg(feature = "redline")]
impl selftest_command::Call<VectorStringAllocator> for WorkerStartClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut VectorStringAllocator, this: *const Self) { WorkerStartClosure::call(ret, this) }
}

#[cfg(feature = "redline")]
impl roundtrip_command::Call for LaunchClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { LaunchClosure::call(this) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<u32, bool, 0, (), 0> for TargetFeaturesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, edge: u32) -> bool { TargetFeaturesClosure::call(this, edge) }
}

#[cfg(feature = "redline")]
impl roundtrip_command::Call for FuzzOneClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FuzzOneClosure::call(this) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for WorkerCommitClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        WorkerCommitClosure::call(this, candidate)
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call<bool, 0> for WorkerProcessCrashClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { WorkerProcessCrashClosure_2::call(this) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*const basic_string<i8>, bool, 0, (), 0> for WorkerProcessCrashClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        WorkerProcessCrashClosure::call(this, candidate)
    }
}

#[cfg(feature = "redline")]
impl Fuzzer {
    // ---------------------------------------------------------------------------
    // Fuzzer

    pub unsafe fn construct(this: *mut Self, config: *mut FuzzConfig) {
        FuzzConfig::construct_move(&raw mut (*this).config, config);
        FuzzerStats::construct(&raw mut (*this).stats);
        StageTable::construct(&raw mut (*this).stages);
        (*this).captures = [
            AtomicUsize::new(),
            AtomicUsize::new(),
            AtomicUsize::new(),
            AtomicUsize::new(),
            AtomicUsize::new(),
            AtomicUsize::new(),
        ];
        (*this).stop = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).failed = atomic::<bool, AtomicBaseBool>::from_d(false);
        <basic_string<i8>>::construct(&raw mut (*this).failure);
        (*this).failure_mutex = mutex::new();
        (*this).coverage = SharedCoverage::new();
        (*this).targets = VectorU32PairAllocatorF64::new();
        (*this).focus = VectorU32PairAllocatorU32::new();
        (*this).feature_weights = UniquePtrFeatureWeights::new();
        (*this).unfocused_programs = AtomicUsize::from_d(0);
        (*this).unfocused_features = AtomicUsize::from_d(0);
        (*this).geometry = CoverageGeometry::new();
        (*this).target_flags_mutex = mutex::new();
        (*this).target_flags = VectorTargetFlagEntry::new();
        (*this).has_target_flags = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).target_children_completed = AtomicUsize::from_d(0);
        (*this).target_children_hit = AtomicUsize::from_d(0);
        (*this).corpus = UniquePtrCorpus::new();
        (*this).mutators = UniquePtrMutatorSet::new();
        (*this).generators = UniquePtrGeneratorSet::new();
        (*this).minimizer = UniquePtrMinimizer::new();
        (*this).minimizer_reducers = VectorReducerPtrAllocator::new();
        (*this).env = std::ptr::null::<Environment>();
        (*this).discovered_env = UniquePtrEnvironment::new();
        (*this).codegen_mutator = std::ptr::null_mut::<Mutator>();
        (*this).prefix_mutator = std::ptr::null_mut::<Mutator>();
        (*this).empty_program = shared_ptr::<Program, *const Program>::new_2();
        (*this).events = JsonlWriter::new();
        (*this).start_ms = 0;
        (*this).import_files = VectorStringAllocator::new();
        (*this).next_import = AtomicUsize::from_d(0);
        (*this).workers_importing = AtomicI32::from_d(0);
        (*this).crash_mutex = mutex::new();
        (*this).crash_hashes = UnorderedSetUsize::new();
        MapSignatureInfo::construct(&raw mut (*this).crash_signatures);
        (*this).amplifier = UniquePtrAmplifyStrategy::new();
        (*this).workers = VectorWorker::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        for worker in
            rt::each(VectorWorker::begin(&raw mut (*this).workers).__i, VectorWorker::end(&raw mut (*this).workers).__i)
        {
            Worker::join((*worker).arrow());
        }
        if !eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
            (*this).feature_weights,
            std::ptr::null_mut::<rt::c_void>(),
        ) && FeatureWeights::active() == (*this).feature_weights.get() as *const FeatureWeights
        {
            FeatureWeights::set_active(std::ptr::null::<FeatureWeights>());
        }
        VectorWorker::destroy_12(&raw mut (*this).workers);
        UniquePtrAmplifyStrategy::destroy::<(), (), ()>(&raw mut (*this).amplifier);
        MapSignatureInfo::destroy::<TreeNodeSignatureInfo, ()>(&raw mut (*this).crash_signatures);
        UnorderedSetUsize::destroy(&raw mut (*this).crash_hashes);
        VectorStringAllocator::destroy_2(&raw mut (*this).import_files);
        JsonlWriter::destroy(&raw mut (*this).events);
        shared_ptr::<Program, *const Program>::destroy(&raw mut (*this).empty_program);
        UniquePtrEnvironment::destroy_2::<()>(&raw mut (*this).discovered_env);
        VectorReducerPtrAllocator::destroy(&raw mut (*this).minimizer_reducers);
        UniquePtrMinimizer::destroy_2::<()>(&raw mut (*this).minimizer);
        UniquePtrGeneratorSet::destroy_2::<()>(&raw mut (*this).generators);
        UniquePtrMutatorSet::destroy_2::<()>(&raw mut (*this).mutators);
        UniquePtrCorpus::destroy_2::<()>(&raw mut (*this).corpus);
        VectorTargetFlagEntry::destroy_2(&raw mut (*this).target_flags);
        UniquePtrFeatureWeights::destroy_2::<()>(&raw mut (*this).feature_weights);
        VectorU32PairAllocatorU32::destroy(&raw mut (*this).focus);
        VectorU32PairAllocatorF64::destroy(&raw mut (*this).targets);
        SharedCoverage::destroy(&raw mut (*this).coverage);
        <basic_string<i8>>::destroy(&raw mut (*this).failure);
        FuzzConfig::destroy(&raw mut (*this).config);
    }

    /// Creates the output directory, the event log and the components, and
    /// initializes the in-process V8. Returns false with a message on failure.
    pub unsafe fn initialize(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        if {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const (*this).config.out_dir, c"/crashes".as_ptr());
            !make_directories(t.live(), error)
        } {
            return false;
        }
        if {
            rt::temp!(t, basic_string<i8>);
            (*this).config.save_corpus
                && !make_directories(
                    {
                        add_str_string(t.p(), &raw const (*this).config.out_dir, c"/corpus".as_ptr());
                        t.live()
                    },
                    error,
                )
        } {
            return false;
        }
        let mut events_path = rt::room!(basic_string<i8>);
        add_str_string(&raw mut events_path, &raw const (*this).config.out_dir, c"/events.jsonl".as_ptr());
        let _events_path = rt::guard(&raw mut events_path);
        if !JsonlWriter::open(&raw mut (*this).events, &raw const events_path, /* truncate= */ false) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"cannot open ".as_ptr(), &raw const events_path);
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        if !initialize_v8(&raw const (*this).config.v8_flags, error) {
            return false;
        }
        // The amplify step (DESIGN.md 5.8); FuzzConfig::load validated it.
        {
            rt::object!(amplify_params = JsonValue::construct());
            if !JsonValue::parse(
                <basic_string<i8>>::to_string_view(&raw const (*this).config.amplify_params),
                amplify_params,
                error,
            ) {
                return false;
            }
            UniquePtrAmplifyStrategy::assign_move::<(), ()>(
                &raw mut (*this).amplifier,
                &mut rt::scoped(create_amplify_strategy(
                    <basic_string<i8>>::to_string_view(&raw const (*this).config.amplify_strategy),
                    amplify_params,
                    error,
                ))
                .0,
            );
            if eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
                (*this).amplifier,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return false;
            }
        }
        // The selection strategies (core/selection.h). The configuration was
        // validated by FuzzConfig::load, so errors here are unexpected.
        rt::scoped!(
            UniquePtrProgramSelector,
            seeds = SelectorRegistry::<Program>::create(
                SelectorRegistry::<Program>::instance(),
                &raw const (*this).config.selection.seeds,
                error
            )
        );
        if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
            seeds,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        rt::object!(partner_config = SelectionConfig::construct_copy(&raw const (*this).config.selection.partners));
        if <basic_string<i8>>::empty(&raw const (*partner_config).strategy) {
            <basic_string<i8>>::assign_str_2(&raw mut (*partner_config).strategy, c"uniform-partner".as_ptr());
        }
        rt::scoped!(
            UniquePtrProgramSelector,
            partners =
                SelectorRegistry::<Program>::create(SelectorRegistry::<Program>::instance(), partner_config, error)
        );
        if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
            partners,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        UniquePtrCorpus::assign_move_unique_ptr_move(
            &raw mut (*this).corpus,
            &mut rt::scoped(make_unique(&raw mut seeds, &raw mut partners)).0,
        );
        UniquePtrMutatorSet::assign_move_unique_ptr_move(
            &raw mut (*this).mutators,
            &mut rt::scoped(MutatorSet::create_default()).0,
        );
        UniquePtrGeneratorSet::assign_move_unique_ptr_move(
            &raw mut (*this).generators,
            &mut rt::scoped(GeneratorSet::create_default()).0,
        );
        UniquePtrMinimizer::assign_move_unique_ptr_move(
            &raw mut (*this).minimizer,
            &mut rt::scoped(make_unique_6::<MinimizerOptions, Minimizer>((*this).config.minimizer)).0,
        );
        for name in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).config.minimizer_reducers).__i,
            VectorStringAllocator::end(&raw mut (*this).config.minimizer_reducers).__i,
        ) {
            VectorReducerPtrAllocator::push_back_move_move(
                &raw mut (*this).minimizer_reducers,
                Minimizer::find((*this).minimizer.arrow(), <basic_string<i8>>::to_string_view(name)),
            ); // names validated by FuzzConfig::load
        }
        (*this).env = Environment::default();
        rt::scoped!(
            UniquePtrMutatorSelector,
            mutator_selector = SelectorRegistry::<Mutator>::create(
                SelectorRegistry::<Mutator>::instance(),
                &raw const (*this).config.selection.mutators,
                error
            )
        );
        if eq_unique_ptr::<Selector<Mutator>, default_delete<Selector<Mutator>>>(
            mutator_selector,
            std::ptr::null_mut::<rt::c_void>(),
        ) || !MutatorSet::set_selector(
            (*this).mutators.arrow(),
            UniquePtrMutatorSelector::new_move(&raw mut mutator_selector),
            error,
        ) {
            return false;
        }
        rt::scoped!(
            UniquePtrGeneratorSelector,
            generator_selector = SelectorRegistry::<Generator>::create(
                SelectorRegistry::<Generator>::instance(),
                &raw const (*this).config.selection.generators,
                error
            )
        );
        if eq_unique_ptr::<Selector<Generator>, default_delete<Selector<Generator>>>(
            generator_selector,
            std::ptr::null_mut::<rt::c_void>(),
        ) || !GeneratorSet::set_selector(
            (*this).generators.arrow(),
            UniquePtrGeneratorSelector::new_move(&raw mut generator_selector),
            error,
        ) {
            return false;
        }
        MutatorSet::configure_prefix(
            (*this).mutators.arrow(),
            (*this).config.prefix_min_values,
            (*this).config.prefix_extra_values,
        );
        (*this).codegen_mutator = MutatorSet::find(
            (*this).mutators.arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"CodeGen".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        );
        if (*this).codegen_mutator.is_null() {
            <basic_string<i8>>::assign_str_2(error, c"the CodeGen mutator is required for bootstrapping".as_ptr());
            return false;
        }
        (*this).prefix_mutator = MutatorSet::find(
            (*this).mutators.arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Prefix".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        );
        rt::object!(empty = Lineage::construct());
        <basic_string<i8>>::assign_str_2(&raw mut (*empty).origin, c"empty".as_ptr());
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, shared_ptr<Program>);
            *t_2.p() = Program::parse(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Lineage::construct_copy(t.p(), empty);
                    t.live()
                },
                error,
            );
            shared_ptr::<Program, *const Program>::assign_shared_ptr_move::<Program>(
                &raw mut (*this).empty_program,
                t_2.live(),
            );
        }
        if eq_x_const::<Program>((*this).empty_program, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        Self::collect_imports(this);
        // Coverage counters and change-based fuzzing: the targets become watched
        // edges.
        (*this).config.target.watch_optimized = (*this).config.watch_optimized;
        let mut targets_code_edges: u32 = 0;
        if !<basic_string<i8>>::empty(&raw const (*this).config.targets_file) {
            if !read_targets_file(
                &raw const (*this).config.targets_file,
                &raw mut (*this).targets,
                &raw mut (*this).focus,
                &raw mut targets_code_edges,
                error,
            ) {
                return false;
            }
            if !(*this).config.focus {
                VectorU32PairAllocatorU32::clear(&raw mut (*this).focus);
            }
            VectorU32Allocator::clear(&raw mut (*this).config.target.watch_edges);
            for target in rt::each(
                VectorU32PairAllocatorF64::begin(&raw mut (*this).targets).__i,
                VectorU32PairAllocatorF64::end(&raw mut (*this).targets).__i,
            ) {
                VectorU32Allocator::push_back(&raw mut (*this).config.target.watch_edges, (*target).first);
            }
        }
        let mut i: i32 = 0;
        while i < (*this).config.jobs {
            {
                rt::scoped!(UniquePtrWorker, worker = make_unique_fuzzer(this, i));
                if !Worker::start(worker.arrow(), error) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c"worker %d: %s".as_ptr(), rt::va!(i, <basic_string<i8>>::c_str(error)));
                        <basic_string<i8>>::assign_move(error, t.live());
                    }
                    return false;
                }
                VectorWorker::push_back_move(&raw mut (*this).workers, &raw mut worker);
            }
            i += 1;
        }
        if !Self::initialize_feature_weights(this, targets_code_edges, error) {
            return false;
        }
        // Ask the target what it offers beyond the hand-written model.
        if (*this).config.introspect {
            rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
            rt::object!(basic_string<i8>, problem = <basic_string<i8>>::construct());
            if !Worker::introspect((*VectorWorker::index(&raw mut (*this).workers, 0)).arrow(), json, problem) {
                redline_warn!(
                    LOG.p() as *const i8,
                    c"environment introspection failed (%s); using the built-in model only".as_ptr(),
                    <basic_string<i8>>::c_str(problem)
                );
            } else {
                UniquePtrEnvironment::assign_move_unique_ptr_move(
                    &raw mut (*this).discovered_env,
                    &mut rt::scoped(Environment::with_discovered(json, problem)).0,
                );
                if eq_unique_ptr::<Environment, default_delete<Environment>>(
                    (*this).discovered_env,
                    std::ptr::null_mut::<rt::c_void>(),
                ) {
                    redline_warn!(
                        LOG.p() as *const i8,
                        c"environment introspection unusable (%s); using the built-in model only".as_ptr(),
                        <basic_string<i8>>::c_str(problem)
                    );
                } else {
                    (*this).env = (*this).discovered_env.get();
                    log(
                        LogLevel::Info,
                        LOG.p() as *const i8,
                        c"environment: %zu globals/namespaces with %zu members discovered in the target".as_ptr(),
                        rt::va!(
                            VectorDiscoveredApi::size(Environment::discovered((*this).env)),
                            Environment::discovered_member_count((*this).env)
                        ),
                    );
                }
            }
        }
        true
    }

    /// Builds the feature weights after the workers started (coverage counters
    /// only). `targets_code_edges` is the code edge count of the targets file.
    pub unsafe fn initialize_feature_weights(
        this: *mut Self,
        targets_code_edges: u32,
        error: *mut basic_string<i8>,
    ) -> bool {
        let coverage = Worker::coverage((*VectorWorker::index(&raw mut (*this).workers, 0)).arrow());
        let mut code_edges: u32 = 0;
        let range = CoverageMap::regions(coverage);
        for region in
            rt::each(VectorCoverageMapRegion::begin_const(range).__i, VectorCoverageMapRegion::end_const(range).__i)
        {
            if (*region).kind == region_kind::CODE {
                code_edges = code_edges.wrapping_add((*region).count);
            } else if (*region).kind == region_kind::OPTIMIZED {
                (*this).geometry.optimized_first = (*region).first;
                (*this).geometry.optimized_count = (*region).count;
            }
        }
        // The weights and the admission rule of the optimized code features apply
        // in both layouts. Without coverage counters and without optimized code
        // features, all features keep the weight 1.
        if !CoverageMap::counters_mode(coverage) && (*this).geometry.optimized_count == 0 {
            return true;
        }
        if targets_code_edges != 0 && targets_code_edges != code_edges {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%s was made for a d8 with %u code edges, but the target has %u. Run tools/change_targets.py again for this d8.".as_ptr(), rt::va!(<basic_string<i8>>::c_str(&raw const (*this).config.targets_file), targets_code_edges, code_edges));
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        (*this).geometry.counters = CoverageMap::counters_mode(coverage);
        (*this).geometry.bucket_first = CoverageMap::bucket_base(coverage);
        (*this).geometry.features = CoverageMap::num_edges(coverage);
        (*this).geometry.watched = VectorU32Allocator::size(CoverageMap::watched(coverage)) as u32;
        UniquePtrFeatureWeights::assign_move_unique_ptr_move(
            &raw mut (*this).feature_weights,
            &mut rt::scoped(FeatureWeights::build(
                coverage,
                &raw const (*this).config.feature_weights,
                &raw const (*this).targets,
                &raw const (*this).focus,
            ))
            .0,
        );
        FeatureWeights::set_active((*this).feature_weights.get());
        log(LogLevel::Info, LOG.p() as *const i8, c"coverage %s: %u edges (%u code), %u optimized code features, %u watched edges, %zu target edges, %u focus edges".as_ptr(), rt::va!(if (*this).geometry.counters { c"counters".as_ptr() } else { c"bits".as_ptr() }, CoverageMap::real_edges(coverage), code_edges, (*this).geometry.optimized_count, (*this).geometry.watched, VectorU32Allocator::size(FeatureWeights::target_edges((*this).feature_weights.arrow())), FeatureWeights::focus_edges((*this).feature_weights.arrow())));
        true
    }

    /// Change-based fuzzing with a focus: removes the features outside the focus
    /// from the new features of a program. They stay claimed, so they do not
    /// count again. Returns false if no feature is left (the program is not kept).
    pub unsafe fn keep_focused(this: *mut Self, claimed: *mut VectorU32Allocator) -> bool {
        let weights = (*this).feature_weights.get() as *const FeatureWeights;
        if VectorU32Allocator::empty(claimed) || weights.is_null() || !FeatureWeights::filters_admission(weights) {
            return !VectorU32Allocator::empty(claimed);
        }
        let before = VectorU32Allocator::size(claimed);
        VectorU32Allocator::erase_wrap_iter(
            claimed,
            __wrap_iter::<*const u32>::from_ptr(remove_if::<u32, KeepFocusedClosure>(
                VectorU32Allocator::begin(claimed),
                VectorU32Allocator::end(claimed),
                KeepFocusedClosure { weights },
            )),
            __wrap_iter::<*const u32>::from_ptr(VectorU32Allocator::end(claimed)),
        );
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).unfocused_features.base,
            before.wrapping_sub(VectorU32Allocator::size(claimed)),
            MEMORY_ORDER_RELAXED,
        );
        if VectorU32Allocator::empty(claimed) {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).unfocused_programs.base, 1, MEMORY_ORDER_RELAXED);
            return false;
        }
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepFocusedClosure {
    pub weights: *const FeatureWeights,
}

#[cfg(feature = "redline")]
impl KeepFocusedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, feature: u32) -> bool { !FeatureWeights::in_focus((*this).weights, feature) }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<u32, bool, 0, (), 0> for KeepFocusedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, feature: u32) -> bool { KeepFocusedClosure::call(this, feature) }
}

#[cfg(feature = "redline")]
impl Fuzzer {
    pub unsafe fn record_target_flags(this: *mut Self, args: *const VectorStringAllocator, score: f64) {
        if score <= 0.0 {
            return;
        }
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).target_flags_mutex));
        for entry in rt::each(
            VectorTargetFlagEntry::begin(&raw mut (*this).target_flags).__i,
            VectorTargetFlagEntry::end(&raw mut (*this).target_flags).__i,
        ) {
            if eq(&raw const (*entry).args, args) {
                (*entry).score = rt::max((*entry).score, score);
                return;
            }
        }
        if VectorTargetFlagEntry::size(&raw const (*this).target_flags) < 64 {
            {
                rt::temp!(t, TargetFlagEntry);
                let v = t.p();
                VectorStringAllocator::construct_copy_string(&raw mut (*v).args, args);
                (*v).score = score;
                VectorTargetFlagEntry::push_back_move_move_6(&raw mut (*this).target_flags, t.live());
            }
        } else {
            let worst = min_element(
                VectorTargetFlagEntry::begin(&raw mut (*this).target_flags),
                VectorTargetFlagEntry::end(&raw mut (*this).target_flags),
                RecordTargetFlagsClosure { _empty: 0 },
            );
            if score > (*worst.arrow()).score {
                {
                    rt::temp!(t, TargetFlagEntry);
                    let v = t.p();
                    VectorStringAllocator::construct_copy_string(&raw mut (*v).args, args);
                    (*v).score = score;
                    let a = t.live();
                    TargetFlagEntry::assign_move(worst.deref(), a);
                }
            }
        }
        AtomicBaseBool::store(&raw mut (*this).has_target_flags.base, true, MEMORY_ORDER_RELAXED);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordTargetFlagsClosure {
    pub _empty: u8,
}

impl RecordTargetFlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const TargetFlagEntry, b: *const TargetFlagEntry) -> bool {
        (*a).score < (*b).score
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, a: *const T, b: *const T) -> bool;
}

impl Call<TargetFlagEntry> for RecordTargetFlagsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const TargetFlagEntry, b: *const TargetFlagEntry) -> bool {
        RecordTargetFlagsClosure::call(this, a, b)
    }
}

#[cfg(feature = "redline")]
impl Fuzzer {
    pub unsafe fn record_target_child(this: *mut Self, hit: bool) {
        if hit {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).target_children_hit.base, 1, MEMORY_ORDER_RELAXED);
        }
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).target_children_completed.base, 1, MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn draw_d8_flags(ret: *mut VectorStringAllocator, this: *mut Self, rng: *mut Random) {
        let mut profile = D8FlagProfile::Maglev;
        parse_d8_flag_profile(&raw const (*this).config.d8_flag_profile, &raw mut profile);
        let fixed = &raw const (*this).config.target.args;
        rt::object!(VectorStringAllocator, fresh = random_d8_flags(rng, profile, fixed));
        if VectorU32PairAllocatorF64::empty(&raw const (*this).targets)
            || !AtomicBaseBool::load(&raw const (*this).has_target_flags.base, MEMORY_ORDER_RELAXED)
        {
            *ret = VectorStringAllocator::new_move(fresh);
            return;
        }
        // When most children reach target edges, `effective_target_guided_chance` lowers
        // the guided probability so that new children get fresh random flags.
        let completed =
            AtomicBaseUsize::load(&raw const (*this).target_children_completed.base.base, MEMORY_ORDER_ACQUIRE);
        let hit = AtomicBaseUsize::load(&raw const (*this).target_children_hit.base.base, MEMORY_ORDER_RELAXED);
        let effective_guided_chance = effective_target_guided_chance(completed, hit);
        if !Random::chance(rng, effective_guided_chance) {
            *ret = VectorStringAllocator::new_move(fresh);
            return;
        }
        rt::scoped!(VectorStringAllocator, base = VectorStringAllocator::new());
        {
            rt::object!(lock = scoped_lock::construct(&raw mut (*this).target_flags_mutex));
            if VectorTargetFlagEntry::empty(&raw const (*this).target_flags) {
                *ret = VectorStringAllocator::new_move(fresh);
                return;
            }
            let mut best = Random::index(rng, VectorTargetFlagEntry::size(&raw const (*this).target_flags));
            let k = target_tournament();
            for _ in 1..k {
                let candidate = Random::index(rng, VectorTargetFlagEntry::size(&raw const (*this).target_flags));
                if (*VectorTargetFlagEntry::index(&raw mut (*this).target_flags, candidate)).score
                    > (*VectorTargetFlagEntry::index(&raw mut (*this).target_flags, best)).score
                {
                    best = candidate;
                }
            }
            VectorStringAllocator::assign_x_string_basic_string(
                &raw mut base,
                &raw const (*VectorTargetFlagEntry::index(&raw mut (*this).target_flags, best)).args,
            );
        }
        if Random::chance(rng, target_mutate_chance()) {
            combine_d8_flags(ret, &raw const base, fresh, rng, fixed);
            return;
        }
        *ret = VectorStringAllocator::new_move(&raw mut base);
    }

    /// " | focus x/y | target x/y | opt n | buckets n" for the status line.
    /// Empty without coverage counters and without optimized code features.
    /// add_coverage_stats() adds the same numbers to an event.
    pub unsafe fn coverage_status(ret: *mut basic_string<i8>, this: *const Self) {
        if eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
            (*this).feature_weights,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        if !eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
            (*this).feature_weights,
            std::ptr::null_mut::<rt::c_void>(),
        ) && FeatureWeights::has_focus((*this).feature_weights.arrow())
        {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c" | focus %u/%u".as_ptr(),
                    rt::va!(Self::focus_seen(this), FeatureWeights::focus_edges((*this).feature_weights.arrow())),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        if !eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
            (*this).feature_weights,
            std::ptr::null_mut::<rt::c_void>(),
        ) && !VectorU32Allocator::empty(FeatureWeights::target_edges((*this).feature_weights.arrow()))
        {
            let count = CoverageStatusClosure { this_: this };
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c" | target %u/%zu (line %u/%zu)".as_ptr(),
                    rt::va!(
                        CoverageStatusClosure::call(
                            &raw const count,
                            FeatureWeights::target_edges((*this).feature_weights.arrow())
                        ),
                        VectorU32Allocator::size(FeatureWeights::target_edges((*this).feature_weights.arrow())),
                        CoverageStatusClosure::call(
                            &raw const count,
                            FeatureWeights::line_target_edges((*this).feature_weights.arrow())
                        ),
                        VectorU32Allocator::size(FeatureWeights::line_target_edges((*this).feature_weights.arrow()))
                    ),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        if (*this).geometry.optimized_count != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c" | opt %u".as_ptr(),
                    rt::va!(SharedCoverage::count_seen(
                        &raw const (*this).coverage,
                        (*this).geometry.optimized_first,
                        (*this).geometry.optimized_first.wrapping_add((*this).geometry.optimized_count).wrapping_sub(1)
                    )),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        if (*this).geometry.watched != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c" | buckets %u".as_ptr(),
                    rt::va!(SharedCoverage::count_seen(
                        &raw const (*this).coverage,
                        (*this).geometry.bucket_first,
                        (*this).geometry.features
                    )),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_out);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageStatusClosure {
    pub this_: *const Fuzzer,
}

#[cfg(feature = "redline")]
impl CoverageStatusClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, edges: *const VectorU32Allocator) -> u32 {
        let mut found: u32 = 0;
        for edge in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if SharedCoverage::is_seen(&raw const (*(*this).this_).coverage, edge) {
                found = found.wrapping_add(1);
            }
        }
        found
    }
}

#[cfg(feature = "redline")]
impl Fuzzer {
    /// Number of focus edges that the session reached.
    pub unsafe fn focus_seen(this: *const Self) -> u32 {
        let mut found: u32 = 0;
        let range = FeatureWeights::focus((*this).feature_weights.arrow());
        let mut begin = VectorU32PairAllocatorU32::begin_const(range);
        let end = VectorU32PairAllocatorU32::end_const(range);
        while !eq_wrap_iter_wrap_iter::<pair<u32, u32>>(begin, end) {
            let parts = begin.deref();
            let first = &raw const (*parts).first;
            let last = &raw const (*parts).second;
            found = found.wrapping_add(SharedCoverage::count_seen(&raw const (*this).coverage, *first, *last));
            WrapIterU32PairPtr_4::inc(&raw mut begin);
        }
        found
    }

    pub unsafe fn add_coverage_stats(this: *const Self, event: *mut JsonObject) {
        if eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
            (*this).feature_weights,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        if FeatureWeights::has_focus((*this).feature_weights.arrow()) {
            JsonObject::add_u32(
                JsonObject::add_u32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"focus_found".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    Self::focus_seen(this),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"focus_total".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                FeatureWeights::focus_edges((*this).feature_weights.arrow()),
            );
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unfocused_programs".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                AtomicBaseUsize::load(&raw const (*this).unfocused_programs.base.base, MEMORY_ORDER_RELAXED),
            );
        }
        if (*this).geometry.counters {
            let mut found: u32 = 0;
            let range = FeatureWeights::target_edges((*this).feature_weights.arrow());
            for edge in rt::values(VectorU32Allocator::begin_const(range).__i, VectorU32Allocator::end_const(range).__i)
            {
                if SharedCoverage::is_seen(&raw const (*this).coverage, edge) {
                    found = found.wrapping_add(1);
                }
            }
            JsonObject::add_usize(
                JsonObject::add_u32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"target_found".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    found,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"target_total".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                VectorU32Allocator::size(FeatureWeights::target_edges((*this).feature_weights.arrow())),
            );
            if !VectorU32PairAllocatorF64::empty(&raw const (*this).targets) && (*this).config.randomize_d8_flags {
                JsonObject::add_usize(
                    JsonObject::add_usize(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"target_children_completed".as_ptr(),
                            __size: 25,
                            _of: std::marker::PhantomData,
                        },
                        Self::target_children_completed(this),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"target_children_hit".as_ptr(),
                        __size: 19,
                        _of: std::marker::PhantomData,
                    },
                    Self::target_children_hit(this),
                );
            }
        }
        if (*this).geometry.optimized_count != 0 {
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"opt_found".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::count_seen(
                    &raw const (*this).coverage,
                    (*this).geometry.optimized_first,
                    (*this).geometry.optimized_first.wrapping_add((*this).geometry.optimized_count).wrapping_sub(1),
                ),
            );
        }
        if (*this).geometry.counters {
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"bucket_found".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::count_seen(
                    &raw const (*this).coverage,
                    (*this).geometry.bucket_first,
                    (*this).geometry.features,
                ),
            );
        }
    }

    pub unsafe fn collect_imports(this: *mut Self) {
        for path in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).config.imports).__i,
            VectorStringAllocator::end(&raw mut (*this).config.imports).__i,
        ) {
            rt::local!(files, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                list_files(files, path, t.live());
            }
            let _files = rt::guard(files);
            if VectorStringAllocator::empty(files) {
                redline_warn!(
                    LOG.p() as *const i8,
                    c"--import=%s: no .js files found".as_ptr(),
                    <basic_string<i8>>::c_str(path)
                );
            }
            VectorStringAllocator::insert_with_last_string_ptr___wrap_iter_2(
                &raw mut (*this).import_files,
                __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(
                    &raw mut (*this).import_files,
                )),
                VectorStringAllocator::begin(files),
                VectorStringAllocator::end(files),
            );
        }
        // Spread big directories over the workers in a reproducible order that
        // does not put all the slow tests of one directory on one worker.
        let mut rng = Random::new((*this).config.seed);
        let mut i = VectorStringAllocator::size(&raw const (*this).import_files);
        while i > 1 {
            swap(
                VectorStringAllocator::index(&raw mut (*this).import_files, i - 1),
                VectorStringAllocator::index(&raw mut (*this).import_files, Random::index(&raw mut rng, i)),
            );
            i -= 1;
        }
    }

    /// Records a fatal problem and stops the session.
    pub unsafe fn fail(this: *mut Self, message: *const basic_string<i8>) {
        {
            rt::object!(lock = scoped_lock::construct(&raw mut (*this).failure_mutex));
            if <basic_string<i8>>::empty(&raw const (*this).failure) {
                <basic_string<i8>>::assign_str_str_2(&raw mut (*this).failure, message);
            }
        }
        AtomicBaseBool::store(&raw mut (*this).failed.base, true, MEMORY_ORDER_SEQ_CST);
        Self::request_stop(this);
    }

    /// True if the amplify step may run for this signature now (reserves it).
    pub unsafe fn claim_amplify(this: *mut Self, signature: *const CrashSignature) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).crash_mutex));
        let info = MapSignatureInfo::index(&raw mut (*this).crash_signatures, &raw const (*signature).hash);
        if eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
            (*this).amplifier,
            std::ptr::null_mut::<rt::c_void>(),
        ) || (*info).amplify >= {
            let object = (*this).amplifier.arrow() as *const AmplifyStrategy;
            ((**(object as *const *const AmplifyStrategyVtable)).per_signature)(object)
        } {
            return false;
        }
        (*info).amplify = (*info).amplify.wrapping_add(1);
        true
    }

    pub unsafe fn register_crash(
        this: *mut Self,
        source_hash: usize,
        signature: *const CrashSignature,
    ) -> CrashDecision {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).crash_mutex));
        let mut decision = CrashDecision::new();
        let info = MapSignatureInfo::index(&raw mut (*this).crash_signatures, &raw const (*signature).hash);
        if (*info).count == 0 {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*info).text, &raw const (*signature).text);
            (*info).first_seen_sec = wall_clock_now_ms().wrapping_sub((*this).start_ms) as f64 / 1000.0;
            AtomicUsize::assign(
                &raw mut (*this).stats.crash_signatures,
                MapSignatureInfo::size(&raw const (*this).crash_signatures),
            );
        }
        (*info).count = (*info).count.wrapping_add(1);
        decision.signature_count = (*info).count;
        decision.new_source = UnorderedSetUsize::insert_x(&raw mut (*this).crash_hashes, &raw const source_hash).second;
        decision.save = decision.new_source && (*info).saved < (*this).config.max_crashes_per_signature;
        decision.minimize = decision.save && (*info).minimized < (*this).config.minimize_crashes_per_signature;
        // Reserve the slots now so that concurrent crashes of the same signature
        // do not all get saved/minimized; record_crash_outcome corrects the counts.
        if decision.save {
            (*info).saved = (*info).saved.wrapping_add(1);
        }
        if decision.minimize {
            (*info).minimized = (*info).minimized.wrapping_add(1);
        }
        decision
    }

    pub unsafe fn record_crash_outcome(
        this: *mut Self,
        signature: *const CrashSignature,
        saved: bool,
        minimized: bool,
        reproduced: bool,
        path: *const basic_string<i8>,
    ) {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).crash_mutex));
        let info = MapSignatureInfo::index(&raw mut (*this).crash_signatures, &raw const (*signature).hash);
        // register_crash reserved a save slot and a minimize slot; give back the
        // minimize slot if the minimization did not happen or failed, so the
        // next crash of this signature gets a chance.
        if saved && !minimized && (*info).minimized > 0 {
            (*info).minimized = (*info).minimized.wrapping_sub(1);
        }
        if reproduced {
            (*info).reproduced = (*info).reproduced.wrapping_add(1);
        }
        if saved && <basic_string<i8>>::empty(&raw const (*info).first_path) {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*info).first_path, path);
        }
        Self::write_signature_summary(this);
    }

    /// Rewrites DIR/crashes/signatures.txt.
    /// Called with crash_mutex held.
    pub unsafe fn write_signature_summary(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            text = <basic_string<i8>>::construct_with_s(
                c"# signature | crashes | saved | minimized | reproduced | first seen (s) | first file\n".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let mut begin = MapSignatureInfo::begin(&raw mut (*this).crash_signatures);
        let end = MapSignatureInfo::end(&raw mut (*this).crash_signatures);
        while ne::<usize, SignatureInfo, TreeNodeSignatureInfo>(begin, end) {
            let parts = __map_iterator::<TreeIteratorSignatureInfo>::deref(&raw const begin)
                as *const pair<usize, SignatureInfo>;
            let info = &raw const (*parts).second;
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"%s | %d | %d | %d | %d | %.0f | %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(&raw const (*info).text),
                        (*info).count,
                        (*info).saved,
                        (*info).minimized,
                        (*info).reproduced,
                        (*info).first_seen_sec,
                        <basic_string<i8>>::c_str(&raw const (*info).first_path)
                    ),
                );
                <basic_string<i8>>::add_assign(text, t.live());
            }
            __map_iterator::<TreeIteratorSignatureInfo>::inc(&raw mut begin);
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const (*this).config.out_dir, c"/crashes/signatures.txt".as_ptr());
            !write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(text), error)
        } {
            redline_warn!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
        }
    }

    pub unsafe fn save_corpus_program(this: *mut Self, program: *const Program) -> bool {
        let lineage = Program::lineage(program);
        rt::object!(basic_string<i8>, header = string_printf(c"// redline corpus #%u | origin %s | parent #%u +%d | generation %d | %zu new edges | %zu nodes | worker %d%s%s\n".as_ptr(), rt::va!((*program).id, <basic_string<i8>>::c_str(&raw const (*lineage).origin), (*lineage).parent_id, (*lineage).chain, (*lineage).generation, VectorU32Allocator::size(&raw const (*program).edges), Program::node_count(program), (*lineage).worker, if <basic_string<i8>>::empty(&raw const (*lineage).detail) { rt::EMPTY.as_ptr() } else { c" | ".as_ptr() }, <basic_string<i8>>::c_str(&raw const (*lineage).detail))));
        rt::object!(
            basic_string<i8>,
            path = string_printf(
                c"%s/corpus/%06u.js".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*this).config.out_dir), (*program).id)
            )
        );
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, basic_string<i8>);
            add(t.p(), header, Program::source(program));
            !write_string_to_file(path, <basic_string<i8>>::to_string_view(t.live()), error)
        } {
            redline_warn!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
        true
    }

    pub unsafe fn log_event(this: *mut Self, event: *const JsonObject) {
        // Every event carries the session time so logs of different runs can be
        // aligned.
        rt::object!(stamped = JsonObject::construct());
        JsonObject::add_f64(
            stamped,
            basic_string_view::<i8, CharTraitsI8> { __data: c"t".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            wall_clock_now_ms().wrapping_sub((*this).start_ms) as f64 / 1000.0,
        );
        rt::object!(basic_string<i8>, line = JsonObject::to_string(stamped));
        rt::object!(basic_string<i8>, body = JsonObject::to_string(event));
        // {"t":1.5} + {"event":...} -> {"t":1.5,"event":...}
        <basic_string<i8>>::pop_back(line);
        <basic_string<i8>>::add_assign_i8(line, b',' as i8);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), body, 1, usize::MAX);
            <basic_string<i8>>::add_assign(line, t.live());
        }
        JsonlWriter::write_line(&raw mut (*this).events, <basic_string<i8>>::to_string_view(line));
    }

    pub unsafe fn should_stop(this: *const Self) -> bool {
        if Self::stop_requested(this) {
            return true;
        }
        if (*this).config.duration_sec > 0.0
            && wall_clock_now_ms().wrapping_sub((*this).start_ms) as f64 / 1000.0 >= (*this).config.duration_sec
        {
            return true;
        }
        if (*this).config.max_execs > 0
            && AtomicBaseUsize::load(&raw const (*this).stats.executions.base.base, MEMORY_ORDER_SEQ_CST)
                >= (*this).config.max_execs
        {
            return true;
        }
        false
    }

    /// One line summarizing the session so far.
    pub unsafe fn status_line(ret: *mut basic_string<i8>, this: *const Self) {
        let elapsed_ms = wall_clock_now_ms().wrapping_sub((*this).start_ms);
        let elapsed_s: f64 = rt::max(0.001f64, elapsed_ms as f64 / 1000.0);
        let execs = AtomicBaseUsize::load(&raw const (*this).stats.executions.base.base, MEMORY_ORDER_SEQ_CST);
        let fuzz = AtomicBaseUsize::load(&raw const (*this).stats.fuzz_executions.base.base, MEMORY_ORDER_SEQ_CST);
        let produced =
            fuzz.wrapping_add(AtomicBaseUsize::load(&raw const (*this).stats.invalid.base.base, MEMORY_ORDER_SEQ_CST));
        let exec_share = percent(
            AtomicBaseUsize::load(&raw const (*this).stats.exec_time_us.base.base, MEMORY_ORDER_SEQ_CST),
            rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul((*this).config.jobs as usize),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            string_printf(ret, c"%s | execs %llu (%.0f/s) | cov %.3f%% (%u edges)%s | corpus %zu | ok %.1f%% fail %.1f%% timeout %.1f%% | invalid %.2f%% noop %llu | crashes %llu (%llu sigs, %llu repro) | cands %llu flaky %llu | min %llu tests (%.1f%% of execs, %.1f%% of time) | exec %.0f%% busy | avg exec %.1f ms | avg nodes %.0f (corpus %.0f)".as_ptr(), rt::va!(<basic_string<i8>>::c_str({
                format_duration(t.p(), elapsed_ms / 1000);
                t.live()
            }), execs as u64, execs as f64 / elapsed_s, 100.0 * SharedCoverage::coverage_fraction(&raw const (*this).coverage), SharedCoverage::found_edges(&raw const (*this).coverage), <basic_string<i8>>::c_str({
                Self::coverage_status(t_2.p(), this);
                t_2.live()
            }), Corpus::size((*this).corpus.arrow()), percent(AtomicBaseUsize::load(&raw const (*this).stats.succeeded.base.base, MEMORY_ORDER_SEQ_CST), fuzz), percent(AtomicBaseUsize::load(&raw const (*this).stats.failed.base.base, MEMORY_ORDER_SEQ_CST), fuzz), percent(AtomicBaseUsize::load(&raw const (*this).stats.timed_out.base.base, MEMORY_ORDER_SEQ_CST), fuzz), percent(AtomicBaseUsize::load(&raw const (*this).stats.invalid.base.base, MEMORY_ORDER_SEQ_CST), produced), AtomicBaseUsize::load(&raw const (*this).stats.noop.base.base, MEMORY_ORDER_SEQ_CST) as u64, AtomicBaseUsize::load(&raw const (*this).stats.crashed.base.base, MEMORY_ORDER_SEQ_CST) as u64, AtomicBaseUsize::load(&raw const (*this).stats.crash_signatures.base.base, MEMORY_ORDER_SEQ_CST) as u64, (AtomicBaseUsize::load(&raw const (*this).stats.crashes_reproduced.base.base, MEMORY_ORDER_SEQ_CST) as u64).wrapping_add(AtomicBaseUsize::load(&raw const (*this).stats.crashes_state_dependent.base.base, MEMORY_ORDER_SEQ_CST) as u64), AtomicBaseUsize::load(&raw const (*this).stats.candidates.base.base, MEMORY_ORDER_SEQ_CST) as u64, AtomicBaseUsize::load(&raw const (*this).stats.flaky.base.base, MEMORY_ORDER_SEQ_CST) as u64, AtomicBaseUsize::load(&raw const (*this).stats.minimizer_tests.base.base, MEMORY_ORDER_SEQ_CST) as u64, percent(AtomicBaseUsize::load(&raw const (*this).stats.minimizer_tests.base.base, MEMORY_ORDER_SEQ_CST), execs), percent(AtomicBaseUsize::load(&raw const (*this).stats.minimizer_time_us.base.base, MEMORY_ORDER_SEQ_CST), rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul((*this).config.jobs as usize)), exec_share, if execs == 0 { 0.0f64 } else { AtomicBaseUsize::load(&raw const (*this).stats.exec_time_us.base.base, MEMORY_ORDER_SEQ_CST) as f64 / 1000.0 / execs as f64 }, if fuzz == 0 { 0.0f64 } else { AtomicBaseUsize::load(&raw const (*this).stats.fuzz_nodes.base.base, MEMORY_ORDER_SEQ_CST) as f64 / fuzz as f64 }, if AtomicBaseUsize::load(&raw const (*this).stats.corpus_added.base.base, MEMORY_ORDER_SEQ_CST) == 0 { 0.0f64 } else { AtomicBaseUsize::load(&raw const (*this).stats.corpus_nodes.base.base, MEMORY_ORDER_SEQ_CST) as f64 / AtomicBaseUsize::load(&raw const (*this).stats.corpus_added.base.base, MEMORY_ORDER_SEQ_CST) as f64 }));
        }
        let _line = rt::guard(ret);
        core::mem::forget(_line);
    }

    /// The per-component tables (mutators, reducers, scheduler, generators).
    pub unsafe fn component_tables(ret: *mut basic_string<i8>, this: *const Self, include_generators: bool) {
        {
            rt::temp!(t, VectorComponent);
            format_stats_table(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutators".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    MutatorSet::components(t.p(), (*this).mutators.arrow());
                    t.live()
                },
            );
        }
        let _out = rt::guard(ret);
        {
            rt::temp!(t, VectorComponent);
            rt::temp!(t_2, basic_string<i8>);
            format_stats_table(
                t_2.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reducers".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    Minimizer::components(t.p(), (*this).minimizer.arrow());
                    t.live()
                },
            );
            <basic_string<i8>>::add_assign(ret, t_2.live());
        }
        rt::local!(enabled, [bool; NUM_STAGES as usize]);
        for i in 0..NUM_STAGES {
            *(enabled as *mut bool).offset(i as isize) =
                (*(&raw const (*this).config.stages as *const StageOptions).offset(i as isize)).stats;
        }
        {
            rt::temp!(t, basic_string<i8>);
            StageTable::format(t.p(), &raw const (*this).stages, enabled as *const bool);
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        {
            let mut t = rt::room!([*const Component; 1]);
            rt::temp!(t_2, VectorComponent);
            rt::temp!(t_3, basic_string<i8>);
            format_stats_table(
                t_3.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"seeds".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorComponent::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*const Component> {
                            __begin: {
                                t = [Corpus::seed_stats((*this).corpus.arrow())];
                                &raw const t
                            } as *const *const Component,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
            <basic_string<i8>>::add_assign(ret, t_3.live());
        }
        if include_generators {
            {
                rt::temp!(t, VectorComponent);
                rt::temp!(t_2, basic_string<i8>);
                format_stats_table(
                    t_2.p(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        GeneratorSet::components(t.p(), (*this).generators.arrow());
                        t.live()
                    },
                );
                <basic_string<i8>>::add_assign(ret, t_2.live());
            }
        }
        core::mem::forget(_out);
    }

    pub unsafe fn write_stats_event(this: *mut Self) {
        rt::object!(event = JsonObject::construct());
        JsonObject::add_str(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"event".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            c"stats".as_ptr(),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"executions".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.executions.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fuzz_executions".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.fuzz_executions.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"succeeded".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                AtomicBaseUsize::load(&raw const (*this).stats.succeeded.base.base, MEMORY_ORDER_SEQ_CST),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"failed".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.failed.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"timed_out".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                AtomicBaseUsize::load(&raw const (*this).stats.timed_out.base.base, MEMORY_ORDER_SEQ_CST),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crashed".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crashed.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"invalid".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                AtomicBaseUsize::load(&raw const (*this).stats.invalid.base.base, MEMORY_ORDER_SEQ_CST),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"noop".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.noop.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"candidates".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                AtomicBaseUsize::load(&raw const (*this).stats.candidates.base.base, MEMORY_ORDER_SEQ_CST),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"flaky".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.flaky.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"corpus".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            Corpus::size((*this).corpus.arrow()),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"corpus_added".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.corpus_added.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_f64(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"coverage".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::coverage_fraction(&raw const (*this).coverage),
        );
        JsonObject::add_u32(
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"found_edges".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::found_edges(&raw const (*this).coverage),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"num_edges".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::num_edges(&raw const (*this).coverage),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"suppressed_flaky_edges".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::suppressed_flaky_edges(&raw const (*this).coverage),
        );
        Self::add_coverage_stats(this, event);
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"unique_crashes".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.unique_crashes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"duplicate_crashes".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.duplicate_crashes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"harvested_crashes".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.harvested_crashes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_signatures".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crash_signatures.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crashes_reproduced".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crashes_reproduced.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crashes_state_dependent".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crashes_state_dependent.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crashes_amplified".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crashes_amplified.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"amplify_processes".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.amplify_processes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crashes_bundled".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crashes_bundled.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"bundle_processes".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.bundle_processes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_replay_executions".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.crash_replay_executions.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"imports_total".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.imports_total.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"imports_added".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.imports_added.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"imports_failed".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.imports_failed.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"imports_redundant".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.imports_redundant.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer_tests".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.minimizer_tests.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer_time_us".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.minimizer_time_us.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer_nodes_removed".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.minimizer_nodes_removed.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer_rejected".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.minimizer_rejected.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rerun_executions".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.rerun_executions.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"explore_executions".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.explore_executions.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"explore_applied".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.explore_applied.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"explore_timeouts".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.explore_timeouts.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"exec_time_us".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.exec_time_us.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fuzz_nodes".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.fuzz_nodes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"corpus_nodes".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.corpus_nodes.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"mutation_time_us".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.mutation_time_us.base.base, MEMORY_ORDER_SEQ_CST),
        );
        JsonObject::add_usize(
            event,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"infrastructure_failures".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            AtomicBaseUsize::load(&raw const (*this).stats.infrastructure_failures.base.base, MEMORY_ORDER_SEQ_CST),
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stages".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    StageTable::to_json(t.p(), &raw const (*this).stages);
                    t.live()
                }),
            );
        }
        Self::log_event(this, event);
    }

    /// Saves the programs of a stage that matched its capture rule (see
    /// engine/stages.h) under out_dir/captures/<stage>/. Returns false once
    /// the rule's cap is reached.
    pub unsafe fn write_capture(
        this: *mut Self,
        stage: Stage,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, CharTraitsI8>,
        parent: *const Program,
        child: *const basic_string<i8>,
        details: *const JsonObject,
        worker: i32,
    ) -> bool {
        let rule = &raw const (*FuzzConfig::stage(&raw mut (*this).config, stage)).capture;
        let index = AtomicBaseTrue::<usize>::fetch_add(
            (&raw mut (*this).captures as *mut AtomicUsize).offset(stage as isize) as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_RELAXED,
        );
        if index >= (*rule).max as usize {
            return false;
        }
        let mut dir = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_string(t.p(), &raw const (*this).config.out_dir, c"/captures/".as_ptr());
            add_move_move(&raw mut dir, t.live(), {
                <basic_string<i8>>::construct_with_t(t_2.p(), stage_name(stage), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        let _dir = rt::guard(&raw mut dir);
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !make_directories(&raw const dir, error) {
            redline_warn!(LOG.p() as *const i8, c"capture: %s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
        rt::object!(
            basic_string<i8>,
            base = string_printf(
                c"%s/%04llu-%.*s%s%.*s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(&raw const dir),
                    index as u64,
                    capture_trigger_name(trigger).size() as i32,
                    capture_trigger_name(trigger).data(),
                    if mutator.empty() { rt::EMPTY.as_ptr() } else { c"-".as_ptr() },
                    mutator.size() as i32,
                    mutator.data()
                )
            )
        );
        if !parent.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), base, c".parent.js".as_ptr());
                write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(Program::source(parent)), error);
            }
        }
        if !<basic_string<i8>>::empty(child) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), base, c".child.js".as_ptr());
                write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(child), error);
            }
        }
        rt::object!(sidecar = JsonObject::construct());
        JsonObject::add(
            JsonObject::add(
                sidecar,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stage".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                stage_name(stage),
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"trigger".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            capture_trigger_name(trigger),
        );
        JsonObject::add_i32(
            JsonObject::add(
                sidecar,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutator".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                mutator,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"worker".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            worker,
        );
        JsonObject::add_f64(
            sidecar,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"elapsed_sec".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            wall_clock_now_ms().wrapping_sub((*this).start_ms) as f64 / 1000.0,
        );
        if !parent.is_null() {
            JsonObject::add(
                JsonObject::add_u32(
                    sidecar,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parent_id".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    (*parent).id,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parent_origin".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(parent)).origin),
            );
            JsonObject::add(
                sidecar,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parent_detail".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(parent)).detail),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                sidecar,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"details".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), details);
                    t.live()
                }),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_str_string(t.p(), base, c".json".as_ptr());
            write_string_to_file(
                t.live(),
                <basic_string<i8>>::to_string_view({
                    add_move_str(
                        t_3.p(),
                        {
                            JsonObject::to_string(t_2.p(), sidecar);
                            t_2.live()
                        },
                        c"\n".as_ptr(),
                    );
                    t_3.live()
                }),
                error,
            );
        }
        if index + 1 == (*rule).max as usize {
            log(
                LogLevel::Info,
                LOG.p() as *const i8,
                c"capture: %s reached its cap of %d, no more files for this stage".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const dir), (*rule).max),
            );
        }
        true
    }

    /// Minimizes with the configured reducer order (stages.minimize.reducers).
    pub unsafe fn minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        if VectorReducerPtrAllocator::empty(&raw const (*this).minimizer_reducers) {
            return Minimizer::minimize_with_options((*this).minimizer.arrow(), tree, oracle, checker, options);
        }
        Minimizer::minimize_with_with_options(
            (*this).minimizer.arrow(),
            &raw const (*this).minimizer_reducers,
            tree,
            oracle,
            checker,
            options,
        )
    }

    /// Runs the session until a stop condition (duration, max_execs, stop
    /// request) is met. Returns a process exit code.
    pub unsafe fn run(this: *mut Self) -> i32 {
        (*this).start_ms = wall_clock_now_ms();
        {
            rt::object!(event = JsonObject::construct());
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"start".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"config".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig::to_json(t.p(), &raw const (*this).config, FuzzConfigDetail::Compact);
                        t.live()
                    }),
                );
            }
            // The strategies as built, with every parameter filled in.
            rt::object!(selectors = JsonObject::construct());
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    selectors,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"seeds".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        effective_selector::<Program, *const Program>(t.p(), Corpus::seeds((*this).corpus.arrow()));
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    selectors,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"partners".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        effective_selector::<Program, *const Program>(t.p(), Corpus::partners((*this).corpus.arrow()));
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    selectors,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutators".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        effective_selector::<Mutator, *mut Mutator>(
                            t.p(),
                            MutatorSet::selector((*this).mutators.arrow()),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    selectors,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        effective_selector::<Generator, *mut Generator>(
                            t.p(),
                            GeneratorSet::selector((*this).generators.arrow()),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"selectors".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), selectors);
                        t.live()
                    }),
                );
            }
            JsonObject::add_usize(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"imports".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                VectorStringAllocator::size(&raw const (*this).import_files),
            );
            JsonObject::add_u32(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"num_edges".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::num_edges(&raw const (*this).coverage),
            );
            JsonObject::add_str(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"coverage_mode".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                if (*this).geometry.counters { c"counters".as_ptr() } else { c"bits".as_ptr() },
            );
            if (*this).geometry.counters {
                JsonObject::add_u32(
                    JsonObject::add_u32(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"watched_edges".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        (*this).geometry.watched,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"optimized_features".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*this).geometry.optimized_count,
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"target_edges".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    if !eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
                        (*this).feature_weights,
                        std::ptr::null_mut::<rt::c_void>(),
                    ) {
                        VectorU32Allocator::size(FeatureWeights::target_edges((*this).feature_weights.arrow()))
                    } else {
                        0
                    },
                );
                JsonObject::add_u32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"focus_edges".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    if !eq_unique_ptr::<FeatureWeights, default_delete<FeatureWeights>>(
                        (*this).feature_weights,
                        std::ptr::null_mut::<rt::c_void>(),
                    ) {
                        FeatureWeights::focus_edges((*this).feature_weights.arrow())
                    } else {
                        0
                    },
                );
            } else if (*this).geometry.optimized_count != 0 {
                JsonObject::add_u32(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"optimized_features".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*this).geometry.optimized_count,
                );
            }
            Self::log_event(this, event);
        }
        log(LogLevel::Info, LOG.p() as *const i8, c"session: %d worker(s), seed %llu, %u edges in target, %zu file(s) to import, seeds %.*s, partners %.*s, mutators %.*s, generators %.*s, output %s".as_ptr(), rt::va!((*this).config.jobs, (*this).config.seed as u64, SharedCoverage::num_edges(&raw const (*this).coverage), VectorStringAllocator::size(&raw const (*this).import_files), ({
            let object = Corpus::seeds((*this).corpus.arrow());
            ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
        }).size() as i32, ({
            let object = Corpus::seeds((*this).corpus.arrow());
            ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
        }).data(), ({
            let object = Corpus::partners((*this).corpus.arrow());
            ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
        }).size() as i32, ({
            let object = Corpus::partners((*this).corpus.arrow());
            ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
        }).data(), ({
            let object = MutatorSet::selector((*this).mutators.arrow()) as *const Selector<Mutator>;
            ((**(object as *const *const Selector_2<Mutator>)).name)(object)
        }).size() as i32, ({
            let object = MutatorSet::selector((*this).mutators.arrow()) as *const Selector<Mutator>;
            ((**(object as *const *const Selector_2<Mutator>)).name)(object)
        }).data(), ({
            let object = GeneratorSet::selector((*this).generators.arrow()) as *const Selector<Generator>;
            ((**(object as *const *const Selector_2<Generator>)).name)(object)
        }).size() as i32, ({
            let object = GeneratorSet::selector((*this).generators.arrow()) as *const Selector<Generator>;
            ((**(object as *const *const Selector_2<Generator>)).name)(object)
        }).data(), <basic_string<i8>>::c_str(&raw const (*this).config.out_dir)));
        for worker in
            rt::each(VectorWorker::begin(&raw mut (*this).workers).__i, VectorWorker::end(&raw mut (*this).workers).__i)
        {
            Worker::launch((*worker).arrow());
        }
        let mut last_stats_ms = (*this).start_ms;
        let mut last_corpus: usize = 0;
        let mut intervals: i32 = 0;
        let mut import_reported = VectorStringAllocator::empty(&raw const (*this).import_files);
        while !Self::should_stop(this) {
            sleep_for::<1000, 1000, 1000000, 1000000>(DurationI64Milli::from_i32(200));
            let now = wall_clock_now_ms();
            if !import_reported
                && AtomicBaseI32::load(&raw const (*this).workers_importing.base.base, MEMORY_ORDER_SEQ_CST) == 0
                && AtomicBaseUsize::load(&raw const (*this).next_import.base.base, MEMORY_ORDER_SEQ_CST)
                    >= VectorStringAllocator::size(&raw const (*this).import_files)
            {
                import_reported = true;
                log(
                    LogLevel::Info,
                    LOG.p() as *const i8,
                    c"import done: %llu files, %llu added, %llu redundant, %llu failed; coverage %.3f%%, corpus %zu"
                        .as_ptr(),
                    rt::va!(
                        AtomicBaseUsize::load(&raw const (*this).stats.imports_total.base.base, MEMORY_ORDER_SEQ_CST)
                            as u64,
                        AtomicBaseUsize::load(&raw const (*this).stats.imports_added.base.base, MEMORY_ORDER_SEQ_CST)
                            as u64,
                        AtomicBaseUsize::load(
                            &raw const (*this).stats.imports_redundant.base.base,
                            MEMORY_ORDER_SEQ_CST
                        ) as u64,
                        AtomicBaseUsize::load(&raw const (*this).stats.imports_failed.base.base, MEMORY_ORDER_SEQ_CST)
                            as u64,
                        100.0 * SharedCoverage::coverage_fraction(&raw const (*this).coverage),
                        Corpus::size((*this).corpus.arrow())
                    ),
                );
                rt::object!(event = JsonObject::construct());
                JsonObject::add_usize(
                    JsonObject::add_str(
                        event,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"event".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"import_done".as_ptr(),
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"total".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    AtomicBaseUsize::load(&raw const (*this).stats.imports_total.base.base, MEMORY_ORDER_SEQ_CST),
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"added".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    AtomicBaseUsize::load(&raw const (*this).stats.imports_added.base.base, MEMORY_ORDER_SEQ_CST),
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"redundant".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    AtomicBaseUsize::load(&raw const (*this).stats.imports_redundant.base.base, MEMORY_ORDER_SEQ_CST),
                );
                JsonObject::add_usize(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"failed".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    AtomicBaseUsize::load(&raw const (*this).stats.imports_failed.base.base, MEMORY_ORDER_SEQ_CST),
                );
                JsonObject::add_f64(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"coverage".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    SharedCoverage::coverage_fraction(&raw const (*this).coverage),
                );
                Self::log_event(this, event);
            }
            if (*this).config.stats_interval_sec > 0.0
                && now.wrapping_sub(last_stats_ms) as f64 / 1000.0 >= (*this).config.stats_interval_sec
            {
                last_stats_ms = now;
                intervals = intervals.wrapping_add(1);
                Self::write_stats_event(this);
                if !(*this).config.quiet {
                    let corpus_size = Corpus::size((*this).corpus.arrow());
                    {
                        rt::temp!(t, basic_string<i8>);
                        log(
                            LogLevel::Info,
                            LOG.p() as *const i8,
                            c"%s (+%zu)".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::c_str({
                                    Self::status_line(t.p(), this);
                                    t.live()
                                }),
                                corpus_size.wrapping_sub(last_corpus)
                            ),
                        );
                    }
                    last_corpus = corpus_size;
                    if (*this).config.component_stats {
                        {
                            rt::temp!(t, basic_string<i8>);
                            Self::component_tables(t.p(), this, intervals % 10 == 0);
                            fputs(<basic_string<i8>>::c_str(t.live()), *stderr.p());
                        }
                    }
                }
            }
        }
        AtomicBaseBool::store(&raw mut (*this).stop.base, true, MEMORY_ORDER_SEQ_CST);
        for worker in
            rt::each(VectorWorker::begin(&raw mut (*this).workers).__i, VectorWorker::end(&raw mut (*this).workers).__i)
        {
            Worker::join((*worker).arrow());
        }
        Self::write_stats_event(this);
        {
            rt::object!(event = JsonObject::construct());
            JsonObject::add_str(
                JsonObject::add_str(
                    event,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"event".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"end".as_ptr(),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reason".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                if AtomicBaseBool::load(&raw const (*this).failed.base, MEMORY_ORDER_SEQ_CST) {
                    c"failure".as_ptr()
                } else {
                    c"stop".as_ptr()
                },
            );
            JsonObject::add_f64(
                event,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"elapsed_sec".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                wall_clock_now_ms().wrapping_sub((*this).start_ms) as f64 / 1000.0,
            );
            Self::log_event(this, event);
        }
        JsonlWriter::flush(&raw mut (*this).events);
        {
            rt::temp!(t, basic_string<i8>);
            log(
                LogLevel::Info,
                LOG.p() as *const i8,
                c"final: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Self::status_line(t.p(), this);
                    t.live()
                })),
            );
        }
        if (*this).config.component_stats {
            {
                rt::temp!(t, basic_string<i8>);
                Self::component_tables(t.p(), this, true);
                fputs(<basic_string<i8>>::c_str(t.live()), *stderr.p());
            }
        }
        if AtomicBaseBool::load(&raw const (*this).failed.base, MEMORY_ORDER_SEQ_CST) {
            redline_error!(LOG.p() as *const i8, c"%s".as_ptr(), <basic_string<i8>>::c_str(&raw const (*this).failure));
            return 1;
        }
        0
    }
}
