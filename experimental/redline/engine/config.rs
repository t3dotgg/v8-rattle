// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/config.cc, experimental/redline/engine/config.h

use crate::experimental::redline::base::file_util::{read_file_to_string, redline_data_dir};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    SelectionConfig, Selector, SelectorRegistry, Selector_2, join_names, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::feature_weights::FeatureWeightsParams;
use crate::experimental::redline::engine::stages;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategy, amplify_strategies, create_amplify_strategy};
use crate::experimental::redline::engine::d8_flags::{D8FlagProfile, parse_d8_flag_profile};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::engine::stages::{CaptureRule, NUM_STAGES, Stage, StageOptions, parse_stage};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::imports::{__errno_location, access, getenv, strerror, strtod};
use crate::lib::algorithm::{find, find_ptr___wrap_iter_4};
use crate::lib::ctype::isspace;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    UniquePtrGeneratorSelector, UniquePtrGeneratorSet, UniquePtrMutatorSelector, UniquePtrMutatorSet,
    UniquePtrProgramSelector, allocator, default_delete, eq_unique_ptr,
};
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_string, basic_string, eq, eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{PairStringBasicStringConstF64, PairStringBasicStringJsonValue};
use crate::lib::vector::{
    VectorAmplifyStrategyInfo, VectorJsonValue, VectorParamSpec, VectorReducerUniquePtrAllocator,
    VectorStringAllocator, VectorStringPairAllocatorF64, VectorStringPairAllocatorJsonValue,
    VectorStringPairAllocatorString, VectorStringViewAllocator,
};

/// Everything a fuzzing session is parameterized by. Four layers, later
/// ones win: built-in defaults, the preset (--preset), the JSON given with
/// --config, and the command line. The effective configuration is written
/// to the event log so that a run can be reproduced.
///
/// JSON keys mirror the field names below (snake_case). The selection
/// strategies are configured under "selection" (see SelectionSettings); the
/// older top-level keys "scheduler", "mutators" and "generators" are still
/// accepted as shorthands for them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzConfig {
    /// --- target -------------------------------------------------------------
    pub target: TargetOptions,
    /// JS prepended to every execution (not mutated)
    pub prelude: basic_string<i8>,
    /// "default", "none" or the file it came from
    pub prelude_source: basic_string<i8>,
    /// Flags for the in-process V8 (syntax oracle). Must accept everything the
    /// target accepts: natives syntax and staged language features.
    pub v8_flags: basic_string<i8>,
    /// Parse every mutant and every minimizer probe with the in-process V8
    /// before executing it, so that syntactically invalid programs never
    /// reach the target and are counted as `invalid` per mutator. Off by
    /// default: the mutators produce 0.02% invalid programs and the minimizer
    /// 0.04% invalid probes, while the parse costs as much worker CPU as the
    /// mutation itself. Without it, an invalid program fails in the target
    /// (a syntax_error at parse time, as cheap as the check) and is counted
    /// as `invalid` from the target's error message.
    pub syntax_check: bool,
    /// --- session ------------------------------------------------------------
    pub jobs: i32,
    /// 0: derived from the clock
    pub seed: usize,
    pub out_dir: basic_string<i8>,
    /// .js files or directories
    pub imports: VectorStringAllocator,
    /// base for load("...") paths (default: cwd)
    pub import_root: basic_string<i8>,
    /// 0: until interrupted
    pub duration_sec: f64,
    /// 0: unlimited
    pub max_execs: usize,
    pub stats_interval_sec: f64,
    /// per-mutator/generator tables with the stats
    pub component_stats: bool,
    pub save_corpus: bool,
    /// no periodic stats on stderr
    pub quiet: bool,
    /// Enumerate the target's globals at startup
    /// (Environment::introspection_script)
    /// ...
    pub introspect: bool,
    /// ... giving the script this long; it walks every builtin.
    pub introspect_timeout_ms: f64,
    /// --- policy -------------------------------------------------------------
    /// Mutations applied in a row to one parent, each executed (Fuzzilli's
    /// numConsecutiveMutations); the chain continues from the child only if
    /// it ran successfully.
    pub consecutive_mutations: i32,
    /// Sub-mutations per mutator application. 0: drawn uniformly from
    /// 1..Mutator::max_simultaneous() (7 for in-place and splice mutators, 3
    /// for code generation, 1 for runtime-assisted and whole-program ones),
    /// like Fuzzilli's BaseInstructionMutator. N > 0: exactly N.
    pub mutation_rounds: i32,
    /// Determinism check (Fuzzilli's processMaybeInteresting): a candidate is
    /// re-executed at least min_reruns times and until the set of its new
    /// edges that survived every re-execution did not change for
    /// min_stable_reruns re-executions in a row; edges that disappear are
    /// dropped. A candidate that has not converged after max_reruns is
    /// discarded.
    pub min_reruns: i32,
    pub min_stable_reruns: i32,
    pub max_reruns: i32,
    /// Edges that failed the determinism check this many times are treated as
    /// seen forever (they only cost re-runs). They are not counted as found.
    pub flaky_threshold: i32,
    /// Prepend fresh value declarations to the parent of every mutation chain
    /// (prefix stage): between prefix_min_values and
    /// prefix_min_values + prefix_extra_values of them (Fuzzilli: 10-15).
    pub value_prefix: bool,
    pub prefix_min_values: i32,
    pub prefix_extra_values: i32,
    /// Also prefix the empty program when a chain starts from scratch, like
    /// Fuzzilli's GenerativeEngine (buildPrefix() before build()). Then the
    /// first generators of a new program have values to use.
    pub prefix_from_scratch: bool,
    /// A chain from the empty program uses only the CodeGen mutator until
    /// this many of its links ran without an error (min 1). Then a new
    /// program gets several rounds of generated code, like the 10
    /// instructions of Fuzzilli's GenerativeEngine.
    pub scratch_codegen_links: i32,
    pub minimize: bool,
    /// Minimizer probes run with a timeout derived from the execution time of
    /// the program being reduced:
    ///   clamp(probe_timeout_factor * exec_time + probe_timeout_extra_ms,
    ///         probe_timeout_min_ms, timeout_ms)
    /// Generous enough for JIT-tier variance, short enough that a probe which
    /// turned a terminating loop into an endless one is cheap.
    pub probe_timeout_factor: f64,
    pub probe_timeout_extra_ms: f64,
    pub probe_timeout_min_ms: f64,
    /// A minimized program must still qualify (reach its edges, or crash the
    /// same way) in one of this many re-executions; otherwise the unminimized
    /// program is kept. More than one because the target's own
    /// non-determinism (concurrent GC, compilation) occasionally hides an edge.
    pub verify_attempts: i32,
    pub minimize_crashes: bool,
    pub minimize_imports: bool,
    /// Keep imported programs that run successfully even without new edges.
    pub import_all: bool,
    /// Programs generated from scratch when there is nothing to import.
    pub initial_programs: i32,
    /// The "init" block of the configuration (DESIGN.md 5.1) sets the import
    /// fields above. The "accept" block names the Accept criterion (5.5);
    /// `new-edges` is the only one today.
    pub accept_strategy: basic_string<i8>,
    /// The "amplify" block (DESIGN.md 5.8): the strategy that searches extra
    /// d8 flags for a crash that does not reproduce in a fresh target, and its
    /// params as JSON text (engine/amplifier.h). "none" turns the step off.
    pub amplify_strategy: basic_string<i8>,
    pub amplify_params: basic_string<i8>,
    /// The "coverage" block: coverage counters and change-based fuzzing
    /// (exec/coverage.h, corpus/feature_weights.h). They need a d8 built with
    /// sanitizer_coverage_flags="inline-8bit-counters,pc-table". `targets_file`
    /// is a file of tools/change_targets.py (empty: no targets).
    pub targets_file: basic_string<i8>,
    pub watch_optimized: bool,
    /// Change-based fuzzing: use the focus of the targets file
    /// (corpus/feature_weights.h).
    pub focus: bool,
    /// Report the crashes of minimizer probes and determinism reruns too.
    pub harvest_crashes: bool,
    /// Give each new target process a random set of extra d8 flags
    /// (engine/d8_flags.h). The reruns, the minimization and the crash triage
    /// of a program keep the flags of the process that ran it.
    pub randomize_d8_flags: bool,
    /// The flag profile of randomize_d8_flags: "maglev" or "turbolev"
    /// (engine/d8_flags.h).
    pub d8_flag_profile: basic_string<i8>,
    /// Coverage counters: the minimizer keeps only the new code edges and the
    /// target features of a program (Worker::minimization_property).
    pub minimize_code_edges: bool,
    pub feature_weights: FeatureWeightsParams,
    pub minimizer: MinimizerOptions,
    /// The minimizer's reducers, in the order they run (stages.minimize.reducers).
    /// Empty: the default order (Minimizer::default_order).
    pub minimizer_reducers: VectorStringAllocator,
    pub selection: SelectionSettings,
    /// --- stages -------------------------------------------------------------
    /// The log/capture/stats switches of every stage (engine/stages.h). The
    /// stage parameters are the policy fields above; the "stages" block of
    /// the configuration groups them by stage:
    ///   "stages": {
    ///     "prefix":   {"enabled": true, "min_values": 10, "extra_values": 5,
    ///                  "from_scratch": true},
    ///     "mutate":   {"consecutive": 5, "rounds": 0, "scratch_codegen": 3,
    ///                  "log": "events",
    ///                  "capture": {"on": ["timeout"], "mutators": ["Splice"],
    ///                  "max": 50}},
    ///     "check":    {"min_reruns": 5, "min_stable_reruns": 1, "max_reruns": 50,
    ///     "flaky_threshold": 50}, "minimize": {"enabled": true, "max_tests": 300,
    ///     ..., "probe_timeout_factor": 5,
    ///                  "verify_attempts": 3, "capture": {"on": ["rejected"]}},
    ///     "publish":  {"save_corpus": true}
    ///   }
    /// Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (several,
    /// separated by ';'), --stage-log=STAGE[,STAGE..].
    pub stages: [StageOptions; NUM_STAGES as usize],
    /// --- crashes ------------------------------------------------------------
    /// Re-executions of a crashing program in a fresh target. The crash counts
    /// as reproducible if any of them crashes again (with any signature) ...
    pub crash_reruns: i32,
    /// ... and the re-executions stop early once this many crashed again:
    /// that is deterministic enough.
    pub crash_reruns_stop_after: i32,
    /// Crash files saved per signature; later crashes with the same signature
    /// are only counted. The first `minimize_crashes_per_signature` of them
    /// are minimized (if they reproduce).
    pub max_crashes_per_signature: i32,
    pub minimize_crashes_per_signature: i32,
    /// For crashes that do not reproduce in a fresh target: up to this many of
    /// the programs the same target executed before the crash are replayed in
    /// front of it, to find out whether the crash depends on state left behind
    /// by earlier programs (0 disables the replay) ...
    pub crash_history: i32,
    /// ... spending at most this long per crash.
    pub crash_history_budget_sec: f64,
    /// A state-dependent crash also gets NAME.bundle.js, a d8 bundle of the
    /// needed history and the crash program for `d8 --bundle-reprl`. Redline
    /// runs it in up to this many plain d8 processes, within
    /// crash_history_budget_sec, and writes how many crashed (0: no runs).
    pub crash_bundle_runs: i32,
    /// Budget for minimizing crashes (they are rare and worth more tests than
    /// corpus programs).
    pub crash_minimizer: MinimizerOptions,
}

