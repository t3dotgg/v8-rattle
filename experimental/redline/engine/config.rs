// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/config.cc, experimental/redline/engine/config.h

use std::marker::PhantomData;
use crate::experimental::redline::base::file_util::{read_file_to_string, redline_data_dir};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::base::time_util::wall_clock_now_ms;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{SelectionConfig, SelectorRegistry, join_names, read_weight_overrides};
use crate::experimental::redline::core_::tunable::TunableRegistry;
use crate::experimental::redline::corpus::feature_weights::FeatureWeightsParams;
use crate::experimental::redline::engine::stages;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, amplify_strategies, create_amplify_strategy};
use crate::experimental::redline::engine::d8_flags::{D8FlagProfile, parse_d8_flag_profile};
use crate::experimental::redline::engine::prelude::default_prelude;
use crate::experimental::redline::engine::stages::{CaptureRule, NUM_STAGES, Stage, StageOptions, parse_stage};
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::minimizer::minimizer::{Minimizer, MinimizerOptions};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet};
use crate::imports::{__errno_location, access, getenv, strerror, strtod};
use crate::lib::algorithm::{find_2, find_ptr_wrap_iter};
use crate::lib::ctype::isspace;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{
    UniquePtrGeneratorSelector, UniquePtrMutatorSelector, UniquePtrProgram, allocator, default_delete, eq_unique_ptr,
    unique_ptr,
};
use crate::lib::string::{
    add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorReducer, VectorStringPairF64, vector};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.target.construct();
        self.m().prelude = string::new();
        self.m().prelude_source = string::new();
        self.m().v8_flags =
            string::with_value(c"--allow-natives-syntax --js-staging --js-decorators".p(), rt::zeroed!(allocator<i8>));
        self.m().syntax_check = false;
        self.m().jobs = 1;
        self.m().seed = 0;
        self.m().out_dir = string::with_value(c"redline-out".p(), rt::zeroed!(allocator<i8>));
        self.m().imports = vector::<string, allocator<string>>::new();
        self.m().import_root = string::new();
        self.m().duration_sec = 0.0;
        self.m().max_execs = 0;
        self.m().stats_interval_sec = 3e01;
        self.m().component_stats = true;
        self.m().save_corpus = true;
        self.m().quiet = false;
        self.m().introspect = true;
        self.m().introspect_timeout_ms = 2e04;
        self.m().consecutive_mutations = 5;
        self.m().mutation_rounds = 0;
        self.m().min_reruns = 5;
        self.m().min_stable_reruns = 1;
        self.m().max_reruns = 50;
        self.m().flaky_threshold = 50;
        self.m().value_prefix = true;
        self.m().prefix_min_values = 10;
        self.m().prefix_extra_values = 5;
        self.m().prefix_from_scratch = true;
        self.m().scratch_codegen_links = 3;
        self.m().minimize = true;
        self.m().probe_timeout_factor = 5.0;
        self.m().probe_timeout_extra_ms = 2e01;
        self.m().probe_timeout_min_ms = 5e01;
        self.m().verify_attempts = 3;
        self.m().minimize_crashes = true;
        self.m().minimize_imports = false;
        self.m().import_all = false;
        self.m().initial_programs = 32;
        self.m().accept_strategy = string::with_value(c"new-edges".p(), rt::zeroed!(allocator<i8>));
        self.m().amplify_strategy = string::with_value(c"flags".p(), rt::zeroed!(allocator<i8>));
        self.m().amplify_params = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>));
        self.m().targets_file = string::new();
        self.m().watch_optimized = true;
        self.m().focus = true;
        self.m().harvest_crashes = true;
        self.m().randomize_d8_flags = false;
        self.m().d8_flag_profile = string::with_value(c"maglev".p(), rt::zeroed!(allocator<i8>));
        self.m().minimize_code_edges = true;
        self.m().feature_weights = FeatureWeightsParams::new();
        self.m().minimizer = MinimizerOptions::new();
        self.m().minimizer_reducers = vector::<string, allocator<string>>::new();
        self.selection.construct();
        rt::construct_array(self.stages.p().cast::<StageOptions>(), rt::len(self.stages.p()), |e_1| {
            *e_1.m() = StageOptions::new()
        });
        self.m().crash_reruns = 3;
        self.m().crash_reruns_stop_after = 2;
        self.m().max_crashes_per_signature = 5;
        self.m().minimize_crashes_per_signature = 2;
        self.m().crash_history = 100;
        self.m().crash_history_budget_sec = 9e01;
        self.m().crash_bundle_runs = 3;
        self.m().crash_minimizer = MinimizerOptions {
            max_tests: 1000,
            max_time_ms: 120000,
            max_rounds: 4,
            target_time_ms: 30000,
            min_tests: 200,
        };
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.target.construct_copy(other.target.p());
        self.m().prelude = string::new_copy(other.prelude.p());
        self.m().prelude_source = string::new_copy(other.prelude_source.p());
        self.m().v8_flags = string::new_copy(other.v8_flags.p());
        self.m().syntax_check = other.syntax_check;
        self.m().jobs = other.jobs;
        self.m().seed = other.seed;
        self.m().out_dir = string::new_copy(other.out_dir.p());
        self.m().imports = vector::new_copy_vector(other.imports.p());
        self.m().import_root = string::new_copy(other.import_root.p());
        self.m().duration_sec = other.duration_sec;
        self.m().max_execs = other.max_execs;
        self.m().stats_interval_sec = other.stats_interval_sec;
        self.m().component_stats = other.component_stats;
        self.m().save_corpus = other.save_corpus;
        self.m().quiet = other.quiet;
        self.m().introspect = other.introspect;
        self.m().introspect_timeout_ms = other.introspect_timeout_ms;
        self.m().consecutive_mutations = other.consecutive_mutations;
        self.m().mutation_rounds = other.mutation_rounds;
        self.m().min_reruns = other.min_reruns;
        self.m().min_stable_reruns = other.min_stable_reruns;
        self.m().max_reruns = other.max_reruns;
        self.m().flaky_threshold = other.flaky_threshold;
        self.m().value_prefix = other.value_prefix;
        self.m().prefix_min_values = other.prefix_min_values;
        self.m().prefix_extra_values = other.prefix_extra_values;
        self.m().prefix_from_scratch = other.prefix_from_scratch;
        self.m().scratch_codegen_links = other.scratch_codegen_links;
        self.m().minimize = other.minimize;
        self.m().probe_timeout_factor = other.probe_timeout_factor;
        self.m().probe_timeout_extra_ms = other.probe_timeout_extra_ms;
        self.m().probe_timeout_min_ms = other.probe_timeout_min_ms;
        self.m().verify_attempts = other.verify_attempts;
        self.m().minimize_crashes = other.minimize_crashes;
        self.m().minimize_imports = other.minimize_imports;
        self.m().import_all = other.import_all;
        self.m().initial_programs = other.initial_programs;
        self.m().accept_strategy = string::new_copy(other.accept_strategy.p());
        self.m().amplify_strategy = string::new_copy(other.amplify_strategy.p());
        self.m().amplify_params = string::new_copy(other.amplify_params.p());
        self.m().targets_file = string::new_copy(other.targets_file.p());
        self.m().watch_optimized = other.watch_optimized;
        self.m().focus = other.focus;
        self.m().harvest_crashes = other.harvest_crashes;
        self.m().randomize_d8_flags = other.randomize_d8_flags;
        self.m().d8_flag_profile = string::new_copy(other.d8_flag_profile.p());
        self.m().minimize_code_edges = other.minimize_code_edges;
        self.m().feature_weights = other.feature_weights;
        self.m().minimizer = other.minimizer;
        self.m().minimizer_reducers = vector::new_copy_vector(other.minimizer_reducers.p());
        self.selection.construct_copy(other.selection.p());
        let mut i: usize = 0;
        while i < rt::len(self.stages.p()) {
            *self.stages.p().cast::<StageOptions>().add(i).m() =
                StageOptions::new_copy(other.stages.p().cast::<StageOptions>().add(i));
            i = i.wrapping_add(1);
        }
        self.m().crash_reruns = other.crash_reruns;
        self.m().crash_reruns_stop_after = other.crash_reruns_stop_after;
        self.m().max_crashes_per_signature = other.max_crashes_per_signature;
        self.m().minimize_crashes_per_signature = other.minimize_crashes_per_signature;
        self.m().crash_history = other.crash_history;
        self.m().crash_history_budget_sec = other.crash_history_budget_sec;
        self.m().crash_bundle_runs = other.crash_bundle_runs;
        self.m().crash_minimizer = other.crash_minimizer;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.target.construct_move(other.target.p());
        self.m().prelude = string::new_move(other.prelude.p());
        self.m().prelude_source = string::new_move(other.prelude_source.p());
        self.m().v8_flags = string::new_move(other.v8_flags.p());
        self.m().syntax_check = other.syntax_check;
        self.m().jobs = other.jobs;
        self.m().seed = other.seed;
        self.m().out_dir = string::new_move(other.out_dir.p());
        self.m().imports = vector::new_move(other.imports.p());
        self.m().import_root = string::new_move(other.import_root.p());
        self.m().duration_sec = other.duration_sec;
        self.m().max_execs = other.max_execs;
        self.m().stats_interval_sec = other.stats_interval_sec;
        self.m().component_stats = other.component_stats;
        self.m().save_corpus = other.save_corpus;
        self.m().quiet = other.quiet;
        self.m().introspect = other.introspect;
        self.m().introspect_timeout_ms = other.introspect_timeout_ms;
        self.m().consecutive_mutations = other.consecutive_mutations;
        self.m().mutation_rounds = other.mutation_rounds;
        self.m().min_reruns = other.min_reruns;
        self.m().min_stable_reruns = other.min_stable_reruns;
        self.m().max_reruns = other.max_reruns;
        self.m().flaky_threshold = other.flaky_threshold;
        self.m().value_prefix = other.value_prefix;
        self.m().prefix_min_values = other.prefix_min_values;
        self.m().prefix_extra_values = other.prefix_extra_values;
        self.m().prefix_from_scratch = other.prefix_from_scratch;
        self.m().scratch_codegen_links = other.scratch_codegen_links;
        self.m().minimize = other.minimize;
        self.m().probe_timeout_factor = other.probe_timeout_factor;
        self.m().probe_timeout_extra_ms = other.probe_timeout_extra_ms;
        self.m().probe_timeout_min_ms = other.probe_timeout_min_ms;
        self.m().verify_attempts = other.verify_attempts;
        self.m().minimize_crashes = other.minimize_crashes;
        self.m().minimize_imports = other.minimize_imports;
        self.m().import_all = other.import_all;
        self.m().initial_programs = other.initial_programs;
        self.m().accept_strategy = string::new_move(other.accept_strategy.p());
        self.m().amplify_strategy = string::new_move(other.amplify_strategy.p());
        self.m().amplify_params = string::new_move(other.amplify_params.p());
        self.m().targets_file = string::new_move(other.targets_file.p());
        self.m().watch_optimized = other.watch_optimized;
        self.m().focus = other.focus;
        self.m().harvest_crashes = other.harvest_crashes;
        self.m().randomize_d8_flags = other.randomize_d8_flags;
        self.m().d8_flag_profile = string::new_move(other.d8_flag_profile.p());
        self.m().minimize_code_edges = other.minimize_code_edges;
        self.m().feature_weights = other.feature_weights;
        self.m().minimizer = other.minimizer;
        self.m().minimizer_reducers = vector::new_move(other.minimizer_reducers.p());
        self.selection.construct_move(other.selection.p());
        let mut i: usize = 0;
        while i < rt::len(self.stages.p()) {
            *self.stages.p().cast::<StageOptions>().add(i).m() =
                StageOptions::new_move(other.stages.p().cast::<StageOptions>().add(i));
            i = i.wrapping_add(1);
        }
        self.m().crash_reruns = other.crash_reruns;
        self.m().crash_reruns_stop_after = other.crash_reruns_stop_after;
        self.m().max_crashes_per_signature = other.max_crashes_per_signature;
        self.m().minimize_crashes_per_signature = other.minimize_crashes_per_signature;
        self.m().crash_history = other.crash_history;
        self.m().crash_history_budget_sec = other.crash_history_budget_sec;
        self.m().crash_bundle_runs = other.crash_bundle_runs;
        self.m().crash_minimizer = other.crash_minimizer;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::destroy_array(self.stages.p().cast::<StageOptions>(), rt::len(self.stages.p()));
        self.selection.destroy();
        self.minimizer_reducers.destroy_2();
        self.d8_flag_profile.destroy();
        self.targets_file.destroy();
        self.amplify_params.destroy();
        self.amplify_strategy.destroy();
        self.accept_strategy.destroy();
        self.import_root.destroy();
        self.imports.destroy_2();
        self.out_dir.destroy();
        self.v8_flags.destroy();
        self.prelude_source.destroy();
        self.prelude.destroy();
        self.target.destroy();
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
    pub unsafe fn construct(&self) {
        self.m().seeds = SelectionConfig::new();
        self.m().partners = SelectionConfig::new();
        self.m().mutators = SelectionConfig::new();
        self.m().generators = SelectionConfig::new();
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().seeds = SelectionConfig::new_copy(other.seeds.p());
        self.m().partners = SelectionConfig::new_copy(other.partners.p());
        self.m().mutators = SelectionConfig::new_copy(other.mutators.p());
        self.m().generators = SelectionConfig::new_copy(other.generators.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().seeds = SelectionConfig::new_move(other.seeds.p());
        self.m().partners = SelectionConfig::new_move(other.partners.p());
        self.m().mutators = SelectionConfig::new_move(other.mutators.p());
        self.m().generators = SelectionConfig::new_move(other.generators.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generators.destroy();
        self.mutators.destroy();
        self.partners.destroy();
        self.seeds.destroy();
    }
}

impl FuzzConfig {
    #[inline]
    pub unsafe fn stage_mut(&self, s: Stage) -> Ptr<StageOptions> {
        self.stages.p().cast::<StageOptions>().offset(s as isize)
    }

    #[inline]
    pub unsafe fn stage(&self, s: Stage) -> Ptr<StageOptions> {
        self.stages.p().cast::<StageOptions>().offset(s as isize)
    }
}

impl rt::Destroy for FuzzConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut FuzzConfig) { FuzzConfig::destroy(&*this) }
}

