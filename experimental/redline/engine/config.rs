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
    ParamSpec, SelectionConfig, Selector, SelectorRegistry, join_names, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::feature_weights::FeatureWeightsParams;
use crate::experimental::redline::engine::stages;
use crate::experimental::redline::engine::amplifier::{
    AmplifyStrategy, AmplifyStrategyInfo, amplify_strategies, create_amplify_strategy,
};
use crate::experimental::redline::engine::d8_flags::{D8FlagProfile, parse_d8_flag_profile};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::engine::stages::{CaptureRule, NUM_STAGES, Stage, StageOptions, parse_stage};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::imports::{__errno_location, access, getenv, strerror, strtod};
use crate::lib::algorithm::{find, find_wrap_iter_2};
use crate::lib::ctype::isspace;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    UniquePtrGeneratorSelector, UniquePtrMutatorSelector, UniquePtrProgram, allocator, default_delete, eq_unique_ptr,
    unique_ptr,
};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str_copy, add_str_string, eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorReducer, VectorStringPairF64, VectorStringPairJsonValue, VectorStringPairString, vector};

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
    pub prelude: string,
    /// "default", "none" or the file it came from
    pub prelude_source: string,
    /// Flags for the in-process V8 (syntax oracle). Must accept everything the
    /// target accepts: natives syntax and staged language features.
    pub v8_flags: string,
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
    pub out_dir: string,
    /// .js files or directories
    pub imports: vector<string, allocator<string>>,
    /// base for load("...") paths (default: cwd)
    pub import_root: string,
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
    pub accept_strategy: string,
    /// The "amplify" block (DESIGN.md 5.8): the strategy that searches extra
    /// d8 flags for a crash that does not reproduce in a fresh target, and its
    /// params as JSON text (engine/amplifier.h). "none" turns the step off.
    pub amplify_strategy: string,
    pub amplify_params: string,
    /// The "coverage" block: coverage counters and change-based fuzzing
    /// (exec/coverage.h, corpus/feature_weights.h). They need a d8 built with
    /// sanitizer_coverage_flags="inline-8bit-counters,pc-table". `targets_file`
    /// is a file of tools/change_targets.py (empty: no targets).
    pub targets_file: string,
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
    pub d8_flag_profile: string,
    /// Coverage counters: the minimizer keeps only the new code edges and the
    /// target features of a program (Worker::minimization_property).
    pub minimize_code_edges: bool,
    pub feature_weights: FeatureWeightsParams,
    pub minimizer: MinimizerOptions,
    /// The minimizer's reducers, in the order they run (stages.minimize.reducers).
    /// Empty: the default order (Minimizer::default_order).
    pub minimizer_reducers: vector<string, allocator<string>>,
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
        (*this).prelude = string::new();
        (*this).prelude_source = string::new();
        (*this).v8_flags =
            string::with_s(c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).syntax_check = false;
        (*this).jobs = 1;
        (*this).seed = 0;
        (*this).out_dir = string::with_s(c"redline-out".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).imports = vector::<string, allocator<string>>::new();
        (*this).import_root = string::new();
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
        (*this).accept_strategy = string::with_s(c"new-edges".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).amplify_strategy = string::with_s(c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).amplify_params = string::with_s(c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).targets_file = string::new();
        (*this).watch_optimized = true;
        (*this).focus = true;
        (*this).harvest_crashes = true;
        (*this).randomize_d8_flags = false;
        (*this).d8_flag_profile = string::with_s(c"maglev".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).minimize_code_edges = true;
        (*this).feature_weights = FeatureWeightsParams::new();
        (*this).minimizer = MinimizerOptions::new();
        (*this).minimizer_reducers = vector::<string, allocator<string>>::new();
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TargetOptions::construct_copy(&raw mut (*this).target, &raw const (*other).target);
        (*this).prelude = string::new_copy(&raw const (*other).prelude);
        (*this).prelude_source = string::new_copy(&raw const (*other).prelude_source);
        (*this).v8_flags = string::new_copy(&raw const (*other).v8_flags);
        (*this).syntax_check = (*other).syntax_check;
        (*this).jobs = (*other).jobs;
        (*this).seed = (*other).seed;
        (*this).out_dir = string::new_copy(&raw const (*other).out_dir);
        (*this).imports = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).imports);
        (*this).import_root = string::new_copy(&raw const (*other).import_root);
        (*this).duration_sec = (*other).duration_sec;
        (*this).max_execs = (*other).max_execs;
        (*this).stats_interval_sec = (*other).stats_interval_sec;
        (*this).component_stats = (*other).component_stats;
        (*this).save_corpus = (*other).save_corpus;
        (*this).quiet = (*other).quiet;
        (*this).introspect = (*other).introspect;
        (*this).introspect_timeout_ms = (*other).introspect_timeout_ms;
        (*this).consecutive_mutations = (*other).consecutive_mutations;
        (*this).mutation_rounds = (*other).mutation_rounds;
        (*this).min_reruns = (*other).min_reruns;
        (*this).min_stable_reruns = (*other).min_stable_reruns;
        (*this).max_reruns = (*other).max_reruns;
        (*this).flaky_threshold = (*other).flaky_threshold;
        (*this).value_prefix = (*other).value_prefix;
        (*this).prefix_min_values = (*other).prefix_min_values;
        (*this).prefix_extra_values = (*other).prefix_extra_values;
        (*this).prefix_from_scratch = (*other).prefix_from_scratch;
        (*this).scratch_codegen_links = (*other).scratch_codegen_links;
        (*this).minimize = (*other).minimize;
        (*this).probe_timeout_factor = (*other).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*other).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*other).probe_timeout_min_ms;
        (*this).verify_attempts = (*other).verify_attempts;
        (*this).minimize_crashes = (*other).minimize_crashes;
        (*this).minimize_imports = (*other).minimize_imports;
        (*this).import_all = (*other).import_all;
        (*this).initial_programs = (*other).initial_programs;
        (*this).accept_strategy = string::new_copy(&raw const (*other).accept_strategy);
        (*this).amplify_strategy = string::new_copy(&raw const (*other).amplify_strategy);
        (*this).amplify_params = string::new_copy(&raw const (*other).amplify_params);
        (*this).targets_file = string::new_copy(&raw const (*other).targets_file);
        (*this).watch_optimized = (*other).watch_optimized;
        (*this).focus = (*other).focus;
        (*this).harvest_crashes = (*other).harvest_crashes;
        (*this).randomize_d8_flags = (*other).randomize_d8_flags;
        (*this).d8_flag_profile = string::new_copy(&raw const (*other).d8_flag_profile);
        (*this).minimize_code_edges = (*other).minimize_code_edges;
        (*this).feature_weights = (*other).feature_weights;
        (*this).minimizer = (*other).minimizer;
        (*this).minimizer_reducers =
            vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*other).minimizer_reducers);
        SelectionSettings::construct_copy(&raw mut (*this).selection, &raw const (*other).selection);
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).stages) {
            *(&raw mut (*this).stages as *mut StageOptions).add(i) =
                StageOptions::new_copy((&raw const (*other).stages as *const StageOptions).add(i));
            i = i.wrapping_add(1);
        }
        (*this).crash_reruns = (*other).crash_reruns;
        (*this).crash_reruns_stop_after = (*other).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*other).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*other).minimize_crashes_per_signature;
        (*this).crash_history = (*other).crash_history;
        (*this).crash_history_budget_sec = (*other).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*other).crash_bundle_runs;
        (*this).crash_minimizer = (*other).crash_minimizer;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TargetOptions::construct_move(&raw mut (*this).target, &raw mut (*other).target);
        (*this).prelude = string::new_move(&raw mut (*other).prelude);
        (*this).prelude_source = string::new_move(&raw mut (*other).prelude_source);
        (*this).v8_flags = string::new_move(&raw mut (*other).v8_flags);
        (*this).syntax_check = (*other).syntax_check;
        (*this).jobs = (*other).jobs;
        (*this).seed = (*other).seed;
        (*this).out_dir = string::new_move(&raw mut (*other).out_dir);
        (*this).imports = vector::<string, allocator<string>>::new_move(&raw mut (*other).imports);
        (*this).import_root = string::new_move(&raw mut (*other).import_root);
        (*this).duration_sec = (*other).duration_sec;
        (*this).max_execs = (*other).max_execs;
        (*this).stats_interval_sec = (*other).stats_interval_sec;
        (*this).component_stats = (*other).component_stats;
        (*this).save_corpus = (*other).save_corpus;
        (*this).quiet = (*other).quiet;
        (*this).introspect = (*other).introspect;
        (*this).introspect_timeout_ms = (*other).introspect_timeout_ms;
        (*this).consecutive_mutations = (*other).consecutive_mutations;
        (*this).mutation_rounds = (*other).mutation_rounds;
        (*this).min_reruns = (*other).min_reruns;
        (*this).min_stable_reruns = (*other).min_stable_reruns;
        (*this).max_reruns = (*other).max_reruns;
        (*this).flaky_threshold = (*other).flaky_threshold;
        (*this).value_prefix = (*other).value_prefix;
        (*this).prefix_min_values = (*other).prefix_min_values;
        (*this).prefix_extra_values = (*other).prefix_extra_values;
        (*this).prefix_from_scratch = (*other).prefix_from_scratch;
        (*this).scratch_codegen_links = (*other).scratch_codegen_links;
        (*this).minimize = (*other).minimize;
        (*this).probe_timeout_factor = (*other).probe_timeout_factor;
        (*this).probe_timeout_extra_ms = (*other).probe_timeout_extra_ms;
        (*this).probe_timeout_min_ms = (*other).probe_timeout_min_ms;
        (*this).verify_attempts = (*other).verify_attempts;
        (*this).minimize_crashes = (*other).minimize_crashes;
        (*this).minimize_imports = (*other).minimize_imports;
        (*this).import_all = (*other).import_all;
        (*this).initial_programs = (*other).initial_programs;
        (*this).accept_strategy = string::new_move(&raw mut (*other).accept_strategy);
        (*this).amplify_strategy = string::new_move(&raw mut (*other).amplify_strategy);
        (*this).amplify_params = string::new_move(&raw mut (*other).amplify_params);
        (*this).targets_file = string::new_move(&raw mut (*other).targets_file);
        (*this).watch_optimized = (*other).watch_optimized;
        (*this).focus = (*other).focus;
        (*this).harvest_crashes = (*other).harvest_crashes;
        (*this).randomize_d8_flags = (*other).randomize_d8_flags;
        (*this).d8_flag_profile = string::new_move(&raw mut (*other).d8_flag_profile);
        (*this).minimize_code_edges = (*other).minimize_code_edges;
        (*this).feature_weights = (*other).feature_weights;
        (*this).minimizer = (*other).minimizer;
        (*this).minimizer_reducers =
            vector::<string, allocator<string>>::new_move(&raw mut (*other).minimizer_reducers);
        SelectionSettings::construct_move(&raw mut (*this).selection, &raw mut (*other).selection);
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).stages) {
            *(&raw mut (*this).stages as *mut StageOptions).add(i) =
                StageOptions::new_move((&raw mut (*other).stages as *mut StageOptions).add(i));
            i = i.wrapping_add(1);
        }
        (*this).crash_reruns = (*other).crash_reruns;
        (*this).crash_reruns_stop_after = (*other).crash_reruns_stop_after;
        (*this).max_crashes_per_signature = (*other).max_crashes_per_signature;
        (*this).minimize_crashes_per_signature = (*other).minimize_crashes_per_signature;
        (*this).crash_history = (*other).crash_history;
        (*this).crash_history_budget_sec = (*other).crash_history_budget_sec;
        (*this).crash_bundle_runs = (*other).crash_bundle_runs;
        (*this).crash_minimizer = (*other).crash_minimizer;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).stages as *mut StageOptions, rt::len(&raw const (*this).stages));
        SelectionSettings::destroy(&raw mut (*this).selection);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).minimizer_reducers);
        string::destroy(&raw mut (*this).d8_flag_profile);
        string::destroy(&raw mut (*this).targets_file);
        string::destroy(&raw mut (*this).amplify_params);
        string::destroy(&raw mut (*this).amplify_strategy);
        string::destroy(&raw mut (*this).accept_strategy);
        string::destroy(&raw mut (*this).import_root);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).imports);
        string::destroy(&raw mut (*this).out_dir);
        string::destroy(&raw mut (*this).v8_flags);
        string::destroy(&raw mut (*this).prelude_source);
        string::destroy(&raw mut (*this).prelude);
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
        (*this).seeds = SelectionConfig::new();
        (*this).partners = SelectionConfig::new();
        (*this).mutators = SelectionConfig::new();
        (*this).generators = SelectionConfig::new();
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).seeds = SelectionConfig::new_copy(&raw const (*other).seeds);
        (*this).partners = SelectionConfig::new_copy(&raw const (*other).partners);
        (*this).mutators = SelectionConfig::new_copy(&raw const (*other).mutators);
        (*this).generators = SelectionConfig::new_copy(&raw const (*other).generators);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).seeds = SelectionConfig::new_move(&raw mut (*other).seeds);
        (*this).partners = SelectionConfig::new_move(&raw mut (*other).partners);
        (*this).mutators = SelectionConfig::new_move(&raw mut (*other).mutators);
        (*this).generators = SelectionConfig::new_move(&raw mut (*other).generators);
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
    pub unsafe fn stage_mut(this: *mut Self, s: Stage) -> *mut StageOptions {
        (&raw mut (*this).stages as *mut StageOptions).offset(s as isize)
    }

    #[inline]
    pub unsafe fn stage(this: *const Self, s: Stage) -> *const StageOptions {
        (&raw const (*this).stages as *const StageOptions).offset(s as isize)
    }
}