impl FuzzConfig {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TargetOptions::construct(&raw mut (*this).target);
        <basic_string<i8>>::construct(&raw mut (*this).prelude);
        <basic_string<i8>>::construct(&raw mut (*this).prelude_source);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).v8_flags,
            c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*this).syntax_check = false;
        (*this).jobs = 1;
        (*this).seed = 0;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).out_dir,
            c"redline-out".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*this).imports = VectorStringAllocator::new();
        <basic_string<i8>>::construct(&raw mut (*this).import_root);
        (*this).duration_sec = 0.0;
        (*this).max_execs = 0;
        (*this).stats_interval_sec = 3e01;
        (*this).component_stats = true;
        (*this).save_corpus = true;
        (*this).quiet = false;
        (*this).introspect = true;
        (*this).introspect_timeout_ms = 2e04;
        (*this).consecutive_mutations = 5;
        (*this).mutation_rounds = 0;
        (*this).min_reruns = 5;
        (*this).min_stable_reruns = 1;
        (*this).max_reruns = 50;
        (*this).flaky_threshold = 50;
        (*this).value_prefix = true;
        (*this).prefix_min_values = 10;
        (*this).prefix_extra_values = 5;
        (*this).prefix_from_scratch = true;
        (*this).scratch_codegen_links = 3;
        (*this).minimize = true;
        (*this).probe_timeout_factor = 5.0;
        (*this).probe_timeout_extra_ms = 2e01;
        (*this).probe_timeout_min_ms = 5e01;
        (*this).verify_attempts = 3;
        (*this).minimize_crashes = true;
        (*this).minimize_imports = false;
        (*this).import_all = false;
        (*this).initial_programs = 32;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).accept_strategy,
            c"new-edges".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).amplify_strategy,
            c"flags".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).amplify_params,
            c"{}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct(&raw mut (*this).targets_file);
        (*this).watch_optimized = true;
        (*this).focus = true;
        (*this).harvest_crashes = true;
        (*this).randomize_d8_flags = false;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).d8_flag_profile,
            c"maglev".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*this).minimize_code_edges = true;
        (*this).feature_weights = FeatureWeightsParams::new();
        (*this).minimizer = MinimizerOptions::new();
        (*this).minimizer_reducers = VectorStringAllocator::new();
        SelectionSettings::construct(&raw mut (*this).selection);
        rt::construct_array(&raw mut (*this).stages as *mut StageOptions, rt::len(&raw const (*this).stages), |e_1| {
            *e_1 = StageOptions::new()
        });
        (*this).crash_reruns = 3;
        (*this).crash_reruns_stop_after = 2;
        (*this).max_crashes_per_signature = 5;
        (*this).minimize_crashes_per_signature = 2;
        (*this).crash_history = 100;
        (*this).crash_history_budget_sec = 9e01;
        (*this).crash_bundle_runs = 3;
        (*this).crash_minimizer = MinimizerOptions {
            max_tests: 1000,
            max_time_ms: 120000,
            max_rounds: 4,
            target_time_ms: 30000,
            min_tests: 200,
        };
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TargetOptions::construct_copy(&raw mut (*this).target, &raw const (*p1).target);
        <basic_string<i8>>::construct_copy(&raw mut (*this).prelude, &raw const (*p1).prelude);
        <basic_string<i8>>::construct_copy(&raw mut (*this).prelude_source, &raw const (*p1).prelude_source);
        <basic_string<i8>>::construct_copy(&raw mut (*this).v8_flags, &raw const (*p1).v8_flags);
        (*this).syntax_check = (*p1).syntax_check;
        (*this).jobs = (*p1).jobs;
        (*this).seed = (*p1).seed;
        <basic_string<i8>>::construct_copy(&raw mut (*this).out_dir, &raw const (*p1).out_dir);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).imports, &raw const (*p1).imports);
        <basic_string<i8>>::construct_copy(&raw mut (*this).import_root, &raw const (*p1).import_root);
        (*this).duration_sec = (*p1).duration_sec;
        (*this).max_execs = (*p1).max_execs;
        (*this).stats_interval_sec = (*p1).stats_interval_sec;
        (*this).component_stats = (*p1).component_stats;
        (*this).save_corpus = (*p1).save_corpus;
        (*this).quiet = (*p1).quiet;
        (*this).introspect = (*p1).introspect;
        (*this).introspect_timeout_ms = (*p1).introspect_timeout_ms;
        (*this).consecutive_mutations = (*p1).consecutive_mutations;
        (*this).mutation_rounds = (*p1).mutation_rounds;
        (*this).min_reruns = (*p1).min_reruns;
        (*this).min_stable_reruns = (*p1).min_stable_reruns;
        (*this).max_reruns = (*p1).max_reruns;
        (*this).flaky_threshold = (*p1).flaky_threshold;
        (*this).value_prefix = (*p1).value_prefix;
        (*this).prefix_min_values = (*p1).prefix_min_values;
        (*this).prefix_extra_values = (*p1).prefix_extra_values;
        (*this).prefix_from_scratch = (*p1).prefix_from_scratch;
        (*this).scratch_codegen_links = (*p1).scratch_codegen_links;
        (*this).minimize = (*p1).minimize;
        (*this).probe_timeout_factor = (*p1).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*p1).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*p1).probe_timeout_min_ms;
        (*this).verify_attempts = (*p1).verify_attempts;
        (*this).minimize_crashes = (*p1).minimize_crashes;
        (*this).minimize_imports = (*p1).minimize_imports;
        (*this).import_all = (*p1).import_all;
        (*this).initial_programs = (*p1).initial_programs;
        <basic_string<i8>>::construct_copy(&raw mut (*this).accept_strategy, &raw const (*p1).accept_strategy);
        <basic_string<i8>>::construct_copy(&raw mut (*this).amplify_strategy, &raw const (*p1).amplify_strategy);
        <basic_string<i8>>::construct_copy(&raw mut (*this).amplify_params, &raw const (*p1).amplify_params);
        <basic_string<i8>>::construct_copy(&raw mut (*this).targets_file, &raw const (*p1).targets_file);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).focus = (*p1).focus;
        (*this).harvest_crashes = (*p1).harvest_crashes;
        (*this).randomize_d8_flags = (*p1).randomize_d8_flags;
        <basic_string<i8>>::construct_copy(&raw mut (*this).d8_flag_profile, &raw const (*p1).d8_flag_profile);
        (*this).minimize_code_edges = (*p1).minimize_code_edges;
        (*this).feature_weights = (*p1).feature_weights;
        (*this).minimizer = (*p1).minimizer;
        VectorStringAllocator::construct_copy_string(
            &raw mut (*this).minimizer_reducers,
            &raw const (*p1).minimizer_reducers,
        );
        SelectionSettings::construct_copy(&raw mut (*this).selection, &raw const (*p1).selection);
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).stages) {
            StageOptions::construct_copy(
                (&raw mut (*this).stages as *mut StageOptions).add(i),
                (&raw const (*p1).stages as *const StageOptions).add(i),
            );
            i = i.wrapping_add(1);
        }
        (*this).crash_reruns = (*p1).crash_reruns;
        (*this).crash_reruns_stop_after = (*p1).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*p1).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*p1).minimize_crashes_per_signature;
        (*this).crash_history = (*p1).crash_history;
        (*this).crash_history_budget_sec = (*p1).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*p1).crash_bundle_runs;
        (*this).crash_minimizer = (*p1).crash_minimizer;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        TargetOptions::construct_move(&raw mut (*this).target, &raw mut (*p1).target);
        <basic_string<i8>>::construct_move(&raw mut (*this).prelude, &raw mut (*p1).prelude);
        <basic_string<i8>>::construct_move(&raw mut (*this).prelude_source, &raw mut (*p1).prelude_source);
        <basic_string<i8>>::construct_move(&raw mut (*this).v8_flags, &raw mut (*p1).v8_flags);
        (*this).syntax_check = (*p1).syntax_check;
        (*this).jobs = (*p1).jobs;
        (*this).seed = (*p1).seed;
        <basic_string<i8>>::construct_move(&raw mut (*this).out_dir, &raw mut (*p1).out_dir);
        (*this).imports = VectorStringAllocator::new_move(&raw mut (*p1).imports);
        <basic_string<i8>>::construct_move(&raw mut (*this).import_root, &raw mut (*p1).import_root);
        (*this).duration_sec = (*p1).duration_sec;
        (*this).max_execs = (*p1).max_execs;
        (*this).stats_interval_sec = (*p1).stats_interval_sec;
        (*this).component_stats = (*p1).component_stats;
        (*this).save_corpus = (*p1).save_corpus;
        (*this).quiet = (*p1).quiet;
        (*this).introspect = (*p1).introspect;
        (*this).introspect_timeout_ms = (*p1).introspect_timeout_ms;
        (*this).consecutive_mutations = (*p1).consecutive_mutations;
        (*this).mutation_rounds = (*p1).mutation_rounds;
        (*this).min_reruns = (*p1).min_reruns;
        (*this).min_stable_reruns = (*p1).min_stable_reruns;
        (*this).max_reruns = (*p1).max_reruns;
        (*this).flaky_threshold = (*p1).flaky_threshold;
        (*this).value_prefix = (*p1).value_prefix;
        (*this).prefix_min_values = (*p1).prefix_min_values;
        (*this).prefix_extra_values = (*p1).prefix_extra_values;
        (*this).prefix_from_scratch = (*p1).prefix_from_scratch;
        (*this).scratch_codegen_links = (*p1).scratch_codegen_links;
        (*this).minimize = (*p1).minimize;
        (*this).probe_timeout_factor = (*p1).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*p1).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*p1).probe_timeout_min_ms;
        (*this).verify_attempts = (*p1).verify_attempts;
        (*this).minimize_crashes = (*p1).minimize_crashes;
        (*this).minimize_imports = (*p1).minimize_imports;
        (*this).import_all = (*p1).import_all;
        (*this).initial_programs = (*p1).initial_programs;
        <basic_string<i8>>::construct_move(&raw mut (*this).accept_strategy, &raw mut (*p1).accept_strategy);
        <basic_string<i8>>::construct_move(&raw mut (*this).amplify_strategy, &raw mut (*p1).amplify_strategy);
        <basic_string<i8>>::construct_move(&raw mut (*this).amplify_params, &raw mut (*p1).amplify_params);
        <basic_string<i8>>::construct_move(&raw mut (*this).targets_file, &raw mut (*p1).targets_file);
        (*this).watch_optimized = (*p1).watch_optimized;
        (*this).focus = (*p1).focus;
        (*this).harvest_crashes = (*p1).harvest_crashes;
        (*this).randomize_d8_flags = (*p1).randomize_d8_flags;
        <basic_string<i8>>::construct_move(&raw mut (*this).d8_flag_profile, &raw mut (*p1).d8_flag_profile);
        (*this).minimize_code_edges = (*p1).minimize_code_edges;
        (*this).feature_weights = (*p1).feature_weights;
        (*this).minimizer = (*p1).minimizer;
        (*this).minimizer_reducers = VectorStringAllocator::new_move(&raw mut (*p1).minimizer_reducers);
        SelectionSettings::construct_move(&raw mut (*this).selection, &raw mut (*p1).selection);
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).stages) {
            *(&raw mut (*this).stages as *mut StageOptions).add(i) =
                StageOptions::new_move((&raw mut (*p1).stages as *mut StageOptions).add(i));
            i = i.wrapping_add(1);
        }
        (*this).crash_reruns = (*p1).crash_reruns;
        (*this).crash_reruns_stop_after = (*p1).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*p1).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*p1).minimize_crashes_per_signature;
        (*this).crash_history = (*p1).crash_history;
        (*this).crash_history_budget_sec = (*p1).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*p1).crash_bundle_runs;
        (*this).crash_minimizer = (*p1).crash_minimizer;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).stages as *mut StageOptions, rt::len(&raw const (*this).stages));
        SelectionSettings::destroy(&raw mut (*this).selection);
        VectorStringAllocator::destroy_2(&raw mut (*this).minimizer_reducers);
        <basic_string<i8>>::destroy(&raw mut (*this).d8_flag_profile);
        <basic_string<i8>>::destroy(&raw mut (*this).targets_file);
        <basic_string<i8>>::destroy(&raw mut (*this).amplify_params);
        <basic_string<i8>>::destroy(&raw mut (*this).amplify_strategy);
        <basic_string<i8>>::destroy(&raw mut (*this).accept_strategy);
        <basic_string<i8>>::destroy(&raw mut (*this).import_root);
        VectorStringAllocator::destroy_2(&raw mut (*this).imports);
        <basic_string<i8>>::destroy(&raw mut (*this).out_dir);
        <basic_string<i8>>::destroy(&raw mut (*this).v8_flags);
        <basic_string<i8>>::destroy(&raw mut (*this).prelude_source);
        <basic_string<i8>>::destroy(&raw mut (*this).prelude);
        TargetOptions::destroy(&raw mut (*this).target);
    }
}

/// Which strategy picks seeds, partners, mutators and generators, and
/// with which parameters (core/selection.h). JSON:
///   "selection": {"mutators": {"strategy": "weighted",
///                              "params": {"weights": {"Splice": 4, "Reorder":
///                              0}}}}
/// Shorthands: "scheduler": NAME (seeds), "mutators"/"generators":
/// {"Name": weight} and the --scheduler/--mutator-weights/
/// --generator-weights/--disable-* flags. Validated when loaded: an
/// unknown strategy, parameter or weight name is an error.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectionSettings {
    pub seeds: SelectionConfig,
    pub partners: SelectionConfig,
    pub mutators: SelectionConfig,
    pub generators: SelectionConfig,
}

/// The effective configuration as JSON (one object). The compact form
/// (the `start` event) lists only the tunables that were changed and the
/// selection parameters that were given; the full form (--dump-config)
/// lists every tunable and every parameter of the chosen strategies, so
/// it documents all the defaults and can be edited and passed back with
/// --config.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FuzzConfigDetail {
    Compact,
    Full,
}

impl SelectionSettings {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SelectionConfig::construct(&raw mut (*this).seeds);
        SelectionConfig::construct(&raw mut (*this).partners);
        SelectionConfig::construct(&raw mut (*this).mutators);
        SelectionConfig::construct(&raw mut (*this).generators);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SelectionConfig::construct_copy(&raw mut (*this).seeds, &raw const (*p1).seeds);
        SelectionConfig::construct_copy(&raw mut (*this).partners, &raw const (*p1).partners);
        SelectionConfig::construct_copy(&raw mut (*this).mutators, &raw const (*p1).mutators);
        SelectionConfig::construct_copy(&raw mut (*this).generators, &raw const (*p1).generators);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        SelectionConfig::construct_move(&raw mut (*this).seeds, &raw mut (*p1).seeds);
        SelectionConfig::construct_move(&raw mut (*this).partners, &raw mut (*p1).partners);
        SelectionConfig::construct_move(&raw mut (*this).mutators, &raw mut (*p1).mutators);
        SelectionConfig::construct_move(&raw mut (*this).generators, &raw mut (*p1).generators);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SelectionConfig::destroy(&raw mut (*this).generators);
        SelectionConfig::destroy(&raw mut (*this).mutators);
        SelectionConfig::destroy(&raw mut (*this).partners);
        SelectionConfig::destroy(&raw mut (*this).seeds);
    }
}

impl FuzzConfig {
    #[inline]
    pub unsafe fn stage(this: *mut Self, s: Stage) -> *mut StageOptions {
        (&raw mut (*this).stages as *mut StageOptions).offset(s as isize)
    }

    #[inline]
    pub unsafe fn stage_const(this: *const Self, s: Stage) -> *const StageOptions {
        (&raw const (*this).stages as *const StageOptions).offset(s as isize)
    }
}

impl rt::Destroy for FuzzConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzConfig) { FuzzConfig::destroy(this) }
}

pub unsafe fn split_whitespace(ret: *mut VectorStringAllocator, text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < <basic_string<i8>>::size(text) {
        while i < <basic_string<i8>>::size(text) && isspace(*<basic_string<i8>>::index(text, i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < <basic_string<i8>>::size(text) && isspace(*<basic_string<i8>>::index(text, i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), text, start, i.wrapping_sub(start));
                VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
            }
        }
    }
    core::mem::forget(_out);
}

// --- selection -------------------------------------------------------------

