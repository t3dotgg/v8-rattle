// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/d8_flags.cc, experimental/redline/engine/d8_flags.h

use crate::experimental::redline::copies::lib::algorithm;
use crate::experimental::redline::copies::lib::algorithm::{remove_if_string, remove_if_string_2};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::imports::strtoll;
use crate::lib::algorithm::{any_of_string, find_if_string, iter_swap_string_wrap_iter};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, cmp_ptr, eq_wrap_iter, size_array_3};
use crate::lib::memory::allocator;
use crate::lib::string::{add, add_str, add_str_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};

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
    Tunable::construct(
        FLAGS_SINGLE_THREADED.p(),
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
    Tunable::construct(
        FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p(),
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
    Tunable::construct(
        FLAGS_NO_BASELINE_BATCH_COMPILATION.p(),
        string_view::of(c"flags.no_baseline_batch_compilation"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --no-baseline-batch-compilation"),
    );
}

pub static FLAGS_MAGLEV_FUTURE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_future() {
    Tunable::construct(
        FLAGS_MAGLEV_FUTURE.p(),
        string_view::of(c"flags.maglev_future"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-future"),
    );
}

pub static FLAGS_MAGLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_non_eager_inlining() {
    Tunable::construct(
        FLAGS_MAGLEV_NON_EAGER_INLINING.p(),
        string_view::of(c"flags.maglev_non_eager_inlining"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-non-eager-inlining"),
    );
}

pub static FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_eager_inlined_size_zero() {
    Tunable::construct(
        FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p(),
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
    Tunable::construct(
        FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p(),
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
    Tunable::construct(
        FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p(),
        string_view::of(c"flags.maglev_disable_builtin_reducers"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-disable-builtin-reducers"),
    );
}

pub static FLAGS_NO_MAGLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_untagged_phis() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p(),
        string_view::of(c"flags.no_maglev_untagged_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-untagged-phis"),
    );
}

pub static FLAGS_NO_MAGLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_LOOP_PEELING.p(),
        string_view::of(c"flags.no_maglev_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-loop-peeling"),
    );
}

pub static FLAGS_MAGLEV_ASSERT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert() {
    Tunable::construct(
        FLAGS_MAGLEV_ASSERT.p(),
        string_view::of(c"flags.maglev_assert"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-assert"),
    );
}

pub static FLAGS_MAGLEV_ASSERT_TYPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert_types() {
    Tunable::construct(
        FLAGS_MAGLEV_ASSERT_TYPES.p(),
        string_view::of(c"flags.maglev_assert_types"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --maglev-assert-types"),
    );
}

pub static FLAGS_OPTIMIZE_TO_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_optimize_to_maglev() {
    Tunable::construct(
        FLAGS_OPTIMIZE_TO_MAGLEV.p(),
        string_view::of(c"flags.optimize_to_maglev"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of --optimize-on-next-call-optimizes-to-maglev"),
    );
}

pub static FLAGS_STRESS_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_ic() {
    Tunable::construct(
        FLAGS_STRESS_IC.p(),
        string_view::of(c"flags.stress_ic"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-ic"),
    );
}

pub static FLAGS_VERIFY_HEAP: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_heap() {
    Tunable::construct(
        FLAGS_VERIFY_HEAP.p(),
        string_view::of(c"flags.verify_heap"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --verify-heap"),
    );
}

pub static FLAGS_PRIVATE_FIELD_BYTECODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_private_field_bytecodes() {
    Tunable::construct(
        FLAGS_PRIVATE_FIELD_BYTECODES.p(),
        string_view::of(c"flags.private_field_bytecodes"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of --private-field-bytecodes"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_zero() {
    Tunable::construct(FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p(), string_view::of(c"flags.turbolev_small_inlined_size_zero"), 0.3, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-small=0, so that small callees stay for the later inliner"));
}

pub static FLAGS_VERIFY_TURBOSHAFT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_turboshaft() {
    Tunable::construct(
        FLAGS_VERIFY_TURBOSHAFT.p(),
        string_view::of(c"flags.verify_turboshaft"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --verify-turboshaft"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_reductions() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p(),
        string_view::of(c"flags.turboshaft_verify_reductions"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turboshaft-verify-reductions"),
    );
}

pub static FLAGS_MAGLEV_RANGE_VERIFICATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_range_verification() {
    Tunable::construct(
        FLAGS_MAGLEV_RANGE_VERIFICATION.p(),
        string_view::of(c"flags.maglev_range_verification"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --maglev-range-verification"),
    );
}

pub static FLAGS_ALWAYS_OSR_FROM_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr_from_maglev() {
    Tunable::construct(
        FLAGS_ALWAYS_OSR_FROM_MAGLEV.p(),
        string_view::of(c"flags.always_osr_from_maglev"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --always-osr-from-maglev"),
    );
}

pub static FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_additive_safe_int_feedback() {
    Tunable::construct(
        FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p(),
        string_view::of(c"flags.no_additive_safe_int_feedback"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-additive-safe-int-feedback"),
    );
}

pub static FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_disable_builtin_reducers() {
    Tunable::construct(
        FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p(),
        string_view::of(c"flags.turbolev_disable_builtin_reducers"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --maglev-disable-builtin-reducers"),
    );
}

pub static FLAGS_NO_TURBOLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_untagged_phis() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p(),
        string_view::of(c"flags.no_turbolev_untagged_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-untagged-phis"),
    );
}

pub static FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_truncated_int32_phis() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p(),
        string_view::of(c"flags.no_turbolev_truncated_int32_phis"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-truncated-int32-phis"),
    );
}

pub static FLAGS_NO_TURBOLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_non_eager_inlining() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p(),
        string_view::of(c"flags.no_turbolev_non_eager_inlining"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-non-eager-inlining"),
    );
}

pub static FLAGS_NO_TURBOLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_LOOP_PEELING.p(),
        string_view::of(c"flags.no_turbolev_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-non-eager-loop-peeling"),
    );
}

pub static FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_osr_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p(),
        string_view::of(c"flags.no_turbolev_osr_loop_peeling"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbolev-eager-loop-peeling-osr"),
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_load_elimination() {
    Tunable::construct(
        FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p(),
        string_view::of(c"flags.no_turboshaft_load_elimination"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turboshaft-load-elimination"),
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_loop_unrolling() {
    Tunable::construct(
        FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p(),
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
    Tunable::construct(
        FLAGS_FUTURE.p(),
        string_view::of(c"flags.future"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --future: the staged V8 features"),
    );
}

pub static FLAGS_JIT_FUZZING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_jit_fuzzing() {
    Tunable::construct(
        FLAGS_JIT_FUZZING.p(),
        string_view::of(c"flags.jit_fuzzing"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of --jit-fuzzing: lower tier-up thresholds"),
    );
}

pub static FLAGS_NO_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_sparkplug() {
    Tunable::construct(
        FLAGS_NO_SPARKPLUG.p(),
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
    Tunable::construct(
        FLAGS_SHARED_STRINGS.p(),
        string_view::of(c"flags.shared_strings"),
        0.125,
        0.0,
        1.0,
        string_view::of(c"probability of --shared-strings: shared strings and shared heap"),
    );
}

pub static FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_proto_assign_seq_opt_count_one() {
    Tunable::construct(
        FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p(),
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
    Tunable::construct(
        FLAGS_VERIFY_BYTECODE_FULL.p(),
        string_view::of(c"flags.verify_bytecode_full"),
        0.335,
        0.0,
        1.0,
        string_view::of(c"probability of --verify-bytecode-full"),
    );
}

pub static FLAGS_VERIFY_BYTECODE_LIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_bytecode_light() {
    Tunable::construct(
        FLAGS_VERIFY_BYTECODE_LIGHT.p(),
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
    Tunable::construct(
        FLAGS_ASSERT_TYPES.p(),
        string_view::of(c"flags.assert_types"),
        0.0,
        0.0,
        1.0,
        string_view::of(c"probability of --assert-types"),
    );
}

pub static FLAGS_STRESS_LAZY_SOURCE_POSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy_source_positions() {
    Tunable::construct(
        FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p(),
        string_view::of(c"flags.stress_lazy_source_positions"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-lazy-source-positions"),
    );
}

pub static FLAGS_STRESS_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy() {
    Tunable::construct(
        FLAGS_STRESS_LAZY.p(),
        string_view::of(c"flags.stress_lazy"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-lazy"),
    );
}

pub static FLAGS_NO_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy() {
    Tunable::construct(
        FLAGS_NO_LAZY.p(),
        string_view::of(c"flags.no_lazy"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-lazy"),
    );
}

pub static FLAGS_NO_LAZY_EVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy_eval() {
    Tunable::construct(
        FLAGS_NO_LAZY_EVAL.p(),
        string_view::of(c"flags.no_lazy_eval"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-lazy-eval"),
    );
}

pub static FLAGS_ALWAYS_OSR: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr() {
    Tunable::construct(
        FLAGS_ALWAYS_OSR.p(),
        string_view::of(c"flags.always_osr"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --always-osr"),
    );
}

pub static FLAGS_ALWAYS_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_sparkplug() {
    Tunable::construct(
        FLAGS_ALWAYS_SPARKPLUG.p(),
        string_view::of(c"flags.always_sparkplug"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --always-sparkplug"),
    );
}

pub static FLAGS_FORCE_SLOW_PATH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_force_slow_path() {
    Tunable::construct(
        FLAGS_FORCE_SLOW_PATH.p(),
        string_view::of(c"flags.force_slow_path"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --force-slow-path"),
    );
}

pub static FLAGS_STRESS_GC_DURING_COMPILATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_gc_during_compilation() {
    Tunable::construct(
        FLAGS_STRESS_GC_DURING_COMPILATION.p(),
        string_view::of(c"flags.stress_gc_during_compilation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-gc-during-compilation"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT.p(),
        string_view::of(c"flags.invocation_count_for_feedback_allocation"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_min() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p(),
        string_view::of(c"flags.invocation_count_for_feedback_allocation_min"),
        0.0,
        0.0,
        1e03,
        string_view::of(c"smallest N of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_max() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p(),
        string_view::of(c"flags.invocation_count_for_feedback_allocation_max"),
        8.0,
        0.0,
        1e03,
        string_view::of(c"largest N of --invocation-count-for-feedback-allocation=N"),
    );
}

pub static FLAGS_DEOPT_EVERY_N_TIMES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_deopt_every_n_times() {
    Tunable::construct(
        FLAGS_DEOPT_EVERY_N_TIMES.p(),
        string_view::of(c"flags.deopt_every_n_times"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --deopt-every-n-times=N, with N from the list of Fuzzilli"),
    );
}

pub static FLAGS_NO_USE_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_use_ic() {
    Tunable::construct(
        FLAGS_NO_USE_IC.p(),
        string_view::of(c"flags.no_use_ic"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of --no-use-ic: the inline caches collect no feedback"),
    );
}

pub static FLAGS_DISABLE_LOOP_STACK_CHECKS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_disable_loop_stack_checks() {
    Tunable::construct(
        FLAGS_DISABLE_LOOP_STACK_CHECKS.p(),
        string_view::of(c"flags.disable_loop_stack_checks"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --disable-loop-stack-checks"),
    );
}

pub static FLAGS_STACK_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size() {
    Tunable::construct(
        FLAGS_STACK_SIZE.p(),
        string_view::of(c"flags.stack_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stack-size=N"),
    );
}

pub static FLAGS_STACK_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_min() {
    Tunable::construct(
        FLAGS_STACK_SIZE_MIN.p(),
        string_view::of(c"flags.stack_size_min"),
        54.0,
        54.0,
        984.0,
        string_view::of(c"smallest N of --stack-size=N, in KB"),
    );
}

pub static FLAGS_STACK_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_max() {
    Tunable::construct(
        FLAGS_STACK_SIZE_MAX.p(),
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
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE3.p(),
        string_view::of(c"flags.no_enable_sse3"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse3"),
    );
}

pub static FLAGS_NO_ENABLE_SSSE3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_ssse3() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSSE3.p(),
        string_view::of(c"flags.no_enable_ssse3"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-ssse3"),
    );
}

pub static FLAGS_NO_ENABLE_SSE41: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse41() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE41.p(),
        string_view::of(c"flags.no_enable_sse4_1"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse4-1"),
    );
}

pub static FLAGS_NO_ENABLE_SSE42: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse42() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE42.p(),
        string_view::of(c"flags.no_enable_sse4_2"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sse4-2"),
    );
}

pub static FLAGS_NO_ENABLE_AVX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx() {
    Tunable::construct(
        FLAGS_NO_ENABLE_AVX.p(),
        string_view::of(c"flags.no_enable_avx"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-avx"),
    );
}

pub static FLAGS_NO_ENABLE_AVX2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx2() {
    Tunable::construct(
        FLAGS_NO_ENABLE_AVX2.p(),
        string_view::of(c"flags.no_enable_avx2"),
        0.0083,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-avx2"),
    );
}

pub static FLAGS_NO_ENABLE_SAHF: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sahf() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SAHF.p(),
        string_view::of(c"flags.no_enable_sahf"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-sahf"),
    );
}

pub static FLAGS_NO_ENABLE_FMA3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_fma3() {
    Tunable::construct(
        FLAGS_NO_ENABLE_FMA3.p(),
        string_view::of(c"flags.no_enable_fma3"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-fma3"),
    );
}

pub static FLAGS_NO_ENABLE_BMI1: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi1() {
    Tunable::construct(
        FLAGS_NO_ENABLE_BMI1.p(),
        string_view::of(c"flags.no_enable_bmi1"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-bmi1"),
    );
}

pub static FLAGS_NO_ENABLE_BMI2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi2() {
    Tunable::construct(
        FLAGS_NO_ENABLE_BMI2.p(),
        string_view::of(c"flags.no_enable_bmi2"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-bmi2"),
    );
}

pub static FLAGS_NO_ENABLE_LZCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_lzcnt() {
    Tunable::construct(
        FLAGS_NO_ENABLE_LZCNT.p(),
        string_view::of(c"flags.no_enable_lzcnt"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --no-enable-lzcnt"),
    );
}

pub static FLAGS_NO_ENABLE_POPCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_popcnt() {
    Tunable::construct(
        FLAGS_NO_ENABLE_POPCNT.p(),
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
    Tunable::construct(
        FLAGS_NO_MAGLEV_INLINING.p(),
        string_view::of(c"flags.no_maglev_inlining"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-inlining"),
    );
}

pub static FLAGS_NO_MAGLEV_POLY_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_poly_calls() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_POLY_CALLS.p(),
        string_view::of(c"flags.no_maglev_poly_calls"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-poly-calls"),
    );
}

pub static FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_escape_analysis() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p(),
        string_view::of(c"flags.no_maglev_escape_analysis"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-escape-analysis"),
    );
}

pub static FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_optimistic_peeled_loops() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p(),
        string_view::of(c"flags.no_maglev_optimistic_peeled_loops"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-optimistic-peeled-loops"),
    );
}

pub static FLAGS_NO_MAGLEV_TRUNCATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_truncation() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_TRUNCATION.p(),
        string_view::of(c"flags.no_maglev_truncation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"probability of --no-maglev-truncation"),
    );
}

pub static FLAGS_NO_MAGLEV_CSE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_cse() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_CSE.p(),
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
    Tunable::construct(
        FLAGS_STRESS_COMPACTION.p(),
        string_view::of(c"flags.stress_compaction"),
        0.03,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-compaction"),
    );
}

pub static FLAGS_STRESS_COMPACTION_RANDOM: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_compaction_random() {
    Tunable::construct(
        FLAGS_STRESS_COMPACTION_RANDOM.p(),
        string_view::of(c"flags.stress_compaction_random"),
        0.03,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-compaction-random"),
    );
}

pub static FLAGS_STRESS_MARKING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking() {
    Tunable::construct(
        FLAGS_STRESS_MARKING.p(),
        string_view::of(c"flags.stress_marking"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_MARKING_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_min() {
    Tunable::construct(
        FLAGS_STRESS_MARKING_MIN.p(),
        string_view::of(c"flags.stress_marking_min"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_MARKING_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_max() {
    Tunable::construct(
        FLAGS_STRESS_MARKING_MAX.p(),
        string_view::of(c"flags.stress_marking_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --stress-marking=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE.p(),
        string_view::of(c"flags.stress_scavenge"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-scavenge=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_min() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE_MIN.p(),
        string_view::of(c"flags.stress_scavenge_min"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --stress-scavenge=N"),
    );
}

pub static FLAGS_STRESS_SCAVENGE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_max() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE_MAX.p(),
        string_view::of(c"flags.stress_scavenge_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --stress-scavenge=N"),
    );
}

pub static FLAGS_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval() {
    Tunable::construct(
        FLAGS_GC_INTERVAL.p(),
        string_view::of(c"flags.gc_interval"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability of --gc-interval=N"),
    );
}

pub static FLAGS_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_min() {
    Tunable::construct(
        FLAGS_GC_INTERVAL_MIN.p(),
        string_view::of(c"flags.gc_interval_min"),
        1e02,
        1.0,
        1e06,
        string_view::of(c"smallest N of --gc-interval=N"),
    );
}

pub static FLAGS_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_max() {
    Tunable::construct(
        FLAGS_GC_INTERVAL_MAX.p(),
        string_view::of(c"flags.gc_interval_max"),
        1e04,
        1.0,
        1e06,
        string_view::of(c"largest N of --gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL.p(),
        string_view::of(c"flags.random_gc_interval"),
        0.02,
        0.0,
        1.0,
        string_view::of(c"probability of --random-gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_min() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL_MIN.p(),
        string_view::of(c"flags.random_gc_interval_min"),
        1e03,
        1.0,
        1e06,
        string_view::of(c"smallest N of --random-gc-interval=N"),
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_max() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL_MAX.p(),
        string_view::of(c"flags.random_gc_interval_max"),
        1e04,
        1.0,
        1e06,
        string_view::of(c"largest N of --random-gc-interval=N"),
    );
}

pub static FLAGS_STRESS_FLUSH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_flush_code() {
    Tunable::construct(
        FLAGS_STRESS_FLUSH_CODE.p(),
        string_view::of(c"flags.stress_flush_code"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-flush-code"),
    );
}

pub static FLAGS_NO_FLUSH_BYTECODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_flush_bytecode() {
    Tunable::construct(
        FLAGS_NO_FLUSH_BYTECODE.p(),
        string_view::of(c"flags.no_flush_bytecode"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --no-flush-bytecode"),
    );
}

pub static FLAGS_MINOR_MS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_minor_ms() {
    Tunable::construct(
        FLAGS_MINOR_MS.p(),
        string_view::of(c"flags.minor_ms"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --minor-ms"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_MODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_mode() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_MODE.p(),
        string_view::of(c"flags.scavenger_chaos_mode"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --scavenger-chaos-mode, together with --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_min() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p(),
        string_view::of(c"flags.scavenger_chaos_mode_threshold_min"),
        0.0,
        0.0,
        1e02,
        string_view::of(c"smallest N of --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_max() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p(),
        string_view::of(c"flags.scavenger_chaos_mode_threshold_max"),
        1e02,
        0.0,
        1e02,
        string_view::of(c"largest N of --scavenger-chaos-mode-threshold=N"),
    );
}

pub static FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_descriptor_array_trimming() {
    Tunable::construct(
        FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p(),
        string_view::of(c"flags.stress_descriptor_array_trimming"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-descriptor-array-trimming"),
    );
}

pub static FLAGS_STRESS_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_object_pinning() {
    Tunable::construct(
        FLAGS_STRESS_OBJECT_PINNING.p(),
        string_view::of(c"flags.stress_scavenger_conservative_object_pinning_random"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of --stress-scavenger-conservative-object-pinning-random"),
    );
}

pub static FLAGS_PRECISE_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_precise_object_pinning() {
    Tunable::construct(
        FLAGS_PRECISE_OBJECT_PINNING.p(),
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
    Tunable::construct(FLAGS_MAGLEV_AS_TOP_TIER.p(), string_view::of(c"flags.maglev_as_top_tier"), 0.5, 0.0, 1.0, string_view::of(c"Maglev profile: probability of --maglev-as-top-tier, when the d8 flags of the configuration have --no-turbofan"));
}

pub static FLAGS_MAGLEV_INLINE_API_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_inline_api_calls() {
    Tunable::construct(
        FLAGS_MAGLEV_INLINE_API_CALLS.p(),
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
    Tunable::construct(
        FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p(),
        string_view::of(c"flags.optimize_maglev_to_turbofan"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --optimize-maglev-optimizes-to-turbofan"),
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining() {
    Tunable::construct(
        FLAGS_STRESS_CONCURRENT_INLINING.p(),
        string_view::of(c"flags.stress_concurrent_inlining"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --stress-concurrent-inlining"),
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining_attach_code() {
    Tunable::construct(
        FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p(),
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
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH.p(),
        string_view::of(c"flags.concurrent_recompilation_queue_length"),
        0.04,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_min() {
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p(),
        string_view::of(c"flags.concurrent_recompilation_queue_length_min"),
        4.0,
        1.0,
        1e03,
        string_view::of(c"smallest N of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_max() {
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p(),
        string_view::of(c"flags.concurrent_recompilation_queue_length_max"),
        64.0,
        1.0,
        1e03,
        string_view::of(c"largest N of --concurrent-recompilation-queue-length=N"),
    );
}

pub static FLAGS_RECOMPILATION_DELAY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay() {
    Tunable::construct(FLAGS_RECOMPILATION_DELAY.p(), string_view::of(c"flags.concurrent_recompilation_delay"), 0.04, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --concurrent-recompilation-delay=N: a delay of N ms for each concurrent compilation job"));
}

pub static FLAGS_RECOMPILATION_DELAY_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_min() {
    Tunable::construct(
        FLAGS_RECOMPILATION_DELAY_MIN.p(),
        string_view::of(c"flags.concurrent_recompilation_delay_min"),
        1.0,
        0.0,
        1e04,
        string_view::of(c"smallest N of --concurrent-recompilation-delay=N"),
    );
}

pub static FLAGS_RECOMPILATION_DELAY_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_max() {
    Tunable::construct(
        FLAGS_RECOMPILATION_DELAY_MAX.p(),
        string_view::of(c"flags.concurrent_recompilation_delay_max"),
        5e02,
        0.0,
        1e04,
        string_view::of(c"largest N of --concurrent-recompilation-delay=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE.p(),
        string_view::of(c"flags.turbolev_inlined_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_min() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_MIN.p(),
        string_view::of(c"flags.turbolev_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_MAX.p(),
        string_view::of(c"flags.turbolev_inlined_size_max"),
        9.2e02,
        0.0,
        1e05,
        string_view::of(c"largest N of --max-inlined-bytecode-size=N"),
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative() {
    Tunable::construct(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p(), string_view::of(c"flags.turbolev_inlined_size_cumulative"), 1.0, 0.0, 1.0, string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-cumulative=N+M, when --max-inlined-bytecode-size=N is drawn"));
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p(),
        string_view::of(c"flags.turbolev_inlined_size_cumulative_extra_max"),
        9.2e02,
        0.0,
        1e05,
        string_view::of(c"largest M of --max-inlined-bytecode-size-cumulative=N+M"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p(),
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
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p(),
        string_view::of(c"flags.turbolev_small_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size-small=N"),
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p(),
        string_view::of(c"flags.turbolev_small_inlined_size_max"),
        54.0,
        0.0,
        1e05,
        string_view::of(c"largest N of --max-inlined-bytecode-size-small=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p(),
        string_view::of(c"flags.turbolev_heapnum_inlined_size"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_min() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p(),
        string_view::of(c"flags.turbolev_heapnum_inlined_size_min"),
        0.0,
        0.0,
        1e05,
        string_view::of(c"smallest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"),
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p(),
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
    Tunable::construct(
        FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p(),
        string_view::of(c"flags.no_maglev_range_analysis"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-maglev-range-analysis"),
    );
}

pub static FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_string_concat_escape_analysis() {
    Tunable::construct(
        FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p(),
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
    Tunable::construct(
        FLAGS_INSTRUCTION_SCHEDULING.p(),
        string_view::of(c"flags.turbo_instruction_scheduling"),
        0.075,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turbo-instruction-scheduling"),
    );
}

pub static FLAGS_STRESS_INSTRUCTION_SCHEDULING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_instruction_scheduling() {
    Tunable::construct(
        FLAGS_STRESS_INSTRUCTION_SCHEDULING.p(),
        string_view::of(c"flags.turbo_stress_instruction_scheduling"),
        0.075,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turbo-stress-instruction-scheduling"),
    );
}

pub static FLAGS_NO_TURBO_MOVE_OPTIMIZATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_move_optimization() {
    Tunable::construct(
        FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p(),
        string_view::of(c"flags.no_turbo_move_optimization"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-move-optimization"),
    );
}

pub static FLAGS_NO_TURBO_JT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_jt() {
    Tunable::construct(
        FLAGS_NO_TURBO_JT.p(),
        string_view::of(c"flags.no_turbo_jt"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-jt"),
    );
}

pub static FLAGS_NO_TURBO_STORE_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_store_elimination() {
    Tunable::construct(
        FLAGS_NO_TURBO_STORE_ELIMINATION.p(),
        string_view::of(c"flags.no_turbo_store_elimination"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-store-elimination"),
    );
}

pub static FLAGS_NO_TURBO_LOOP_ROTATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_loop_rotation() {
    Tunable::construct(
        FLAGS_NO_TURBO_LOOP_ROTATION.p(),
        string_view::of(c"flags.no_turbo_loop_rotation"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-loop-rotation"),
    );
}

pub static FLAGS_NO_TURBO_ALLOCATION_FOLDING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_allocation_folding() {
    Tunable::construct(
        FLAGS_NO_TURBO_ALLOCATION_FOLDING.p(),
        string_view::of(c"flags.no_turbo_allocation_folding"),
        0.025,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --no-turbo-allocation-folding"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_load_elimination() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p(),
        string_view::of(c"flags.turboshaft_verify_load_elimination"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"Turbolev profile: probability of --turboshaft-verify-load-elimination"),
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_taggedness() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p(),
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
    Tunable::construct(
        FLAGS_TARGET_GUIDED_CHANCE.p(),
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
    Tunable::construct(
        FLAGS_TARGET_GUIDED_WARMUP.p(),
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
    Tunable::construct(
        FLAGS_TARGET_MUTATE_CHANCE.p(),
        string_view::of(c"flags.target_mutate_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that target-guided flags are combined with a fresh random flag draw"),
    );
}

pub static FLAGS_TARGET_KEEP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_keep_chance() {
    Tunable::construct(
        FLAGS_TARGET_KEEP_CHANCE.p(),
        string_view::of(c"flags.target_keep_chance"),
        0.85,
        0.0,
        1.0,
        string_view::of(c"probability that CombineD8Flags keeps each flag of the base set"),
    );
}

pub static FLAGS_TARGET_TOURNAMENT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_tournament() {
    Tunable::construct(
        FLAGS_TARGET_TOURNAMENT.p(),
        string_view::of(c"flags.target_tournament"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"tournament size when picking target-hitting flags"),
    );
}

pub static FLAGS_TARGET_PROBE_EXECS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_probe_execs() {
    Tunable::construct(
        FLAGS_TARGET_PROBE_EXECS.p(),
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

pub unsafe fn flag_int_value(flag: *const string) -> isize {
    let eq = string::find_2(flag, b'=' as i8, 0);
    (if eq == usize::MAX {
        -1i64
    } else {
        strtoll(string::c_str(flag).add(eq).add(1), std::ptr::null_mut::<*mut i8>(), 10)
    }) as isize
}

pub unsafe fn contains_flag(list: *const vector<string, allocator<string>>, name: string_view) -> bool {
    any_of_string(
        vector::<string, allocator<string>>::begin(list),
        vector::<string, allocator<string>>::end(list),
        move |f: *const string| eq(name, string::to_string_view(f)),
    )
}

/// Removes duplicate, orphan and clashing flags from `flags`.
pub unsafe fn sanitize_d8_flags(
    flags: *mut vector<string, allocator<string>>,
    fixed_args: *const vector<string, allocator<string>>,
) {
    rt::scoped!(vector<string, allocator<string>>, deduped = vector::<string, allocator<string>>::new());
    vector::<string, allocator<string>>::reserve(&raw mut deduped, vector::<string, allocator<string>>::size(flags));
    for flag in rt::each(
        vector::<string, allocator<string>>::begin_mut(flags).__i,
        vector::<string, allocator<string>>::end_mut(flags).__i,
    ) {
        let prefix = flag_prefix(string::to_string_view(flag));
        let seen = algorithm::any_of_string(
            vector::<string, allocator<string>>::begin_mut(&raw mut deduped),
            vector::<string, allocator<string>>::end_mut(&raw mut deduped),
            move |existing: *const string| eq(flag_prefix(string::to_string_view(existing)), prefix),
        );
        if !seen {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut deduped, flag);
        }
    }
    vector::<string, allocator<string>>::assign_move_move(flags, &raw mut deduped);
    let has_fixed = move |name: string_view| contains_flag(fixed_args, name);
    let has_any = move |name: string_view| contains_flag(flags, name) || contains_flag(fixed_args, name);
    let remove_exact = move |name: string_view| {
        vector::<string, allocator<string>>::erase_wrap_iter_ptr___wrap_iter(
            flags,
            __wrap_iter::<*const string>::from_ptr(remove_if_string(
                vector::<string, allocator<string>>::begin_mut(flags),
                vector::<string, allocator<string>>::end_mut(flags),
                move |flag: *const string| eq(name, string::to_string_view(flag)),
            )),
            __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(flags)),
        );
    };
    let remove_prefix = move |prefix: string_view| {
        vector::<string, allocator<string>>::erase_wrap_iter_ptr___wrap_iter(
            flags,
            __wrap_iter::<*const string>::from_ptr(remove_if_string_2(
                vector::<string, allocator<string>>::begin_mut(flags),
                vector::<string, allocator<string>>::end_mut(flags),
                move |flag: *const string| eq(flag_prefix(string::to_string_view(flag)), prefix),
            )),
            __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(flags)),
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
    let size_it = find_if_string(
        vector::<string, allocator<string>>::begin_mut(flags),
        vector::<string, allocator<string>>::end_mut(flags),
        |flag: *const string| {
            eq(flag_prefix(string::to_string_view(flag)), string_view::of(c"--max-inlined-bytecode-size"))
        },
    );
    let cum_it = find_if_string(
        vector::<string, allocator<string>>::begin_mut(flags),
        vector::<string, allocator<string>>::end_mut(flags),
        |flag: *const string| {
            eq(flag_prefix(string::to_string_view(flag)), string_view::of(c"--max-inlined-bytecode-size-cumulative"))
        },
    );
    if !eq_wrap_iter::<string>(cum_it, vector::<string, allocator<string>>::end_mut(flags)) {
        if eq_wrap_iter::<string>(size_it, vector::<string, allocator<string>>::end_mut(flags))
            || flag_int_value(cum_it.deref()) < flag_int_value(size_it.deref())
        {
            vector::<string, allocator<string>>::erase(flags, __wrap_iter::<*const string>::from_ptr(cum_it));
        } else if lt_strong_ordering_2(cmp_ptr::<string>(cum_it, size_it), CmpUnspecifiedParam { _empty: 0 }) {
            iter_swap_string_wrap_iter(size_it, cum_it);
        }
    }
}

/// Parses "maglev" or "turbolev". Returns false for another name.
pub unsafe fn parse_d8_flag_profile(name: *const string, profile: *mut D8FlagProfile) -> bool {
    if eq_str(name, c"maglev".as_ptr()) {
        *profile = D8FlagProfile::Maglev;
        return true;
    }
    if eq_str(name, c"turbolev".as_ptr()) {
        *profile = D8FlagProfile::Turbolev;
        return true;
    }
    false
}

pub unsafe fn d8_flag_profile_name(profile: D8FlagProfile) -> *const i8 {
    if matches!(profile, D8FlagProfile::Turbolev) { c"turbolev".as_ptr() } else { c"maglev".as_ptr() }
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
    ret: *mut vector<string, allocator<string>>,
    rng: *mut Random,
    profile: D8FlagProfile,
    fixed_args: *const vector<string, allocator<string>>,
) {
    *ret = vector::<string, allocator<string>>::new();
    let _flags = rt::guard(ret);
    let maybe = move |probability: *const Tunable, mut flag: *const i8| -> bool {
        if Random::chance(rng, Tunable::call(probability)) {
            vector::<string, allocator<string>>::emplace_back_str(ret, &raw mut flag);
            return true;
        }
        false
    };
    // Adds FLAG=N, with N from min to max (both included).
    let add_value = move |flag: *const i8, min: isize, max: isize| {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        add(
            t_4.p(),
            {
                add_str_string(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(flag, rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    c"=".as_ptr(),
                );
                t_2.live()
            },
            {
                to_string_isize(t_3.p(), Random::range(rng, min, max));
                t_3.live()
            },
        );
        vector::<string, allocator<string>>::push_back(ret, t_4.live());
    };
    let maybe_value =
        move |probability: *const Tunable, flag: *const i8, min: *const Tunable, max: *const Tunable| -> bool {
            if !Random::chance(rng, Tunable::call(probability)) {
                return false;
            }
            add_value(flag, Tunable::as_int(min) as isize, Tunable::as_int(max) as isize);
            true
        };
    let single_threaded = maybe(FLAGS_SINGLE_THREADED.p(), c"--single-threaded".as_ptr())
        || contains_flag(fixed_args, string_view::of(c"--single-threaded"));
    let assert_types = maybe(FLAGS_ASSERT_TYPES.p(), c"--assert-types".as_ptr())
        || contains_flag(fixed_args, string_view::of(c"--assert-types"));
    maybe(FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p(), c"--no-lazy-feedback-allocation".as_ptr());
    maybe(FLAGS_NO_BASELINE_BATCH_COMPILATION.p(), c"--no-baseline-batch-compilation".as_ptr());
    maybe(FLAGS_PRIVATE_FIELD_BYTECODES.p(), c"--private-field-bytecodes".as_ptr());
    if matches!(profile, D8FlagProfile::Turbolev) {
        // Turbolev builds its graph with the Maglev graph builder, so the builtin
        // reducers of Maglev apply to it too.
        maybe(FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p(), c"--maglev-disable-builtin-reducers".as_ptr());
        let small_size_zero: bool =
            maybe(FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p(), c"--max-inlined-bytecode-size-small=0".as_ptr());
        maybe(FLAGS_VERIFY_TURBOSHAFT.p(), c"--verify-turboshaft".as_ptr());
        maybe(FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p(), c"--turboshaft-verify-reductions".as_ptr());
        maybe(FLAGS_MAGLEV_RANGE_VERIFICATION.p(), c"--maglev-range-verification".as_ptr());
        maybe(FLAGS_ALWAYS_OSR_FROM_MAGLEV.p(), c"--always-osr-from-maglev".as_ptr());
        maybe(FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p(), c"--no-additive-safe-int-feedback".as_ptr());
        maybe(FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p(), c"--no-turbolev-untagged-phis".as_ptr());
        maybe(FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p(), c"--no-turbolev-truncated-int32-phis".as_ptr());
        maybe(FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p(), c"--no-turbolev-non-eager-inlining".as_ptr());
        maybe(FLAGS_NO_TURBOLEV_LOOP_PEELING.p(), c"--no-turbolev-non-eager-loop-peeling".as_ptr());
        maybe(FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p(), c"--no-turbolev-eager-loop-peeling-osr".as_ptr());
        maybe(FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p(), c"--no-turboshaft-load-elimination".as_ptr());
        maybe(FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p(), c"--no-turboshaft-loop-unrolling".as_ptr());
        maybe(FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p(), c"--optimize-maglev-optimizes-to-turbofan".as_ptr());
        // --single-threaded and --assert-types turn off concurrent compilation. V8
        // also resets flags with a warning when concurrent inlining is on.
        if !single_threaded && !assert_types {
            maybe(FLAGS_STRESS_CONCURRENT_INLINING.p(), c"--stress-concurrent-inlining".as_ptr());
            maybe(
                FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p(),
                c"--stress-concurrent-inlining-attach-code".as_ptr(),
            );
        }
        maybe_value(
            FLAGS_RECOMPILATION_QUEUE_LENGTH.p(),
            c"--concurrent-recompilation-queue-length".as_ptr(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p(),
        );
        maybe_value(
            FLAGS_RECOMPILATION_DELAY.p(),
            c"--concurrent-recompilation-delay".as_ptr(),
            FLAGS_RECOMPILATION_DELAY_MIN.p(),
            FLAGS_RECOMPILATION_DELAY_MAX.p(),
        );
        // The inlining limits of the bytecode budget fuzzer of V8. The cumulative
        // limit is N+M, where N is the limit for one function.
        if Random::chance(rng, Tunable::call(FLAGS_TURBOLEV_INLINED_SIZE.p())) {
            let size = Random::range(
                rng,
                Tunable::as_int(FLAGS_TURBOLEV_INLINED_SIZE_MIN.p()) as isize,
                Tunable::as_int(FLAGS_TURBOLEV_INLINED_SIZE_MAX.p()) as isize,
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str(t_2.p(), c"--max-inlined-bytecode-size=".as_ptr(), {
                    to_string_isize(t.p(), size);
                    t.live()
                });
                vector::<string, allocator<string>>::push_back(ret, t_2.live());
            }
            if Random::chance(rng, Tunable::call(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p())) {
                add_value(
                    c"--max-inlined-bytecode-size-cumulative".as_ptr(),
                    size,
                    size.wrapping_add(Tunable::as_int(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p()) as isize),
                );
            }
        }
        if !small_size_zero {
            maybe_value(
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p(),
                c"--max-inlined-bytecode-size-small".as_ptr(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p(),
            );
        }
        maybe_value(
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p(),
            c"--max-inlined-bytecode-size-small-with-heapnum-in-out".as_ptr(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p(),
        );
        maybe(FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p(), c"--no-maglev-range-analysis".as_ptr());
        maybe(FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p(), c"--no-turboshaft-string-concat-escape-analysis".as_ptr());
        maybe(FLAGS_INSTRUCTION_SCHEDULING.p(), c"--turbo-instruction-scheduling".as_ptr());
        maybe(FLAGS_STRESS_INSTRUCTION_SCHEDULING.p(), c"--turbo-stress-instruction-scheduling".as_ptr());
        maybe(FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p(), c"--no-turbo-move-optimization".as_ptr());
        maybe(FLAGS_NO_TURBO_JT.p(), c"--no-turbo-jt".as_ptr());
        maybe(FLAGS_NO_TURBO_STORE_ELIMINATION.p(), c"--no-turbo-store-elimination".as_ptr());
        maybe(FLAGS_NO_TURBO_LOOP_ROTATION.p(), c"--no-turbo-loop-rotation".as_ptr());
        maybe(FLAGS_NO_TURBO_ALLOCATION_FOLDING.p(), c"--no-turbo-allocation-folding".as_ptr());
        maybe(FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p(), c"--turboshaft-verify-load-elimination".as_ptr());
        maybe(FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p(), c"--turboshaft-verify-load-store-taggedness".as_ptr());
    } else {
        maybe(FLAGS_MAGLEV_FUTURE.p(), c"--maglev-future".as_ptr());
        if maybe(FLAGS_MAGLEV_NON_EAGER_INLINING.p(), c"--maglev-non-eager-inlining".as_ptr()) {
            // Without eager inlining, the calls stay for the later inliner.
            maybe(FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p(), c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr());
            maybe(FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p(), c"--max-maglev-inlined-bytecode-size-small=0".as_ptr());
        }
        maybe(FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p(), c"--maglev-disable-builtin-reducers".as_ptr());
        maybe(FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p(), c"--no-maglev-untagged-phis".as_ptr());
        maybe(FLAGS_NO_MAGLEV_LOOP_PEELING.p(), c"--no-maglev-loop-peeling".as_ptr());
        maybe(FLAGS_OPTIMIZE_TO_MAGLEV.p(), c"--optimize-on-next-call-optimizes-to-maglev".as_ptr());
        // Like Fuzzilli, draw --maglev-as-top-tier only after --no-turbofan.
        if contains_flag(fixed_args, string_view::of(c"--no-turbofan")) {
            maybe(FLAGS_MAGLEV_AS_TOP_TIER.p(), c"--maglev-as-top-tier".as_ptr());
        }
        maybe(FLAGS_MAGLEV_INLINE_API_CALLS.p(), c"--maglev-inline-api-calls".as_ptr());
    }
    // The flags of both profiles. Turbolev also reads the Maglev assertions in
    // its graph builder and in Turboshaft.
    maybe(FLAGS_MAGLEV_ASSERT.p(), c"--maglev-assert".as_ptr());
    maybe(FLAGS_MAGLEV_ASSERT_TYPES.p(), c"--maglev-assert-types".as_ptr());
    maybe(FLAGS_STRESS_IC.p(), c"--stress-ic".as_ptr());
    maybe(FLAGS_VERIFY_HEAP.p(), c"--verify-heap".as_ptr());
    maybe(FLAGS_FUTURE.p(), c"--future".as_ptr());
    maybe(FLAGS_JIT_FUZZING.p(), c"--jit-fuzzing".as_ptr());
    let no_sparkplug = maybe(FLAGS_NO_SPARKPLUG.p(), c"--no-sparkplug".as_ptr())
        || contains_flag(fixed_args, string_view::of(c"--no-sparkplug"));
    maybe(FLAGS_SHARED_STRINGS.p(), c"--shared-strings".as_ptr());
    maybe(FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p(), c"--proto-assign-seq-opt-count=1".as_ptr());
    let verify_roll = Random::double(rng);
    if verify_roll < Tunable::call(FLAGS_VERIFY_BYTECODE_FULL.p()) {
        vector::<string, allocator<string>>::emplace_back_i8_array::<23>(ret, rt::literal(b"--verify-bytecode-full\0"));
    } else if verify_roll
        < Tunable::call(FLAGS_VERIFY_BYTECODE_FULL.p()) + Tunable::call(FLAGS_VERIFY_BYTECODE_LIGHT.p())
    {
        vector::<string, allocator<string>>::emplace_back_i8_array::<24>(
            ret,
            rt::literal(b"--verify-bytecode-light\0"),
        );
    }
    maybe(FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p(), c"--stress-lazy-source-positions".as_ptr());
    maybe(FLAGS_STRESS_LAZY.p(), c"--stress-lazy".as_ptr());
    maybe(FLAGS_NO_LAZY.p(), c"--no-lazy".as_ptr());
    maybe(FLAGS_NO_LAZY_EVAL.p(), c"--no-lazy-eval".as_ptr());
    maybe(FLAGS_ALWAYS_OSR.p(), c"--always-osr".as_ptr());
    if !no_sparkplug {
        maybe(FLAGS_ALWAYS_SPARKPLUG.p(), c"--always-sparkplug".as_ptr());
    }
    maybe(FLAGS_FORCE_SLOW_PATH.p(), c"--force-slow-path".as_ptr());
    maybe(FLAGS_STRESS_GC_DURING_COMPILATION.p(), c"--stress-gc-during-compilation".as_ptr());
    maybe_value(
        FLAGS_FEEDBACK_ALLOCATION_COUNT.p(),
        c"--invocation-count-for-feedback-allocation".as_ptr(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p(),
    );
    if Random::chance(rng, Tunable::call(FLAGS_DEOPT_EVERY_N_TIMES.p())) {
        let n = *(DEOPT_EVERY_N_TIMES_VALUES.p() as *const i32)
            .add(Random::index(rng, size_array_3::<i32, 7>(DEOPT_EVERY_N_TIMES_VALUES.p())));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"--deopt-every-n-times=".as_ptr(), {
                to_string(t.p(), n);
                t.live()
            });
            vector::<string, allocator<string>>::push_back(ret, t_2.live());
        }
    }
    maybe(FLAGS_NO_USE_IC.p(), c"--no-use-ic".as_ptr());
    maybe(FLAGS_DISABLE_LOOP_STACK_CHECKS.p(), c"--disable-loop-stack-checks".as_ptr());
    maybe_value(FLAGS_STACK_SIZE.p(), c"--stack-size".as_ptr(), FLAGS_STACK_SIZE_MIN.p(), FLAGS_STACK_SIZE_MAX.p());
    maybe(FLAGS_NO_ENABLE_SSE3.p(), c"--no-enable-sse3".as_ptr());
    maybe(FLAGS_NO_ENABLE_SSSE3.p(), c"--no-enable-ssse3".as_ptr());
    maybe(FLAGS_NO_ENABLE_SSE41.p(), c"--no-enable-sse4-1".as_ptr());
    maybe(FLAGS_NO_ENABLE_SSE42.p(), c"--no-enable-sse4-2".as_ptr());
    maybe(FLAGS_NO_ENABLE_AVX.p(), c"--no-enable-avx".as_ptr());
    maybe(FLAGS_NO_ENABLE_AVX2.p(), c"--no-enable-avx2".as_ptr());
    maybe(FLAGS_NO_ENABLE_SAHF.p(), c"--no-enable-sahf".as_ptr());
    maybe(FLAGS_NO_ENABLE_FMA3.p(), c"--no-enable-fma3".as_ptr());
    maybe(FLAGS_NO_ENABLE_BMI1.p(), c"--no-enable-bmi1".as_ptr());
    maybe(FLAGS_NO_ENABLE_BMI2.p(), c"--no-enable-bmi2".as_ptr());
    maybe(FLAGS_NO_ENABLE_LZCNT.p(), c"--no-enable-lzcnt".as_ptr());
    maybe(FLAGS_NO_ENABLE_POPCNT.p(), c"--no-enable-popcnt".as_ptr());
    maybe(FLAGS_NO_MAGLEV_INLINING.p(), c"--no-maglev-inlining".as_ptr());
    maybe(FLAGS_NO_MAGLEV_POLY_CALLS.p(), c"--no-maglev-poly-calls".as_ptr());
    maybe(FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p(), c"--no-maglev-escape-analysis".as_ptr());
    maybe(FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p(), c"--no-maglev-optimistic-peeled-loops".as_ptr());
    maybe(FLAGS_NO_MAGLEV_TRUNCATION.p(), c"--no-maglev-truncation".as_ptr());
    maybe(FLAGS_NO_MAGLEV_CSE.p(), c"--no-maglev-cse".as_ptr());
    maybe(FLAGS_STRESS_COMPACTION.p(), c"--stress-compaction".as_ptr());
    maybe(FLAGS_STRESS_COMPACTION_RANDOM.p(), c"--stress-compaction-random".as_ptr());
    maybe_value(
        FLAGS_STRESS_MARKING.p(),
        c"--stress-marking".as_ptr(),
        FLAGS_STRESS_MARKING_MIN.p(),
        FLAGS_STRESS_MARKING_MAX.p(),
    );
    maybe_value(
        FLAGS_STRESS_SCAVENGE.p(),
        c"--stress-scavenge".as_ptr(),
        FLAGS_STRESS_SCAVENGE_MIN.p(),
        FLAGS_STRESS_SCAVENGE_MAX.p(),
    );
    maybe_value(FLAGS_GC_INTERVAL.p(), c"--gc-interval".as_ptr(), FLAGS_GC_INTERVAL_MIN.p(), FLAGS_GC_INTERVAL_MAX.p());
    maybe_value(
        FLAGS_RANDOM_GC_INTERVAL.p(),
        c"--random-gc-interval".as_ptr(),
        FLAGS_RANDOM_GC_INTERVAL_MIN.p(),
        FLAGS_RANDOM_GC_INTERVAL_MAX.p(),
    );
    maybe(FLAGS_STRESS_FLUSH_CODE.p(), c"--stress-flush-code".as_ptr());
    maybe(FLAGS_NO_FLUSH_BYTECODE.p(), c"--no-flush-bytecode".as_ptr());
    maybe(FLAGS_MINOR_MS.p(), c"--minor-ms".as_ptr());
    if maybe(FLAGS_SCAVENGER_CHAOS_MODE.p(), c"--scavenger-chaos-mode".as_ptr()) {
        add_value(
            c"--scavenger-chaos-mode-threshold".as_ptr(),
            Tunable::as_int(FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p()) as isize,
            Tunable::as_int(FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p()) as isize,
        );
    }
    maybe(FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p(), c"--stress-descriptor-array-trimming".as_ptr());
    maybe(FLAGS_STRESS_OBJECT_PINNING.p(), c"--stress-scavenger-conservative-object-pinning-random".as_ptr());
    maybe(FLAGS_PRECISE_OBJECT_PINNING.p(), c"--precise-object-pinning".as_ptr());
    sanitize_d8_flags(ret, fixed_args);
    core::mem::forget(_flags);
}

/// Combines a target-hitting flag set `base` with a fresh random flag draw
/// `extra`. Keeps each flag of `base` with probability flags.target_keep_chance,
/// appends new flags from `extra`, and removes orphan or clashing flags.
pub unsafe fn combine_d8_flags(
    ret: *mut vector<string, allocator<string>>,
    base: *const vector<string, allocator<string>>,
    extra: *const vector<string, allocator<string>>,
    rng: *mut Random,
    fixed_args: *const vector<string, allocator<string>>,
) {
    *ret = vector::<string, allocator<string>>::new();
    let _combined = rt::guard(ret);
    for flag in rt::each(
        vector::<string, allocator<string>>::begin(base).__i,
        vector::<string, allocator<string>>::end(base).__i,
    ) {
        if Random::chance(rng, Tunable::call(FLAGS_TARGET_KEEP_CHANCE.p())) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, flag);
        }
    }
    for flag in rt::each(
        vector::<string, allocator<string>>::begin(extra).__i,
        vector::<string, allocator<string>>::end(extra).__i,
    ) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, flag);
    }
    sanitize_d8_flags(ret, fixed_args);
    core::mem::forget(_combined);
}

pub unsafe fn target_guided_chance() -> f64 { Tunable::call(FLAGS_TARGET_GUIDED_CHANCE.p()) }

pub unsafe fn target_guided_warmup() -> i32 { Tunable::as_int(FLAGS_TARGET_GUIDED_WARMUP.p()) }

/// Multiplies `target_guided_chance()` by `(1 - hit_rate)` after
/// `completed_children` reaches `target_guided_warmup()`.
pub unsafe fn effective_target_guided_chance(completed_children: usize, hit_children: usize) -> f64 {
    let base = Tunable::call(FLAGS_TARGET_GUIDED_CHANCE.p());
    let warmup = (Tunable::as_int(FLAGS_TARGET_GUIDED_WARMUP.p()) as isize).max(0) as usize;
    if completed_children == 0 || completed_children < warmup {
        return base;
    }
    let hit_rate: f64 = rt::clamp(hit_children as f64 / completed_children as f64, 0.0f64, 1.0f64);
    base * (1.0 - hit_rate)
}

pub unsafe fn target_mutate_chance() -> f64 { Tunable::call(FLAGS_TARGET_MUTATE_CHANCE.p()) }

pub unsafe fn target_tournament() -> i32 { Tunable::as_int(FLAGS_TARGET_TOURNAMENT.p()) }

pub unsafe fn target_probe_execs() -> i32 { Tunable::as_int(FLAGS_TARGET_PROBE_EXECS.p()) }