impl rt::Destroy for FuzzConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzConfig) { FuzzConfig::destroy(this) }
}

pub unsafe fn split_whitespace(ret: *mut vector<string, allocator<string>>, text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < string::size(text) {
        while i < string::size(text) && isspace(*string::index(text, i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < string::size(text) && isspace(*string::index(text, i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            {
                rt::temp!(t, string);
                string::substr(t.p(), text, start, i.wrapping_sub(start));
                vector::<string, allocator<string>>::push_back(ret, t.live());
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
pub unsafe fn read_init_config(init: *const JsonValue, c: *mut FuzzConfig, error: *mut string) -> bool {
    if JsonValue::is_null(init) {
        return true;
    }
    rt::scoped!(
        string,
        usage = string::with_s(
            c"config: \"init\" must be {\"strategy\": \"generate\"|\"import\", \"params\": {...}}".as_ptr(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if !JsonValue::is_object(init) {
        string::assign_str_str_2(error, &raw const usage);
        return false;
    }
    let range = JsonValue::as_object(init);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) && !eq_str(key, c"params".as_ptr()) {
            string::assign_str_str_2(error, &raw const usage);
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    rt::object!(
        string,
        strategy = JsonValue::get_string(
            init,
            string_view::of(c"strategy"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
        )
    );
    let params = JsonValue::get(init, string_view::of(c"params"));
    if !JsonValue::is_null(params) && !JsonValue::is_object(params) {
        string::assign_str_str_2(error, &raw const usage);
        return false;
    }
    rt::scoped!(vector<string, allocator<string>>, allowed = vector::<string, allocator<string>>::new());
    if eq_str(strategy, c"generate".as_ptr()) {
        vector::<string, allocator<string>>::assign_initializer_list_initializer_list_2(
            &raw mut allowed,
            initializer_list::<string>::of(
                &rt::scoped([string::with_s(c"programs".as_ptr(), rt::zeroed!(allocator<i8>))]).0,
            ),
        );
    } else if eq_str(strategy, c"import".as_ptr()) {
        vector::<string, allocator<string>>::assign_initializer_list_initializer_list_2(
            &raw mut allowed,
            initializer_list::<string>::of(
                &rt::scoped([
                    string::with_s(c"paths".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"root".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"keep".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"minimize".as_ptr(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            ),
        );
    } else {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    add_str_copy(t.p(), c"config: unknown init strategy \"".as_ptr(), strategy);
                    t.live()
                },
                c"\" (known: generate, import)".as_ptr(),
            );
            string::assign_move(error, t_2.live());
        }
        return false;
    }
    if JsonValue::is_object(params) {
        let range_2 = JsonValue::as_object(params);
        let mut begin_2 = VectorStringPairJsonValue::begin(range_2);
        let end_2 = VectorStringPairJsonValue::end(range_2);
        while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = &raw const (*parts).first;
            if eq_wrap_iter::<string>(
                find_wrap_iter_2::<string, string>(
                    vector::<string, allocator<string>>::begin_mut(&raw mut allowed),
                    vector::<string, allocator<string>>::end_mut(&raw mut allowed),
                    key,
                ),
                vector::<string, allocator<string>>::end_mut(&raw mut allowed),
            ) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    string_printf(
                        t_2.p(),
                        c"config: unknown parameter \"%s\" of init strategy \"%s\" (known: %s)".as_ptr(),
                        rt::va!(
                            string::c_str(key),
                            string::c_str(strategy),
                            string::c_str({
                                join_names(t.p(), &raw const allowed);
                                t.live()
                            })
                        ),
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin_2);
        }
    }
    if eq_str(strategy, c"generate".as_ptr()) {
        vector::<string, allocator<string>>::clear_2(&raw mut (*c).imports);
        if JsonValue::is_object(params) {
            (*c).initial_programs =
                JsonValue::get_int(params, string_view::of(c"programs"), (*c).initial_programs as isize) as i32;
        }
        return true;
    }
    if !JsonValue::is_object(params) {
        return true;
    }
    let paths = JsonValue::get(params, string_view::of(c"paths"));
    if !JsonValue::is_null(paths) {
        if !JsonValue::is_array(paths) {
            string::assign_str_2(error, c"config: init.params.paths must be a list of files or directories".as_ptr());
            return false;
        }
        vector::<string, allocator<string>>::clear_2(&raw mut (*c).imports);
        let range_2 = JsonValue::as_array(paths);
        for path in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range_2).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range_2).__i,
        ) {
            if !JsonValue::is_string(path) {
                string::assign_str_2(
                    error,
                    c"config: init.params.paths must be a list of files or directories".as_ptr(),
                );
                return false;
            }
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                &raw mut (*c).imports,
                JsonValue::as_string(path),
            );
        }
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            params,
            string_view::of(c"root"),
            string::to_string_view(&raw const (*c).import_root),
        );
        string::assign_move(&raw mut (*c).import_root, t.live());
    }
    (*c).minimize_imports = JsonValue::get_bool(params, string_view::of(c"minimize"), (*c).minimize_imports);
    if JsonValue::has(params, string_view::of(c"keep")) {
        rt::object!(
            string,
            keep = JsonValue::get_string(
                params,
                string_view::of(c"keep"),
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
            )
        );
        if !eq_str(keep, c"new-coverage".as_ptr()) && !eq_str(keep, c"all".as_ptr()) {
            string::assign_str_2(error, c"config: init.params.keep must be \"new-coverage\" or \"all\"".as_ptr());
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
pub unsafe fn read_accept_config(accept: *const JsonValue, c: *mut FuzzConfig, error: *mut string) -> bool {
    if JsonValue::is_null(accept) {
        return true;
    }
    if !JsonValue::is_object(accept) {
        string::assign_str_2(error, c"config: \"accept\" must be {\"strategy\": \"new-edges\"}".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(accept);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"config: unknown key \"".as_ptr(), key);
                        t.live()
                    },
                    c"\" in \"accept\" (known: strategy)".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    rt::object!(
        string,
        strategy = JsonValue::get_string(
            accept,
            string_view::of(c"strategy"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
        )
    );
    if !eq_str(strategy, c"new-edges".as_ptr()) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    add_str_copy(t.p(), c"config: unknown accept strategy \"".as_ptr(), strategy);
                    t.live()
                },
                c"\" (known: new-edges)".as_ptr(),
            );
            string::assign_move(error, t_2.live());
        }
        return false;
    }
    string::assign_str_str_2(&raw mut (*c).accept_strategy, strategy);
    true
}

/// "amplify": {"strategy": "flags"|"none", "params": {...}} (DESIGN.md 5.8).
/// The strategy validates its params when it is built.
pub unsafe fn read_amplify_config(amplify: *const JsonValue, c: *mut FuzzConfig, error: *mut string) -> bool {
    if JsonValue::is_null(amplify) {
        return true;
    }
    if !JsonValue::is_object(amplify) {
        string::assign_str_2(error, c"config: \"amplify\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(amplify);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        if !eq_str(key, c"strategy".as_ptr()) && !eq_str(key, c"params".as_ptr()) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"config: unknown key \"".as_ptr(), key);
                        t.live()
                    },
                    c"\" in \"amplify\" (known: strategy, params)".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    rt::object!(
        string,
        strategy = JsonValue::get_string(
            amplify,
            string_view::of(c"strategy"),
            string::to_string_view(&raw const (*c).amplify_strategy)
        )
    );
    let params = JsonValue::get(amplify, string_view::of(c"params"));
    rt::scoped!(string, why = string::new());
    if eq_unique_ptr::<AmplifyStrategy, default_delete<AmplifyStrategy>>(
        rt::scoped(create_amplify_strategy(string::to_string_view(strategy), params, &raw mut why)).0,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"config: ".as_ptr(), &raw const why);
            string::assign_move(error, t.live());
        }
        return false;
    }
    string::assign_str_str_2(&raw mut (*c).amplify_strategy, strategy);
    {
        rt::temp!(t, string);
        if JsonValue::is_null(params) {
            *t.p() = string::with_s(c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            JsonValue::to_string(t.p(), params);
        }
        string::assign_move(&raw mut (*c).amplify_params, t.live());
    }
    true
}

/// "coverage": {"targets": FILE, "watch_optimized": BOOL, "focus": BOOL,
/// "focus_optimized": BOOL, "drop_unfocused": BOOL, "target_boost": N,
/// "weights": {"builtins": N,
/// "optimized": N, "bucket": N, "unfocused": N}} (exec/coverage.h,
/// corpus/feature_weights.h).
pub unsafe fn read_coverage_config(coverage: *const JsonValue, c: *mut FuzzConfig, error: *mut string) -> bool {
    if JsonValue::is_null(coverage) {
        return true;
    }
    if !JsonValue::is_object(coverage) {
        string::assign_str_2(error, c"config: \"coverage\" must be an object".as_ptr());
        return false;
    }
    let range = JsonValue::as_object(coverage);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(t_2.p(), {
                    add_str_copy(t.p(), c"config: unknown key \"".as_ptr(), key);
                    t.live()
                }, c"\" in \"coverage\" (known: targets, watch_optimized, focus, focus_optimized, drop_unfocused, target_boost, weights)".as_ptr());
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            coverage,
            string_view::of(c"targets"),
            string::to_string_view(&raw const (*c).targets_file),
        );
        string::assign_move(&raw mut (*c).targets_file, t.live());
    }
    (*c).watch_optimized = JsonValue::get_bool(coverage, string_view::of(c"watch_optimized"), (*c).watch_optimized);
    (*c).focus = JsonValue::get_bool(coverage, string_view::of(c"focus"), (*c).focus);
    let w = &raw mut (*c).feature_weights;
    (*w).optimized_in_focus =
        JsonValue::get_bool(coverage, string_view::of(c"focus_optimized"), (*w).optimized_in_focus);
    (*w).drop_unfocused = JsonValue::get_bool(coverage, string_view::of(c"drop_unfocused"), (*w).drop_unfocused);
    (*w).target_boost = JsonValue::get_number(coverage, string_view::of(c"target_boost"), (*w).target_boost);
    let weights = JsonValue::get(coverage, string_view::of(c"weights"));
    if !JsonValue::is_null(weights) {
        if !JsonValue::is_object(weights) {
            string::assign_str_2(error, c"config: \"coverage.weights\" must be an object".as_ptr());
            return false;
        }
        let range_2 = JsonValue::as_object(weights);
        let mut begin_2 = VectorStringPairJsonValue::begin(range_2);
        let end_2 = VectorStringPairJsonValue::end(range_2);
        while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = &raw const (*parts).first;
            if !eq_str(key, c"builtins".as_ptr())
                && !eq_str(key, c"optimized".as_ptr())
                && !eq_str(key, c"bucket".as_ptr())
                && !eq_str(key, c"unfocused".as_ptr())
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"config: unknown key \"".as_ptr(), key);
                            t.live()
                        },
                        c"\" in \"coverage.weights\" (known: builtins, optimized, bucket, unfocused)".as_ptr(),
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin_2);
        }
        (*w).builtins = JsonValue::get_number(weights, string_view::of(c"builtins"), (*w).builtins);
        (*w).optimized = JsonValue::get_number(weights, string_view::of(c"optimized"), (*w).optimized);
        (*w).bucket = JsonValue::get_number(weights, string_view::of(c"bucket"), (*w).bucket);
        (*w).unfocused = JsonValue::get_number(weights, string_view::of(c"unfocused"), (*w).unfocused);
    }
    {
        rt::local!(t, [f64; 5]);
        *(t as *mut f64) = (*w).target_boost;
        *(t as *mut f64).add(1) = (*w).builtins;
        *(t as *mut f64).add(2) = (*w).optimized;
        *(t as *mut f64).add(3) = (*w).bucket;
        *(t as *mut f64).add(4) = (*w).unfocused;
        let range_2 = initializer_list::<f64>::of(t);
        for x in rt::values(range_2.begin(), range_2.end()) {
            if !isfinite_f64(x) || x < 0.0 {
                string::assign_str_2(error, c"config: the coverage weights must be finite and >= 0".as_ptr());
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
    error: *mut string,
) -> bool {
    let value = JsonValue::get(object, string_view::from_s(point));
    if JsonValue::is_null(value) {
        return true;
    }
    if JsonValue::is_string(value) {
        string::assign_str_str_2(&raw mut (*out).strategy, JsonValue::as_string(value));
        return true;
    }
    if !JsonValue::is_object(value) {
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"config: \"selection.%s\" must be {\"strategy\": NAME, \"params\": {...}}".as_ptr(),
                rt::va!(point),
            );
            string::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(value);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let key = &raw const (*parts).first;
        let member = &raw const (*parts).second;
        if eq_str(key, c"strategy".as_ptr()) {
            if !JsonValue::is_string(member) {
                {
                    rt::temp!(t, string);
                    string_printf(
                        t.p(),
                        c"config: \"selection.%s.strategy\" must be a string".as_ptr(),
                        rt::va!(point),
                    );
                    string::assign_move(error, t.live());
                }
                return false;
            }
            string::assign_str_str_2(&raw mut (*out).strategy, JsonValue::as_string(member));
        } else if eq_str(key, c"params".as_ptr()) {
            if !JsonValue::is_object(member) {
                {
                    rt::temp!(t, string);
                    string_printf(t.p(), c"config: \"selection.%s.params\" must be an object".as_ptr(), rt::va!(point));
                    string::assign_move(error, t.live());
                }
                return false;
            }
            JsonValue::assign(&raw mut (*out).params, member);
        } else {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"config: unknown key \"%s\" in \"selection.%s\"".as_ptr(),
                    rt::va!(string::c_str(key), point),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    true
}

/// Merges name -> weight pairs into cfg->params.weights (later pairs win).
/// JsonValue has no setters, so the object is rebuilt as text and parsed.
pub unsafe fn add_weight_overrides(
    cfg: *mut SelectionConfig,
    pairs: *const VectorStringPairF64,
    error: *mut string,
) -> bool {
    if VectorStringPairF64::empty(pairs) {
        return true;
    }
    rt::scoped!(VectorStringPairF64, merged = VectorStringPairF64::new());
    if !read_weight_overrides(&raw const (*cfg).params, &raw mut merged, error) {
        return false;
    }
    let mut begin = VectorStringPairF64::begin(pairs);
    let end = VectorStringPairF64::end(pairs);
    while !eq_wrap_iter_wrap_iter::<pair<string, f64>>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let weight = &raw const (*parts).second;
        let mut replaced = false;
        for existing in rt::each(
            VectorStringPairF64::begin_mut(&raw mut merged).__i,
            VectorStringPairF64::end_mut(&raw mut merged).__i,
        ) {
            if eq(&raw const (*existing).first, name) {
                (*existing).second = *weight;
                replaced = true;
            }
        }
        if !replaced {
            VectorStringPairF64::emplace_back::<*const string, *const f64, *const string, *const f64>(
                &raw mut merged,
                name,
                weight,
            );
        }
        __wrap_iter::<*const pair<string, f64>>::inc(&raw mut begin);
    }
    rt::scoped!(JsonObject, weights = JsonObject::new());
    let mut begin_2 = VectorStringPairF64::begin_mut(&raw mut merged);
    let end_2 = VectorStringPairF64::end_mut(&raw mut merged);
    while !eq_wrap_iter::<pair<string, f64>>(begin_2, end_2) {
        let parts = begin_2.deref() as *const pair<string, f64>;
        let name = &raw const (*parts).first;
        let weight = &raw const (*parts).second;
        JsonObject::add_f64(&raw mut weights, string::to_string_view(name), *weight);
        __wrap_iter::<*mut pair<string, f64>>::inc(&raw mut begin_2);
    }
    rt::scoped!(JsonObject, params = JsonObject::new());
    if JsonValue::is_object(&raw const (*cfg).params) {
        let range = JsonValue::as_object(&raw const (*cfg).params);
        let mut begin_3 = VectorStringPairJsonValue::begin(range);
        let end_3 = VectorStringPairJsonValue::end(range);
        while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin_3, end_3) {
            let parts = begin_3.deref();
            let key = &raw const (*parts).first;
            let member = &raw const (*parts).second;
            if !eq_str(key, c"weights".as_ptr()) {
                {
                    rt::temp!(t, string);
                    JsonObject::add_raw(
                        &raw mut params,
                        string::to_string_view(key),
                        string::to_string_view({
                            JsonValue::to_string(t.p(), member);
                            t.live()
                        }),
                    );
                }
            }
            __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin_3);
        }
    }
    {
        rt::temp!(t, string);
        JsonObject::add_raw(
            &raw mut params,
            string_view::of(c"weights"),
            string::to_string_view({
                JsonObject::to_string(t.p(), &raw const weights);
                t.live()
            }),
        );
    }
    {
        rt::temp!(t, string);
        JsonObject::to_string(t.p(), &raw const params);
        JsonValue::parse(string::to_string_view(t.live()), &raw mut (*cfg).params, error)
    }
}