/// "init": {"strategy": "generate"|"import", "params": {...}} (DESIGN.md 5.1).
/// Both strategies set the fields the engine already uses:
///   generate: {"programs": N}                    -> initial_programs
///   import:   {"paths": [...], "root": DIR,      -> imports, import_root,
///              "keep": "new-coverage"|"all",     -> import_all
///              "minimize": BOOL}                 -> minimize_imports
pub unsafe fn read_init_config(init: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(init) {
        return true;
    }
    rt::object!(
        basic_string<i8>,
        usage = <basic_string<i8>>::construct_with_s(
            c"config: \"init\" must be {\"strategy\": \"generate\"|\"import\", \"params\": {...}}".as_ptr(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if !JsonValue::is_object(init) {
        <basic_string<i8>>::assign_str_str_2(error, usage);
        return false;
    }
    let range = JsonValue::as_object(init);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) && !eq_str(key, c"params".as_ptr()) {
            <basic_string<i8>>::assign_str_str_2(error, usage);
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    rt::object!(
        basic_string<i8>,
        strategy = JsonValue::get_string(
            init,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"strategy".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData
            }
        )
    );
    let params = JsonValue::get(
        init,
        basic_string_view::<i8, CharTraitsI8> { __data: c"params".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
        <basic_string<i8>>::assign_str_str_2(error, usage);
        return false;
    }
    rt::scoped!(VectorStringAllocator, allowed = VectorStringAllocator::new());
    if eq_str(strategy, c"generate".as_ptr()) {
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            <basic_string<i8>>::construct_with_s(
                t.p() as *mut basic_string<i8>,
                c"programs".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorStringAllocator::assign_initializer_list_string(
                &raw mut allowed,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
            );
        }
    } else if eq_str(strategy, c"import".as_ptr()) {
        {
            rt::temp!(t, [basic_string<i8>; 4]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"paths".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"root".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(2), c"keep".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(3), c"minimize".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::assign_initializer_list_string(
                &raw mut allowed,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 4 },
            );
        }
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    add_str(t.p(), c"config: unknown init strategy \"".as_ptr(), strategy);
                    t.live()
                },
                c"\" (known: generate, import)".as_ptr(),
            );
            <basic_string<i8>>::assign_move(error, t_2.live());
        }
        return false;
    }
    if JsonValue::is_object(params) {
        let range_2 = JsonValue::as_object(params);
        let mut begin_2 = VectorStringPairAllocatorJsonValue::begin_const(range_2);
        let end_2 = VectorStringPairAllocatorJsonValue::end_const(range_2);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = &raw const (*parts).first;
            if eq_wrap_iter::<basic_string<i8>>(
                find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                    VectorStringAllocator::begin(&raw mut allowed),
                    VectorStringAllocator::end(&raw mut allowed),
                    key,
                ),
                VectorStringAllocator::end(&raw mut allowed),
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    string_printf(
                        t_2.p(),
                        c"config: unknown parameter \"%s\" of init strategy \"%s\" (known: %s)".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str(key),
                            <basic_string<i8>>::c_str(strategy),
                            <basic_string<i8>>::c_str({
                                join_names(t.p(), &raw const allowed);
                                t.live()
                            })
                        ),
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin_2);
        }
    }
    if eq_str(strategy, c"generate".as_ptr()) {
        VectorStringAllocator::clear_2(&raw mut (*c).imports);
        if JsonValue::is_object(params) {
            (*c).initial_programs = JsonValue::get_int(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"programs".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                (*c).initial_programs as isize,
            ) as i32;
        }
        return true;
    }
    if !JsonValue::is_object(params) {
        return true;
    }
    let paths = JsonValue::get(
        params,
        basic_string_view::<i8, CharTraitsI8> { __data: c"paths".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    if !JsonValue::is_null(paths) {
        if !JsonValue::is_array(paths) {
            <basic_string<i8>>::assign_str_2(
                error,
                c"config: init.params.paths must be a list of files or directories".as_ptr(),
            );
            return false;
        }
        VectorStringAllocator::clear_2(&raw mut (*c).imports);
        let range_2 = JsonValue::as_array(paths);
        for path in rt::each(VectorJsonValue::begin_const(range_2).__i, VectorJsonValue::end_const(range_2).__i) {
            if !JsonValue::is_string(path) {
                <basic_string<i8>>::assign_str_2(
                    error,
                    c"config: init.params.paths must be a list of files or directories".as_ptr(),
                );
                return false;
            }
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*c).imports, JsonValue::as_string(path));
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"root".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).import_root),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).import_root, t.live());
    }
    (*c).minimize_imports = JsonValue::get_bool(
        params,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_imports,
    );
    if JsonValue::has(
        params,
        basic_string_view::<i8, CharTraitsI8> { __data: c"keep".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) {
        rt::object!(
            basic_string<i8>,
            keep = JsonValue::get_string(
                params,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"keep".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData
                }
            )
        );
        if !eq_str(keep, c"new-coverage".as_ptr()) && !eq_str(keep, c"all".as_ptr()) {
            <basic_string<i8>>::assign_str_2(
                error,
                c"config: init.params.keep must be \"new-coverage\" or \"all\"".as_ptr(),
            );
            return false;
        }
        (*c).import_all = eq_str(keep, c"all".as_ptr());
    }
    true
}

/// "accept": {"strategy": "new-edges"} (DESIGN.md 5.5). The criterion that
/// admits a sample into the corpus; its determinism check is configured in
/// stages.check. `new-edges` is the only criterion today: a new one adds a
/// name here and returns its frozen reason to Commit (the minimizer oracle).
pub unsafe fn read_accept_config(accept: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(accept) {
        return true;
    }
    if !JsonValue::is_object(accept) {
        <basic_string<i8>>::assign_str_2(error, c"config: \"accept\" must be {\"strategy\": \"new-edges\"}".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(accept);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"config: unknown key \"".as_ptr(), key);
                        t.live()
                    },
                    c"\" in \"accept\" (known: strategy)".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    rt::object!(
        basic_string<i8>,
        strategy = JsonValue::get_string(
            accept,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"strategy".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData
            }
        )
    );
    if !eq_str(strategy, c"new-edges".as_ptr()) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    add_str(t.p(), c"config: unknown accept strategy \"".as_ptr(), strategy);
                    t.live()
                },
                c"\" (known: new-edges)".as_ptr(),
            );
            <basic_string<i8>>::assign_move(error, t_2.live());
        }
        return false;
    }
    <basic_string<i8>>::assign_str_str_2(&raw mut (*c).accept_strategy, strategy);
    true
}

/// "amplify": {"strategy": "flags"|"none", "params": {...}} (DESIGN.md 5.8).
/// The strategy validates its params when it is built.
pub unsafe fn read_amplify_config(amplify: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    if JsonValue::is_null(amplify) {
        return true;
    }
    if !JsonValue::is_object(amplify) {
        <basic_string<i8>>::assign_str_2(
            error,
            c"config: \"amplify\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr(),
        );
        return false;
    }
    let range = JsonValue::as_object(amplify);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) && !eq_str(key, c"params".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"config: unknown key \"".as_ptr(), key);
                        t.live()
                    },
                    c"\" in \"amplify\" (known: strategy, params)".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    rt::object!(
        basic_string<i8>,
        strategy = JsonValue::get_string(
            amplify,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"strategy".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).amplify_strategy)
        )
    );
    let params = JsonValue::get(
        amplify,
        basic_string_view::<i8, CharTraitsI8> { __data: c"params".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    rt::object!(basic_string<i8>, why = <basic_string<i8>>::construct());
    if eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
        rt::scoped(create_amplify_strategy(<basic_string<i8>>::to_string_view(strategy), params, why)).0,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"config: ".as_ptr(), why);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    <basic_string<i8>>::assign_str_str_2(&raw mut (*c).amplify_strategy, strategy);
    {
        rt::temp!(t, basic_string<i8>);
        if JsonValue::is_null(params) {
            <basic_string<i8>>::construct_with_s(t.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            JsonValue::to_string(t.p(), params);
        }
        <basic_string<i8>>::assign_move(&raw mut (*c).amplify_params, t.live());
    }
    true
}

/// "coverage": {"targets": FILE, "watch_optimized": BOOL, "focus": BOOL,
/// "focus_optimized": BOOL, "drop_unfocused": BOOL, "target_boost": N,
/// "weights": {"builtins": N,
/// "optimized": N, "bucket": N, "unfocused": N}} (exec/coverage.h,
/// corpus/feature_weights.h).
pub unsafe fn read_coverage_config(
    coverage: *const JsonValue,
    c: *mut FuzzConfig,
    error: *mut basic_string<i8>,
) -> bool {
    if JsonValue::is_null(coverage) {
        return true;
    }
    if !JsonValue::is_object(coverage) {
        <basic_string<i8>>::assign_str_2(error, c"config: \"coverage\" must be an object".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(coverage);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"targets".as_ptr())
            && !eq_str(key, c"watch_optimized".as_ptr())
            && !eq_str(key, c"focus".as_ptr())
            && !eq_str(key, c"focus_optimized".as_ptr())
            && !eq_str(key, c"drop_unfocused".as_ptr())
            && !eq_str(key, c"target_boost".as_ptr())
            && !eq_str(key, c"weights".as_ptr())
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(t_2.p(), {
                    add_str(t.p(), c"config: unknown key \"".as_ptr(), key);
                    t.live()
                }, c"\" in \"coverage\" (known: targets, watch_optimized, focus, focus_optimized, drop_unfocused, target_boost, weights)".as_ptr());
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            coverage,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"targets".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).targets_file),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).targets_file, t.live());
    }
    (*c).watch_optimized = JsonValue::get_bool(
        coverage,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"watch_optimized".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*c).watch_optimized,
    );
    (*c).focus = JsonValue::get_bool(
        coverage,
        basic_string_view::<i8, CharTraitsI8> { __data: c"focus".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        (*c).focus,
    );
    let w = &raw mut (*c).feature_weights;
    (*w).optimized_in_focus = JsonValue::get_bool(
        coverage,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"focus_optimized".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*w).optimized_in_focus,
    );
    (*w).drop_unfocused = JsonValue::get_bool(
        coverage,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"drop_unfocused".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        (*w).drop_unfocused,
    );
    (*w).target_boost = JsonValue::get_number(
        coverage,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"target_boost".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        (*w).target_boost,
    );
    let weights = JsonValue::get(
        coverage,
        basic_string_view::<i8, CharTraitsI8> { __data: c"weights".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    if !JsonValue::is_null(weights) {
        if !JsonValue::is_object(weights) {
            <basic_string<i8>>::assign_str_2(error, c"config: \"coverage.weights\" must be an object".as_ptr());
            return false;
        }
        let range_2 = JsonValue::as_object(weights);
        let mut begin_2 = VectorStringPairAllocatorJsonValue::begin_const(range_2);
        let end_2 = VectorStringPairAllocatorJsonValue::end_const(range_2);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = &raw const (*parts).first;
            if !eq_str(key, c"builtins".as_ptr())
                && !eq_str(key, c"optimized".as_ptr())
                && !eq_str(key, c"bucket".as_ptr())
                && !eq_str(key, c"unfocused".as_ptr())
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"config: unknown key \"".as_ptr(), key);
                            t.live()
                        },
                        c"\" in \"coverage.weights\" (known: builtins, optimized, bucket, unfocused)".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin_2);
        }
        (*w).builtins = JsonValue::get_number(
            weights,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"builtins".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*w).builtins,
        );
        (*w).optimized = JsonValue::get_number(
            weights,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"optimized".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*w).optimized,
        );
        (*w).bucket = JsonValue::get_number(
            weights,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"bucket".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*w).bucket,
        );
        (*w).unfocused = JsonValue::get_number(
            weights,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"unfocused".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*w).unfocused,
        );
    }
    {
        rt::local!(t, [f64; 5]);
        *(t as *mut f64) = (*w).target_boost;
        *(t as *mut f64).add(1) = (*w).builtins;
        *(t as *mut f64).add(2) = (*w).optimized;
        *(t as *mut f64).add(3) = (*w).bucket;
        *(t as *mut f64).add(4) = (*w).unfocused;
        let range_2 = initializer_list::<f64> { __begin: t as *const f64, __size: 5 };
        for x in rt::values(range_2.begin(), range_2.end()) {
            if !isfinite_f64(x) || x < 0.0 {
                <basic_string<i8>>::assign_str_2(
                    error,
                    c"config: the coverage weights must be finite and >= 0".as_ptr(),
                );
                return false;
            }
        }
    }
    true
}

/// Reads one {"strategy": NAME, "params": {...}} object into `out`. A plain
/// string is accepted as a strategy name without parameters.
pub unsafe fn read_selection_config(
    object: *const JsonValue,
    point: *const i8,
    out: *mut SelectionConfig,
    error: *mut basic_string<i8>,
) -> bool {
    let value = JsonValue::get(object, basic_string_view::<i8, CharTraitsI8>::from_s(point));
    if JsonValue::is_null(value) {
        return true;
    }
    if JsonValue::is_string(value) {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*out).strategy, JsonValue::as_string(value));
        return true;
    }
    if !JsonValue::is_object(value) {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"config: \"selection.%s\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr(),
                rt::va!(point),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(value);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        let member = &raw const (*parts).second;
        if eq_str(key, c"strategy".as_ptr()) {
            if !JsonValue::is_string(member) {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"config: \"selection.%s.strategy\" must be a string".as_ptr(),
                        rt::va!(point),
                    );
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
            <basic_string<i8>>::assign_str_str_2(&raw mut (*out).strategy, JsonValue::as_string(member));
        } else if eq_str(key, c"params".as_ptr()) {
            if !JsonValue::is_object(member) {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(t.p(), c"config: \"selection.%s.params\" must be an object".as_ptr(), rt::va!(point));
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
            JsonValue::assign(&raw mut (*out).params, member);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"config: unknown key \"%s\" in \"selection.%s\"".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(key), point),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    true
}

/// Merges name -> weight pairs into cfg->params.weights (later pairs win).
/// JsonValue has no setters, so the object is rebuilt as text and parsed.
pub unsafe fn add_weight_overrides(
    cfg: *mut SelectionConfig,
    pairs: *const VectorStringPairAllocatorF64,
    error: *mut basic_string<i8>,
) -> bool {
    if VectorStringPairAllocatorF64::empty(pairs) {
        return true;
    }
    rt::scoped!(VectorStringPairAllocatorF64, merged = VectorStringPairAllocatorF64::new());
    if !read_weight_overrides(&raw const (*cfg).params, &raw mut merged, error) {
        return false;
    }
    let mut begin = VectorStringPairAllocatorF64::begin_const(pairs);
    let end = VectorStringPairAllocatorF64::end_const(pairs);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringConstF64>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let weight = &raw const (*parts).second;
        let mut replaced = false;
        for existing in rt::each(
            VectorStringPairAllocatorF64::begin(&raw mut merged).__i,
            VectorStringPairAllocatorF64::end(&raw mut merged).__i,
        ) {
            if eq(&raw const (*existing).first, name) {
                (*existing).second = *weight;
                replaced = true;
            }
        }
        if !replaced {
            VectorStringPairAllocatorF64::emplace_back::<
                *const basic_string<i8>,
                *const f64,
                *const basic_string<i8>,
                *const f64,
            >(&raw mut merged, name, weight);
        }
        __wrap_iter::<*const PairStringBasicStringConstF64>::inc(&raw mut begin);
    }
    rt::object!(weights = JsonObject::construct());
    let mut begin_2 = VectorStringPairAllocatorF64::begin(&raw mut merged);
    let end_2 = VectorStringPairAllocatorF64::end(&raw mut merged);
    while !eq_wrap_iter::<PairStringBasicStringConstF64>(begin_2, end_2) {
        let parts = begin_2.deref() as *const PairStringBasicStringConstF64;
        let name = &raw const (*parts).first;
        let weight = &raw const (*parts).second;
        JsonObject::add_f64(weights, <basic_string<i8>>::to_string_view(name), *weight);
        __wrap_iter::<*mut PairStringBasicStringConstF64>::inc_2(&raw mut begin_2);
    }
    rt::object!(params = JsonObject::construct());
    if JsonValue::is_object(&raw const (*cfg).params) {
        let range = JsonValue::as_object(&raw const (*cfg).params);
        let mut begin_3 = VectorStringPairAllocatorJsonValue::begin_const(range);
        let end_3 = VectorStringPairAllocatorJsonValue::end_const(range);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin_3, end_3) {
            let parts = begin_3.deref();
            let key = &raw const (*parts).first;
            let member = &raw const (*parts).second;
            if !eq_str(key, c"weights".as_ptr()) {
                {
                    rt::temp!(t, basic_string<i8>);
                    JsonObject::add_raw(
                        params,
                        <basic_string<i8>>::to_string_view(key),
                        <basic_string<i8>>::to_string_view({
                            JsonValue::to_string(t.p(), member);
                            t.live()
                        }),
                    );
                }
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin_3);
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonObject::add_raw(
            params,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"weights".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                JsonObject::to_string(t.p(), weights);
                t.live()
            }),
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonObject::to_string(t.p(), params);
        JsonValue::parse(<basic_string<i8>>::to_string_view(t.live()), &raw mut (*cfg).params, error)
    }
}

