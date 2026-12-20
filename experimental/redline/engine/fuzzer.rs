// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/fuzzer.cc, experimental/redline/engine/fuzzer.h

use crate::experimental::redline::base::file_util::{
    BaseName, ListFiles, MakeDirectories, ReadFileToString, WriteStringToFile,
};
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{GetLogLevel, Log, StringPrintf, log_level};
use crate::experimental::redline::base::time_util::{MonotonicNowUs, Stopwatch, WallClockNowMs};
use crate::experimental::redline::base::v8_runtime::{InitializeV8, SyntaxChecker};
use crate::experimental::redline::copies::lib::__algorithm::count_if::count_if___wrap_iter_const_u32_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::min_element::min_element_b461;
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if___wrap_iter_u32_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::set_intersection::set_intersection_8470;
use crate::experimental::redline::copies::lib::__bit::popcount::popcount_u8;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_Corpus_5a6b, make_unique_Minimizer_0, make_unique_SyntaxChecker_0, make_unique_Worker_0,
};
use crate::experimental::redline::core_::builder::Builder;
use crate::experimental::redline::core_::component::{Component, ComponentStats, FormatStatsTable};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::{Lineage, Program};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    SelectionConfig, SelectionOutcome, Selector, SelectorRegistry, Selector_vtable, selection_outcome_kind,
};
use crate::experimental::redline::corpus::corpus::Corpus;
use crate::experimental::redline::corpus::feature_weights::{FeatureWeights, ReadTargetsFile};
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::engine::amplifier::{
    AmplifyRequest, AmplifyResult, AmplifyStrategy, AmplifyStrategy_vtable, CreateAmplifyStrategy,
};
use crate::experimental::redline::engine::config::{FuzzConfig, fuzz_config_detail};
use crate::experimental::redline::engine::crash::{CrashSignature, MakeReprlBundle};
use crate::experimental::redline::engine::d8_flags::{
    CombineD8Flags, EffectiveTargetGuidedChance, ParseD8FlagProfile, RandomD8Flags, TargetMutateChance,
    TargetProbeExecs, TargetTournament, d8_flag_profile,
};
use crate::experimental::redline::engine::importer::{ImportInfo, ImportOptions, ImportSource};
use crate::experimental::redline::engine::shared_coverage::SharedCoverage;
use crate::experimental::redline::engine::stages::{
    CaptureRule, CaptureTrigger, CaptureTriggerName, Stage, StageName, StageOptions, StageStats, StageTable,
    capture_trigger, kNumStages, stage,
};
use crate::experimental::redline::exec::coverage::{CoverageMap, coverage_map_feature_kind};
use crate::experimental::redline::exec::execution::{Execution, OutcomeName, outcome};
use crate::experimental::redline::exec::process_run::{ProcessResult, RunProcess};
use crate::experimental::redline::exec::reprl::ReprlChild;
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::exec::target_options::TargetOptions;
use crate::experimental::redline::fast::ast::{CountNodes, Node};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::generator::{Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{BeginGeneratorUsage, GeneratorsUsed};
use crate::experimental::redline::minimizer::minimizer::{MinimizationResult, Minimizer, MinimizerOptions};
use crate::experimental::redline::mutators::explore::{RuntimeAssistedMutator, RuntimeAssistedMutator_vtable};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet, Mutator_vtable};
use crate::experimental::redline::mutators::mutators::ApplyMutation;
use crate::imports::{__Cr_dtor_c8e9a, fputs, join, remove, stderr};
use crate::lib::__algorithm::replace::replace;
use crate::lib::__algorithm::set_difference::set_difference_99f2;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, atomic_i32, atomic_usize,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__bit::bit_width::bit_width_u8;
use crate::lib::__chrono::duration::milliseconds;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_d0930,
};
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter, __wrap_iter_const_pair_u32_u32_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, __Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_AmplifyStrategy, unique_ptr_Corpus, unique_ptr_Environment,
    unique_ptr_FeatureWeights, unique_ptr_GeneratorSet, unique_ptr_Minimizer, unique_ptr_MutatorSet,
    unique_ptr_ScriptRunner, unique_ptr_Selector_Generator, unique_ptr_Selector_Mutator, unique_ptr_SyntaxChecker,
    unique_ptr_Tree,
};
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::this_thread::sleep_for;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__tree_iterator_7a8e, __tree_node_87f1};
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair};
use crate::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::lib::__vector::vector::{
    vector_BigO, vector_DiscoveredApi, vector_ExploreProbe, vector_Generator_ptr, vector_JsType, vector_Reducer_ptr,
    vector_Region, vector_TargetFlagEntry, vector_const_Component_ptr, vector_pair_string_string, vector_pair_u32_f64,
    vector_pair_u32_u32, vector_string, vector_unique_ptr_Worker,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_usize_SignatureInfo};
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, swap_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_usize;

pub static kLog: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fuzz"));

pub const kMaxSavedOutput: usize = 64 * 1024;

/// Keeps the random d8 flags of a target while it lives: a new target
/// process gets the flags of the last one. The reruns, the minimization and
/// the crash triage of a program run with the flags that ran it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagPin {
    pub child_: *mut ReprlChild,
    pub was_: bool,
}

impl rt::Destroy for FlagPin {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlagPin) { FlagPin::dtor(this) }
}

impl FlagPin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, child: *mut ReprlChild) {
        (*this).child_ = child;
        (*this).was_ = ReprlChild::pinned(child);
        ReprlChild::Pin((*this).child_, true);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReprlChild::Pin((*this).child_, (*this).was_); }
}

/// Runs a function when the scope ends (all exits of a loop iteration).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeExit {
    pub fn_: __Cr_function_fn_d0930,
}

impl rt::Destroy for ScopeExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeExit) { ScopeExit::dtor(this) }
}

impl ScopeExit {
    #[inline]
    pub unsafe fn new(fn_: *mut __Cr_function_fn_d0930) -> Self {
        Self { fn_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(fn_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::call(&raw const (*this).fn_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).fn_);
    }
}

/// {"strategy": NAME, "params": {...}} of a selector as built, for the
/// `start` event.
pub unsafe fn EffectiveSelector<T: Copy, U: Copy>(ret: *mut basic_string<i8>, selector: *const Selector<T>) {
    rt::local!(o, JsonObject);
    JsonObject::ctor(o);
    let _o = rt::guard(o);
    JsonObject::Add_string_view(
        o,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"strategy".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        ((**(selector as *const *const Selector_vtable<T, U>)).name)(selector),
    );
    {
        rt::temp!(t_2, JsonObject);
        rt::temp!(t_1, basic_string<i8>);
        JsonObject::AddRaw(
            o,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"params".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view({
                JsonObject::ToString(t_1.p(), {
                    ((**(selector as *const *const Selector_vtable<T, U>)).Params)(t_2.p(), selector);
                    t_2.live()
                });
                t_1.live()
            }),
        );
    }
    JsonObject::ToString(ret, o);
}

pub unsafe fn FormatDuration(ret: *mut basic_string<i8>, seconds: usize) {
    StringPrintf(
        ret,
        c"%02llu:%02llu:%02llu".as_ptr(),
        rt::va!((seconds / 3600) as u64, (seconds / 60 % 60) as u64, (seconds % 60) as u64),
    );
}

pub unsafe fn Percent(part: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { 100.0 * part as f64 / total as f64 }
}

pub unsafe fn Truncate(ret: *mut basic_string<i8>, text: *const basic_string<i8>, limit: usize) {
    if <basic_string<i8>>::__Cr_size_const_a6eef(text) <= limit {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, text);
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), text, 0, limit);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"\n... (truncated)\n".as_ptr());
    }
}

// ---------------------------------------------------------------------------
// Worker: one thread, one target process.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker {
    pub fuzzer_: *mut Fuzzer,
    pub id_: i32,
    pub rng_: Random,
    /// random d8 flags (randomize_d8_flags)
    pub flags_rng_: Random,
    pub runner_: unique_ptr_ScriptRunner,
    pub checker_: unique_ptr_SyntaxChecker,
    pub thread_: thread,
    pub consecutive_failures_: i32,
    /// target executions of this worker
    pub executions_: usize,
    pub history_: __Cr_deque_04573<basic_string<i8>>,
    pub history_bytes_: usize,
    pub child_target_buckets_: vector_JsType,
    pub child_target_hits_: u32,
    pub child_execs_: u32,
}

impl Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).child_target_buckets_);
        __Cr_deque_04573::<basic_string<i8>>::__Cr_dtor_ac387(&raw mut (*this).history_);
        __Cr_dtor_c8e9a(&raw mut (*this).thread_);
        unique_ptr_SyntaxChecker::__Cr_dtor_805b8(&raw mut (*this).checker_);
        unique_ptr_ScriptRunner::__Cr_dtor_372ab(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, fuzzer: *mut Fuzzer, id: i32) {
        (*this).fuzzer_ = fuzzer;
        (*this).id_ = id;
        (*this).rng_ = Random::new(
            (*Fuzzer::config(fuzzer)).seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1),
        );
        (*this).flags_rng_ = Random::new(
            (*Fuzzer::config(fuzzer)).seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(id as usize).wrapping_add(1)
                ^ Self::kFlagsSeedSalt,
        );
        (*this).runner_ = unique_ptr_ScriptRunner::new_157();
        (*this).checker_ = unique_ptr_SyntaxChecker::new_157();
        (*this).thread_ = thread::new();
        (*this).consecutive_failures_ = 0;
        (*this).executions_ = 0;
        (*this).history_ = __Cr_deque_04573::<basic_string<i8>>::new();
        (*this).history_bytes_ = 0;
        (*this).child_target_buckets_ = vector_JsType::new();
        (*this).child_target_hits_ = 0;
        (*this).child_execs_ = 0;
    }

    /// Starts the target synchronously so that configuration problems are
    /// reported before any thread runs.
    #[inline]
    pub unsafe fn Start(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        rt::local!(target, TargetOptions);
        TargetOptions::redline_ctor_TargetOptions_ref_5ac21(
            target,
            &raw const (*Fuzzer::config((*this).fuzzer_)).target,
        );
        let _target = rt::guard(target);
        if (*Self::config(this)).randomize_d8_flags {
            // Each new target process gets new random flags (DESIGN.md 5.4).
            <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_226a6(
                &raw mut (*target).random_args,
                &mut Worker_Start_Lambda { this_: this },
            );
        }
        unique_ptr_ScriptRunner::op_assign_unique_ptr_ScriptRunner_ref(
            &raw mut (*this).runner_,
            &mut rt::scoped(ScriptRunner::Create(target, (*this).id_, error)).0,
        );
        if op_eq::<ScriptRunner, __Cr_default_delete_b7b17<ScriptRunner>>(
            (*this).runner_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        if !ScriptRunner::Initialize((*this).runner_.op_arrow(), error) {
            return false;
        }
        let coverage = ScriptRunner::coverage((*this).runner_.op_arrow()) as *const CoverageMap;
        SharedCoverage::Initialize(
            &raw mut (*(*this).fuzzer_).coverage_,
            CoverageMap::num_edges(coverage),
            CoverageMap::bitmap_size(coverage),
            error,
            CoverageMap::counted_edges(coverage),
            CoverageMap::real_edges(coverage),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_Start_Lambda {
    pub this_: *mut Worker,
}

impl Worker_Start_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_string, this: *const Self) {
        if !vector_pair_u32_f64::empty(&raw const (*(*(*this).this_).fuzzer_).targets_)
            && (*(*this).this_).child_execs_ > 0
        {
            Fuzzer::RecordTargetChild((*(*this).this_).fuzzer_, (*(*this).this_).child_target_hits_ > 0);
        }
        vector_JsType::assign_usize_T(
            &raw mut (*(*this).this_).child_target_buckets_,
            vector_pair_u32_f64::size(&raw const (*(*(*this).this_).fuzzer_).targets_),
            &0,
        );
        (*(*this).this_).child_target_hits_ = 0;
        (*(*this).this_).child_execs_ = 0;
        Fuzzer::DrawD8Flags(ret, (*(*this).this_).fuzzer_, &raw mut (*(*this).this_).flags_rng_);
    }
}

impl Worker {
    #[inline]
    pub unsafe fn coverage(this: *const Self) -> *const CoverageMap {
        ScriptRunner::coverage((*this).runner_.op_arrow())
    }

    #[inline]
    pub unsafe fn Launch(this: *mut Self) {
        {
            let mut t_2 = rt::room!(Worker_Launch_Lambda);
            rt::temp!(t_1, thread);
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_76c93(t_1.p(), {
                t_2 = Worker_Launch_Lambda { this_: this };
                &raw mut t_2
            });
            thread::op_assign(&raw mut (*this).thread_, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_Launch_Lambda {
    pub this_: *mut Worker,
}

impl Worker_Launch_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Worker::Run((*this).this_); }
}

impl Worker {
    /// Runs the environment introspection script in this worker's target and
    /// returns what it printed on fuzzout. Called before Launch().
    #[inline]
    pub unsafe fn Introspect(this: *mut Self, json: *mut basic_string<i8>, error: *mut basic_string<i8>) -> bool {
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        let timeout_us: usize = rt::f64_to_usize((*Self::config(this)).introspect_timeout_ms * 1000.0);
        if !ScriptRunner::RunWithoutEvaluation(
            (*this).runner_.op_arrow(),
            Environment::IntrospectionScript(),
            timeout_us,
            execution,
            error,
        ) {
            return false;
        }
        if !Execution::succeeded(execution) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"introspection script %s: %s".as_ptr(),
                    rt::va!(
                        OutcomeName((*execution).outcome),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            Self::FirstLines(t_2.p(), &raw const (*execution).stderr_output);
                            t_2.live()
                        })
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(json, &raw const (*execution).fuzzout);
        true
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self) {
        if thread::joinable(&raw const (*this).thread_) {
            join(&raw mut (*this).thread_);
        }
    }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const FuzzConfig { Fuzzer::config((*this).fuzzer_) }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut FuzzerStats { &raw mut (*(*this).fuzzer_).stats_ }

    #[inline]
    pub unsafe fn stopping(this: *const Self) -> bool { Fuzzer::stop_requested((*this).fuzzer_) }

    /// The syntax checker for minimizer probes: only with syntax_check on
    /// (nullptr makes the minimizer skip the in-process parse).
    #[inline]
    pub unsafe fn probe_checker(this: *const Self) -> *mut SyntaxChecker {
        if (*Self::config(this)).syntax_check { (*this).checker_.get() } else { std::ptr::null_mut::<SyntaxChecker>() }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        unique_ptr_SyntaxChecker::op_assign_unique_ptr_SyntaxChecker_ref(
            &raw mut (*this).checker_,
            &mut rt::scoped(make_unique_SyntaxChecker_0()).0,
        );
        Self::ImportPhase(this);
        while !Self::stopping(this) {
            Self::FuzzOne(this);
        }
        if (*Self::config(this)).randomize_d8_flags
            && !vector_pair_u32_f64::empty(&raw const (*(*this).fuzzer_).targets_)
            && (*this).child_execs_ > 0
        {
            Fuzzer::RecordTargetChild((*this).fuzzer_, (*this).child_target_hits_ > 0);
            (*this).child_execs_ = 0;
        }
        // Let the target go now; the main thread only joins.
        unique_ptr_ScriptRunner::reset_ScriptRunner_ptr(&raw mut (*this).runner_, std::ptr::null_mut::<ScriptRunner>());
    }

    // --- execution --------------------------------------------------------

    /// The script that the target runs for `source`: the prelude, then the
    /// program.
    #[inline]
    pub unsafe fn ScriptFor(ret: *mut basic_string<i8>, this: *const Self, source: *const basic_string<i8>) {
        let prelude = &raw const (*Self::config(this)).prelude;
        if <basic_string<i8>>::__Cr_empty_const_672c8(prelude) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, source);
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _script = rt::guard(ret);
        <basic_string<i8>>::__Cr_reserve_usize_7eeac(
            ret,
            <basic_string<i8>>::__Cr_size_const_a6eef(prelude)
                .wrapping_add(1)
                .wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(source)),
        );
        <basic_string<i8>>::append_string_ref(
            <basic_string<i8>>::append(<basic_string<i8>>::append_string_ref(ret, prelude), c"\n".as_ptr()),
            source,
        );
        core::mem::forget(_script);
    }

    /// Runs `source` behind the prelude without touching per-runner coverage
    /// bookkeeping. Returns false on an infrastructure failure.
    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        source: *const basic_string<i8>,
        execution: *mut Execution,
        mut timeout_us: usize,
    ) -> bool {
        if timeout_us == 0 {
            timeout_us = (*Self::config(this)).target.timeout_us;
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        let ok: bool = if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*Self::config(this)).prelude) {
            ScriptRunner::RunWithoutEvaluation(
                (*this).runner_.op_arrow(),
                <basic_string<i8>>::to_string_view(source),
                timeout_us,
                execution,
                error,
            )
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                ScriptRunner::RunWithoutEvaluation(
                    (*this).runner_.op_arrow(),
                    <basic_string<i8>>::to_string_view({
                        Self::ScriptFor(t_1.p(), this, source);
                        t_1.live()
                    }),
                    timeout_us,
                    execution,
                    error,
                )
            }
        };
        if !ok {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).infrastructure_failures.base,
                0,
            );
            __Cr_deque_04573::<basic_string<i8>>::__Cr_clear_84035(&raw mut (*this).history_);
            (*this).consecutive_failures_ = (*this).consecutive_failures_.wrapping_add(1);
            if (*this).consecutive_failures_ >= 10 {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    Fuzzer::Fail((*this).fuzzer_, {
                        StringPrintf(
                            t_2.p(),
                            c"worker %d: target keeps failing: %s".as_ptr(),
                            rt::va!((*this).id_, <basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                        );
                        t_2.live()
                    });
                }
            } else {
                Log(
                    log_level::kWarning,
                    kLog.p() as *const i8,
                    c"worker %d: execution failed: %s".as_ptr(),
                    rt::va!((*this).id_, <basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
            }
            return false;
        }
        (*this).consecutive_failures_ = 0;
        (*this).executions_ = (*this).executions_.wrapping_add(1);
        (*this).child_execs_ = (*this).child_execs_.wrapping_add(1);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*Self::stats(this)).executions.base, 0);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*Self::stats(this)).exec_time_us.base,
            (*execution).exec_time_us,
        );
        Self::RememberExecution(this, source);
        if Execution::succeeded(execution) {
            Self::ObserveTargetCoverage(this);
        }
        true
    }

    /// The number of target features in `edges` (0 outside change-based fuzzing).
    #[inline]
    pub unsafe fn TargetFeatures(edges: *const vector_BigO) -> usize {
        let mut weights = FeatureWeights::Active();
        if weights.is_null() {
            return 0;
        }
        count_if___wrap_iter_const_u32_ptr_Lambda(
            vector_BigO::begin_const(edges),
            vector_BigO::end_const(edges),
            Worker_TargetFeatures_Lambda { weights: &raw mut weights },
        ) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_TargetFeatures_Lambda {
    pub weights: *mut *const FeatureWeights,
}

impl Worker_TargetFeatures_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, edge: u32) -> bool { FeatureWeights::IsTarget(*(*this).weights, edge) }
}