/// Reads the legacy {"Name": weight} object under `key` into `pairs`.
pub unsafe fn read_legacy_weights(
    object: *const JsonValue,
    key: *const i8,
    pairs: *mut VectorStringPairF64,
    error: *mut string,
) -> bool {
    let weights = JsonValue::get(object, string_view::from_s(key));
    if JsonValue::is_null(weights) {
        return true;
    }
    if !JsonValue::is_object(weights) {
        {
            rt::temp!(t, string);
            string_printf(t.p(), c"config: \"%s\" must be an object of name -> weight".as_ptr(), rt::va!(key));
            string::assign_move(error, t.live());
        }
        return false;
    }
    let range = JsonValue::as_object(weights);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let name = &raw const (*parts).first;
        let value = &raw const (*parts).second;
        if !JsonValue::is_number(value) || JsonValue::as_number(value) < 0.0 {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"config: weight of \"%s\" must be a non-negative number".as_ptr(),
                    rt::va!(string::c_str(name)),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
        VectorStringPairF64::emplace_back::<*const string, *mut f64, *const string, f64>(
            pairs,
            name,
            &mut JsonValue::as_number(value),
        );
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    true
}

pub unsafe fn selection_config_json(ret: *mut string, cfg: *const SelectionConfig, default_name: string_view) {
    rt::scoped!(JsonObject, o = JsonObject::new());
    JsonObject::add(
        &raw mut o,
        string_view::of(c"strategy"),
        string::to_string_view(
            &rt::scoped(if string::empty(&raw const (*cfg).strategy) {
                string::with_t(default_name, rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(&raw const (*cfg).strategy)
            })
            .0,
        ),
    );
    {
        rt::temp!(t, string);
        JsonObject::add_raw(
            &raw mut o,
            string_view::of(c"params"),
            string::to_string_view({
                if JsonValue::is_null(&raw const (*cfg).params) {
                    *t.p() = string::with_s(c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    JsonValue::to_string(t.p(), &raw const (*cfg).params);
                }
                t.live()
            }),
        );
    }
    JsonObject::to_string(ret, &raw const o);
}

/// Parses "Name=W,Name2=W2" from the command line.
pub unsafe fn parse_weight_list(
    items: *const vector<string, allocator<string>>,
    out: *mut VectorStringPairF64,
    error: *mut string,
) -> bool {
    for item in rt::each(
        vector::<string, allocator<string>>::begin(items).__i,
        vector::<string, allocator<string>>::end(items).__i,
    ) {
        let eq = string::find_2(item, b'=' as i8, 0);
        if eq == usize::MAX || eq == 0 || eq + 1 >= string::size(item) {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"expected NAME=WEIGHT, got '%s'".as_ptr(), rt::va!(string::c_str(item)));
                string::assign_move(error, t.live());
            }
            return false;
        }
        let start = string::c_str(item).add(eq).add(1);
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let mut weight = strtod(start, &raw mut end);
        if end as *const i8 == start || *end != 0 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string_printf(
                    t_2.p(),
                    c"weight of '%s' must be a non-negative number, got '%s'".as_ptr(),
                    rt::va!(
                        string::c_str({
                            string::substr(t.p(), item, 0, eq);
                            t.live()
                        }),
                        start
                    ),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        {
            rt::temp!(t, string);
            string::substr(t.p(), item, 0, eq);
            VectorStringPairF64::emplace_back::<*mut string, *mut f64, string, *mut f64>(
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
    (*m).max_tests = JsonValue::get_int(object, string_view::of(c"max_tests"), (*m).max_tests as isize) as i32;
    (*m).max_time_ms = JsonValue::get_int(object, string_view::of(c"max_time_ms"), (*m).max_time_ms as isize) as usize;
    (*m).max_rounds = JsonValue::get_int(object, string_view::of(c"max_rounds"), (*m).max_rounds as isize) as i32;
    (*m).target_time_ms =
        JsonValue::get_int(object, string_view::of(c"target_time_ms"), (*m).target_time_ms as isize) as usize;
    (*m).min_tests = JsonValue::get_int(object, string_view::of(c"min_tests"), (*m).min_tests as isize) as i32;
}

pub unsafe fn minimizer_options_json(ret: *mut string, m: *const MinimizerOptions) {
    rt::scoped!(JsonObject, o = JsonObject::new());
    JsonObject::add_i32(&raw mut o, string_view::of(c"max_tests"), (*m).max_tests);
    JsonObject::add_usize(&raw mut o, string_view::of(c"max_time_ms"), (*m).max_time_ms);
    JsonObject::add_i32(&raw mut o, string_view::of(c"max_rounds"), (*m).max_rounds);
    JsonObject::add_usize(&raw mut o, string_view::of(c"target_time_ms"), (*m).target_time_ms);
    JsonObject::add_i32(&raw mut o, string_view::of(c"min_tests"), (*m).min_tests);
    JsonObject::to_string(ret, &raw const o);
}

// --- stages ----------------------------------------------------------------

/// Reads the three common knobs of a stage ("log", "capture", "stats").
pub unsafe fn read_stage_options(
    stage: Stage,
    object: *const JsonValue,
    out: *mut StageOptions,
    error: *mut string,
) -> bool {
    rt::scoped!(string, stage_name = string::with_t(stages::stage_name(stage), rt::zeroed!(allocator<i8>)));
    if JsonValue::has(object, string_view::of(c"log")) {
        let log = JsonValue::get(object, string_view::of(c"log"));
        if !JsonValue::is_string(log)
            || (!eq_str(JsonValue::as_string(log), c"events".as_ptr())
                && !eq_str(JsonValue::as_string(log), c"off".as_ptr()))
        {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"config: stages.".as_ptr(), &raw const stage_name);
                        t.live()
                    },
                    c".log must be \"events\" or \"off\"".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        (*out).events = eq_str(JsonValue::as_string(log), c"events".as_ptr());
    }
    if JsonValue::has(object, string_view::of(c"capture")) {
        rt::scoped!(string, detail = string::new());
        if !CaptureRule::from_json(
            stage,
            JsonValue::get(object, string_view::of(c"capture")),
            &raw mut (*out).capture,
            &raw mut detail,
        ) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_copy(
                    t_3.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"config: stages.".as_ptr(), &raw const stage_name);
                                t.live()
                            },
                            c": ".as_ptr(),
                        );
                        t_2.live()
                    },
                    &raw const detail,
                );
                string::assign_move(error, t_3.live());
            }
            return false;
        }
    }
    if JsonValue::has(object, string_view::of(c"stats")) {
        (*out).stats = JsonValue::get_bool(object, string_view::of(c"stats"), (*out).stats);
    }
    true
}

/// The names of a constant list of keys, for an error message.
pub unsafe fn join_keys(ret: *mut string, keys: initializer_list<string_view>) {
    join_names(
        ret,
        &rt::scoped(vector::<string, allocator<string>>::with_first_first_5::<*const string_view>(
            keys.begin(),
            keys.end(),
        ))
        .0,
    );
}