/// Reads the legacy {"Name": weight} object under `key` into `pairs`.
pub unsafe fn read_legacy_weights(
    object: *const JsonValue,
    key: *const i8,
    pairs: *mut VectorStringPairAllocatorF64,
    error: *mut basic_string<i8>,
) -> bool {
    let weights = JsonValue::get(object, basic_string_view::<i8, CharTraitsI8>::from_s(key));
    if JsonValue::is_null(weights) {
        return true;
    }
    if !JsonValue::is_object(weights) {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(t.p(), c"config: \"%s\" must be an object of name -> weight".as_ptr(), rt::va!(key));
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(weights);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"config: weight of \"%s\" must be a non-negative number".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name)),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        VectorStringPairAllocatorF64::emplace_back::<*const basic_string<i8>, *mut f64, *const basic_string<i8>, f64>(
            pairs,
            name,
            &mut JsonValue::as_number(value),
        );
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    true
}

pub unsafe fn selection_config_json(
    ret: *mut basic_string<i8>,
    cfg: *const SelectionConfig,
    default_name: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(o = JsonObject::construct());
    {
        rt::temp!(t, basic_string<i8>);
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"strategy".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                if <basic_string<i8>>::empty(&raw const (*cfg).strategy) {
                    <basic_string<i8>>::construct_with_t(t.p(), default_name, rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*cfg).strategy);
                }
                t.live()
            }),
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonObject::add_raw(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"params".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                if JsonValue::is_null(&raw const (*cfg).params) {
                    <basic_string<i8>>::construct_with_s(t.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    JsonValue::to_string(t.p(), &raw const (*cfg).params);
                }
                t.live()
            }),
        );
    }
    JsonObject::to_string(ret, o);
}

/// Parses "Name=W,Name2=W2" from the command line.
pub unsafe fn parse_weight_list(
    items: *const VectorStringAllocator,
    out: *mut VectorStringPairAllocatorF64,
    error: *mut basic_string<i8>,
) -> bool {
    for item in rt::each(VectorStringAllocator::begin_const(items).__i, VectorStringAllocator::end_const(items).__i) {
        let eq = <basic_string<i8>>::find_2(item, b'=' as i8, 0);
        if eq == usize::MAX || eq == 0 || eq + 1 >= <basic_string<i8>>::size(item) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"expected NAME=WEIGHT, got '%s'".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(item)),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        let start = <basic_string<i8>>::c_str(item).add(eq).add(1);
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let mut weight = strtod(start, &raw mut end);
        if end as *const i8 == start || *end != 0 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                string_printf(
                    t_2.p(),
                    c"weight of '%s' must be a non-negative number, got '%s'".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            <basic_string<i8>>::substr(t.p(), item, 0, eq);
                            t.live()
                        }),
                        start
                    ),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), item, 0, eq);
            VectorStringPairAllocatorF64::emplace_back::<*mut basic_string<i8>, *mut f64, basic_string<i8>, *mut f64>(
                out,
                t.live(),
                &raw mut weight,
            );
        }
    }
    true
}

pub unsafe fn read_minimizer_options(object: *const JsonValue, m: *mut MinimizerOptions) {
    if !JsonValue::is_object(object) {
        return;
    }
    (*m).max_tests = JsonValue::get_int(
        object,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_tests".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        (*m).max_tests as isize,
    ) as i32;
    (*m).max_time_ms = JsonValue::get_int(
        object,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_time_ms".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        (*m).max_time_ms as isize,
    ) as usize;
    (*m).max_rounds = JsonValue::get_int(
        object,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_rounds".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*m).max_rounds as isize,
    ) as i32;
    (*m).target_time_ms = JsonValue::get_int(
        object,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"target_time_ms".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        (*m).target_time_ms as isize,
    ) as usize;
    (*m).min_tests = JsonValue::get_int(
        object,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"min_tests".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        (*m).min_tests as isize,
    ) as i32;
}

pub unsafe fn minimizer_options_json(ret: *mut basic_string<i8>, m: *const MinimizerOptions) {
    rt::object!(o = JsonObject::construct());
    JsonObject::add_i32(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_tests".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        (*m).max_tests,
    );
    JsonObject::add_usize(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_time_ms".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        (*m).max_time_ms,
    );
    JsonObject::add_i32(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_rounds".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*m).max_rounds,
    );
    JsonObject::add_usize(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"target_time_ms".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        (*m).target_time_ms,
    );
    JsonObject::add_i32(
        o,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"min_tests".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        (*m).min_tests,
    );
    JsonObject::to_string(ret, o);
}

// --- stages ----------------------------------------------------------------

/// Reads the three common knobs of a stage ("log", "capture", "stats").
pub unsafe fn read_stage_options(
    stage: Stage,
    object: *const JsonValue,
    out: *mut StageOptions,
    error: *mut basic_string<i8>,
) -> bool {
    rt::object!(
        basic_string<i8>,
        stage_name = <basic_string<i8>>::construct_with_t(stages::stage_name(stage), rt::zeroed!(allocator<i8>))
    );
    if JsonValue::has(
        object,
        basic_string_view::<i8, CharTraitsI8> { __data: c"log".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        let log = JsonValue::get(
            object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"log".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        if !JsonValue::is_string(log)
            || (!eq_str(JsonValue::as_string(log), c"events".as_ptr())
                && !eq_str(JsonValue::as_string(log), c"off".as_ptr()))
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"config: stages.".as_ptr(), stage_name);
                        t.live()
                    },
                    c".log must be \"events\" or \"off\"".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        (*out).events = eq_str(JsonValue::as_string(log), c"events".as_ptr());
    }
    if JsonValue::has(
        object,
        basic_string_view::<i8, CharTraitsI8> { __data: c"capture".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        rt::object!(basic_string<i8>, detail = <basic_string<i8>>::construct());
        if !CaptureRule::from_json(
            stage,
            JsonValue::get(
                object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"capture".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ),
            &raw mut (*out).capture,
            detail,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move(
                    t_3.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"config: stages.".as_ptr(), stage_name);
                                t.live()
                            },
                            c": ".as_ptr(),
                        );
                        t_2.live()
                    },
                    detail,
                );
                <basic_string<i8>>::assign_move(error, t_3.live());
            }
            return false;
        }
    }
    if JsonValue::has(
        object,
        basic_string_view::<i8, CharTraitsI8> { __data: c"stats".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        (*out).stats = JsonValue::get_bool(
            object,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stats".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*out).stats,
        );
    }
    true
}

/// The names of a constant list of keys, for an error message.
pub unsafe fn join_keys(ret: *mut basic_string<i8>, keys: InitializerListStringView) {
    {
        rt::temp!(t, VectorStringAllocator);
        VectorStringAllocator::construct_with_first_first_4::<
            *const basic_string_view<i8, CharTraitsI8>,
            basic_string_view<i8, CharTraitsI8>,
        >(t.p(), keys.begin(), keys.end());
        join_names(ret, t.live());
    }
}

/// The "stages" block: every stage with its own parameters (which are the
/// policy fields of FuzzConfig) plus log/capture/stats.
pub unsafe fn read_stages(json: *const JsonValue, c: *mut FuzzConfig, error: *mut basic_string<i8>) -> bool {
    let stages = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"stages".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    if JsonValue::is_null(stages) {
        return true;
    }
    if !JsonValue::is_object(stages) {
        <basic_string<i8>>::assign_str_2(error, c"config: \"stages\" must be an object".as_ptr());
        return false;
    }
    // Known parameter keys per stage; "log", "capture" and "stats" are
    // common to all.
    let range = JsonValue::as_object(stages);
    let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
    let end = VectorStringPairAllocatorJsonValue::end_const(range);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
        let parts = begin.deref();
        let stage_name = &raw const (*parts).first;
        let object = &raw const (*parts).second;
        let mut stage = Stage::Pick;
        if !parse_stage(<basic_string<i8>>::to_string_view(stage_name), &raw mut stage) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"config: unknown stage \"".as_ptr(), stage_name);
                        t.live()
                    },
                    c"\" (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        if !JsonValue::is_object(object) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"config: stages.".as_ptr(), stage_name);
                        t.live()
                    },
                    c" must be an object".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        let keys = (READ_STAGES_KEYS.p() as *const InitializerListStringView).offset(stage as isize);
        let range_2 = JsonValue::as_object(object);
        let mut begin_2 = VectorStringPairAllocatorJsonValue::begin_const(range_2);
        let end_2 = VectorStringPairAllocatorJsonValue::end_const(range_2);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin_2, end_2) {
            let parts_2 = begin_2.deref();
            let key = &raw const (*parts_2).first;
            let known = find::<basic_string_view<i8, CharTraitsI8>, basic_string<i8>>(
                (*READ_STAGES_COMMON.p()).begin(),
                (*READ_STAGES_COMMON.p()).end(),
                key,
            ) != (*READ_STAGES_COMMON.p()).end()
                || find::<basic_string_view<i8, CharTraitsI8>, basic_string<i8>>((*keys).begin(), (*keys).end(), key)
                    != (*keys).end();
            if !known {
                <basic_string<i8>>::assign_str_2(error, c"config: unknown key \"".as_ptr());
                <basic_string<i8>>::add_assign(error, key);
                <basic_string<i8>>::add_assign_2(error, c"\" in stages.".as_ptr());
                <basic_string<i8>>::add_assign(error, stage_name);
                <basic_string<i8>>::add_assign_2(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    join_keys(t.p(), *keys);
                    <basic_string<i8>>::add_assign(error, t.live());
                }
                <basic_string<i8>>::add_assign_2(
                    error,
                    if (*keys).size() == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    join_keys(t.p(), *READ_STAGES_COMMON.p());
                    <basic_string<i8>>::add_assign(error, t.live());
                }
                <basic_string<i8>>::add_assign_i8(error, b')' as i8);
                return false;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin_2);
        }
        if !read_stage_options(stage, object, FuzzConfig::stage(c, stage), error) {
            return false;
        }
        match stage {
            Stage::Pick => {}
            Stage::Prefix => {
                (*c).value_prefix = JsonValue::get_bool(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"enabled".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*c).value_prefix,
                );
                (*c).prefix_min_values = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"min_values".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_min_values as isize,
                ) as i32;
                (*c).prefix_extra_values = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"extra_values".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_extra_values as isize,
                ) as i32;
                (*c).prefix_from_scratch = JsonValue::get_bool(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from_scratch".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_from_scratch,
                );
            }
            Stage::Mutate => {
                (*c).consecutive_mutations = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"consecutive".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).consecutive_mutations as isize,
                ) as i32;
                (*c).mutation_rounds = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"rounds".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*c).mutation_rounds as isize,
                ) as i32;
                (*c).scratch_codegen_links = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"scratch_codegen".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).scratch_codegen_links as isize,
                ) as i32;
            }
            Stage::Check => {
                (*c).min_reruns = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"min_reruns".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).min_reruns as isize,
                ) as i32;
                (*c).min_stable_reruns = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"min_stable_reruns".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData,
                    },
                    (*c).min_stable_reruns as isize,
                ) as i32;
                (*c).max_reruns = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"max_reruns".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).max_reruns as isize,
                ) as i32;
                (*c).flaky_threshold = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"flaky_threshold".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).flaky_threshold as isize,
                ) as i32;
            }
            Stage::Minimize => {
                (*c).minimize = JsonValue::get_bool(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"enabled".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*c).minimize,
                );
                read_minimizer_options(object, &raw mut (*c).minimizer);
                (*c).probe_timeout_factor = JsonValue::get_number(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"probe_timeout_factor".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_factor,
                );
                (*c).probe_timeout_extra_ms = JsonValue::get_number(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"probe_timeout_extra_ms".as_ptr(),
                        __size: 22,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_extra_ms,
                );
                (*c).probe_timeout_min_ms = JsonValue::get_number(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"probe_timeout_min_ms".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                    (*c).probe_timeout_min_ms,
                );
                (*c).verify_attempts = JsonValue::get_int(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"verify_attempts".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    (*c).verify_attempts as isize,
                ) as i32;
                if JsonValue::has(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reducers".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    let list = JsonValue::get(
                        object,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"reducers".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if !JsonValue::is_array(list) {
                        <basic_string<i8>>::assign_str_2(
                            error,
                            c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                        );
                        return false;
                    }
                    VectorStringAllocator::clear_2(&raw mut (*c).minimizer_reducers);
                    let range_3 = JsonValue::as_array(list);
                    for name in
                        rt::each(VectorJsonValue::begin_const(range_3).__i, VectorJsonValue::end_const(range_3).__i)
                    {
                        if !JsonValue::is_string(name) {
                            <basic_string<i8>>::assign_str_2(
                                error,
                                c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                            );
                            return false;
                        }
                        VectorStringAllocator::push_back_string_basic_string_2(
                            &raw mut (*c).minimizer_reducers,
                            JsonValue::as_string(name),
                        );
                    }
                }
            }
            Stage::Publish => {
                (*c).save_corpus = JsonValue::get_bool(
                    object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"save_corpus".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).save_corpus,
                );
            }
        }
        __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
    }
    true
}

/// Known parameter keys per stage; "log", "capture" and "stats" are
/// common to all.
pub static READ_STAGES_COMMON: rt::Const<InitializerListStringView> = rt::Const::new(InitializerListStringView {
    __begin: READ_STAGES_COMMON_VALUE.p() as *const basic_string_view<i8, CharTraitsI8>,
    __size: 3,
});

pub static READ_STAGES_COMMON_VALUE: rt::Const<[basic_string_view<i8, CharTraitsI8>; 3]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"log".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"capture".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"stats".as_ptr(), __size: 5, _of: std::marker::PhantomData },
]);

pub static READ_STAGES_KEYS: rt::Const<[InitializerListStringView; 6]> = rt::Const::new([
    InitializerListStringView { __begin: std::ptr::null::<basic_string_view<i8, CharTraitsI8>>(), __size: 0 },
    InitializerListStringView {
        __begin: READ_STAGES_KEYS_VALUE.p() as *const basic_string_view<i8, CharTraitsI8>,
        __size: 4,
    },
    InitializerListStringView {
        __begin: READ_STAGES_KEYS_VALUE_2.p() as *const basic_string_view<i8, CharTraitsI8>,
        __size: 3,
    },
    InitializerListStringView {
        __begin: READ_STAGES_KEYS_VALUE_3.p() as *const basic_string_view<i8, CharTraitsI8>,
        __size: 4,
    },
    InitializerListStringView {
        __begin: READ_STAGES_KEYS_VALUE_4.p() as *const basic_string_view<i8, CharTraitsI8>,
        __size: 11,
    },
    InitializerListStringView {
        __begin: READ_STAGES_KEYS_VALUE_5.p() as *const basic_string_view<i8, CharTraitsI8>,
        __size: 1,
    },
]);

pub static READ_STAGES_KEYS_VALUE: rt::Const<[basic_string_view<i8, CharTraitsI8>; 4]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"enabled".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"min_values".as_ptr(), __size: 10, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"extra_values".as_ptr(),
        __size: 12,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"from_scratch".as_ptr(),
        __size: 12,
        _of: std::marker::PhantomData,
    },
]);