impl Worker {
    /// Tracks per-child target bucket coverage in change-based fuzzing and records
    /// flag combinations that reach target edges or higher hit-count buckets.
    #[inline]
    pub unsafe fn ObserveTargetCoverage(this: *mut Self) {
        if vector_pair_u32_f64::empty(&raw const (*(*this).fuzzer_).targets_)
            || !(*Self::config(this)).randomize_d8_flags
        {
            return;
        }
        if vector_JsType::size(&raw const (*this).child_target_buckets_)
            != vector_pair_u32_f64::size(&raw const (*(*this).fuzzer_).targets_)
        {
            vector_JsType::assign_usize_T(
                &raw mut (*this).child_target_buckets_,
                vector_pair_u32_f64::size(&raw const (*(*this).fuzzer_).targets_),
                &0,
            );
        }
        let mut hit_any = false;
        let mut new_bucket = false;
        let mut i: usize = 0;
        while i < vector_pair_u32_f64::size(&raw const (*(*this).fuzzer_).targets_) {
            'next: {
                let count = CoverageMap::HitCount(
                    ScriptRunner::coverage((*this).runner_.op_arrow()),
                    (*vector_pair_u32_f64::op_index(&raw mut (*(*this).fuzzer_).targets_, i)).first,
                );
                if count == 0 {
                    break 'next;
                }
                hit_any = true;
                let bit = 1u32.wrapping_shl(CoverageMap::Bucket(count.min(255) as u8)) as u8;
                if (*vector_JsType::op_index(&raw mut (*this).child_target_buckets_, i) & bit) == 0 {
                    *vector_JsType::op_index(&raw mut (*this).child_target_buckets_, i) |= bit;
                    new_bucket = true;
                }
            }
            i = i.wrapping_add(1);
        }
        if !hit_any {
            return;
        }
        (*this).child_target_hits_ = (*this).child_target_hits_.wrapping_add(1);
        if !new_bucket {
            return;
        }
        let mut score: f64 = 0.0;
        for i in 0..vector_pair_u32_f64::size(&raw const (*(*this).fuzzer_).targets_) {
            let bits = *vector_JsType::op_index(&raw mut (*this).child_target_buckets_, i);
            if bits != 0 {
                score += (*vector_pair_u32_f64::op_index(&raw mut (*(*this).fuzzer_).targets_, i)).second
                    * (4.0 + popcount_u8(bits) as f64 + bit_width_u8(bits) as f64);
            }
        }
        Fuzzer::RecordTargetFlags(
            (*this).fuzzer_,
            ReprlChild::random_args(ScriptRunner::child((*this).runner_.op_arrow())),
            score,
        );
    }

    /// Respawns an unpinned child in change-based fuzzing when it has run
    /// target_probe_execs executions without reaching a single target edge.
    #[inline]
    pub unsafe fn MaybeRespawnForTargets(this: *mut Self) {
        if vector_pair_u32_f64::empty(&raw const (*(*this).fuzzer_).targets_)
            || !(*Self::config(this)).randomize_d8_flags
        {
            return;
        }
        if ReprlChild::pinned(ScriptRunner::child((*this).runner_.op_arrow())) || (*this).child_target_hits_ > 0 {
            return;
        }
        let probe = TargetProbeExecs();
        if probe > 0 && ReprlChild::execs_since_draw(ScriptRunner::child((*this).runner_.op_arrow())) >= probe {
            ReprlChild::Kill(ScriptRunner::child((*this).runner_.op_arrow()));
        }
    }

    /// The programs the current target process executed, oldest first (bounded
    /// by crash_history entries and kHistoryBytes). A fresh process starts an
    /// empty history; the entry for the execution that killed a process stays
    /// at the end until the next execution.
    #[inline]
    pub unsafe fn RememberExecution(this: *mut Self, source: *const basic_string<i8>) {
        if (*Self::config(this)).crash_history <= 0 {
            return;
        }
        if ReprlChild::execs_since_spawn(ScriptRunner::child((*this).runner_.op_arrow())) <= 1 {
            __Cr_deque_04573::<basic_string<i8>>::__Cr_clear_84035(&raw mut (*this).history_);
            (*this).history_bytes_ = 0;
        }
        __Cr_deque_04573::<basic_string<i8>>::__Cr_push_back_string_ref_85029(&raw mut (*this).history_, source);
        (*this).history_bytes_ = (*this).history_bytes_.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(source));
        while __Cr_deque_04573::<basic_string<i8>>::size(&raw const (*this).history_)
            > (*Self::config(this)).crash_history as usize
            || ((*this).history_bytes_ > Self::kHistoryBytes
                && __Cr_deque_04573::<basic_string<i8>>::size(&raw const (*this).history_) > 1)
        {
            (*this).history_bytes_ =
                (*this).history_bytes_.wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(__Cr_deque_04573::<
                    basic_string<i8>,
                >::front::<21>(
                    &raw mut (*this).history_,
                )));
            __Cr_deque_04573::<basic_string<i8>>::__Cr_pop_front_25a8b(&raw mut (*this).history_);
        }
    }

    pub const kHistoryBytes: usize = 8 * 1024 * 1024;

    /// Timeout for minimizer probes, derived from the execution time of the
    /// program being reduced (stages.minimize.probe_timeout_*): generous
    /// enough for JIT-tier variance, short enough that a probe which runs
    /// forever is cheap.
    #[inline]
    pub unsafe fn ProbeTimeout(this: *const Self, exec_time_us: usize) -> usize {
        let c = Self::config(this);
        let mut probe: usize =
            rt::f64_to_usize((*c).probe_timeout_factor * exec_time_us as f64 + (*c).probe_timeout_extra_ms * 1000.0);
        probe = probe.max(rt::f64_to_usize((*c).probe_timeout_min_ms * 1000.0));
        probe.min((*c).target.timeout_us)
    }

    /// Bookkeeping for a mutant that is not valid JavaScript: per-mutator and
    /// global counters, the verbose event, the capture and the mutant event.
    /// Without the in-process syntax check the verdict comes from the target
    /// (Execution::IsParseError()).
    #[inline]
    pub unsafe fn CountInvalid(
        this: *mut Self,
        mutator: *mut Mutator,
        detail: *const basic_string<i8>,
        ancestor_id: u32,
        parent: *const Program,
        source: *const basic_string<i8>,
        message: *const basic_string<i8>,
    ) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(mutator as *mut Component)).invalid.base,
            0,
        );
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*Self::stats(this)).invalid.base, 0);
        if GetLogLevel() == log_level::kVerbose {
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event = rt::guard(event);
            JsonObject::Add_string_view(
                JsonObject::Add_string_view(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"invalid".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutator".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"detail".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(detail),
            );
            JsonObject::Add_i32(
                JsonObject::Add_u32(
                    JsonObject::Add_string_view(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"error".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        <basic_string<i8>>::to_string_view(message),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"parent".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    ancestor_id,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"worker".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).id_,
            );
            Fuzzer::LogEvent((*this).fuzzer_, event);
        }
        rt::local!(why, JsonObject);
        JsonObject::ctor(why);
        let _why = rt::guard(why);
        JsonObject::Add_string_view(
            why,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"error".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(message),
        );
        Self::Capture(
            this,
            stage::kMutate,
            capture_trigger::kInvalid,
            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
            parent,
            source,
            why,
        );
        Self::LogMutant(this, mutator, detail, ancestor_id, c"invalid".as_ptr(), std::ptr::null::<Execution>(), 0);
    }

    /// Feedback for the mutator strategy (core/selection.h). "interesting"
    /// is only known after the determinism check, so it is reported as false
    /// here; the strategy can read it later from the mutator's stats.
    #[inline]
    pub unsafe fn ReportToSelector(this: *mut Self, mutator: *mut Mutator, execution: *const Execution) {
        let mut outcome = SelectionOutcome::new();
        outcome.time_us = (*execution).exec_time_us;
        match (*execution).outcome {
            outcome::kSucceeded => {
                outcome.kind = selection_outcome_kind::kSucceeded;
            }
            outcome::kFailed => {
                outcome.kind = selection_outcome_kind::kFailed;
            }
            outcome::kTimedOut => {
                outcome.kind = selection_outcome_kind::kTimedOut;
            }
            outcome::kCrashed => {
                outcome.kind = selection_outcome_kind::kCrashed;
            }
            _ => {}
        }
        let this_1 = MutatorSet::selector(Fuzzer::mutators((*this).fuzzer_));
        Selector::<Mutator>::OnOutcome(this_1, mutator, &raw const outcome);
    }

    #[inline]
    pub unsafe fn Account(stats: *mut ComponentStats, execution: *const Execution) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).executed.base, 0);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*stats).time_us.base, (*execution).exec_time_us);
        match (*execution).outcome {
            outcome::kSucceeded => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).succeeded.base, 0);
            }
            outcome::kFailed => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).failed.base, 0);
            }
            outcome::kTimedOut => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).timed_out.base, 0);
            }
            outcome::kCrashed => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).crashed.base, 0);
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn AccountFuzzExecution(this: *mut Self, execution: *const Execution) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).fuzz_executions.base,
            0,
        );
        match (*execution).outcome {
            outcome::kSucceeded => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).succeeded.base,
                    0,
                );
            }
            outcome::kFailed => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).failed.base,
                    0,
                );
            }
            outcome::kTimedOut => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).timed_out.base,
                    0,
                );
            }
            outcome::kCrashed => {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).crashed.base,
                    0,
                );
            }
            _ => {}
        }
    }

    // --- import -----------------------------------------------------------

    #[inline]
    pub unsafe fn ImportPhase(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
            &raw mut (*(*this).fuzzer_).workers_importing_.base,
            0,
        );
        rt::local!(options, ImportOptions);
        ImportOptions::ctor(options);
        let _options = rt::guard(options);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*options).root,
            &raw const (*Self::config(this)).import_root,
        );
        while !Self::stopping(this) {
            let index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*(*this).fuzzer_).next_import_.base,
                1,
                memory_order_seq_cst,
            );
            if index >= vector_string::size(&raw const (*(*this).fuzzer_).import_files_) {
                break;
            }
            Self::ImportFile(this, vector_string::op_index(&raw mut (*(*this).fuzzer_).import_files_, index), options);
        }
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_dec_i32_76d7e(
            &raw mut (*(*this).fuzzer_).workers_importing_.base,
            0,
        );
    }

    #[inline]
    pub unsafe fn ImportFile(this: *mut Self, path: *const basic_string<i8>, options: *const ImportOptions) {
        Self::MaybeRespawnForTargets(this);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).imports_total.base,
            0,
        );
        rt::local!(event, JsonObject);
        JsonObject::ctor(event);
        let _event = rt::guard(event);
        JsonObject::Add_i32(
            JsonObject::Add_string_view(
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"event".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"import".as_ptr(),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"file".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(path),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"worker".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id_,
        );
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor(source);
        let _source = rt::guard(source);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(path, source, error) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_string_view(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"result".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"unreadable".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"error".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(error),
                ),
            );
            return;
        }
        let mut info = ImportInfo::new();
        let _info = rt::guard(&raw mut info);
        let mut tree = ImportSource(<basic_string<i8>>::to_string_view(source), path, options, &raw mut info, error);
        let _tree = rt::guard(&raw mut tree);
        if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_string_view(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"result".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"parse_error".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"error".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(error),
                ),
            );
            return;
        }
        if !vector_string::empty(&raw const info.inlined) {
            JsonObject::AddArray_vector_string_ref(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"inlined".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                &raw const info.inlined,
            );
        }
        if !vector_string::empty(&raw const info.dropped) {
            JsonObject::AddArray_vector_string_ref(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dropped_loads".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                &raw const info.dropped,
            );
        }
        rt::local!(lineage, Lineage);
        Lineage::ctor(lineage);
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).origin, c"import".as_ptr());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, path);
        (*lineage).worker = (*this).id_;
        let mut program: shared_ptr<Program> = {
            rt::temp!(t_1, Lineage);
            Program::FromTree(unique_ptr_Tree::new(&raw mut tree), {
                Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), lineage);
                t_1.live()
            })
        };
        let _program = rt::guard(&raw mut program);
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        if !SyntaxChecker::Accepts(
            (*this).checker_.op_arrow(),
            <basic_string<i8>>::to_string_view(Program::source(program.op_arrow())),
            message,
        ) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_string_view(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"result".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"syntax_error".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"error".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(message),
                ),
            );
            return;
        }
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        if !Self::Execute(this, Program::source(program.op_arrow()), execution, 0) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"result".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"infrastructure_failure".as_ptr(),
                ),
            );
            return;
        }
        JsonObject::Add(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"exec_time_ms".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            (*execution).exec_time_us as f64 / 1000.0,
        );
        if Execution::crashed(execution) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"result".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"crashed".as_ptr(),
                ),
            );
            Self::ProcessCrash(this, Program::source(program.op_arrow()), program.op_deref(), execution, lineage);
            return;
        }
        if !Execution::succeeded(execution) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            JsonObject::Add_i8_ptr(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"result".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                if Execution::timed_out(execution) { c"timed_out".as_ptr() } else { c"failed".as_ptr() },
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::Add_string_view(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"stderr".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::FirstLines(
                            t_2.p(),
                            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*execution).stderr_output) {
                                &raw mut (*execution).stdout_output
                            } else {
                                &raw mut (*execution).stderr_output
                            },
                        );
                        t_2.live()
                    }),
                );
            }
            Fuzzer::LogEvent((*this).fuzzer_, event);
            return;
        }
        rt::local!(claimed, vector_BigO);
        SharedCoverage::ClaimNewEdges(
            claimed,
            &raw mut (*(*this).fuzzer_).coverage_,
            CoverageMap::bitmap(ScriptRunner::coverage((*this).runner_.op_arrow())),
        );
        let _claimed = rt::guard(claimed);
        Fuzzer::KeepFocused((*this).fuzzer_, claimed);
        if vector_BigO::empty(claimed) && !(*Self::config(this)).import_all {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_redundant.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"result".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"redundant".as_ptr(),
                ),
            );
            return;
        }
        let mut added = Self::Commit(
            this,
            <shared_ptr<Program>>::__Cr_new_T_d58d3(program),
            &mut rt::scoped(vector_BigO::__Cr_new_T_8c437(claimed)).0,
            execution,
            (*Self::config(this)).minimize_imports,
            /* mutator= */ std::ptr::null_mut::<Mutator>(),
        );
        let _added = rt::guard(&raw mut added);
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(added, std::ptr::null_mut::<rt::c_void>()) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).imports_failed.base,
                0,
            );
            Fuzzer::LogEvent(
                (*this).fuzzer_,
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"result".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    c"flaky".as_ptr(),
                ),
            );
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).imports_added.base,
            0,
        );
        Fuzzer::LogEvent(
            (*this).fuzzer_,
            JsonObject::Add_usize(
                JsonObject::Add_u32(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"result".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        c"added".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"id".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                    (*added.op_arrow()).id,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"edges".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                vector_BigO::size(&raw const (*added.op_arrow()).edges),
            ),
        );
    }

    #[inline]
    pub unsafe fn FirstLines(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
        let mut end: usize = 0;
        let mut lines: i32 = 0;
        while lines < 3 && end < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
            let nl = <basic_string<i8>>::find(text, b'\n' as i8, end);
            end = if nl == usize::MAX { <basic_string<i8>>::__Cr_size_const_a6eef(text) } else { nl.wrapping_add(1) };
            lines = lines.wrapping_add(1);
        }
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, text, 0, end.min(400));
        let _out = rt::guard(ret);
        while !<basic_string<i8>>::__Cr_empty_const_672c8(ret)
            && (*<basic_string<i8>>::back(ret) as u8 == b'\n' || *<basic_string<i8>>::back(ret) == 13)
        {
            <basic_string<i8>>::pop_back(ret);
        }
        core::mem::forget(_out);
    }

    // --- fuzzing ----------------------------------------------------------

    #[inline]
    pub unsafe fn FuzzOne(this: *mut Self) {
        Self::MaybeRespawnForTargets(this);
        let corpus = Fuzzer::corpus((*this).fuzzer_);
        let pick_time = Stopwatch::new();
        let mut parent = Corpus::Pick(corpus, &raw mut (*this).rng_);
        let _parent = rt::guard(&raw mut parent);
        let mut from_empty = false;
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(parent, std::ptr::null_mut::<rt::c_void>())
            || (Corpus::size(corpus) < (*Self::config(this)).initial_programs as usize
                && Random::Coin(&raw mut (*this).rng_))
        {
            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(
                &raw mut parent,
                (*(*this).fuzzer_).empty_program_,
            );
            from_empty = true;
        }
        let st = Self::stage(this, stage::kPick);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*st).invocations.base, 0);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*st).time_us.base,
            Stopwatch::ElapsedUs(&raw const pick_time),
        );
        if !from_empty {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*st).successes.base, 0);
        }
        if (*FuzzConfig::stage_const(Self::config(this), stage::kPick)).events {
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event = rt::guard(event);
            JsonObject::Add_u32(
                JsonObject::Add_i32(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"pick".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"worker".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id_,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"program".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                if from_empty { 0 } else { (*parent.op_arrow()).id },
            );
            Fuzzer::LogEvent((*this).fuzzer_, event);
        }
        // The corpus program the chain of consecutive mutations started from
        // (the scheduler's feedback and the lineage refer to it), and the
        // number of mutations applied since.
        let mut ancestor = shared_ptr::<Program, *const Program>::__Cr_new_T_d58d3(parent);
        let _ancestor = rt::guard(&raw mut ancestor);
        let mut chain: i32 = 0;
        let env = (*(*this).fuzzer_).env_;
        let mutators = Fuzzer::mutators((*this).fuzzer_);
        let generators = Fuzzer::generators((*this).fuzzer_);
        // Fresh values at the top of the parent give every mutation of the chain
        // something new to work with (Fuzzilli's buildPrefix()). The prefix is
        // not a mutation of its own: it is only executed as part of the first
        // child, and the minimizer drops whatever ends up unused. The empty
        // program gets a prefix too, unless `prefix_from_scratch` is false.
        if (!from_empty || (*Self::config(this)).prefix_from_scratch)
            && (*Self::config(this)).value_prefix
            && !(*(*this).fuzzer_).prefix_mutator_.is_null()
        {
            let prefix_time = Stopwatch::new();
            rt::local!(detail, basic_string<i8>);
            <basic_string<i8>>::ctor(detail);
            let _detail = rt::guard(detail);
            let mut prefixed = ApplyMutation(
                (*(*this).fuzzer_).prefix_mutator_,
                parent.op_deref(),
                &rt::scoped(shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<
                    rt::c_void,
                >()))
                .0,
                &raw mut (*this).rng_,
                env,
                generators,
                1,
                detail,
                std::ptr::null_mut::<vector_ExploreProbe>(),
            );
            let _prefixed = rt::guard(&raw mut prefixed);
            let st = Self::stage(this, stage::kPrefix);
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*st).invocations.base, 0);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*st).time_us.base,
                Stopwatch::ElapsedUs(&raw const prefix_time),
            );
            if !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(prefixed, std::ptr::null_mut::<rt::c_void>()) {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*st).successes.base, 0);
                {
                    rt::temp!(t_1, Lineage);
                    rt::temp!(t_2, shared_ptr<Program>);
                    *t_2.p() = Program::FromTree(unique_ptr_Tree::new(&raw mut prefixed), {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), Program::lineage(parent.op_arrow()));
                        t_1.live()
                    });
                    shared_ptr::<Program, *const Program>::op_assign_477(&raw mut parent, t_2.live());
                }
            } else {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, JsonObject);
                    Self::Capture(
                        this,
                        stage::kPrefix,
                        capture_trigger::kNoop,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Prefix".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        parent.get(),
                        {
                            <basic_string<i8>>::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        {
                            JsonObject::ctor(t_4.p());
                            t_4.live()
                        },
                    );
                }
            }
            if (*FuzzConfig::stage_const(Self::config(this), stage::kPrefix)).events {
                rt::local!(event, JsonObject);
                JsonObject::ctor(event);
                let _event_2 = rt::guard(event);
                JsonObject::Add_u32(
                    JsonObject::Add_i32(
                        JsonObject::Add_i8_ptr(
                            event,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"event".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            c"prefix".as_ptr(),
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"worker".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*this).id_,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"program".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    (*ancestor.op_arrow()).id,
                );
                JsonObject::Add_string_view(
                    JsonObject::Add_bool(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"applied".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        !op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(prefixed, std::ptr::null_mut::<rt::c_void>()),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"detail".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(detail),
                );
                Fuzzer::LogEvent((*this).fuzzer_, event);
            }
        }
        // A chain from the empty program uses only CodeGen for its first
        // `scratch_codegen_links` links that run without an error.
        let mut scratch_links: i32 = if from_empty { (*Self::config(this)).scratch_codegen_links } else { 0 };
        let mut round: i32 = 0;
        while round < (*Self::config(this)).consecutive_mutations && !Self::stopping(this) {
            'next: {
                let mut mutator: *mut Mutator = if scratch_links > 0 {
                    (*(*this).fuzzer_).codegen_mutator_
                } else {
                    MutatorSet::Pick(mutators, &raw mut (*this).rng_, Corpus::size(corpus) >= 2)
                };
                if mutator.is_null() {
                    return;
                }
                let mut partner = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
                let _partner = rt::guard(&raw mut partner);
                if Mutator::needs_partner(mutator) {
                    shared_ptr::<Program, *const Program>::__Cr_op_assign_T_31d8b(
                        &raw mut partner,
                        &mut rt::scoped(Corpus::PickPartner(corpus, parent.op_deref(), &raw mut (*this).rng_)).0,
                    );
                    if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                        break 'next;
                    }
                }
                let mutation_time = Stopwatch::new();
                let stage_time = Stopwatch::new(); // the whole mutate stage: mutate, check syntax, execute
                let mutate_stage = Self::stage(this, stage::kMutate);
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*mutate_stage).invocations.base,
                    0,
                );
                rt::local!(detail, basic_string<i8>);
                <basic_string<i8>>::ctor(detail);
                let _detail_2 = rt::guard(detail);
                let mut probes = vector_ExploreProbe::new();
                let _probes = rt::guard(&raw mut probes);
                // Sub-mutations per application: a fixed number if configured,
                // otherwise 1..max_simultaneous() like Fuzzilli's
                // BaseInstructionMutator (Int.random(in: 1...maxSimultaneousMutations)).
                let mut rounds = (*Self::config(this)).mutation_rounds;
                if rounds <= 0 {
                    rounds = 1i32.wrapping_add(Random::Index(
                        &raw mut (*this).rng_,
                        Mutator::max_simultaneous(mutator).max(1) as usize,
                    ) as i32);
                }
                BeginGeneratorUsage();
                let spent_before = (*this).executions_;
                let mut tree = ApplyMutation(
                    mutator,
                    parent.op_deref(),
                    &raw const partner,
                    &raw mut (*this).rng_,
                    env,
                    generators,
                    rounds,
                    detail,
                    &raw mut probes,
                );
                let _tree = rt::guard(&raw mut tree);
                // The generators this mutation used share the credit for its result.
                rt::local!(used_generators, vector_Generator_ptr);
                GeneratorsUsed(used_generators);
                let _used_generators = rt::guard(used_generators);
                // Every target execution of this step (the mutant, instrumented
                // probe runs, determinism reruns, minimizer runs, crash triage)
                // counts as spent by the mutator and by the generators it used.
                let _credit_spent = rt::scoped({
                    rt::temp!(t_5, __Cr_function_fn_d0930);
                    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8ec10(
                        t_5.p(),
                        Worker_FuzzOne_Lambda {
                            this_: this,
                            spent_before: &raw const spent_before,
                            mutator: &raw mut mutator,
                            used_generators: used_generators,
                        },
                    );
                    ScopeExit::new(t_5.live())
                });
                let a_6 = Stopwatch::ElapsedUs(&raw const mutation_time);
                __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                    &raw mut (*Self::stats(this)).mutation_time_us.base,
                    a_6,
                );
                if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*Self::stats(this)).noop.base,
                        0,
                    );
                    __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::ElapsedUs(&raw const stage_time),
                    );
                    {
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_8, JsonObject);
                        Self::Capture(
                            this,
                            stage::kMutate,
                            capture_trigger::kNoop,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            {
                                <basic_string<i8>>::ctor_0(t_7.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                t_7.live()
                            },
                            {
                                JsonObject::ctor(t_8.p());
                                t_8.live()
                            },
                        );
                    }
                    Self::LogMutant(
                        this,
                        mutator,
                        detail,
                        (*ancestor.op_arrow()).id,
                        c"noop".as_ptr(),
                        std::ptr::null::<Execution>(),
                        0,
                    );
                    break 'next;
                }
                if ((**(mutator as *const *const Mutator_vtable)).runtime_assisted)(mutator) {
                    let mut crashed = false;
                    if !Self::CompleteRuntimeAssisted(
                        this,
                        mutator,
                        tree.get(),
                        &raw const probes,
                        detail,
                        &raw mut crashed,
                    ) {
                        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                            &raw mut (*mutate_stage).time_us.base,
                            Stopwatch::ElapsedUs(&raw const stage_time),
                        );
                        if crashed {
                            return;
                        }
                        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                            &raw mut (*Self::stats(this)).noop.base,
                            0,
                        );
                        {
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_10, JsonObject);
                            Self::Capture(
                                this,
                                stage::kMutate,
                                capture_trigger::kNoop,
                                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                                parent.get(),
                                {
                                    <basic_string<i8>>::ctor_0(t_9.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_9.live()
                                },
                                {
                                    JsonObject::ctor(t_10.p());
                                    t_10.live()
                                },
                            );
                        }
                        Self::LogMutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.op_arrow()).id,
                            c"noop".as_ptr(),
                            std::ptr::null::<Execution>(),
                            0,
                        );
                        break 'next;
                    }
                }
                rt::local!(source, basic_string<i8>);
                Print(source, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
                let _source = rt::guard(source);
                rt::local!(message, basic_string<i8>);
                <basic_string<i8>>::ctor(message);
                let _message = rt::guard(message);
                if (*Self::config(this)).syntax_check
                    && !SyntaxChecker::Accepts(
                        (*this).checker_.op_arrow(),
                        <basic_string<i8>>::to_string_view(source),
                        message,
                    )
                {
                    Self::CountInvalid(this, mutator, detail, (*ancestor.op_arrow()).id, parent.get(), source, message);
                    __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::ElapsedUs(&raw const stage_time),
                    );
                    break 'next;
                }
                rt::local!(execution, Execution);
                Execution::ctor(execution);
                let _execution = rt::guard(execution);
                if !Self::Execute(this, source, execution, 0) {
                    if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*(*this).fuzzer_).failed_.base,
                        memory_order_seq_cst,
                    ) {
                        return;
                    }
                    break 'next;
                }
                if !(*Self::config(this)).syntax_check && Execution::IsParseError(execution) {
                    // The target did the parsing: same verdict, no in-process V8.
                    {
                        rt::temp!(t_11, basic_string<i8>);
                        Self::CountInvalid(this, mutator, detail, (*ancestor.op_arrow()).id, parent.get(), source, {
                            Execution::ExceptionSignature(t_11.p(), execution);
                            t_11.live()
                        });
                    }
                    __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                        &raw mut (*mutate_stage).time_us.base,
                        Stopwatch::ElapsedUs(&raw const stage_time),
                    );
                    break 'next;
                }
                Self::Account(Component::stats(mutator as *mut Component), execution);
                for g in rt::values(
                    vector_Generator_ptr::begin_const(used_generators).__i_,
                    vector_Generator_ptr::end_const(used_generators).__i_,
                ) {
                    Self::Account(Component::stats(g as *mut Component), execution);
                }
                Self::AccountFuzzExecution(this, execution);
                Self::ReportToSelector(this, mutator, execution);
                let a_12 = CountNodes(Tree::root(tree.op_arrow()) as *const Node);
                __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*Self::stats(this)).fuzz_nodes.base, a_12);
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*mutate_stage).executions.base,
                    0,
                );
                __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                    &raw mut (*mutate_stage).exec_time_us.base,
                    (*execution).exec_time_us,
                );
                __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                    &raw mut (*mutate_stage).time_us.base,
                    Stopwatch::ElapsedUs(&raw const stage_time),
                );
                if (*execution).outcome == outcome::kTimedOut {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*mutate_stage).timeouts.base,
                        0,
                    );
                    {
                        rt::temp!(t_13, JsonObject);
                        Self::Capture(
                            this,
                            stage::kMutate,
                            capture_trigger::kTimeout,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::ctor(t_13.p());
                                t_13.live()
                            },
                        );
                    }
                } else if (*execution).outcome == outcome::kFailed {
                    {
                        rt::temp!(t_14, JsonObject);
                        Self::Capture(
                            this,
                            stage::kMutate,
                            capture_trigger::kFailed,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::ctor(t_14.p());
                                t_14.live()
                            },
                        );
                    }
                } else if (*execution).outcome == outcome::kCrashed {
                    {
                        rt::temp!(t_15, JsonObject);
                        Self::Capture(
                            this,
                            stage::kMutate,
                            capture_trigger::kCrash,
                            <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                            parent.get(),
                            source,
                            {
                                JsonObject::ctor(t_15.p());
                                t_15.live()
                            },
                        );
                    }
                }
                rt::local!(lineage, Lineage);
                Lineage::ctor(lineage);
                let _lineage = rt::guard(lineage);
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*lineage).origin,
                    Component::name(mutator as *const Component),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*lineage).detail, detail);
                (*lineage).parent_hash = Program::hash(parent.op_arrow());
                (*lineage).parent_id = (*ancestor.op_arrow()).id;
                (*lineage).chain = chain.wrapping_add(1);
                (*lineage).partner_hash =
                    if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(partner, std::ptr::null_mut::<rt::c_void>()) {
                        Program::hash(partner.op_arrow())
                    } else {
                        0
                    };
                (*lineage).generation = (*Program::lineage(parent.op_arrow())).generation.wrapping_add(1);
                (*lineage).worker = (*this).id_;
                match (*execution).outcome {
                    outcome::kSucceeded => {
                        rt::local!(claimed, vector_BigO);
                        SharedCoverage::ClaimNewEdges(
                            claimed,
                            &raw mut (*(*this).fuzzer_).coverage_,
                            CoverageMap::bitmap(ScriptRunner::coverage((*this).runner_.op_arrow())),
                        );
                        let _claimed = rt::guard(claimed);
                        Fuzzer::KeepFocused((*this).fuzzer_, claimed);
                        let mut child: shared_ptr<Program> = {
                            rt::temp!(t_16, Lineage);
                            rt::temp!(t_17, basic_string<i8>);
                            Program::FromTree_string(
                                unique_ptr_Tree::new(&raw mut tree),
                                {
                                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_16.p(), lineage);
                                    t_16.live()
                                },
                                {
                                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_17.p(), source);
                                    t_17.live()
                                },
                            )
                        };
                        let _child = rt::guard(&raw mut child);
                        let mut added = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
                        let _added = rt::guard(&raw mut added);
                        let new_edges = vector_BigO::size(claimed);
                        if !vector_BigO::empty(claimed) {
                            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                &raw mut (*Self::stats(this)).candidates.base,
                                0,
                            );
                            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                &raw mut (*mutate_stage).successes.base,
                                0,
                            );
                            rt::local!(why, JsonObject);
                            JsonObject::ctor(why);
                            let _why = rt::guard(why);
                            JsonObject::Add_usize(
                                why,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"new_edges".as_ptr(),
                                    __size_: 9,
                                    _of: std::marker::PhantomData,
                                },
                                new_edges,
                            );
                            Self::Capture(
                                this,
                                stage::kMutate,
                                capture_trigger::kInteresting,
                                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
                                parent.get(),
                                source,
                                why,
                            );
                            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_31d8b(
                                &raw mut added,
                                &mut rt::scoped(Self::Commit(
                                    this,
                                    <shared_ptr<Program>>::__Cr_new_T_d58d3(child),
                                    &mut rt::scoped(vector_BigO::__Cr_new_T_8c437(claimed)).0,
                                    execution,
                                    (*Self::config(this)).minimize,
                                    mutator,
                                ))
                                .0,
                            );
                            if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(added, std::ptr::null_mut::<rt::c_void>())
                            {
                                // Each generator the mutant used gets the full credit.
                                let targets = Self::TargetFeatures(&raw const (*added.op_arrow()).edges);
                                for g in rt::values(
                                    vector_Generator_ptr::begin_const(used_generators).__i_,
                                    vector_Generator_ptr::end_const(used_generators).__i_,
                                ) {
                                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                                        &raw mut (*Component::stats(g as *mut Component)).interesting.base,
                                        0,
                                    );
                                    __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                                        &raw mut (*Component::stats(g as *mut Component)).new_edges.base,
                                        vector_BigO::size(&raw const (*added.op_arrow()).edges),
                                    );
                                    __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                                        &raw mut (*Component::stats(g as *mut Component)).new_targets.base,
                                        targets,
                                    );
                                }
                            }
                        }
                        Self::LogMutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.op_arrow()).id,
                            OutcomeName((*execution).outcome),
                            execution,
                            new_edges,
                        );
                        if (*ancestor.op_arrow()).id != 0 {
                            Corpus::OnResult(
                                corpus,
                                ancestor.op_deref(),
                                !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(
                                    added,
                                    std::ptr::null_mut::<rt::c_void>(),
                                ),
                            );
                        }
                        // The chain continues from the child as it ran, not from its
                        // minimized copy. Minimization can remove material that the next
                        // mutations can use (DESIGN.md 4.2). Fuzzilli's MutationEngine also
                        // minimizes on the side. The lineage of the next links has the id
                        // of the published program.
                        shared_ptr::<Program, *const Program>::op_assign_Program_0(&raw mut parent, child);
                        if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>(added, std::ptr::null_mut::<rt::c_void>()) {
                            shared_ptr::<Program, *const Program>::__Cr_op_assign_T_ad9e7(&raw mut ancestor, added);
                            chain = 0;
                        } else {
                            chain = chain.wrapping_add(1);
                        }
                        if scratch_links > 0 {
                            scratch_links = scratch_links.wrapping_sub(1);
                        }
                    }
                    outcome::kCrashed => {
                        Self::LogMutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.op_arrow()).id,
                            OutcomeName((*execution).outcome),
                            execution,
                            0,
                        );
                        let mut child: shared_ptr<Program> = {
                            rt::temp!(t_18, Lineage);
                            rt::temp!(t_19, basic_string<i8>);
                            Program::FromTree_string(
                                unique_ptr_Tree::new(&raw mut tree),
                                {
                                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_18.p(), lineage);
                                    t_18.live()
                                },
                                {
                                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_19.p(), source);
                                    t_19.live()
                                },
                            )
                        };
                        let _child_2 = rt::guard(&raw mut child);
                        Self::ProcessCrash(this, source, child.op_deref(), execution, lineage);
                        return;
                    }
                    outcome::kFailed | outcome::kTimedOut => {
                        Self::LogMutant(
                            this,
                            mutator,
                            detail,
                            (*ancestor.op_arrow()).id,
                            OutcomeName((*execution).outcome),
                            execution,
                            0,
                        );
                        if (*ancestor.op_arrow()).id != 0 {
                            Corpus::OnResult(corpus, ancestor.op_deref(), false);
                        }
                    }
                    _ => {}
                }
            }
            round = round.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_FuzzOne_Lambda {
    pub this_: *mut Worker,
    pub spent_before: *const usize,
    pub mutator: *mut *mut Mutator,
    pub used_generators: *const vector_Generator_ptr,
}