pub unsafe fn split_whitespace(ret: Ptr<vector<string, allocator<string>>>, text: Ptr<string>) {
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < text.size() {
        while i < text.size() && isspace(*text.index(i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < text.size() && isspace(*text.index(i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            rt::object!(string, t = text.substr(start, i.wrapping_sub(start)));
            ret.push_back(t);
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
pub unsafe fn read_init_config(init: Ptr<JsonValue>, c: Ptr<FuzzConfig>, error: Ptr<string>) -> bool {
    if (*init).is_null() {
        return true;
    }
    rt::scoped!(
        string,
        usage = string::with_value(
            c"config: \"init\" must be {\"strategy\": \"generate\"|\"import\", \"params\": {...}}".p(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if !init.is_object() {
        error.assign_str_str_2(usage.p());
        return false;
    }
    let range = init.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        if !eq_str(key, c"strategy".p()) && !eq_str(key, c"params".p()) {
            error.assign_str_str_2(usage.p());
            return false;
        }
        begin.inc();
    }
    rt::object!(
        string,
        strategy = init.get_string(
            string_view::of(c"strategy"),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
        )
    );
    let params = init.get(string_view::of(c"params"));
    if !(*params).is_null() && !params.is_object() {
        error.assign_str_str_2(usage.p());
        return false;
    }
    rt::scoped!(vector<string, allocator<string>>, allowed = vector::<string, allocator<string>>::new());
    if eq_str(strategy, c"generate".p()) {
        allowed.assign_initializer_list_initializer_list_2(initializer_list::<string>::of(
            &rt::scoped([string::with_value(c"programs".p(), rt::zeroed!(allocator<i8>))]).0,
        ));
    } else if eq_str(strategy, c"import".p()) {
        allowed.assign_initializer_list_initializer_list_2(initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"paths".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"root".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"keep".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"minimize".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        ));
    } else {
        {
            rt::object!(string, t = add_str_copy(c"config: unknown init strategy \"".p(), strategy));
            rt::object!(string, t_2 = add_string(t, c"\" (known: generate, import)".p()));
            error.assign_move(t_2);
        }
        return false;
    }
    if params.is_object() {
        let range_2 = params.as_object();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = parts.first.p();
            if eq_wrap_iter(find_ptr_wrap_iter(allowed.begin_mut(), allowed.end_mut(), key), allowed.end_mut()) {
                {
                    let a = key.c_str();
                    let a_2 = strategy.c_str();
                    rt::object!(string, t = join_names(allowed.p()));
                    rt::object!(
                        string,
                        t_2 = string_printf(
                            c"config: unknown parameter \"%s\" of init strategy \"%s\" (known: %s)".p(),
                            rt::va!(a, a_2, t.c_str())
                        )
                    );
                    error.assign_move(t_2);
                }
                return false;
            }
            begin_2.inc();
        }
    }
    if eq_str(strategy, c"generate".p()) {
        c.imports.clear_2();
        if params.is_object() {
            c.m().initial_programs = params.get_int(string_view::of(c"programs"), c.initial_programs as isize) as i32;
        }
        return true;
    }
    if !params.is_object() {
        return true;
    }
    let paths = params.get(string_view::of(c"paths"));
    if !(*paths).is_null() {
        if !paths.is_array() {
            error.assign_str_2(c"config: init.params.paths must be a list of files or directories".p());
            return false;
        }
        c.imports.clear_2();
        let range_2 = paths.as_array();
        for path in rt::each(range_2.begin().__i, range_2.end().__i) {
            if !path.is_string() {
                error.assign_str_2(c"config: init.params.paths must be a list of files or directories".p());
                return false;
            }
            c.imports.push_back_copy_3(path.as_string());
        }
    }
    {
        rt::object!(string, t = params.get_string(string_view::of(c"root"), c.import_root.to_basic_string_view()));
        c.import_root.assign_move(t);
    }
    c.m().minimize_imports = params.get_bool(string_view::of(c"minimize"), c.minimize_imports);
    if params.has(string_view::of(c"keep")) {
        rt::object!(
            string,
            keep = params.get_string(
                string_view::of(c"keep"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        if !eq_str(keep, c"new-coverage".p()) && !eq_str(keep, c"all".p()) {
            error.assign_str_2(c"config: init.params.keep must be \"new-coverage\" or \"all\"".p());
            return false;
        }
        c.m().import_all = eq_str(keep, c"all".p());
    }
    true
}

/// "accept": {"strategy": "new-edges"} (DESIGN.md 5.5). The criterion that
/// admits a sample into the corpus; its determinism check is configured in
/// stages.check. `new-edges` is the only criterion today: a new one adds a
/// name here and returns its frozen reason to Commit (the minimizer oracle).
pub unsafe fn read_accept_config(accept: Ptr<JsonValue>, c: Ptr<FuzzConfig>, error: Ptr<string>) -> bool {
    if (*accept).is_null() {
        return true;
    }
    if !accept.is_object() {
        error.assign_str_2(c"config: \"accept\" must be {\"strategy\": \"new-edges\"}".p());
        return false;
    }
    let range = accept.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        if !eq_str(key, c"strategy".p()) {
            {
                rt::object!(string, t = add_str_copy(c"config: unknown key \"".p(), key));
                rt::object!(string, t_2 = add_string(t, c"\" in \"accept\" (known: strategy)".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        begin.inc();
    }
    rt::object!(
        string,
        strategy = accept.get_string(
            string_view::of(c"strategy"),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
        )
    );
    if !eq_str(strategy, c"new-edges".p()) {
        {
            rt::object!(string, t = add_str_copy(c"config: unknown accept strategy \"".p(), strategy));
            rt::object!(string, t_2 = add_string(t, c"\" (known: new-edges)".p()));
            error.assign_move(t_2);
        }
        return false;
    }
    c.accept_strategy.assign_str_str_2(strategy);
    true
}

/// "amplify": {"strategy": "flags"|"none", "params": {...}} (DESIGN.md 5.8).
/// The strategy validates its params when it is built.
pub unsafe fn read_amplify_config(amplify: Ptr<JsonValue>, c: Ptr<FuzzConfig>, error: Ptr<string>) -> bool {
    if (*amplify).is_null() {
        return true;
    }
    if !amplify.is_object() {
        error.assign_str_2(c"config: \"amplify\" must be {\"strategy\": NAME, \"params\": {...}}".p());
        return false;
    }
    let range = amplify.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        if !eq_str(key, c"strategy".p()) && !eq_str(key, c"params".p()) {
            {
                rt::object!(string, t = add_str_copy(c"config: unknown key \"".p(), key));
                rt::object!(string, t_2 = add_string(t, c"\" in \"amplify\" (known: strategy, params)".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        begin.inc();
    }
    rt::object!(
        string,
        strategy = amplify.get_string(string_view::of(c"strategy"), c.amplify_strategy.to_basic_string_view())
    );
    let params = amplify.get(string_view::of(c"params"));
    rt::scoped!(string, why = string::new());
    if eq_unique_ptr(
        rt::scoped(create_amplify_strategy(strategy.to_basic_string_view(), params, why.p())).0,
        Ptr::null(),
    ) {
        {
            rt::object!(string, t = add_str_copy(c"config: ".p(), why.p()));
            error.assign_move(t);
        }
        return false;
    }
    c.amplify_strategy.assign_str_str_2(strategy);
    {
        rt::temp!(t, string);
        c.amplify_params.assign_move({
            if (*params).is_null() {
                *t.p().m() = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>));
            } else {
                params.to_string(t.p());
            }
            t.live()
        });
    }
    true
}

/// "coverage": {"targets": FILE, "watch_optimized": BOOL, "focus": BOOL,
/// "focus_optimized": BOOL, "drop_unfocused": BOOL, "target_boost": N,
/// "weights": {"builtins": N,
/// "optimized": N, "bucket": N, "unfocused": N}} (exec/coverage.h,
/// corpus/feature_weights.h).
pub unsafe fn read_coverage_config(coverage: Ptr<JsonValue>, c: Ptr<FuzzConfig>, error: Ptr<string>) -> bool {
    if (*coverage).is_null() {
        return true;
    }
    if !coverage.is_object() {
        error.assign_str_2(c"config: \"coverage\" must be an object".p());
        return false;
    }
    let range = coverage.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        if !eq_str(key, c"targets".p())
            && !eq_str(key, c"watch_optimized".p())
            && !eq_str(key, c"focus".p())
            && !eq_str(key, c"focus_optimized".p())
            && !eq_str(key, c"drop_unfocused".p())
            && !eq_str(key, c"target_boost".p())
            && !eq_str(key, c"weights".p())
        {
            {
                rt::object!(string, t = add_str_copy(c"config: unknown key \"".p(), key));
                rt::object!(string, t_2 = add_string(t, c"\" in \"coverage\" (known: targets, watch_optimized, focus, focus_optimized, drop_unfocused, target_boost, weights)".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        begin.inc();
    }
    {
        rt::object!(
            string,
            t = coverage.get_string(string_view::of(c"targets"), c.targets_file.to_basic_string_view())
        );
        c.targets_file.assign_move(t);
    }
    c.m().watch_optimized = coverage.get_bool(string_view::of(c"watch_optimized"), c.watch_optimized);
    c.m().focus = coverage.get_bool(string_view::of(c"focus"), c.focus);
    let w = c.feature_weights.p();
    w.m().optimized_in_focus = coverage.get_bool(string_view::of(c"focus_optimized"), w.optimized_in_focus);
    w.m().drop_unfocused = coverage.get_bool(string_view::of(c"drop_unfocused"), w.drop_unfocused);
    w.m().target_boost = coverage.get_number(string_view::of(c"target_boost"), w.target_boost);
    let weights = coverage.get(string_view::of(c"weights"));
    if !(*weights).is_null() {
        if !weights.is_object() {
            error.assign_str_2(c"config: \"coverage.weights\" must be an object".p());
            return false;
        }
        let range_2 = weights.as_object();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts = begin_2.deref();
            let key = parts.first.p();
            if !eq_str(key, c"builtins".p())
                && !eq_str(key, c"optimized".p())
                && !eq_str(key, c"bucket".p())
                && !eq_str(key, c"unfocused".p())
            {
                {
                    rt::object!(string, t = add_str_copy(c"config: unknown key \"".p(), key));
                    rt::object!(
                        string,
                        t_2 = add_string(
                            t,
                            c"\" in \"coverage.weights\" (known: builtins, optimized, bucket, unfocused)".p()
                        )
                    );
                    error.assign_move(t_2);
                }
                return false;
            }
            begin_2.inc();
        }
        w.m().builtins = weights.get_number(string_view::of(c"builtins"), w.builtins);
        w.m().optimized = weights.get_number(string_view::of(c"optimized"), w.optimized);
        w.m().bucket = weights.get_number(string_view::of(c"bucket"), w.bucket);
        w.m().unfocused = weights.get_number(string_view::of(c"unfocused"), w.unfocused);
    }
    {
        rt::local!(t, [f64; 5]);
        *t.cast::<f64>().m() = w.target_boost;
        *t.cast::<f64>().add(1).m() = w.builtins;
        *t.cast::<f64>().add(2).m() = w.optimized;
        *t.cast::<f64>().add(3).m() = w.bucket;
        *t.cast::<f64>().add(4).m() = w.unfocused;
        let range_2 = initializer_list::<f64>::of(t.raw());
        for x in rt::values(range_2.begin(), range_2.end()) {
            if !isfinite_f64(x) || x < 0.0 {
                error.assign_str_2(c"config: the coverage weights must be finite and >= 0".p());
                return false;
            }
        }
    }
    true
}

/// Reads one {"strategy": NAME, "params": {...}} object into `out`. A plain
/// string is accepted as a strategy name without parameters.
pub unsafe fn read_selection_config(
    object: Ptr<JsonValue>,
    point: Ptr<i8>,
    out: Ptr<SelectionConfig>,
    error: Ptr<string>,
) -> bool {
    let value = object.get(string_view::from_value(point));
    if (*value).is_null() {
        return true;
    }
    if value.is_string() {
        out.strategy.assign_str_str_2(value.as_string());
        return true;
    }
    if !value.is_object() {
        {
            rt::object!(
                string,
                t = string_printf(
                    c"config: \"selection.%s\" must be {\"strategy\": NAME, \"params\": {...}}".p(),
                    rt::va!(point)
                )
            );
            error.assign_move(t);
        }
        return false;
    }
    let range = value.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        let member = parts.second.p();
        if eq_str(key, c"strategy".p()) {
            if !member.is_string() {
                {
                    rt::object!(
                        string,
                        t = string_printf(c"config: \"selection.%s.strategy\" must be a string".p(), rt::va!(point))
                    );
                    error.assign_move(t);
                }
                return false;
            }
            out.strategy.assign_str_str_2(member.as_string());
        } else if eq_str(key, c"params".p()) {
            if !member.is_object() {
                {
                    rt::object!(
                        string,
                        t = string_printf(c"config: \"selection.%s.params\" must be an object".p(), rt::va!(point))
                    );
                    error.assign_move(t);
                }
                return false;
            }
            out.params.assign(member);
        } else {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"config: unknown key \"%s\" in \"selection.%s\"".p(),
                        rt::va!(key.c_str(), point)
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        begin.inc();
    }
    true
}

/// Merges name -> weight pairs into cfg->params.weights (later pairs win).
/// JsonValue has no setters, so the object is rebuilt as text and parsed.
pub unsafe fn add_weight_overrides(
    cfg: Ptr<SelectionConfig>,
    pairs: Ptr<VectorStringPairF64>,
    error: Ptr<string>,
) -> bool {
    if pairs.empty() {
        return true;
    }
    rt::scoped!(VectorStringPairF64, merged = VectorStringPairF64::new());
    if !read_weight_overrides(cfg.params.p(), merged.p(), error) {
        return false;
    }
    let begin = pairs.begin();
    let end = pairs.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let name = parts.first.p();
        let weight = parts.second.p();
        let mut replaced = false;
        for existing in rt::each(merged.begin_mut().__i, merged.end_mut().__i) {
            if eq(existing.first.p(), name) {
                existing.m().second = *weight;
                replaced = true;
            }
        }
        if !replaced {
            merged.emplace_back_string_pair(name, weight);
        }
        begin.inc();
    }
    rt::scoped!(JsonObject, weights = JsonObject::new());
    let begin_2 = merged.begin_mut();
    let end_2 = merged.end_mut();
    while !eq_wrap_iter(begin_2, end_2) {
        let parts = begin_2.deref();
        let name = parts.first.p();
        let weight = parts.second.p();
        weights.add_f64(name.to_basic_string_view(), *weight);
        begin_2.inc();
    }
    rt::scoped!(JsonObject, params = JsonObject::new());
    if cfg.params.is_object() {
        let range = cfg.params.as_object();
        let begin_3 = range.begin();
        let end_3 = range.end();
        while !eq_wrap_iter(begin_3, end_3) {
            let parts = begin_3.deref();
            let key = parts.first.p();
            let member = parts.second.p();
            if !eq_str(key, c"weights".p()) {
                let a = key.to_basic_string_view();
                rt::object!(string, t = member.to_string());
                params.add_raw(a, t.to_basic_string_view());
            }
            begin_3.inc();
        }
    }
    {
        let a = string_view::of(c"weights");
        rt::object!(string, t = weights.to_string());
        params.add_raw(a, t.to_basic_string_view());
    }
    rt::object!(string, t = params.to_string());
    JsonValue::parse(t.to_basic_string_view(), cfg.params.p(), error)
}

/// Reads the legacy {"Name": weight} object under `key` into `pairs`.
pub unsafe fn read_legacy_weights(
    object: Ptr<JsonValue>,
    key: Ptr<i8>,
    pairs: Ptr<VectorStringPairF64>,
    error: Ptr<string>,
) -> bool {
    let weights = object.get(string_view::from_value(key));
    if (*weights).is_null() {
        return true;
    }
    if !weights.is_object() {
        {
            rt::object!(
                string,
                t = string_printf(c"config: \"%s\" must be an object of name -> weight".p(), rt::va!(key))
            );
            error.assign_move(t);
        }
        return false;
    }
    let range = weights.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let name = parts.first.p();
        let value = parts.second.p();
        if !value.is_number() || value.as_number() < 0.0 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"config: weight of \"%s\" must be a non-negative number".p(),
                        rt::va!(name.c_str())
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        pairs.emplace_back_with_2_args::<Ptr<string>, f64, _, Ptr<f64>>(name, Ptr::to(&mut value.as_number()));
        begin.inc();
    }
    true
}

pub unsafe fn selection_config_json(ret: Ptr<string>, cfg: Ptr<SelectionConfig>, default_name: string_view) {
    rt::scoped!(JsonObject, o = JsonObject::new());
    o.add(
        string_view::of(c"strategy"),
        rt::scoped(if cfg.strategy.empty() {
            string::with_string_view(default_name, rt::zeroed!(allocator<i8>))
        } else {
            string::new_copy(cfg.strategy.p())
        })
        .0
        .to_basic_string_view(),
    );
    {
        rt::temp!(t, string);
        o.add_raw(
            string_view::of(c"params"),
            ({
                if cfg.params.is_null() {
                    *t.p().m() = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>));
                } else {
                    cfg.params.to_string(t.p());
                }
                t.live()
            })
            .to_basic_string_view(),
        );
    }
    o.to_string(ret);
}

/// Parses "Name=W,Name2=W2" from the command line.
pub unsafe fn parse_weight_list(
    items: Ptr<vector<string, allocator<string>>>,
    out: Ptr<VectorStringPairF64>,
    error: Ptr<string>,
) -> bool {
    for item in rt::each(items.begin().__i, items.end().__i) {
        let eq = item.find_2(b'=' as i8, 0);
        if eq == usize::MAX || eq == 0 || eq.wrapping_add(1) >= item.size() {
            {
                rt::object!(string, t = string_printf(c"expected NAME=WEIGHT, got '%s'".p(), rt::va!(item.c_str())));
                error.assign_move(t);
            }
            return false;
        }
        let start = item.c_str().add(eq).add(1);
        let mut end: Ptr<i8> = Ptr::null();
        let mut weight = strtod(start.raw(), end.p().raw());
        if end == start || *end != 0 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::object!(string, t = item.substr(0, eq));
                rt::object!(
                    string,
                    t_2 = string_printf(
                        c"weight of '%s' must be a non-negative number, got '%s'".p(),
                        rt::va!(t.c_str(), start)
                    )
                );
                error.assign_move(t_2);
            }
            return false;
        }
        rt::object!(string, t = item.substr(0, eq));
        out.emplace_back_with_2_args::<string, Ptr<f64>, _, _>(t, weight.p());
    }
    true
}

pub unsafe fn read_minimizer_options(object: Ptr<JsonValue>, m: Ptr<MinimizerOptions>) {
    if !object.is_object() {
        return;
    }
    m.m().max_tests = object.get_int(string_view::of(c"max_tests"), m.max_tests as isize) as i32;
    m.m().max_time_ms = object.get_int(string_view::of(c"max_time_ms"), m.max_time_ms as isize) as usize;
    m.m().max_rounds = object.get_int(string_view::of(c"max_rounds"), m.max_rounds as isize) as i32;
    m.m().target_time_ms = object.get_int(string_view::of(c"target_time_ms"), m.target_time_ms as isize) as usize;
    m.m().min_tests = object.get_int(string_view::of(c"min_tests"), m.min_tests as isize) as i32;
}

pub unsafe fn minimizer_options_json(ret: Ptr<string>, m: Ptr<MinimizerOptions>) {
    rt::scoped!(JsonObject, o = JsonObject::new());
    o.add_i32(string_view::of(c"max_tests"), m.max_tests);
    o.add_usize(string_view::of(c"max_time_ms"), m.max_time_ms);
    o.add_i32(string_view::of(c"max_rounds"), m.max_rounds);
    o.add_usize(string_view::of(c"target_time_ms"), m.target_time_ms);
    o.add_i32(string_view::of(c"min_tests"), m.min_tests);
    o.to_string(ret);
}

// --- stages ----------------------------------------------------------------

/// Reads the three common knobs of a stage ("log", "capture", "stats").
pub unsafe fn read_stage_options(
    stage: Stage,
    object: Ptr<JsonValue>,
    out: Ptr<StageOptions>,
    error: Ptr<string>,
) -> bool {
    rt::scoped!(string, stage_name = string::with_string_view(stages::stage_name(stage), rt::zeroed!(allocator<i8>)));
    if object.has(string_view::of(c"log")) {
        let log = object.get(string_view::of(c"log"));
        if !log.is_string() || (!eq_str(log.as_string(), c"events".p()) && !eq_str(log.as_string(), c"off".p())) {
            {
                rt::object!(string, t = add_str_copy(c"config: stages.".p(), stage_name.p()));
                rt::object!(string, t_2 = add_string(t, c".log must be \"events\" or \"off\"".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        out.m().events = eq_str(log.as_string(), c"events".p());
    }
    if object.has(string_view::of(c"capture")) {
        rt::scoped!(string, detail = string::new());
        if !CaptureRule::from_json(stage, object.get(string_view::of(c"capture")), out.capture.p(), detail.p()) {
            {
                rt::object!(string, t = add_str_copy(c"config: stages.".p(), stage_name.p()));
                rt::object!(string, t_2 = add_string(t, c": ".p()));
                rt::object!(string, t_3 = add_string_string_copy(t_2, detail.p()));
                error.assign_move(t_3);
            }
            return false;
        }
    }
    if object.has(string_view::of(c"stats")) {
        out.m().stats = object.get_bool(string_view::of(c"stats"), out.stats);
    }
    true
}

/// The names of a constant list of keys, for an error message.
pub unsafe fn join_keys(ret: Ptr<string>, keys: initializer_list<string_view>) {
    join_names(
        ret,
        Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::with_first_first_3(keys.begin(), keys.end())).0),
    );
}

/// The "stages" block: every stage with its own parameters (which are the
/// policy fields of FuzzConfig) plus log/capture/stats.
pub unsafe fn read_stages(json: Ptr<JsonValue>, c: Ptr<FuzzConfig>, error: Ptr<string>) -> bool {
    let stages = json.get(string_view::of(c"stages"));
    if (*stages).is_null() {
        return true;
    }
    if !stages.is_object() {
        error.assign_str_2(c"config: \"stages\" must be an object".p());
        return false;
    }
    // Known parameter keys per stage; "log", "capture" and "stats" are
    // common to all.
    let range = stages.as_object();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        let stage_name = parts.first.p();
        let object = parts.second.p();
        let mut stage = Stage::Pick;
        if !parse_stage(stage_name.to_basic_string_view(), stage.p()) {
            {
                rt::object!(string, t = add_str_copy(c"config: unknown stage \"".p(), stage_name));
                rt::object!(
                    string,
                    t_2 = add_string(t, c"\" (known: pick, prefix, mutate, check, minimize, publish)".p())
                );
                error.assign_move(t_2);
            }
            return false;
        }
        if !object.is_object() {
            {
                rt::object!(string, t = add_str_copy(c"config: stages.".p(), stage_name));
                rt::object!(string, t_2 = add_string(t, c" must be an object".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        let keys = READ_STAGES_KEYS.p().cast::<initializer_list<string_view>>().offset(stage as isize);
        let range_2 = object.as_object();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !eq_wrap_iter(begin_2, end_2) {
            let parts_2 = begin_2.deref();
            let key = parts_2.first.p();
            let known = find_2(READ_STAGES_COMMON.p().begin(), READ_STAGES_COMMON.p().end(), key)
                != READ_STAGES_COMMON.p().end()
                || find_2(keys.begin(), keys.end(), key) != keys.end();
            if !known {
                error.assign_str_2(c"config: unknown key \"".p());
                error.add_assign(key);
                error.add_assign_2(c"\" in stages.".p());
                error.add_assign(stage_name);
                error.add_assign_2(c" (known: ".p());
                {
                    rt::object!(string, t = join_keys(*keys));
                    error.add_assign(t);
                }
                error.add_assign_2(if keys.size() == 0 { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() });
                {
                    rt::object!(string, t = join_keys(*READ_STAGES_COMMON.p()));
                    error.add_assign(t);
                }
                error.add_assign_i8(b')' as i8);
                return false;
            }
            begin_2.inc();
        }
        if !read_stage_options(stage, object, c.stage_mut(stage), error) {
            return false;
        }
        match stage {
            Stage::Pick => {}
            Stage::Prefix => {
                c.m().value_prefix = object.get_bool(string_view::of(c"enabled"), c.value_prefix);
                c.m().prefix_min_values =
                    object.get_int(string_view::of(c"min_values"), c.prefix_min_values as isize) as i32;
                c.m().prefix_extra_values =
                    object.get_int(string_view::of(c"extra_values"), c.prefix_extra_values as isize) as i32;
                c.m().prefix_from_scratch = object.get_bool(string_view::of(c"from_scratch"), c.prefix_from_scratch);
            }
            Stage::Mutate => {
                c.m().consecutive_mutations =
                    object.get_int(string_view::of(c"consecutive"), c.consecutive_mutations as isize) as i32;
                c.m().mutation_rounds = object.get_int(string_view::of(c"rounds"), c.mutation_rounds as isize) as i32;
                c.m().scratch_codegen_links =
                    object.get_int(string_view::of(c"scratch_codegen"), c.scratch_codegen_links as isize) as i32;
            }
            Stage::Check => {
                c.m().min_reruns = object.get_int(string_view::of(c"min_reruns"), c.min_reruns as isize) as i32;
                c.m().min_stable_reruns =
                    object.get_int(string_view::of(c"min_stable_reruns"), c.min_stable_reruns as isize) as i32;
                c.m().max_reruns = object.get_int(string_view::of(c"max_reruns"), c.max_reruns as isize) as i32;
                c.m().flaky_threshold =
                    object.get_int(string_view::of(c"flaky_threshold"), c.flaky_threshold as isize) as i32;
            }
            Stage::Minimize => {
                c.m().minimize = object.get_bool(string_view::of(c"enabled"), c.minimize);
                read_minimizer_options(object, c.minimizer.p());
                c.m().probe_timeout_factor =
                    object.get_number(string_view::of(c"probe_timeout_factor"), c.probe_timeout_factor);
                c.m().probe_timeout_extra_ms =
                    object.get_number(string_view::of(c"probe_timeout_extra_ms"), c.probe_timeout_extra_ms);
                c.m().probe_timeout_min_ms =
                    object.get_number(string_view::of(c"probe_timeout_min_ms"), c.probe_timeout_min_ms);
                c.m().verify_attempts =
                    object.get_int(string_view::of(c"verify_attempts"), c.verify_attempts as isize) as i32;
                if object.has(string_view::of(c"reducers")) {
                    let list = object.get(string_view::of(c"reducers"));
                    if !list.is_array() {
                        error.assign_str_2(c"config: stages.minimize.reducers must be a list of reducer names".p());
                        return false;
                    }
                    c.minimizer_reducers.clear_2();
                    let range_3 = list.as_array();
                    for name in rt::each(range_3.begin().__i, range_3.end().__i) {
                        if !name.is_string() {
                            error.assign_str_2(c"config: stages.minimize.reducers must be a list of reducer names".p());
                            return false;
                        }
                        c.minimizer_reducers.push_back_copy_3(name.as_string());
                    }
                }
            }
            Stage::Publish => {
                c.m().save_corpus = object.get_bool(string_view::of(c"save_corpus"), c.save_corpus);
            }
        }
        begin.inc();
    }
    true
}

/// Known parameter keys per stage; "log", "capture" and "stats" are
/// common to all.
pub static READ_STAGES_COMMON: rt::Const<initializer_list<string_view>> =
    rt::Const::new(initializer_list::<string_view>::of(READ_STAGES_COMMON_VALUE.p().raw()));

pub static READ_STAGES_COMMON_VALUE: rt::Const<[string_view; 3]> =
    rt::Const::new([string_view::of(c"log"), string_view::of(c"capture"), string_view::of(c"stats")]);

pub static READ_STAGES_KEYS: rt::Const<[initializer_list<string_view>; 6]> = rt::Const::new([
    initializer_list::<string_view> { __begin: Ptr::null(), __size: 0 },
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE.p().raw()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_2.p().raw()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_3.p().raw()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_4.p().raw()),
    initializer_list::<string_view>::of(READ_STAGES_KEYS_VALUE_5.p().raw()),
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

pub unsafe fn stages_json(ret: Ptr<string>, c: Ptr<FuzzConfig>) {
    let common = move |stage: Stage, o: Ptr<JsonObject>| {
        let opt = c.stage(stage);
        (*o).add_str(string_view::of(c"log"), if opt.events { c"events".p() } else { c"off".p() });
        {
            rt::temp!(t, string);
            o.add_raw(
                string_view::of(c"capture"),
                ({
                    opt.capture.to_json(t.p());
                    t.live()
                })
                .to_basic_string_view(),
            );
        }
        (*o).add_bool(string_view::of(c"stats"), opt.stats);
    };
    rt::scoped!(JsonObject, stages = JsonObject::new());
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        common(Stage::Pick, o.p());
        let a = string_view::of(c"pick");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        o.add_bool(string_view::of(c"enabled"), c.value_prefix);
        (*(*o.add_i32(string_view::of(c"min_values"), c.prefix_min_values))
            .add_i32(string_view::of(c"extra_values"), c.prefix_extra_values))
        .add_bool(string_view::of(c"from_scratch"), c.prefix_from_scratch);
        common(Stage::Prefix, o.p());
        let a = string_view::of(c"prefix");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        (*(*o.add_i32(string_view::of(c"consecutive"), c.consecutive_mutations))
            .add_i32(string_view::of(c"rounds"), c.mutation_rounds))
        .add_i32(string_view::of(c"scratch_codegen"), c.scratch_codegen_links);
        common(Stage::Mutate, o.p());
        let a = string_view::of(c"mutate");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        (*o.add_i32(string_view::of(c"min_reruns"), c.min_reruns))
            .add_i32(string_view::of(c"min_stable_reruns"), c.min_stable_reruns);
        (*o.add_i32(string_view::of(c"max_reruns"), c.max_reruns))
            .add_i32(string_view::of(c"flaky_threshold"), c.flaky_threshold);
        common(Stage::Check, o.p());
        let a = string_view::of(c"check");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        o.add_bool(string_view::of(c"enabled"), c.minimize);
        (*o.add_i32(string_view::of(c"max_tests"), c.minimizer.max_tests))
            .add_usize(string_view::of(c"max_time_ms"), c.minimizer.max_time_ms);
        (*o.add_i32(string_view::of(c"max_rounds"), c.minimizer.max_rounds))
            .add_usize(string_view::of(c"target_time_ms"), c.minimizer.target_time_ms);
        o.add_i32(string_view::of(c"min_tests"), c.minimizer.min_tests);
        (*o.add_f64(string_view::of(c"probe_timeout_factor"), c.probe_timeout_factor))
            .add_f64(string_view::of(c"probe_timeout_extra_ms"), c.probe_timeout_extra_ms);
        (*o.add_f64(string_view::of(c"probe_timeout_min_ms"), c.probe_timeout_min_ms))
            .add_i32(string_view::of(c"verify_attempts"), c.verify_attempts);
        {
            // The effective order: without a configured list, the default one.
            rt::scoped!(vector<string, allocator<string>>, reducers = vector::new_copy_vector(c.minimizer_reducers.p()));
            if reducers.empty() {
                reducers.assign_first_string_view(Minimizer::default_order().begin(), Minimizer::default_order().end());
            }
            o.add_array_string(string_view::of(c"reducers"), reducers.p());
        }
        common(Stage::Minimize, o.p());
        let a = string_view::of(c"minimize");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    {
        rt::scoped!(JsonObject, o = JsonObject::new());
        o.add_bool(string_view::of(c"save_corpus"), c.save_corpus);
        common(Stage::Publish, o.p());
        let a = string_view::of(c"publish");
        rt::object!(string, t = o.to_string());
        stages.add_raw(a, t.to_basic_string_view());
    }
    stages.to_string(ret);
}

/// Applies one layer of JSON configuration to `c`. If `kept_extra_args` is
/// not null, it collects the "d8_extra_args" that are still in the d8 flags
/// after this layer.
pub unsafe fn apply_json(
    json: Ptr<JsonValue>,
    c: Ptr<FuzzConfig>,
    error: Ptr<string>,
    kept_extra_args: Ptr<vector<string, allocator<string>>>,
) -> bool {
    if !json.is_object() {
        error.assign_str_2(c"config: top level must be an object".p());
        return false;
    }
    c.m().jobs = json.get_int(string_view::of(c"jobs"), c.jobs as isize) as i32;
    c.m().seed = json.get_int(string_view::of(c"seed"), c.seed as isize) as usize;
    {
        rt::object!(string, t = json.get_string(string_view::of(c"out_dir"), c.out_dir.to_basic_string_view()));
        c.out_dir.assign_move(t);
    }
    {
        rt::object!(string, t = json.get_string(string_view::of(c"import_root"), c.import_root.to_basic_string_view()));
        c.import_root.assign_move(t);
    }
    c.m().duration_sec = json.get_number(string_view::of(c"duration_sec"), c.duration_sec);
    c.m().max_execs = json.get_int(string_view::of(c"max_execs"), c.max_execs as isize) as usize;
    c.m().stats_interval_sec = json.get_number(string_view::of(c"stats_interval_sec"), c.stats_interval_sec);
    c.m().component_stats = json.get_bool(string_view::of(c"component_stats"), c.component_stats);
    c.m().save_corpus = json.get_bool(string_view::of(c"save_corpus"), c.save_corpus);
    c.m().introspect = json.get_bool(string_view::of(c"introspect"), c.introspect);
    c.m().introspect_timeout_ms = json.get_number(string_view::of(c"introspect_timeout_ms"), c.introspect_timeout_ms);
    {
        rt::object!(string, t = json.get_string(string_view::of(c"v8_flags"), c.v8_flags.to_basic_string_view()));
        c.v8_flags.assign_move(t);
    }
    c.m().syntax_check = json.get_bool(string_view::of(c"syntax_check"), c.syntax_check);
    c.m().consecutive_mutations =
        json.get_int(string_view::of(c"consecutive_mutations"), c.consecutive_mutations as isize) as i32;
    c.m().mutation_rounds = json.get_int(string_view::of(c"mutation_rounds"), c.mutation_rounds as isize) as i32;
    c.m().min_reruns = json.get_int(string_view::of(c"min_reruns"), c.min_reruns as isize) as i32;
    c.m().min_stable_reruns = json.get_int(string_view::of(c"min_stable_reruns"), c.min_stable_reruns as isize) as i32;
    c.m().max_reruns = json.get_int(string_view::of(c"max_reruns"), c.max_reruns as isize) as i32;
    c.m().flaky_threshold = json.get_int(string_view::of(c"flaky_threshold"), c.flaky_threshold as isize) as i32;
    c.m().value_prefix = json.get_bool(string_view::of(c"value_prefix"), c.value_prefix);
    c.m().minimize = json.get_bool(string_view::of(c"minimize"), c.minimize);
    c.m().minimize_crashes = json.get_bool(string_view::of(c"minimize_crashes"), c.minimize_crashes);
    c.m().harvest_crashes = json.get_bool(string_view::of(c"harvest_crashes"), c.harvest_crashes);
    c.m().randomize_d8_flags = json.get_bool(string_view::of(c"randomize_d8_flags"), c.randomize_d8_flags);
    {
        rt::object!(
            string,
            t = json.get_string(string_view::of(c"d8_flag_profile"), c.d8_flag_profile.to_basic_string_view())
        );
        c.d8_flag_profile.assign_move(t);
    }
    c.m().minimize_code_edges = json.get_bool(string_view::of(c"minimize_code_edges"), c.minimize_code_edges);
    c.m().minimize_imports = json.get_bool(string_view::of(c"minimize_imports"), c.minimize_imports);
    c.m().import_all = json.get_bool(string_view::of(c"import_all"), c.import_all);
    c.m().initial_programs = json.get_int(string_view::of(c"initial_programs"), c.initial_programs as isize) as i32;
    if json.has(string_view::of(c"scheduler")) {
        rt::temp!(t, SelectionConfig);
        c.selection.seeds.assign_move({
            let v = t.p();
            json.get_string(
                v.strategy.p(),
                string_view::of(c"scheduler"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            );
            v.m().params = JsonValue::new();
            t.live()
        });
    }
    c.m().crash_reruns = json.get_int(string_view::of(c"crash_reruns"), c.crash_reruns as isize) as i32;
    c.m().crash_reruns_stop_after =
        json.get_int(string_view::of(c"crash_reruns_stop_after"), c.crash_reruns_stop_after as isize) as i32;
    c.m().max_crashes_per_signature =
        json.get_int(string_view::of(c"max_crashes_per_signature"), c.max_crashes_per_signature as isize) as i32;
    c.m().minimize_crashes_per_signature = json
        .get_int(string_view::of(c"minimize_crashes_per_signature"), c.minimize_crashes_per_signature as isize)
        as i32;
    c.m().crash_history = json.get_int(string_view::of(c"crash_history"), c.crash_history as isize) as i32;
    c.m().crash_history_budget_sec =
        json.get_number(string_view::of(c"crash_history_budget_sec"), c.crash_history_budget_sec);
    c.m().crash_bundle_runs = json.get_int(string_view::of(c"crash_bundle_runs"), c.crash_bundle_runs as isize) as i32;
    c.m().target.timeout_us =
        rt::f64_to_usize(json.get_number(string_view::of(c"timeout_ms"), c.target.timeout_us as f64 / 1000.0) * 1000.0);
    c.m().target.max_execs_before_respawn =
        json.get_int(string_view::of(c"max_execs_before_respawn"), c.target.max_execs_before_respawn as isize) as i32;
    if json.has(string_view::of(c"d8")) {
        rt::object!(
            string,
            t = json.get_string(
                string_view::of(c"d8"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            )
        );
        c.target.executable.assign_move(t);
    }
    let d8_args = json.get(string_view::of(c"d8_args"));
    if d8_args.is_array() {
        // "d8_args" replaces all the d8 flags of the earlier layers.
        c.target.args.clear_2();
        if !kept_extra_args.is_null() {
            kept_extra_args.clear_2();
        }
        let range = d8_args.as_array();
        for arg in rt::each(range.begin().__i, range.end().__i) {
            if arg.is_string() {
                c.target.args.push_back_copy_3(arg.as_string());
            }
        }
    }
    // Appended to the d8 flags, like --d8-extra-args (presets use it).
    let d8_extra_args = json.get(string_view::of(c"d8_extra_args"));
    if d8_extra_args.is_array() {
        let range = d8_extra_args.as_array();
        for arg in rt::each(range.begin().__i, range.end().__i) {
            if arg.is_string() {
                c.target.args.push_back_copy_3(arg.as_string());
                if !kept_extra_args.is_null() {
                    kept_extra_args.push_back_copy_3(arg.as_string());
                }
            }
        }
    }
    read_minimizer_options(json.get(string_view::of(c"minimizer")), c.minimizer.p());
    read_minimizer_options(json.get(string_view::of(c"crash_minimizer")), c.crash_minimizer.p());
    let imports = json.get(string_view::of(c"imports"));
    if imports.is_array() {
        c.imports.clear_2();
        let range = imports.as_array();
        for path in rt::each(range.begin().__i, range.end().__i) {
            if path.is_string() {
                c.imports.push_back_copy_3(path.as_string());
            }
        }
    }
    if json.has(string_view::of(c"prelude")) {
        rt::object!(string, t = json.get_string(string_view::of(c"prelude"), string_view::of(c"default")));
        c.prelude_source.assign_move(t);
    }
    // When both "imports" and "init" are present (such as in a full config dump
    // where "imports" is edited in place), keep explicit "imports" if "init"
    // only carries the default "generate" strategy.
    rt::scoped!(vector<string, allocator<string>>, explicit_imports = vector::new_copy_vector(c.imports.p()));
    if !read_init_config(json.get(string_view::of(c"init")), c, error)
        || !read_accept_config(json.get(string_view::of(c"accept")), c, error)
        || !read_amplify_config(json.get(string_view::of(c"amplify")), c, error)
        || !read_coverage_config(json.get(string_view::of(c"coverage")), c, error)
    {
        return false;
    }
    if {
        rt::temp!(t, string);
        c.imports.empty()
            && !explicit_imports.empty()
            && eq_str(
                {
                    json.get(string_view::of(c"init")).get_string(
                        t.p(),
                        string_view::of(c"strategy"),
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    );
                    t.live()
                },
                c"generate".p(),
            )
            && imports.is_array()
            && !imports.as_array().empty()
    } {
        c.imports.assign_move_move(explicit_imports.p());
    }
    let selection = json.get(string_view::of(c"selection"));
    if !(*selection).is_null() && !selection.is_object() {
        error.assign_str_2(c"config: \"selection\" must be an object".p());
        return false;
    }
    if !read_selection_config(selection, c"seeds".p(), c.selection.seeds.p(), error)
        || !read_selection_config(selection, c"partners".p(), c.selection.partners.p(), error)
        || !read_selection_config(selection, c"mutators".p(), c.selection.mutators.p(), error)
        || !read_selection_config(selection, c"generators".p(), c.selection.generators.p(), error)
    {
        return false;
    }
    // Legacy shorthands: {"mutators": {"Name": weight}}, same for generators.
    rt::scoped!(VectorStringPairF64, pairs = VectorStringPairF64::new());
    if !read_legacy_weights(json, c"mutators".p(), pairs.p(), error)
        || !add_weight_overrides(c.selection.mutators.p(), pairs.p(), error)
    {
        return false;
    }
    pairs.clear_2();
    if !read_legacy_weights(json, c"generators".p(), pairs.p(), error)
        || !add_weight_overrides(c.selection.generators.p(), pairs.p(), error)
    {
        return false;
    }
    // Tunables: {"name": value}.
    let tunables = json.get(string_view::of(c"tunables"));
    if !(*tunables).is_null() {
        if !tunables.is_object() {
            error.assign_str_2(c"config: \"tunables\" must be an object of {\"name\": number}".p());
            return false;
        }
        let range = tunables.as_object();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            let value = parts.second.p();
            if !value.is_number() {
                {
                    rt::object!(string, t = add_str_copy(c"config: tunable \"".p(), name));
                    rt::object!(string, t_2 = add_string(t, c"\" must be a number".p()));
                    error.assign_move(t_2);
                }
                return false;
            }
            if !TunableRegistry::instance().set(name.to_basic_string_view(), value.as_number(), error) {
                {
                    rt::object!(string, t = add_str_copy(c"config: ".p(), error));
                    error.assign_move(t);
                }
                return false;
            }
            begin.inc();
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
    pub unsafe fn load(flags: Ptr<Flags>, c: Ptr<Self>, error: Ptr<string>, for_run: bool) -> bool {
        TunableRegistry::instance().reset();
        {
            rt::object!(vector<string, allocator<string>>, t = TargetOptions::default_args());
            c.target.args.assign_move_move(t);
        }
        // Fuzzing favours a short timeout: a mutant that runs longer than that is
        // almost always an endless loop, and it would eat the time of ten others.
        c.m().target.timeout_us = 500 * 1000;
        c.prelude_source.assign_str_2(c"default".p());
        // The "d8_extra_args" of the preset and of --config. The flag --d8-args
        // replaces the other d8 flags and keeps these flags.
        rt::scoped!(vector<string, allocator<string>>, kept_extra_args = vector::<string, allocator<string>>::new());
        // Layer 1b: a preset (DESIGN.md 8), a configuration for one use case:
        // --preset=NAME loads experimental/redline/presets/NAME.json (found next to
        // the binary, like the testdata), --preset=FILE.json any file. --config and
        // the flags override it.
        rt::object!(
            string,
            preset = flags.get_string(
                string_view::of(c"preset"),
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        if !preset.empty() {
            rt::scoped!(string, path = string::new_copy(preset));
            if path.find_2(b'/' as i8, 0) == usize::MAX && path.find_str(c".json".p(), 0) == usize::MAX {
                rt::scoped!(string, t = string::with_value(c"presets".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_5 = redline_data_dir(t.p()));
                rt::object!(string, t_4 = add_string(t_5, c"/".p()));
                rt::object!(string, t_3 = add_string_string_copy(t_4, preset));
                rt::object!(string, t_2 = add_string(t_3, c".json".p()));
                path.assign_move(t_2);
            }
            rt::scoped!(string, text = string::new());
            if !read_file_to_string(path.p(), text.p(), error) {
                {
                    rt::object!(string, t = add_str_copy(c"--preset=".p(), preset));
                    rt::object!(string, t_2 = add_string(t, c": ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, error));
                    error.assign_move(t_3);
                }
                return false;
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            if !JsonValue::parse(text.to_basic_string_view(), json.p(), error)
                || !apply_json(json.p(), c, error, kept_extra_args.p())
            {
                {
                    rt::object!(string, t = add_str_copy(c"--preset=".p(), preset));
                    rt::object!(string, t_2 = add_string(t, c": ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_2, error));
                    error.assign_move(t_3);
                }
                return false;
            }
        }
        // Layer 2: config file, or inline JSON ('{...}') for a one-off override
        // of any key from the command line.
        rt::object!(
            string,
            config_arg = flags.get_string(
                string_view::of(c"config"),
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        if !config_arg.empty() {
            rt::scoped!(string, text = string::new());
            rt::scoped!(string, where_ = string::with_value(c"--config".p(), rt::zeroed!(allocator<i8>)));
            if *config_arg.index_mut(0) as u8 == b'{' {
                text.assign_str_str_2(config_arg);
            } else {
                where_.assign_str_str_2(config_arg);
                if !read_file_to_string(config_arg, text.p(), error) {
                    return false;
                }
            }
            rt::scoped!(JsonValue, json = JsonValue::new());
            if !JsonValue::parse(text.to_basic_string_view(), json.p(), error) {
                {
                    rt::object!(string, t = add_string_copy(where_.p(), c":".p()));
                    rt::object!(string, t_2 = add_string_string_copy(t, error));
                    error.assign_move(t_2);
                }
                return false;
            }
            if !apply_json(json.p(), c, error, kept_extra_args.p()) {
                return false;
            }
        }
        // Layer 3: command line. Each target flag overrides the file only when
        // given; the executable falls back to the file, then to $REDLINE_D8.
        {
            rt::object!(
                string,
                d8 = flags.get_string(
                    string_view::of(c"d8"),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0
                    )
                )
            );
            if d8.empty() {
                d8.assign_str_str_2(c.target.executable.p());
            }
            if d8.empty() {
                let from_env = Ptr::new(getenv(c"REDLINE_D8".as_ptr()));
                if !from_env.is_null() {
                    d8.assign_str_2(from_env);
                }
            }
            if d8.empty() && for_run {
                error.assign_str_2(c"No target given: pass --d8=PATH, set \"d8\" in the config or $REDLINE_D8".p());
                return false;
            }
            if for_run && !d8.empty() && access(d8.c_str().raw(), 1) != 0 {
                {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"--d8=%s is not an executable file: %s".p(),
                            rt::va!(d8.c_str(), Ptr::new(strerror(*__errno_location())))
                        )
                    );
                    error.assign_move(t);
                }
                return false;
            }
            c.target.executable.assign_str_str_2(d8);
            if flags.has(string_view::of(c"d8-args")) {
                {
                    let a = string_view::of(c"d8-args");
                    rt::scoped!(
                        string,
                        t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(string, t_2 = flags.get_string(a, t.p()));
                    rt::object!(vector<string, allocator<string>>, t_3 = split_whitespace(t_2));
                    c.target.args.assign_move_move(t_3);
                }
                c.target.args.insert_copy_with_last_wrap_iter_ptr_2(
                    __wrap_iter::from_ptr(c.target.args.end_mut()),
                    kept_extra_args.begin_mut(),
                    kept_extra_args.end_mut(),
                );
            }
            {
                rt::local!(range, vector<string, allocator<string>>);
                {
                    let a = string_view::of(c"d8-extra-args");
                    rt::scoped!(
                        string,
                        t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(string, t_2 = flags.get_string(a, t.p()));
                    split_whitespace(range, t_2);
                }
                let _range = rt::guard(range);
                for arg in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    c.target.args.push_back_copy_3(arg);
                }
            }
            {
                rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"d8-env"), b',' as i8));
                for entry in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    let eq = entry.find_2(b'=' as i8, 0);
                    if eq == usize::MAX {
                        {
                            rt::object!(
                                string,
                                t = string_printf(
                                    c"--d8-env entry '%s' is not of the form KEY=VALUE".p(),
                                    rt::va!(entry.c_str())
                                )
                            );
                            error.assign_move(t);
                        }
                        return false;
                    }
                    rt::object!(string, t = entry.substr(0, eq));
                    rt::object!(string, t_2 = entry.substr(eq.wrapping_add(1), usize::MAX));
                    c.target.extra_env.emplace_back_with_2_args::<string, string, _, _>(t, t_2);
                }
            }
            if flags.has(string_view::of(c"timeout-ms")) {
                let timeout_ms = flags.get_int(string_view::of(c"timeout-ms"), 1000);
                if timeout_ms <= 0 {
                    error.assign_str_2(c"--timeout-ms must be positive".p());
                    return false;
                }
                c.m().target.timeout_us = (timeout_ms as usize).wrapping_mul(1000);
            }
            if flags.has(string_view::of(c"max-execs-before-respawn")) {
                c.m().target.max_execs_before_respawn =
                    flags.get_int(string_view::of(c"max-execs-before-respawn"), 1000) as i32;
            }
            c.m().target.capture_output = flags.get_bool(string_view::of(c"capture-output"), c.target.capture_output);
        }
        c.m().jobs = flags.get_int(string_view::of(c"jobs"), c.jobs as isize) as i32;
        c.m().seed = flags.get_int(string_view::of(c"seed"), c.seed as isize) as usize;
        // Coverage counters and change-based fuzzing.
        {
            let a = string_view::of(c"targets");
            rt::scoped!(string, t = string::new_copy(c.targets_file.p()));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.targets_file.assign_move(t_2);
        }
        c.m().watch_optimized = flags.get_bool(string_view::of(c"watch-optimized"), c.watch_optimized);
        c.m().focus = flags.get_bool(string_view::of(c"focus"), c.focus);
        {
            let w = c.feature_weights.p();
            w.m().target_boost = flags.get_double(string_view::of(c"target-boost"), w.target_boost);
            w.m().builtins = flags.get_double(string_view::of(c"builtins-weight"), w.builtins);
            w.m().optimized = flags.get_double(string_view::of(c"optimized-weight"), w.optimized);
            w.m().bucket = flags.get_double(string_view::of(c"bucket-weight"), w.bucket);
            w.m().unfocused = flags.get_double(string_view::of(c"unfocused-weight"), w.unfocused);
            w.m().optimized_in_focus = flags.get_bool(string_view::of(c"focus-optimized"), w.optimized_in_focus);
            rt::local!(t, [f64; 5]);
            *t.cast::<f64>().m() = w.target_boost;
            *t.cast::<f64>().add(1).m() = w.builtins;
            *t.cast::<f64>().add(2).m() = w.optimized;
            *t.cast::<f64>().add(3).m() = w.bucket;
            *t.cast::<f64>().add(4).m() = w.unfocused;
            let range = initializer_list::<f64>::of(t.raw());
            for x in rt::values(range.begin(), range.end()) {
                if !isfinite_f64(x) || x < 0.0 {
                    error.assign_str_2(c"the coverage weights must be finite and >= 0".p());
                    return false;
                }
            }
        }
        {
            let a = string_view::of(c"out");
            rt::scoped!(string, t = string::new_copy(c.out_dir.p()));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.out_dir.assign_move(t_2);
        }
        {
            let a = string_view::of(c"import-root");
            rt::scoped!(string, t = string::new_copy(c.import_root.p()));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.import_root.assign_move(t_2);
        }
        c.m().duration_sec = flags.get_double(string_view::of(c"duration"), c.duration_sec);
        c.m().max_execs = flags.get_int(string_view::of(c"max-execs"), c.max_execs as isize) as usize;
        c.m().stats_interval_sec = flags.get_double(string_view::of(c"stats-interval"), c.stats_interval_sec);
        c.m().component_stats = flags.get_bool(string_view::of(c"component-stats"), c.component_stats);
        c.m().save_corpus = flags.get_bool(string_view::of(c"save-corpus"), c.save_corpus);
        c.m().quiet = flags.get_bool(string_view::of(c"quiet"), c.quiet);
        c.m().introspect = flags.get_bool(string_view::of(c"introspect"), c.introspect);
        c.m().syntax_check = flags.get_bool(string_view::of(c"syntax-check"), c.syntax_check);
        c.m().consecutive_mutations =
            flags.get_int(string_view::of(c"consecutive-mutations"), c.consecutive_mutations as isize) as i32;
        c.m().mutation_rounds = flags.get_int(string_view::of(c"rounds"), c.mutation_rounds as isize) as i32;
        c.m().min_reruns = flags.get_int(string_view::of(c"min-reruns"), c.min_reruns as isize) as i32;
        c.m().min_stable_reruns =
            flags.get_int(string_view::of(c"min-stable-reruns"), c.min_stable_reruns as isize) as i32;
        c.m().max_reruns = flags.get_int(string_view::of(c"max-reruns"), c.max_reruns as isize) as i32;
        c.m().flaky_threshold = flags.get_int(string_view::of(c"flaky-threshold"), c.flaky_threshold as isize) as i32;
        c.m().value_prefix = flags.get_bool(string_view::of(c"value-prefix"), c.value_prefix);
        c.m().minimize = flags.get_bool(string_view::of(c"minimize"), c.minimize);
        c.m().harvest_crashes = flags.get_bool(string_view::of(c"harvest-crashes"), c.harvest_crashes);
        c.m().randomize_d8_flags = flags.get_bool(string_view::of(c"randomize-d8-flags"), c.randomize_d8_flags);
        {
            let a = string_view::of(c"d8-flag-profile");
            rt::scoped!(string, t = string::new_copy(c.d8_flag_profile.p()));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.d8_flag_profile.assign_move(t_2);
        }
        c.m().minimize_code_edges = flags.get_bool(string_view::of(c"minimize-code-edges"), c.minimize_code_edges);
        c.m().minimize_crashes = flags.get_bool(string_view::of(c"minimize-crashes"), c.minimize_crashes);
        c.m().minimize_imports = flags.get_bool(string_view::of(c"minimize-imports"), c.minimize_imports);
        c.m().import_all = flags.get_bool(string_view::of(c"import-all"), c.import_all);
        c.m().initial_programs =
            flags.get_int(string_view::of(c"initial-programs"), c.initial_programs as isize) as i32;
        c.m().minimizer.max_tests =
            flags.get_int(string_view::of(c"minimizer-max-tests"), c.minimizer.max_tests as isize) as i32;
        c.m().minimizer.max_time_ms =
            flags.get_int(string_view::of(c"minimizer-max-time-ms"), c.minimizer.max_time_ms as isize) as usize;
        c.m().minimizer.target_time_ms =
            flags.get_int(string_view::of(c"minimizer-target-time-ms"), c.minimizer.target_time_ms as isize) as usize;
        c.m().crash_reruns = flags.get_int(string_view::of(c"crash-reruns"), c.crash_reruns as isize) as i32;
        c.m().max_crashes_per_signature =
            flags.get_int(string_view::of(c"max-crashes-per-signature"), c.max_crashes_per_signature as isize) as i32;
        c.m().minimize_crashes_per_signature = flags
            .get_int(string_view::of(c"minimize-crashes-per-signature"), c.minimize_crashes_per_signature as isize)
            as i32;
        c.m().crash_history = flags.get_int(string_view::of(c"crash-history"), c.crash_history as isize) as i32;
        c.m().crash_history_budget_sec =
            flags.get_double(string_view::of(c"crash-history-budget"), c.crash_history_budget_sec);
        c.m().crash_bundle_runs =
            flags.get_int(string_view::of(c"crash-bundle-runs"), c.crash_bundle_runs as isize) as i32;
        c.m().crash_minimizer.max_tests =
            flags.get_int(string_view::of(c"crash-minimizer-max-tests"), c.crash_minimizer.max_tests as isize) as i32;
        c.m().crash_minimizer.max_time_ms = flags
            .get_int(string_view::of(c"crash-minimizer-max-time-ms"), c.crash_minimizer.max_time_ms as isize)
            as usize;
        if flags.has(string_view::of(c"scheduler")) {
            // The flag names a strategy without parameters: it replaces the
            // whole seeds setting, including parameters a config file gave to
            // another strategy.
            rt::temp!(t, string);
            rt::temp!(t_2, SelectionConfig);
            let v = t_2.p();
            let a = string_view::of(c"scheduler");
            *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            flags.get_string(v.strategy.p(), a, t.live());
            v.m().params = JsonValue::new();
            c.selection.seeds.assign_move(t_2.live());
        }
        {
            let a = string_view::of(c"v8-flags");
            rt::scoped!(string, t = string::new_copy(c.v8_flags.p()));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.v8_flags.assign_move(t_2);
        }
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"import"), b',' as i8));
            for path in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                c.imports.push_back_copy_3(path);
            }
        }
        rt::scoped!(VectorStringPairF64, pairs = VectorStringPairF64::new());
        if {
            rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"mutator-weights"), b',' as i8));
            !parse_weight_list(t, pairs.p(), error)
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"disable-mutator"), b',' as i8));
            for name in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                pairs.emplace_back_with_2_args::<Ptr<string>, f64, _, Ptr<f64>>(name, Ptr::to(&mut 0.0));
            }
        }
        if !add_weight_overrides(c.selection.mutators.p(), pairs.p(), error) {
            return false;
        }
        pairs.clear_2();
        if {
            rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"generator-weights"), b',' as i8));
            !parse_weight_list(t, pairs.p(), error)
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"disable-generator"), b',' as i8));
            for name in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                pairs.emplace_back_with_2_args::<Ptr<string>, f64, _, Ptr<f64>>(name, Ptr::to(&mut 0.0));
            }
        }
        if !add_weight_overrides(c.selection.generators.p(), pairs.p(), error) {
            return false;
        }
        c.m().prefix_min_values =
            flags.get_int(string_view::of(c"prefix-min-values"), c.prefix_min_values as isize) as i32;
        c.m().prefix_extra_values =
            flags.get_int(string_view::of(c"prefix-extra-values"), c.prefix_extra_values as isize) as i32;
        c.m().prefix_from_scratch = flags.get_bool(string_view::of(c"prefix-from-scratch"), c.prefix_from_scratch);
        c.m().scratch_codegen_links =
            flags.get_int(string_view::of(c"scratch-codegen"), c.scratch_codegen_links as isize) as i32;
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"capture"), b';' as i8));
            for rule in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                let mut stage = Stage::Pick;
                rt::scoped!(CaptureRule, capture = CaptureRule::new());
                if !CaptureRule::from_flag(rule.to_basic_string_view(), stage.p(), capture.p(), error) {
                    return false;
                }
                c.stage_mut(stage).capture.assign(capture.p());
            }
        }
        if flags.has(string_view::of(c"tunable")) && {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            !TunableRegistry::instance().set_from_list(
                ({
                    let a = string_view::of(c"tunable");
                    *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                    flags.get_string(t_2.p(), a, t.live());
                    t_2.live()
                })
                .to_basic_string_view(),
                error,
            )
        } {
            return false;
        }
        {
            rt::object!(vector<string, allocator<string>>, range = flags.get_list(string_view::of(c"stage-log"), b',' as i8));
            for name in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                let mut stage = Stage::Pick;
                if !parse_stage(name.to_basic_string_view(), stage.p()) {
                    {
                        rt::object!(string, t = add_str_copy(c"--stage-log: unknown stage '".p(), name));
                        rt::object!(
                            string,
                            t_2 = add_string(t, c"' (known: pick, prefix, mutate, check, minimize, publish)".p())
                        );
                        error.assign_move(t_2);
                    }
                    return false;
                }
                c.stage_mut(stage).m().events = true;
            }
        }
        if flags.has(string_view::of(c"prelude")) {
            let a = string_view::of(c"prelude");
            rt::scoped!(string, t = string::with_value(c"default".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = flags.get_string(a, t.p()));
            c.prelude_source.assign_move(t_2);
        }
        // Resolve the prelude.
        if c.prelude_source.empty() || eq_str(c.prelude_source.p(), c"default".p()) {
            c.prelude.assign_move(Ptr::to(
                &mut rt::scoped(string::with_string_view(default_prelude(), rt::zeroed!(allocator<i8>))).0,
            ));
            c.prelude_source.assign_str_2(c"default".p());
        } else if eq_str(c.prelude_source.p(), c"none".p()) {
            c.prelude.clear();
        } else if !read_file_to_string(c.prelude_source.p(), c.prelude.p(), error) {
            return false;
        }
        // Validation.
        if c.jobs < 1 {
            error.assign_str_2(c"--jobs must be at least 1".p());
            return false;
        }
        let mut flag_profile = D8FlagProfile::Maglev;
        if !parse_d8_flag_profile(c.d8_flag_profile.p(), flag_profile.p()) {
            {
                rt::object!(
                    string,
                    t = add_str_copy(
                        c"d8_flag_profile must be \"maglev\" or \"turbolev\", not \"".p(),
                        c.d8_flag_profile.p()
                    )
                );
                rt::object!(string, t_2 = add_string(t, c"\"".p()));
                error.assign_move(t_2);
            }
            return false;
        }
        // The run seed is drawn only when there is a run; --dump-config shows 0
        // (= from the clock) like the configuration said.
        if c.seed == 0 && for_run {
            c.m().seed = wall_clock_now_ms() ^ 0x5eed5eed5eed;
        }
        if c.consecutive_mutations < 1 {
            c.m().consecutive_mutations = 1;
        }
        if c.mutation_rounds < 0 {
            c.m().mutation_rounds = 0;
        }
        if c.prefix_min_values < 1 {
            c.m().prefix_min_values = 1;
        }
        if c.prefix_extra_values < 0 {
            c.m().prefix_extra_values = 0;
        }
        if c.scratch_codegen_links < 1 {
            c.m().scratch_codegen_links = 1;
        }
        if c.min_stable_reruns < 1 {
            c.m().min_stable_reruns = 1;
        }
        if c.min_reruns < c.min_stable_reruns {
            c.m().min_reruns = c.min_stable_reruns;
        }
        if c.max_reruns < c.min_reruns {
            c.m().max_reruns = c.min_reruns;
        }
        if c.flaky_threshold < 1 {
            c.m().flaky_threshold = 1;
        }
        if c.crash_reruns < 1 {
            c.m().crash_reruns = 1;
        }
        if c.crash_reruns_stop_after < 1 {
            c.m().crash_reruns_stop_after = 1;
        }
        if c.max_crashes_per_signature < 1 {
            c.m().max_crashes_per_signature = 1;
        }
        if c.crash_history < 0 {
            c.m().crash_history = 0;
        }
        if c.verify_attempts < 1 {
            c.m().verify_attempts = 1;
        }
        c.m().probe_timeout_factor = rt::max(0.0f64, c.probe_timeout_factor);
        c.m().probe_timeout_extra_ms = rt::max(0.0f64, c.probe_timeout_extra_ms);
        c.m().probe_timeout_min_ms = rt::max(0.0f64, c.probe_timeout_min_ms);
        c.m().introspect_timeout_ms = rt::max(1.0f64, c.introspect_timeout_ms);
        if !Self::validate_reducers(c.minimizer_reducers.p(), error) {
            return false;
        }
        Self::validate_selection(c.selection.p(), error)
    }

    /// Reports a reducer name in stages.minimize.reducers that does not exist.
    pub unsafe fn validate_reducers(names: Ptr<vector<string, allocator<string>>>, error: Ptr<string>) -> bool {
        rt::scoped!(vector<string, allocator<string>>, known = vector::<string, allocator<string>>::new());
        {
            rt::object!(VectorReducer, range = Minimizer::create_default_reducers());
            for reducer in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                known.push_back_copy_3(reducer.name());
            }
        }
        for name in rt::each(names.begin().__i, names.end().__i) {
            if eq_wrap_iter(find_ptr_wrap_iter(known.begin_mut(), known.end_mut(), name), known.end_mut()) {
                {
                    rt::object!(string, t = add_str_copy(c"config: unknown reducer \"".p(), name));
                    rt::object!(string, t_3 = add_string(t, c"\" in stages.minimize.reducers (known: ".p()));
                    rt::object!(string, t_4 = join_names(known.p()));
                    rt::object!(string, t_2 = add_string_string(t_3, t_4));
                    rt::object!(string, t_5 = add_string(t_2, c")".p()));
                    error.assign_move(t_5);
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
            mutators: unique_ptr::new(),
            generators: unique_ptr::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generators.destroy::<(), (), (), ()>();
        self.mutators.destroy::<(), (), (), ()>();
        self.partners.destroy::<*const Program, (), (), *const Program>();
        self.seeds.destroy::<*const Program, (), (), *const Program>();
    }
}

impl rt::Destroy for BuiltSelectors {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltSelectors) { BuiltSelectors::destroy(&*this) }
}