pub static READ_STAGES_KEYS_VALUE_2: rt::Const<[basic_string_view<i8, CharTraitsI8>; 3]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"consecutive".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"rounds".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"scratch_codegen".as_ptr(),
        __size: 15,
        _of: std::marker::PhantomData,
    },
]);

pub static READ_STAGES_KEYS_VALUE_3: rt::Const<[basic_string_view<i8, CharTraitsI8>; 4]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"min_reruns".as_ptr(), __size: 10, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"min_stable_reruns".as_ptr(),
        __size: 17,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"max_reruns".as_ptr(), __size: 10, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"flaky_threshold".as_ptr(),
        __size: 15,
        _of: std::marker::PhantomData,
    },
]);

pub static READ_STAGES_KEYS_VALUE_4: rt::Const<[basic_string_view<i8, CharTraitsI8>; 11]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"enabled".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"max_tests".as_ptr(), __size: 9, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"max_time_ms".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"max_rounds".as_ptr(), __size: 10, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"target_time_ms".as_ptr(),
        __size: 14,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"min_tests".as_ptr(), __size: 9, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"probe_timeout_factor".as_ptr(),
        __size: 20,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"probe_timeout_extra_ms".as_ptr(),
        __size: 22,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"probe_timeout_min_ms".as_ptr(),
        __size: 20,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"verify_attempts".as_ptr(),
        __size: 15,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"reducers".as_ptr(), __size: 8, _of: std::marker::PhantomData },
]);

pub static READ_STAGES_KEYS_VALUE_5: rt::Const<[basic_string_view<i8, CharTraitsI8>; 1]> =
    rt::Const::new([basic_string_view::<i8, CharTraitsI8> {
        __data: c"save_corpus".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    }]);

pub unsafe fn stages_json(ret: *mut basic_string<i8>, c: *const FuzzConfig) {
    let common = StagesJsonClosure { c };
    rt::object!(stages = JsonObject::construct());
    {
        rt::object!(o = JsonObject::construct());
        StagesJsonClosure::call(&raw const common, Stage::Pick, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"pick".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::object!(o = JsonObject::construct());
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"enabled".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            (*c).value_prefix,
        );
        JsonObject::add_bool(
            JsonObject::add_i32(
                JsonObject::add_i32(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"min_values".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    (*c).prefix_min_values,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"extra_values".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                (*c).prefix_extra_values,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"from_scratch".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_from_scratch,
        );
        StagesJsonClosure::call(&raw const common, Stage::Prefix, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prefix".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::object!(o = JsonObject::construct());
        JsonObject::add_i32(
            JsonObject::add_i32(
                JsonObject::add_i32(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"consecutive".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*c).consecutive_mutations,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rounds".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                (*c).mutation_rounds,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"scratch_codegen".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).scratch_codegen_links,
        );
        StagesJsonClosure::call(&raw const common, Stage::Mutate, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutate".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::object!(o = JsonObject::construct());
        JsonObject::add_i32(
            JsonObject::add_i32(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min_reruns".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).min_reruns,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_stable_reruns".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*c).min_stable_reruns,
        );
        JsonObject::add_i32(
            JsonObject::add_i32(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"max_reruns".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).max_reruns,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"flaky_threshold".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).flaky_threshold,
        );
        StagesJsonClosure::call(&raw const common, Stage::Check, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"check".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::object!(o = JsonObject::construct());
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"enabled".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            (*c).minimize,
        );
        JsonObject::add_usize(
            JsonObject::add_i32(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"max_tests".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*c).minimizer.max_tests,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_time_ms".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_time_ms,
        );
        JsonObject::add_usize(
            JsonObject::add_i32(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"max_rounds".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                (*c).minimizer.max_rounds,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target_time_ms".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.target_time_ms,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min_tests".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.min_tests,
        );
        JsonObject::add_f64(
            JsonObject::add_f64(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"probe_timeout_factor".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                (*c).probe_timeout_factor,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"probe_timeout_extra_ms".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            (*c).probe_timeout_extra_ms,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"probe_timeout_min_ms".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                (*c).probe_timeout_min_ms,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"verify_attempts".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).verify_attempts,
        );
        {
            // The effective order: without a configured list, the default one.
            rt::object!(reducers = VectorStringAllocator::construct_copy_string(&raw const (*c).minimizer_reducers));
            if VectorStringAllocator::empty(reducers) {
                VectorStringAllocator::assign_first_string_view(
                    reducers,
                    VectorStringViewAllocator::begin_const(Minimizer::default_order()),
                    VectorStringViewAllocator::end_const(Minimizer::default_order()),
                );
            }
            JsonObject::add_array_string(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reducers".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                reducers,
            );
        }
        StagesJsonClosure::call(&raw const common, Stage::Minimize, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"minimize".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::object!(o = JsonObject::construct());
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"save_corpus".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            (*c).save_corpus,
        );
        StagesJsonClosure::call(&raw const common, Stage::Publish, o);
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                stages,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"publish".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), o);
                    t.live()
                }),
            );
        }
    }
    JsonObject::to_string(ret, stages);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StagesJsonClosure {
    pub c: *const FuzzConfig,
}

impl StagesJsonClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stage: Stage, o: *mut JsonObject) {
        let opt = FuzzConfig::stage_const((*this).c, stage);
        JsonObject::add_str(
            o,
            basic_string_view::<i8, CharTraitsI8> { __data: c"log".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            if (*opt).events { c"events".as_ptr() } else { c"off".as_ptr() },
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"capture".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    CaptureRule::to_json(t.p(), &raw const (*opt).capture);
                    t.live()
                }),
            );
        }
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stats".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*opt).stats,
        );
    }
}

/// Applies one layer of JSON configuration to `c`. If `kept_extra_args` is
/// not null, it collects the "d8_extra_args" that are still in the d8 flags
/// after this layer.
pub unsafe fn apply_json(
    json: *const JsonValue,
    c: *mut FuzzConfig,
    error: *mut basic_string<i8>,
    kept_extra_args: *mut VectorStringAllocator,
) -> bool {
    if !JsonValue::is_object(json) {
        <basic_string<i8>>::assign_str_2(error, c"config: top level must be an object".as_ptr());
        return false;
    }
    (*c).jobs = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"jobs".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        (*c).jobs as isize,
    ) as i32;
    (*c).seed = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"seed".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        (*c).seed as isize,
    ) as usize;
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"out_dir".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).out_dir),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).out_dir, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"import_root".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).import_root),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).import_root, t.live());
    }
    (*c).duration_sec = JsonValue::get_number(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"duration_sec".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        (*c).duration_sec,
    );
    (*c).max_execs = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_execs".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        (*c).max_execs as isize,
    ) as usize;
    (*c).stats_interval_sec = JsonValue::get_number(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"stats_interval_sec".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        (*c).stats_interval_sec,
    );
    (*c).component_stats = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"component_stats".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*c).component_stats,
    );
    (*c).save_corpus = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"save_corpus".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        (*c).save_corpus,
    );
    (*c).introspect = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"introspect".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*c).introspect,
    );
    (*c).introspect_timeout_ms = JsonValue::get_number(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"introspect_timeout_ms".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        (*c).introspect_timeout_ms,
    );
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8_flags".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).v8_flags),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).v8_flags, t.live());
    }
    (*c).syntax_check = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"syntax_check".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        (*c).syntax_check,
    );
    (*c).consecutive_mutations = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"consecutive_mutations".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        (*c).consecutive_mutations as isize,
    ) as i32;
    (*c).mutation_rounds = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutation_rounds".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*c).mutation_rounds as isize,
    ) as i32;
    (*c).min_reruns = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"min_reruns".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*c).min_reruns as isize,
    ) as i32;
    (*c).min_stable_reruns = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"min_stable_reruns".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        (*c).min_stable_reruns as isize,
    ) as i32;
    (*c).max_reruns = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_reruns".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*c).max_reruns as isize,
    ) as i32;
    (*c).flaky_threshold = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flaky_threshold".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*c).flaky_threshold as isize,
    ) as i32;
    (*c).value_prefix = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"value_prefix".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        (*c).value_prefix,
    );
    (*c).minimize = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        (*c).minimize,
    );
    (*c).minimize_crashes = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize_crashes".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_crashes,
    );
    (*c).harvest_crashes = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"harvest_crashes".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        (*c).harvest_crashes,
    );
    (*c).randomize_d8_flags = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"randomize_d8_flags".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        (*c).randomize_d8_flags,
    );
    {
        rt::temp!(t, basic_string<i8>);
        JsonValue::get_string(
            t.p(),
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"d8_flag_profile".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*c).d8_flag_profile),
        );
        <basic_string<i8>>::assign_move(&raw mut (*c).d8_flag_profile, t.live());
    }
    (*c).minimize_code_edges = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize_code_edges".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_code_edges,
    );
    (*c).minimize_imports = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize_imports".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_imports,
    );
    (*c).import_all = JsonValue::get_bool(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"import_all".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        (*c).import_all,
    );
    (*c).initial_programs = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"initial_programs".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        (*c).initial_programs as isize,
    ) as i32;
    if JsonValue::has(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"scheduler".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t, SelectionConfig);
            let v = t.p();
            JsonValue::get_string(
                &raw mut (*v).strategy,
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"scheduler".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
            );
            JsonValue::construct(&raw mut (*v).params);
            SelectionConfig::assign_move(&raw mut (*c).selection.seeds, t.live());
        }
    }
    (*c).crash_reruns = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash_reruns".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        (*c).crash_reruns as isize,
    ) as i32;
    (*c).crash_reruns_stop_after = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash_reruns_stop_after".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        (*c).crash_reruns_stop_after as isize,
    ) as i32;
    (*c).max_crashes_per_signature = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_crashes_per_signature".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        (*c).max_crashes_per_signature as isize,
    ) as i32;
    (*c).minimize_crashes_per_signature = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimize_crashes_per_signature".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        (*c).minimize_crashes_per_signature as isize,
    ) as i32;
    (*c).crash_history = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash_history".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        (*c).crash_history as isize,
    ) as i32;
    (*c).crash_history_budget_sec = JsonValue::get_number(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash_history_budget_sec".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        (*c).crash_history_budget_sec,
    );
    (*c).crash_bundle_runs = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"crash_bundle_runs".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        (*c).crash_bundle_runs as isize,
    ) as i32;
    (*c).target.timeout_us = rt::f64_to_usize(
        JsonValue::get_number(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"timeout_ms".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*c).target.timeout_us as f64 / 1000.0,
        ) * 1000.0,
    );
    (*c).target.max_execs_before_respawn = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max_execs_before_respawn".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        (*c).target.max_execs_before_respawn as isize,
    ) as i32;
    if JsonValue::has(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"d8".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            JsonValue::get_string(
                t.p(),
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).target.executable, t.live());
        }
    }
    let d8_args = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"d8_args".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    if JsonValue::is_array(d8_args) {
        // "d8_args" replaces all the d8 flags of the earlier layers.
        VectorStringAllocator::clear_2(&raw mut (*c).target.args);
        if !kept_extra_args.is_null() {
            VectorStringAllocator::clear_2(kept_extra_args);
        }
        let range = JsonValue::as_array(d8_args);
        for arg in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if JsonValue::is_string(arg) {
                VectorStringAllocator::push_back_string_basic_string_2(
                    &raw mut (*c).target.args,
                    JsonValue::as_string(arg),
                );
            }
        }
    }
    // Appended to the d8 flags, like --d8-extra-args (presets use it).
    let d8_extra_args = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"d8_extra_args".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(d8_extra_args) {
        let range = JsonValue::as_array(d8_extra_args);
        for arg in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if JsonValue::is_string(arg) {
                VectorStringAllocator::push_back_string_basic_string_2(
                    &raw mut (*c).target.args,
                    JsonValue::as_string(arg),
                );
                if !kept_extra_args.is_null() {
                    VectorStringAllocator::push_back_string_basic_string_2(kept_extra_args, JsonValue::as_string(arg));
                }
            }
        }
    }
    read_minimizer_options(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ),
        &raw mut (*c).minimizer,
    );
    read_minimizer_options(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_minimizer".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ),
        &raw mut (*c).crash_minimizer,
    );
    let imports = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"imports".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    if JsonValue::is_array(imports) {
        VectorStringAllocator::clear_2(&raw mut (*c).imports);
        let range = JsonValue::as_array(imports);
        for path in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if JsonValue::is_string(path) {
                VectorStringAllocator::push_back_string_basic_string_2(
                    &raw mut (*c).imports,
                    JsonValue::as_string(path),
                );
            }
        }
    }
    if JsonValue::has(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"prelude".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            JsonValue::get_string(
                t.p(),
                json,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prelude".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"default".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).prelude_source, t.live());
        }
    }
    // When both "imports" and "init" are present (such as in a full config dump
    // where "imports" is edited in place), keep explicit "imports" if "init"
    // only carries the default "generate" strategy.
    rt::object!(explicit_imports = VectorStringAllocator::construct_copy_string(&raw const (*c).imports));
    if !read_init_config(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"init".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !read_accept_config(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"accept".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !read_amplify_config(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"amplify".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) || !read_coverage_config(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"coverage".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ),
        c,
        error,
    ) {
        return false;
    }
    if {
        rt::temp!(t, basic_string<i8>);
        VectorStringAllocator::empty(&raw const (*c).imports)
            && !VectorStringAllocator::empty(explicit_imports)
            && eq_str(
                {
                    JsonValue::get_string(
                        t.p(),
                        JsonValue::get(
                            json,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"init".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"strategy".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t.live()
                },
                c"generate".as_ptr(),
            )
            && JsonValue::is_array(imports)
            && !VectorJsonValue::empty(JsonValue::as_array(imports))
    } {
        VectorStringAllocator::assign_move_move(&raw mut (*c).imports, explicit_imports);
    }
    let selection = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"selection".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(selection) && !JsonValue::is_object(selection) {
        <basic_string<i8>>::assign_str_2(error, c"config: \"selection\" must be an object".as_ptr());
        return false;
    }
    if !read_selection_config(selection, c"seeds".as_ptr(), &raw mut (*c).selection.seeds, error)
        || !read_selection_config(selection, c"partners".as_ptr(), &raw mut (*c).selection.partners, error)
        || !read_selection_config(selection, c"mutators".as_ptr(), &raw mut (*c).selection.mutators, error)
        || !read_selection_config(selection, c"generators".as_ptr(), &raw mut (*c).selection.generators, error)
    {
        return false;
    }
    // Legacy shorthands: {"mutators": {"Name": weight}}, same for generators.
    rt::scoped!(VectorStringPairAllocatorF64, pairs = VectorStringPairAllocatorF64::new());
    if !read_legacy_weights(json, c"mutators".as_ptr(), &raw mut pairs, error)
        || !add_weight_overrides(&raw mut (*c).selection.mutators, &raw const pairs, error)
    {
        return false;
    }
    VectorStringPairAllocatorF64::clear_5(&raw mut pairs);
    if !read_legacy_weights(json, c"generators".as_ptr(), &raw mut pairs, error)
        || !add_weight_overrides(&raw mut (*c).selection.generators, &raw const pairs, error)
    {
        return false;
    }
    // Tunables: {"name": value}.
    let tunables = JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"tunables".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    );
    if !JsonValue::is_null(tunables) {
        if !JsonValue::is_object(tunables) {
            <basic_string<i8>>::assign_str_2(
                error,
                c"config: \"tunables\" must be an object of {\"name\": number}".as_ptr(),
            );
            return false;
        }
        let range = JsonValue::as_object(tunables);
        let mut begin = VectorStringPairAllocatorJsonValue::begin_const(range);
        let end = VectorStringPairAllocatorJsonValue::end_const(range);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
            let parts = begin.deref();
            let name = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            if !JsonValue::is_number(value) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"config: tunable \"".as_ptr(), name);
                            t.live()
                        },
                        c"\" must be a number".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            if !TunableRegistry::set(
                TunableRegistry::instance(),
                <basic_string<i8>>::to_string_view(name),
                JsonValue::as_number(value),
                error,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(t.p(), c"config: ".as_ptr(), error);
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
        }
    }
    // The "stages" block last: it groups the same parameters by stage and
    // wins over the flat keys above.
    read_stages(json, c, error)
}