/// The "stages" block: every stage with its own parameters (which are the
/// policy fields of FuzzConfig) plus log/capture/stats.
pub unsafe fn read_stages(json: *const JsonValue, c: *mut FuzzConfig, error: *mut string) -> bool {
    let stages = JsonValue::get(json, string_view::of(c"stages"));
    if JsonValue::is_null(stages) {
        return true;
    }
    if !JsonValue::is_object(stages) {
        string::assign_str_2(error, c"config: \"stages\" must be an object".as_ptr());
        return false;
    }
    // Known parameter keys per stage; "log", "capture" and "stats" are
    // common to all.
    let range = JsonValue::as_object(stages);
    let mut begin = VectorStringPairJsonValue::begin(range);
    let end = VectorStringPairJsonValue::end(range);
    while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
        let parts = begin.deref();
        let stage_name = &raw const (*parts).first;
        let object = &raw const (*parts).second;
        let mut stage = Stage::Pick;
        if !parse_stage(string::to_string_view(stage_name), &raw mut stage) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"config: unknown stage \"".as_ptr(), stage_name);
                        t.live()
                    },
                    c"\" (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        if !JsonValue::is_object(object) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"config: stages.".as_ptr(), stage_name);
                        t.live()
                    },
                    c" must be an object".as_ptr(),
                );
                string::assign_move(error, t_2.live());
            }
            return false;
        }
        let keys = (READ_STAGES_KEYS.p() as *const initializer_list<string_view>).offset(stage as isize);
        let range_2 = JsonValue::as_object(object);
        let mut begin_2 = VectorStringPairJsonValue::begin(range_2);
        let end_2 = VectorStringPairJsonValue::end(range_2);
        while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin_2, end_2) {
            let parts_2 = begin_2.deref();
            let key = &raw const (*parts_2).first;
            let known =
                find::<string_view, string>((*READ_STAGES_COMMON.p()).begin(), (*READ_STAGES_COMMON.p()).end(), key)
                    != (*READ_STAGES_COMMON.p()).end()
                    || find::<string_view, string>((*keys).begin(), (*keys).end(), key) != (*keys).end();
            if !known {
                string::assign_str_2(error, c"config: unknown key \"".as_ptr());
                string::add_assign(error, key);
                string::add_assign_2(error, c"\" in stages.".as_ptr());
                string::add_assign(error, stage_name);
                string::add_assign_2(error, c" (known: ".as_ptr());
                {
                    rt::temp!(t, string);
                    join_keys(t.p(), *keys);
                    string::add_assign(error, t.live());
                }
                string::add_assign_2(error, if (*keys).size() == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() });
                {
                    rt::temp!(t, string);
                    join_keys(t.p(), *READ_STAGES_COMMON.p());
                    string::add_assign(error, t.live());
                }
                string::add_assign_i8(error, b')' as i8);
                return false;
            }
            __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin_2);
        }
        if !read_stage_options(stage, object, FuzzConfig::stage_mut(c, stage), error) {
            return false;
        }
        match stage {
            Stage::Pick => {}
            Stage::Prefix => {
                (*c).value_prefix = JsonValue::get_bool(object, string_view::of(c"enabled"), (*c).value_prefix);
                (*c).prefix_min_values =
                    JsonValue::get_int(object, string_view::of(c"min_values"), (*c).prefix_min_values as isize) as i32;
                (*c).prefix_extra_values =
                    JsonValue::get_int(object, string_view::of(c"extra_values"), (*c).prefix_extra_values as isize)
                        as i32;
                (*c).prefix_from_scratch =
                    JsonValue::get_bool(object, string_view::of(c"from_scratch"), (*c).prefix_from_scratch);
            }
            Stage::Mutate => {
                (*c).consecutive_mutations =
                    JsonValue::get_int(object, string_view::of(c"consecutive"), (*c).consecutive_mutations as isize)
                        as i32;
                (*c).mutation_rounds =
                    JsonValue::get_int(object, string_view::of(c"rounds"), (*c).mutation_rounds as isize) as i32;
                (*c).scratch_codegen_links = JsonValue::get_int(
                    object,
                    string_view::of(c"scratch_codegen"),
                    (*c).scratch_codegen_links as isize,
                ) as i32;
            }
            Stage::Check => {
                (*c).min_reruns =
                    JsonValue::get_int(object, string_view::of(c"min_reruns"), (*c).min_reruns as isize) as i32;
                (*c).min_stable_reruns =
                    JsonValue::get_int(object, string_view::of(c"min_stable_reruns"), (*c).min_stable_reruns as isize)
                        as i32;
                (*c).max_reruns =
                    JsonValue::get_int(object, string_view::of(c"max_reruns"), (*c).max_reruns as isize) as i32;
                (*c).flaky_threshold =
                    JsonValue::get_int(object, string_view::of(c"flaky_threshold"), (*c).flaky_threshold as isize)
                        as i32;
            }
            Stage::Minimize => {
                (*c).minimize = JsonValue::get_bool(object, string_view::of(c"enabled"), (*c).minimize);
                read_minimizer_options(object, &raw mut (*c).minimizer);
                (*c).probe_timeout_factor =
                    JsonValue::get_number(object, string_view::of(c"probe_timeout_factor"), (*c).probe_timeout_factor);
                (*c).probe_timeout_extra_ms = JsonValue::get_number(
                    object,
                    string_view::of(c"probe_timeout_extra_ms"),
                    (*c).probe_timeout_extra_ms,
                );
                (*c).probe_timeout_min_ms =
                    JsonValue::get_number(object, string_view::of(c"probe_timeout_min_ms"), (*c).probe_timeout_min_ms);
                (*c).verify_attempts =
                    JsonValue::get_int(object, string_view::of(c"verify_attempts"), (*c).verify_attempts as isize)
                        as i32;
                if JsonValue::has(object, string_view::of(c"reducers")) {
                    let list = JsonValue::get(object, string_view::of(c"reducers"));
                    if !JsonValue::is_array(list) {
                        string::assign_str_2(
                            error,
                            c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                        );
                        return false;
                    }
                    vector::<string, allocator<string>>::clear_2(&raw mut (*c).minimizer_reducers);
                    let range_3 = JsonValue::as_array(list);
                    for name in rt::each(
                        vector::<JsonValue, allocator<JsonValue>>::begin(range_3).__i,
                        vector::<JsonValue, allocator<JsonValue>>::end(range_3).__i,
                    ) {
                        if !JsonValue::is_string(name) {
                            string::assign_str_2(
                                error,
                                c"config: stages.minimize.reducers must be a list of reducer names".as_ptr(),
                            );
                            return false;
                        }
                        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                            &raw mut (*c).minimizer_reducers,
                            JsonValue::as_string(name),
                        );
                    }
                }
            }
            Stage::Publish => {
                (*c).save_corpus = JsonValue::get_bool(object, string_view::of(c"save_corpus"), (*c).save_corpus);
            }
        }
        __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
    }
    true
}

/// Known parameter keys per stage; "log", "capture" and "stats" are
/// common to all.
pub static READ_STAGES_COMMON: rt::Const<initializer_list<string_view>> =
    rt::Const::new(initializer_list::<string_view>::of(READ_STAGES_COMMON_VALUE.p()));

pub static READ_STAGES_COMMON_VALUE: rt::Const<[string_view; 3]> =
    rt::Const::new([string_view::of(c"log"), string_view::of(c"capture"), string_view::of(c"stats")]);

pub static READ_STAGES_KEYS: rt::Const<[initializer_list<string_view>; 6]> = rt::Const::new([
    initializer_list::<string_view> { __begin: std::ptr::null::<string_view>(), __size: 0 },
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE.p()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_2.p()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_3.p()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_4.p()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_5.p()),
]);

pub static READ_STAGES_KEYS_VALUE: rt::Const<[string_view; 4]> = rt::Const::new([
    string_view::of(c"enabled"),
    string_view::of(c"min_values"),
    string_view::of(c"extra_values"),
    string_view::of(c"from_scratch"),
]);

pub static READ_STAGES_KEYS_VALUE_2: rt::Const<[string_view; 3]> =
    rt::Const::new([string_view::of(c"consecutive"), string_view::of(c"rounds"), string_view::of(c"scratch_codegen")]);

pub static READ_STAGES_KEYS_VALUE_3: rt::Const<[string_view; 4]> = rt::Const::new([
    string_view::of(c"min_reruns"),
    string_view::of(c"min_stable_reruns"),
    string_view::of(c"max_reruns"),
    string_view::of(c"flaky_threshold"),
]);

pub static READ_STAGES_KEYS_VALUE_4: rt::Const<[string_view; 11]> = rt::Const::new([
    string_view::of(c"enabled"),
    string_view::of(c"max_tests"),
    string_view::of(c"max_time_ms"),
    string_view::of(c"max_rounds"),
    string_view::of(c"target_time_ms"),
    string_view::of(c"min_tests"),
    string_view::of(c"probe_timeout_factor"),
    string_view::of(c"probe_timeout_extra_ms"),
    string_view::of(c"probe_timeout_min_ms"),
    string_view::of(c"verify_attempts"),
    string_view::of(c"reducers"),
]);

pub static READ_STAGES_KEYS_VALUE_5: rt::Const<[string_view; 1]> = rt::Const::new([string_view::of(c"save_corpus")]);

pub unsafe fn stages_json(ret: *mut string, c: *const FuzzConfig) {
    let common = move |stage: Stage, o: *mut JsonObject| {
        let opt = FuzzConfig::stage(c, stage);
        JsonObject::add_str(
            o,
            string_view::of(c"log"),
            if (*opt).events { c"events".as_ptr() } else { c"off".as_ptr() },
        );
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                o,
                string_view::of(c"capture"),
                string::to_string_view({
                    CaptureRule::to_json(t.p(), &raw const (*opt).capture);
                    t.live()
                }),
            );
        }
        JsonObject::add_bool(o, string_view::of(c"stats"), (*opt).stats);
    };
    rt::scoped!(JsonObject, stages = JsonObject::new());
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        common(Stage::Pick, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"pick"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add_bool(&raw mut o, string_view::of(c"enabled"), (*c).value_prefix);
        JsonObject::add_bool(
            JsonObject::add_i32(
                JsonObject::add_i32(&raw mut o, string_view::of(c"min_values"), (*c).prefix_min_values),
                string_view::of(c"extra_values"),
                (*c).prefix_extra_values,
            ),
            string_view::of(c"from_scratch"),
            (*c).prefix_from_scratch,
        );
        common(Stage::Prefix, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"prefix"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add_i32(
            JsonObject::add_i32(
                JsonObject::add_i32(&raw mut o, string_view::of(c"consecutive"), (*c).consecutive_mutations),
                string_view::of(c"rounds"),
                (*c).mutation_rounds,
            ),
            string_view::of(c"scratch_codegen"),
            (*c).scratch_codegen_links,
        );
        common(Stage::Mutate, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"mutate"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add_i32(
            JsonObject::add_i32(&raw mut o, string_view::of(c"min_reruns"), (*c).min_reruns),
            string_view::of(c"min_stable_reruns"),
            (*c).min_stable_reruns,
        );
        JsonObject::add_i32(
            JsonObject::add_i32(&raw mut o, string_view::of(c"max_reruns"), (*c).max_reruns),
            string_view::of(c"flaky_threshold"),
            (*c).flaky_threshold,
        );
        common(Stage::Check, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"check"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add_bool(&raw mut o, string_view::of(c"enabled"), (*c).minimize);
        JsonObject::add_usize(
            JsonObject::add_i32(&raw mut o, string_view::of(c"max_tests"), (*c).minimizer.max_tests),
            string_view::of(c"max_time_ms"),
            (*c).minimizer.max_time_ms,
        );
        JsonObject::add_usize(
            JsonObject::add_i32(&raw mut o, string_view::of(c"max_rounds"), (*c).minimizer.max_rounds),
            string_view::of(c"target_time_ms"),
            (*c).minimizer.target_time_ms,
        );
        JsonObject::add_i32(&raw mut o, string_view::of(c"min_tests"), (*c).minimizer.min_tests);
        JsonObject::add_f64(
            JsonObject::add_f64(&raw mut o, string_view::of(c"probe_timeout_factor"), (*c).probe_timeout_factor),
            string_view::of(c"probe_timeout_extra_ms"),
            (*c).probe_timeout_extra_ms,
        );
        JsonObject::add_i32(
            JsonObject::add_f64(&raw mut o, string_view::of(c"probe_timeout_min_ms"), (*c).probe_timeout_min_ms),
            string_view::of(c"verify_attempts"),
            (*c).verify_attempts,
        );
        {
            // The effective order: without a configured list, the default one.
            rt::scoped!(vector<string, allocator<string>>, reducers = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*c).minimizer_reducers));
            if vector::<string, allocator<string>>::empty(&raw const reducers) {
                vector::<string, allocator<string>>::assign_first_string_view(
                    &raw mut reducers,
                    vector::<string_view, allocator<string_view>>::begin(Minimizer::default_order()),
                    vector::<string_view, allocator<string_view>>::end(Minimizer::default_order()),
                );
            }
            JsonObject::add_array_string(&raw mut o, string_view::of(c"reducers"), &raw const reducers);
        }
        common(Stage::Minimize, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"minimize"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add_bool(&raw mut o, string_view::of(c"save_corpus"), (*c).save_corpus);
        common(Stage::Publish, &raw mut o);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut stages,
                string_view::of(c"publish"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const o);
                    t.live()
                }),
            );
        }
    }
    JsonObject::to_string(ret, &raw const stages);
}