pub unsafe fn build_selectors(selection: Ptr<SelectionSettings>, out: Ptr<BuiltSelectors>, error: Ptr<string>) -> bool {
    out.seeds.assign_move::<*const Program, (), ()>(Ptr::to(
        &mut rt::scoped(SelectorRegistry::<Program>::instance().create(selection.seeds.p(), error)).0,
    ));
    if eq_unique_ptr(out.seeds, Ptr::null()) {
        {
            rt::object!(string, t = add_str_copy(c"selection.seeds: ".p(), error));
            error.assign_move(t);
        }
        return false;
    }
    rt::scoped!(SelectionConfig, partners = SelectionConfig::new_copy(selection.partners.p()));
    if partners.strategy.empty() {
        partners.strategy.assign_str_2(c"uniform-partner".p());
    }
    out.partners.assign_move::<*const Program, (), ()>(Ptr::to(
        &mut rt::scoped(SelectorRegistry::<Program>::instance().create(partners.p(), error)).0,
    ));
    if eq_unique_ptr(out.partners, Ptr::null()) {
        {
            rt::object!(string, t = add_str_copy(c"selection.partners: ".p(), error));
            error.assign_move(t);
        }
        return false;
    }
    out.mutators.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(MutatorSet::create_default()).0));
    out.generators.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(GeneratorSet::create_default()).0));
    rt::scoped!(
        UniquePtrMutatorSelector,
        mutator_selector = SelectorRegistry::<Mutator>::instance().create(selection.mutators.p(), error)
    );
    if eq_unique_ptr(mutator_selector, Ptr::null())
        || !out.mutators.set_selector(UniquePtrMutatorSelector::new_move(mutator_selector.p()), error)
    {
        {
            rt::object!(string, t = add_str_copy(c"selection.mutators: ".p(), error));
            error.assign_move(t);
        }
        return false;
    }
    rt::scoped!(
        UniquePtrGeneratorSelector,
        generator_selector = SelectorRegistry::<Generator>::instance().create(selection.generators.p(), error)
    );
    if eq_unique_ptr(generator_selector, Ptr::null())
        || !out.generators.set_selector(UniquePtrGeneratorSelector::new_move(generator_selector.p()), error)
    {
        {
            rt::object!(string, t = add_str_copy(c"selection.generators: ".p(), error));
            error.assign_move(t);
        }
        return false;
    }
    true
}