impl Worker_FuzzOne_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let spent = (*(*this).this_).executions_.wrapping_sub(*(*this).spent_before);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*Component::stats(*(*this).mutator as *mut Component)).spent.base,
            spent,
        );
        for g in rt::values(
            vector_Generator_ptr::begin_const((*this).used_generators).__i_,
            vector_Generator_ptr::end_const((*this).used_generators).__i_,
        ) {
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Component::stats(g as *mut Component)).spent.base,
                spent,
            );
        }
    }
}

impl Worker {
    // --- stages: statistics, events and captures ---------------------------

    #[inline]
    pub unsafe fn stage(this: *mut Self, s: Stage) -> *mut StageStats {
        StageTable::op_index(&raw mut (*(*this).fuzzer_).stages_, s)
    }

    /// One "mutant" event per executed (or dropped) mutation result when the
    /// mutate stage logs events.
    #[inline]
    pub unsafe fn LogMutant(
        this: *mut Self,
        mutator: *const Mutator,
        detail: *const basic_string<i8>,
        parent_id: u32,
        outcome: *const i8,
        execution: *const Execution,
        new_edges: usize,
    ) {
        if !(*FuzzConfig::stage_const(Self::config(this), stage::kMutate)).events {
            return;
        }
        rt::local!(event, JsonObject);
        JsonObject::ctor(event);
        let _event = rt::guard(event);
        JsonObject::Add_string_view(
            JsonObject::Add_string_view(
                JsonObject::Add_i32(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"mutant".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"worker".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id_,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"origin".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(Component::name(mutator as *const Component)),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"detail".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(detail),
        );
        JsonObject::Add_i8_ptr(
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"parent".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                parent_id,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"outcome".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            outcome,
        );
        if !execution.is_null() {
            JsonObject::Add(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"exec_ms".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*execution).exec_time_us as f64 / 1000.0,
            );
        }
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"new_edges".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            new_edges,
        );
        Fuzzer::LogEvent((*this).fuzzer_, event);
    }

    /// Saves `parent` (if any) and `child` (if not empty) under
    /// OUT/captures/<stage>/ when the stage's capture rule matches `trigger`
    /// for `mutator`, within the rule's cap. `details` go to the JSON sidecar.
    #[inline]
    pub unsafe fn Capture(
        this: *mut Self,
        s: Stage,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, char_traits_i8>,
        parent: *const Program,
        child: *const basic_string<i8>,
        details: *const JsonObject,
    ) {
        let rule = &raw const (*FuzzConfig::stage_const(Self::config(this), s)).capture;
        if !CaptureRule::enabled(rule) || !CaptureRule::Matches(rule, trigger, mutator) {
            return;
        }
        Fuzzer::WriteCapture((*this).fuzzer_, s, trigger, mutator, parent, child, details, (*this).id_);
    }

    /// Second half of a runtime-assisted mutation (see mutators/explore.h):
    /// runs the instrumented tree with the runtime helper prepended and turns
    /// the target's answers into ordinary code in `tree`. Returns false if
    /// nothing came of it (the caller treats the mutation as a no-op).
    #[inline]
    pub unsafe fn CompleteRuntimeAssisted(
        this: *mut Self,
        base: *mut Mutator,
        tree: *mut Tree,
        probes: *const vector_ExploreProbe,
        detail: *mut basic_string<i8>,
        crashed: *mut bool,
    ) -> bool {
        *crashed = false;
        if vector_ExploreProbe::empty(probes) {
            return false;
        }
        let mutator = base as *mut RuntimeAssistedMutator;
        let mut instrumented = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            let mut t_3 = rt::room!(PrintOptions);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(
                t_1.p(),
                ((**(mutator as *const *const RuntimeAssistedMutator_vtable)).runtime)(mutator),
                rt::zeroed!(allocator<i8>),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut instrumented, t_1.live(), {
                Print(t_2.p(), Tree::root(tree) as *const Node, {
                    t_3 = PrintOptions::new();
                    &raw const t_3
                });
                t_2.live()
            });
        }
        let _instrumented = rt::guard(&raw mut instrumented);
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        if (*Self::config(this)).syntax_check
            && !SyntaxChecker::Accepts(
                (*this).checker_.op_arrow(),
                <basic_string<i8>>::to_string_view(&raw const instrumented),
                message,
            )
        {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Component::stats(mutator as *mut Component)).invalid.base,
                0,
            );
            return false;
        }
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        if !Self::Execute(this, &raw const instrumented, execution, 0) {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).explore_executions.base,
            0,
        );
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stage(this, stage::kMutate)).executions.base,
            0,
        );
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*Self::stage(this, stage::kMutate)).exec_time_us.base,
            (*execution).exec_time_us,
        );
        if Execution::crashed(execution) {
            // Crashes of the instrumented program count like any other crash; the
            // saved program includes the runtime so that it reproduces.
            *crashed = true;
            Self::Account(Component::stats(mutator as *mut Component), execution);
            Self::AccountFuzzExecution(this, execution);
            Self::ReportToSelector(this, mutator as *mut Mutator, execution);
            rt::local!(lineage, Lineage);
            Lineage::ctor(lineage);
            let _lineage = rt::guard(lineage);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                &raw mut (*lineage).origin,
                Component::name(mutator as *const Component),
            );
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).detail, c"instrumented program".as_ptr());
            (*lineage).worker = (*this).id_;
            let mut program: shared_ptr<Program> = {
                rt::temp!(t_4, Lineage);
                Program::Parse(
                    <basic_string<i8>>::to_string_view(&raw const instrumented),
                    {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_4.p(), lineage);
                        t_4.live()
                    },
                    message,
                )
            };
            let _program = rt::guard(&raw mut program);
            if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
                Self::ProcessCrash(this, &raw const instrumented, program.op_deref(), execution, lineage);
            }
            return false;
        }
        if Execution::timed_out(execution) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).explore_timeouts.base,
                0,
            );
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stage(this, stage::kMutate)).timeouts.base,
                0,
            );
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*execution).fuzzout) {
            return false;
        }
        let mutation_time = Stopwatch::new();
        rt::local!(builder, Builder);
        Builder::ctor(builder, tree, &raw mut (*this).rng_);
        let _builder = rt::guard(builder);
        rt::local!(ctx, MutationContext);
        MutationContext::ctor(ctx);
        let _ctx = rt::guard(ctx);
        (*ctx).env = (*(*this).fuzzer_).env_;
        (*ctx).generators = Fuzzer::generators((*this).fuzzer_);
        let applied: i32 = ((**(mutator as *const *const RuntimeAssistedMutator_vtable)).Apply)(
            mutator,
            builder,
            probes,
            &raw const (*execution).fuzzout,
            ctx,
            detail,
        );
        let a_5 = Stopwatch::ElapsedUs(&raw const mutation_time);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*Self::stats(this)).mutation_time_us.base, a_5);
        if applied > 0 {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).explore_applied.base,
                0,
            );
        }
        applied > 0
    }

    /// Determinism check, minimization and publication of a program that
    /// reached `claimed` new edges. Returns the published program, or nullptr
    /// if the program was dropped (edges released or suppressed as flaky).
    #[inline]
    pub unsafe fn Commit(
        this: *mut Self,
        mut program: shared_ptr<Program>,
        claimed: *mut vector_BigO,
        first_execution: *const Execution,
        minimize: bool,
        mutator: *mut Mutator,
    ) -> shared_ptr<Program, *const Program> {
        let _program = rt::guard(&raw mut program);
        rt::local!(pin_, FlagPin);
        FlagPin::ctor(pin_, ScriptRunner::child((*this).runner_.op_arrow()));
        let _pin = rt::guard(pin_);
        let shared = &raw mut (*(*this).fuzzer_).coverage_;
        let claimed_was_empty = vector_BigO::empty(claimed);
        let mut edges = vector_BigO::__Cr_new_T_8c437(claimed);
        let _edges = rt::guard(&raw mut edges);
        let mut release = vector_BigO::new();
        let _release = rt::guard(&raw mut release);
        let drop_ = Worker_Commit_Lambda_938 { shared, this_: this, release: &raw mut release };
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
        let mut edges_hit = CoverageMap::CountCurrentEdges(ScriptRunner::coverage((*this).runner_.op_arrow()));
        let check_time = Stopwatch::new();
        let check_stage = Self::stage(this, stage::kCheck);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*check_stage).invocations.base, 0);
        // (A program imported with --import-all may have no new edges at all;
        // it is still re-run so that only reliable programs are published.)
        while deterministic && (!vector_BigO::empty(&raw const edges) || claimed_was_empty) {
            if stable >= (*Self::config(this)).min_stable_reruns && reruns >= (*Self::config(this)).min_reruns {
                converged = true;
                break;
            }
            if reruns >= (*Self::config(this)).max_reruns {
                break;
            }
            rt::local!(execution, Execution);
            Execution::ctor(execution);
            let _execution = rt::guard(execution);
            if !Self::Execute(this, Program::source(program.op_arrow()), execution, 0) {
                deterministic = false;
                break;
            }
            reruns = reruns.wrapping_add(1);
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).rerun_executions.base,
                0,
            );
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*check_stage).executions.base, 0);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*check_stage).exec_time_us.base,
                (*execution).exec_time_us,
            );
            if (*execution).outcome == outcome::kTimedOut {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*check_stage).timeouts.base, 0);
                rerun_timeout = true;
            }
            if Execution::crashed(execution) {
                Self::HarvestCrash(
                    this,
                    Program::source(program.op_arrow()),
                    execution,
                    Program::lineage(program.op_arrow()),
                    c"determinism rerun".as_ptr(),
                );
            }
            if !Execution::succeeded(execution) {
                deterministic = false;
                break;
            }
            exec_time_us = exec_time_us.min((*execution).exec_time_us);
            rt::local!(missing, vector_BigO);
            CoverageMap::MissingEdges(missing, ScriptRunner::coverage((*this).runner_.op_arrow()), &raw const edges);
            let _missing = rt::guard(missing);
            if vector_BigO::empty(missing) {
                stable = stable.wrapping_add(1);
                continue;
            }
            stable = 0;
            dropped = dropped.wrapping_add(vector_BigO::size(missing));
            Worker_Commit_Lambda_938::call(&raw const drop_, missing);
            let mut kept = vector_BigO::new();
            let _kept = rt::guard(&raw mut kept);
            set_difference_99f2(
                vector_BigO::begin(&raw mut edges),
                vector_BigO::end(&raw mut edges),
                vector_BigO::begin(missing),
                vector_BigO::end(missing),
                back_inserter::<vector_BigO>(&raw mut kept),
            );
            vector_BigO::swap(&raw mut edges, &raw mut kept);
        }
        // A program without new edges is only published for --import-all; it
        // still had to run reliably.
        let keep_without_edges =
            vector_BigO::empty(&raw const edges) && claimed_was_empty && (*Self::config(this)).import_all;
        let survived = deterministic && converged && (!vector_BigO::empty(&raw const edges) || keep_without_edges);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*check_stage).time_us.base,
            Stopwatch::ElapsedUs(&raw const check_time),
        );
        if survived {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*check_stage).successes.base, 0);
        }
        if (*FuzzConfig::stage_const(Self::config(this), stage::kCheck)).events {
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event = rt::guard(event);
            JsonObject::Add_string_view(
                JsonObject::Add_i32(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"check".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"worker".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*this).id_,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"origin".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.op_arrow())).origin),
            );
            JsonObject::Add_usize(
                JsonObject::Add_i32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reruns".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dropped_edges".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            JsonObject::Add_bool(
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"kept_edges".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    vector_BigO::size(&raw const edges),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"survived".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                survived,
            );
            JsonObject::Add_bool(
                JsonObject::Add_bool(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"deterministic_outcome".as_ptr(),
                        __size_: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"converged".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                converged,
            );
            Fuzzer::LogEvent((*this).fuzzer_, event);
        }
        if !survived || rerun_timeout {
            rt::local!(why, JsonObject);
            JsonObject::ctor(why);
            let _why = rt::guard(why);
            JsonObject::Add_usize(
                JsonObject::Add_i32(
                    why,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reruns".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dropped_edges".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            JsonObject::Add_bool(
                JsonObject::Add_bool(
                    why,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"deterministic_outcome".as_ptr(),
                        __size_: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"converged".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                converged,
            );
            Self::Capture(
                this,
                stage::kCheck,
                if rerun_timeout { capture_trigger::kTimeout } else { capture_trigger::kFlaky },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.op_arrow())).origin),
                std::ptr::null::<Program>(),
                Program::source(program.op_arrow()),
                why,
            );
        }
        if !survived {
            Worker_Commit_Lambda_938::call(&raw const drop_, &raw const edges);
            SharedCoverage::Release(shared, &raw const release);
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*Self::stats(this)).flaky.base, 0);
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event_2 = rt::guard(event);
            JsonObject::Add_string_view(
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"event".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"flaky".as_ptr(),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"origin".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.op_arrow())).origin),
            );
            JsonObject::Add_i32(
                JsonObject::Add_bool(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"deterministic_outcome".as_ptr(),
                        __size_: 21,
                        _of: std::marker::PhantomData,
                    },
                    deterministic,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"worker".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*this).id_,
            );
            JsonObject::Add_usize(
                JsonObject::Add_i32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reruns".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    reruns,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dropped_edges".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                dropped,
            );
            Fuzzer::LogEvent((*this).fuzzer_, event);
            return shared_ptr::<Program, *const Program>::__Cr_new_mutrtcvoid_06b35(std::ptr::null_mut::<rt::c_void>());
        }
        SharedCoverage::Release(shared, &raw const release);
        // 2. Minimization against the surviving edges.
        let mut minimization = MinimizationResult::new();
        let mut minimized = false;
        if minimize && !vector_BigO::empty(&raw const edges) && !Self::stopping(this) {
            let minimize_time = Stopwatch::new();
            let minimize_stage = Self::stage(this, stage::kMinimize);
            let nodes_before = Program::node_count(program.op_arrow());
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*minimize_stage).invocations.base,
                0,
            );
            let mut work = Program::CopyTree(program.op_arrow());
            let _work = rt::guard(&raw mut work);
            // A reduction can turn a terminating loop into an infinite one; such
            // probes must not pay the full target timeout (plus a child respawn).
            let probe_timeout_us = Self::ProbeTimeout(this, exec_time_us);
            // The property that the minimizer keeps (see MinimizationProperty).
            let mut fragile_only = false;
            let mut property = rt::room!(vector_BigO);
            Self::MinimizationProperty(&raw mut property, this, &raw const edges, &raw mut fragile_only);
            let _property = rt::guard(&raw mut property);
            rt::local!(oracle, __Cr_function_8eaa9<*const basic_string<i8>>);
            <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_ctor_Lambda_void_Lambda_647_a7ded(
                oracle,
                Worker_Commit_Lambda_1073 {
                    this_: this,
                    probe_timeout_us: &raw const probe_timeout_us,
                    minimize_stage,
                    program: &raw mut program,
                    property: &raw const property,
                },
            );
            let _oracle = rt::guard(oracle);
            let mut budget = MinimizerOptions::ForProgram(&raw const (*Self::config(this)).minimizer, exec_time_us);
            if fragile_only {
                budget.max_tests = budget.max_tests.min(Self::kFragileMinimizerTests);
            }
            minimization =
                Fuzzer::Minimize((*this).fuzzer_, work.get(), oracle, Self::probe_checker(this), &raw const budget);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Self::stats(this)).minimizer_tests.base,
                minimization.tests as usize,
            );
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Self::stats(this)).minimizer_time_us.base,
                minimization.time_us,
            );
            if minimization.accepted > 0 {
                // Guard against a flaky oracle: the result must still qualify. The
                // verification itself is retried a few times because target-inherent
                // non-determinism (concurrent GC and compilation) occasionally hides
                // an edge that is reached deterministically otherwise.
                let mut candidate: shared_ptr<Program> = {
                    rt::temp!(t_1, Lineage);
                    Program::FromTree(unique_ptr_Tree::new(&raw mut work), {
                        Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), Program::lineage(program.op_arrow()));
                        t_1.live()
                    })
                };
                let _candidate = rt::guard(&raw mut candidate);
                let mut attempt: i32 = 0;
                'outer: while attempt < (*Self::config(this)).verify_attempts && !Self::stopping(this) {
                    'next: {
                        rt::local!(execution, Execution);
                        Execution::ctor(execution);
                        let _execution_2 = rt::guard(execution);
                        if !Self::Execute(this, Program::source(candidate.op_arrow()), execution, 0) {
                            break 'outer;
                        }
                        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                            &raw mut (*Self::stats(this)).rerun_executions.base,
                            0,
                        );
                        if !Execution::succeeded(execution) {
                            break 'outer;
                        }
                        if !CoverageMap::AllEdgesSet(
                            ScriptRunner::coverage((*this).runner_.op_arrow()),
                            &raw const property,
                        ) {
                            break 'next;
                        }
                        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                            &raw mut (*Self::stats(this)).minimizer_nodes_removed.base,
                            Program::node_count(program.op_arrow())
                                .wrapping_sub(Program::node_count(candidate.op_arrow())),
                        );
                        <shared_ptr<Program>>::__Cr_op_assign_T_ad9e7(&raw mut program, candidate); // a copy: `candidate` is reported below if rejected
                        exec_time_us = (*execution).exec_time_us;
                        edges_hit = CoverageMap::CountCurrentEdges(ScriptRunner::coverage((*this).runner_.op_arrow()));
                        minimized = true;
                        break 'outer;
                    }
                    attempt = attempt.wrapping_add(1);
                }
                if !minimized {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*Self::stats(this)).minimizer_rejected.base,
                        0,
                    );
                    rt::local!(why, JsonObject);
                    JsonObject::ctor(why);
                    let _why_2 = rt::guard(why);
                    JsonObject::Add_i32(
                        why,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"tests".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        minimization.tests,
                    );
                    Self::Capture(
                        this,
                        stage::kMinimize,
                        capture_trigger::kRejected,
                        <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.op_arrow())).origin),
                        program.get(),
                        Program::source(candidate.op_arrow()),
                        why,
                    );
                }
            }
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*minimize_stage).time_us.base,
                Stopwatch::ElapsedUs(&raw const minimize_time),
            );
            if minimized {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*minimize_stage).successes.base,
                    0,
                );
            }
            if (*FuzzConfig::stage_const(Self::config(this), stage::kMinimize)).events {
                rt::local!(event, JsonObject);
                JsonObject::ctor(event);
                let _event_3 = rt::guard(event);
                JsonObject::Add_string_view(
                    JsonObject::Add_i32(
                        JsonObject::Add_i8_ptr(
                            event,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"event".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            c"minimize".as_ptr(),
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"worker".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*this).id_,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"origin".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(program.op_arrow())).origin),
                );
                JsonObject::Add_i32(
                    JsonObject::Add_i32(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"tests".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        minimization.tests,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"accepted".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    minimization.accepted,
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"nodes_before".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    nodes_before,
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"nodes_after".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    Program::node_count(program.op_arrow()),
                );
                JsonObject::Add(
                    JsonObject::Add_bool(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"minimized".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                        minimized,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"time_ms".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    minimization.time_us as f64 / 1000.0,
                );
                Fuzzer::LogEvent((*this).fuzzer_, event);
            }
        }
        // 3. Publish.
        let publish_time = Stopwatch::new();
        let publish_stage = Self::stage(this, stage::kPublish);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*publish_stage).invocations.base, 0);
        vector_BigO::__Cr_op_assign_T_d372b(&raw mut (*program.op_arrow()).edges, &raw const edges);
        (*program.op_arrow()).edges_hit = edges_hit;
        (*program.op_arrow()).exec_time_us = exec_time_us;
        if Corpus::WantsHitEdges(Fuzzer::corpus((*this).fuzzer_)) && !Self::stopping(this) {
            // Every edge the final program reaches in two runs (Fuzzilli's
            // RarityCorpus does the same two executions).
            let mut hit = vector_BigO::new();
            let _hit = rt::guard(&raw mut hit);
            for run in 0..2i32 {
                rt::local!(execution, Execution);
                Execution::ctor(execution);
                let _execution_3 = rt::guard(execution);
                if !Self::Execute(this, Program::source(program.op_arrow()), execution, 0)
                    || !Execution::succeeded(execution)
                {
                    vector_BigO::__Cr_clear_b473f(&raw mut hit);
                    break;
                }
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).rerun_executions.base,
                    0,
                );
                rt::local!(current, vector_BigO);
                CoverageMap::CurrentEdges(current, ScriptRunner::coverage((*this).runner_.op_arrow()));
                let _current = rt::guard(current);
                sort___wrap_iter_u32_ptr(vector_BigO::begin(current), vector_BigO::end(current));
                if run == 0 {
                    vector_BigO::swap(&raw mut hit, current);
                    continue;
                }
                let mut both = vector_BigO::new();
                let _both = rt::guard(&raw mut both);
                set_intersection_8470(
                    vector_BigO::begin(&raw mut hit),
                    vector_BigO::end(&raw mut hit),
                    vector_BigO::begin(current),
                    vector_BigO::end(current),
                    back_inserter::<vector_BigO>(&raw mut both),
                );
                vector_BigO::swap(&raw mut hit, &raw mut both);
            }
            vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*program.op_arrow()).hit_edges, &raw mut hit);
        }
        let mut added = Corpus::Add(Fuzzer::corpus((*this).fuzzer_), <shared_ptr<Program>>::__Cr_new_T_d58d3(program));
        let _added = rt::guard(&raw mut added);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).corpus_added.base,
            0,
        );
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*Self::stats(this)).corpus_nodes.base,
            Program::node_count(program.op_arrow()),
        );
        if !mutator.is_null() {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Component::stats(mutator as *mut Component)).interesting.base,
                0,
            );
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Component::stats(mutator as *mut Component)).new_edges.base,
                vector_BigO::size(&raw const (*added.op_arrow()).edges),
            );
            let a_2 = Self::TargetFeatures(&raw const (*added.op_arrow()).edges);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Component::stats(mutator as *mut Component)).new_targets.base,
                a_2,
            );
        }
        if (*Self::config(this)).save_corpus {
            Fuzzer::SaveCorpusProgram((*this).fuzzer_, added.op_deref());
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*publish_stage).successes.base, 0);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*publish_stage).time_us.base,
            Stopwatch::ElapsedUs(&raw const publish_time),
        );
        rt::local!(event, JsonObject);
        JsonObject::ctor(event);
        let _event_4 = rt::guard(event);
        JsonObject::Add_u32(
            JsonObject::Add_i8_ptr(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"event".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                c"corpus_add".as_ptr(),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"id".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            (*added.op_arrow()).id,
        );
        JsonObject::Add_u32(
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"edges".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                vector_BigO::size(&raw const edges),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"edges_hit".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            edges_hit,
        );
        JsonObject::Add_string_view(
            JsonObject::Add_string_view(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"origin".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(added.op_arrow())).origin),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"detail".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(added.op_arrow())).detail),
        );
        JsonObject::Add_i32(
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"parent".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                (*Program::lineage(added.op_arrow())).parent_id,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"chain".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            (*Program::lineage(added.op_arrow())).chain,
        );
        JsonObject::Add_i32(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"generation".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            (*Program::lineage(added.op_arrow())).generation,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"nodes".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            Program::node_count(added.op_arrow()),
        );
        JsonObject::Add_usize(
            JsonObject::Add_i32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reruns".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                reruns,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dropped_edges".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            dropped,
        );
        JsonObject::Add(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"exec_time_ms".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            exec_time_us as f64 / 1000.0,
        );
        JsonObject::Add_i32(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"worker".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id_,
        );
        if (*Self::config(this)).randomize_d8_flags {
            {
                rt::temp!(t_3, basic_string<i8>);
                JsonObject::Add_string_view(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d8_random_args".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::RandomArgsText(t_3.p(), this);
                        t_3.live()
                    }),
                );
            }
        }
        if minimize {
            JsonObject::Add_i32(
                JsonObject::Add_bool(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"minimized".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    minimized,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_tests".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                minimization.tests,
            );
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_nodes_before".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                minimization.nodes_before,
            );
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_nodes_after".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                minimization.nodes_after,
            );
            JsonObject::Add(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min_time_ms".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                minimization.time_us as f64 / 1000.0,
            );
        }
        JsonObject::Add(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"coverage".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::coverage_fraction(shared),
        );
        Fuzzer::LogEvent((*this).fuzzer_, event);
        core::mem::forget(_added);
        added
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_Commit_Lambda_938 {
    pub shared: *mut SharedCoverage,
    pub this_: *mut Worker,
    pub release: *mut vector_BigO,
}

