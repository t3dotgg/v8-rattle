// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/d8_flags.cc, experimental/redline/engine/d8_flags.h

use std::ptr;
use crate::experimental::redline::copies::lib::algorithm::{remove_if_string, remove_if_string_2};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::imports::strtoll;
use crate::lib::algorithm::{any_of, any_of_ptr, find_if_3, iter_swap_string_wrap_iter};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, cmp, eq_wrap_iter, size_array_4};
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_string, add_string_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};
use rt::{Place as _, Ptr, Text as _};

/// The flag profiles of random_d8_flags. Both profiles draw the common tier-up,
/// checking and bytecode flags, the flags of the Maglev graph builder, the CPU
/// feature flags and the garbage collection stress flags. Maglev adds Maglev
/// features and inlining limits.
/// Turbolev adds the Turbolev, Turboshaft and backend features, the inlining
/// limits of Turbolev, the concurrent recompilation flags and the
/// --stress-concurrent-inlining flags.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum D8FlagProfile {
    Maglev,
    Turbolev,
}

/// --single-threaded stops the background compiler and GC tasks, so it can hide
/// bugs in concurrent code. Thus the default probability is 0.
pub static FLAGS_SINGLE_THREADED: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_single_threaded() {
    FLAGS_SINGLE_THREADED.p().construct(
        string_view::of(c"flags.single_threaded"),
        0.0,
        0.0,
        1.0,
        string_view::of(
            c"probability of --single-threaded: synchronous tier-up compilation without background threads",
        ),
    );
}

pub static FLAGS_NO_LAZY_FEEDBACK_ALLOCATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy_feedback_allocation() {
    FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p().construct(
        string_view::of(c"flags.no_lazy_feedback_allocation"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability of --no-lazy-feedback-allocation: a function gets its feedback vector at its first call",
        ),
    );
}