/// Applies one layer of JSON configuration to `c`. If `kept_extra_args` is
/// not null, it collects the "d8_extra_args" that are still in the d8 flags
/// after this layer.
pub unsafe fn apply_json(
    json: *const JsonValue,
    c: *mut FuzzConfig,
    error: *mut string,
    kept_extra_args: *mut vector<string, allocator<string>>,
) -> bool {
    if !JsonValue::is_object(json) {
        string::assign_str_2(error, c"config: top level must be an object".as_ptr());
        return false;
    }
    (*c).jobs = JsonValue::get_int(json, string_view::of(c"jobs"), (*c).jobs as isize) as i32;
    (*c).seed = JsonValue::get_int(json, string_view::of(c"seed"), (*c).seed as isize) as usize;
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"out_dir"),
            string::to_string_view(&raw const (*c).out_dir),
        );
        string::assign_move(&raw mut (*c).out_dir, t.live());
    }
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"import_root"),
            string::to_string_view(&raw const (*c).import_root),
        );
        string::assign_move(&raw mut (*c).import_root, t.live());
    }
    (*c).duration_sec = JsonValue::get_number(json, string_view::of(c"duration_sec"), (*c).duration_sec);
    (*c).max_execs = JsonValue::get_int(json, string_view::of(c"max_execs"), (*c).max_execs as isize) as usize;
    (*c).stats_interval_sec =
        JsonValue::get_number(json, string_view::of(c"stats_interval_sec"), (*c).stats_interval_sec);
    (*c).component_stats = JsonValue::get_bool(json, string_view::of(c"component_stats"), (*c).component_stats);
    (*c).save_corpus = JsonValue::get_bool(json, string_view::of(c"save_corpus"), (*c).save_corpus);
    (*c).introspect = JsonValue::get_bool(json, string_view::of(c"introspect"), (*c).introspect);
    (*c).introspect_timeout_ms =
        JsonValue::get_number(json, string_view::of(c"introspect_timeout_ms"), (*c).introspect_timeout_ms);
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"v8_flags"),
            string::to_string_view(&raw const (*c).v8_flags),
        );
        string::assign_move(&raw mut (*c).v8_flags, t.live());
    }
    (*c).syntax_check = JsonValue::get_bool(json, string_view::of(c"syntax_check"), (*c).syntax_check);
    (*c).consecutive_mutations =
        JsonValue::get_int(json, string_view::of(c"consecutive_mutations"), (*c).consecutive_mutations as isize) as i32;
    (*c).mutation_rounds =
        JsonValue::get_int(json, string_view::of(c"mutation_rounds"), (*c).mutation_rounds as isize) as i32;
    (*c).min_reruns = JsonValue::get_int(json, string_view::of(c"min_reruns"), (*c).min_reruns as isize) as i32;
    (*c).min_stable_reruns =
        JsonValue::get_int(json, string_view::of(c"min_stable_reruns"), (*c).min_stable_reruns as isize) as i32;
    (*c).max_reruns = JsonValue::get_int(json, string_view::of(c"max_reruns"), (*c).max_reruns as isize) as i32;
    (*c).flaky_threshold =
        JsonValue::get_int(json, string_view::of(c"flaky_threshold"), (*c).flaky_threshold as isize) as i32;
    (*c).value_prefix = JsonValue::get_bool(json, string_view::of(c"value_prefix"), (*c).value_prefix);
    (*c).minimize = JsonValue::get_bool(json, string_view::of(c"minimize"), (*c).minimize);
    (*c).minimize_crashes = JsonValue::get_bool(json, string_view::of(c"minimize_crashes"), (*c).minimize_crashes);
    (*c).harvest_crashes = JsonValue::get_bool(json, string_view::of(c"harvest_crashes"), (*c).harvest_crashes);
    (*c).randomize_d8_flags =
        JsonValue::get_bool(json, string_view::of(c"randomize_d8_flags"), (*c).randomize_d8_flags);
    {
        rt::temp!(t, string);
        JsonValue::get_string(
            t.p(),
            json,
            string_view::of(c"d8_flag_profile"),
            string::to_string_view(&raw const (*c).d8_flag_profile),
        );
        string::assign_move(&raw mut (*c).d8_flag_profile, t.live());
    }
    (*c).minimize_code_edges =
        JsonValue::get_bool(json, string_view::of(c"minimize_code_edges"), (*c).minimize_code_edges);
    (*c).minimize_imports = JsonValue::get_bool(json, string_view::of(c"minimize_imports"), (*c).minimize_imports);
    (*c).import_all = JsonValue::get_bool(json, string_view::of(c"import_all"), (*c).import_all);
    (*c).initial_programs =
        JsonValue::get_int(json, string_view::of(c"initial_programs"), (*c).initial_programs as isize) as i32;
    if JsonValue::has(json, string_view::of(c"scheduler")) {
        {
            rt::temp!(t, SelectionConfig);
            let v = t.p();
            JsonValue::get_string(
                &raw mut (*v).strategy,
                json,
                string_view::of(c"scheduler"),
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            );
            (*v).params = JsonValue::new();
            SelectionConfig::assign_move(&raw mut (*c).selection.seeds, t.live());
        }
    }
    (*c).crash_reruns = JsonValue::get_int(json, string_view::of(c"crash_reruns"), (*c).crash_reruns as isize) as i32;
    (*c).crash_reruns_stop_after =
        JsonValue::get_int(json, string_view::of(c"crash_reruns_stop_after"), (*c).crash_reruns_stop_after as isize)
            as i32;
    (*c).max_crashes_per_signature = JsonValue::get_int(
        json,
        string_view::of(c"max_crashes_per_signature"),
        (*c).max_crashes_per_signature as isize,
    ) as i32;
    (*c).minimize_crashes_per_signature = JsonValue::get_int(
        json,
        string_view::of(c"minimize_crashes_per_signature"),
        (*c).minimize_crashes_per_signature as isize,
    ) as i32;
    (*c).crash_history =
        JsonValue::get_int(json, string_view::of(c"crash_history"), (*c).crash_history as isize) as i32;
    (*c).crash_history_budget_sec =
        JsonValue::get_number(json, string_view::of(c"crash_history_budget_sec"), (*c).crash_history_budget_sec);
    (*c).crash_bundle_runs =
        JsonValue::get_int(json, string_view::of(c"crash_bundle_runs"), (*c).crash_bundle_runs as isize) as i32;
    (*c).target.timeout_us = rt::f64_to_usize(
        JsonValue::get_number(json, string_view::of(c"timeout_ms"), (*c).target.timeout_us as f64 / 1000.0) * 1000.0,
    );
    (*c).target.max_execs_before_respawn = JsonValue::get_int(
        json,
        string_view::of(c"max_execs_before_respawn"),
        (*c).target.max_execs_before_respawn as isize,
    ) as i32;
    if JsonValue::has(json, string_view::of(c"d8")) {
        {
            rt::temp!(t, string);
            JsonValue::get_string(
                t.p(),
                json,
                string_view::of(c"d8"),
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            );
            string::assign_move(&raw mut (*c).target.executable, t.live());
        }
    }
    let d8_args = JsonValue::get(json, string_view::of(c"d8_args"));
    if JsonValue::is_array(d8_args) {
        // "d8_args" replaces all the d8 flags of the earlier layers.
        vector::<string, allocator<string>>::clear_2(&raw mut (*c).target.args);
        if !kept_extra_args.is_null() {
            vector::<string, allocator<string>>::clear_2(kept_extra_args);
        }
        let range = JsonValue::as_array(d8_args);
        for arg in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            if JsonValue::is_string(arg) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut (*c).target.args,
                    JsonValue::as_string(arg),
                );
            }
        }
    }
    // Appended to the d8 flags, like --d8-extra-args (presets use it).
    let d8_extra_args = JsonValue::get(json, string_view::of(c"d8_extra_args"));
    if JsonValue::is_array(d8_extra_args) {
        let range = JsonValue::as_array(d8_extra_args);
        for arg in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            if JsonValue::is_string(arg) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut (*c).target.args,
                    JsonValue::as_string(arg),
                );
                if !kept_extra_args.is_null() {
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                        kept_extra_args,
                        JsonValue::as_string(arg),
                    );
                }
            }
        }
    }
    read_minimizer_options(JsonValue::get(json, string_view::of(c"minimizer")), &raw mut (*c).minimizer);
    read_minimizer_options(JsonValue::get(json, string_view::of(c"crash_minimizer")), &raw mut (*c).crash_minimizer);
    let imports = JsonValue::get(json, string_view::of(c"imports"));
    if JsonValue::is_array(imports) {
        vector::<string, allocator<string>>::clear_2(&raw mut (*c).imports);
        let range = JsonValue::as_array(imports);
        for path in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            if JsonValue::is_string(path) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut (*c).imports,
                    JsonValue::as_string(path),
                );
            }
        }
    }
    if JsonValue::has(json, string_view::of(c"prelude")) {
        {
            rt::temp!(t, string);
            JsonValue::get_string(t.p(), json, string_view::of(c"prelude"), string_view::of(c"default"));
            string::assign_move(&raw mut (*c).prelude_source, t.live());
        }
    }
    // When both "imports" and "init" are present (such as in a full config dump
    // where "imports" is edited in place), keep explicit "imports" if "init"
    // only carries the default "generate" strategy.
    rt::scoped!(vector<string, allocator<string>>, explicit_imports = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*c).imports));
    if !read_init_config(JsonValue::get(json, string_view::of(c"init")), c, error)
        || !read_accept_config(JsonValue::get(json, string_view::of(c"accept")), c, error)
        || !read_amplify_config(JsonValue::get(json, string_view::of(c"amplify")), c, error)
        || !read_coverage_config(JsonValue::get(json, string_view::of(c"coverage")), c, error)
    {
        return false;
    }
    if {
        rt::temp!(t, string);
        vector::<string, allocator<string>>::empty(&raw const (*c).imports)
            && !vector::<string, allocator<string>>::empty(&raw const explicit_imports)
            && eq_str(
                {
                    JsonValue::get_string(
                        t.p(),
                        JsonValue::get(json, string_view::of(c"init")),
                        string_view::of(c"strategy"),
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    );
                    t.live()
                },
                c"generate".as_ptr(),
            )
            && JsonValue::is_array(imports)
            && !vector::<JsonValue, allocator<JsonValue>>::empty(JsonValue::as_array(imports))
    } {
        vector::<string, allocator<string>>::assign_move_move(&raw mut (*c).imports, &raw mut explicit_imports);
    }
    let selection = JsonValue::get(json, string_view::of(c"selection"));
    if !JsonValue::is_null(selection) && !JsonValue::is_object(selection) {
        string::assign_str_2(error, c"config: \"selection\" must be an object".as_ptr());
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
    rt::scoped!(VectorStringPairF64, pairs = VectorStringPairF64::new());
    if !read_legacy_weights(json, c"mutators".as_ptr(), &raw mut pairs, error)
        || !add_weight_overrides(&raw mut (*c).selection.mutators, &raw const pairs, error)
    {
        return false;
    }
    VectorStringPairF64::clear_3(&raw mut pairs);
    if !read_legacy_weights(json, c"generators".as_ptr(), &raw mut pairs, error)
        || !add_weight_overrides(&raw mut (*c).selection.generators, &raw const pairs, error)
    {
        return false;
    }
    // Tunables: {"name": value}.
    let tunables = JsonValue::get(json, string_view::of(c"tunables"));
    if !JsonValue::is_null(tunables) {
        if !JsonValue::is_object(tunables) {
            string::assign_str_2(error, c"config: \"tunables\" must be an object of {\"name\": number}".as_ptr());
            return false;
        }
        let range = JsonValue::as_object(tunables);
        let mut begin = VectorStringPairJsonValue::begin(range);
        let end = VectorStringPairJsonValue::end(range);
        while !eq_wrap_iter_wrap_iter::<pair<string, JsonValue>>(begin, end) {
            let parts = begin.deref();
            let name = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            if !JsonValue::is_number(value) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"config: tunable \"".as_ptr(), name);
                            t.live()
                        },
                        c"\" must be a number".as_ptr(),
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            if !TunableRegistry::set(
                TunableRegistry::instance(),
                string::to_string_view(name),
                JsonValue::as_number(value),
                error,
            ) {
                {
                    rt::temp!(t, string);
                    add_str_copy(t.p(), c"config: ".as_ptr(), error);
                    string::assign_move(error, t.live());
                }
                return false;
            }
            __wrap_iter::<*const pair<string, JsonValue>>::inc(&raw mut begin);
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
    pub unsafe fn load(flags: *const Flags, c: *mut Self, error: *mut string, for_run: bool) -> bool {
        TunableRegistry::reset(TunableRegistry::instance());
        {
            rt::temp!(t, vector<string, allocator<string>>);
            TargetOptions::default_args(t.p());
            vector::<string, allocator<string>>::assign_move_move(&raw mut (*c).target.args, t.live());
        }
        // Fuzzing favours a short timeout: a mutant that runs longer than that is
        // almost always an endless loop, and it would eat the time of ten others.
        (*c).target.timeout_us = 500 * 1000;
        string::assign_str_2(&raw mut (*c).prelude_source, c"default".as_ptr());
        // The "d8_extra_args" of the preset and of --config. The flag --d8-args
        // replaces the other d8 flags and keeps these flags.
        rt::scoped!(vector<string, allocator<string>>, kept_extra_args = vector::<string, allocator<string>>::new());
        // Layer 1b: a preset (DESIGN.md 8), a configuration for one use case:
        // --preset=NAME loads experimental/redline/presets/NAME.json (found next to
        // the binary, like the testdata), --preset=FILE.json any file. --config and
        // the flags override it.
        rt::object!(
            string,
            preset = Flags::get_string(
                flags,
                string_view::of(c"preset"),
                &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        if !string::empty(preset) {
            rt::scoped!(string, path = string::new_copy(preset));
            if string::find_2(&raw const path, b'/' as i8, 0) == usize::MAX
                && string::find_str(&raw const path, c".json".as_ptr(), 0) == usize::MAX
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        t_2.p(),
                        {
                            add_copy(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            redline_data_dir(t_5.p(), {
                                                *t.p() =
                                                    string::with_s(c"presets".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            });
                                            t_5.live()
                                        },
                                        c"/".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                preset,
                            );
                            t_3.live()
                        },
                        c".json".as_ptr(),
                    );
                    string::assign_move(&raw mut path, t_2.live());
                }
            }
            rt::scoped!(string, text = string::new());
            if !read_file_to_string(&raw const path, &raw mut text, error) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_copy(
                        t_3.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"--preset=".as_ptr(), preset);
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        error,
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            if !JsonValue::parse(string::to_string_view(&raw const text), &raw mut json, error)
                || !apply_json(&raw const json, c, error, &raw mut kept_extra_args)
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_copy(
                        t_3.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"--preset=".as_ptr(), preset);
                                    t.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        error,
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
        }
        // Layer 2: config file, or inline JSON ('{...}') for a one-off override
        // of any key from the command line.
        rt::object!(
            string,
            config_arg = Flags::get_string(
                flags,
                string_view::of(c"config"),
                &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        if !string::empty(config_arg) {
            rt::scoped!(string, text = string::new());
            rt::scoped!(string, where_ = string::with_s(c"--config".as_ptr(), rt::zeroed!(allocator<i8>)));
            if *string::index_mut(config_arg, 0) as u8 == b'{' {
                string::assign_str_str_2(&raw mut text, config_arg);
            } else {
                string::assign_str_str_2(&raw mut where_, config_arg);
                if !read_file_to_string(config_arg, &raw mut text, error) {
                    return false;
                }
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            if !JsonValue::parse(string::to_string_view(&raw const text), &raw mut json, error) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), &raw const where_, c":".as_ptr());
                            t.live()
                        },
                        error,
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            if !apply_json(&raw const json, c, error, &raw mut kept_extra_args) {
                return false;
            }
        }
        // Layer 3: command line. Each target flag overrides the file only when
        // given; the executable falls back to the file, then to $REDLINE_D8.
        {
            rt::object!(
                string,
                d8 = Flags::get_string(
                    flags,
                    string_view::of(c"d8"),
                    &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
                )
            );
            if string::empty(d8) {
                string::assign_str_str_2(d8, &raw const (*c).target.executable);
            }
            if string::empty(d8) {
                let from_env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
                if !from_env.is_null() {
                    string::assign_str_2(d8, from_env);
                }
            }
            if string::empty(d8) && for_run {
                string::assign_str_2(
                    error,
                    c"No target given: pass --d8=PATH, set \"d8\" in the config or $REDLINE_D8".as_ptr(),
                );
                return false;
            }
            if for_run && !string::empty(d8) && access(string::c_str(d8), 1) != 0 {
                {
                    rt::temp!(t, string);
                    string_printf(
                        t.p(),
                        c"--d8=%s is not an executable file: %s".as_ptr(),
                        rt::va!(string::c_str(d8), strerror(*__errno_location())),
                    );
                    string::assign_move(error, t.live());
                }
                return false;
            }
            string::assign_str_str_2(&raw mut (*c).target.executable, d8);
            if Flags::has(flags, string_view::of(c"d8-args")) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, vector<string, allocator<string>>);
                    split_whitespace(t_3.p(), {
                        Flags::get_string(t_2.p(), flags, string_view::of(c"d8-args"), {
                            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    });
                    vector::<string, allocator<string>>::assign_move_move(&raw mut (*c).target.args, t_3.live());
                }
                vector::<string, allocator<string>>::insert_copy_with_last_string_2(
                    &raw mut (*c).target.args,
                    __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(
                        &raw mut (*c).target.args,
                    )),
                    vector::<string, allocator<string>>::begin_mut(&raw mut kept_extra_args),
                    vector::<string, allocator<string>>::end_mut(&raw mut kept_extra_args),
                );
            }
            {
                rt::local!(range, vector<string, allocator<string>>);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    Flags::get_string(t_2.p(), flags, string_view::of(c"d8-extra-args"), {
                        *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    split_whitespace(range, t_2.live());
                }
                let _range = rt::guard(range);
                for arg in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                        &raw mut (*c).target.args,
                        arg,
                    );
                }
            }
            {
                rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"d8-env"), b',' as i8));
                for entry in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    let eq = string::find_2(entry, b'=' as i8, 0);
                    if eq == usize::MAX {
                        {
                            rt::temp!(t, string);
                            string_printf(
                                t.p(),
                                c"--d8-env entry '%s' is not of the form KEY=VALUE".as_ptr(),
                                rt::va!(string::c_str(entry)),
                            );
                            string::assign_move(error, t.live());
                        }
                        return false;
                    }
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        string::substr(t.p(), entry, 0, eq);
                        VectorStringPairString::emplace_back::<*mut string, *mut string, string, string>(
                            &raw mut (*c).target.extra_env,
                            t.live(),
                            {
                                string::substr(t_2.p(), entry, eq + 1, usize::MAX);
                                t_2.live()
                            },
                        );
                    }
                }
            }
            if Flags::has(flags, string_view::of(c"timeout-ms")) {
                let timeout_ms = Flags::get_int(flags, string_view::of(c"timeout-ms"), 1000);
                if timeout_ms <= 0 {
                    string::assign_str_2(error, c"--timeout-ms must be positive".as_ptr());
                    return false;
                }
                (*c).target.timeout_us = (timeout_ms as usize).wrapping_mul(1000);
            }
            if Flags::has(flags, string_view::of(c"max-execs-before-respawn")) {
                (*c).target.max_execs_before_respawn =
                    Flags::get_int(flags, string_view::of(c"max-execs-before-respawn"), 1000) as i32;
            }
            (*c).target.capture_output =
                Flags::get_bool(flags, string_view::of(c"capture-output"), (*c).target.capture_output);
        }
        (*c).jobs = Flags::get_int(flags, string_view::of(c"jobs"), (*c).jobs as isize) as i32;
        (*c).seed = Flags::get_int(flags, string_view::of(c"seed"), (*c).seed as isize) as usize;
        // Coverage counters and change-based fuzzing.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"targets"), {
                *t.p() = string::new_copy(&raw const (*c).targets_file);
                t.live()
            });
            string::assign_move(&raw mut (*c).targets_file, t_2.live());
        }
        (*c).watch_optimized = Flags::get_bool(flags, string_view::of(c"watch-optimized"), (*c).watch_optimized);
        (*c).focus = Flags::get_bool(flags, string_view::of(c"focus"), (*c).focus);
        let w = &raw mut (*c).feature_weights;
        (*w).target_boost = Flags::get_double(flags, string_view::of(c"target-boost"), (*w).target_boost);
        (*w).builtins = Flags::get_double(flags, string_view::of(c"builtins-weight"), (*w).builtins);
        (*w).optimized = Flags::get_double(flags, string_view::of(c"optimized-weight"), (*w).optimized);
        (*w).bucket = Flags::get_double(flags, string_view::of(c"bucket-weight"), (*w).bucket);
        (*w).unfocused = Flags::get_double(flags, string_view::of(c"unfocused-weight"), (*w).unfocused);
        (*w).optimized_in_focus = Flags::get_bool(flags, string_view::of(c"focus-optimized"), (*w).optimized_in_focus);
        {
            rt::local!(t, [f64; 5]);
            *(t as *mut f64) = (*w).target_boost;
            *(t as *mut f64).add(1) = (*w).builtins;
            *(t as *mut f64).add(2) = (*w).optimized;
            *(t as *mut f64).add(3) = (*w).bucket;
            *(t as *mut f64).add(4) = (*w).unfocused;
            let range = initializer_list::<f64>::of(t);
            for x in rt::values(range.begin(), range.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    string::assign_str_2(error, c"the coverage weights must be finite and >= 0".as_ptr());
                    return false;
                }
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"out"), {
                *t.p() = string::new_copy(&raw const (*c).out_dir);
                t.live()
            });
            string::assign_move(&raw mut (*c).out_dir, t_2.live());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"import-root"), {
                *t.p() = string::new_copy(&raw const (*c).import_root);
                t.live()
            });
            string::assign_move(&raw mut (*c).import_root, t_2.live());
        }
        (*c).duration_sec = Flags::get_double(flags, string_view::of(c"duration"), (*c).duration_sec);
        (*c).max_execs = Flags::get_int(flags, string_view::of(c"max-execs"), (*c).max_execs as isize) as usize;
        (*c).stats_interval_sec = Flags::get_double(flags, string_view::of(c"stats-interval"), (*c).stats_interval_sec);
        (*c).component_stats = Flags::get_bool(flags, string_view::of(c"component-stats"), (*c).component_stats);
        (*c).save_corpus = Flags::get_bool(flags, string_view::of(c"save-corpus"), (*c).save_corpus);
        (*c).quiet = Flags::get_bool(flags, string_view::of(c"quiet"), (*c).quiet);
        (*c).introspect = Flags::get_bool(flags, string_view::of(c"introspect"), (*c).introspect);
        (*c).syntax_check = Flags::get_bool(flags, string_view::of(c"syntax-check"), (*c).syntax_check);
        (*c).consecutive_mutations =
            Flags::get_int(flags, string_view::of(c"consecutive-mutations"), (*c).consecutive_mutations as isize)
                as i32;
        (*c).mutation_rounds = Flags::get_int(flags, string_view::of(c"rounds"), (*c).mutation_rounds as isize) as i32;
        (*c).min_reruns = Flags::get_int(flags, string_view::of(c"min-reruns"), (*c).min_reruns as isize) as i32;
        (*c).min_stable_reruns =
            Flags::get_int(flags, string_view::of(c"min-stable-reruns"), (*c).min_stable_reruns as isize) as i32;
        (*c).max_reruns = Flags::get_int(flags, string_view::of(c"max-reruns"), (*c).max_reruns as isize) as i32;
        (*c).flaky_threshold =
            Flags::get_int(flags, string_view::of(c"flaky-threshold"), (*c).flaky_threshold as isize) as i32;
        (*c).value_prefix = Flags::get_bool(flags, string_view::of(c"value-prefix"), (*c).value_prefix);
        (*c).minimize = Flags::get_bool(flags, string_view::of(c"minimize"), (*c).minimize);
        (*c).harvest_crashes = Flags::get_bool(flags, string_view::of(c"harvest-crashes"), (*c).harvest_crashes);
        (*c).randomize_d8_flags =
            Flags::get_bool(flags, string_view::of(c"randomize-d8-flags"), (*c).randomize_d8_flags);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"d8-flag-profile"), {
                *t.p() = string::new_copy(&raw const (*c).d8_flag_profile);
                t.live()
            });
            string::assign_move(&raw mut (*c).d8_flag_profile, t_2.live());
        }
        (*c).minimize_code_edges =
            Flags::get_bool(flags, string_view::of(c"minimize-code-edges"), (*c).minimize_code_edges);
        (*c).minimize_crashes = Flags::get_bool(flags, string_view::of(c"minimize-crashes"), (*c).minimize_crashes);
        (*c).minimize_imports = Flags::get_bool(flags, string_view::of(c"minimize-imports"), (*c).minimize_imports);
        (*c).import_all = Flags::get_bool(flags, string_view::of(c"import-all"), (*c).import_all);
        (*c).initial_programs =
            Flags::get_int(flags, string_view::of(c"initial-programs"), (*c).initial_programs as isize) as i32;
        (*c).minimizer.max_tests =
            Flags::get_int(flags, string_view::of(c"minimizer-max-tests"), (*c).minimizer.max_tests as isize) as i32;
        (*c).minimizer.max_time_ms =
            Flags::get_int(flags, string_view::of(c"minimizer-max-time-ms"), (*c).minimizer.max_time_ms as isize)
                as usize;
        (*c).minimizer.target_time_ms =
            Flags::get_int(flags, string_view::of(c"minimizer-target-time-ms"), (*c).minimizer.target_time_ms as isize)
                as usize;
        (*c).crash_reruns = Flags::get_int(flags, string_view::of(c"crash-reruns"), (*c).crash_reruns as isize) as i32;
        (*c).max_crashes_per_signature = Flags::get_int(
            flags,
            string_view::of(c"max-crashes-per-signature"),
            (*c).max_crashes_per_signature as isize,
        ) as i32;
        (*c).minimize_crashes_per_signature = Flags::get_int(
            flags,
            string_view::of(c"minimize-crashes-per-signature"),
            (*c).minimize_crashes_per_signature as isize,
        ) as i32;
        (*c).crash_history =
            Flags::get_int(flags, string_view::of(c"crash-history"), (*c).crash_history as isize) as i32;
        (*c).crash_history_budget_sec =
            Flags::get_double(flags, string_view::of(c"crash-history-budget"), (*c).crash_history_budget_sec);
        (*c).crash_bundle_runs =
            Flags::get_int(flags, string_view::of(c"crash-bundle-runs"), (*c).crash_bundle_runs as isize) as i32;
        (*c).crash_minimizer.max_tests = Flags::get_int(
            flags,
            string_view::of(c"crash-minimizer-max-tests"),
            (*c).crash_minimizer.max_tests as isize,
        ) as i32;
        (*c).crash_minimizer.max_time_ms = Flags::get_int(
            flags,
            string_view::of(c"crash-minimizer-max-time-ms"),
            (*c).crash_minimizer.max_time_ms as isize,
        ) as usize;
        if Flags::has(flags, string_view::of(c"scheduler")) {
            // The flag names a strategy without parameters: it replaces the
            // whole seeds setting, including parameters a config file gave to
            // another strategy.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, SelectionConfig);
                let v = t_2.p();
                Flags::get_string(&raw mut (*v).strategy, flags, string_view::of(c"scheduler"), {
                    *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                (*v).params = JsonValue::new();
                SelectionConfig::assign_move(&raw mut (*c).selection.seeds, t_2.live());
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::get_string(t_2.p(), flags, string_view::of(c"v8-flags"), {
                *t.p() = string::new_copy(&raw const (*c).v8_flags);
                t.live()
            });
            string::assign_move(&raw mut (*c).v8_flags, t_2.live());
        }
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"import"), b',' as i8));
            for path in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*c).imports, path);
            }
        }
        rt::scoped!(VectorStringPairF64, pairs = VectorStringPairF64::new());
        if {
            rt::temp!(t, vector<string, allocator<string>>);
            Flags::get_list(t.p(), flags, string_view::of(c"mutator-weights"), b',' as i8);
            !parse_weight_list(t.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"disable-mutator"), b',' as i8));
            for name in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                VectorStringPairF64::emplace_back::<*const string, *mut f64, *const string, f64>(
                    &raw mut pairs,
                    name,
                    &mut 0.0,
                );
            }
        }
        if !add_weight_overrides(&raw mut (*c).selection.mutators, &raw const pairs, error) {
            return false;
        }
        VectorStringPairF64::clear_3(&raw mut pairs);
        if {
            rt::temp!(t, vector<string, allocator<string>>);
            Flags::get_list(t.p(), flags, string_view::of(c"generator-weights"), b',' as i8);
            !parse_weight_list(t.live(), &raw mut pairs, error)
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"disable-generator"), b',' as i8));
            for name in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                VectorStringPairF64::emplace_back::<*const string, *mut f64, *const string, f64>(
                    &raw mut pairs,
                    name,
                    &mut 0.0,
                );
            }
        }
        if !add_weight_overrides(&raw mut (*c).selection.generators, &raw const pairs, error) {
            return false;
        }
        (*c).prefix_min_values =
            Flags::get_int(flags, string_view::of(c"prefix-min-values"), (*c).prefix_min_values as isize) as i32;
        (*c).prefix_extra_values =
            Flags::get_int(flags, string_view::of(c"prefix-extra-values"), (*c).prefix_extra_values as isize) as i32;
        (*c).prefix_from_scratch =
            Flags::get_bool(flags, string_view::of(c"prefix-from-scratch"), (*c).prefix_from_scratch);
        (*c).scratch_codegen_links =
            Flags::get_int(flags, string_view::of(c"scratch-codegen"), (*c).scratch_codegen_links as isize) as i32;
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"capture"), b';' as i8));
            for rule in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                let mut stage = Stage::Pick;
                rt::scoped!(CaptureRule, capture = CaptureRule::new());
                if !CaptureRule::from_flag(string::to_string_view(rule), &raw mut stage, &raw mut capture, error) {
                    return false;
                }
                CaptureRule::assign(&raw mut (*Self::stage_mut(c, stage)).capture, &raw const capture);
            }
        }
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            Flags::has(flags, string_view::of(c"tunable"))
                && !TunableRegistry::set_from_list(
                    TunableRegistry::instance(),
                    string::to_string_view({
                        Flags::get_string(t_2.p(), flags, string_view::of(c"tunable"), {
                            *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    }),
                    error,
                )
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::get_list(flags, string_view::of(c"stage-log"), b',' as i8));
            for name in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                let mut stage = Stage::Pick;
                if !parse_stage(string::to_string_view(name), &raw mut stage) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"--stage-log: unknown stage '".as_ptr(), name);
                                t.live()
                            },
                            c"' (known: pick, prefix, mutate, check, minimize, publish)".as_ptr(),
                        );
                        string::assign_move(error, t_2.live());
                    }
                    return false;
                }
                (*Self::stage_mut(c, stage)).events = true;
            }
        }
        if Flags::has(flags, string_view::of(c"prelude")) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                Flags::get_string(t_2.p(), flags, string_view::of(c"prelude"), {
                    *t.p() = string::with_s(c"default".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                string::assign_move(&raw mut (*c).prelude_source, t_2.live());
            }
        }
        // Resolve the prelude.
        if string::empty(&raw const (*c).prelude_source) || eq_str(&raw const (*c).prelude_source, c"default".as_ptr())
        {
            string::assign_move(
                &raw mut (*c).prelude,
                &mut rt::scoped(string::with_t(default_prelude(), rt::zeroed!(allocator<i8>))).0,
            );
            string::assign_str_2(&raw mut (*c).prelude_source, c"default".as_ptr());
        } else if eq_str(&raw const (*c).prelude_source, c"none".as_ptr()) {
            string::clear(&raw mut (*c).prelude);
        } else if !read_file_to_string(&raw const (*c).prelude_source, &raw mut (*c).prelude, error) {
            return false;
        }
        // Validation.
        if (*c).jobs < 1 {
            string::assign_str_2(error, c"--jobs must be at least 1".as_ptr());
            return false;
        }
        let mut flag_profile = D8FlagProfile::Maglev;
        if !parse_d8_flag_profile(&raw const (*c).d8_flag_profile, &raw mut flag_profile) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(
                            t.p(),
                            c"d8_flag_profile must be \"maglev\" or \"turbolev\", not \"".as_ptr(),
                            &raw const (*c).d8_flag_profile,
                        );
                        t.live()
                    },
                    c"\"".as_ptr(),
                );
                string::assign_move(error, t_2.live());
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
    pub unsafe fn validate_reducers(names: *const vector<string, allocator<string>>, error: *mut string) -> bool {
        rt::scoped!(vector<string, allocator<string>>, known = vector::<string, allocator<string>>::new());
        {
            rt::object!(VectorReducer, range = Minimizer::create_default_reducers());
            for reducer in rt::each(VectorReducer::begin_mut(range).__i, VectorReducer::end_mut(range).__i) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                    &raw mut known,
                    Component::name((*reducer).arrow() as *const Component),
                );
            }
        }
        for name in rt::each(
            vector::<string, allocator<string>>::begin(names).__i,
            vector::<string, allocator<string>>::end(names).__i,
        ) {
            if eq_wrap_iter::<string>(
                find_wrap_iter_2::<string, string>(
                    vector::<string, allocator<string>>::begin_mut(&raw mut known),
                    vector::<string, allocator<string>>::end_mut(&raw mut known),
                    name,
                ),
                vector::<string, allocator<string>>::end_mut(&raw mut known),
            ) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_5, string);
                    add_str_string(
                        t_5.p(),
                        {
                            add(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add_str_copy(t.p(), c"config: unknown reducer \"".as_ptr(), name);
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
                    string::assign_move(error, t_5.live());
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
    pub seeds: UniquePtrProgram,
    pub partners: UniquePtrProgram,
    /// owns the mutator selector
    pub mutators: unique_ptr<MutatorSet, default_delete<MutatorSet>>,
    /// owns the generator selector
    pub generators: unique_ptr<GeneratorSet, default_delete<GeneratorSet>>,
}

impl BuiltSelectors {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            seeds: UniquePtrProgram::new(),
            partners: UniquePtrProgram::new(),
            mutators: unique_ptr::<MutatorSet, default_delete<MutatorSet>>::new(),
            generators: unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::destroy_2::<()>(&raw mut (*this).generators);
        unique_ptr::<MutatorSet, default_delete<MutatorSet>>::destroy_2::<()>(&raw mut (*this).mutators);
        UniquePtrProgram::destroy::<*const Program, (), ()>(&raw mut (*this).partners);
        UniquePtrProgram::destroy::<*const Program, (), ()>(&raw mut (*this).seeds);
    }
}

impl rt::Destroy for BuiltSelectors {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltSelectors) { BuiltSelectors::destroy(this) }
}