impl Worker_Commit_Lambda_938 {
    #[inline]
    pub unsafe fn call(this: *const Self, dropped: *const vector_BigO) {
        for edge in rt::values(vector_BigO::begin_const(dropped).__i_, vector_BigO::end_const(dropped).__i_) {
            if !SharedCoverage::RecordFlaky((*this).shared, edge, (*Worker::config((*this).this_)).flaky_threshold) {
                vector_BigO::__Cr_push_back_T_7444b((*this).release, edge);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_Commit_Lambda_1073 {
    pub this_: *mut Worker,
    pub probe_timeout_us: *const usize,
    pub minimize_stage: *mut StageStats,
    pub program: *mut shared_ptr<Program>,
    pub property: *const vector_BigO,
}

impl Worker_Commit_Lambda_1073 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        if Worker::stopping((*this).this_) {
            return false;
        }
        rt::local!(execution, Execution);
        Execution::ctor(execution);
        let _execution = rt::guard(execution);
        if !Worker::Execute((*this).this_, candidate, execution, *(*this).probe_timeout_us) {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*(*this).minimize_stage).executions.base,
            0,
        );
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*(*this).minimize_stage).exec_time_us.base,
            (*execution).exec_time_us,
        );
        if (*execution).outcome == outcome::kTimedOut {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*(*this).minimize_stage).timeouts.base,
                0,
            );
            {
                rt::temp!(t_1, JsonObject);
                Worker::Capture(
                    (*this).this_,
                    stage::kMinimize,
                    capture_trigger::kTimeout,
                    <basic_string<i8>>::to_string_view(
                        &raw const (*Program::lineage((*(*this).program).op_arrow())).origin,
                    ),
                    (*(*this).program).get(),
                    candidate,
                    {
                        JsonObject::ctor(t_1.p());
                        t_1.live()
                    },
                );
            }
        }
        if Execution::crashed(execution) {
            Worker::HarvestCrash(
                (*this).this_,
                candidate,
                execution,
                Program::lineage((*(*this).program).op_arrow()),
                c"minimizer probe".as_ptr(),
            );
            return false;
        }
        Execution::succeeded(execution)
            && CoverageMap::AllEdgesSet(ScriptRunner::coverage((*(*this).this_).runner_.op_arrow()), (*this).property)
    }
}

impl Worker {
    // --- crashes ----------------------------------------------------------

    /// Replays the last `count` programs of `history` in a fresh target, then
    /// `source`. Returns true if `source` then crashes (its execution is left
    /// in *execution). A history program that itself crashes or hangs resets
    /// the state being rebuilt, so the replay cannot answer the question then.
    #[inline]
    pub unsafe fn ReplayCrash(
        this: *mut Self,
        history: *const vector_string,
        count: usize,
        source: *const basic_string<i8>,
        execution: *mut Execution,
    ) -> bool {
        ReprlChild::Kill(ScriptRunner::child((*this).runner_.op_arrow()));
        let mut i = vector_string::size(history).wrapping_sub(count);
        while i < vector_string::size(history) {
            {
                rt::local!(e, Execution);
                Execution::ctor(e);
                let _e = rt::guard(e);
                if Self::stopping(this) || !Self::Execute(this, vector_string::op_index_const(history, i), e, 0) {
                    return false;
                }
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).crash_replay_executions.base,
                    0,
                );
                if Execution::crashed(e) || Execution::timed_out(e) {
                    return false;
                }
            }
            i = i.wrapping_add(1);
        }
        if Self::stopping(this) || !Self::Execute(this, source, execution, 0) {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).crash_replay_executions.base,
            0,
        );
        Execution::crashed(execution)
    }

    /// The path of the files of a saved crash, without the extension.
    #[inline]
    pub unsafe fn CrashBase(ret: *mut basic_string<i8>, this: *const Self, signal: i32, hash: usize) {
        StringPrintf(
            ret,
            c"%s/crashes/crash_sig%d_%016llx".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*Self::config(this)).out_dir),
                signal,
                hash as u64
            ),
        );
    }

    /// The target of this worker as it runs now, with its random flags.
    #[inline]
    pub unsafe fn CurrentTarget(ret: *mut TargetOptions, this: *const Self) {
        TargetOptions::redline_ctor_TargetOptions_ref_5ac21(ret, &raw const (*Self::config(this)).target);
        let _target = rt::guard(ret);
        {
            rt::temp!(t_1, vector_string);
            ReprlChild::CurrentArgs(t_1.p(), ScriptRunner::child((*this).runner_.op_arrow()));
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*ret).args, t_1.live());
        }
        <__Cr_function_703b7<*mut vector_string>>::__Cr_op_assign_mutrtcvoid_397bd(
            &raw mut (*ret).random_args,
            std::ptr::null_mut::<rt::c_void>(),
        );
        core::mem::forget(_target);
    }

    /// The random flags of the current target, separated by spaces.
    #[inline]
    pub unsafe fn RandomArgsText(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _text = rt::guard(ret);
        let range_1 = ReprlChild::random_args(ScriptRunner::child((*this).runner_.op_arrow()));
        for arg in rt::each(vector_string::begin_const(range_1).__i_, vector_string::end_const(range_1).__i_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    if <basic_string<i8>>::__Cr_empty_const_672c8(ret) { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
                    arg,
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
        core::mem::forget(_text);
    }
}

/// Everything learned about one crash, for the report and the event log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_CrashInfo {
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

impl rt::Destroy for Worker_CrashInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worker_CrashInfo) { Worker_CrashInfo::dtor(this) }
}

impl Worker_CrashInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CrashSignature::ctor(&raw mut (*this).signature);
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
        AmplifyResult::ctor(&raw mut (*this).amplify);
        <basic_string<i8>>::ctor(&raw mut (*this).bundle_path);
        <basic_string<i8>>::ctor(&raw mut (*this).bundle_note);
        (*this).bundle_runs = 0;
        (*this).bundle_hits = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).bundle_note);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).bundle_path);
        AmplifyResult::dtor(&raw mut (*this).amplify);
        CrashSignature::dtor(&raw mut (*this).signature);
    }

    #[inline]
    pub unsafe fn reproducible(this: *const Self) -> bool { (*this).reproduced > 0 }
}

impl Worker {
    /// The amplify lines of the crash report (read by the uploader).
    /// `amplified_program` names the file of the changed program, if any.
    #[inline]
    pub unsafe fn AmplifyReportLines(
        ret: *mut basic_string<i8>,
        info: *const Worker_CrashInfo,
        amplified_program: *const basic_string<i8>,
    ) {
        if !(*info).amplify_ran {
            <basic_string<i8>>::ctor_0(ret, c"amplified: skipped\n".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(ret, c"amplified: %s\namplified_args: %s\namplified_rate: %d/%d\namplify_processes: %d\namplify_time_sec: %.0f\namplify_note: %s\n%s".as_ptr(), rt::va!(if (*info).amplify.amplified { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*info).amplify.amplified { <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).amplify.args) } else { rt::EMPTY.as_ptr() }, (*info).amplify.hits, (*info).amplify.processes, (*info).amplify.total_processes, (*info).amplify.time_sec, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).amplify.note), if <basic_string<i8>>::__Cr_empty_const_672c8(amplified_program) { rt::EMPTY.as_ptr() } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_1.p(), {
                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"amplified_program: ".as_ptr(), amplified_program);
                    t_2.live()
                }, c"\n".as_ptr());
                <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live())
            }));
        }
    }

    /// The bundle lines of the crash report (read by the uploader).
    /// `bundle_rate` gives the plain d8 runs of NAME.bundle.js that crashed
    /// with the same signature.
    #[inline]
    pub unsafe fn BundleReportLines(ret: *mut basic_string<i8>, info: *const Worker_CrashInfo) {
        if !(*info).state_dependent {
            <basic_string<i8>>::ctor_0(ret, c"bundle: skipped\n".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*info).bundle_path) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    c"bundle: no\nbundle_note: ".as_ptr(),
                    &raw const (*info).bundle_note,
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"\n".as_ptr());
            }
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                ret,
                c"bundle: %s\nbundle_rate: %d/%d\nbundle_note: %s\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        BaseName(t_2.p(), &raw const (*info).bundle_path);
                        t_2.live()
                    }),
                    (*info).bundle_hits,
                    (*info).bundle_runs,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).bundle_note)
                ),
            );
        }
    }

    /// The time that a plain d8 process needs to start and to stop, in addition
    /// to the time of its scripts.
    pub const kBundleStartupUs: usize = 10_000_000;

    /// Writes BASE.bundle.js for a state-dependent crash: one part for each
    /// program of `history`, then one part for `source`. `d8 --bundle-reprl`
    /// runs each part in the same way as the REPRL loop runs one program. Thus
    /// ClusterFuzz can reproduce the crash from this one file. Then the bundle
    /// runs in up to crash_bundle_runs plain d8 processes, and the runs that
    /// crash with the signature of the crash are counted.
    #[inline]
    pub unsafe fn WriteReprlBundle(
        this: *mut Self,
        history: *const vector_string,
        source: *const basic_string<i8>,
        base: *const basic_string<i8>,
        info: *mut Worker_CrashInfo,
    ) {
        let mut scripts = vector_string::new();
        let _scripts = rt::guard(&raw mut scripts);
        vector_string::__Cr_reserve_usize_4df19(&raw mut scripts, vector_string::size(history).wrapping_add(1));
        for program in rt::each(vector_string::begin_const(history).__i_, vector_string::end_const(history).__i_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Self::ScriptFor(t_1.p(), this, program);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut scripts, t_1.live());
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            Self::ScriptFor(t_2.p(), this, source);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut scripts, t_2.live());
        }
        rt::local!(target, TargetOptions);
        Self::CurrentTarget(target, this);
        let _target = rt::guard(target);
        let mut path = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(&raw mut path, base, c".bundle.js".as_ptr());
        let _path = rt::guard(&raw mut path);
        rt::local!(signature, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(signature, &raw const (*info).signature.text);
        let _signature = rt::guard(signature);
        replace(
            <basic_string<i8>>::__Cr_begin_97e26(signature),
            <basic_string<i8>>::end(signature),
            &(b'\n' as i8),
            &(b' ' as i8),
        );
        rt::local!(header, basic_string<i8>);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            StringPrintf(header, c"// redline state-dependent crash: %zu program(s), then the crash program\n// signature: %s\n// run: %s --bundle-reprl %s\n".as_ptr(), rt::va!(vector_string::size(history), <basic_string<i8>>::__Cr_c_str_const_e0295(signature), <basic_string<i8>>::__Cr_c_str_const_e0295({
                TargetOptions::CommandLine(t_3.p(), target);
                t_3.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                BaseName(t_4.p(), &raw const path);
                t_4.live()
            })));
        }
        let _header = rt::guard(header);
        rt::local!(bundle, basic_string<i8>);
        <basic_string<i8>>::ctor(bundle);
        let _bundle = rt::guard(bundle);
        if !MakeReprlBundle(header, &raw const scripts, bundle) {
            <basic_string<i8>>::op_assign_i8_ptr(
                &raw mut (*info).bundle_note,
                c"a program contains the bundle marker".as_ptr(),
            );
            return;
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !WriteStringToFile(&raw const path, <basic_string<i8>>::to_string_view(bundle), error) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*info).bundle_note, error);
            return;
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*info).bundle_path, &raw const path);
        rt::local!(args, vector_string);
        vector_string::__Cr_ctor_vector_string_ref_80f08(args, &raw const (*target).args);
        let _args = rt::guard(args);
        {
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_5.p(), c"--bundle-reprl".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_push_back_string_ref_206d1(args, t_5.live());
        }
        vector_string::__Cr_push_back_string_ref_ccded(args, &raw const path);
        rt::local!(env, vector_pair_string_string);
        TargetOptions::PlainEnvironment(env, target);
        let _env = rt::guard(env);
        let timeout_us = (*Self::config(this))
            .target
            .timeout_us
            .wrapping_mul(vector_string::size(&raw const scripts))
            .wrapping_add(Self::kBundleStartupUs);
        let budget_us: usize = rt::f64_to_usize((*Self::config(this)).crash_history_budget_sec * 1e6);
        let clock = Stopwatch::new();
        while (*info).bundle_runs < (*Self::config(this)).crash_bundle_runs && !Self::stopping(this) {
            if Stopwatch::ElapsedUs(&raw const clock) > budget_us {
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*info).bundle_note, c"time budget used up".as_ptr());
                break;
            }
            rt::local!(run, ProcessResult);
            RunProcess(run, &raw const (*target).executable, args, env, timeout_us, 256 * 1024);
            let _run = rt::guard(run);
            if !(*run).started {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_6.p(),
                        c"cannot start d8: ".as_ptr(),
                        &raw const (*run).error,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*info).bundle_note, t_6.live());
                }
                break;
            }
            (*info).bundle_runs = (*info).bundle_runs.wrapping_add(1);
            if {
                rt::temp!(t_7, CrashSignature);
                !(*run).timed_out
                    && CrashSignature::op_eq(
                        {
                            CrashSignature::FromOutput(
                                t_7.p(),
                                (*run).signal,
                                (*run).exit_code,
                                &raw const (*run).stderr_text,
                            );
                            t_7.live()
                        },
                        &raw const (*info).signature,
                    )
            } {
                (*info).bundle_hits = (*info).bundle_hits.wrapping_add(1);
            }
        }
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*Self::stats(this)).bundle_processes.base,
            (*info).bundle_runs as usize,
        );
        if (*info).bundle_hits > 0 {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).crashes_bundled.base,
                0,
            );
        }
    }

    /// The test budget of a minimization that keeps only fragile features.
    pub const kFragileMinimizerTests: i32 = 60;

    /// The features that the minimizer must keep. By default, all new features
    /// of the program. With --minimize-code-edges, only the new code edges, the
    /// new builtins edges and the target features. Optimized code features and
    /// hit count buckets change with most edits of a program. A minimization
    /// that keeps them spends its budget and removes little. If the program has
    /// none of the stable features, the property is all its new features,
    /// `*fragile_only` is true, and the budget is small.
    #[inline]
    pub unsafe fn MinimizationProperty(
        ret: *mut vector_BigO,
        this: *const Self,
        edges: *const vector_BigO,
        fragile_only: *mut bool,
    ) {
        *fragile_only = false;
        let weights = (*(*this).fuzzer_).feature_weights_.get() as *const FeatureWeights;
        let coverage = ScriptRunner::coverage((*this).runner_.op_arrow()) as *const CoverageMap;
        if !(*Self::config(this)).minimize_code_edges {
            vector_BigO::__Cr_ctor_T_b7b0f(ret, edges);
            return;
        }
        let mut robust = vector_BigO::new();
        let _robust = rt::guard(&raw mut robust);
        for feature in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            let kind = CoverageMap::KindOf(coverage, feature);
            if kind == coverage_map_feature_kind::kCode
                || kind == coverage_map_feature_kind::kBuiltins
                || (!weights.is_null() && FeatureWeights::IsTarget(weights, feature))
            {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut robust, feature);
            }
        }
        if vector_BigO::empty(&raw const robust) {
            *fragile_only = true;
            vector_BigO::__Cr_ctor_T_b7b0f(ret, edges);
            return;
        }
        *ret = vector_BigO::__Cr_new_T_8c437(&raw mut robust);
    }

    /// With --harvest-crashes, a crash of a minimizer probe or of a
    /// determinism rerun counts like a crash of the mutate stage. These stages
    /// run most of the executions, and their programs are close relatives of
    /// the programs that reached new coverage.
    #[inline]
    pub unsafe fn HarvestCrash(
        this: *mut Self,
        source: *const basic_string<i8>,
        execution: *const Execution,
        parent: *const Lineage,
        detail: *const i8,
    ) {
        if !(*Self::config(this)).harvest_crashes {
            return;
        }
        rt::local!(lineage, Lineage);
        Lineage::redline_ctor_Lineage_ref_fa2f5(lineage, parent);
        let _lineage = rt::guard(lineage);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*lineage).detail, detail);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        let mut program: shared_ptr<Program> = {
            rt::temp!(t_1, Lineage);
            Program::Parse(
                <basic_string<i8>>::to_string_view(source),
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_1.p(), lineage);
                    t_1.live()
                },
                error,
            )
        };
        let _program = rt::guard(&raw mut program);
        if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<Program>(program, std::ptr::null_mut::<rt::c_void>()) {
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Self::stats(this)).harvested_crashes.base,
            0,
        );
        Self::ProcessCrash(this, source, program.op_deref(), execution, lineage);
    }

    #[inline]
    pub unsafe fn ProcessCrash(
        this: *mut Self,
        source: *const basic_string<i8>,
        program: *const Program,
        execution: *const Execution,
        lineage: *const Lineage,
    ) {
        rt::local!(pin_, FlagPin);
        FlagPin::ctor(pin_, ScriptRunner::child((*this).runner_.op_arrow()));
        let _pin = rt::guard(pin_);
        let shared = &raw mut (*(*this).fuzzer_).coverage_;
        let unique = SharedCoverage::ClaimNewCrashEdges(
            shared,
            CoverageMap::bitmap(ScriptRunner::coverage((*this).runner_.op_arrow())),
        );
        let hash = Program::HashSource(<basic_string<i8>>::to_string_view(source));
        // The crash's edges, for a seed strategy that wants them (taken now:
        // the reruns below overwrite the coverage map).
        let mut crash_edges = rt::room!(vector_BigO);
        if Corpus::WantsHitEdges(Fuzzer::corpus((*this).fuzzer_)) {
            CoverageMap::CurrentEdges(&raw mut crash_edges, ScriptRunner::coverage((*this).runner_.op_arrow()));
        } else {
            crash_edges = vector_BigO::new();
        }
        let _crash_edges = rt::guard(&raw mut crash_edges);
        rt::local!(info, Worker_CrashInfo);
        Worker_CrashInfo::ctor(info);
        let _info = rt::guard(info);
        {
            rt::temp!(t_1, CrashSignature);
            CrashSignature::FromExecution(t_1.p(), execution);
            CrashSignature::redline_op_assign_CrashSignature_ref_144c6(&raw mut (*info).signature, t_1.live());
        }
        // Executions of this target before the crashing one, and those programs
        // (Execute() appended the crasher itself; drop it).
        (*info).child_age =
            ReprlChild::execs_since_spawn(ScriptRunner::child((*this).runner_.op_arrow())).wrapping_sub(1).max(0);
        rt::local!(history, vector_string);
        vector_string::ctor_8951(
            history,
            __Cr_deque_04573::<basic_string<i8>>::__Cr_begin_a401d::<21>(&raw mut (*this).history_),
            __Cr_deque_04573::<basic_string<i8>>::__Cr_end_062c3::<21>(&raw mut (*this).history_),
        );
        let _history = rt::guard(history);
        if !vector_string::empty(history) {
            vector_string::__Cr_pop_back_d0901(history);
        }
        (*info).history_available = vector_string::size(history);
        let decision = Fuzzer::RegisterCrash((*this).fuzzer_, hash, &raw const (*info).signature);
        if unique {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).unique_crashes.base,
                0,
            );
        } else {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).duplicate_crashes.base,
                0,
            );
        }
        Log(
            log_level::kInfo,
            kLog.p() as *const i8,
            c"worker %d: crash #%d of signature \"%s\" (%s, %s)".as_ptr(),
            rt::va!(
                (*this).id_,
                decision.signature_count,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).signature.text),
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
                rt::local!(again, Execution);
                Execution::ctor(again);
                let _again = rt::guard(again);
                if !Self::Execute(this, source, again, 0) {
                    break 'outer;
                }
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).rerun_executions.base,
                    0,
                );
                exec_time_us = exec_time_us.max((*again).exec_time_us);
                if !Execution::crashed(again) {
                    break 'next;
                }
                (*info).reproduced = (*info).reproduced.wrapping_add(1);
                if {
                    rt::temp!(t_2, CrashSignature);
                    CrashSignature::FromExecution(t_2.p(), again);
                    CrashSignature::op_eq(t_2.live(), &raw const (*info).signature)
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
        if Worker_CrashInfo::reproducible(info) {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Self::stats(this)).crashes_reproduced.base,
                0,
            );
            if !vector_BigO::empty(&raw const crash_edges) {
                Corpus::RecordCrashEdges(Fuzzer::corpus((*this).fuzzer_), &raw const crash_edges);
            }
        }
        // 2. If not: does it reproduce behind the programs the same target ran
        //    before it? If so, the shortest suffix of that history that still
        //    reproduces it is determined by binary search (every probe replays
        //    the suffix in a fresh target). Only worth doing for crashes that
        //    are saved, within the time budget.
        let replay_start_us = MonotonicNowUs();
        let replay_budget_us: usize = rt::f64_to_usize((*Self::config(this)).crash_history_budget_sec * 1e6);
        let over_budget = Worker_ProcessCrash_Lambda_1544 {
            replay_start_us: &raw const replay_start_us,
            replay_budget_us: &raw const replay_budget_us,
        };
        if !Worker_CrashInfo::reproducible(info)
            && decision.save
            && !vector_string::empty(history)
            && replay_budget_us > 0
            && !Self::stopping(this)
        {
            (*info).replayed = true;
            let replay_execs_before = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*Self::stats(this)).crash_replay_executions.base.base,
                memory_order_seq_cst,
            );
            rt::local!(e, Execution);
            Execution::ctor(e);
            let _e = rt::guard(e);
            if Self::ReplayCrash(this, history, vector_string::size(history), source, e) {
                (*info).state_dependent = true;
                let mut low: usize = 0; // known not to reproduce (fresh target)
                let mut high = vector_string::size(history); // known to reproduce
                while high.wrapping_sub(low) > 1
                    && !Worker_ProcessCrash_Lambda_1544::call(&raw const over_budget)
                    && !Self::stopping(this)
                {
                    let mid = low.wrapping_add(high.wrapping_sub(low) / 2);
                    if Self::ReplayCrash(this, history, mid, source, e) {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                (*info).history_needed = high;
                vector_string::erase___wrap_iter_const_string_ptr___wrap_iter_const_(
                    history,
                    __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::begin(history)),
                    __wrap_iter::<*const basic_string<i8>>::new_T_56(
                        vector_string::end(history).__Cr_op_sub_isize_const_d33c5(high as isize),
                    ),
                );
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).crashes_state_dependent.base,
                    0,
                );
            }
            (*info).replay_executions = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*Self::stats(this)).crash_replay_executions.base.base,
                memory_order_seq_cst,
            )
            .wrapping_sub(replay_execs_before);
        }
        // 2a. A state-dependent crash also gets a one-file reproducer: a d8
        //     bundle of the needed history and the crash program. A plain d8
        //     with --bundle-reprl runs it like the REPRL loop (DESIGN.md 5.8).
        if (*info).state_dependent && !Self::stopping(this) {
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::CrashBase(t_3.p(), this, (*execution).signal, hash);
                Self::WriteReprlBundle(this, history, source, t_3.live(), info);
            }
        }
        // 2b. If it does not reproduce alone: the amplify step searches for a
        //     plain d8 command line (extra flags, --stress-runs) that
        //     reproduces the program alone, reliably (DESIGN.md 5.8). This
        //     also runs for state-dependent crashes: an earlier program may
        //     have switched on a feature (for example the CPU profiler) that
        //     a flag can switch on as well. Once per signature.
        if !Worker_CrashInfo::reproducible(info)
            && decision.save
            && !Self::stopping(this)
            && Fuzzer::ClaimAmplify((*this).fuzzer_, &raw const (*info).signature)
        {
            rt::local!(request, AmplifyRequest);
            AmplifyRequest::ctor(request);
            let _request = rt::guard(request);
            {
                rt::temp!(t_4, TargetOptions);
                Self::CurrentTarget(t_4.p(), this);
                TargetOptions::redline_op_assign_TargetOptions_ref_ead44(&raw mut (*request).target, t_4.live());
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*request).program, source);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                &raw mut (*request).prelude,
                &raw const (*Self::config(this)).prelude,
            );
            {
                rt::temp!(t_5, basic_string<i8>);
                StringPrintf(
                    t_5.p(),
                    c"%s/crashes/amplify_%016llx.js".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*Self::config(this)).out_dir),
                        hash as u64
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*request).script_path, t_5.live());
            }
            CrashSignature::redline_op_assign_CrashSignature_ref_f3b61(
                &raw mut (*request).signature,
                &raw const (*info).signature,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                &raw mut (*request).stderr_text,
                &raw const (*execution).stderr_output,
            );
            (*request).exec_time_us = exec_time_us;
            __Cr_function_7c2b3::<bool>::__Cr_op_assign_Lambda_void_Lambda_ref_675_6ae94(
                &raw mut (*request).stopping,
                &mut Worker_ProcessCrash_Lambda_1600 { this_: this },
            );
            {
                rt::temp!(t_6, AmplifyResult);
                let this_7 = (*(*this).fuzzer_).amplifier_.op_arrow();
                ((**(this_7 as *const *const AmplifyStrategy_vtable)).Amplify)(
                    t_6.p(),
                    this_7,
                    request,
                    &raw mut (*this).rng_,
                );
                AmplifyResult::op_assign(&raw mut (*info).amplify, t_6.live());
            }
            (*info).amplify_ran = true;
            remove(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*request).script_path));
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Self::stats(this)).amplify_processes.base,
                (*info).amplify.total_processes as usize,
            );
            if (*info).amplify.amplified {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Self::stats(this)).crashes_amplified.base,
                    0,
                );
            }
            Log(
                log_level::kInfo,
                kLog.p() as *const i8,
                c"worker %d: signature \"%s\" %s (%d/%d with \"%s\")".as_ptr(),
                rt::va!(
                    (*this).id_,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).signature.text),
                    if (*info).amplify.amplified { c"amplified".as_ptr() } else { c"not amplified".as_ptr() },
                    (*info).amplify.hits,
                    (*info).amplify.processes,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).amplify.args)
                ),
            );
        }
        // 3. Minimization, against the same signature so that the reduction
        //    cannot wander off into a different bug. Crashes are rare, so they
        //    get their own, larger budget.
        rt::local!(final_source, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(final_source, source);
        let _final_source = rt::guard(final_source);
        if Worker_CrashInfo::reproducible(info)
            && (*Self::config(this)).minimize_crashes
            && decision.minimize
            && !Self::stopping(this)
        {
            let mut work = Program::CopyTree(program);
            let _work = rt::guard(&raw mut work);
            let probe_timeout_us = Self::ProbeTimeout(this, exec_time_us);
            let wanted = &raw const (*info).signature;
            rt::local!(oracle, __Cr_function_8eaa9<*const basic_string<i8>>);
            <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_ctor_Lambda_void_Lambda_647_e0ecc(
                oracle,
                Worker_ProcessCrash_Lambda_1625 { this_: this, probe_timeout_us: &raw const probe_timeout_us, wanted },
            );
            let _oracle = rt::guard(oracle);
            let budget = MinimizerOptions::ForProgram(&raw const (*Self::config(this)).crash_minimizer, exec_time_us);
            (*info).minimization =
                Fuzzer::Minimize((*this).fuzzer_, work.get(), oracle, Self::probe_checker(this), &raw const budget);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Self::stats(this)).minimizer_tests.base,
                (*info).minimization.tests as usize,
            );
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*Self::stats(this)).minimizer_time_us.base,
                (*info).minimization.time_us,
            );
            if (*info).minimization.accepted > 0 {
                rt::local!(candidate, basic_string<i8>);
                Print(candidate, Tree::root(work.op_arrow()) as *const Node, &PrintOptions::new());
                let _candidate = rt::guard(candidate);
                let mut attempt: i32 = 0;
                'outer: while attempt < (*Self::config(this)).verify_attempts && !Self::stopping(this) {
                    'next: {
                        rt::local!(e, Execution);
                        Execution::ctor(e);
                        let _e_2 = rt::guard(e);
                        if !Self::Execute(this, candidate, e, 0) {
                            break 'outer;
                        }
                        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                            &raw mut (*Self::stats(this)).rerun_executions.base,
                            0,
                        );
                        if {
                            rt::temp!(t_8, CrashSignature);
                            !Execution::crashed(e)
                                || CrashSignature::op_ne(
                                    {
                                        CrashSignature::FromExecution(t_8.p(), e);
                                        t_8.live()
                                    },
                                    wanted,
                                )
                        } {
                            break 'next;
                        }
                        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(final_source, candidate);
                        (*info).minimized = true;
                        break 'outer;
                    }
                    attempt = attempt.wrapping_add(1);
                }
                if !(*info).minimized {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*Self::stats(this)).minimizer_rejected.base,
                        0,
                    );
                }
            }
        }
        // 4. Store.
        rt::local!(path, basic_string<i8>);
        <basic_string<i8>>::ctor(path);
        let _path = rt::guard(path);
        if decision.save {
            {
                rt::temp!(t_9, basic_string<i8>);
                Self::SaveCrash(t_9.p(), this, source, final_source, execution, lineage, info, unique, hash, history);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(path, t_9.live());
            }
        }
        Fuzzer::RecordCrashOutcome(
            (*this).fuzzer_,
            &raw const (*info).signature,
            decision.save,
            (*info).minimized,
            Worker_CrashInfo::reproducible(info) || (*info).state_dependent,
            path,
        );
        rt::local!(event, JsonObject);
        JsonObject::ctor(event);
        let _event = rt::guard(event);
        {
            rt::temp!(t_10, basic_string<i8>);
            JsonObject::Add_string_view(
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"event".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"crash".as_ptr(),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"hash".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    StringPrintf(t_10.p(), c"%016llx".as_ptr(), rt::va!(hash as u64));
                    t_10.live()
                }),
            );
        }
        JsonObject::Add_string_view(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"signature".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            <basic_string<i8>>::to_string_view(&raw const (*info).signature.text),
        );
        {
            rt::temp!(t_11, basic_string<i8>);
            JsonObject::Add_string_view(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"signature_hash".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    StringPrintf(t_11.p(), c"%016llx".as_ptr(), rt::va!((*info).signature.hash as u64));
                    t_11.live()
                }),
            );
        }
        JsonObject::Add_i32(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"signature_count".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            decision.signature_count,
        );
        JsonObject::Add_bool(
            JsonObject::Add_bool(
                JsonObject::Add_i32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"signal".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    (*execution).signal,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unique_edges".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                unique,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"saved".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            decision.save,
        );
        JsonObject::Add_i32(
            JsonObject::Add_bool(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reproducible".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                Worker_CrashInfo::reproducible(info),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reruns".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*info).reruns,
        );
        JsonObject::Add_i32(
            JsonObject::Add_i32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reproduced".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                (*info).reproduced,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"same_signature".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            (*info).same_signature,
        );
        JsonObject::Add_bool(
            JsonObject::Add_i32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"child_age".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                (*info).child_age,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"replayed".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            (*info).replayed,
        );
        JsonObject::Add_bool(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"state_dependent".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*info).state_dependent,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"history_needed".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            (*info).history_needed,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"history_available".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*info).history_available,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"replay_executions".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            (*info).replay_executions,
        );
        JsonObject::Add_i32(
            JsonObject::Add_bool(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"minimized".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                (*info).minimized,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_tests".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.tests,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_nodes_before".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.nodes_before,
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"min_nodes_after".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            (*info).minimization.nodes_after,
        );
        JsonObject::Add_i8_ptr(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"amplify".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            if (*info).amplify_ran {
                if (*info).amplify.amplified { c"yes".as_ptr() } else { c"no".as_ptr() }
            } else {
                c"skipped".as_ptr()
            },
        );
        if (*info).state_dependent {
            JsonObject::Add_i32(
                JsonObject::Add_i32(
                    JsonObject::Add_string_view(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"bundle".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        <basic_string<i8>>::to_string_view(&raw const (*info).bundle_path),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"bundle_runs".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    (*info).bundle_runs,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"bundle_hits".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                (*info).bundle_hits,
            );
        }
        if (*info).amplify_ran {
            JsonObject::Add_string_view(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"amplified_args".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*info).amplify.args),
            );
            JsonObject::Add_i32(
                JsonObject::Add_i32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"amplified_hits".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                    (*info).amplify.hits,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"amplified_processes".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                (*info).amplify.processes,
            );
            JsonObject::Add_i32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"amplify_processes".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                (*info).amplify.total_processes,
            );
            JsonObject::Add_string_view(
                JsonObject::Add(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"amplify_time_sec".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    },
                    (*info).amplify.time_sec,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"amplify_note".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*info).amplify.note),
            );
        }
        JsonObject::Add_u32(
            JsonObject::Add_string_view(
                JsonObject::Add_string_view(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"origin".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view(&raw const (*lineage).origin),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"detail".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*lineage).detail),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"parent".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*lineage).parent_id,
        );
        JsonObject::Add_i32(
            JsonObject::Add_string_view(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"path".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(path),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"worker".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            (*this).id_,
        );
        if (*Self::config(this)).randomize_d8_flags {
            {
                rt::temp!(t_12, basic_string<i8>);
                JsonObject::Add_string_view(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d8_random_args".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        Self::RandomArgsText(t_12.p(), this);
                        t_12.live()
                    }),
                );
            }
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            JsonObject::Add_string_view(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stderr".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    Self::FirstLines(t_13.p(), &raw const (*execution).stderr_output);
                    t_13.live()
                }),
            );
        }
        Fuzzer::LogEvent((*this).fuzzer_, event);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_ProcessCrash_Lambda_1544 {
    pub replay_start_us: *const usize,
    pub replay_budget_us: *const usize,
}