impl FuzzConfig {
    /// Applies --config (a file, or inline JSON starting with '{') then the
    /// command line flags. `for_run` is false only for --dump-config: then no
    /// target is needed and no clock seed is drawn.
    pub unsafe fn load(flags: *const Flags, c: *mut Self, error: *mut basic_string<i8>, for_run: bool) -> bool {
        TunableRegistry::reset(TunableRegistry::instance());
        {
            rt::temp!(t, VectorStringAllocator);
            TargetOptions::default_args(t.p());
            VectorStringAllocator::assign_move_move(&raw mut (*c).target.args, t.live());
        }
        // Fuzzing favours a short timeout: a mutant that runs longer than that is
        // almost always an endless loop, and it would eat the time of ten others.
        (*c).target.timeout_us = 500 * 1000;
        <basic_string<i8>>::assign_str_2(&raw mut (*c).prelude_source, c"default".as_ptr());
        // The "d8_extra_args" of the preset and of --config. The flag --d8-args
        // replaces the other d8 flags and keeps these flags.
        rt::scoped!(VectorStringAllocator, kept_extra_args = VectorStringAllocator::new());
        // Layer 1b: a preset (DESIGN.md 8), a configuration for one use case:
        // --preset=NAME loads experimental/redline/presets/NAME.json (found next to
        // the binary, like the testdata), --preset=FILE.json any file. --config and
        // the flags override it.
        rt::local!(preset, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            Flags::get_string(
                preset,
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"preset".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
        let _preset = rt::guard(preset);
        if !<basic_string<i8>>::empty(preset) {
            rt::object!(basic_string<i8>, path = <basic_string<i8>>::construct_copy(preset));
            if <basic_string<i8>>::find_2(path, b'/' as i8, 0) == usize::MAX
                && <basic_string<i8>>::find_str(path, c".json".as_ptr(), 0) == usize::MAX
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_5.p(),
                                        {
                                            redline_data_dir(t_2.p(), {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c"presets".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            });
                                            t_2.live()
                                        },
                                        c"/".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                preset,
                            );
                            t_4.live()
                        },
                        c".json".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(path, t_3.live());
                }
            }
            rt::object!(basic_string<i8>, text = <basic_string<i8>>::construct());
            if !read_file_to_string(path, text, error) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"--preset=".as_ptr(), preset);
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            rt::object!(json = JsonValue::construct());
            if !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error)
                || !apply_json(json, c, error, &raw mut kept_extra_args)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"--preset=".as_ptr(), preset);
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
        }
        // Layer 2: config file, or inline JSON ('{...}') for a one-off override
        // of any key from the command line.
        rt::local!(config_arg, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            Flags::get_string(
                config_arg,
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"config".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
        let _config_arg = rt::guard(config_arg);
        if !<basic_string<i8>>::empty(config_arg) {
            rt::object!(basic_string<i8>, text = <basic_string<i8>>::construct());
            rt::object!(
                basic_string<i8>,
                where_ = <basic_string<i8>>::construct_with_s(c"--config".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            if *<basic_string<i8>>::index_mut(config_arg, 0) as u8 == b'{' {
                <basic_string<i8>>::assign_str_str_2(text, config_arg);
            } else {
                <basic_string<i8>>::assign_str_str_2(where_, config_arg);
                if !read_file_to_string(config_arg, text, error) {
                    return false;
                }
            }
            rt::object!(json = JsonValue::construct());
            if !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), where_, c":".as_ptr());
                            t.live()
                        },
                        error,
                    );
                    <basic_string<i8>>::assign_move(error, t_2.live());
                }
                return false;
            }
            if !apply_json(json, c, error, &raw mut kept_extra_args) {
                return false;
            }
        }
        // Layer 3: command line. Each target flag overrides the file only when
        // given; the executable falls back to the file, then to $REDLINE_D8.
        {
            rt::local!(d8, basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                Flags::get_string(
                    d8,
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            let _d8 = rt::guard(d8);
            if <basic_string<i8>>::empty(d8) {
                <basic_string<i8>>::assign_str_str_2(d8, &raw const (*c).target.executable);
            }
            if <basic_string<i8>>::empty(d8) {
                let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
                if !from_env.is_null() {
                    <basic_string<i8>>::assign_str_2(d8, from_env);
                }
            }
            if <basic_string<i8>>::empty(d8) && for_run {
                <basic_string<i8>>::assign_str_2(
                    error,
                    c"No target given: pass --d8=PATH, set \"d8\" in the config or $REDLINE_D8".as_ptr(),
                );
                return false;
            }
            if for_run && !<basic_string<i8>>::empty(d8) && access(<basic_string<i8>>::c_str(d8), 1) != 0 {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"--d8=%s is not an executable file: %s".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(d8), strerror(*__errno_location())),
                    );
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
            <basic_string<i8>>::assign_str_str_2(&raw mut (*c).target.executable, d8);
            if Flags::has(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8-args".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, VectorStringAllocator);
                    split_whitespace(t_3.p(), {
                        Flags::get_string(
                            t_2.p(),
                            flags,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"d8-args".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    rt::EMPTY.as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                        );
                        t_2.live()
                    });
                    VectorStringAllocator::assign_move_move(&raw mut (*c).target.args, t_3.live());
                }
                VectorStringAllocator::insert_with_last_string_ptr___wrap_iter_2(
                    &raw mut (*c).target.args,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(
                        &raw mut (*c).target.args,
                    )),
                    VectorStringAllocator::begin(&raw mut kept_extra_args),
                    VectorStringAllocator::end(&raw mut kept_extra_args),
                );
            }
            {
                rt::local!(range, VectorStringAllocator);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Flags::get_string(
                        t_2.p(),
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"d8-extra-args".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    );
                    split_whitespace(range, t_2.live());
                }
                let _range = rt::guard(range);
                for arg in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*c).target.args, arg);
                }
            }
            {
                rt::object!(
                    VectorStringAllocator,
                    range = Flags::get_list(
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"d8-env".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData
                        },
                        b',' as i8
                    )
                );
                for entry in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    let eq = <basic_string<i8>>::find_2(entry, b'=' as i8, 0);
                    if eq == usize::MAX {
                        {
                            rt::temp!(t, basic_string<i8>);
                            string_printf(
                                t.p(),
                                c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                                rt::va!(<basic_string<i8>>::c_str(entry)),
                            );
                            <basic_string<i8>>::assign_move(error, t.live());
                        }
                        return false;
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::substr(t.p(), entry, 0, eq);
                        VectorStringPairAllocatorString::emplace_back::<
                            *mut basic_string<i8>,
                            *mut basic_string<i8>,
                            basic_string<i8>,
                            basic_string<i8>,
                        >(&raw mut (*c).target.extra_env, t.live(), {
                            <basic_string<i8>>::substr(t_2.p(), entry, eq + 1, usize::MAX);
                            t_2.live()
                        });
                    }
                }
            }
            if Flags::has(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"timeout-ms".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ) {
                let timeout_ms = Flags::get_int(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"timeout-ms".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    1000,
                );
                if timeout_ms <= 0 {
                    <basic_string<i8>>::assign_str_2(error, c"--timeout-ms must be positive".as_ptr());
                    return false;
                }
                (*c).target.timeout_us = (timeout_ms as usize).wrapping_mul(1000);
            }
            if Flags::has(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"max-execs-before-respawn".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
            ) {
                (*c).target.max_execs_before_respawn = Flags::get_int(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"max-execs-before-respawn".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    },
                    1000,
                ) as i32;
            }
            (*c).target.capture_output = Flags::get_bool(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"capture-output".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                (*c).target.capture_output,
            );
        }
        (*c).jobs = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"jobs".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*c).jobs as isize,
        ) as i32;
        (*c).seed = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"seed".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*c).seed as isize,
        ) as usize;
        // Coverage counters and change-based fuzzing.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"targets".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*c).targets_file);
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).targets_file, t_2.live());
        }
        (*c).watch_optimized = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"watch-optimized".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).watch_optimized,
        );
        (*c).focus = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"focus".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*c).focus,
        );
        let w = &raw mut (*c).feature_weights;
        (*w).target_boost = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"target-boost".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*w).target_boost,
        );
        (*w).builtins = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"builtins-weight".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*w).builtins,
        );
        (*w).optimized = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"optimized-weight".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*w).optimized,
        );
        (*w).bucket = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"bucket-weight".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*w).bucket,
        );
        (*w).unfocused = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"unfocused-weight".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*w).unfocused,
        );
        (*w).optimized_in_focus = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"focus-optimized".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*w).optimized_in_focus,
        );
        {
            rt::local!(t, [f64; 5]);
            *(t as *mut f64) = (*w).target_boost;
            *(t as *mut f64).add(1) = (*w).builtins;
            *(t as *mut f64).add(2) = (*w).optimized;
            *(t as *mut f64).add(3) = (*w).bucket;
            *(t as *mut f64).add(4) = (*w).unfocused;
            let range = initializer_list::<f64> { __begin: t as *const f64, __size: 5 };
            for x in rt::values(range.begin(), range.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    <basic_string<i8>>::assign_str_2(error, c"the coverage weights must be finite and >= 0".as_ptr());
                    return false;
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"out".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*c).out_dir);
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).out_dir, t_2.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"import-root".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*c).import_root);
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).import_root, t_2.live());
        }
        (*c).duration_sec = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"duration".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*c).duration_sec,
        );
        (*c).max_execs = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max-execs".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*c).max_execs as isize,
        ) as usize;
        (*c).stats_interval_sec = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stats-interval".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            (*c).stats_interval_sec,
        );
        (*c).component_stats = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"component-stats".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).component_stats,
        );
        (*c).save_corpus = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"save-corpus".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            (*c).save_corpus,
        );
        (*c).quiet = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"quiet".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            (*c).quiet,
        );
        (*c).introspect = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"introspect".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*c).introspect,
        );
        (*c).syntax_check = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"syntax-check".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*c).syntax_check,
        );
        (*c).consecutive_mutations = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"consecutive-mutations".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            (*c).consecutive_mutations as isize,
        ) as i32;
        (*c).mutation_rounds = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"rounds".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            (*c).mutation_rounds as isize,
        ) as i32;
        (*c).min_reruns = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min-reruns".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*c).min_reruns as isize,
        ) as i32;
        (*c).min_stable_reruns = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"min-stable-reruns".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*c).min_stable_reruns as isize,
        ) as i32;
        (*c).max_reruns = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max-reruns".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*c).max_reruns as isize,
        ) as i32;
        (*c).flaky_threshold = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"flaky-threshold".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).flaky_threshold as isize,
        ) as i32;
        (*c).value_prefix = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"value-prefix".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*c).value_prefix,
        );
        (*c).minimize = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            (*c).minimize,
        );
        (*c).harvest_crashes = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"harvest-crashes".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).harvest_crashes,
        );
        (*c).randomize_d8_flags = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"randomize-d8-flags".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            (*c).randomize_d8_flags,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8-flag-profile".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*c).d8_flag_profile);
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).d8_flag_profile, t_2.live());
        }
        (*c).minimize_code_edges = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize-code-edges".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_code_edges,
        );
        (*c).minimize_crashes = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize-crashes".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_crashes,
        );
        (*c).minimize_imports = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize-imports".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_imports,
        );
        (*c).import_all = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"import-all".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*c).import_all,
        );
        (*c).initial_programs = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"initial-programs".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*c).initial_programs as isize,
        ) as i32;
        (*c).minimizer.max_tests = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer-max-tests".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_tests as isize,
        ) as i32;
        (*c).minimizer.max_time_ms = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer-max-time-ms".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.max_time_ms as isize,
        ) as usize;
        (*c).minimizer.target_time_ms = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimizer-target-time-ms".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            (*c).minimizer.target_time_ms as isize,
        ) as usize;
        (*c).crash_reruns = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-reruns".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*c).crash_reruns as isize,
        ) as i32;
        (*c).max_crashes_per_signature = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max-crashes-per-signature".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            (*c).max_crashes_per_signature as isize,
        ) as i32;
        (*c).minimize_crashes_per_signature = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize-crashes-per-signature".as_ptr(),
                __size: 30,
                _of: std::marker::PhantomData,
            },
            (*c).minimize_crashes_per_signature as isize,
        ) as i32;
        (*c).crash_history = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-history".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*c).crash_history as isize,
        ) as i32;
        (*c).crash_history_budget_sec = Flags::get_double(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-history-budget".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            (*c).crash_history_budget_sec,
        );
        (*c).crash_bundle_runs = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-bundle-runs".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*c).crash_bundle_runs as isize,
        ) as i32;
        (*c).crash_minimizer.max_tests = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-minimizer-max-tests".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            (*c).crash_minimizer.max_tests as isize,
        ) as i32;
        (*c).crash_minimizer.max_time_ms = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash-minimizer-max-time-ms".as_ptr(),
                __size: 27,
                _of: std::marker::PhantomData,
            },
            (*c).crash_minimizer.max_time_ms as isize,
        ) as usize;
        if Flags::has(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"scheduler".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            // The flag names a strategy without parameters: it replaces the
            // whole seeds setting, including parameters a config file gave to
            // another strategy.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, SelectionConfig);
                let v = t_2.p();
                Flags::get_string(
                    &raw mut (*v).strategy,
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"scheduler".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
                JsonValue::construct(&raw mut (*v).params);
                SelectionConfig::assign_move(&raw mut (*c).selection.seeds, t_2.live());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v8-flags".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*c).v8_flags);
                    t.live()
                },
            );
            <basic_string<i8>>::assign_move(&raw mut (*c).v8_flags, t_2.live());
        }
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"import".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData
                    },
                    b',' as i8
                )
            );
            for path in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*c).imports, path);
            }
        }
        rt::scoped!(VectorStringPairAllocatorF64, pairs = VectorStringPairAllocatorF64::new());
        if {
            rt::temp!(t, VectorStringAllocator);
            Flags::get_list(
                t.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutator-weights".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            !parse_weight_list(t.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"disable-mutator".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData
                    },
                    b',' as i8
                )
            );
            for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                VectorStringPairAllocatorF64::emplace_back::<
                    *const basic_string<i8>,
                    *mut f64,
                    *const basic_string<i8>,
                    f64,
                >(&raw mut pairs, name, &mut 0.0);
            }
        }
        if !add_weight_overrides(&raw mut (*c).selection.mutators, &raw const pairs, error) {
            return false;
        }
        VectorStringPairAllocatorF64::clear_5(&raw mut pairs);
        if {
            rt::temp!(t, VectorStringAllocator);
            Flags::get_list(
                t.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"generator-weights".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                b',' as i8,
            );
            !parse_weight_list(t.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"disable-generator".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData
                    },
                    b',' as i8
                )
            );
            for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                VectorStringPairAllocatorF64::emplace_back::<
                    *const basic_string<i8>,
                    *mut f64,
                    *const basic_string<i8>,
                    f64,
                >(&raw mut pairs, name, &mut 0.0);
            }
        }
        if !add_weight_overrides(&raw mut (*c).selection.generators, &raw const pairs, error) {
            return false;
        }
        (*c).prefix_min_values = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prefix-min-values".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_min_values as isize,
        ) as i32;
        (*c).prefix_extra_values = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prefix-extra-values".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_extra_values as isize,
        ) as i32;
        (*c).prefix_from_scratch = Flags::get_bool(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prefix-from-scratch".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*c).prefix_from_scratch,
        );
        (*c).scratch_codegen_links = Flags::get_int(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"scratch-codegen".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*c).scratch_codegen_links as isize,
        ) as i32;
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"capture".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData
                    },
                    b';' as i8
                )
            );
            for rule in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                let mut stage = Stage::Pick;
                rt::scoped!(CaptureRule, capture = CaptureRule::new());
                if !CaptureRule::from_flag(
                    <basic_string<i8>>::to_string_view(rule),
                    &raw mut stage,
                    &raw mut capture,
                    error,
                ) {
                    return false;
                }
                CaptureRule::assign(&raw mut (*Self::stage(c, stage)).capture, &raw const capture);
            }
        }
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::has(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"tunable".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) && !TunableRegistry::set_from_list(
                TunableRegistry::instance(),
                <basic_string<i8>>::to_string_view({
                    Flags::get_string(
                        t_2.p(),
                        flags,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"tunable".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    );
                    t_2.live()
                }),
                error,
            )
        } {
            return false;
        }
        {
            rt::object!(
                VectorStringAllocator,
                range = Flags::get_list(
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stage-log".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData
                    },
                    b',' as i8
                )
            );
            for name in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                let mut stage = Stage::Pick;
                if !parse_stage(<basic_string<i8>>::to_string_view(name), &raw mut stage) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"--stage-log: unknown stage '".as_ptr(), name);
                                t.live()
                            },
                            c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                        );
                        <basic_string<i8>>::assign_move(error, t_2.live());
                    }
                    return false;
                }
                (*Self::stage(c, stage)).events = true;
            }
        }
        if Flags::has(
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prelude".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Flags::get_string(
                    t_2.p(),
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"prelude".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"default".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
                <basic_string<i8>>::assign_move(&raw mut (*c).prelude_source, t_2.live());
            }
        }
        // Resolve the prelude.
        if <basic_string<i8>>::empty(&raw const (*c).prelude_source)
            || eq_str(&raw const (*c).prelude_source, c"default".as_ptr())
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(t.p(), default_prelude(), rt::zeroed!(allocator<i8>));
                <basic_string<i8>>::assign_move(&raw mut (*c).prelude, t.live());
            }
            <basic_string<i8>>::assign_str_2(&raw mut (*c).prelude_source, c"default".as_ptr());
        } else if eq_str(&raw const (*c).prelude_source, c"none".as_ptr()) {
            <basic_string<i8>>::clear(&raw mut (*c).prelude);
        } else if !read_file_to_string(&raw const (*c).prelude_source, &raw mut (*c).prelude, error) {
            return false;
        }
        // Validation.
        if (*c).jobs < 1 {
            <basic_string<i8>>::assign_str_2(error, c"--jobs must be at least 1".as_ptr());
            return false;
        }
        let mut flag_profile = D8FlagProfile::Maglev;
        if !parse_d8_flag_profile(&raw const (*c).d8_flag_profile, &raw mut flag_profile) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(
                            t.p(),
                            c"d8_flag_profile must be \"maglev\" or \"turbolev\", not \"".as_ptr(),
                            &raw const (*c).d8_flag_profile,
                        );
                        t.live()
                    },
                    c"\"".as_ptr(),
                );
                <basic_string<i8>>::assign_move(error, t_2.live());
            }
            return false;
        }
        // The run seed is drawn only when there is a run; --dump-config shows 0
        // (= from the clock) like the configuration said.
        if (*c).seed == 0 && for_run {
            (*c).seed = wall_clock_now_ms() ^ 0x5eed5eed5eed;
        }
        if (*c).consecutive_mutations < 1 {
            (*c).consecutive_mutations = 1;
        }
        if (*c).mutation_rounds < 0 {
            (*c).mutation_rounds = 0;
        }
        if (*c).prefix_min_values < 1 {
            (*c).prefix_min_values = 1;
        }
        if (*c).prefix_extra_values < 0 {
            (*c).prefix_extra_values = 0;
        }
        if (*c).scratch_codegen_links < 1 {
            (*c).scratch_codegen_links = 1;
        }
        if (*c).min_stable_reruns < 1 {
            (*c).min_stable_reruns = 1;
        }
        if (*c).min_reruns < (*c).min_stable_reruns {
            (*c).min_reruns = (*c).min_stable_reruns;
        }
        if (*c).max_reruns < (*c).min_reruns {
            (*c).max_reruns = (*c).min_reruns;
        }
        if (*c).flaky_threshold < 1 {
            (*c).flaky_threshold = 1;
        }
        if (*c).crash_reruns < 1 {
            (*c).crash_reruns = 1;
        }
        if (*c).crash_reruns_stop_after < 1 {
            (*c).crash_reruns_stop_after = 1;
        }
        if (*c).max_crashes_per_signature < 1 {
            (*c).max_crashes_per_signature = 1;
        }
        if (*c).crash_history < 0 {
            (*c).crash_history = 0;
        }
        if (*c).verify_attempts < 1 {
            (*c).verify_attempts = 1;
        }
        (*c).probe_timeout_factor = rt::max(0.0f64, (*c).probe_timeout_factor);
        (*c).probe_timeout_extra_ms = rt::max(0.0f64, (*c).probe_timeout_extra_ms);
        (*c).probe_timeout_min_ms = rt::max(0.0f64, (*c).probe_timeout_min_ms);
        (*c).introspect_timeout_ms = rt::max(1.0f64, (*c).introspect_timeout_ms);
        if !Self::validate_reducers(&raw const (*c).minimizer_reducers, error) {
            return false;
        }
        Self::validate_selection(&raw const (*c).selection, error)
    }

    /// Reports a reducer name in stages.minimize.reducers that does not exist.
    pub unsafe fn validate_reducers(names: *const VectorStringAllocator, error: *mut basic_string<i8>) -> bool {
        rt::scoped!(VectorStringAllocator, known = VectorStringAllocator::new());
        {
            rt::object!(VectorReducerUniquePtrAllocator, range = Minimizer::create_default_reducers());
            for reducer in rt::each(
                VectorReducerUniquePtrAllocator::begin(range).__i,
                VectorReducerUniquePtrAllocator::end(range).__i,
            ) {
                VectorStringAllocator::push_back_string_basic_string_2(
                    &raw mut known,
                    Component::name((*reducer).arrow() as *const Component),
                );
            }
        }
        for name in rt::each(VectorStringAllocator::begin_const(names).__i, VectorStringAllocator::end_const(names).__i)
        {
            if eq_wrap_iter::<basic_string<i8>>(
                find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                    VectorStringAllocator::begin(&raw mut known),
                    VectorStringAllocator::end(&raw mut known),
                    name,
                ),
                VectorStringAllocator::end(&raw mut known),
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_str(t.p(), c"config: unknown reducer \"".as_ptr(), name);
                                            t.live()
                                        },
                                        c"\" in stages.minimize.reducers (known: ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    join_names(t_4.p(), &raw const known);
                                    t_4.live()
                                },
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(error, t_5.live());
                }
                return false;
            }
        }
        true
    }
}