pub static FLAGS_NO_BASELINE_BATCH_COMPILATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_baseline_batch_compilation() {
    FLAGS_NO_BASELINE_BATCH_COMPILATION.p().construct(
        string_view::of(c"flags.no_baseline_batch_compilation"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --no-baseline-batch-compilation"),
    );
}

pub static FLAGS_MAGLEV_FUTURE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_future() {
    FLAGS_MAGLEV_FUTURE.p().construct(
        string_view::of(c"flags.maglev_future"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-future"),
    );
}

pub static FLAGS_MAGLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_non_eager_inlining() {
    FLAGS_MAGLEV_NON_EAGER_INLINING.p().construct(
        string_view::of(c"flags.maglev_non_eager_inlining"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-non-eager-inlining"),
    );
}

pub static FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_eager_inlined_size_zero() {
    FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p().construct(
        string_view::of(c"flags.maglev_eager_inlined_size_zero"),
        0.35,
        0.0,
        1.0,
        string_view::of(
            c"probability of --max-maglev-eager-inlined-bytecode-size=0, when --maglev-non-eager-inlining is on",
        ),
    );
}

pub static FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_small_inlined_size_zero() {
    FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p().construct(
        string_view::of(c"flags.maglev_small_inlined_size_zero"),
        0.25,
        0.0,
        1.0,
        string_view::of(
            c"probability of --max-maglev-inlined-bytecode-size-small=0, when --maglev-non-eager-inlining is on",
        ),
    );
}

pub static FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_disable_builtin_reducers() {
    FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p().construct(
        string_view::of(c"flags.maglev_disable_builtin_reducers"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-disable-builtin-reducers"),
    );
}

pub static FLAGS_NO_MAGLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_untagged_phis() {
    FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p().construct(
        string_view::of(c"flags.no_maglev_untagged_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-untagged-phis"),
    );
}

pub static FLAGS_NO_MAGLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_loop_peeling() {
    FLAGS_NO_MAGLEV_LOOP_PEELING.p().construct(
        string_view::of(c"flags.no_maglev_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-loop-peeling"),
    );
}

pub static FLAGS_MAGLEV_ASSERT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert() {
    FLAGS_MAGLEV_ASSERT.p().construct(
        string_view::of(c"flags.maglev_assert"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-assert"),
    );
}

pub static FLAGS_MAGLEV_ASSERT_TYPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert_types() {
    FLAGS_MAGLEV_ASSERT_TYPES.p().construct(
        string_view::of(c"flags.maglev_assert_types"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-assert-types"),
    );
}

pub static FLAGS_OPTIMIZE_TO_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_optimize_to_maglev() {
    FLAGS_OPTIMIZE_TO_MAGLEV.p().construct(
        string_view::of(c"flags.optimize_to_maglev"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of --optimize-on-next-call-optimizes-to-maglev"),
    );
}

pub static FLAGS_STRESS_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_ic() {
    FLAGS_STRESS_IC.p().construct(
        string_view::of(c"flags.stress_ic"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-ic"),
    );
}

pub static FLAGS_VERIFY_HEAP: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_heap() {
    FLAGS_VERIFY_HEAP.p().construct(
        string_view::of(c"flags.verify_heap"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --verify-heap"),
    );
}

pub static FLAGS_PRIVATE_FIELD_BYTECODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_private_field_bytecodes() {
    FLAGS_PRIVATE_FIELD_BYTECODES.p().construct(
        string_view::of(c"flags.private_field_bytecodes"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of --private-field-bytecodes"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_zero() {
    FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p().construct(string_view::of(c"flags.turbolev_small_inlined_size_zero"), 0.3, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-small=0, so that small callees stay for the later inliner"));
}

pub static FLAGS_VERIFY_TURBOSHAFT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_turboshaft() {
    FLAGS_VERIFY_TURBOSHAFT.p().construct(
        string_view::of(c"flags.verify_turboshaft"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --verify-turboshaft"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_reductions() {
    FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p().construct(
        string_view::of(c"flags.turboshaft_verify_reductions"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turboshaft-verify-reductions"),
    );
}

pub static FLAGS_MAGLEV_RANGE_VERIFICATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_range_verification() {
    FLAGS_MAGLEV_RANGE_VERIFICATION.p().construct(
        string_view::of(c"flags.maglev_range_verification"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --maglev-range-verification"),
    );
}

pub static FLAGS_ALWAYS_OSR_FROM_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr_from_maglev() {
    FLAGS_ALWAYS_OSR_FROM_MAGLEV.p().construct(
        string_view::of(c"flags.always_osr_from_maglev"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --always-osr-from-maglev"),
    );
}

pub static FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_additive_safe_int_feedback() {
    FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p().construct(
        string_view::of(c"flags.no_additive_safe_int_feedback"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-additive-safe-int-feedback"),
    );
}

pub static FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_disable_builtin_reducers() {
    FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p().construct(
        string_view::of(c"flags.turbolev_disable_builtin_reducers"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --maglev-disable-builtin-reducers"),
    );
}

pub static FLAGS_NO_TURBOLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_untagged_phis() {
    FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p().construct(
        string_view::of(c"flags.no_turbolev_untagged_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-untagged-phis"),
    );
}

pub static FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_truncated_int32_phis() {
    FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p().construct(
        string_view::of(c"flags.no_turbolev_truncated_int32_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-truncated-int32-phis"),
    );
}

pub static FLAGS_NO_TURBOLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_non_eager_inlining() {
    FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p().construct(
        string_view::of(c"flags.no_turbolev_non_eager_inlining"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-non-eager-inlining"),
    );
}

pub static FLAGS_NO_TURBOLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_loop_peeling() {
    FLAGS_NO_TURBOLEV_LOOP_PEELING.p().construct(
        string_view::of(c"flags.no_turbolev_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-non-eager-loop-peeling"),
    );
}

pub static FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_osr_loop_peeling() {
    FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p().construct(
        string_view::of(c"flags.no_turbolev_osr_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-eager-loop-peeling-osr"),
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_load_elimination() {
    FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p().construct(
        string_view::of(c"flags.no_turboshaft_load_elimination"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turboshaft-load-elimination"),
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_loop_unrolling() {
    FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p().construct(
        string_view::of(c"flags.no_turboshaft_loop_unrolling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turboshaft-loop-unrolling"),
    );
}

// The flags below come from the V8 profile of Fuzzilli (v8ProcessArgs in
// Sources/Fuzzilli/Profiles/V8CommonProfile.swift) and from the fuzz
// configurations of V8 (redline-generators skill, section 5). The default is
// the probability of Fuzzilli. Fuzzilli draws some flags only after a flag
// that a preset always sets, for example --no-turbofan. For these flags, the
// default is the probability after that flag, and Redline draws them only
// after that flag too. If Fuzzilli does not draw a
// flag, the default is the probability of the V8 configurations. The value
// ranges are the ranges of the same source.

/// Flags of both profiles: tier-up, deoptimization and code generation.
pub static FLAGS_FUTURE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_future() {
    FLAGS_FUTURE.p().construct(
        string_view::of(c"flags.future"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --future: the staged V8 features"),
    );
}

pub static FLAGS_JIT_FUZZING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_jit_fuzzing() {
    FLAGS_JIT_FUZZING.p().construct(
        string_view::of(c"flags.jit_fuzzing"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --jit-fuzzing: lower tier-up thresholds"),
    );
}

pub static FLAGS_NO_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_sparkplug() {
    FLAGS_NO_SPARKPLUG.p().construct(
        string_view::of(c"flags.no_sparkplug"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-sparkplug"),
    );
}

/// Fuzzilli picks `--shared-string-table` or `--shared-strings` with 0.25. V8
/// deprecated `--shared-string-table`, so `--shared-strings` keeps 0.125.
pub static FLAGS_SHARED_STRINGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_shared_strings() {
    FLAGS_SHARED_STRINGS.p().construct(
        string_view::of(c"flags.shared_strings"),
        0.125,
        0.0,
        1.0,
        string_view::of(c"probability of --shared-strings: shared strings and shared heap"),
    );
}

pub static FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_proto_assign_seq_opt_count_one() {
    FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p().construct(
        string_view::of(c"flags.proto_assign_seq_opt_count_one"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --proto-assign-seq-opt-count=1"),
    );
}

/// Fuzzilli picks `--verify-bytecode-light` or `--verify-bytecode-full` with
/// 0.67. Thus each flag has the probability 0.335, and a draw has at most one.
pub static FLAGS_VERIFY_BYTECODE_FULL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_bytecode_full() {
    FLAGS_VERIFY_BYTECODE_FULL.p().construct(
        string_view::of(c"flags.verify_bytecode_full"),
        0.335,
        0.0,
        1.0,
        string_view::of(c"probability of --verify-bytecode-full"),
    );
}

pub static FLAGS_VERIFY_BYTECODE_LIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_bytecode_light() {
    FLAGS_VERIFY_BYTECODE_LIGHT.p().construct(
        string_view::of(c"flags.verify_bytecode_light"),
        0.335,
        0.0,
        1.0,
        string_view::of(c"probability of --verify-bytecode-light"),
    );
}

/// Only the TypeAssertionsPhase of Turbofan reads --assert-types. The flag
/// also turns off concurrent recompilation, also for Maglev and Turbolev.
/// Thus the default probability is 0.
pub static FLAGS_ASSERT_TYPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_assert_types() {
    FLAGS_ASSERT_TYPES.p().construct(
        string_view::of(c"flags.assert_types"),
        0.0,
        0.0,
        1.0,
        string_view::of(c"probability of --assert-types"),
    );
}

pub static FLAGS_STRESS_LAZY_SOURCE_POSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy_source_positions() {
    FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p().construct(
        string_view::of(c"flags.stress_lazy_source_positions"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-lazy-source-positions"),
    );
}

pub static FLAGS_STRESS_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy() {
    FLAGS_STRESS_LAZY.p().construct(
        string_view::of(c"flags.stress_lazy"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-lazy"),
    );
}

pub static FLAGS_NO_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy() {
    FLAGS_NO_LAZY.p().construct(
        string_view::of(c"flags.no_lazy"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-lazy"),
    );
}

pub static FLAGS_NO_LAZY_EVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy_eval() {
    FLAGS_NO_LAZY_EVAL.p().construct(
        string_view::of(c"flags.no_lazy_eval"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-lazy-eval"),
    );
}

pub static FLAGS_ALWAYS_OSR: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr() {
    FLAGS_ALWAYS_OSR.p().construct(
        string_view::of(c"flags.always_osr"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --always-osr"),
    );
}

pub static FLAGS_ALWAYS_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_sparkplug() {
    FLAGS_ALWAYS_SPARKPLUG.p().construct(
        string_view::of(c"flags.always_sparkplug"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --always-sparkplug"),
    );
}

pub static FLAGS_FORCE_SLOW_PATH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_force_slow_path() {
    FLAGS_FORCE_SLOW_PATH.p().construct(
        string_view::of(c"flags.force_slow_path"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --force-slow-path"),
    );
}

pub static FLAGS_STRESS_GC_DURING_COMPILATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_gc_during_compilation() {
    FLAGS_STRESS_GC_DURING_COMPILATION.p().construct(
        string_view::of(c"flags.stress_gc_during_compilation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-gc-during-compilation"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count() {
    FLAGS_FEEDBACK_ALLOCATION_COUNT.p().construct(
        string_view::of(c"flags.invocation_count_for_feedback_allocation"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_min() {
    FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p().construct(
        string_view::of(c"flags.invocation_count_for_feedback_allocation_min"),
        0.0,
        0.0,
        1e03,
        string_view::of(c"smallest N of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_max() {
    FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p().construct(
        string_view::of(c"flags.invocation_count_for_feedback_allocation_max"),
        8.0,
        0.0,
        1e03,
        string_view::of(c"largest N of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_DEOPT_EVERY_N_TIMES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_deopt_every_n_times() {
    FLAGS_DEOPT_EVERY_N_TIMES.p().construct(
        string_view::of(c"flags.deopt_every_n_times"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --deopt-every-n-times=N, with N from the list of Fuzzilli"),
    );
}

pub static FLAGS_NO_USE_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_use_ic() {
    FLAGS_NO_USE_IC.p().construct(
        string_view::of(c"flags.no_use_ic"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --no-use-ic: the inline caches collect no feedback"),
    );
}

pub static FLAGS_DISABLE_LOOP_STACK_CHECKS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_disable_loop_stack_checks() {
    FLAGS_DISABLE_LOOP_STACK_CHECKS.p().construct(
        string_view::of(c"flags.disable_loop_stack_checks"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --disable-loop-stack-checks"),
    );
}

pub static FLAGS_STACK_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size() {
    FLAGS_STACK_SIZE.p().construct(
        string_view::of(c"flags.stack_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stack-size=N"),
    );
}

pub static FLAGS_STACK_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_min() {
    FLAGS_STACK_SIZE_MIN.p().construct(
        string_view::of(c"flags.stack_size_min"),
        54.0,
        54.0,
        984.0,
        string_view::of(c"smallest N of --stack-size=N, in KB"),
    );
}

pub static FLAGS_STACK_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_max() {
    FLAGS_STACK_SIZE_MAX.p().construct(
        string_view::of(c"flags.stack_size_max"),
        863.0,
        54.0,
        984.0,
        string_view::of(c"largest N of --stack-size=N, in KB"),
    );
}

/// Fuzzilli adds one of its six CPU feature flags with the probability 0.05.
/// Thus each of these flags has the probability 0.05 / 6, about 0.0083.
pub static FLAGS_NO_ENABLE_SSE3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse3() {
    FLAGS_NO_ENABLE_SSE3.p().construct(
        string_view::of(c"flags.no_enable_sse3"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse3"),
    );
}

pub static FLAGS_NO_ENABLE_SSSE3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_ssse3() {
    FLAGS_NO_ENABLE_SSSE3.p().construct(
        string_view::of(c"flags.no_enable_ssse3"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-ssse3"),
    );
}

pub static FLAGS_NO_ENABLE_SSE41: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse41() {
    FLAGS_NO_ENABLE_SSE41.p().construct(
        string_view::of(c"flags.no_enable_sse4_1"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse4-1"),
    );
}

pub static FLAGS_NO_ENABLE_SSE42: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse42() {
    FLAGS_NO_ENABLE_SSE42.p().construct(
        string_view::of(c"flags.no_enable_sse4_2"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse4-2"),
    );
}

pub static FLAGS_NO_ENABLE_AVX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx() {
    FLAGS_NO_ENABLE_AVX.p().construct(
        string_view::of(c"flags.no_enable_avx"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-avx"),
    );
}

pub static FLAGS_NO_ENABLE_AVX2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx2() {
    FLAGS_NO_ENABLE_AVX2.p().construct(
        string_view::of(c"flags.no_enable_avx2"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-avx2"),
    );
}

pub static FLAGS_NO_ENABLE_SAHF: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sahf() {
    FLAGS_NO_ENABLE_SAHF.p().construct(
        string_view::of(c"flags.no_enable_sahf"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sahf"),
    );
}

pub static FLAGS_NO_ENABLE_FMA3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_fma3() {
    FLAGS_NO_ENABLE_FMA3.p().construct(
        string_view::of(c"flags.no_enable_fma3"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-fma3"),
    );
}

pub static FLAGS_NO_ENABLE_BMI1: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi1() {
    FLAGS_NO_ENABLE_BMI1.p().construct(
        string_view::of(c"flags.no_enable_bmi1"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-bmi1"),
    );
}

pub static FLAGS_NO_ENABLE_BMI2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi2() {
    FLAGS_NO_ENABLE_BMI2.p().construct(
        string_view::of(c"flags.no_enable_bmi2"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-bmi2"),
    );
}

pub static FLAGS_NO_ENABLE_LZCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_lzcnt() {
    FLAGS_NO_ENABLE_LZCNT.p().construct(
        string_view::of(c"flags.no_enable_lzcnt"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-lzcnt"),
    );
}

pub static FLAGS_NO_ENABLE_POPCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_popcnt() {
    FLAGS_NO_ENABLE_POPCNT.p().construct(
        string_view::of(c"flags.no_enable_popcnt"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-popcnt"),
    );
}

/// Flags of both profiles: features of the Maglev graph builder. Turbolev
/// builds its graph with the Maglev graph builder, so these flags also change
/// the code of Turbolev.
pub static FLAGS_NO_MAGLEV_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_inlining() {
    FLAGS_NO_MAGLEV_INLINING.p().construct(
        string_view::of(c"flags.no_maglev_inlining"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-inlining"),
    );
}

pub static FLAGS_NO_MAGLEV_POLY_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_poly_calls() {
    FLAGS_NO_MAGLEV_POLY_CALLS.p().construct(
        string_view::of(c"flags.no_maglev_poly_calls"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-poly-calls"),
    );
}

pub static FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_escape_analysis() {
    FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p().construct(
        string_view::of(c"flags.no_maglev_escape_analysis"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-escape-analysis"),
    );
}

pub static FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_optimistic_peeled_loops() {
    FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p().construct(
        string_view::of(c"flags.no_maglev_optimistic_peeled_loops"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-optimistic-peeled-loops"),
    );
}

pub static FLAGS_NO_MAGLEV_TRUNCATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_truncation() {
    FLAGS_NO_MAGLEV_TRUNCATION.p().construct(
        string_view::of(c"flags.no_maglev_truncation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-truncation"),
    );
}

pub static FLAGS_NO_MAGLEV_CSE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_cse() {
    FLAGS_NO_MAGLEV_CSE.p().construct(
        string_view::of(c"flags.no_maglev_cse"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-cse"),
    );
}

/// Flags of both profiles: garbage collection at more points, so that
/// optimized code sees moved objects, trimmed descriptor arrays and flushed
/// code.
pub static FLAGS_STRESS_COMPACTION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_compaction() {
    FLAGS_STRESS_COMPACTION.p().construct(
        string_view::of(c"flags.stress_compaction"),
        0.03,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-compaction"),
    );
}

pub static FLAGS_STRESS_COMPACTION_RANDOM: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_compaction_random() {
    FLAGS_STRESS_COMPACTION_RANDOM.p().construct(
        string_view::of(c"flags.stress_compaction_random"),
        0.03,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-compaction-random"),
    );
}

pub static FLAGS_STRESS_MARKING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking() {
    FLAGS_STRESS_MARKING.p().construct(
        string_view::of(c"flags.stress_marking"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_MARKING_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_min() {
    FLAGS_STRESS_MARKING_MIN.p().construct(
        string_view::of(c"flags.stress_marking_min"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_MARKING_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_max() {
    FLAGS_STRESS_MARKING_MAX.p().construct(
        string_view::of(c"flags.stress_marking_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge() {
    FLAGS_STRESS_SCAVENGE.p().construct(
        string_view::of(c"flags.stress_scavenge"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-scavenge=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_min() {
    FLAGS_STRESS_SCAVENGE_MIN.p().construct(
        string_view::of(c"flags.stress_scavenge_min"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --stress-scavenge=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_max() {
    FLAGS_STRESS_SCAVENGE_MAX.p().construct(
        string_view::of(c"flags.stress_scavenge_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --stress-scavenge=N"),
    );
}

pub static FLAGS_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval() {
    FLAGS_GC_INTERVAL.p().construct(
        string_view::of(c"flags.gc_interval"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability of --gc-interval=N"),
    );
}

pub static FLAGS_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_min() {
    FLAGS_GC_INTERVAL_MIN.p().construct(
        string_view::of(c"flags.gc_interval_min"),
        1e02,
        1.0,
        1e06,
        string_view::of(c"smallest N of --gc-interval=N"),
    );
}

pub static FLAGS_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_max() {
    FLAGS_GC_INTERVAL_MAX.p().construct(
        string_view::of(c"flags.gc_interval_max"),
        1e04,
        1.0,
        1e06,
        string_view::of(c"largest N of --gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval() {
    FLAGS_RANDOM_GC_INTERVAL.p().construct(
        string_view::of(c"flags.random_gc_interval"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability of --random-gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_min() {
    FLAGS_RANDOM_GC_INTERVAL_MIN.p().construct(
        string_view::of(c"flags.random_gc_interval_min"),
        1e03,
        1.0,
        1e06,
        string_view::of(c"smallest N of --random-gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_max() {
    FLAGS_RANDOM_GC_INTERVAL_MAX.p().construct(
        string_view::of(c"flags.random_gc_interval_max"),
        1e04,
        1.0,
        1e06,
        string_view::of(c"largest N of --random-gc-interval=N"),
    );
}

pub static FLAGS_STRESS_FLUSH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_flush_code() {
    FLAGS_STRESS_FLUSH_CODE.p().construct(
        string_view::of(c"flags.stress_flush_code"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-flush-code"),
    );
}

pub static FLAGS_NO_FLUSH_BYTECODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_flush_bytecode() {
    FLAGS_NO_FLUSH_BYTECODE.p().construct(
        string_view::of(c"flags.no_flush_bytecode"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-flush-bytecode"),
    );
}

pub static FLAGS_MINOR_MS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_minor_ms() {
    FLAGS_MINOR_MS.p().construct(
        string_view::of(c"flags.minor_ms"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --minor-ms"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_MODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_mode() {
    FLAGS_SCAVENGER_CHAOS_MODE.p().construct(
        string_view::of(c"flags.scavenger_chaos_mode"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --scavenger-chaos-mode, together with --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_min() {
    FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p().construct(
        string_view::of(c"flags.scavenger_chaos_mode_threshold_min"),
        0.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_max() {
    FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p().construct(
        string_view::of(c"flags.scavenger_chaos_mode_threshold_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_descriptor_array_trimming() {
    FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p().construct(
        string_view::of(c"flags.stress_descriptor_array_trimming"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-descriptor-array-trimming"),
    );
}

pub static FLAGS_STRESS_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_object_pinning() {
    FLAGS_STRESS_OBJECT_PINNING.p().construct(
        string_view::of(c"flags.stress_scavenger_conservative_object_pinning_random"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-scavenger-conservative-object-pinning-random"),
    );
}

pub static FLAGS_PRECISE_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_precise_object_pinning() {
    FLAGS_PRECISE_OBJECT_PINNING.p().construct(
        string_view::of(c"flags.precise_object_pinning"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --precise-object-pinning"),
    );
}

/// Flags of the Maglev profile only.
pub static FLAGS_MAGLEV_AS_TOP_TIER: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_as_top_tier() {
    FLAGS_MAGLEV_AS_TOP_TIER.p().construct(string_view::of(c"flags.maglev_as_top_tier"), 0.5, 0.0, 1.0, string_view::of(c"Maglev profile: probability of --maglev-as-top-tier, when the d8 flags of the configuration have --no-turbofan"));
}

pub static FLAGS_MAGLEV_INLINE_API_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_inline_api_calls() {
    FLAGS_MAGLEV_INLINE_API_CALLS.p().construct(
        string_view::of(c"flags.maglev_inline_api_calls"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Maglev profile: probability of --maglev-inline-api-calls"),
    );
}

/// Flags of the Turbolev profile only.
pub static FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_optimize_maglev_to_turbofan() {
    FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p().construct(
        string_view::of(c"flags.optimize_maglev_to_turbofan"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --optimize-maglev-optimizes-to-turbofan"),
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining() {
    FLAGS_STRESS_CONCURRENT_INLINING.p().construct(
        string_view::of(c"flags.stress_concurrent_inlining"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --stress-concurrent-inlining"),
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining_attach_code() {
    FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p().construct(
        string_view::of(c"flags.stress_concurrent_inlining_attach_code"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --stress-concurrent-inlining-attach-code"),
    );
}

/// Only the compile dispatcher of Turbofan and Turbolev reads the two flags
/// below. Maglev has a different dispatcher.
pub static FLAGS_RECOMPILATION_QUEUE_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length() {
    FLAGS_RECOMPILATION_QUEUE_LENGTH.p().construct(
        string_view::of(c"flags.concurrent_recompilation_queue_length"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_min() {
    FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p().construct(
        string_view::of(c"flags.concurrent_recompilation_queue_length_min"),
        4.0,
        1.0,
        1e03,
        string_view::of(c"smallest N of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_max() {
    FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p().construct(
        string_view::of(c"flags.concurrent_recompilation_queue_length_max"),
        64.0,
        1.0,
        1e03,
        string_view::of(c"largest N of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_DELAY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay() {
    FLAGS_RECOMPILATION_DELAY.p().construct(string_view::of(c"flags.concurrent_recompilation_delay"), 0.04, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --concurrent-recompilation-delay=N: a delay of N ms for each concurrent compilation job"));
}

pub static FLAGS_RECOMPILATION_DELAY_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_min() {
    FLAGS_RECOMPILATION_DELAY_MIN.p().construct(
        string_view::of(c"flags.concurrent_recompilation_delay_min"),
        1.0,
        0.0,
        1e04,
        string_view::of(c"smallest N of --concurrent-recompilation-delay=N"),
    );
}

pub static FLAGS_RECOMPILATION_DELAY_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_max() {
    FLAGS_RECOMPILATION_DELAY_MAX.p().construct(
        string_view::of(c"flags.concurrent_recompilation_delay_max"),
        5e02,
        0.0,
        1e04,
        string_view::of(c"largest N of --concurrent-recompilation-delay=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size() {
    FLAGS_TURBOLEV_INLINED_SIZE.p().construct(
        string_view::of(c"flags.turbolev_inlined_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_min() {
    FLAGS_TURBOLEV_INLINED_SIZE_MIN.p().construct(
        string_view::of(c"flags.turbolev_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_max() {
    FLAGS_TURBOLEV_INLINED_SIZE_MAX.p().construct(
        string_view::of(c"flags.turbolev_inlined_size_max"),
        9.2e02,
        0.0,
        1e05,
        string_view::of(c"largest N of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative() {
    FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p().construct(string_view::of(c"flags.turbolev_inlined_size_cumulative"), 1.0, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-cumulative=N+M, when --max-inlined-bytecode-size=N is drawn"));
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative_max() {
    FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p().construct(
        string_view::of(c"flags.turbolev_inlined_size_cumulative_extra_max"),
        9.2e02,
        0.0,
        1e05,
        string_view::of(c"largest M of --max-inlined-bytecode-size-cumulative=N+M"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size() {
    FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p().construct(
        string_view::of(c"flags.turbolev_small_inlined_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(
            c"Turbolev profile: probability of --max-inlined-bytecode-size-small=N, when the size 0 is not drawn",
        ),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_min() {
    FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p().construct(
        string_view::of(c"flags.turbolev_small_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size-small=N"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_max() {
    FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p().construct(
        string_view::of(c"flags.turbolev_small_inlined_size_max"),
        54.0,
        0.0,
        1e05,
        string_view::of(c"largest N of --max-inlined-bytecode-size-small=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size() {
    FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p().construct(
        string_view::of(c"flags.turbolev_heapnum_inlined_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_min() {
    FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p().construct(
        string_view::of(c"flags.turbolev_heapnum_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_max() {
    FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p().construct(
        string_view::of(c"flags.turbolev_heapnum_inlined_size_max"),
        1.5e02,
        0.0,
        1e05,
        string_view::of(c"largest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"),
    );
}

/// Only Turbolev reads --maglev-range-analysis.
pub static FLAGS_NO_MAGLEV_RANGE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_range_analysis() {
    FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p().construct(
        string_view::of(c"flags.no_maglev_range_analysis"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-maglev-range-analysis"),
    );
}

pub static FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_string_concat_escape_analysis() {
    FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p().construct(
        string_view::of(c"flags.no_turboshaft_string_concat_escape_analysis"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turboshaft-string-concat-escape-analysis"),
    );
}

/// Fuzzilli draws each instruction scheduling flag with the probability 0.05
/// when Turbofan is on, and again with the probability 0.025.
pub static FLAGS_INSTRUCTION_SCHEDULING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_instruction_scheduling() {
    FLAGS_INSTRUCTION_SCHEDULING.p().construct(
        string_view::of(c"flags.turbo_instruction_scheduling"),
        0.075,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turbo-instruction-scheduling"),
    );
}

pub static FLAGS_STRESS_INSTRUCTION_SCHEDULING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_instruction_scheduling() {
    FLAGS_STRESS_INSTRUCTION_SCHEDULING.p().construct(
        string_view::of(c"flags.turbo_stress_instruction_scheduling"),
        0.075,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turbo-stress-instruction-scheduling"),
    );
}

pub static FLAGS_NO_TURBO_MOVE_OPTIMIZATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_move_optimization() {
    FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p().construct(
        string_view::of(c"flags.no_turbo_move_optimization"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-move-optimization"),
    );
}

pub static FLAGS_NO_TURBO_JT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_jt() {
    FLAGS_NO_TURBO_JT.p().construct(
        string_view::of(c"flags.no_turbo_jt"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-jt"),
    );
}

pub static FLAGS_NO_TURBO_STORE_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_store_elimination() {
    FLAGS_NO_TURBO_STORE_ELIMINATION.p().construct(
        string_view::of(c"flags.no_turbo_store_elimination"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-store-elimination"),
    );
}

pub static FLAGS_NO_TURBO_LOOP_ROTATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_loop_rotation() {
    FLAGS_NO_TURBO_LOOP_ROTATION.p().construct(
        string_view::of(c"flags.no_turbo_loop_rotation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-loop-rotation"),
    );
}

pub static FLAGS_NO_TURBO_ALLOCATION_FOLDING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_allocation_folding() {
    FLAGS_NO_TURBO_ALLOCATION_FOLDING.p().construct(
        string_view::of(c"flags.no_turbo_allocation_folding"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-allocation-folding"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_load_elimination() {
    FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p().construct(
        string_view::of(c"flags.turboshaft_verify_load_elimination"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turboshaft-verify-load-elimination"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_taggedness() {
    FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p().construct(
        string_view::of(c"flags.turboshaft_verify_load_store_taggedness"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turboshaft-verify-load-store-taggedness"),
    );
}

/// The values of --deopt-every-n-times=N in the V8 profile of Fuzzilli.
pub static DEOPT_EVERY_N_TIMES_VALUES: rt::Const<[i32; 7]> = rt::Const::new([100, 250, 500, 1000, 2500, 5000, 10000]);

pub static FLAGS_TARGET_GUIDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_guided_chance() {
    FLAGS_TARGET_GUIDED_CHANCE.p().construct(
        string_view::of(c"flags.target_guided_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(
            c"change-based fuzzing: probability that a new target process picks flags that reached target edges",
        ),
    );
}

pub static FLAGS_TARGET_GUIDED_WARMUP: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_guided_warmup() {
    FLAGS_TARGET_GUIDED_WARMUP.p().construct(
        string_view::of(c"flags.target_guided_warmup"),
        4.0,
        0.0,
        1e03,
        string_view::of(
            c"change-based fuzzing: completed children before flags.target_guided_chance scales with the miss rate",
        ),
    );
}

pub static FLAGS_TARGET_MUTATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_mutate_chance() {
    FLAGS_TARGET_MUTATE_CHANCE.p().construct(
        string_view::of(c"flags.target_mutate_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that target-guided flags are combined with a fresh random flag draw"),
    );
}

pub static FLAGS_TARGET_KEEP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_keep_chance() {
    FLAGS_TARGET_KEEP_CHANCE.p().construct(
        string_view::of(c"flags.target_keep_chance"),
        0.85,
        0.0,
        1.0,
        string_view::of(c"probability that CombineD8Flags keeps each flag of the base set"),
    );
}

pub static FLAGS_TARGET_TOURNAMENT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_tournament() {
    FLAGS_TARGET_TOURNAMENT.p().construct(
        string_view::of(c"flags.target_tournament"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"tournament size when picking target-hitting flags"),
    );
}

pub static FLAGS_TARGET_PROBE_EXECS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_probe_execs() {
    FLAGS_TARGET_PROBE_EXECS.p().construct(
        string_view::of(c"flags.target_probe_execs"),
        64.0,
        0.0,
        1e04,
        string_view::of(c"change-based fuzzing: executions without a target hit before a child respawns"),
    );
}

pub unsafe fn flag_prefix(flag: string_view) -> string_view {
    let eq = flag.find_i8(b'=' as i8, 0);
    if eq == usize::MAX { flag } else { flag.substr_i8(0, eq) }
}

pub unsafe fn flag_int_value(flag: Ptr<string>) -> isize {
    let eq = flag.find_2(b'=' as i8, 0);
    (if eq == usize::MAX { -1i64 } else { strtoll(flag.c_str().add(eq).add(1).raw(), ptr::null_mut(), 10) }) as isize
}

pub unsafe fn contains_flag(list: Ptr<vector<string, allocator<string>>>, name: string_view) -> bool {
    any_of(list.begin(), list.end(), move |f: Ptr<string>| eq(name, f.to_basic_string_view()))
}

/// Removes duplicate, orphan and clashing flags from `flags`.
pub unsafe fn sanitize_d8_flags(
    flags: Ptr<vector<string, allocator<string>>>,
    fixed_args: Ptr<vector<string, allocator<string>>>,
) {
    rt::scoped!(vector<string, allocator<string>>, deduped = vector::<string, allocator<string>>::new());
    deduped.reserve(flags.size());
    for flag in rt::each(flags.begin_mut().__i, flags.end_mut().__i) {
        let prefix = flag_prefix(flag.to_basic_string_view());
        let seen = any_of_ptr(deduped.begin_mut(), deduped.end_mut(), move |existing: Ptr<string>| {
            eq(flag_prefix(existing.to_basic_string_view()), prefix)
        });
        if !seen {
            deduped.push_back_copy_3(flag);
        }
    }
    flags.assign_move_move(deduped.p());
    let has_fixed = move |name: string_view| contains_flag(fixed_args, name);
    let has_any = move |name: string_view| contains_flag(flags, name) || contains_flag(fixed_args, name);
    let remove_exact = move |name: string_view| {
        flags.erase_wrap_iter_ptr___wrap_iter(
            __wrap_iter::from_ptr(remove_if_string(flags.begin_mut(), flags.end_mut(), move |flag: Ptr<string>| {
                eq(name, flag.to_basic_string_view())
            })),
            __wrap_iter::from_ptr(flags.end_mut()),
        );
    };
    let remove_prefix = move |prefix: string_view| {
        flags.erase_wrap_iter_ptr___wrap_iter(
            __wrap_iter::from_ptr(remove_if_string_2(flags.begin_mut(), flags.end_mut(), move |flag: Ptr<string>| {
                eq(flag_prefix(flag.to_basic_string_view()), prefix)
            })),
            __wrap_iter::from_ptr(flags.end_mut()),
        );
    };
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Thus it clashes with these flags.
    if has_any(string_view::of(c"--turbofan"))
        || has_any(string_view::of(c"--turbolev"))
        || has_any(string_view::of(c"--turbolev-future"))
        || has_any(string_view::of(c"--no-maglev"))
        || has_fixed(string_view::of(c"--jitless"))
        || has_fixed(string_view::of(c"--lite-mode"))
        || has_fixed(string_view::of(c"--disable-optimizing-compilers"))
    {
        remove_exact(string_view::of(c"--maglev-as-top-tier"));
    }
    if has_fixed(string_view::of(c"--stress-concurrent-inlining"))
        || has_fixed(string_view::of(c"--stress-concurrent-inlining-attach-code"))
    {
        remove_exact(string_view::of(c"--assert-types"));
        remove_exact(string_view::of(c"--single-threaded"));
        remove_exact(string_view::of(c"--maglev-as-top-tier"));
    }
    if has_any(string_view::of(c"--assert-types"))
        || has_any(string_view::of(c"--single-threaded"))
        || has_any(string_view::of(c"--no-concurrent-recompilation"))
        || has_any(string_view::of(c"--no-turbofan"))
        || has_any(string_view::of(c"--jitless"))
        || has_any(string_view::of(c"--lite-mode"))
        || has_any(string_view::of(c"--disable-optimizing-compilers"))
        || has_any(string_view::of(c"--maglev-as-top-tier"))
        || has_any(string_view::of(c"--turboshaft-assert-types"))
    {
        remove_exact(string_view::of(c"--stress-concurrent-inlining"));
        remove_exact(string_view::of(c"--stress-concurrent-inlining-attach-code"));
    }
    // --always-sparkplug turns --sparkplug back on, so keep at most one.
    if has_fixed(string_view::of(c"--always-sparkplug")) || has_fixed(string_view::of(c"--sparkplug")) {
        remove_exact(string_view::of(c"--no-sparkplug"));
    } else if has_any(string_view::of(c"--no-sparkplug")) || has_any(string_view::of(c"--jitless")) {
        remove_exact(string_view::of(c"--always-sparkplug"));
    }
    if has_fixed(string_view::of(c"--verify-bytecode-light"))
        || has_fixed(string_view::of(c"--no-verify-bytecode-full"))
    {
        remove_exact(string_view::of(c"--verify-bytecode-full"));
    }
    if has_any(string_view::of(c"--verify-bytecode-full")) || has_fixed(string_view::of(c"--no-verify-bytecode-light"))
    {
        remove_exact(string_view::of(c"--verify-bytecode-light"));
    }
    if has_fixed(string_view::of(c"--no-turbofan"))
        || has_fixed(string_view::of(c"--jitless"))
        || has_fixed(string_view::of(c"--lite-mode"))
        || has_fixed(string_view::of(c"--disable-optimizing-compilers"))
    {
        remove_exact(string_view::of(c"--always-osr-from-maglev"));
        remove_exact(string_view::of(c"--optimize-maglev-optimizes-to-turbofan"));
    }
    if has_fixed(string_view::of(c"--jitless"))
        || has_fixed(string_view::of(c"--lite-mode"))
        || has_fixed(string_view::of(c"--disable-optimizing-compilers"))
    {
        remove_exact(string_view::of(c"--maglev-future"));
        remove_exact(string_view::of(c"--verify-turboshaft"));
        remove_exact(string_view::of(c"--jit-fuzzing"));
    }
    if has_fixed(string_view::of(c"--no-turbofan")) && has_fixed(string_view::of(c"--no-maglev")) {
        remove_exact(string_view::of(c"--jit-fuzzing"));
    }
    if has_fixed(string_view::of(c"--max-lazy")) {
        remove_exact(string_view::of(c"--jit-fuzzing"));
        remove_exact(string_view::of(c"--no-lazy"));
    }
    if has_fixed(string_view::of(c"--sandbox-fuzzing")) || has_fixed(string_view::of(c"--sandbox-testing")) {
        remove_exact(string_view::of(c"--stress-lazy"));
        remove_exact(string_view::of(c"--stress-lazy-source-positions"));
    }
    if has_fixed(string_view::of(c"--empty-shared-heap")) {
        remove_exact(string_view::of(c"--shared-strings"));
    }
    if !has_any(string_view::of(c"--maglev-non-eager-inlining"))
        || has_fixed(string_view::of(c"--no-maglev-non-eager-inlining"))
    {
        remove_exact(string_view::of(c"--max-maglev-eager-inlined-bytecode-size=0"));
        remove_exact(string_view::of(c"--max-maglev-inlined-bytecode-size-small=0"));
    }
    if !has_any(string_view::of(c"--scavenger-chaos-mode")) || has_fixed(string_view::of(c"--no-scavenger-chaos-mode"))
    {
        remove_prefix(string_view::of(c"--scavenger-chaos-mode-threshold"));
    }
    let size_it = find_if_3(flags.begin_mut(), flags.end_mut(), |flag: Ptr<string>| {
        eq(flag_prefix(flag.to_basic_string_view()), string_view::of(c"--max-inlined-bytecode-size"))
    });
    let cum_it = find_if_3(flags.begin_mut(), flags.end_mut(), |flag: Ptr<string>| {
        eq(flag_prefix(flag.to_basic_string_view()), string_view::of(c"--max-inlined-bytecode-size-cumulative"))
    });
    if !eq_wrap_iter(cum_it, flags.end_mut()) {
        if eq_wrap_iter(size_it, flags.end_mut()) || flag_int_value(cum_it.deref()) < flag_int_value(size_it.deref()) {
            flags.erase(__wrap_iter::from_ptr(cum_it));
        } else if lt_strong_ordering_2(cmp(cum_it, size_it), CmpUnspecifiedParam { _empty: 0 }) {
            iter_swap_string_wrap_iter(size_it, cum_it);
        }
    }
}

/// Parses "maglev" or "turbolev". Returns false for another name.
pub unsafe fn parse_d8_flag_profile(name: Ptr<string>, profile: Ptr<D8FlagProfile>) -> bool {
    if eq_str(name, c"maglev".p()) {
        *profile.m() = D8FlagProfile::Maglev;
        return true;
    }
    if eq_str(name, c"turbolev".p()) {
        *profile.m() = D8FlagProfile::Turbolev;
        return true;
    }
    false
}

pub unsafe fn d8_flag_profile_name(profile: D8FlagProfile) -> Ptr<i8> {
    if matches!(profile, D8FlagProfile::Turbolev) { c"turbolev".p() } else { c"maglev".p() }
}

/// A random set of d8 flags for one target process, like the random part of
/// the V8 profile of Fuzzilli. The flags change how V8 compiles and checks
/// code: compiler features, inlining limits, assertions, tier-up, feedback
/// allocation and garbage collection. Each flag has a probability, which is a
/// tunable (flags.*). A flag with a value also has tunables for the range of
/// the value. A session with randomize_d8_flags draws a new set for each new
/// target process. The flags come before `fixed_args`, so that a flag of the
/// configuration wins. `random_d8_flags` drops flags that clash with `fixed_args`.
pub unsafe fn random_d8_flags(
    ret: Ptr<vector<string, allocator<string>>>,
    rng: Ptr<Random>,
    profile: D8FlagProfile,
    fixed_args: Ptr<vector<string, allocator<string>>>,
) {
    *ret.m() = vector::new();
    let _flags = rt::guard(ret);
    let maybe = move |probability: Ptr<Tunable>, mut flag: Ptr<i8>| -> bool {
        if rng.chance(probability.call()) {
            ret.emplace_back_with_arg_3::<Ptr<Ptr<i8>>, _>(flag.p());
            return true;
        }
        false
    };
    // Adds FLAG=N, with N from min to max (both included).
    let add_value = move |flag: Ptr<i8>, min: isize, max: isize| {
        rt::scoped!(string, t = string::with_value(flag, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c"=".p()));
        rt::temp!(t_3, string);
        rt::object!(
            string,
            t_4 = add_string_string(t_2, {
                to_string_isize(t_3.p().raw(), rng.range(min, max));
                t_3.live()
            })
        );
        ret.push_back(t_4);
    };
    let maybe_value = move |probability: Ptr<Tunable>, flag: Ptr<i8>, min: Ptr<Tunable>, max: Ptr<Tunable>| -> bool {
        if !rng.chance(probability.call()) {
            return false;
        }
        add_value(flag, min.as_int() as isize, max.as_int() as isize);
        true
    };
    let single_threaded = maybe(FLAGS_SINGLE_THREADED.p(), c"--single-threaded".p())
        || contains_flag(fixed_args, string_view::of(c"--single-threaded"));
    let assert_types = maybe(FLAGS_ASSERT_TYPES.p(), c"--assert-types".p())
        || contains_flag(fixed_args, string_view::of(c"--assert-types"));
    maybe(FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p(), c"--no-lazy-feedback-allocation".p());
    maybe(FLAGS_NO_BASELINE_BATCH_COMPILATION.p(), c"--no-baseline-batch-compilation".p());
    maybe(FLAGS_PRIVATE_FIELD_BYTECODES.p(), c"--private-field-bytecodes".p());
    if matches!(profile, D8FlagProfile::Turbolev) {
        // Turbolev builds its graph with the Maglev graph builder, so the builtin
        // reducers of Maglev apply to it too.
        maybe(FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p(), c"--maglev-disable-builtin-reducers".p());
        let small_size_zero: bool =
            maybe(FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p(), c"--max-inlined-bytecode-size-small=0".p());
        maybe(FLAGS_VERIFY_TURBOSHAFT.p(), c"--verify-turboshaft".p());
        maybe(FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p(), c"--turboshaft-verify-reductions".p());
        maybe(FLAGS_MAGLEV_RANGE_VERIFICATION.p(), c"--maglev-range-verification".p());
        maybe(FLAGS_ALWAYS_OSR_FROM_MAGLEV.p(), c"--always-osr-from-maglev".p());
        maybe(FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p(), c"--no-additive-safe-int-feedback".p());
        maybe(FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p(), c"--no-turbolev-untagged-phis".p());
        maybe(FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p(), c"--no-turbolev-truncated-int32-phis".p());
        maybe(FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p(), c"--no-turbolev-non-eager-inlining".p());
        maybe(FLAGS_NO_TURBOLEV_LOOP_PEELING.p(), c"--no-turbolev-non-eager-loop-peeling".p());
        maybe(FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p(), c"--no-turbolev-eager-loop-peeling-osr".p());
        maybe(FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p(), c"--no-turboshaft-load-elimination".p());
        maybe(FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p(), c"--no-turboshaft-loop-unrolling".p());
        maybe(FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p(), c"--optimize-maglev-optimizes-to-turbofan".p());
        // --single-threaded and --assert-types turn off concurrent compilation. V8
        // also resets flags with a warning when concurrent inlining is on.
        if !single_threaded && !assert_types {
            maybe(FLAGS_STRESS_CONCURRENT_INLINING.p(), c"--stress-concurrent-inlining".p());
            maybe(FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p(), c"--stress-concurrent-inlining-attach-code".p());
        }
        maybe_value(
            FLAGS_RECOMPILATION_QUEUE_LENGTH.p(),
            c"--concurrent-recompilation-queue-length".p(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p(),
        );
        maybe_value(
            FLAGS_RECOMPILATION_DELAY.p(),
            c"--concurrent-recompilation-delay".p(),
            FLAGS_RECOMPILATION_DELAY_MIN.p(),
            FLAGS_RECOMPILATION_DELAY_MAX.p(),
        );
        // The inlining limits of the bytecode budget fuzzer of V8. The cumulative
        // limit is N+M, where N is the limit for one function.
        if rng.chance(FLAGS_TURBOLEV_INLINED_SIZE.p().call()) {
            let size = rng.range(
                FLAGS_TURBOLEV_INLINED_SIZE_MIN.p().as_int() as isize,
                FLAGS_TURBOLEV_INLINED_SIZE_MAX.p().as_int() as isize,
            );
            {
                rt::temp!(t, string);
                to_string_isize(t.p().raw(), size);
                rt::object!(string, t_2 = add_str(c"--max-inlined-bytecode-size=".p(), t.live()));
                ret.push_back(t_2);
            }
            if rng.chance(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p().call()) {
                add_value(
                    c"--max-inlined-bytecode-size-cumulative".p(),
                    size,
                    size.wrapping_add(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p().as_int() as isize),
                );
            }
        }
        if !small_size_zero {
            maybe_value(
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p(),
                c"--max-inlined-bytecode-size-small".p(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p(),
            );
        }
        maybe_value(
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p(),
            c"--max-inlined-bytecode-size-small-with-heapnum-in-out".p(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p(),
        );
        maybe(FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p(), c"--no-maglev-range-analysis".p());
        maybe(FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p(), c"--no-turboshaft-string-concat-escape-analysis".p());
        maybe(FLAGS_INSTRUCTION_SCHEDULING.p(), c"--turbo-instruction-scheduling".p());
        maybe(FLAGS_STRESS_INSTRUCTION_SCHEDULING.p(), c"--turbo-stress-instruction-scheduling".p());
        maybe(FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p(), c"--no-turbo-move-optimization".p());
        maybe(FLAGS_NO_TURBO_JT.p(), c"--no-turbo-jt".p());
        maybe(FLAGS_NO_TURBO_STORE_ELIMINATION.p(), c"--no-turbo-store-elimination".p());
        maybe(FLAGS_NO_TURBO_LOOP_ROTATION.p(), c"--no-turbo-loop-rotation".p());
        maybe(FLAGS_NO_TURBO_ALLOCATION_FOLDING.p(), c"--no-turbo-allocation-folding".p());
        maybe(FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p(), c"--turboshaft-verify-load-elimination".p());
        maybe(FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p(), c"--turboshaft-verify-load-store-taggedness".p());
    } else {
        maybe(FLAGS_MAGLEV_FUTURE.p(), c"--maglev-future".p());
        if maybe(FLAGS_MAGLEV_NON_EAGER_INLINING.p(), c"--maglev-non-eager-inlining".p()) {
            // Without eager inlining, the calls stay for the later inliner.
            maybe(FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p(), c"--max-maglev-eager-inlined-bytecode-size=0".p());
            maybe(FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p(), c"--max-maglev-inlined-bytecode-size-small=0".p());
        }
        maybe(FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p(), c"--maglev-disable-builtin-reducers".p());
        maybe(FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p(), c"--no-maglev-untagged-phis".p());
        maybe(FLAGS_NO_MAGLEV_LOOP_PEELING.p(), c"--no-maglev-loop-peeling".p());
        maybe(FLAGS_OPTIMIZE_TO_MAGLEV.p(), c"--optimize-on-next-call-optimizes-to-maglev".p());
        // Like Fuzzilli, draw --maglev-as-top-tier only after --no-turbofan.
        if contains_flag(fixed_args, string_view::of(c"--no-turbofan")) {
            maybe(FLAGS_MAGLEV_AS_TOP_TIER.p(), c"--maglev-as-top-tier".p());
        }
        maybe(FLAGS_MAGLEV_INLINE_API_CALLS.p(), c"--maglev-inline-api-calls".p());
    }
    // The flags of both profiles. Turbolev also reads the Maglev assertions in
    // its graph builder and in Turboshaft.
    maybe(FLAGS_MAGLEV_ASSERT.p(), c"--maglev-assert".p());
    maybe(FLAGS_MAGLEV_ASSERT_TYPES.p(), c"--maglev-assert-types".p());
    maybe(FLAGS_STRESS_IC.p(), c"--stress-ic".p());
    maybe(FLAGS_VERIFY_HEAP.p(), c"--verify-heap".p());
    maybe(FLAGS_FUTURE.p(), c"--future".p());
    maybe(FLAGS_JIT_FUZZING.p(), c"--jit-fuzzing".p());
    let no_sparkplug = maybe(FLAGS_NO_SPARKPLUG.p(), c"--no-sparkplug".p())
        || contains_flag(fixed_args, string_view::of(c"--no-sparkplug"));
    maybe(FLAGS_SHARED_STRINGS.p(), c"--shared-strings".p());
    maybe(FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p(), c"--proto-assign-seq-opt-count=1".p());
    let verify_roll = rng.double();
    if verify_roll < FLAGS_VERIFY_BYTECODE_FULL.p().call() {
        ret.emplace_back_with_arg::<Ptr<[i8; 23]>, Ptr<[i8; 23]>>(Ptr::new(rt::literal(b"--verify-bytecode-full\0")));
    } else if verify_roll < FLAGS_VERIFY_BYTECODE_FULL.p().call() + FLAGS_VERIFY_BYTECODE_LIGHT.p().call() {
        ret.emplace_back_with_arg::<Ptr<[i8; 24]>, Ptr<[i8; 24]>>(Ptr::new(rt::literal(b"--verify-bytecode-light\0")));
    }
    maybe(FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p(), c"--stress-lazy-source-positions".p());
    maybe(FLAGS_STRESS_LAZY.p(), c"--stress-lazy".p());
    maybe(FLAGS_NO_LAZY.p(), c"--no-lazy".p());
    maybe(FLAGS_NO_LAZY_EVAL.p(), c"--no-lazy-eval".p());
    maybe(FLAGS_ALWAYS_OSR.p(), c"--always-osr".p());
    if !no_sparkplug {
        maybe(FLAGS_ALWAYS_SPARKPLUG.p(), c"--always-sparkplug".p());
    }
    maybe(FLAGS_FORCE_SLOW_PATH.p(), c"--force-slow-path".p());
    maybe(FLAGS_STRESS_GC_DURING_COMPILATION.p(), c"--stress-gc-during-compilation".p());
    maybe_value(
        FLAGS_FEEDBACK_ALLOCATION_COUNT.p(),
        c"--invocation-count-for-feedback-allocation".p(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p(),
    );
    if rng.chance(FLAGS_DEOPT_EVERY_N_TIMES.p().call()) {
        let n = *DEOPT_EVERY_N_TIMES_VALUES
            .p()
            .cast::<i32>()
            .add(rng.index(size_array_4::<i32, 7>(DEOPT_EVERY_N_TIMES_VALUES.p())));
        rt::temp!(t, string);
        to_string(t.p().raw(), n);
        rt::object!(string, t_2 = add_str(c"--deopt-every-n-times=".p(), t.live()));
        ret.push_back(t_2);
    }
    maybe(FLAGS_NO_USE_IC.p(), c"--no-use-ic".p());
    maybe(FLAGS_DISABLE_LOOP_STACK_CHECKS.p(), c"--disable-loop-stack-checks".p());
    maybe_value(FLAGS_STACK_SIZE.p(), c"--stack-size".p(), FLAGS_STACK_SIZE_MIN.p(), FLAGS_STACK_SIZE_MAX.p());
    maybe(FLAGS_NO_ENABLE_SSE3.p(), c"--no-enable-sse3".p());
    maybe(FLAGS_NO_ENABLE_SSSE3.p(), c"--no-enable-ssse3".p());
    maybe(FLAGS_NO_ENABLE_SSE41.p(), c"--no-enable-sse4-1".p());
    maybe(FLAGS_NO_ENABLE_SSE42.p(), c"--no-enable-sse4-2".p());
    maybe(FLAGS_NO_ENABLE_AVX.p(), c"--no-enable-avx".p());
    maybe(FLAGS_NO_ENABLE_AVX2.p(), c"--no-enable-avx2".p());
    maybe(FLAGS_NO_ENABLE_SAHF.p(), c"--no-enable-sahf".p());
    maybe(FLAGS_NO_ENABLE_FMA3.p(), c"--no-enable-fma3".p());
    maybe(FLAGS_NO_ENABLE_BMI1.p(), c"--no-enable-bmi1".p());
    maybe(FLAGS_NO_ENABLE_BMI2.p(), c"--no-enable-bmi2".p());
    maybe(FLAGS_NO_ENABLE_LZCNT.p(), c"--no-enable-lzcnt".p());
    maybe(FLAGS_NO_ENABLE_POPCNT.p(), c"--no-enable-popcnt".p());
    maybe(FLAGS_NO_MAGLEV_INLINING.p(), c"--no-maglev-inlining".p());
    maybe(FLAGS_NO_MAGLEV_POLY_CALLS.p(), c"--no-maglev-poly-calls".p());
    maybe(FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p(), c"--no-maglev-escape-analysis".p());
    maybe(FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p(), c"--no-maglev-optimistic-peeled-loops".p());
    maybe(FLAGS_NO_MAGLEV_TRUNCATION.p(), c"--no-maglev-truncation".p());
    maybe(FLAGS_NO_MAGLEV_CSE.p(), c"--no-maglev-cse".p());
    maybe(FLAGS_STRESS_COMPACTION.p(), c"--stress-compaction".p());
    maybe(FLAGS_STRESS_COMPACTION_RANDOM.p(), c"--stress-compaction-random".p());
    maybe_value(
        FLAGS_STRESS_MARKING.p(),
        c"--stress-marking".p(),
        FLAGS_STRESS_MARKING_MIN.p(),
        FLAGS_STRESS_MARKING_MAX.p(),
    );
    maybe_value(
        FLAGS_STRESS_SCAVENGE.p(),
        c"--stress-scavenge".p(),
        FLAGS_STRESS_SCAVENGE_MIN.p(),
        FLAGS_STRESS_SCAVENGE_MAX.p(),
    );
    maybe_value(FLAGS_GC_INTERVAL.p(), c"--gc-interval".p(), FLAGS_GC_INTERVAL_MIN.p(), FLAGS_GC_INTERVAL_MAX.p());
    maybe_value(
        FLAGS_RANDOM_GC_INTERVAL.p(),
        c"--random-gc-interval".p(),
        FLAGS_RANDOM_GC_INTERVAL_MIN.p(),
        FLAGS_RANDOM_GC_INTERVAL_MAX.p(),
    );
    maybe(FLAGS_STRESS_FLUSH_CODE.p(), c"--stress-flush-code".p());
    maybe(FLAGS_NO_FLUSH_BYTECODE.p(), c"--no-flush-bytecode".p());
    maybe(FLAGS_MINOR_MS.p(), c"--minor-ms".p());
    if maybe(FLAGS_SCAVENGER_CHAOS_MODE.p(), c"--scavenger-chaos-mode".p()) {
        add_value(
            c"--scavenger-chaos-mode-threshold".p(),
            FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p().as_int() as isize,
            FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p().as_int() as isize,
        );
    }
    maybe(FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p(), c"--stress-descriptor-array-trimming".p());
    maybe(FLAGS_STRESS_OBJECT_PINNING.p(), c"--stress-scavenger-conservative-object-pinning-random".p());
    maybe(FLAGS_PRECISE_OBJECT_PINNING.p(), c"--precise-object-pinning".p());
    sanitize_d8_flags(ret, fixed_args);
    core::mem::forget(_flags);
}

/// Combines a target-hitting flag set `base` with a fresh random flag draw
/// `extra`. Keeps each flag of `base` with probability flags.target_keep_chance,
/// appends new flags from `extra`, and removes orphan or clashing flags.
pub unsafe fn combine_d8_flags(
    ret: Ptr<vector<string, allocator<string>>>,
    base: Ptr<vector<string, allocator<string>>>,
    extra: Ptr<vector<string, allocator<string>>>,
    rng: Ptr<Random>,
    fixed_args: Ptr<vector<string, allocator<string>>>,
) {
    *ret.m() = vector::new();
    let _combined = rt::guard(ret);
    for flag in rt::each(base.begin().__i, base.end().__i) {
        if rng.chance(FLAGS_TARGET_KEEP_CHANCE.p().call()) {
            ret.push_back_copy_3(flag);
        }
    }
    for flag in rt::each(extra.begin().__i, extra.end().__i) {
        ret.push_back_copy_3(flag);
    }
    sanitize_d8_flags(ret, fixed_args);
    core::mem::forget(_combined);
}

pub unsafe fn target_guided_chance() -> f64 { FLAGS_TARGET_GUIDED_CHANCE.p().call() }

pub unsafe fn target_guided_warmup() -> i32 { FLAGS_TARGET_GUIDED_WARMUP.p().as_int() }

/// Multiplies `target_guided_chance()` by `(1 - hit_rate)` after
/// `completed_children` reaches `target_guided_warmup()`.
pub unsafe fn effective_target_guided_chance(completed_children: usize, hit_children: usize) -> f64 {
    let base = FLAGS_TARGET_GUIDED_CHANCE.p().call();
    let warmup = (FLAGS_TARGET_GUIDED_WARMUP.p().as_int() as isize).max(0) as usize;
    if completed_children == 0 || completed_children < warmup {
        return base;
    }
    let hit_rate: f64 = rt::clamp(hit_children as f64 / completed_children as f64, 0.0f64, 1.0f64);
    base * (1.0 - hit_rate)
}

pub unsafe fn target_mutate_chance() -> f64 { FLAGS_TARGET_MUTATE_CHANCE.p().call() }

pub unsafe fn target_tournament() -> i32 { FLAGS_TARGET_TOURNAMENT.p().as_int() }

pub unsafe fn target_probe_execs() -> i32 { FLAGS_TARGET_PROBE_EXECS.p().as_int() }