impl Worker_ProcessCrash_Lambda_1544 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        MonotonicNowUs().wrapping_sub(*(*this).replay_start_us) > *(*this).replay_budget_us
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_ProcessCrash_Lambda_1600 {
    pub this_: *mut Worker,
}

impl Worker_ProcessCrash_Lambda_1600 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { Worker::stopping((*this).this_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worker_ProcessCrash_Lambda_1625 {
    pub this_: *mut Worker,
    pub probe_timeout_us: *const usize,
    pub wanted: *const CrashSignature,
}

impl Worker_ProcessCrash_Lambda_1625 {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *const basic_string<i8>) -> bool {
        if Worker::stopping((*this).this_) {
            return false;
        }
        rt::local!(e, Execution);
        Execution::ctor(e);
        let _e = rt::guard(e);
        if !Worker::Execute((*this).this_, candidate, e, *(*this).probe_timeout_us) || !Execution::crashed(e) {
            return false;
        }
        {
            rt::temp!(t_1, CrashSignature);
            CrashSignature::FromExecution(t_1.p(), e);
            CrashSignature::op_eq(t_1.live(), (*this).wanted)
        }
    }
}

impl Worker {
    /// Writes NAME.js (the minimized program, or the original), NAME.orig.js
    /// (if minimized), NAME.txt (the report) and NAME.history/NNN.js (the
    /// programs a state-dependent crash needs first). Returns the .js path.
    #[inline]
    pub unsafe fn SaveCrash(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        source: *const basic_string<i8>,
        final_source: *const basic_string<i8>,
        execution: *const Execution,
        lineage: *const Lineage,
        info: *const Worker_CrashInfo,
        unique: bool,
        hash: usize,
        history: *const vector_string,
    ) {
        let mut base = rt::room!(basic_string<i8>);
        Self::CrashBase(&raw mut base, this, (*execution).signal, hash);
        let _base = rt::guard(&raw mut base);
        rt::local!(status, basic_string<i8>);
        <basic_string<i8>>::ctor(status);
        let _status = rt::guard(status);
        if Worker_CrashInfo::reproducible(info) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"reproducible (%d/%d fresh-target runs crashed)".as_ptr(),
                    rt::va!((*info).reproduced, (*info).reruns),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(status, t_1.live());
            }
        } else if (*info).state_dependent {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(t_2.p(), c"STATE-DEPENDENT: does not crash alone, crashes after the %zu program(s) in %s.history/ ran in the same d8 (replay them in order first)".as_ptr(), rt::va!((*info).history_needed, <basic_string<i8>>::__Cr_c_str_const_e0295({
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_3.p(), &raw const base, <basic_string<i8>>::rfind(&raw const base, b'/' as i8, usize::MAX).wrapping_add(1), usize::MAX);
                    t_3.live()
                })));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(status, t_2.live());
            }
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*info).bundle_path) {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    StringPrintf(
                        t_4.p(),
                        c", or run %s with d8 --bundle-reprl (%d/%d plain d8 runs crashed)".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                BaseName(t_5.p(), &raw const (*info).bundle_path);
                                t_5.live()
                            }),
                            (*info).bundle_hits,
                            (*info).bundle_runs
                        ),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(status, t_4.live());
                }
            }
        } else if (*info).amplify.amplified {
            {
                rt::temp!(t_6, basic_string<i8>);
                StringPrintf(t_6.p(), c"AMPLIFIED: not reproduced in %d fresh-target runs, but %d/%d plain d8 processes crashed with the extra flags: %s".as_ptr(), rt::va!((*info).reruns, (*info).amplify.hits, (*info).amplify.processes, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).amplify.args)));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(status, t_6.live());
            }
        } else {
            {
                rt::temp!(t_7, basic_string<i8>);
                StringPrintf(
                    t_7.p(),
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
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(status, t_7.live());
            }
        }
        rt::local!(header, basic_string<i8>);
        {
            rt::temp!(t_9, TargetOptions);
            rt::temp!(t_8, basic_string<i8>);
            StringPrintf(header, c"// redline crash: signal %d, %s\n// signature: %s\n// %s, worker %d (target had run %d programs), origin %s (%s), parent #%u, generation %d\n// d8 %s\n".as_ptr(), rt::va!((*execution).signal, if (*info).minimized { c"minimized".as_ptr() } else { c"not minimized".as_ptr() }, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).signature.text), <basic_string<i8>>::__Cr_c_str_const_e0295(status), (*this).id_, (*info).child_age, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*lineage).origin), <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*lineage).detail), (*lineage).parent_id, (*lineage).generation, <basic_string<i8>>::__Cr_c_str_const_e0295({
                TargetOptions::CommandLine(t_8.p(), {
                    Self::CurrentTarget(t_9.p(), this);
                    t_9.live()
                });
                t_8.live()
            })));
        }
        let _header = rt::guard(header);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, &raw const base, c".js".as_ptr());
        let _path = rt::guard(ret);
        if {
            rt::temp!(t_10, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_10.p(), header, final_source);
            !WriteStringToFile(ret, <basic_string<i8>>::to_string_view(t_10.live()), error)
        } {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
        }
        if (*info).minimized {
            {
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_11.p(),
                    &raw const base,
                    c".orig.js".as_ptr(),
                );
                WriteStringToFile(
                    t_11.live(),
                    <basic_string<i8>>::to_string_view({
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_12.p(), header, source);
                        t_12.live()
                    }),
                    error,
                );
            }
        }
        // The program the amplified flags reproduce, if the amplify step
        // changed it (wrapped in try/catch).
        rt::local!(amplified_program, basic_string<i8>);
        <basic_string<i8>>::ctor(amplified_program);
        let _amplified_program = rt::guard(amplified_program);
        if (*info).amplify.amplified && !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*info).amplify.program)
        {
            {
                rt::temp!(t_14, basic_string<i8>);
                rt::temp!(t_13, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_13.p(),
                    {
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                            t_14.p(),
                            &raw const base,
                            <basic_string<i8>>::rfind(&raw const base, b'/' as i8, usize::MAX).wrapping_add(1),
                            usize::MAX,
                        );
                        t_14.live()
                    },
                    c".amplified.js".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(amplified_program, t_13.live());
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_15.p(),
                    &raw const base,
                    c".amplified.js".as_ptr(),
                );
                WriteStringToFile(
                    t_15.live(),
                    <basic_string<i8>>::to_string_view({
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
                            t_16.p(),
                            header,
                            &raw const (*info).amplify.program,
                        );
                        t_16.live()
                    }),
                    error,
                );
            }
        }
        if (*info).state_dependent {
            let mut dir = rt::room!(basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                &raw mut dir,
                &raw const base,
                c".history".as_ptr(),
            );
            let _dir = rt::guard(&raw mut dir);
            if MakeDirectories(&raw const dir, error) {
                let mut i: usize = 0;
                while i < vector_string::size(history) {
                    {
                        rt::temp!(t_17, basic_string<i8>);
                        StringPrintf(
                            t_17.p(),
                            c"%s/%03zu.js".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const dir), i),
                        );
                        WriteStringToFile(
                            t_17.live(),
                            <basic_string<i8>>::to_string_view(vector_string::op_index_const(history, i)),
                            error,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            } else {
                Log(
                    log_level::kWarning,
                    kLog.p() as *const i8,
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
            }
        }
        rt::local!(report, basic_string<i8>);
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            StringPrintf(report, c"signal: %d\nexit_code: %d\nsignature: %s\nunique_crash_edges: %s\nreproducible: %s\nfresh_target_runs: %d\nfresh_target_crashes: %d\nsame_signature_crashes: %d\ntarget_age: %d executions before the crash\nhistory_replayed: %s\nstate_dependent: %s\nhistory_needed: %zu of %zu\nminimized: %s (%d tests, %zu -> %zu nodes)\nd8_random_args: %s\n%s%s\n--- stderr ---\n%s\n--- stdout ---\n%s\n--- fuzzout ---\n%s\n".as_ptr(), rt::va!((*execution).signal, (*execution).exit_code, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).signature.text), if unique { c"yes".as_ptr() } else { c"no".as_ptr() }, if Worker_CrashInfo::reproducible(info) { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).reruns, (*info).reproduced, (*info).same_signature, (*info).child_age, if (*info).replayed { c"yes".as_ptr() } else { c"no".as_ptr() }, if (*info).state_dependent { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).history_needed, (*info).history_available, if (*info).minimized { c"yes".as_ptr() } else { c"no".as_ptr() }, (*info).minimization.tests, (*info).minimization.nodes_before, (*info).minimization.nodes_after, <basic_string<i8>>::__Cr_c_str_const_e0295({
                Self::RandomArgsText(t_18.p(), this);
                t_18.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Self::AmplifyReportLines(t_19.p(), info, amplified_program);
                t_19.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Self::BundleReportLines(t_20.p(), info);
                t_20.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Truncate(t_21.p(), &raw const (*execution).stderr_output, kMaxSavedOutput);
                t_21.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Truncate(t_22.p(), &raw const (*execution).stdout_output, kMaxSavedOutput);
                t_22.live()
            }), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Truncate(t_23.p(), &raw const (*execution).fuzzout, kMaxSavedOutput);
                t_23.live()
            })));
        }
        let _report = rt::guard(report);
        {
            rt::temp!(t_24, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_24.p(), &raw const base, c".txt".as_ptr());
            WriteStringToFile(t_24.live(), <basic_string<i8>>::to_string_view(report), error);
        }
        Log(
            log_level::kWarning,
            kLog.p() as *const i8,
            c"CRASH [%s] (%s%s%s) saved to %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).signature.text),
                if unique { c"new crash edges".as_ptr() } else { c"known crash edges".as_ptr() },
                if Worker_CrashInfo::reproducible(info) {
                    rt::EMPTY.as_ptr()
                } else if (*info).state_dependent {
                    c", state-dependent".as_ptr()
                } else {
                    c", not reproducible".as_ptr()
                },
                if (*info).minimized { c", minimized".as_ptr() } else { rt::EMPTY.as_ptr() },
                <basic_string<i8>>::__Cr_c_str_const_e0295(ret)
            ),
        );
        core::mem::forget(_path);
    }

    /// Separates the random flags from the other random decisions: a change
    /// of the flags does not change the programs.
    pub const kFlagsSeedSalt: usize = 0x5DEECE66D;
}

impl Fuzzer {
    // ---------------------------------------------------------------------------
    // Fuzzer