/// The selectors built from `selection` exactly as the fuzzer builds them:
/// validation and the full configuration dump both go through here, so what
/// is reported is what will run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltSelectors {
    pub seeds: UniquePtrProgramSelector,
    pub partners: UniquePtrProgramSelector,
    /// owns the mutator selector
    pub mutators: UniquePtrMutatorSet,
    /// owns the generator selector
    pub generators: UniquePtrGeneratorSet,
}

impl BuiltSelectors {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            seeds: UniquePtrProgramSelector::new(),
            partners: UniquePtrProgramSelector::new(),
            mutators: UniquePtrMutatorSet::new(),
            generators: UniquePtrGeneratorSet::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrGeneratorSet::destroy_2::<()>(&raw mut (*this).generators);
        UniquePtrMutatorSet::destroy_2::<()>(&raw mut (*this).mutators);
        UniquePtrProgramSelector::destroy::<*const Program, (), ()>(&raw mut (*this).partners);
        UniquePtrProgramSelector::destroy::<*const Program, (), ()>(&raw mut (*this).seeds);
    }
}

impl rt::Destroy for BuiltSelectors {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltSelectors) { BuiltSelectors::destroy(this) }
}

pub unsafe fn build_selectors(
    selection: *const SelectionSettings,
    out: *mut BuiltSelectors,
    error: *mut basic_string<i8>,
) -> bool {
    UniquePtrProgramSelector::assign_move::<*const Program, ()>(
        &raw mut (*out).seeds,
        &mut rt::scoped(SelectorRegistry::<Program>::create(
            SelectorRegistry::<Program>::instance(),
            &raw const (*selection).seeds,
            error,
        ))
        .0,
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
        (*out).seeds,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"selection.seeds: ".as_ptr(), error);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    rt::object!(partners = SelectionConfig::construct_copy(&raw const (*selection).partners));
    if <basic_string<i8>>::empty(&raw const (*partners).strategy) {
        <basic_string<i8>>::assign_str_2(&raw mut (*partners).strategy, c"uniform-partner".as_ptr());
    }
    UniquePtrProgramSelector::assign_move::<*const Program, ()>(
        &raw mut (*out).partners,
        &mut rt::scoped(SelectorRegistry::<Program>::create(SelectorRegistry::<Program>::instance(), partners, error))
            .0,
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
        (*out).partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"selection.partners: ".as_ptr(), error);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    UniquePtrMutatorSet::assign_move_unique_ptr_move(
        &raw mut (*out).mutators,
        &mut rt::scoped(MutatorSet::create_default()).0,
    );
    UniquePtrGeneratorSet::assign_move_unique_ptr_move(
        &raw mut (*out).generators,
        &mut rt::scoped(GeneratorSet::create_default()).0,
    );
    rt::scoped!(
        UniquePtrMutatorSelector,
        mutator_selector = SelectorRegistry::<Mutator>::create(
            SelectorRegistry::<Mutator>::instance(),
            &raw const (*selection).mutators,
            error
        )
    );
    if eq_unique_ptr::<Selector<Mutator>, default_delete<Selector<Mutator>>>(
        mutator_selector,
        std::ptr::null_mut::<rt::c_void>(),
    ) || !MutatorSet::set_selector(
        (*out).mutators.arrow(),
        UniquePtrMutatorSelector::new_move(&raw mut mutator_selector),
        error,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"selection.mutators: ".as_ptr(), error);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    rt::scoped!(
        UniquePtrGeneratorSelector,
        generator_selector = SelectorRegistry::<Generator>::create(
            SelectorRegistry::<Generator>::instance(),
            &raw const (*selection).generators,
            error
        )
    );
    if eq_unique_ptr::<Selector<Generator>, default_delete<Selector<Generator>>>(
        generator_selector,
        std::ptr::null_mut::<rt::c_void>(),
    ) || !GeneratorSet::set_selector(
        (*out).generators.arrow(),
        UniquePtrGeneratorSelector::new_move(&raw mut generator_selector),
        error,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"selection.generators: ".as_ptr(), error);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    true
}