pub unsafe fn build_selectors(
    selection: *const SelectionSettings,
    out: *mut BuiltSelectors,
    error: *mut string,
) -> bool {
    UniquePtrProgram::assign_move::<*const Program, (), ()>(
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
            rt::temp!(t, string);
            add_str_copy(t.p(), c"selection.seeds: ".as_ptr(), error);
            string::assign_move(error, t.live());
        }
        return false;
    }
    rt::scoped!(SelectionConfig, partners = SelectionConfig::new_copy(&raw const (*selection).partners));
    if string::empty(&raw const partners.strategy) {
        string::assign_str_2(&raw mut partners.strategy, c"uniform-partner".as_ptr());
    }
    UniquePtrProgram::assign_move::<*const Program, (), ()>(
        &raw mut (*out).partners,
        &mut rt::scoped(SelectorRegistry::<Program>::create(
            SelectorRegistry::<Program>::instance(),
            &raw const partners,
            error,
        ))
        .0,
    );
    if eq_unique_ptr::<Selector<Program>, default_delete<Selector<Program>>>(
        (*out).partners,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"selection.partners: ".as_ptr(), error);
            string::assign_move(error, t.live());
        }
        return false;
    }
    unique_ptr::<MutatorSet, default_delete<MutatorSet>>::assign_move_unique_ptr(
        &raw mut (*out).mutators,
        &mut rt::scoped(MutatorSet::create_default()).0,
    );
    unique_ptr::<GeneratorSet, default_delete<GeneratorSet>>::assign_move_unique_ptr(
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
            rt::temp!(t, string);
            add_str_copy(t.p(), c"selection.mutators: ".as_ptr(), error);
            string::assign_move(error, t.live());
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
            rt::temp!(t, string);
            add_str_copy(t.p(), c"selection.generators: ".as_ptr(), error);
            string::assign_move(error, t.live());
        }
        return false;
    }
    true
}