impl FuzzConfig {
    pub unsafe fn to_json(&self, ret: Ptr<string>, detail: FuzzConfigDetail) {
        let full = matches!(detail, FuzzConfigDetail::Full);
        rt::scoped!(JsonObject, o = JsonObject::new());
        o.add(string_view::of(c"d8"), self.target.executable.to_basic_string_view());
        o.add_array_string(string_view::of(c"d8_args"), self.target.args.p());
        o.add_f64(string_view::of(c"timeout_ms"), self.target.timeout_us as f64 / 1000.0);
        o.add_i32(string_view::of(c"max_execs_before_respawn"), self.target.max_execs_before_respawn);
        o.add(string_view::of(c"prelude"), self.prelude_source.to_basic_string_view());
        o.add_i32(string_view::of(c"jobs"), self.jobs);
        o.add_usize(string_view::of(c"seed"), self.seed);
        o.add(string_view::of(c"out_dir"), self.out_dir.to_basic_string_view());
        o.add_array_string(string_view::of(c"imports"), self.imports.p());
        o.add(string_view::of(c"import_root"), self.import_root.to_basic_string_view());
        o.add_f64(string_view::of(c"duration_sec"), self.duration_sec);
        o.add_usize(string_view::of(c"max_execs"), self.max_execs);
        o.add_f64(string_view::of(c"stats_interval_sec"), self.stats_interval_sec);
        o.add_bool(string_view::of(c"introspect"), self.introspect);
        o.add_f64(string_view::of(c"introspect_timeout_ms"), self.introspect_timeout_ms);
        o.add(string_view::of(c"v8_flags"), self.v8_flags.to_basic_string_view());
        o.add_bool(string_view::of(c"syntax_check"), self.syntax_check);
        o.add_bool(string_view::of(c"component_stats"), self.component_stats);
        o.add_bool(string_view::of(c"minimize_crashes"), self.minimize_crashes);
        o.add_bool(string_view::of(c"harvest_crashes"), self.harvest_crashes);
        o.add_bool(string_view::of(c"randomize_d8_flags"), self.randomize_d8_flags);
        o.add(string_view::of(c"d8_flag_profile"), self.d8_flag_profile.to_basic_string_view());
        o.add_bool(string_view::of(c"minimize_code_edges"), self.minimize_code_edges);
        o.add_bool(string_view::of(c"minimize_imports"), self.minimize_imports);
        o.add_bool(string_view::of(c"import_all"), self.import_all);
        o.add_i32(string_view::of(c"initial_programs"), self.initial_programs);
        o.add_i32(string_view::of(c"crash_reruns"), self.crash_reruns);
        o.add_i32(string_view::of(c"crash_reruns_stop_after"), self.crash_reruns_stop_after);
        o.add_i32(string_view::of(c"max_crashes_per_signature"), self.max_crashes_per_signature);
        o.add_i32(string_view::of(c"minimize_crashes_per_signature"), self.minimize_crashes_per_signature);
        o.add_i32(string_view::of(c"crash_history"), self.crash_history);
        o.add_f64(string_view::of(c"crash_history_budget_sec"), self.crash_history_budget_sec);
        o.add_i32(string_view::of(c"crash_bundle_runs"), self.crash_bundle_runs);
        {
            let a = string_view::of(c"crash_minimizer");
            rt::object!(string, t = minimizer_options_json(self.crash_minimizer.p()));
            o.add_raw(a, t.to_basic_string_view());
        }
        {
            // The Init strategy as the fields describe it, so that loading the
            // output back gives the same configuration.
            rt::scoped!(JsonObject, init = JsonObject::new());
            rt::scoped!(JsonObject, params = JsonObject::new());
            if self.imports.empty() {
                init.add_str(string_view::of(c"strategy"), c"generate".p());
                params.add_i32(string_view::of(c"programs"), self.initial_programs);
            } else {
                init.add_str(string_view::of(c"strategy"), c"import".p());
                params.add_array_string(string_view::of(c"paths"), self.imports.p());
                params.add(string_view::of(c"root"), self.import_root.to_basic_string_view());
                params
                    .add_str(string_view::of(c"keep"), if self.import_all { c"all".p() } else { c"new-coverage".p() });
                params.add_bool(string_view::of(c"minimize"), self.minimize_imports);
            }
            {
                let a = string_view::of(c"params");
                rt::object!(string, t = params.to_string());
                init.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"init");
                rt::object!(string, t = init.to_string());
                o.add_raw(a, t.to_basic_string_view());
            }
            rt::scoped!(JsonObject, accept = JsonObject::new());
            accept.add(string_view::of(c"strategy"), self.accept_strategy.to_basic_string_view());
            {
                let a = string_view::of(c"accept");
                rt::object!(string, t = accept.to_string());
                o.add_raw(a, t.to_basic_string_view());
            }
            rt::scoped!(JsonObject, amplify = JsonObject::new());
            amplify.add(string_view::of(c"strategy"), self.amplify_strategy.to_basic_string_view());
            amplify.add_raw(string_view::of(c"params"), self.amplify_params.to_basic_string_view());
            {
                let a = string_view::of(c"amplify");
                rt::object!(string, t = amplify.to_string());
                o.add_raw(a, t.to_basic_string_view());
            }
            rt::scoped!(JsonObject, coverage = JsonObject::new());
            (*coverage.add(string_view::of(c"targets"), self.targets_file.to_basic_string_view()))
                .add_bool(string_view::of(c"watch_optimized"), self.watch_optimized);
            (*(*(*coverage.add_bool(string_view::of(c"focus"), self.focus))
                .add_bool(string_view::of(c"focus_optimized"), self.feature_weights.optimized_in_focus))
            .add_bool(string_view::of(c"drop_unfocused"), self.feature_weights.drop_unfocused))
            .add_f64(string_view::of(c"target_boost"), self.feature_weights.target_boost);
            rt::scoped!(JsonObject, weights = JsonObject::new());
            (*weights.add_f64(string_view::of(c"builtins"), self.feature_weights.builtins))
                .add_f64(string_view::of(c"optimized"), self.feature_weights.optimized);
            (*weights.add_f64(string_view::of(c"bucket"), self.feature_weights.bucket))
                .add_f64(string_view::of(c"unfocused"), self.feature_weights.unfocused);
            {
                let a = string_view::of(c"weights");
                rt::object!(string, t = weights.to_string());
                coverage.add_raw(a, t.to_basic_string_view());
            }
            let a = string_view::of(c"coverage");
            rt::object!(string, t = coverage.to_string());
            o.add_raw(a, t.to_basic_string_view());
        }
        rt::scoped!(JsonObject, sel = JsonObject::new());
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        rt::scoped!(string, ignored = string::new());
        if full && build_selectors(self.selection.p(), built.p(), ignored.p()) {
            // Every parameter of the chosen strategies, as the strategies see
            // them (all weights, including the ones left at their default).
            let point = |ret: Ptr<string>, strategy: string_view, params: Ptr<JsonObject>| {
                rt::scoped!(JsonObject, p = JsonObject::new());
                p.add(string_view::of(c"strategy"), strategy);
                {
                    let a = string_view::of(c"params");
                    rt::object!(string, t = params.to_string());
                    p.add_raw(a, t.to_basic_string_view());
                }
                p.to_string(ret);
            };
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                sel.add_raw(
                    string_view::of(c"seeds"),
                    ({
                        point(t_2.p(), built.seeds.arrow().name_program(), {
                            built.seeds.arrow().params::<*const Program>(t.p());
                            t.live()
                        });
                        t_2.live()
                    })
                    .to_basic_string_view(),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                sel.add_raw(
                    string_view::of(c"partners"),
                    ({
                        point(t_2.p(), built.partners.arrow().name_program(), {
                            built.partners.arrow().params::<*const Program>(t.p());
                            t.live()
                        });
                        t_2.live()
                    })
                    .to_basic_string_view(),
                );
            }
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, string);
                sel.add_raw(
                    string_view::of(c"mutators"),
                    ({
                        point(t_2.p(), built.mutators.selector().name(), {
                            built.mutators.selector().params::<*mut Mutator>(t.p());
                            t.live()
                        });
                        t_2.live()
                    })
                    .to_basic_string_view(),
                );
            }
            rt::temp!(t, JsonObject);
            rt::temp!(t_2, string);
            sel.add_raw(
                string_view::of(c"generators"),
                ({
                    point(t_2.p(), built.generators.selector().name(), {
                        built.generators.selector().params::<*mut Generator>(t.p());
                        t.live()
                    });
                    t_2.live()
                })
                .to_basic_string_view(),
            );
        } else {
            {
                let a = string_view::of(c"seeds");
                rt::object!(
                    string,
                    t = selection_config_json(
                        self.selection.seeds.p(),
                        SelectorRegistry::<Program>::instance().default_name().to_basic_string_view()
                    )
                );
                sel.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"partners");
                rt::object!(
                    string,
                    t = selection_config_json(self.selection.partners.p(), string_view::of(c"uniform-partner"))
                );
                sel.add_raw(a, t.to_basic_string_view());
            }
            {
                let a = string_view::of(c"mutators");
                rt::object!(
                    string,
                    t = selection_config_json(
                        self.selection.mutators.p(),
                        SelectorRegistry::<Mutator>::instance().default_name().to_basic_string_view()
                    )
                );
                sel.add_raw(a, t.to_basic_string_view());
            }
            let a = string_view::of(c"generators");
            rt::object!(
                string,
                t = selection_config_json(
                    self.selection.generators.p(),
                    SelectorRegistry::<Generator>::instance().default_name().to_basic_string_view()
                )
            );
            sel.add_raw(a, t.to_basic_string_view());
        }
        {
            let a = string_view::of(c"selection");
            rt::object!(string, t = sel.to_string());
            o.add_raw(a, t.to_basic_string_view());
        }
        {
            let a = string_view::of(c"stages");
            rt::object!(string, t = stages_json(self.p()));
            o.add_raw(a, t.to_basic_string_view());
        }
        // Compact: only the tunables that were changed (--help-tunables lists
        // them all). Full: every one of them with its current value.
        {
            rt::temp!(t, string);
            o.add_raw(
                string_view::of(c"tunables"),
                ({
                    if full {
                        TunableRegistry::instance().all_json(t.p());
                    } else {
                        TunableRegistry::instance().non_defaults_json(t.p());
                    }
                    t.live()
                })
                .to_basic_string_view(),
            );
        }
        o.to_string(ret);
    }

    /// The JSON part of load() alone (no flags, no prelude, no validation),
    /// for the selftest.
    pub unsafe fn load_json_for_test(json: Ptr<JsonValue>, config: Ptr<Self>, error: Ptr<string>) -> bool {
        apply_json(json, config, error, Ptr::null())
    }

    /// Builds the configured selectors once to report an unknown strategy,
    /// parameter or weight name (called by Load).
    pub unsafe fn validate_selection(selection: Ptr<SelectionSettings>, error: Ptr<string>) -> bool {
        // Build every selector once, exactly as the fuzzer will, so that an
        // unknown strategy, parameter or weight name is reported before any
        // target is started.
        rt::scoped!(BuiltSelectors, built = BuiltSelectors::new());
        build_selectors(selection, built.p(), error)
    }

    /// Documentation of the config file, for `redline help fuzz`.
    pub unsafe fn json_help(ret: Ptr<string>) {
        *ret.m() = string::with_value(c"config file (--config=FILE or --config='{...}', JSON; flags override it, and it\noverrides --preset=NAME|FILE, a configuration per area in experimental/redline/presets;\n`redline fuzz --dump-config` prints the complete effective configuration with\nevery default, ready to be edited and passed back):\n  {\n    \"d8\": \"out/fuzzbuild/d8\", \"d8_args\": [\"--expose-gc\", ...],\n    \"d8_extra_args\": [\"--maglev\"],  // appended to d8_args (like --d8-extra-args)\n    \"randomize_d8_flags\": false,     // random extra d8 flags for each new d8 (flags.* tunables)\n    \"d8_flag_profile\": \"maglev\",    // the random flags: \"maglev\" or \"turbolev\"\n    \"timeout_ms\": 1000, \"jobs\": 8, \"seed\": 1, \"out_dir\": \"redline-out\",\n    \"imports\": [\"test/mjsunit\"], \"import_root\": \".\", \"prelude\": \"default\",\n    \"duration_sec\": 0, \"max_execs\": 0, \"stats_interval_sec\": 30,\n    \"introspect\": true, \"introspect_timeout_ms\": 20000,\n    \"syntax_check\": false,           // parse mutants in-process before executing them\n    \"stages\": {                       // the worker loop, stage by stage\n      \"pick\":     {\"stats\": true},\n      \"prefix\":   {\"enabled\": true, \"min_values\": 10, \"extra_values\": 5,\n                   \"from_scratch\": true},  // also prefix the empty program\n      \"mutate\":   {\"consecutive\": 5, \"rounds\": 0, \"log\": \"off\",\n                   \"scratch_codegen\": 3,  // CodeGen-only links from scratch\n                   \"capture\": {\"on\": [\"timeout\"], \"mutators\": [\"Splice\"], \"max\": 50}},\n      \"check\":    {\"min_reruns\": 5, \"min_stable_reruns\": 1, \"max_reruns\": 50,\n                   \"flaky_threshold\": 50, \"capture\": {\"on\": [\"flaky\"], \"max\": 20}},\n      \"minimize\": {\"enabled\": true, \"max_tests\": 300, \"max_time_ms\": 30000,\n                   \"max_rounds\": 3, \"target_time_ms\": 6000, \"min_tests\": 40,\n                   \"probe_timeout_factor\": 5, \"probe_timeout_extra_ms\": 20,\n                   \"probe_timeout_min_ms\": 50, \"verify_attempts\": 3,\n                   \"reducers\": [\"statements\", \"unwrap\", \"lists\", \"expressions\"]},\n      \"publish\":  {\"save_corpus\": true}\n    },\n    \"minimize_crashes\": true, \"minimize_imports\": false,\n    \"crash_reruns\": 3, \"crash_reruns_stop_after\": 2, \"max_crashes_per_signature\": 5,\n    \"minimize_crashes_per_signature\": 2, \"crash_history\": 100,\n    \"crash_history_budget_sec\": 90, \"crash_bundle_runs\": 3,\n    \"crash_minimizer\": {\"max_tests\": 1000, \"max_time_ms\": 120000, \"max_rounds\": 4,\n                        \"target_time_ms\": 30000, \"min_tests\": 200},\n    \"import_all\": false, \"initial_programs\": 32, \"save_corpus\": true,\n    \"init\": {\"strategy\": \"import\",      // or \"generate\" with {\"programs\": N}\n             \"params\": {\"paths\": [\"test/mjsunit\"], \"root\": \".\",\n                        \"keep\": \"new-coverage\", \"minimize\": false}},  // keep: or \"all\"\n    \"accept\": {\"strategy\": \"new-edges\"},\n    \"selection\": {\n      \"seeds\":      {\"strategy\": \"uniform\"},\n      \"partners\":   {\"strategy\": \"uniform-partner\", \"params\": {\"tries\": 4}},\n      \"mutators\":   {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"Splice\": 4, \"Reorder\": 0}}},\n      \"generators\": {\"strategy\": \"weighted\", \"params\": {\"weights\": {\"JitOptimize\": 10}}}\n    }\n  }\n\n  Every stage takes \"log\": \"events\"|\"off\" (one JSONL event per occurrence),\n  \"capture\": {\"on\": [trigger, ...], \"mutators\": [...], \"max\": N} (save the\n  programs of the stage to OUT/captures/<stage>/ when a trigger fires; triggers:\n  mutate: timeout crash failed invalid noop interesting; check: flaky timeout;\n  minimize: rejected timeout; prefix: noop) and \"stats\": true|false (row in the\n  stages table). Flags: --capture=STAGE:TRIGGER[,..][:MUTATOR[,..]][:MAX] (';' between\n  rules), --stage-log=STAGE[,..]. The flat keys consecutive_mutations, mutation_rounds,\n  min_reruns, min_stable_reruns, max_reruns, flaky_threshold, value_prefix, minimize,\n  minimizer, save_corpus are still accepted as shorthands for the stage parameters.\n\n  \"tunables\": {\"name\": value} sets the numbers inside generators, mutators and\n  reducers (also --tunable=name=value,...); redline fuzz --help-tunables lists\n  them with defaults, ranges and documentation. Unknown names and values outside\n  the range are errors.\n\n  \"init\" sets imports, import_root, import_all and minimize_imports (generate\n  clears the imports); the flags --import, --import-all, --initial-programs set the\n  same values. \"accept\" names the corpus admission criterion (new-edges only).\n  stages.minimize.reducers lists the reducers in order (also truncate, dataflow);\n  without it the four above run. Unknown names are errors.\n\n  Shorthands: \"scheduler\": NAME (= selection.seeds.strategy), \"mutators\" and\n  \"generators\": {\"Name\": weight} (= params.weights of the weighted strategy;\n  weight 0 disables). Unknown strategies, parameters and names are errors.\n\n  Selection strategies and their parameters (name = default  description):\n".p(), rt::zeroed!(allocator<i8>));
        let _help = rt::guard(ret);
        {
            rt::object!(string, t = SelectorRegistry::<Program>::instance().help(string_view::of(c"seeds / partners")));
            ret.add_assign(t);
        }
        {
            rt::object!(string, t = SelectorRegistry::<Mutator>::instance().help(string_view::of(c"mutators")));
            ret.add_assign(t);
        }
        {
            rt::object!(string, t = SelectorRegistry::<Generator>::instance().help(string_view::of(c"generators")));
            ret.add_assign(t);
        }
        // The amplify step of crash triage (DESIGN.md 5.8), from its registry.
        ret.add_assign_2(c"\n  \"amplify\": {\"strategy\": NAME, \"params\": {...}} searches d8 flags that reproduce a crash\n  that does not reproduce alone (default strategy: flags):\n".p());
        {
            rt::object!(vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>, range = amplify_strategies());
            for info in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"    %.*s: %.*s\n".p(),
                            rt::va!(info.name.size() as i32, info.name.data(), info.doc.size() as i32, info.doc.data())
                        )
                    );
                    ret.add_assign(t);
                }
                for p in rt::each(info.params.begin().__i, info.params.end().__i) {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"      %.*s = %.*s  %.*s\n".p(),
                            rt::va!(
                                p.name.size() as i32,
                                p.name.data(),
                                p.default_value.size() as i32,
                                p.default_value.data(),
                                p.doc.size() as i32,
                                p.doc.data()
                            )
                        )
                    );
                    ret.add_assign(t);
                }
            }
        }
        core::mem::forget(_help);
    }
}