    pub unsafe fn ctor(this: *mut Self, config: *mut FuzzConfig) {
        FuzzConfig::redline_ctor_FuzzConfig_ref_3972c(&raw mut (*this).config_, config);
        FuzzerStats::ctor(&raw mut (*this).stats_);
        StageTable::ctor(&raw mut (*this).stages_);
        (*this).captures_ = [
            atomic_usize::__Cr_new_7b0b1(),
            atomic_usize::__Cr_new_7b0b1(),
            atomic_usize::__Cr_new_7b0b1(),
            atomic_usize::__Cr_new_7b0b1(),
            atomic_usize::__Cr_new_7b0b1(),
            atomic_usize::__Cr_new_7b0b1(),
        ];
        (*this).stop_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).failed_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        <basic_string<i8>>::ctor(&raw mut (*this).failure_);
        (*this).failure_mutex_ = mutex::new();
        (*this).coverage_ = SharedCoverage::new();
        (*this).targets_ = vector_pair_u32_f64::new();
        (*this).focus_ = vector_pair_u32_u32::new();
        (*this).feature_weights_ = unique_ptr_FeatureWeights::new_157();
        (*this).unfocused_programs_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).unfocused_features_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).geometry_ = Fuzzer_CoverageGeometry::new();
        (*this).target_flags_mutex_ = mutex::new();
        (*this).target_flags_ = vector_TargetFlagEntry::new();
        (*this).has_target_flags_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).target_children_completed_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).target_children_hit_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).corpus_ = unique_ptr_Corpus::new_157();
        (*this).mutators_ = unique_ptr_MutatorSet::new_157();
        (*this).generators_ = unique_ptr_GeneratorSet::new_157();
        (*this).minimizer_ = unique_ptr_Minimizer::new_157();
        (*this).minimizer_reducers_ = vector_Reducer_ptr::new();
        (*this).env_ = std::ptr::null::<Environment>();
        (*this).discovered_env_ = unique_ptr_Environment::new_157();
        (*this).codegen_mutator_ = std::ptr::null_mut::<Mutator>();
        (*this).prefix_mutator_ = std::ptr::null_mut::<Mutator>();
        (*this).empty_program_ = shared_ptr::<Program, *const Program>::__Cr_new_f978d();
        (*this).events_ = JsonlWriter::new();
        (*this).start_ms_ = 0;
        (*this).import_files_ = vector_string::new();
        (*this).next_import_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).workers_importing_ = atomic_i32::__Cr_new_T_c444d(0);
        (*this).crash_mutex_ = mutex::new();
        (*this).crash_hashes_ = unordered_set_usize::new();
        map_usize_SignatureInfo::ctor(&raw mut (*this).crash_signatures_);
        (*this).amplifier_ = unique_ptr_AmplifyStrategy::new_157();
        (*this).workers_ = vector_unique_ptr_Worker::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        for worker in rt::each(
            vector_unique_ptr_Worker::begin(&raw mut (*this).workers_).__i_,
            vector_unique_ptr_Worker::end(&raw mut (*this).workers_).__i_,
        ) {
            Worker::Join((*worker).op_arrow());
        }
        if !op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
            (*this).feature_weights_,
            std::ptr::null_mut::<rt::c_void>(),
        ) && FeatureWeights::Active() == (*this).feature_weights_.get() as *const FeatureWeights
        {
            FeatureWeights::SetActive(std::ptr::null::<FeatureWeights>());
        }
        vector_unique_ptr_Worker::__Cr_dtor_820da(&raw mut (*this).workers_);
        unique_ptr_AmplifyStrategy::__Cr_dtor_ab323(&raw mut (*this).amplifier_);
        map_usize_SignatureInfo::__Cr_dtor_47d7c(&raw mut (*this).crash_signatures_);
        unordered_set_usize::__Cr_dtor_eee2f(&raw mut (*this).crash_hashes_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).import_files_);
        JsonlWriter::dtor(&raw mut (*this).events_);
        shared_ptr::<Program, *const Program>::dtor(&raw mut (*this).empty_program_);
        unique_ptr_Environment::__Cr_dtor_b37dd(&raw mut (*this).discovered_env_);
        vector_Reducer_ptr::__Cr_dtor_6810b(&raw mut (*this).minimizer_reducers_);
        unique_ptr_Minimizer::__Cr_dtor_171b5(&raw mut (*this).minimizer_);
        unique_ptr_GeneratorSet::__Cr_dtor_eebc6(&raw mut (*this).generators_);
        unique_ptr_MutatorSet::__Cr_dtor_68074(&raw mut (*this).mutators_);
        unique_ptr_Corpus::__Cr_dtor_d580d(&raw mut (*this).corpus_);
        vector_TargetFlagEntry::__Cr_dtor_120d6(&raw mut (*this).target_flags_);
        unique_ptr_FeatureWeights::__Cr_dtor_662ab(&raw mut (*this).feature_weights_);
        vector_pair_u32_u32::__Cr_dtor_6810b(&raw mut (*this).focus_);
        vector_pair_u32_f64::__Cr_dtor_6810b(&raw mut (*this).targets_);
        SharedCoverage::dtor(&raw mut (*this).coverage_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).failure_);
        FuzzConfig::dtor(&raw mut (*this).config_);
    }

    /// Creates the output directory, the event log and the components, and
    /// initializes the in-process V8. Returns false with a message on failure.
    pub unsafe fn Initialize(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        if {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_1.p(),
                &raw const (*this).config_.out_dir,
                c"/crashes".as_ptr(),
            );
            !MakeDirectories(t_1.live(), error)
        } {
            return false;
        }
        if {
            rt::temp!(t_2, basic_string<i8>);
            (*this).config_.save_corpus
                && !MakeDirectories(
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_2.p(),
                            &raw const (*this).config_.out_dir,
                            c"/corpus".as_ptr(),
                        );
                        t_2.live()
                    },
                    error,
                )
        } {
            return false;
        }
        let mut events_path = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut events_path,
            &raw const (*this).config_.out_dir,
            c"/events.jsonl".as_ptr(),
        );
        let _events_path = rt::guard(&raw mut events_path);
        if !JsonlWriter::Open(&raw mut (*this).events_, &raw const events_path, /* truncate= */ false) {
            {
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"cannot open ".as_ptr(), &raw const events_path);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            return false;
        }
        if !InitializeV8(&raw const (*this).config_.v8_flags, error) {
            return false;
        }
        // The amplify step (DESIGN.md 5.8); FuzzConfig::Load validated it.
        {
            rt::local!(amplify_params, JsonValue);
            JsonValue::ctor(amplify_params);
            let _amplify_params = rt::guard(amplify_params);
            if !JsonValue::Parse(
                <basic_string<i8>>::to_string_view(&raw const (*this).config_.amplify_params),
                amplify_params,
                error,
            ) {
                return false;
            }
            unique_ptr_AmplifyStrategy::op_assign_unique_ptr_AmplifyStrategy_ref(
                &raw mut (*this).amplifier_,
                &mut rt::scoped(CreateAmplifyStrategy(
                    <basic_string<i8>>::to_string_view(&raw const (*this).config_.amplify_strategy),
                    amplify_params,
                    error,
                ))
                .0,
            );
            if op_eq::<AmplifyStrategy, __Cr_default_delete_b7b17<AmplifyStrategy>>(
                (*this).amplifier_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return false;
            }
        }
        // The selection strategies (core/selection.h). The configuration was
        // validated by FuzzConfig::Load, so errors here are unexpected.
        let mut seeds = SelectorRegistry::<Program>::Create(
            SelectorRegistry::<Program>::redline_Instance_c61e6(),
            &raw const (*this).config_.selection.seeds,
            error,
        );
        let _seeds = rt::guard(&raw mut seeds);
        if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
            seeds,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        rt::local!(partner_config, SelectionConfig);
        SelectionConfig::redline_ctor_SelectionConfig_ref_e256e(
            partner_config,
            &raw const (*this).config_.selection.partners,
        );
        let _partner_config = rt::guard(partner_config);
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*partner_config).strategy) {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*partner_config).strategy, c"uniform-partner".as_ptr());
        }
        let mut partners = SelectorRegistry::<Program>::Create(
            SelectorRegistry::<Program>::redline_Instance_c61e6(),
            partner_config,
            error,
        );
        let _partners = rt::guard(&raw mut partners);
        if op_eq::<Selector<Program>, __Cr_default_delete_b7b17<Selector<Program>>>(
            partners,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        unique_ptr_Corpus::op_assign_unique_ptr_Corpus_ref(
            &raw mut (*this).corpus_,
            &mut rt::scoped(make_unique_Corpus_5a6b(&raw mut seeds, &raw mut partners)).0,
        );
        unique_ptr_MutatorSet::op_assign_unique_ptr_MutatorSet_ref(
            &raw mut (*this).mutators_,
            &mut rt::scoped(MutatorSet::CreateDefault()).0,
        );
        unique_ptr_GeneratorSet::op_assign_unique_ptr_GeneratorSet_ref(
            &raw mut (*this).generators_,
            &mut rt::scoped(GeneratorSet::CreateDefault()).0,
        );
        unique_ptr_Minimizer::op_assign_unique_ptr_Minimizer_ref(
            &raw mut (*this).minimizer_,
            &mut rt::scoped(make_unique_Minimizer_0((*this).config_.minimizer)).0,
        );
        for name in rt::each(
            vector_string::begin(&raw mut (*this).config_.minimizer_reducers).__i_,
            vector_string::end(&raw mut (*this).config_.minimizer_reducers).__i_,
        ) {
            vector_Reducer_ptr::__Cr_push_back_T_780bf(
                &raw mut (*this).minimizer_reducers_,
                Minimizer::Find((*this).minimizer_.op_arrow(), <basic_string<i8>>::to_string_view(name)),
            ); // names validated by FuzzConfig::Load
        }
        (*this).env_ = Environment::Default_();
        let mut mutator_selector = SelectorRegistry::<Mutator>::Create(
            SelectorRegistry::<Mutator>::redline_Instance_e0fbf(),
            &raw const (*this).config_.selection.mutators,
            error,
        );
        let _mutator_selector = rt::guard(&raw mut mutator_selector);
        if op_eq::<Selector<Mutator>, __Cr_default_delete_b7b17<Selector<Mutator>>>(
            mutator_selector,
            std::ptr::null_mut::<rt::c_void>(),
        ) || !MutatorSet::SetSelector(
            (*this).mutators_.op_arrow(),
            unique_ptr_Selector_Mutator::new(&raw mut mutator_selector),
            error,
        ) {
            return false;
        }
        let mut generator_selector = SelectorRegistry::<Generator>::Create(
            SelectorRegistry::<Generator>::redline_Instance_e18e8(),
            &raw const (*this).config_.selection.generators,
            error,
        );
        let _generator_selector = rt::guard(&raw mut generator_selector);
        if op_eq::<Selector<Generator>, __Cr_default_delete_b7b17<Selector<Generator>>>(
            generator_selector,
            std::ptr::null_mut::<rt::c_void>(),
        ) || !GeneratorSet::SetSelector(
            (*this).generators_.op_arrow(),
            unique_ptr_Selector_Generator::new(&raw mut generator_selector),
            error,
        ) {
            return false;
        }
        MutatorSet::ConfigurePrefix(
            (*this).mutators_.op_arrow(),
            (*this).config_.prefix_min_values,
            (*this).config_.prefix_extra_values,
        );
        (*this).codegen_mutator_ = MutatorSet::Find(
            (*this).mutators_.op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"CodeGen".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        );
        if (*this).codegen_mutator_.is_null() {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"the CodeGen mutator is required for bootstrapping".as_ptr());
            return false;
        }
        (*this).prefix_mutator_ = MutatorSet::Find(
            (*this).mutators_.op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Prefix".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(empty, Lineage);
        Lineage::ctor(empty);
        let _empty = rt::guard(empty);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*empty).origin, c"empty".as_ptr());
        {
            rt::temp!(t_4, Lineage);
            rt::temp!(t_5, shared_ptr<Program>);
            *t_5.p() = Program::Parse(
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Lineage::redline_ctor_Lineage_ref_fa2f5(t_4.p(), empty);
                    t_4.live()
                },
                error,
            );
            shared_ptr::<Program, *const Program>::op_assign_477(&raw mut (*this).empty_program_, t_5.live());
        }
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<Program>((*this).empty_program_, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        Self::CollectImports(this);
        // Coverage counters and change-based fuzzing: the targets become watched
        // edges.
        (*this).config_.target.watch_optimized = (*this).config_.watch_optimized;
        let mut targets_code_edges: u32 = 0;
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).config_.targets_file) {
            if !ReadTargetsFile(
                &raw const (*this).config_.targets_file,
                &raw mut (*this).targets_,
                &raw mut (*this).focus_,
                &raw mut targets_code_edges,
                error,
            ) {
                return false;
            }
            if !(*this).config_.focus {
                vector_pair_u32_u32::__Cr_clear_b473f(&raw mut (*this).focus_);
            }
            vector_BigO::__Cr_clear_b473f(&raw mut (*this).config_.target.watch_edges);
            for target in rt::each(
                vector_pair_u32_f64::begin(&raw mut (*this).targets_).__i_,
                vector_pair_u32_f64::end(&raw mut (*this).targets_).__i_,
            ) {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).config_.target.watch_edges, (*target).first);
            }
        }
        let mut i: i32 = 0;
        while i < (*this).config_.jobs {
            {
                let mut worker = make_unique_Worker_0(this, i);
                let _worker = rt::guard(&raw mut worker);
                if !Worker::Start(worker.op_arrow(), error) {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        StringPrintf(
                            t_6.p(),
                            c"worker %d: %s".as_ptr(),
                            rt::va!(i, <basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_6.live());
                    }
                    return false;
                }
                vector_unique_ptr_Worker::__Cr_push_back_T_73067(&raw mut (*this).workers_, &raw mut worker);
            }
            i = i.wrapping_add(1);
        }
        if !Self::InitializeFeatureWeights(this, targets_code_edges, error) {
            return false;
        }
        // Ask the target what it offers beyond the hand-written model.
        if (*this).config_.introspect {
            rt::local!(json, basic_string<i8>);
            <basic_string<i8>>::ctor(json);
            let _json = rt::guard(json);
            rt::local!(problem, basic_string<i8>);
            <basic_string<i8>>::ctor(problem);
            let _problem = rt::guard(problem);
            if !Worker::Introspect(
                (*vector_unique_ptr_Worker::op_index(&raw mut (*this).workers_, 0)).op_arrow(),
                json,
                problem,
            ) {
                Log(
                    log_level::kWarning,
                    kLog.p() as *const i8,
                    c"environment introspection failed (%s); using the built-in model only".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(problem)),
                );
            } else {
                unique_ptr_Environment::op_assign_unique_ptr_Environment_ref(
                    &raw mut (*this).discovered_env_,
                    &mut rt::scoped(Environment::WithDiscovered(json, problem)).0,
                );
                if op_eq::<Environment, __Cr_default_delete_b7b17<Environment>>(
                    (*this).discovered_env_,
                    std::ptr::null_mut::<rt::c_void>(),
                ) {
                    Log(
                        log_level::kWarning,
                        kLog.p() as *const i8,
                        c"environment introspection unusable (%s); using the built-in model only".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(problem)),
                    );
                } else {
                    (*this).env_ = (*this).discovered_env_.get();
                    Log(
                        log_level::kInfo,
                        kLog.p() as *const i8,
                        c"environment: %zu globals/namespaces with %zu members discovered in the target".as_ptr(),
                        rt::va!(
                            vector_DiscoveredApi::size(Environment::discovered((*this).env_)),
                            Environment::discovered_member_count((*this).env_)
                        ),
                    );
                }
            }
        }
        true
    }

    /// Builds the feature weights after the workers started (coverage counters
    /// only). `targets_code_edges` is the code edge count of the targets file.
    pub unsafe fn InitializeFeatureWeights(
        this: *mut Self,
        targets_code_edges: u32,
        error: *mut basic_string<i8>,
    ) -> bool {
        let coverage = Worker::coverage((*vector_unique_ptr_Worker::op_index(&raw mut (*this).workers_, 0)).op_arrow());
        let mut code_edges: u32 = 0;
        let range_1 = CoverageMap::regions(coverage);
        for region in rt::each(vector_Region::begin_const(range_1).__i_, vector_Region::end_const(range_1).__i_) {
            if (*region).kind == region_kind::kCode {
                code_edges = code_edges.wrapping_add((*region).count);
            } else if (*region).kind == region_kind::kOptimized {
                (*this).geometry_.optimized_first = (*region).first;
                (*this).geometry_.optimized_count = (*region).count;
            }
        }
        // The weights and the admission rule of the optimized code features apply
        // in both layouts. Without coverage counters and without optimized code
        // features, all features keep the weight 1.
        if !CoverageMap::counters_mode(coverage) && (*this).geometry_.optimized_count == 0 {
            return true;
        }
        if targets_code_edges != 0 && targets_code_edges != code_edges {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(t_1.p(), c"%s was made for a d8 with %u code edges, but the target has %u. Run tools/change_targets.py again for this d8.".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).config_.targets_file), targets_code_edges, code_edges));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        (*this).geometry_.counters = CoverageMap::counters_mode(coverage);
        (*this).geometry_.bucket_first = CoverageMap::bucket_base(coverage);
        (*this).geometry_.features = CoverageMap::num_edges(coverage);
        (*this).geometry_.watched = vector_BigO::size(CoverageMap::watched(coverage)) as u32;
        unique_ptr_FeatureWeights::op_assign_unique_ptr_FeatureWeights_ref(
            &raw mut (*this).feature_weights_,
            &mut rt::scoped(FeatureWeights::Build(
                coverage,
                &raw const (*this).config_.feature_weights,
                &raw const (*this).targets_,
                &raw const (*this).focus_,
            ))
            .0,
        );
        FeatureWeights::SetActive((*this).feature_weights_.get());
        Log(log_level::kInfo, kLog.p() as *const i8, c"coverage %s: %u edges (%u code), %u optimized code features, %u watched edges, %zu target edges, %u focus edges".as_ptr(), rt::va!(if (*this).geometry_.counters { c"counters".as_ptr() } else { c"bits".as_ptr() }, CoverageMap::real_edges(coverage), code_edges, (*this).geometry_.optimized_count, (*this).geometry_.watched, vector_BigO::size(FeatureWeights::target_edges((*this).feature_weights_.op_arrow())), FeatureWeights::focus_edges((*this).feature_weights_.op_arrow())));
        true
    }

    /// Change-based fuzzing with a focus: removes the features outside the focus
    /// from the new features of a program. They stay claimed, so they do not
    /// count again. Returns false if no feature is left (the program is not kept).
    pub unsafe fn KeepFocused(this: *mut Self, claimed: *mut vector_BigO) -> bool {
        let weights = (*this).feature_weights_.get() as *const FeatureWeights;
        if vector_BigO::empty(claimed) || weights.is_null() || !FeatureWeights::filters_admission(weights) {
            return !vector_BigO::empty(claimed);
        }
        let before = vector_BigO::size(claimed);
        vector_BigO::__Cr_erase_T_T_dadc1(
            claimed,
            __wrap_iter::<*const u32>::new_T_56(remove_if___wrap_iter_u32_ptr_Lambda(
                vector_BigO::begin(claimed),
                vector_BigO::end(claimed),
                Fuzzer_KeepFocused_Lambda { weights },
            )),
            __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(claimed)),
        );
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).unfocused_features_.base,
            before.wrapping_sub(vector_BigO::size(claimed)),
            memory_order_relaxed,
        );
        if vector_BigO::empty(claimed) {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).unfocused_programs_.base,
                1,
                memory_order_relaxed,
            );
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_KeepFocused_Lambda {
    pub weights: *const FeatureWeights,
}

impl Fuzzer_KeepFocused_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, feature: u32) -> bool { !FeatureWeights::InFocus((*this).weights, feature) }
}

impl Fuzzer {
    pub unsafe fn RecordTargetFlags(this: *mut Self, args: *const vector_string, score: f64) {
        if score <= 0.0 {
            return;
        }
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).target_flags_mutex_);
        let _lock = rt::guard(lock);
        for entry in rt::each(
            vector_TargetFlagEntry::begin(&raw mut (*this).target_flags_).__i_,
            vector_TargetFlagEntry::end(&raw mut (*this).target_flags_).__i_,
        ) {
            if op_eq_string_allocator_string(&raw const (*entry).args, args) {
                (*entry).score = rt::max((*entry).score, score);
                return;
            }
        }
        if vector_TargetFlagEntry::size(&raw const (*this).target_flags_) < 64 {
            {
                rt::temp!(t_1, Fuzzer_TargetFlagEntry);
                let v_2 = t_1.p();
                vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*v_2).args, args);
                (*v_2).score = score;
                vector_TargetFlagEntry::push_back_TargetFlagEntry_ref(&raw mut (*this).target_flags_, t_1.live());
            }
        } else {
            let worst = min_element_b461(
                vector_TargetFlagEntry::begin(&raw mut (*this).target_flags_),
                vector_TargetFlagEntry::end(&raw mut (*this).target_flags_),
                Fuzzer_RecordTargetFlags_Lambda { _empty: 0 },
            );
            if score > (*worst.op_arrow()).score {
                {
                    rt::temp!(t_3, Fuzzer_TargetFlagEntry);
                    let v_4 = t_3.p();
                    vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*v_4).args, args);
                    (*v_4).score = score;
                    let a_5 = t_3.live();
                    Fuzzer_TargetFlagEntry::op_assign(worst.op_deref(), a_5);
                }
            }
        }
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_target_flags_.base, true, memory_order_relaxed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_RecordTargetFlags_Lambda {
    pub _empty: u8,
}

impl Fuzzer_RecordTargetFlags_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const Fuzzer_TargetFlagEntry, b: *const Fuzzer_TargetFlagEntry) -> bool {
        (*a).score < (*b).score
    }
}

impl Fuzzer {
    pub unsafe fn RecordTargetChild(this: *mut Self, hit: bool) {
        if hit {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).target_children_hit_.base,
                1,
                memory_order_relaxed,
            );
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).target_children_completed_.base,
            1,
            memory_order_release,
        );
    }

    pub unsafe fn DrawD8Flags(ret: *mut vector_string, this: *mut Self, rng: *mut Random) {
        let mut profile = d8_flag_profile::kMaglev;
        ParseD8FlagProfile(&raw const (*this).config_.d8_flag_profile, &raw mut profile);
        let fixed = &raw const (*this).config_.target.args;
        rt::local!(fresh, vector_string);
        RandomD8Flags(fresh, rng, profile, fixed);
        let _fresh = rt::guard(fresh);
        if vector_pair_u32_f64::empty(&raw const (*this).targets_)
            || !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).has_target_flags_.base,
                memory_order_relaxed,
            )
        {
            *ret = vector_string::__Cr_new_T_8c437(fresh);
            return;
        }
        // When most children reach target edges, `EffectiveTargetGuidedChance` lowers
        // the guided probability so that new children get fresh random flags.
        let completed = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).target_children_completed_.base.base,
            memory_order_acquire,
        );
        let hit = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).target_children_hit_.base.base,
            memory_order_relaxed,
        );
        let effective_guided_chance = EffectiveTargetGuidedChance(completed, hit);
        if !Random::Chance(rng, effective_guided_chance) {
            *ret = vector_string::__Cr_new_T_8c437(fresh);
            return;
        }
        let mut base = vector_string::new();
        let _base = rt::guard(&raw mut base);
        {
            rt::local!(lock, scoped_lock_mutex);
            scoped_lock_mutex::ctor(lock, &raw mut (*this).target_flags_mutex_);
            let _lock = rt::guard(lock);
            if vector_TargetFlagEntry::empty(&raw const (*this).target_flags_) {
                *ret = vector_string::__Cr_new_T_8c437(fresh);
                return;
            }
            let mut best = Random::Index(rng, vector_TargetFlagEntry::size(&raw const (*this).target_flags_));
            let k = TargetTournament();
            for _ in 1..k {
                let candidate = Random::Index(rng, vector_TargetFlagEntry::size(&raw const (*this).target_flags_));
                if (*vector_TargetFlagEntry::op_index(&raw mut (*this).target_flags_, candidate)).score
                    > (*vector_TargetFlagEntry::op_index(&raw mut (*this).target_flags_, best)).score
                {
                    best = candidate;
                }
            }
            vector_string::__Cr_op_assign_vector_string_ref_aa8bf(
                &raw mut base,
                &raw const (*vector_TargetFlagEntry::op_index(&raw mut (*this).target_flags_, best)).args,
            );
        }
        if Random::Chance(rng, TargetMutateChance()) {
            CombineD8Flags(ret, &raw const base, fresh, rng, fixed);
            return;
        }
        *ret = vector_string::__Cr_new_T_8c437(&raw mut base);
    }

    /// " | focus x/y | target x/y | opt n | buckets n" for the status line.
    /// Empty without coverage counters and without optimized code features.
    /// AddCoverageStats() adds the same numbers to an event.
    pub unsafe fn CoverageStatus(ret: *mut basic_string<i8>, this: *const Self) {
        if op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
            (*this).feature_weights_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        if !op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
            (*this).feature_weights_,
            std::ptr::null_mut::<rt::c_void>(),
        ) && FeatureWeights::has_focus((*this).feature_weights_.op_arrow())
        {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c" | focus %u/%u".as_ptr(),
                    rt::va!(Self::FocusSeen(this), FeatureWeights::focus_edges((*this).feature_weights_.op_arrow())),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
        if !op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
            (*this).feature_weights_,
            std::ptr::null_mut::<rt::c_void>(),
        ) && !vector_BigO::empty(FeatureWeights::target_edges((*this).feature_weights_.op_arrow()))
        {
            let count = Fuzzer_CoverageStatus_Lambda { this_: this };
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c" | target %u/%zu (line %u/%zu)".as_ptr(),
                    rt::va!(
                        Fuzzer_CoverageStatus_Lambda::call(
                            &raw const count,
                            FeatureWeights::target_edges((*this).feature_weights_.op_arrow())
                        ),
                        vector_BigO::size(FeatureWeights::target_edges((*this).feature_weights_.op_arrow())),
                        Fuzzer_CoverageStatus_Lambda::call(
                            &raw const count,
                            FeatureWeights::line_target_edges((*this).feature_weights_.op_arrow())
                        ),
                        vector_BigO::size(FeatureWeights::line_target_edges((*this).feature_weights_.op_arrow()))
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
            }
        }
        if (*this).geometry_.optimized_count != 0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                StringPrintf(
                    t_3.p(),
                    c" | opt %u".as_ptr(),
                    rt::va!(SharedCoverage::CountSeen(
                        &raw const (*this).coverage_,
                        (*this).geometry_.optimized_first,
                        (*this)
                            .geometry_
                            .optimized_first
                            .wrapping_add((*this).geometry_.optimized_count)
                            .wrapping_sub(1)
                    )),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
            }
        }
        if (*this).geometry_.watched != 0 {
            {
                rt::temp!(t_4, basic_string<i8>);
                StringPrintf(
                    t_4.p(),
                    c" | buckets %u".as_ptr(),
                    rt::va!(SharedCoverage::CountSeen(
                        &raw const (*this).coverage_,
                        (*this).geometry_.bucket_first,
                        (*this).geometry_.features
                    )),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
            }
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_CoverageStatus_Lambda {
    pub this_: *const Fuzzer,
}

impl Fuzzer_CoverageStatus_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, edges: *const vector_BigO) -> u32 {
        let mut found: u32 = 0;
        for edge in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if SharedCoverage::IsSeen(&raw const (*(*this).this_).coverage_, edge) {
                found = found.wrapping_add(1);
            }
        }
        found
    }
}