impl FuzzConfig {
    pub unsafe fn to_json(ret: *mut string, this: *const Self, detail: FuzzConfigDetail) {
        let full = matches!(detail, FuzzConfigDetail::Full);
        rt::scoped!(JsonObject, o = JsonObject::new());
        JsonObject::add(
            &raw mut o,
            string_view::of(c"d8"),
            string::to_string_view(&raw const (*this).target.executable),
        );
        JsonObject::add_array_string(&raw mut o, string_view::of(c"d8_args"), &raw const (*this).target.args);
        JsonObject::add_f64(&raw mut o, string_view::of(c"timeout_ms"), (*this).target.timeout_us as f64 / 1000.0);
        JsonObject::add_i32(
            &raw mut o,
            string_view::of(c"max_execs_before_respawn"),
            (*this).target.max_execs_before_respawn,
        );
        JsonObject::add(
            &raw mut o,
            string_view::of(c"prelude"),
            string::to_string_view(&raw const (*this).prelude_source),
        );
        JsonObject::add_i32(&raw mut o, string_view::of(c"jobs"), (*this).jobs);
        JsonObject::add_usize(&raw mut o, string_view::of(c"seed"), (*this).seed);
        JsonObject::add(&raw mut o, string_view::of(c"out_dir"), string::to_string_view(&raw const (*this).out_dir));
        JsonObject::add_array_string(&raw mut o, string_view::of(c"imports"), &raw const (*this).imports);
        JsonObject::add(
            &raw mut o,
            string_view::of(c"import_root"),
            string::to_string_view(&raw const (*this).import_root),
        );
        JsonObject::add_f64(&raw mut o, string_view::of(c"duration_sec"), (*this).duration_sec);
        JsonObject::add_usize(&raw mut o, string_view::of(c"max_execs"), (*this).max_execs);
        JsonObject::add_f64(&raw mut o, string_view::of(c"stats_interval_sec"), (*this).stats_interval_sec);
        JsonObject::add_bool(&raw mut o, string_view::of(c"introspect"), (*this).introspect);
        JsonObject::add_f64(&raw mut o, string_view::of(c"introspect_timeout_ms"), (*this).introspect_timeout_ms);
        JsonObject::add(&raw mut o, string_view::of(c"v8_flags"), string::to_string_view(&raw const (*this).v8_flags));
        JsonObject::add_bool(&raw mut o, string_view::of(c"syntax_check"), (*this).syntax_check);
        JsonObject::add_bool(&raw mut o, string_view::of(c"component_stats"), (*this).component_stats);
        JsonObject::add_bool(&raw mut o, string_view::of(c"minimize_crashes"), (*this).minimize_crashes);
        JsonObject::add_bool(&raw mut o, string_view::of(c"harvest_crashes"), (*this).harvest_crashes);
        JsonObject::add_bool(&raw mut o, string_view::of(c"randomize_d8_flags"), (*this).randomize_d8_flags);
        JsonObject::add(
            &raw mut o,
            string_view::of(c"d8_flag_profile"),
            string::to_string_view(&raw const (*this).d8_flag_profile),
        );
        JsonObject::add_bool(&raw mut o, string_view::of(c"minimize_code_edges"), (*this).minimize_code_edges);
        JsonObject::add_bool(&raw mut o, string_view::of(c"minimize_imports"), (*this).minimize_imports);
        JsonObject::add_bool(&raw mut o, string_view::of(c"import_all"), (*this).import_all);
        JsonObject::add_i32(&raw mut o, string_view::of(c"initial_programs"), (*this).initial_programs);
        JsonObject::add_i32(&raw mut o, string_view::of(c"crash_reruns"), (*this).crash_reruns);
        JsonObject::add_i32(&raw mut o, string_view::of(c"crash_reruns_stop_after"), (*this).crash_reruns_stop_after);
        JsonObject::add_i32(
            &raw mut o,
            string_view::of(c"max_crashes_per_signature"),
            (*this).max_crashes_per_signature,
        );
        JsonObject::add_i32(
            &raw mut o,
            string_view::of(c"minimize_crashes_per_signature"),
            (*this).minimize_crashes_per_signature,
        );
        JsonObject::add_i32(&raw mut o, string_view::of(c"crash_history"), (*this).crash_history);
        JsonObject::add_f64(&raw mut o, string_view::of(c"crash_history_budget_sec"), (*this).crash_history_budget_sec);
        JsonObject::add_i32(&raw mut o, string_view::of(c"crash_bundle_runs"), (*this).crash_bundle_runs);
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut o,
                string_view::of(c"crash_minimizer"),
                string::to_string_view({
                    minimizer_options_json(t.p(), &raw const (*this).crash_minimizer);
                    t.live()
                }),
            );
        }
        {
            // The Init strategy as the fields describe it, so that loading the
            // output back gives the same configuration.
            rt::scoped!(JsonObject, init = JsonObject::new());
            rt::scoped!(JsonObject, params = JsonObject::new());
            if vector::<string, allocator<string>>::empty(&raw const (*this).imports) {
                JsonObject::add_str(&raw mut init, string_view::of(c"strategy"), c"generate".as_ptr());
                JsonObject::add_i32(&raw mut params, string_view::of(c"programs"), (*this).initial_programs);
            } else {
                JsonObject::add_str(&raw mut init, string_view::of(c"strategy"), c"import".as_ptr());
                JsonObject::add_array_string(&raw mut params, string_view::of(c"paths"), &raw const (*this).imports);
                JsonObject::add(
                    &raw mut params,
                    string_view::of(c"root"),
                    string::to_string_view(&raw const (*this).import_root),
                );
                JsonObject::add_str(
                    &raw mut params,
                    string_view::of(c"keep"),
                    if (*this).import_all { c"all".as_ptr() } else { c"new-coverage".as_ptr() },
                );
                JsonObject::add_bool(&raw mut params, string_view::of(c"minimize"), (*this).minimize_imports);
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut init,
                    string_view::of(c"params"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const params);
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut o,
                    string_view::of(c"init"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const init);
                        t.live()
                    }),
                );
            }
            rt::scoped!(JsonObject, accept = JsonObject::new());
            JsonObject::add(
                &raw mut accept,
                string_view::of(c"strategy"),
                string::to_string_view(&raw const (*this).accept_strategy),
            );
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut o,
                    string_view::of(c"accept"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const accept);
                        t.live()
                    }),
                );
            }
            rt::scoped!(JsonObject, amplify = JsonObject::new());
            JsonObject::add(
                &raw mut amplify,
                string_view::of(c"strategy"),
                string::to_string_view(&raw const (*this).amplify_strategy),
            );
            JsonObject::add_raw(
                &raw mut amplify,
                string_view::of(c"params"),
                string::to_string_view(&raw const (*this).amplify_params),
            );
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut o,
                    string_view::of(c"amplify"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const amplify);
                        t.live()
                    }),
                );
            }
            rt::scoped!(JsonObject, coverage = JsonObject::new());
            JsonObject::add_bool(
                JsonObject::add(
                    &raw mut coverage,
                    string_view::of(c"targets"),
                    string::to_string_view(&raw const (*this).targets_file),
                ),
                string_view::of(c"watch_optimized"),
                (*this).watch_optimized,
            );
            JsonObject::add_f64(
                JsonObject::add_bool(
                    JsonObject::add_bool(
                        JsonObject::add_bool(&raw mut coverage, string_view::of(c"focus"), (*this).focus),
                        string_view::of(c"focus_optimized"),
                        (*this).feature_weights.optimized_in_focus,
                    ),
                    string_view::of(c"drop_unfocused"),
                    (*this).feature_weights.drop_unfocused,
                ),
                string_view::of(c"target_boost"),
                (*this).feature_weights.target_boost,
            );
            rt::scoped!(JsonObject, weights = JsonObject::new());
            JsonObject::add_f64(
                JsonObject::add_f64(&raw mut weights, string_view::of(c"builtins"), (*this).feature_weights.builtins),
                string_view::of(c"optimized"),
                (*this).feature_weights.optimized,
            );
            JsonObject::add_f64(
                JsonObject::add_f64(&raw mut weights, string_view::of(c"bucket"), (*this).feature_weights.bucket),
                string_view::of(c"unfocused"),
                (*this).feature_weights.unfocused,
            );
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut coverage,
                    string_view::of(c"weights"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const weights);
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut o,
                    string_view::of(c"coverage"),
                    string::to_string_view({
                        JsonObject::to_string(t.p(), &raw const coverage);
                        t.live()
                    }),
                );
            }
        }
        rt::scoped!(JsonObject, sel = JsonObject::new());
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        rt::scoped!(string, ignored = string::new());
        if full && build_selectors(&raw const (*this).selection, &raw mut built, &raw mut ignored) {
            // Every parameter of the chosen strategies, as the strategies see
            // them (all weights, including the ones left at their default).
            let point = |ret: *mut string, strategy: string_view, params: *const JsonObject| {
                rt::scoped!(JsonObject, p = JsonObject::new());
                JsonObject::add(&raw mut p, string_view::of(c"strategy"), strategy);
                {
                    rt::temp!(t, string);
                    JsonObject::add_raw(
                        &raw mut p,
                        string_view::of(c"params"),
                        string::to_string_view({
                            JsonObject::to_string(t.p(), params);
                            t.live()
                        }),
                    );
                }
                JsonObject::to_string(ret, &raw const p);
            };
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"seeds"),
                    string::to_string_view({
                        point(t_2.p(), Selector::<Program>::name_program(built.seeds.arrow()), {
                            Selector::<Program>::params::<*const Program>(t.p(), built.seeds.arrow());
                            t.live()
                        });
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"partners"),
                    string::to_string_view({
                        point(t_2.p(), Selector::<Program>::name_program(built.partners.arrow()), {
                            Selector::<Program>::params::<*const Program>(t.p(), built.partners.arrow());
                            t.live()
                        });
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"mutators"),
                    string::to_string_view({
                        point(t_2.p(), Selector::<Mutator>::name(MutatorSet::selector(built.mutators.arrow())), {
                            Selector::<Mutator>::params::<*mut Mutator>(
                                t.p(),
                                MutatorSet::selector(built.mutators.arrow()),
                            );
                            t.live()
                        });
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"generators"),
                    string::to_string_view({
                        point(
                            t_2.p(),
                            Selector::<Generator>::name(GeneratorSet::selector(built.generators.arrow())),
                            {
                                Selector::<Generator>::params::<*mut Generator>(
                                    t.p(),
                                    GeneratorSet::selector(built.generators.arrow()),
                                );
                                t.live()
                            },
                        );
                        t_2.live()
                    }),
                );
            }
        } else {
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"seeds"),
                    string::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.seeds,
                            string::to_string_view(SelectorRegistry::<Program>::default_name(SelectorRegistry::<
                                Program,
                            >::instance(
                            ))),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"partners"),
                    string::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.partners,
                            string_view::of(c"uniform-partner"),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"mutators"),
                    string::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.mutators,
                            string::to_string_view(SelectorRegistry::<Mutator>::default_name(SelectorRegistry::<
                                Mutator,
                            >::instance(
                            ))),
                        );
                        t.live()
                    }),
                );
            }
            {
                rt::temp!(t, string);
                JsonObject::add_raw(
                    &raw mut sel,
                    string_view::of(c"generators"),
                    string::to_string_view({
                        selection_config_json(
                            t.p(),
                            &raw const (*this).selection.generators,
                            string::to_string_view(SelectorRegistry::<Generator>::default_name(SelectorRegistry::<
                                Generator,
                            >::instance(
                            ))),
                        );
                        t.live()
                    }),
                );
            }
        }
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut o,
                string_view::of(c"selection"),
                string::to_string_view({
                    JsonObject::to_string(t.p(), &raw const sel);
                    t.live()
                }),
            );
        }
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut o,
                string_view::of(c"stages"),
                string::to_string_view({
                    stages_json(t.p(), this);
                    t.live()
                }),
            );
        }
        // Compact: only the tunables that were changed (--help-tunables lists
        // them all). Full: every one of them with its current value.
        {
            rt::temp!(t, string);
            JsonObject::add_raw(
                &raw mut o,
                string_view::of(c"tunables"),
                string::to_string_view({
                    if full {
                        TunableRegistry::all_json(t.p(), TunableRegistry::instance());
                    } else {
                        TunableRegistry::non_defaults_json(t.p(), TunableRegistry::instance());
                    }
                    t.live()
                }),
            );
        }
        JsonObject::to_string(ret, &raw const o);
    }

    /// The JSON part of Load() alone (no flags, no prelude, no validation),
    /// for the selftest.
    pub unsafe fn load_json_for_test(json: *const JsonValue, config: *mut Self, error: *mut string) -> bool {
        apply_json(json, config, error, std::ptr::null_mut::<vector<string, allocator<string>>>())
    }

    /// Builds the configured selectors once to report an unknown strategy,
    /// parameter or weight name (called by Load).
    pub unsafe fn validate_selection(selection: *const SelectionSettings, error: *mut string) -> bool {
        // Build every selector once, exactly as the fuzzer will, so that an
        // unknown strategy, parameter or weight name is reported before any
        // target is started.
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        build_selectors(selection, &raw mut built, error)
    }

    /// Documentation of the config file, for `redline help fuzz`.
    pub unsafe fn json_help(ret: *mut string) {
        *ret = string::with_s(c"config file (--config=FILE or --config='{...}', JSON; flags override it, and it\noverrides --preset=NAME|FILE, a configuration per area in experimental/redline/presets;\n`redline fuzz --dump-config` prints the complete effective configuration with\nevery default, ready to be edited and passed back):\n  {\n    \"d8\": \"out/fuzzbuild/d8\", \"d8_args\": [\"--expose-gc\", ...],\n    \"d8_extra_args\": [\"--maglev\"],  // appended to d8_args (like --d8-extra-args)\n    \"randomize_d8_flags\": false,     // random extra d8 flags for each new d8 (flags.* tunables)\n    \"d8_flag_profile\": \"maglev\",    // the random flags: \"maglev\" or \"turbolev\"\n    \"timeout_ms\": 1000, \"jobs\": 8, \"seed\": 1, \"out_dir\": \"redline-out\",\n    \"imports\": [\"test/mjsunit\"], \"import_root\": \".\", \"prelude\": \"default\",\n    \"duration_sec\": 0, \"max_execs\": 0, \"stats_interval_sec\": 30,\n    \"introspect\": true, \"introspect_timeout_ms\": 20000,\n    \"syntax_check\": false,           // parse mutants in-process before executing them\n    \"stages\": {                       // the worker loop, stage by stage\n      \"pick\":     {\"stats\": true},\n      \"prefix\":   {\"enabled\": true, \"min_values\": 10, \"extra_values\": 5,\n                   \"from_scratch\": true},  // also prefix the empty program\n      \"mutate\":   {\"consecutive\": 5, \"rounds\": 0, \"log\": \"off\",\n                   \"scratch_codegen\": 3,  // CodeGen-only links from scratch\n                   \"capture\": {\"on\": [\"timeout\"], \"mutators\": [\"Splice\"], \"max\": 50}},\n      \"check\":    {\"min_reruns\": 5, \"min_stable_reruns\": 1, \"max_reruns\": 50,\n                   \"flaky_threshold\": 50, \"capture\": {\"on\": [\"flaky\"], \"max\": 20}},\n      \"minimize\": {\"enabled\": true, \"max_tests\": 300, \"max_time_ms\": 30000,\n                   \"max_rounds\": 3, \"target_time_ms\": 6000, \"min_tests\": 40,\n                   \"probe_timeout_factor\": 5, \"probe_timeout_extra_ms\": 20,\n                   \"probe_timeout_min_ms\": 50, \"verify_attempts\": 3,\n                   \"reducers\": [\"statements\", \"unwrap\", \"lists\", \"expressions\"]},\n      \"publish\":  {\"save_corpus\": true}\n    },\n    \"minimize_crashes\": true, \"minimize_imports\": false,\n    \"crash_reruns\": 3, \"crash_reruns_stop_after\": 2, \"max_crashes_per_signature\": 5,\n    \"minimize_crashes_per_signature\": 2, \"crash_history\": 100,\n    \"crash_history_budget_sec\": 90, \"crash_bundle_runs\": 3,\n    \"crash_minimizer\": {\"max_tests\": 1000, \"max_time_ms\": 120000, \"max_rounds\": 4,\n                        \"target_time_ms\": 30000, \"min_tests\": 200},\n    \"import_all\": false, \"initial_programs\": 32, \"save_corpus\": true,\n    \"init\": {\"strategy\": \"import\",      // or \"generate\" with {\"programs\": N}\n             \"params\": {\"paths\": [\"test/mjsunit\"], \"root\": \".\",\n                        \"keep\": \"new-coverage\", \"minimize\": false}},  // keep: or \"all\"\n    \"accept\": {\"strategy\": \"new-edges\"},\n    \"selection\": {\n      \"seeds\":      {\"strategy\": \"uniform\"},\n      \"partners\":   {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 4}},\n      \"mutators\":   {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n      \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}\n    }\n  }\n\n  Every stage takes \"log\": \"events\"|\"off\" (one JSONL event per occurrence),\n  \"capture\": {\"on\": [trigger, ...], \"mutators\": [...], \"max\": N} (save the\n  programs of the stage to OUT/captures/<stage>/ when a trigger fires; triggers:\n  mutate: timeout crash failed invalid noop interesting; check: flaky timeout;\n  minimize: rejected timeout; prefix: noop) and \"stats\": true|false (row in the\n  stages table). Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (';' between\n  rules), --stage-log=STAGE[,..]. The flat keys consecutive_mutations, mutation_rounds,\n  min_reruns, min_stable_reruns, max_reruns, flaky_threshold, value_prefix, minimize,\n  minimizer, save_corpus are still accepted as shorthands for the stage parameters.\n\n  \"tunables\": {\"name\": value} sets the numbers inside generators, mutators and\n  reducers (also --tunable=name=value,...); redline fuzz --help-tunables lists\n  them with defaults, ranges and documentation. Unknown names and values outside\n  the range are errors.\n\n  \"init\" sets imports, import_root, import_all and minimize_imports (generate\n  clears the imports); the flags --import, --import-all, --initial-programs set the\n  same values. \"accept\" names the corpus admission criterion (new-edges only).\n  stages.minimize.reducers lists the reducers in order (also truncate, dataflow);\n  without it the four above run. Unknown names are errors.\n\n  Shorthands: \"scheduler\": NAME (= selection.seeds.strategy), \"mutators\" and\n  \"generators\": {\"Name\": weight} (= params.weights of the weighted strategy;\n  weight 0 disables). Unknown strategies, parameters and names are errors.\n\n  Selection strategies and their parameters (name = default  description):\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _help = rt::guard(ret);
        {
            rt::temp!(t, string);
            SelectorRegistry::<Program>::help(
                t.p(),
                SelectorRegistry::<Program>::instance(),
                string_view::of(c"seeds / partners"),
            );
            string::add_assign(ret, t.live());
        }
        {
            rt::temp!(t, string);
            SelectorRegistry::<Mutator>::help(
                t.p(),
                SelectorRegistry::<Mutator>::instance(),
                string_view::of(c"mutators"),
            );
            string::add_assign(ret, t.live());
        }
        {
            rt::temp!(t, string);
            SelectorRegistry::<Generator>::help(
                t.p(),
                SelectorRegistry::<Generator>::instance(),
                string_view::of(c"generators"),
            );
            string::add_assign(ret, t.live());
        }
        // The amplify step of crash triage (DESIGN.md 5.8), from its registry.
        string::add_assign_2(ret, c"\n  \"amplify\": {\"strategy\": NAME, \"params\": {...}} searches d8 flags that reproduce a crash\n  that does not reproduce alone (default strategy: flags):\n".as_ptr());
        {
            rt::object!(vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>, range = amplify_strategies());
            for info in rt::each(
                vector::<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>::begin_mut(range).__i,
                vector::<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>::end_mut(range).__i,
            ) {
                {
                    rt::temp!(t, string);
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
                    string::add_assign(ret, t.live());
                }
                for p in rt::each(
                    vector::<ParamSpec, allocator<ParamSpec>>::begin(&raw const (*info).params).__i,
                    vector::<ParamSpec, allocator<ParamSpec>>::end(&raw const (*info).params).__i,
                ) {
                    {
                        rt::temp!(t, string);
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
                        string::add_assign(ret, t.live());
                    }
                }
            }
        }
        core::mem::forget(_help);
    }
}