impl FuzzConfig {
    pub unsafe fn to_json(ret: *mut basic_string<i8>, this: *const Self, detail: FuzzConfigDetail) {
        let full = matches!(detail, FuzzConfigDetail::Full);
        rt::object!(o = JsonObject::construct());
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> { __data: c"d8".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            <basic_string<i8>>::to_string_view(&raw const (*this).target.executable),
        );
        JsonObject::add_array_string(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"d8_args".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).target.args,
        );
        JsonObject::add_f64(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"timeout_ms".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).target.timeout_us as f64 / 1000.0,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_execs_before_respawn".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            (*this).target.max_execs_before_respawn,
        );
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prelude".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).prelude_source),
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"jobs".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*this).jobs,
        );
        JsonObject::add_usize(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"seed".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            (*this).seed,
        );
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"out_dir".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).out_dir),
        );
        JsonObject::add_array_string(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"imports".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).imports,
        );
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"import_root".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).import_root),
        );
        JsonObject::add_f64(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"duration_sec".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*this).duration_sec,
        );
        JsonObject::add_usize(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_execs".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            (*this).max_execs,
        );
        JsonObject::add_f64(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stats_interval_sec".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            (*this).stats_interval_sec,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"introspect".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).introspect,
        );
        JsonObject::add_f64(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"introspect_timeout_ms".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            (*this).introspect_timeout_ms,
        );
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8_flags".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).v8_flags),
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"syntax_check".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*this).syntax_check,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"component_stats".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*this).component_stats,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize_crashes".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_crashes,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"harvest_crashes".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            (*this).harvest_crashes,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"randomize_d8_flags".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            (*this).randomize_d8_flags,
        );
        JsonObject::add(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"d8_flag_profile".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*this).d8_flag_profile),
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize_code_edges".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_code_edges,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize_imports".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_imports,
        );
        JsonObject::add_bool(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"import_all".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            (*this).import_all,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"initial_programs".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            (*this).initial_programs,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_reruns".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            (*this).crash_reruns,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_reruns_stop_after".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            (*this).crash_reruns_stop_after,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"max_crashes_per_signature".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            (*this).max_crashes_per_signature,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"minimize_crashes_per_signature".as_ptr(),
                __size: 30,
                _of: std::marker::PhantomData,
            },
            (*this).minimize_crashes_per_signature,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_history".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            (*this).crash_history,
        );
        JsonObject::add_f64(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_history_budget_sec".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            (*this).crash_history_budget_sec,
        );
        JsonObject::add_i32(
            o,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"crash_bundle_runs".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            (*this).crash_bundle_runs,
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"crash_minimizer".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    minimizer_options_json(t.p(), &raw const (*this).crash_minimizer);
                    t.live()
                }),
            );
        }
        {
            // The Init strategy as the fields describe it, so that loading the
            // output back gives the same configuration.
            rt::object!(init = JsonObject::construct());
            rt::object!(params = JsonObject::construct());
            if VectorStringAllocator::empty(&raw const (*this).imports) {
                JsonObject::add_str(
                    init,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"strategy".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    c"generate".as_ptr(),
                );
                JsonObject::add_i32(
                    params,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"programs".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).initial_programs,
                );
            } else {
                JsonObject::add_str(
                    init,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"strategy".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    c"import".as_ptr(),
                );
                JsonObject::add_array_string(
                    params,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"paths".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    &raw const (*this).imports,
                );
                JsonObject::add(
                    params,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"root".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*this).import_root),
                );
                JsonObject::add_str(
                    params,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"keep".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    if (*this).import_all { c"all".as_ptr() } else { c"new-coverage".as_ptr() },
                );
                JsonObject::add_bool(
                    params,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"minimize".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).minimize_imports,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    init,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"params".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), params);
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"init".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), init);
                        t.live()
                    }),
                );
            }
            rt::object!(accept = JsonObject::construct());
            JsonObject::add(
                accept,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"strategy".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).accept_strategy),
            );
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"accept".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), accept);
                        t.live()
                    }),
                );
            }
            rt::object!(amplify = JsonObject::construct());
            JsonObject::add(
                amplify,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"strategy".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).amplify_strategy),
            );
            JsonObject::add_raw(
                amplify,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"params".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*this).amplify_params),
            );
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"amplify".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), amplify);
                        t.live()
                    }),
                );
            }
            rt::object!(coverage = JsonObject::construct());
            JsonObject::add_bool(
                JsonObject::add(
                    coverage,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"targets".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*this).targets_file),
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"watch_optimized".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                (*this).watch_optimized,
            );
            JsonObject::add_f64(
                JsonObject::add_bool(
                    JsonObject::add_bool(
                        JsonObject::add_bool(
                            coverage,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"focus".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            (*this).focus,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"focus_optimized".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        },
                        (*this).feature_weights.optimized_in_focus,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"drop_unfocused".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.drop_unfocused,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"target_boost".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.target_boost,
            );
            rt::object!(weights = JsonObject::construct());
            JsonObject::add_f64(
                JsonObject::add_f64(
                    weights,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"builtins".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.builtins,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"optimized".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.optimized,
            );
            JsonObject::add_f64(
                JsonObject::add_f64(
                    weights,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bucket".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).feature_weights.bucket,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unfocused".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                (*this).feature_weights.unfocused,
            );
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    coverage,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"weights".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), weights);
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    o,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"coverage".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::to_string(t.p(), coverage);
                        t.live()
                    }),
                );
            }
        }
        rt::object!(sel = JsonObject::construct());
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        rt::object!(basic_string<i8>, ignored = <basic_string<i8>>::construct());
        if full && build_selectors(&raw const (*this).selection, &raw mut built, ignored) {
            // Every parameter of the chosen strategies, as the strategies see
            // them (all weights, including the ones left at their default).
            let point = ToJsonClosure { _empty: 0 };
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"seeds".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        ToJsonClosure::call(
                            t_2.p(),
                            &raw const point,
                            {
                                let object = built.seeds.arrow() as *const Selector<Program>;
                                ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
                            },
                            {
                                let object = built.seeds.arrow() as *const Selector<Program>;
                                ((**(object as *const *const Selector_2<Program, *const Program>)).params)(
                                    t.p(),
                                    object,
                                );
                                t.live()
                            },
                        );
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"partners".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        ToJsonClosure::call(
                            t_2.p(),
                            &raw const point,
                            {
                                let object = built.partners.arrow() as *const Selector<Program>;
                                ((**(object as *const *const Selector_2<Program, *const Program>)).name)(object)
                            },
                            {
                                let object = built.partners.arrow() as *const Selector<Program>;
                                ((**(object as *const *const Selector_2<Program, *const Program>)).params)(
                                    t.p(),
                                    object,
                                );
                                t.live()
                            },
                        );
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutators".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        ToJsonClosure::call(
                            t_2.p(),
                            &raw const point,
                            {
                                let object = MutatorSet::selector(built.mutators.arrow()) as *const Selector<Mutator>;
                                ((**(object as *const *const Selector_2<Mutator>)).name)(object)
                            },
                            {
                                let object = MutatorSet::selector(built.mutators.arrow()) as *const Selector<Mutator>;
                                ((**(object as *const *const Selector_2<Mutator>)).params)(t.p(), object);
                                t.live()
                            },
                        );
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        ToJsonClosure::call(
                            t_2.p(),
                            &raw const point,
                            {
                                let object =
                                    GeneratorSet::selector(built.generators.arrow()) as *const Selector<Generator>;
                                ((**(object as *const *const Selector_2<Generator>)).name)(object)
                            },
                            {
                                let object =
                                    GeneratorSet::selector(built.generators.arrow()) as *const Selector<Generator>;
                                ((**(object as *const *const Selector_2<Generator>)).params)(t.p(), object);
                                t.live()
                            },
                        );
                        t_2.live()
                    }),
                );
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"seeds".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.seeds,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Program>::default_name(
                                SelectorRegistry::<Program>::instance(),
                            )),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"partners".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.partners,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"uniform-partner".as_ptr(),
                                __size: 15,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutators".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.mutators,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Mutator>::default_name(
                                SelectorRegistry::<Mutator>::instance(),
                            )),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                JsonObject::add_raw(
                    sel,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"generators".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.generators,
                            <basic_string<i8>>::to_string_view(SelectorRegistry::<Generator>::default_name(
                                SelectorRegistry::<Generator>::instance(),
                            )),
                        );
                        t.live()
                    }),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"selection".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), sel);
                    t.live()
                }),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stages".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    stages_json(t.p(), this);
                    t.live()
                }),
            );
        }
        // Compact: only the tunables that were changed (--help-tunables lists
        // them all). Full: every one of them with its current value.
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                o,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"tunables".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    if full {
                        TunableRegistry::all_json(t.p(), TunableRegistry::instance());
                    } else {
                        TunableRegistry::non_defaults_json(t.p(), TunableRegistry::instance());
                    }
                    t.live()
                }),
            );
        }
        JsonObject::to_string(ret, o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToJsonClosure {
    pub _empty: u8,
}

impl ToJsonClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        strategy: basic_string_view<i8, CharTraitsI8>,
        params: *const JsonObject,
    ) {
        rt::object!(p = JsonObject::construct());
        JsonObject::add(
            p,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"strategy".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            strategy,
        );
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::add_raw(
                p,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"params".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::to_string(t.p(), params);
                    t.live()
                }),
            );
        }
        JsonObject::to_string(ret, p);
    }
}

impl FuzzConfig {
    /// The JSON part of load() alone (no flags, no prelude, no validation),
    /// for the selftest.
    pub unsafe fn load_json_for_test(json: *const JsonValue, config: *mut Self, error: *mut basic_string<i8>) -> bool {
        apply_json(json, config, error, std::ptr::null_mut::<VectorStringAllocator>())
    }

    /// Builds the configured selectors once to report an unknown strategy,
    /// parameter or weight name (called by Load).
    pub unsafe fn validate_selection(selection: *const SelectionSettings, error: *mut basic_string<i8>) -> bool {
        // Build every selector once, exactly as the fuzzer will, so that an
        // unknown strategy, parameter or weight name is reported before any
        // target is started.
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        build_selectors(selection, &raw mut built, error)
    }

    /// Documentation of the config file, for `redline help fuzz`.
    pub unsafe fn json_help(ret: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_with_s(ret, c"config file (--config=FILE or --config='{...}', JSON; flags override it, and it\noverrides --preset=NAME|FILE, a configuration per area in experimental/redline/presets;\n`redline fuzz --dump-config` prints the complete effective configuration with\nevery default, ready to be edited and passed back):\n  {\n    \"d8\": \"out/fuzzbuild/d8\", \"d8_args\": [\"--expose-gc\", ...],\n    \"d8_extra_args\": [\"--maglev\"],  // appended to d8_args (like --d8-extra-args)\n    \"randomize_d8_flags\": false,     // random extra d8 flags for each new d8 (flags.* tunables)\n    \"d8_flag_profile\": \"maglev\",    // the random flags: \"maglev\" or \"turbolev\"\n    \"timeout_ms\": 1000, \"jobs\": 8, \"seed\": 1, \"out_dir\": \"redline-out\",\n    \"imports\": [\"test/mjsunit\"], \"import_root\": \".\", \"prelude\": \"default\",\n    \"duration_sec\": 0, \"max_execs\": 0, \"stats_interval_sec\": 30,\n    \"introspect\": true, \"introspect_timeout_ms\": 20000,\n    \"syntax_check\": false,           // parse mutants in-process before executing them\n    \"stages\": {                       // the worker loop, stage by stage\n      \"pick\":     {\"stats\": true},\n      \"prefix\":   {\"enabled\": true, \"min_values\": 10, \"extra_values\": 5,\n                   \"from_scratch\": true},  // also prefix the empty program\n      \"mutate\":   {\"consecutive\": 5, \"rounds\": 0, \"log\": \"off\",\n                   \"scratch_codegen\": 3,  // CodeGen-only links from scratch\n                   \"capture\": {\"on\": [\"timeout\"], \"mutators\": [\"Splice\"], \"max\": 50}},\n      \"check\":    {\"min_reruns\": 5, \"min_stable_reruns\": 1, \"max_reruns\": 50,\n                   \"flaky_threshold\": 50, \"capture\": {\"on\": [\"flaky\"], \"max\": 20}},\n      \"minimize\": {\"enabled\": true, \"max_tests\": 300, \"max_time_ms\": 30000,\n                   \"max_rounds\": 3, \"target_time_ms\": 6000, \"min_tests\": 40,\n                   \"probe_timeout_factor\": 5, \"probe_timeout_extra_ms\": 20,\n                   \"probe_timeout_min_ms\": 50, \"verify_attempts\": 3,\n                   \"reducers\": [\"statements\", \"unwrap\", \"lists\", \"expressions\"]},\n      \"publish\":  {\"save_corpus\": true}\n    },\n    \"minimize_crashes\": true, \"minimize_imports\": false,\n    \"crash_reruns\": 3, \"crash_reruns_stop_after\": 2, \"max_crashes_per_signature\": 5,\n    \"minimize_crashes_per_signature\": 2, \"crash_history\": 100,\n    \"crash_history_budget_sec\": 90, \"crash_bundle_runs\": 3,\n    \"crash_minimizer\": {\"max_tests\": 1000, \"max_time_ms\": 120000, \"max_rounds\": 4,\n                        \"target_time_ms\": 30000, \"min_tests\": 200},\n    \"import_all\": false, \"initial_programs\": 32, \"save_corpus\": true,\n    \"init\": {\"strategy\": \"import\",      // or \"generate\" with {\"programs\": N}\n             \"params\": {\"paths\": [\"test/mjsunit\"], \"root\": \".\",\n                        \"keep\": \"new-coverage\", \"minimize\": false}},  // keep: or \"all\"\n    \"accept\": {\"strategy\": \"new-edges\"},\n    \"selection\": {\n      \"seeds\":      {\"strategy\": \"uniform\"},\n      \"partners\":   {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 4}},\n      \"mutators\":   {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n      \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}\n    }\n  }\n\n  Every stage takes \"log\": \"events\"|\"off\" (one JSONL event per occurrence),\n  \"capture\": {\"on\": [trigger, ...], \"mutators\": [...], \"max\": N} (save the\n  programs of the stage to OUT/captures/<stage>/ when a trigger fires; triggers:\n  mutate: timeout crash failed invalid noop interesting; check: flaky timeout;\n  minimize: rejected timeout; prefix: noop) and \"stats\": true|false (row in the\n  stages table). Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (';' between\n  rules), --stage-log=STAGE[,..]. The flat keys consecutive_mutations, mutation_rounds,\n  min_reruns, min_stable_reruns, max_reruns, flaky_threshold, value_prefix, minimize,\n  minimizer, save_corpus are still accepted as shorthands for the stage parameters.\n\n  \"tunables\": {\"name\": value} sets the numbers inside generators, mutators and\n  reducers (also --tunable=name=value,...); redline fuzz --help-tunables lists\n  them with defaults, ranges and documentation. Unknown names and values outside\n  the range are errors.\n\n  \"init\" sets imports, import_root, import_all and minimize_imports (generate\n  clears the imports); the flags --import, --import-all, --initial-programs set the\n  same values. \"accept\" names the corpus admission criterion (new-edges only).\n  stages.minimize.reducers lists the reducers in order (also truncate, dataflow);\n  without it the four above run. Unknown names are errors.\n\n  Shorthands: \"scheduler\": NAME (= selection.seeds.strategy), \"mutators\" and\n  \"generators\": {\"Name\": weight} (= params.weights of the weighted strategy;\n  weight 0 disables). Unknown strategies, parameters and names are errors.\n\n  Selection strategies and their parameters (name = default  description):\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _help = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            SelectorRegistry::<Program>::help(
                t.p(),
                SelectorRegistry::<Program>::instance(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"seeds / partners".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            SelectorRegistry::<Mutator>::help(
                t.p(),
                SelectorRegistry::<Mutator>::instance(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mutators".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            SelectorRegistry::<Generator>::help(
                t.p(),
                SelectorRegistry::<Generator>::instance(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"generators".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        // The amplify step of crash triage (DESIGN.md 5.8), from its registry.
        <basic_string<i8>>::add_assign_2(ret, c"\n  \"amplify\": {\"strategy\": NAME, \"params\": {...}} searches d8 flags that reproduce a crash\n  that does not reproduce alone (default strategy: flags):\n".as_ptr());
        {
            rt::object!(VectorAmplifyStrategyInfo, range = amplify_strategies());
            for info in rt::each(VectorAmplifyStrategyInfo::begin(range).__i, VectorAmplifyStrategyInfo::end(range).__i)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"    %.*s: %.*s\n".as_ptr(),
                        rt::va!(
                            (*info).name.size() as i32,
                            (*info).name.data(),
                            (*info).doc.size() as i32,
                            (*info).doc.data()
                        ),
                    );
                    <basic_string<i8>>::add_assign(ret, t.live());
                }
                for p in rt::each(
                    VectorParamSpec::begin_const(&raw const (*info).params).__i,
                    VectorParamSpec::end_const(&raw const (*info).params).__i,
                ) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"      %.*s = %.*s  %.*s\n".as_ptr(),
                            rt::va!(
                                (*p).name.size() as i32,
                                (*p).name.data(),
                                (*p).default_value.size() as i32,
                                (*p).default_value.data(),
                                (*p).doc.size() as i32,
                                (*p).doc.data()
                            ),
                        );
                        <basic_string<i8>>::add_assign(ret, t.live());
                    }
                }
            }
        }
        core::mem::forget(_help);
    }
}