impl Fuzzer {
    /// Number of focus edges that the session reached.
    pub unsafe fn FocusSeen(this: *const Self) -> u32 {
        let mut found: u32 = 0;
        let range_1 = FeatureWeights::focus((*this).feature_weights_.op_arrow());
        let mut begin_1 = vector_pair_u32_u32::begin_const(range_1);
        let end_1 = vector_pair_u32_u32::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<pair<u32, u32>>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let first = __Cr_get_T_604_b0417::<u32, u32>(parts);
            let last = __Cr_get_T_604_94f2d::<u32, u32>(parts);
            found = found.wrapping_add(SharedCoverage::CountSeen(&raw const (*this).coverage_, *first, *last));
            __wrap_iter_const_pair_u32_u32_ptr::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        found
    }

    pub unsafe fn AddCoverageStats(this: *const Self, event: *mut JsonObject) {
        if op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
            (*this).feature_weights_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        if FeatureWeights::has_focus((*this).feature_weights_.op_arrow()) {
            JsonObject::Add_u32(
                JsonObject::Add_u32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"focus_found".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    Self::FocusSeen(this),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"focus_total".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                FeatureWeights::focus_edges((*this).feature_weights_.op_arrow()),
            );
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unfocused_programs".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).unfocused_programs_.base.base,
                    memory_order_relaxed,
                ),
            );
        }
        if (*this).geometry_.counters {
            let mut found: u32 = 0;
            let range_1 = FeatureWeights::target_edges((*this).feature_weights_.op_arrow());
            for edge in rt::values(vector_BigO::begin_const(range_1).__i_, vector_BigO::end_const(range_1).__i_) {
                if SharedCoverage::IsSeen(&raw const (*this).coverage_, edge) {
                    found = found.wrapping_add(1);
                }
            }
            JsonObject::Add_usize(
                JsonObject::Add_u32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"target_found".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    found,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"target_total".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                vector_BigO::size(FeatureWeights::target_edges((*this).feature_weights_.op_arrow())),
            );
            if !vector_pair_u32_f64::empty(&raw const (*this).targets_) && (*this).config_.randomize_d8_flags {
                JsonObject::Add_usize(
                    JsonObject::Add_usize(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"target_children_completed".as_ptr(),
                            __size_: 25,
                            _of: std::marker::PhantomData,
                        },
                        Self::target_children_completed(this),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"target_children_hit".as_ptr(),
                        __size_: 19,
                        _of: std::marker::PhantomData,
                    },
                    Self::target_children_hit(this),
                );
            }
        }
        if (*this).geometry_.optimized_count != 0 {
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"opt_found".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::CountSeen(
                    &raw const (*this).coverage_,
                    (*this).geometry_.optimized_first,
                    (*this).geometry_.optimized_first.wrapping_add((*this).geometry_.optimized_count).wrapping_sub(1),
                ),
            );
        }
        if (*this).geometry_.counters {
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"bucket_found".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::CountSeen(
                    &raw const (*this).coverage_,
                    (*this).geometry_.bucket_first,
                    (*this).geometry_.features,
                ),
            );
        }
    }

    pub unsafe fn CollectImports(this: *mut Self) {
        for path in rt::each(
            vector_string::begin(&raw mut (*this).config_.imports).__i_,
            vector_string::end(&raw mut (*this).config_.imports).__i_,
        ) {
            rt::local!(files, vector_string);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                ListFiles(files, path, t_1.live());
            }
            let _files = rt::guard(files);
            if vector_string::empty(files) {
                Log(
                    log_level::kWarning,
                    kLog.p() as *const i8,
                    c"--import=%s: no .js files found".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path)),
                );
            }
            vector_string::insert___wrap_iter_string_ptr_0(
                &raw mut (*this).import_files_,
                __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(&raw mut (*this).import_files_)),
                vector_string::begin(files),
                vector_string::end(files),
            );
        }
        // Spread big directories over the workers in a reproducible order that
        // does not put all the slow tests of one directory on one worker.
        let mut rng = Random::new((*this).config_.seed);
        let mut i = vector_string::size(&raw const (*this).import_files_);
        while i > 1 {
            swap_i8_char_traits_i8_allocator_i8(
                vector_string::op_index(&raw mut (*this).import_files_, i.wrapping_sub(1)),
                vector_string::op_index(&raw mut (*this).import_files_, Random::Index(&raw mut rng, i)),
            );
            i = i.wrapping_sub(1);
        }
    }

    /// Records a fatal problem and stops the session.
    pub unsafe fn Fail(this: *mut Self, message: *const basic_string<i8>) {
        {
            rt::local!(lock, scoped_lock_mutex);
            scoped_lock_mutex::ctor(lock, &raw mut (*this).failure_mutex_);
            let _lock = rt::guard(lock);
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).failure_) {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).failure_, message);
            }
        }
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).failed_.base, true, memory_order_seq_cst);
        Self::RequestStop(this);
    }

    /// True if the amplify step may run for this signature now (reserves it).
    pub unsafe fn ClaimAmplify(this: *mut Self, signature: *const CrashSignature) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).crash_mutex_);
        let _lock = rt::guard(lock);
        let info = map_usize_SignatureInfo::__Cr_op_index_usize_ref_abd97(
            &raw mut (*this).crash_signatures_,
            &raw const (*signature).hash,
        );
        if op_eq::<AmplifyStrategy, __Cr_default_delete_b7b17<AmplifyStrategy>>(
            (*this).amplifier_,
            std::ptr::null_mut::<rt::c_void>(),
        ) || (*info).amplify >= {
            let this_1 = (*this).amplifier_.op_arrow() as *const AmplifyStrategy;
            ((**(this_1 as *const *const AmplifyStrategy_vtable)).per_signature)(this_1)
        } {
            return false;
        }
        (*info).amplify = (*info).amplify.wrapping_add(1);
        true
    }

    pub unsafe fn RegisterCrash(
        this: *mut Self,
        source_hash: usize,
        signature: *const CrashSignature,
    ) -> Fuzzer_CrashDecision {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).crash_mutex_);
        let _lock = rt::guard(lock);
        let mut decision = Fuzzer_CrashDecision::new();
        let info = map_usize_SignatureInfo::__Cr_op_index_usize_ref_abd97(
            &raw mut (*this).crash_signatures_,
            &raw const (*signature).hash,
        );
        if (*info).count == 0 {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*info).text, &raw const (*signature).text);
            (*info).first_seen_sec = WallClockNowMs().wrapping_sub((*this).start_ms_) as f64 / 1000.0;
            atomic_usize::op_assign(
                &raw mut (*this).stats_.crash_signatures,
                map_usize_SignatureInfo::size(&raw const (*this).crash_signatures_),
            );
        }
        (*info).count = (*info).count.wrapping_add(1);
        decision.signature_count = (*info).count;
        decision.new_source =
            unordered_set_usize::__Cr_insert_usize_ref_a9a43(&raw mut (*this).crash_hashes_, &raw const source_hash)
                .second;
        decision.save = decision.new_source && (*info).saved < (*this).config_.max_crashes_per_signature;
        decision.minimize = decision.save && (*info).minimized < (*this).config_.minimize_crashes_per_signature;
        // Reserve the slots now so that concurrent crashes of the same signature
        // do not all get saved/minimized; RecordCrashOutcome corrects the counts.
        if decision.save {
            (*info).saved = (*info).saved.wrapping_add(1);
        }
        if decision.minimize {
            (*info).minimized = (*info).minimized.wrapping_add(1);
        }
        decision
    }

    pub unsafe fn RecordCrashOutcome(
        this: *mut Self,
        signature: *const CrashSignature,
        saved: bool,
        minimized: bool,
        reproduced: bool,
        path: *const basic_string<i8>,
    ) {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).crash_mutex_);
        let _lock = rt::guard(lock);
        let info = map_usize_SignatureInfo::__Cr_op_index_usize_ref_abd97(
            &raw mut (*this).crash_signatures_,
            &raw const (*signature).hash,
        );
        // RegisterCrash reserved a save slot and a minimize slot; give back the
        // minimize slot if the minimization did not happen or failed, so the
        // next crash of this signature gets a chance.
        if saved && !minimized && (*info).minimized > 0 {
            (*info).minimized = (*info).minimized.wrapping_sub(1);
        }
        if reproduced {
            (*info).reproduced = (*info).reproduced.wrapping_add(1);
        }
        if saved && <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*info).first_path) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*info).first_path, path);
        }
        Self::WriteSignatureSummary(this);
    }

    /// Rewrites DIR/crashes/signatures.txt.
    /// Called with crash_mutex_ held.
    pub unsafe fn WriteSignatureSummary(this: *mut Self) {
        rt::local!(text, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            text,
            c"# signature | crashes | saved | minimized | reproduced | first seen (s) | first file\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _text = rt::guard(text);
        let mut begin_1 = map_usize_SignatureInfo::begin::<__tree_node_87f1>(&raw mut (*this).crash_signatures_);
        let end_1 = map_usize_SignatureInfo::end::<__tree_node_87f1>(&raw mut (*this).crash_signatures_);
        while __Cr_op_ne_T_T_c0603::<usize, Fuzzer_SignatureInfo, __tree_node_87f1>(begin_1, end_1) {
            let parts = __map_iterator::<__tree_iterator_7a8e>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<usize, Fuzzer_SignatureInfo>;
            let info = __Cr_get_T_604_94f2d::<usize, Fuzzer_SignatureInfo>(parts);
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"%s | %d | %d | %d | %d | %.0f | %s\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).text),
                        (*info).count,
                        (*info).saved,
                        (*info).minimized,
                        (*info).reproduced,
                        (*info).first_seen_sec,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*info).first_path)
                    ),
                );
                <basic_string<i8>>::op_add_assign_string_ref(text, t_1.live());
            }
            __map_iterator::<__tree_iterator_7a8e>::op_inc(&raw mut begin_1);
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if {
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_2.p(),
                &raw const (*this).config_.out_dir,
                c"/crashes/signatures.txt".as_ptr(),
            );
            !WriteStringToFile(t_2.live(), <basic_string<i8>>::to_string_view(text), error)
        } {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
        }
    }

    pub unsafe fn SaveCorpusProgram(this: *mut Self, program: *const Program) -> bool {
        let lineage = Program::lineage(program);
        rt::local!(header, basic_string<i8>);
        StringPrintf(header, c"// redline corpus #%u | origin %s | parent #%u +%d | generation %d | %zu new edges | %zu nodes | worker %d%s%s\n".as_ptr(), rt::va!((*program).id, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*lineage).origin), (*lineage).parent_id, (*lineage).chain, (*lineage).generation, vector_BigO::size(&raw const (*program).edges), Program::node_count(program), (*lineage).worker, if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*lineage).detail) { rt::EMPTY.as_ptr() } else { c" | ".as_ptr() }, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*lineage).detail)));
        let _header = rt::guard(header);
        rt::local!(path, basic_string<i8>);
        StringPrintf(
            path,
            c"%s/corpus/%06u.js".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).config_.out_dir), (*program).id),
        );
        let _path = rt::guard(path);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_1.p(), header, Program::source(program));
            !WriteStringToFile(path, <basic_string<i8>>::to_string_view(t_1.live()), error)
        } {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
        true
    }

    pub unsafe fn LogEvent(this: *mut Self, event: *const JsonObject) {
        // Every event carries the session time so logs of different runs can be
        // aligned.
        rt::local!(stamped, JsonObject);
        JsonObject::ctor(stamped);
        let _stamped = rt::guard(stamped);
        JsonObject::Add(
            stamped,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"t".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            WallClockNowMs().wrapping_sub((*this).start_ms_) as f64 / 1000.0,
        );
        rt::local!(line, basic_string<i8>);
        JsonObject::ToString(line, stamped);
        let _line = rt::guard(line);
        rt::local!(body, basic_string<i8>);
        JsonObject::ToString(body, event);
        let _body = rt::guard(body);
        // {"t":1.5} + {"event":...} -> {"t":1.5,"event":...}
        <basic_string<i8>>::pop_back(line);
        <basic_string<i8>>::op_add_assign(line, b',' as i8);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), body, 1, usize::MAX);
            <basic_string<i8>>::op_add_assign_string_ref(line, t_1.live());
        }
        JsonlWriter::WriteLine(&raw mut (*this).events_, <basic_string<i8>>::to_string_view(line));
    }

    pub unsafe fn ShouldStop(this: *const Self) -> bool {
        if Self::stop_requested(this) {
            return true;
        }
        if (*this).config_.duration_sec > 0.0
            && WallClockNowMs().wrapping_sub((*this).start_ms_) as f64 / 1000.0 >= (*this).config_.duration_sec
        {
            return true;
        }
        if (*this).config_.max_execs > 0
            && <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.executions.base.base,
                memory_order_seq_cst,
            ) >= (*this).config_.max_execs
        {
            return true;
        }
        false
    }

    /// One line summarizing the session so far.
    pub unsafe fn StatusLine(ret: *mut basic_string<i8>, this: *const Self) {
        let elapsed_ms = WallClockNowMs().wrapping_sub((*this).start_ms_);
        let elapsed_s: f64 = rt::max(0.001f64, elapsed_ms as f64 / 1000.0);
        let execs = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).stats_.executions.base.base,
            memory_order_seq_cst,
        );
        let fuzz = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).stats_.fuzz_executions.base.base,
            memory_order_seq_cst,
        );
        let produced = fuzz.wrapping_add(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).stats_.invalid.base.base,
            memory_order_seq_cst,
        ));
        let exec_share = Percent(
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.exec_time_us.base.base,
                memory_order_seq_cst,
            ),
            rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul((*this).config_.jobs as usize),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(ret, c"%s | execs %llu (%.0f/s) | cov %.3f%% (%u edges)%s | corpus %zu | ok %.1f%% fail %.1f%% timeout %.1f%% | invalid %.2f%% noop %llu | crashes %llu (%llu sigs, %llu repro) | cands %llu flaky %llu | min %llu tests (%.1f%% of execs, %.1f%% of time) | exec %.0f%% busy | avg exec %.1f ms | avg nodes %.0f (corpus %.0f)".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                FormatDuration(t_1.p(), elapsed_ms / 1000);
                t_1.live()
            }), execs as u64, execs as f64 / elapsed_s, 100.0 * SharedCoverage::coverage_fraction(&raw const (*this).coverage_), SharedCoverage::found_edges(&raw const (*this).coverage_), <basic_string<i8>>::__Cr_c_str_const_e0295({
                Self::CoverageStatus(t_2.p(), this);
                t_2.live()
            }), Corpus::size((*this).corpus_.op_arrow()), Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.succeeded.base.base, memory_order_seq_cst), fuzz), Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.failed.base.base, memory_order_seq_cst), fuzz), Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.timed_out.base.base, memory_order_seq_cst), fuzz), Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.invalid.base.base, memory_order_seq_cst), produced), <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.noop.base.base, memory_order_seq_cst) as u64, <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.crashed.base.base, memory_order_seq_cst) as u64, <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.crash_signatures.base.base, memory_order_seq_cst) as u64, (<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.crashes_reproduced.base.base, memory_order_seq_cst) as u64).wrapping_add(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.crashes_state_dependent.base.base, memory_order_seq_cst) as u64), <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.candidates.base.base, memory_order_seq_cst) as u64, <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.flaky.base.base, memory_order_seq_cst) as u64, <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.minimizer_tests.base.base, memory_order_seq_cst) as u64, Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.minimizer_tests.base.base, memory_order_seq_cst), execs), Percent(<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.minimizer_time_us.base.base, memory_order_seq_cst), rt::f64_to_usize(elapsed_s * 1e6).wrapping_mul((*this).config_.jobs as usize)), exec_share, if execs == 0 { 0.0f64 } else { <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.exec_time_us.base.base, memory_order_seq_cst) as f64 / 1000.0 / execs as f64 }, if fuzz == 0 { 0.0f64 } else { <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.fuzz_nodes.base.base, memory_order_seq_cst) as f64 / fuzz as f64 }, if <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.corpus_added.base.base, memory_order_seq_cst) == 0 { 0.0f64 } else { <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.corpus_nodes.base.base, memory_order_seq_cst) as f64 / <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).stats_.corpus_added.base.base, memory_order_seq_cst) as f64 }));
        }
        let _line = rt::guard(ret);
        core::mem::forget(_line);
    }

    /// The per-component tables (mutators, reducers, scheduler, generators).
    pub unsafe fn ComponentTables(ret: *mut basic_string<i8>, this: *const Self, include_generators: bool) {
        {
            rt::temp!(t_1, vector_const_Component_ptr);
            FormatStatsTable(
                ret,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutators".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    MutatorSet::Components(t_1.p(), (*this).mutators_.op_arrow());
                    t_1.live()
                },
            );
        }
        let _out = rt::guard(ret);
        {
            rt::temp!(t_3, vector_const_Component_ptr);
            rt::temp!(t_2, basic_string<i8>);
            FormatStatsTable(
                t_2.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reducers".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    Minimizer::Components(t_3.p(), (*this).minimizer_.op_arrow());
                    t_3.live()
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
        }
        rt::local!(enabled, [bool; kNumStages as usize]);
        for i in 0..kNumStages {
            *(enabled as *mut bool).offset(i as isize) =
                (*(&raw const (*this).config_.stages as *const StageOptions).offset(i as isize)).stats;
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            StageTable::Format(t_4.p(), &raw const (*this).stages_, enabled as *const bool);
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
        }
        {
            let mut t_7 = rt::room!([*const Component; 1]);
            rt::temp!(t_6, vector_const_Component_ptr);
            rt::temp!(t_5, basic_string<i8>);
            FormatStatsTable(
                t_5.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"seeds".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_const_Component_ptr::__Cr_ctor_T_494ed(
                        t_6.p(),
                        initializer_list::<*const Component> {
                            __begin_: {
                                t_7 = [Corpus::seed_stats((*this).corpus_.op_arrow())];
                                &raw const t_7
                            } as *const *const Component,
                            __size_: 1,
                        },
                    );
                    t_6.live()
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
        }
        if include_generators {
            {
                rt::temp!(t_9, vector_const_Component_ptr);
                rt::temp!(t_8, basic_string<i8>);
                FormatStatsTable(
                    t_8.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        GeneratorSet::Components(t_9.p(), (*this).generators_.op_arrow());
                        t_9.live()
                    },
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_8.live());
            }
        }
        core::mem::forget(_out);
    }

    pub unsafe fn WriteStatsEvent(this: *mut Self) {
        rt::local!(event, JsonObject);
        JsonObject::ctor(event);
        let _event = rt::guard(event);
        JsonObject::Add_i8_ptr(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"event".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            c"stats".as_ptr(),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"executions".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.executions.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fuzz_executions".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.fuzz_executions.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"succeeded".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).stats_.succeeded.base.base,
                    memory_order_seq_cst,
                ),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"failed".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.failed.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"timed_out".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).stats_.timed_out.base.base,
                    memory_order_seq_cst,
                ),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashed".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crashed.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"invalid".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).stats_.invalid.base.base,
                    memory_order_seq_cst,
                ),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"noop".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.noop.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"candidates".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).stats_.candidates.base.base,
                    memory_order_seq_cst,
                ),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"flaky".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.flaky.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"corpus".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            Corpus::size((*this).corpus_.op_arrow()),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"corpus_added".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.corpus_added.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"coverage".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::coverage_fraction(&raw const (*this).coverage_),
        );
        JsonObject::Add_u32(
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"found_edges".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::found_edges(&raw const (*this).coverage_),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"num_edges".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::num_edges(&raw const (*this).coverage_),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"suppressed_flaky_edges".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            SharedCoverage::suppressed_flaky_edges(&raw const (*this).coverage_),
        );
        Self::AddCoverageStats(this, event);
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"unique_crashes".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.unique_crashes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"duplicate_crashes".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.duplicate_crashes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"harvested_crashes".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.harvested_crashes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_signatures".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crash_signatures.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashes_reproduced".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crashes_reproduced.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashes_state_dependent".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crashes_state_dependent.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashes_amplified".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crashes_amplified.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"amplify_processes".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.amplify_processes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashes_bundled".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crashes_bundled.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bundle_processes".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.bundle_processes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crash_replay_executions".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.crash_replay_executions.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"imports_total".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.imports_total.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"imports_added".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.imports_added.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"imports_failed".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.imports_failed.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"imports_redundant".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.imports_redundant.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer_tests".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.minimizer_tests.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer_time_us".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.minimizer_time_us.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer_nodes_removed".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.minimizer_nodes_removed.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"minimizer_rejected".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.minimizer_rejected.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"rerun_executions".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.rerun_executions.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"explore_executions".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.explore_executions.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"explore_applied".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.explore_applied.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"explore_timeouts".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.explore_timeouts.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"exec_time_us".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.exec_time_us.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fuzz_nodes".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.fuzz_nodes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"corpus_nodes".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.corpus_nodes.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mutation_time_us".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.mutation_time_us.base.base,
                memory_order_seq_cst,
            ),
        );
        JsonObject::Add_usize(
            event,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"infrastructure_failures".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).stats_.infrastructure_failures.base.base,
                memory_order_seq_cst,
            ),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::AddRaw(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stages".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    StageTable::ToJson(t_1.p(), &raw const (*this).stages_);
                    t_1.live()
                }),
            );
        }
        Self::LogEvent(this, event);
    }

    /// Saves the programs of a stage that matched its capture rule (see
    /// engine/stages.h) under out_dir/captures/<stage>/. Returns false once
    /// the rule's cap is reached.
    pub unsafe fn WriteCapture(
        this: *mut Self,
        stage: Stage,
        trigger: CaptureTrigger,
        mutator: basic_string_view<i8, char_traits_i8>,
        parent: *const Program,
        child: *const basic_string<i8>,
        details: *const JsonObject,
        worker: i32,
    ) -> bool {
        let rule = &raw const (*FuzzConfig::stage(&raw mut (*this).config_, stage)).capture;
        let index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            (&raw mut (*this).captures_ as *mut atomic_usize).offset(stage as isize)
                as *mut __Cr___atomic_base_b8bb1<usize>,
            1,
            memory_order_relaxed,
        );
        if index >= (*rule).max as usize {
            return false;
        }
        let mut dir = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_1.p(),
                &raw const (*this).config_.out_dir,
                c"/captures/".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut dir, t_1.live(), {
                <basic_string<i8>>::ctor_string_view_0(t_2.p(), StageName(stage), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        let _dir = rt::guard(&raw mut dir);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !MakeDirectories(&raw const dir, error) {
            Log(
                log_level::kWarning,
                kLog.p() as *const i8,
                c"capture: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
        rt::local!(base, basic_string<i8>);
        StringPrintf(
            base,
            c"%s/%04llu-%.*s%s%.*s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const dir),
                index as u64,
                CaptureTriggerName(trigger).size() as i32,
                CaptureTriggerName(trigger).data(),
                if mutator.empty() { rt::EMPTY.as_ptr() } else { c"-".as_ptr() },
                mutator.size() as i32,
                mutator.data()
            ),
        );
        let _base = rt::guard(base);
        if !parent.is_null() {
            {
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_3.p(), base, c".parent.js".as_ptr());
                WriteStringToFile(t_3.live(), <basic_string<i8>>::to_string_view(Program::source(parent)), error);
            }
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(child) {
            {
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_4.p(), base, c".child.js".as_ptr());
                WriteStringToFile(t_4.live(), <basic_string<i8>>::to_string_view(child), error);
            }
        }
        rt::local!(sidecar, JsonObject);
        JsonObject::ctor(sidecar);
        let _sidecar = rt::guard(sidecar);
        JsonObject::Add_string_view(
            JsonObject::Add_string_view(
                sidecar,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stage".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                StageName(stage),
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"trigger".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            CaptureTriggerName(trigger),
        );
        JsonObject::Add_i32(
            JsonObject::Add_string_view(
                sidecar,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"mutator".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                mutator,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"worker".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            worker,
        );
        JsonObject::Add(
            sidecar,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"elapsed_sec".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            WallClockNowMs().wrapping_sub((*this).start_ms_) as f64 / 1000.0,
        );
        if !parent.is_null() {
            JsonObject::Add_string_view(
                JsonObject::Add_u32(
                    sidecar,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"parent_id".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    (*parent).id,
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"parent_origin".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(parent)).origin),
            );
            JsonObject::Add_string_view(
                sidecar,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"parent_detail".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view(&raw const (*Program::lineage(parent)).detail),
            );
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            JsonObject::AddRaw(
                sidecar,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"details".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                <basic_string<i8>>::to_string_view({
                    JsonObject::ToString(t_5.p(), details);
                    t_5.live()
                }),
            );
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_6.p(), base, c".json".as_ptr());
            WriteStringToFile(
                t_6.live(),
                <basic_string<i8>>::to_string_view({
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_7.p(),
                        {
                            JsonObject::ToString(t_8.p(), sidecar);
                            t_8.live()
                        },
                        c"\n".as_ptr(),
                    );
                    t_7.live()
                }),
                error,
            );
        }
        if index.wrapping_add(1) == (*rule).max as usize {
            Log(
                log_level::kInfo,
                kLog.p() as *const i8,
                c"capture: %s reached its cap of %d, no more files for this stage".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const dir), (*rule).max),
            );
        }
        true
    }

    /// Minimizes with the configured reducer order (stages.minimize.reducers).
    pub unsafe fn Minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        if vector_Reducer_ptr::empty(&raw const (*this).minimizer_reducers_) {
            return Minimizer::Minimize_MinimizerOptions_ref(
                (*this).minimizer_.op_arrow(),
                tree,
                oracle,
                checker,
                options,
            );
        }
        Minimizer::MinimizeWith_MinimizerOptions_ref(
            (*this).minimizer_.op_arrow(),
            &raw const (*this).minimizer_reducers_,
            tree,
            oracle,
            checker,
            options,
        )
    }

    /// Runs the session until a stop condition (duration, max_execs, stop
    /// request) is met. Returns a process exit code.
    pub unsafe fn Run(this: *mut Self) -> i32 {
        (*this).start_ms_ = WallClockNowMs();
        {
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event = rt::guard(event);
            {
                rt::temp!(t_1, basic_string<i8>);
                JsonObject::AddRaw(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"start".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"config".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        FuzzConfig::ToJson(t_1.p(), &raw const (*this).config_, fuzz_config_detail::kCompact);
                        t_1.live()
                    }),
                );
            }
            // The strategies as built, with every parameter filled in.
            rt::local!(selectors, JsonObject);
            JsonObject::ctor(selectors);
            let _selectors = rt::guard(selectors);
            {
                rt::temp!(t_2, basic_string<i8>);
                JsonObject::AddRaw(
                    selectors,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"seeds".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        EffectiveSelector::<Program, *const Program>(
                            t_2.p(),
                            Corpus::seeds((*this).corpus_.op_arrow()),
                        );
                        t_2.live()
                    }),
                );
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                JsonObject::AddRaw(
                    selectors,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"partners".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        EffectiveSelector::<Program, *const Program>(
                            t_3.p(),
                            Corpus::partners((*this).corpus_.op_arrow()),
                        );
                        t_3.live()
                    }),
                );
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                JsonObject::AddRaw(
                    selectors,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutators".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        EffectiveSelector::<Mutator, *mut Mutator>(
                            t_4.p(),
                            MutatorSet::selector((*this).mutators_.op_arrow()),
                        );
                        t_4.live()
                    }),
                );
            }
            {
                rt::temp!(t_5, basic_string<i8>);
                JsonObject::AddRaw(
                    selectors,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"generators".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        EffectiveSelector::<Generator, *mut Generator>(
                            t_5.p(),
                            GeneratorSet::selector((*this).generators_.op_arrow()),
                        );
                        t_5.live()
                    }),
                );
            }
            {
                rt::temp!(t_6, basic_string<i8>);
                JsonObject::AddRaw(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"selectors".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    <basic_string<i8>>::to_string_view({
                        JsonObject::ToString(t_6.p(), selectors);
                        t_6.live()
                    }),
                );
            }
            JsonObject::Add_usize(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"imports".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                vector_string::size(&raw const (*this).import_files_),
            );
            JsonObject::Add_u32(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"num_edges".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                SharedCoverage::num_edges(&raw const (*this).coverage_),
            );
            JsonObject::Add_i8_ptr(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"coverage_mode".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                if (*this).geometry_.counters { c"counters".as_ptr() } else { c"bits".as_ptr() },
            );
            if (*this).geometry_.counters {
                JsonObject::Add_u32(
                    JsonObject::Add_u32(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"watched_edges".as_ptr(),
                            __size_: 13,
                            _of: std::marker::PhantomData,
                        },
                        (*this).geometry_.watched,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"optimized_features".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*this).geometry_.optimized_count,
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"target_edges".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    if !op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
                        (*this).feature_weights_,
                        std::ptr::null_mut::<rt::c_void>(),
                    ) {
                        vector_BigO::size(FeatureWeights::target_edges((*this).feature_weights_.op_arrow()))
                    } else {
                        0
                    },
                );
                JsonObject::Add_u32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"focus_edges".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    if !op_eq::<FeatureWeights, __Cr_default_delete_b7b17<FeatureWeights>>(
                        (*this).feature_weights_,
                        std::ptr::null_mut::<rt::c_void>(),
                    ) {
                        FeatureWeights::focus_edges((*this).feature_weights_.op_arrow())
                    } else {
                        0
                    },
                );
            } else if (*this).geometry_.optimized_count != 0 {
                JsonObject::Add_u32(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"optimized_features".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*this).geometry_.optimized_count,
                );
            }
            Self::LogEvent(this, event);
        }
        Log(log_level::kInfo, kLog.p() as *const i8, c"session: %d worker(s), seed %llu, %u edges in target, %zu file(s) to import, seeds %.*s, partners %.*s, mutators %.*s, generators %.*s, output %s".as_ptr(), rt::va!((*this).config_.jobs, (*this).config_.seed as u64, SharedCoverage::num_edges(&raw const (*this).coverage_), vector_string::size(&raw const (*this).import_files_), ({
            let this_7 = Corpus::seeds((*this).corpus_.op_arrow());
            ((**(this_7 as *const *const Selector_vtable<Program, *const Program>)).name)(this_7)
        }).size() as i32, ({
            let this_8 = Corpus::seeds((*this).corpus_.op_arrow());
            ((**(this_8 as *const *const Selector_vtable<Program, *const Program>)).name)(this_8)
        }).data(), ({
            let this_9 = Corpus::partners((*this).corpus_.op_arrow());
            ((**(this_9 as *const *const Selector_vtable<Program, *const Program>)).name)(this_9)
        }).size() as i32, ({
            let this_10 = Corpus::partners((*this).corpus_.op_arrow());
            ((**(this_10 as *const *const Selector_vtable<Program, *const Program>)).name)(this_10)
        }).data(), ({
            let this_11 = MutatorSet::selector((*this).mutators_.op_arrow()) as *const Selector<Mutator>;
            ((**(this_11 as *const *const Selector_vtable<Mutator>)).name)(this_11)
        }).size() as i32, ({
            let this_12 = MutatorSet::selector((*this).mutators_.op_arrow()) as *const Selector<Mutator>;
            ((**(this_12 as *const *const Selector_vtable<Mutator>)).name)(this_12)
        }).data(), ({
            let this_13 = GeneratorSet::selector((*this).generators_.op_arrow()) as *const Selector<Generator>;
            ((**(this_13 as *const *const Selector_vtable<Generator>)).name)(this_13)
        }).size() as i32, ({
            let this_14 = GeneratorSet::selector((*this).generators_.op_arrow()) as *const Selector<Generator>;
            ((**(this_14 as *const *const Selector_vtable<Generator>)).name)(this_14)
        }).data(), <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).config_.out_dir)));
        for worker in rt::each(
            vector_unique_ptr_Worker::begin(&raw mut (*this).workers_).__i_,
            vector_unique_ptr_Worker::end(&raw mut (*this).workers_).__i_,
        ) {
            Worker::Launch((*worker).op_arrow());
        }
        let mut last_stats_ms = (*this).start_ms_;
        let mut last_corpus: usize = 0;
        let mut intervals: i32 = 0;
        let mut import_reported = vector_string::empty(&raw const (*this).import_files_);
        while !Self::ShouldStop(this) {
            sleep_for::<1000, 1000, 1000000, 1000000>(milliseconds::new_i32_ref(200));
            let now = WallClockNowMs();
            if !import_reported
                && <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).workers_importing_.base.base,
                    memory_order_seq_cst,
                ) == 0
                && <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).next_import_.base.base,
                    memory_order_seq_cst,
                ) >= vector_string::size(&raw const (*this).import_files_)
            {
                import_reported = true;
                Log(
                    log_level::kInfo,
                    kLog.p() as *const i8,
                    c"import done: %llu files, %llu added, %llu redundant, %llu failed; coverage %.3f%%, corpus %zu"
                        .as_ptr(),
                    rt::va!(
                        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*this).stats_.imports_total.base.base,
                            memory_order_seq_cst
                        ) as u64,
                        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*this).stats_.imports_added.base.base,
                            memory_order_seq_cst
                        ) as u64,
                        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*this).stats_.imports_redundant.base.base,
                            memory_order_seq_cst
                        ) as u64,
                        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                            &raw const (*this).stats_.imports_failed.base.base,
                            memory_order_seq_cst
                        ) as u64,
                        100.0 * SharedCoverage::coverage_fraction(&raw const (*this).coverage_),
                        Corpus::size((*this).corpus_.op_arrow())
                    ),
                );
                rt::local!(event, JsonObject);
                JsonObject::ctor(event);
                let _event_2 = rt::guard(event);
                JsonObject::Add_usize(
                    JsonObject::Add_i8_ptr(
                        event,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"event".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                        c"import_done".as_ptr(),
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"total".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*this).stats_.imports_total.base.base,
                        memory_order_seq_cst,
                    ),
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"added".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*this).stats_.imports_added.base.base,
                        memory_order_seq_cst,
                    ),
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"redundant".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*this).stats_.imports_redundant.base.base,
                        memory_order_seq_cst,
                    ),
                );
                JsonObject::Add_usize(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"failed".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*this).stats_.imports_failed.base.base,
                        memory_order_seq_cst,
                    ),
                );
                JsonObject::Add(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"coverage".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    SharedCoverage::coverage_fraction(&raw const (*this).coverage_),
                );
                Self::LogEvent(this, event);
            }
            if (*this).config_.stats_interval_sec > 0.0
                && now.wrapping_sub(last_stats_ms) as f64 / 1000.0 >= (*this).config_.stats_interval_sec
            {
                last_stats_ms = now;
                intervals = intervals.wrapping_add(1);
                Self::WriteStatsEvent(this);
                if !(*this).config_.quiet {
                    let corpus_size = Corpus::size((*this).corpus_.op_arrow());
                    {
                        rt::temp!(t_15, basic_string<i8>);
                        Log(
                            log_level::kInfo,
                            kLog.p() as *const i8,
                            c"%s (+%zu)".as_ptr(),
                            rt::va!(
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    Self::StatusLine(t_15.p(), this);
                                    t_15.live()
                                }),
                                corpus_size.wrapping_sub(last_corpus)
                            ),
                        );
                    }
                    last_corpus = corpus_size;
                    if (*this).config_.component_stats {
                        {
                            rt::temp!(t_16, basic_string<i8>);
                            Self::ComponentTables(t_16.p(), this, intervals % 10 == 0);
                            fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_16.live()), *stderr.p());
                        }
                    }
                }
            }
        }
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).stop_.base, true, memory_order_seq_cst);
        for worker in rt::each(
            vector_unique_ptr_Worker::begin(&raw mut (*this).workers_).__i_,
            vector_unique_ptr_Worker::end(&raw mut (*this).workers_).__i_,
        ) {
            Worker::Join((*worker).op_arrow());
        }
        Self::WriteStatsEvent(this);
        {
            rt::local!(event, JsonObject);
            JsonObject::ctor(event);
            let _event_3 = rt::guard(event);
            JsonObject::Add_i8_ptr(
                JsonObject::Add_i8_ptr(
                    event,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"event".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    c"end".as_ptr(),
                ),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reason".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).failed_.base,
                    memory_order_seq_cst,
                ) {
                    c"failure".as_ptr()
                } else {
                    c"stop".as_ptr()
                },
            );
            JsonObject::Add(
                event,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"elapsed_sec".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                WallClockNowMs().wrapping_sub((*this).start_ms_) as f64 / 1000.0,
            );
            Self::LogEvent(this, event);
        }
        JsonlWriter::Flush(&raw mut (*this).events_);
        {
            rt::temp!(t_17, basic_string<i8>);
            Log(
                log_level::kInfo,
                kLog.p() as *const i8,
                c"final: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Self::StatusLine(t_17.p(), this);
                    t_17.live()
                })),
            );
        }
        if (*this).config_.component_stats {
            {
                rt::temp!(t_18, basic_string<i8>);
                Self::ComponentTables(t_18.p(), this, true);
                fputs(<basic_string<i8>>::__Cr_c_str_const_e0295(t_18.live()), *stderr.p());
            }
        }
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).failed_.base,
            memory_order_seq_cst,
        ) {
            Log(
                log_level::kError,
                kLog.p() as *const i8,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).failure_)),
            );
            return 1;
        }
        0
    }
}

/// Session-wide counters. Everything a worker does is accounted here (and,
/// per component, in the ComponentStats of mutators/generators/reducers).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStats {
    /// all target executions
    pub executions: atomic_usize,
    /// ... of fresh mutation results
    pub fuzz_executions: atomic_usize,
    /// outcome of fuzz executions
    pub succeeded: atomic_usize,
    pub failed: atomic_usize,
    pub timed_out: atomic_usize,
    pub crashed: atomic_usize,
    /// rejected by the V8 parser
    pub invalid: atomic_usize,
    /// mutator found nothing to do
    pub noop: atomic_usize,
    /// executions with new edges
    pub candidates: atomic_usize,
    /// candidates that failed determinism
    pub flaky: atomic_usize,
    pub corpus_added: atomic_usize,
    pub imports_total: atomic_usize,
    pub imports_added: atomic_usize,
    /// parse error / failed / timed out
    pub imports_failed: atomic_usize,
    /// ran fine, no new edges
    pub imports_redundant: atomic_usize,
    /// crashes reaching new crash edges
    pub unique_crashes: atomic_usize,
    pub duplicate_crashes: atomic_usize,
    /// Crashes of minimizer probes and determinism reruns (--harvest-crashes).
    pub harvested_crashes: atomic_usize,
    /// distinct signatures so far
    pub crash_signatures: atomic_usize,
    /// reproduced in a fresh target
    pub crashes_reproduced: atomic_usize,
    /// only with history
    pub crashes_state_dependent: atomic_usize,
    /// reproduced by the amplify step
    pub crashes_amplified: atomic_usize,
    /// plain d8 runs of the amplify step
    pub amplify_processes: atomic_usize,
    /// State-dependent crashes whose NAME.bundle.js crashed in a plain d8 run.
    pub crashes_bundled: atomic_usize,
    /// plain d8 runs of the bundles
    pub bundle_processes: atomic_usize,
    /// spent on history replays
    pub crash_replay_executions: atomic_usize,
    pub minimizer_tests: atomic_usize,
    pub minimizer_time_us: atomic_usize,
    pub minimizer_nodes_removed: atomic_usize,
    /// result failed verification
    pub minimizer_rejected: atomic_usize,
    pub rerun_executions: atomic_usize,
    /// instrumented runs
    pub explore_executions: atomic_usize,
    /// ... that produced a mutation
    pub explore_applied: atomic_usize,
    pub explore_timeouts: atomic_usize,
    pub exec_time_us: atomic_usize,
    /// AST nodes of executed mutants
    pub fuzz_nodes: atomic_usize,
    /// AST nodes of added corpus programs
    pub corpus_nodes: atomic_usize,
    pub mutation_time_us: atomic_usize,
    pub infrastructure_failures: atomic_usize,
}

impl FuzzerStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).executions = atomic_usize::__Cr_new_T_c444d(0);
        (*this).fuzz_executions = atomic_usize::__Cr_new_T_c444d(0);
        (*this).succeeded = atomic_usize::__Cr_new_T_c444d(0);
        (*this).failed = atomic_usize::__Cr_new_T_c444d(0);
        (*this).timed_out = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crashed = atomic_usize::__Cr_new_T_c444d(0);
        (*this).invalid = atomic_usize::__Cr_new_T_c444d(0);
        (*this).noop = atomic_usize::__Cr_new_T_c444d(0);
        (*this).candidates = atomic_usize::__Cr_new_T_c444d(0);
        (*this).flaky = atomic_usize::__Cr_new_T_c444d(0);
        (*this).corpus_added = atomic_usize::__Cr_new_T_c444d(0);
        (*this).imports_total = atomic_usize::__Cr_new_T_c444d(0);
        (*this).imports_added = atomic_usize::__Cr_new_T_c444d(0);
        (*this).imports_failed = atomic_usize::__Cr_new_T_c444d(0);
        (*this).imports_redundant = atomic_usize::__Cr_new_T_c444d(0);
        (*this).unique_crashes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).duplicate_crashes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).harvested_crashes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crash_signatures = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crashes_reproduced = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crashes_state_dependent = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crashes_amplified = atomic_usize::__Cr_new_T_c444d(0);
        (*this).amplify_processes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crashes_bundled = atomic_usize::__Cr_new_T_c444d(0);
        (*this).bundle_processes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).crash_replay_executions = atomic_usize::__Cr_new_T_c444d(0);
        (*this).minimizer_tests = atomic_usize::__Cr_new_T_c444d(0);
        (*this).minimizer_time_us = atomic_usize::__Cr_new_T_c444d(0);
        (*this).minimizer_nodes_removed = atomic_usize::__Cr_new_T_c444d(0);
        (*this).minimizer_rejected = atomic_usize::__Cr_new_T_c444d(0);
        (*this).rerun_executions = atomic_usize::__Cr_new_T_c444d(0);
        (*this).explore_executions = atomic_usize::__Cr_new_T_c444d(0);
        (*this).explore_applied = atomic_usize::__Cr_new_T_c444d(0);
        (*this).explore_timeouts = atomic_usize::__Cr_new_T_c444d(0);
        (*this).exec_time_us = atomic_usize::__Cr_new_T_c444d(0);
        (*this).fuzz_nodes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).corpus_nodes = atomic_usize::__Cr_new_T_c444d(0);
        (*this).mutation_time_us = atomic_usize::__Cr_new_T_c444d(0);
        (*this).infrastructure_failures = atomic_usize::__Cr_new_T_c444d(0);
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
    pub config_: FuzzConfig,
    pub stats_: FuzzerStats,
    /// per-stage counters
    pub stages_: StageTable,
    /// files written per stage
    pub captures_: [atomic_usize; kNumStages as usize],
    pub stop_: __Cr_atomic_d82f7<bool>,
    pub failed_: __Cr_atomic_d82f7<bool>,
    pub failure_: basic_string<i8>,
    pub failure_mutex_: mutex,
    pub coverage_: SharedCoverage,
    /// Coverage counters and change-based fuzzing (exec/coverage.h): the targets
    /// of --targets, the weight table that the rarity strategy reads, and the
    /// feature ranges for the statistics. Empty without coverage counters.
    pub targets_: vector_pair_u32_f64,
    pub focus_: vector_pair_u32_u32,
    pub feature_weights_: unique_ptr_FeatureWeights,
    /// Programs and features that KeepFocused() removed.
    pub unfocused_programs_: atomic_usize,
    pub unfocused_features_: atomic_usize,
    pub geometry_: Fuzzer_CoverageGeometry,
    pub target_flags_mutex_: mutex,
    pub target_flags_: vector_TargetFlagEntry,
    pub has_target_flags_: __Cr_atomic_d82f7<bool>,
    pub target_children_completed_: atomic_usize,
    pub target_children_hit_: atomic_usize,
    pub corpus_: unique_ptr_Corpus,
    pub mutators_: unique_ptr_MutatorSet,
    pub generators_: unique_ptr_GeneratorSet,
    pub minimizer_: unique_ptr_Minimizer,
    /// The configured reducer order (stages.minimize.reducers); empty: the
    /// default order.
    pub minimizer_reducers_: vector_Reducer_ptr,
    pub env_: *const Environment,
    /// owns env_ when introspected
    pub discovered_env_: unique_ptr_Environment,
    pub codegen_mutator_: *mut Mutator,
    pub prefix_mutator_: *mut Mutator,
    pub empty_program_: shared_ptr<Program, *const Program>,
    pub events_: JsonlWriter,
    pub start_ms_: usize,
    /// Import work queue, drained by the workers before they start fuzzing.
    pub import_files_: vector_string,
    pub next_import_: atomic_usize,
    pub workers_importing_: atomic_i32,
    pub crash_mutex_: mutex,
    pub crash_hashes_: unordered_set_usize,
    pub crash_signatures_: map_usize_SignatureInfo,
    /// the amplify step (5.8)
    pub amplifier_: unique_ptr_AmplifyStrategy,
    pub workers_: vector_unique_ptr_Worker,
}

impl rt::Destroy for Fuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Fuzzer) { Fuzzer::dtor(this) }
}

impl Fuzzer {
    /// Asks all workers to stop after their current step (signal-safe).
    #[inline]
    pub unsafe fn RequestStop(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).stop_.base, true, memory_order_release);
    }

    #[inline]
    pub unsafe fn stop_requested(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).stop_.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const FuzzConfig { &raw const (*this).config_ }

    #[inline]
    pub unsafe fn corpus(this: *mut Self) -> *mut Corpus { (*this).corpus_.op_deref() }

    #[inline]
    pub unsafe fn mutators(this: *mut Self) -> *mut MutatorSet { (*this).mutators_.op_deref() }

    #[inline]
    pub unsafe fn generators(this: *mut Self) -> *mut GeneratorSet { (*this).generators_.op_deref() }

    /// Target-guided `d8` flag state for change-based fuzzing.
    #[inline]
    pub unsafe fn SetTargetsForTest(this: *mut Self, targets: *mut vector_pair_u32_f64) {
        vector_pair_u32_f64::__Cr_op_assign_T_3184f(&raw mut (*this).targets_, targets);
    }

    #[inline]
    pub unsafe fn target_children_completed(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).target_children_completed_.base.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn target_children_hit(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).target_children_hit_.base.base,
            memory_order_acquire,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_CoverageGeometry {
    pub counters: bool,
    pub optimized_first: u32,
    pub optimized_count: u32,
    pub bucket_first: u32,
    pub features: u32,
    pub watched: u32,
}

impl Fuzzer_CoverageGeometry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { counters: false, optimized_first: 0, optimized_count: 0, bucket_first: 0, features: 0, watched: 0 }
    }
}

/// Target-guided d8 flag pool for change-based fuzzing with
/// randomize_d8_flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_TargetFlagEntry {
    pub args: vector_string,
    pub score: f64,
}

impl rt::Destroy for Fuzzer_TargetFlagEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Fuzzer_TargetFlagEntry) { Fuzzer_TargetFlagEntry::dtor(this) }
}

impl Fuzzer_TargetFlagEntry {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { args: vector_string::__Cr_new_T_8c437(&raw mut (*p1).args), score: (*p1).score }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).args, &raw mut (*p1).args);
        (*this).score = (*p1).score;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).args); }
}

/// Crash bookkeeping, by signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_SignatureInfo {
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

impl Fuzzer_SignatureInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).text);
        (*this).count = 0;
        (*this).saved = 0;
        (*this).minimized = 0;
        (*this).reproduced = 0;
        (*this).amplify = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).first_path);
        (*this).first_seen_sec = 0.0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first_path);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).text);
    }
}

/// What ProcessCrash should do with a crash, decided under crash_mutex_.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fuzzer_CrashDecision {
    /// this exact program was not seen crashing before
    pub new_source: bool,
    /// write the files
    pub save: bool,
    /// spend minimization budget on it
    pub minimize: bool,
    /// including this crash
    pub signature_count: i32,
}

impl Fuzzer_CrashDecision {
    #[inline]
    pub unsafe fn new() -> Self { Self { new_source: false, save: false, minimize: false, signature_count: 0 } }
}
