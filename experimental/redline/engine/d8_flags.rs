// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/d8_flags.cc, experimental/redline/engine/d8_flags.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::builder;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::imports::strtoll;
use crate::lib::algorithm::{any_of, any_of_3, find_if_string, iter_swap_string_ptr___wrap_iter, remove_if_3, remove_if_4};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, cmp_ptr, eq_wrap_iter, size_array_3};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str_move, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::VectorStringAllocator;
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.single_threaded".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --single-threaded: synchronous tier-up compilation without background threads"
                .as_ptr(),
            __size: 92,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_LAZY_FEEDBACK_ALLOCATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy_feedback_allocation() {
    Tunable::construct(
        FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_lazy_feedback_allocation".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability of --no-lazy-feedback-allocation: a function gets its feedback vector at its first call"
                    .as_ptr(),
            __size: 99,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_BASELINE_BATCH_COMPILATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_baseline_batch_compilation() {
    Tunable::construct(
        FLAGS_NO_BASELINE_BATCH_COMPILATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_baseline_batch_compilation".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-baseline-batch-compilation".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_FUTURE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_future() {
    Tunable::construct(
        FLAGS_MAGLEV_FUTURE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_future".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --maglev-future".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_non_eager_inlining() {
    Tunable::construct(
        FLAGS_MAGLEV_NON_EAGER_INLINING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_non_eager_inlining".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --maglev-non-eager-inlining".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_eager_inlined_size_zero() {
    Tunable::construct(
        FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_eager_inlined_size_zero".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.35,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability of --max-maglev-eager-inlined-bytecode-size=0, when --maglev-non-eager-inlining is on"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_small_inlined_size_zero() {
    Tunable::construct(
        FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_small_inlined_size_zero".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability of --max-maglev-inlined-bytecode-size-small=0, when --maglev-non-eager-inlining is on"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_disable_builtin_reducers() {
    Tunable::construct(
        FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_disable_builtin_reducers".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --maglev-disable-builtin-reducers".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_untagged_phis() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_untagged_phis".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-untagged-phis".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_LOOP_PEELING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_loop_peeling".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-loop-peeling".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_ASSERT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert() {
    Tunable::construct(
        FLAGS_MAGLEV_ASSERT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_assert".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --maglev-assert".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_ASSERT_TYPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_assert_types() {
    Tunable::construct(
        FLAGS_MAGLEV_ASSERT_TYPES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_assert_types".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --maglev-assert-types".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_OPTIMIZE_TO_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_optimize_to_maglev() {
    Tunable::construct(
        FLAGS_OPTIMIZE_TO_MAGLEV.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.optimize_to_maglev".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --optimize-on-next-call-optimizes-to-maglev".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_ic() {
    Tunable::construct(
        FLAGS_STRESS_IC.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_ic".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-ic".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_VERIFY_HEAP: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_heap() {
    Tunable::construct(
        FLAGS_VERIFY_HEAP.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.verify_heap".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --verify-heap".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_PRIVATE_FIELD_BYTECODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_private_field_bytecodes() {
    Tunable::construct(
        FLAGS_PRIVATE_FIELD_BYTECODES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.private_field_bytecodes".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --private-field-bytecodes".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_zero() {
    Tunable::construct(FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"flags.turbolev_small_inlined_size_zero".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"Turbolev profile: probability of --max-inlined-bytecode-size-small=0, so that small callees stay for the later inliner".as_ptr(), __size: 118, _of: std::marker::PhantomData });
}

pub static FLAGS_VERIFY_TURBOSHAFT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_turboshaft() {
    Tunable::construct(
        FLAGS_VERIFY_TURBOSHAFT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.verify_turboshaft".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --verify-turboshaft".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_reductions() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turboshaft_verify_reductions".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --turboshaft-verify-reductions".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MAGLEV_RANGE_VERIFICATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_range_verification() {
    Tunable::construct(
        FLAGS_MAGLEV_RANGE_VERIFICATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_range_verification".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --maglev-range-verification".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_ALWAYS_OSR_FROM_MAGLEV: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr_from_maglev() {
    Tunable::construct(
        FLAGS_ALWAYS_OSR_FROM_MAGLEV.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.always_osr_from_maglev".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --always-osr-from-maglev".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_additive_safe_int_feedback() {
    Tunable::construct(
        FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_additive_safe_int_feedback".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-additive-safe-int-feedback".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_disable_builtin_reducers() {
    Tunable::construct(
        FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_disable_builtin_reducers".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --maglev-disable-builtin-reducers".as_ptr(),
            __size: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOLEV_UNTAGGED_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_untagged_phis() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbolev_untagged_phis".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbolev-untagged-phis".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_truncated_int32_phis() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbolev_truncated_int32_phis".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbolev-truncated-int32-phis".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOLEV_NON_EAGER_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_non_eager_inlining() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbolev_non_eager_inlining".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbolev-non-eager-inlining".as_ptr(),
            __size: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOLEV_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_LOOP_PEELING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbolev_loop_peeling".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbolev-non-eager-loop-peeling".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbolev_osr_loop_peeling() {
    Tunable::construct(
        FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbolev_osr_loop_peeling".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbolev-eager-loop-peeling-osr".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_load_elimination() {
    Tunable::construct(
        FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turboshaft_load_elimination".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turboshaft-load-elimination".as_ptr(),
            __size: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turboshaft_loop_unrolling() {
    Tunable::construct(
        FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turboshaft_loop_unrolling".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turboshaft-loop-unrolling".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.future".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --future: the staged V8 features".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_JIT_FUZZING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_jit_fuzzing() {
    Tunable::construct(
        FLAGS_JIT_FUZZING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.jit_fuzzing".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --jit-fuzzing: lower tier-up thresholds".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_sparkplug() {
    Tunable::construct(
        FLAGS_NO_SPARKPLUG.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_sparkplug".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-sparkplug".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli picks `--shared-string-table` or `--shared-strings` with 0.25. V8
/// deprecated `--shared-string-table`, so `--shared-strings` keeps 0.125.
pub static FLAGS_SHARED_STRINGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_shared_strings() {
    Tunable::construct(
        FLAGS_SHARED_STRINGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.shared_strings".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.125,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --shared-strings: shared strings and shared heap".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_proto_assign_seq_opt_count_one() {
    Tunable::construct(
        FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.proto_assign_seq_opt_count_one".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --proto-assign-seq-opt-count=1".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli picks `--verify-bytecode-light` or `--verify-bytecode-full` with
/// 0.67. Thus each flag has the probability 0.335, and a draw has at most one.
pub static FLAGS_VERIFY_BYTECODE_FULL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_bytecode_full() {
    Tunable::construct(
        FLAGS_VERIFY_BYTECODE_FULL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.verify_bytecode_full".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.335,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --verify-bytecode-full".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_VERIFY_BYTECODE_LIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_verify_bytecode_light() {
    Tunable::construct(
        FLAGS_VERIFY_BYTECODE_LIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.verify_bytecode_light".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.335,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --verify-bytecode-light".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

/// Only the TypeAssertionsPhase of Turbofan reads --assert-types. The flag
/// also turns off concurrent recompilation, also for Maglev and Turbolev.
/// Thus the default probability is 0.
pub static FLAGS_ASSERT_TYPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_assert_types() {
    Tunable::construct(
        FLAGS_ASSERT_TYPES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.assert_types".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --assert-types".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_LAZY_SOURCE_POSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy_source_positions() {
    Tunable::construct(
        FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_lazy_source_positions".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-lazy-source-positions".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_lazy() {
    Tunable::construct(
        FLAGS_STRESS_LAZY.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_lazy".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-lazy".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_LAZY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy() {
    Tunable::construct(
        FLAGS_NO_LAZY.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_lazy".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-lazy".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_LAZY_EVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_lazy_eval() {
    Tunable::construct(
        FLAGS_NO_LAZY_EVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_lazy_eval".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-lazy-eval".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_ALWAYS_OSR: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_osr() {
    Tunable::construct(
        FLAGS_ALWAYS_OSR.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.always_osr".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --always-osr".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_ALWAYS_SPARKPLUG: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_always_sparkplug() {
    Tunable::construct(
        FLAGS_ALWAYS_SPARKPLUG.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.always_sparkplug".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --always-sparkplug".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_FORCE_SLOW_PATH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_force_slow_path() {
    Tunable::construct(
        FLAGS_FORCE_SLOW_PATH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.force_slow_path".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --force-slow-path".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_GC_DURING_COMPILATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_gc_during_compilation() {
    Tunable::construct(
        FLAGS_STRESS_GC_DURING_COMPILATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_gc_during_compilation".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-gc-during-compilation".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.invocation_count_for_feedback_allocation".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --invocation-count-for-feedback-allocation=N".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_min() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.invocation_count_for_feedback_allocation_min".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --invocation-count-for-feedback-allocation=N".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_feedback_allocation_count_max() {
    Tunable::construct(
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.invocation_count_for_feedback_allocation_max".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --invocation-count-for-feedback-allocation=N".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_DEOPT_EVERY_N_TIMES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_deopt_every_n_times() {
    Tunable::construct(
        FLAGS_DEOPT_EVERY_N_TIMES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.deopt_every_n_times".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --deopt-every-n-times=N, with N from the list of Fuzzilli".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_USE_IC: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_use_ic() {
    Tunable::construct(
        FLAGS_NO_USE_IC.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_use_ic".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-use-ic: the inline caches collect no feedback".as_ptr(),
            __size: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_DISABLE_LOOP_STACK_CHECKS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_disable_loop_stack_checks() {
    Tunable::construct(
        FLAGS_DISABLE_LOOP_STACK_CHECKS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.disable_loop_stack_checks".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --disable-loop-stack-checks".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STACK_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size() {
    Tunable::construct(
        FLAGS_STACK_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stack_size".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stack-size=N".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STACK_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_min() {
    Tunable::construct(
        FLAGS_STACK_SIZE_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stack_size_min".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        54.0,
        54.0,
        984.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --stack-size=N, in KB".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STACK_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stack_size_max() {
    Tunable::construct(
        FLAGS_STACK_SIZE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stack_size_max".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        863.0,
        54.0,
        984.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --stack-size=N, in KB".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli adds one of its six CPU feature flags with the probability 0.05.
/// Thus each of these flags has the probability 0.05 / 6, about 0.0083.
pub static FLAGS_NO_ENABLE_SSE3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse3() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE3.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_sse3".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-sse3".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_SSSE3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_ssse3() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSSE3.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_ssse3".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-ssse3".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_SSE41: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse41() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE41.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_sse4_1".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-sse4-1".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_SSE42: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sse42() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SSE42.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_sse4_2".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-sse4-2".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_AVX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx() {
    Tunable::construct(
        FLAGS_NO_ENABLE_AVX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_avx".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-avx".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_AVX2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_avx2() {
    Tunable::construct(
        FLAGS_NO_ENABLE_AVX2.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_avx2".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.0083,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-avx2".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_SAHF: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_sahf() {
    Tunable::construct(
        FLAGS_NO_ENABLE_SAHF.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_sahf".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-sahf".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_FMA3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_fma3() {
    Tunable::construct(
        FLAGS_NO_ENABLE_FMA3.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_fma3".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-fma3".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_BMI1: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi1() {
    Tunable::construct(
        FLAGS_NO_ENABLE_BMI1.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_bmi1".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-bmi1".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_BMI2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_bmi2() {
    Tunable::construct(
        FLAGS_NO_ENABLE_BMI2.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_bmi2".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-bmi2".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_LZCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_lzcnt() {
    Tunable::construct(
        FLAGS_NO_ENABLE_LZCNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_lzcnt".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-lzcnt".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_ENABLE_POPCNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_enable_popcnt() {
    Tunable::construct(
        FLAGS_NO_ENABLE_POPCNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_enable_popcnt".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-enable-popcnt".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

/// Flags of both profiles: features of the Maglev graph builder. Turbolev
/// builds its graph with the Maglev graph builder, so these flags also change
/// the code of Turbolev.
pub static FLAGS_NO_MAGLEV_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_inlining() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_INLINING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_inlining".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-inlining".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_POLY_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_poly_calls() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_POLY_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_poly_calls".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-poly-calls".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_escape_analysis() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_escape_analysis".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-escape-analysis".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_optimistic_peeled_loops() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_optimistic_peeled_loops".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-optimistic-peeled-loops".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_TRUNCATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_truncation() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_TRUNCATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_truncation".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-truncation".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_MAGLEV_CSE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_cse() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_CSE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_cse".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-maglev-cse".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

/// Flags of both profiles: garbage collection at more points, so that
/// optimized code sees moved objects, trimmed descriptor arrays and flushed
/// code.
pub static FLAGS_STRESS_COMPACTION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_compaction() {
    Tunable::construct(
        FLAGS_STRESS_COMPACTION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_compaction".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        0.03,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-compaction".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_COMPACTION_RANDOM: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_compaction_random() {
    Tunable::construct(
        FLAGS_STRESS_COMPACTION_RANDOM.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_compaction_random".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.03,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-compaction-random".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_MARKING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking() {
    Tunable::construct(
        FLAGS_STRESS_MARKING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_marking".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        0.04,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-marking=N".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_MARKING_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_min() {
    Tunable::construct(
        FLAGS_STRESS_MARKING_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_marking_min".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --stress-marking=N".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_MARKING_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_marking_max() {
    Tunable::construct(
        FLAGS_STRESS_MARKING_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_marking_max".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        1e02,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --stress-marking=N".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_SCAVENGE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_scavenge".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        0.04,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-scavenge=N".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_SCAVENGE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_min() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_scavenge_min".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --stress-scavenge=N".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_SCAVENGE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_scavenge_max() {
    Tunable::construct(
        FLAGS_STRESS_SCAVENGE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_scavenge_max".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        1e02,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --stress-scavenge=N".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval() {
    Tunable::construct(
        FLAGS_GC_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.gc_interval".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        0.02,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --gc-interval=N".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_min() {
    Tunable::construct(
        FLAGS_GC_INTERVAL_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.gc_interval_min".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e06,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --gc-interval=N".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_gc_interval_max() {
    Tunable::construct(
        FLAGS_GC_INTERVAL_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.gc_interval_max".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
        1e04,
        1.0,
        1e06,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --gc-interval=N".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.random_gc_interval".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        0.02,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --random-gc-interval=N".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_min() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.random_gc_interval_min".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        1e03,
        1.0,
        1e06,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --random-gc-interval=N".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RANDOM_GC_INTERVAL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_random_gc_interval_max() {
    Tunable::construct(
        FLAGS_RANDOM_GC_INTERVAL_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.random_gc_interval_max".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        1e04,
        1.0,
        1e06,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --random-gc-interval=N".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_FLUSH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_flush_code() {
    Tunable::construct(
        FLAGS_STRESS_FLUSH_CODE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_flush_code".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-flush-code".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_FLUSH_BYTECODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_flush_bytecode() {
    Tunable::construct(
        FLAGS_NO_FLUSH_BYTECODE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_flush_bytecode".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --no-flush-bytecode".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_MINOR_MS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_minor_ms() {
    Tunable::construct(
        FLAGS_MINOR_MS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.minor_ms".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --minor-ms".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_SCAVENGER_CHAOS_MODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_mode() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_MODE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.scavenger_chaos_mode".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --scavenger-chaos-mode, together with --scavenger-chaos-mode-threshold=N".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_min() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.scavenger_chaos_mode_threshold_min".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --scavenger-chaos-mode-threshold=N".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_scavenger_chaos_threshold_max() {
    Tunable::construct(
        FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.scavenger_chaos_mode_threshold_max".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1e02,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --scavenger-chaos-mode-threshold=N".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_descriptor_array_trimming() {
    Tunable::construct(
        FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_descriptor_array_trimming".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-descriptor-array-trimming".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_object_pinning() {
    Tunable::construct(
        FLAGS_STRESS_OBJECT_PINNING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_scavenger_conservative_object_pinning_random".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --stress-scavenger-conservative-object-pinning-random".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_PRECISE_OBJECT_PINNING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_precise_object_pinning() {
    Tunable::construct(
        FLAGS_PRECISE_OBJECT_PINNING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.precise_object_pinning".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of --precise-object-pinning".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

/// Flags of the Maglev profile only.
pub static FLAGS_MAGLEV_AS_TOP_TIER: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_as_top_tier() {
    Tunable::construct(FLAGS_MAGLEV_AS_TOP_TIER.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"flags.maglev_as_top_tier".as_ptr(), __size: 24, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"Maglev profile: probability of --maglev-as-top-tier, when the d8 flags of the configuration have --no-turbofan".as_ptr(), __size: 110, _of: std::marker::PhantomData });
}

pub static FLAGS_MAGLEV_INLINE_API_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_maglev_inline_api_calls() {
    Tunable::construct(
        FLAGS_MAGLEV_INLINE_API_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.maglev_inline_api_calls".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Maglev profile: probability of --maglev-inline-api-calls".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

/// Flags of the Turbolev profile only.
pub static FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_optimize_maglev_to_turbofan() {
    Tunable::construct(
        FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.optimize_maglev_to_turbofan".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --optimize-maglev-optimizes-to-turbofan".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining() {
    Tunable::construct(
        FLAGS_STRESS_CONCURRENT_INLINING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_concurrent_inlining".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --stress-concurrent-inlining".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_concurrent_inlining_attach_code() {
    Tunable::construct(
        FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.stress_concurrent_inlining_attach_code".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --stress-concurrent-inlining-attach-code".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

/// Only the compile dispatcher of Turbofan and Turbolev reads the two flags
/// below. Maglev has a different dispatcher.
pub static FLAGS_RECOMPILATION_QUEUE_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length() {
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.concurrent_recompilation_queue_length".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.04,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --concurrent-recompilation-queue-length=N".as_ptr(),
            __size: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_min() {
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.concurrent_recompilation_queue_length_min".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --concurrent-recompilation-queue-length=N".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_queue_length_max() {
    Tunable::construct(
        FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.concurrent_recompilation_queue_length_max".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        64.0,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --concurrent-recompilation-queue-length=N".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RECOMPILATION_DELAY: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay() {
    Tunable::construct(FLAGS_RECOMPILATION_DELAY.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"flags.concurrent_recompilation_delay".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.04, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"Turbolev profile: probability of --concurrent-recompilation-delay=N: a delay of N ms for each concurrent compilation job".as_ptr(), __size: 120, _of: std::marker::PhantomData });
}

pub static FLAGS_RECOMPILATION_DELAY_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_min() {
    Tunable::construct(
        FLAGS_RECOMPILATION_DELAY_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.concurrent_recompilation_delay_min".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e04,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --concurrent-recompilation-delay=N".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_RECOMPILATION_DELAY_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_recompilation_delay_max() {
    Tunable::construct(
        FLAGS_RECOMPILATION_DELAY_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.concurrent_recompilation_delay_max".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        5e02,
        0.0,
        1e04,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --concurrent-recompilation-delay=N".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_inlined_size".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --max-inlined-bytecode-size=N".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_min() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_inlined_size_min".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --max-inlined-bytecode-size=N".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_inlined_size_max".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        9.2e02,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --max-inlined-bytecode-size=N".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative() {
    Tunable::construct(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"flags.turbolev_inlined_size_cumulative".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 1.0, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"Turbolev profile: probability of --max-inlined-bytecode-size-cumulative=N+M, when --max-inlined-bytecode-size=N is drawn".as_ptr(), __size: 120, _of: std::marker::PhantomData });
}

pub static FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_inlined_size_cumulative_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_inlined_size_cumulative_extra_max".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        9.2e02,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest M of --max-inlined-bytecode-size-cumulative=N+M".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_small_inlined_size".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"Turbolev profile: probability of --max-inlined-bytecode-size-small=N, when the size 0 is not drawn"
                    .as_ptr(),
            __size: 98,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_min() {
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_small_inlined_size_min".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --max-inlined-bytecode-size-small=N".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_small_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_small_inlined_size_max".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        54.0,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --max-inlined-bytecode-size-small=N".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_heapnum_inlined_size".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"
                .as_ptr(),
            __size: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_min() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_heapnum_inlined_size_min".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turbolev_heap_num_inlined_size_max() {
    Tunable::construct(
        FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbolev_heapnum_inlined_size_max".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        1.5e02,
        0.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

/// Only Turbolev reads --maglev-range-analysis.
pub static FLAGS_NO_MAGLEV_RANGE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_maglev_range_analysis() {
    Tunable::construct(
        FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_maglev_range_analysis".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-maglev-range-analysis".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_string_concat_escape_analysis() {
    Tunable::construct(
        FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turboshaft_string_concat_escape_analysis".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turboshaft-string-concat-escape-analysis".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli draws each instruction scheduling flag with the probability 0.05
/// when Turbofan is on, and again with the probability 0.025.
pub static FLAGS_INSTRUCTION_SCHEDULING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_instruction_scheduling() {
    Tunable::construct(
        FLAGS_INSTRUCTION_SCHEDULING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbo_instruction_scheduling".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.075,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --turbo-instruction-scheduling".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_STRESS_INSTRUCTION_SCHEDULING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_stress_instruction_scheduling() {
    Tunable::construct(
        FLAGS_STRESS_INSTRUCTION_SCHEDULING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turbo_stress_instruction_scheduling".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.075,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --turbo-stress-instruction-scheduling".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBO_MOVE_OPTIMIZATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_move_optimization() {
    Tunable::construct(
        FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbo_move_optimization".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbo-move-optimization".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBO_JT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_jt() {
    Tunable::construct(
        FLAGS_NO_TURBO_JT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbo_jt".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbo-jt".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBO_STORE_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_store_elimination() {
    Tunable::construct(
        FLAGS_NO_TURBO_STORE_ELIMINATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbo_store_elimination".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbo-store-elimination".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBO_LOOP_ROTATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_loop_rotation() {
    Tunable::construct(
        FLAGS_NO_TURBO_LOOP_ROTATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbo_loop_rotation".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbo-loop-rotation".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_NO_TURBO_ALLOCATION_FOLDING: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_no_turbo_allocation_folding() {
    Tunable::construct(
        FLAGS_NO_TURBO_ALLOCATION_FOLDING.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.no_turbo_allocation_folding".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.025,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --no-turbo-allocation-folding".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_load_elimination() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turboshaft_verify_load_elimination".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --turboshaft-verify-load-elimination".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_turboshaft_verify_taggedness() {
    Tunable::construct(
        FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.turboshaft_verify_load_store_taggedness".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Turbolev profile: probability of --turboshaft-verify-load-store-taggedness".as_ptr(),
            __size: 74,
            _of: std::marker::PhantomData,
        },
    );
}

/// The values of --deopt-every-n-times=N in the V8 profile of Fuzzilli.
pub static DEOPT_EVERY_N_TIMES_VALUES: rt::Const<[i32; 7]> = rt::Const::new([100, 250, 500, 1000, 2500, 5000, 10000]);

pub static FLAGS_TARGET_GUIDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_guided_chance() {
    Tunable::construct(
        FLAGS_TARGET_GUIDED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_guided_chance".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"change-based fuzzing: probability that a new target process picks flags that reached target edges"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TARGET_GUIDED_WARMUP: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_guided_warmup() {
    Tunable::construct(
        FLAGS_TARGET_GUIDED_WARMUP.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_guided_warmup".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"change-based fuzzing: completed children before flags.target_guided_chance scales with the miss rate"
                    .as_ptr(),
            __size: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TARGET_MUTATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_mutate_chance() {
    Tunable::construct(
        FLAGS_TARGET_MUTATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_mutate_chance".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that target-guided flags are combined with a fresh random flag draw".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TARGET_KEEP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_keep_chance() {
    Tunable::construct(
        FLAGS_TARGET_KEEP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_keep_chance".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        0.85,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that CombineD8Flags keeps each flag of the base set".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TARGET_TOURNAMENT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_tournament() {
    Tunable::construct(
        FLAGS_TARGET_TOURNAMENT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_tournament".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"tournament size when picking target-hitting flags".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FLAGS_TARGET_PROBE_EXECS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_flags_target_probe_execs() {
    Tunable::construct(
        FLAGS_TARGET_PROBE_EXECS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"flags.target_probe_execs".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
        64.0,
        0.0,
        1e04,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"change-based fuzzing: executions without a target hit before a child respawns".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn flag_prefix(flag: basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    let eq = flag.find_i8(b'=' as i8, 0);
    if eq == usize::MAX { flag } else { flag.substr_i8(0, eq) }
}

pub unsafe fn flag_int_value(flag: *const basic_string<i8>) -> isize {
    let eq = <basic_string<i8>>::find_2(flag, b'=' as i8, 0);
    (if eq == usize::MAX {
        -1i64
    } else {
        strtoll(<basic_string<i8>>::c_str(flag).add(eq).add(1), std::ptr::null_mut::<*mut i8>(), 10)
    }) as isize
}

pub unsafe fn contains_flag(list: *const VectorStringAllocator, name: basic_string_view<i8, CharTraitsI8>) -> bool {
    any_of::<__wrap_iter<*const basic_string<i8>>, ContainsFlagClosure>(
        VectorStringAllocator::begin_const(list),
        VectorStringAllocator::end_const(list),
        ContainsFlagClosure { name },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsFlagClosure {
    pub name: basic_string_view<i8, CharTraitsI8>,
}

impl ContainsFlagClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const basic_string<i8>) -> bool {
        eq((*this).name, <basic_string<i8>>::to_string_view(f))
    }
}

impl Call<*const basic_string<i8>, bool, 0, (), 0> for ContainsFlagClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, f: *const basic_string<i8>) -> bool { ContainsFlagClosure::call(this, f) }
}

/// Removes duplicate, orphan and clashing flags from `flags`.
pub unsafe fn sanitize_d8_flags(mut flags: *mut VectorStringAllocator, fixed_args: *const VectorStringAllocator) {
    rt::scoped!(VectorStringAllocator, deduped = VectorStringAllocator::new());
    VectorStringAllocator::reserve(&raw mut deduped, VectorStringAllocator::size(flags));
    for flag in rt::each(VectorStringAllocator::begin(flags).__i, VectorStringAllocator::end(flags).__i) {
        let prefix = flag_prefix(<basic_string<i8>>::to_string_view(flag));
        let seen = any_of_3::<__wrap_iter<*mut basic_string<i8>>, SanitizeD8FlagsClosure, *mut basic_string<i8>>(
            VectorStringAllocator::begin(&raw mut deduped),
            VectorStringAllocator::end(&raw mut deduped),
            SanitizeD8FlagsClosure { prefix },
        );
        if !seen {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut deduped, flag);
        }
    }
    VectorStringAllocator::assign_move_move(flags, &raw mut deduped);
    let has_fixed = SanitizeD8FlagsClosure_6 { fixed_args };
    let has_any = SanitizeD8FlagsClosure_7 { flags: &raw mut flags, fixed_args };
    let remove_exact = SanitizeD8FlagsClosure_8 { flags: &raw mut flags };
    let remove_prefix = SanitizeD8FlagsClosure_9 { flags: &raw mut flags };
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Thus it clashes with these flags.
    if SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--turbofan".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--turbolev".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--turbolev-future".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-maglev".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--jitless".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--lite-mode".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--disable-optimizing-compilers".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--maglev-as-top-tier".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--stress-concurrent-inlining".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--stress-concurrent-inlining-attach-code".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--assert-types".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--single-threaded".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--maglev-as-top-tier".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--assert-types".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--single-threaded".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-concurrent-recompilation".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-turbofan".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--jitless".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--lite-mode".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--disable-optimizing-compilers".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--maglev-as-top-tier".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--turboshaft-assert-types".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--stress-concurrent-inlining".as_ptr(),
                __size: 28,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--stress-concurrent-inlining-attach-code".as_ptr(),
                __size: 40,
                _of: std::marker::PhantomData,
            },
        );
    }
    // --always-sparkplug turns --sparkplug back on, so keep at most one.
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--always-sparkplug".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--sparkplug".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--no-sparkplug".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
    } else if SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-sparkplug".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--jitless".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--always-sparkplug".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--verify-bytecode-light".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-verify-bytecode-full".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--verify-bytecode-full".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--verify-bytecode-full".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-verify-bytecode-light".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--verify-bytecode-light".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-turbofan".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--jitless".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--lite-mode".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--disable-optimizing-compilers".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--always-osr-from-maglev".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--optimize-maglev-optimizes-to-turbofan".as_ptr(),
                __size: 39,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--jitless".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--lite-mode".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--disable-optimizing-compilers".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--maglev-future".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--verify-turboshaft".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--jit-fuzzing".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-turbofan".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) && SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-maglev".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--jit-fuzzing".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--max-lazy".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--jit-fuzzing".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--no-lazy".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--sandbox-fuzzing".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--sandbox-testing".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--stress-lazy".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--stress-lazy-source-positions".as_ptr(),
                __size: 30,
                _of: std::marker::PhantomData,
            },
        );
    }
    if SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--empty-shared-heap".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--shared-strings".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
        );
    }
    if !SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--maglev-non-eager-inlining".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-maglev-non-eager-inlining".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
                __size: 42,
                _of: std::marker::PhantomData,
            },
        );
        SanitizeD8FlagsClosure_8::call(
            &raw const remove_exact,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(),
                __size: 42,
                _of: std::marker::PhantomData,
            },
        );
    }
    if !SanitizeD8FlagsClosure_7::call(
        &raw const has_any,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--scavenger-chaos-mode".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
    ) || SanitizeD8FlagsClosure_6::call(
        &raw const has_fixed,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"--no-scavenger-chaos-mode".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    ) {
        SanitizeD8FlagsClosure_9::call(
            &raw const remove_prefix,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--scavenger-chaos-mode-threshold".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
    let size_it = find_if_string::<SanitizeD8FlagsClosure_4>(
        VectorStringAllocator::begin(flags),
        VectorStringAllocator::end(flags),
        SanitizeD8FlagsClosure_4 { _empty: 0 },
    );
    let cum_it = find_if_string::<SanitizeD8FlagsClosure_5>(
        VectorStringAllocator::begin(flags),
        VectorStringAllocator::end(flags),
        SanitizeD8FlagsClosure_5 { _empty: 0 },
    );
    if !eq_wrap_iter::<basic_string<i8>>(cum_it, VectorStringAllocator::end(flags)) {
        if eq_wrap_iter::<basic_string<i8>>(size_it, VectorStringAllocator::end(flags))
            || flag_int_value(cum_it.deref()) < flag_int_value(size_it.deref())
        {
            VectorStringAllocator::erase(flags, __wrap_iter::<*const basic_string<i8>>::from_ptr(cum_it));
        } else if lt_strong_ordering_2(cmp_ptr::<basic_string<i8>>(cum_it, size_it), CmpUnspecifiedParam { _empty: 0 })
        {
            iter_swap_string_ptr___wrap_iter(size_it, cum_it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure {
    pub prefix: basic_string_view<i8, CharTraitsI8>,
}

impl SanitizeD8FlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, existing: *const basic_string<i8>) -> bool {
        eq(flag_prefix(<basic_string<i8>>::to_string_view(existing)), (*this).prefix)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_6 {
    pub fixed_args: *const VectorStringAllocator,
}

impl SanitizeD8FlagsClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        contains_flag((*this).fixed_args, name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_7 {
    pub flags: *mut *mut VectorStringAllocator,
    pub fixed_args: *const VectorStringAllocator,
}

impl SanitizeD8FlagsClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        contains_flag(*(*this).flags, name) || contains_flag((*this).fixed_args, name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_8 {
    pub flags: *mut *mut VectorStringAllocator,
}

impl SanitizeD8FlagsClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) {
        VectorStringAllocator::erase_wrap_iter_ptr___wrap_iter(
            *(*this).flags,
            __wrap_iter::<*const basic_string<i8>>::from_ptr(
                remove_if_3::<basic_string<i8>, SanitizeD8FlagsClosure_2>(
                    VectorStringAllocator::begin(*(*this).flags),
                    VectorStringAllocator::end(*(*this).flags),
                    SanitizeD8FlagsClosure_2 { name },
                ),
            ),
            __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(*(*this).flags)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_2 {
    pub name: basic_string_view<i8, CharTraitsI8>,
}

impl SanitizeD8FlagsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        eq((*this).name, <basic_string<i8>>::to_string_view(flag))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_9 {
    pub flags: *mut *mut VectorStringAllocator,
}

impl SanitizeD8FlagsClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, prefix: basic_string_view<i8, CharTraitsI8>) {
        VectorStringAllocator::erase_wrap_iter_ptr___wrap_iter(
            *(*this).flags,
            __wrap_iter::<*const basic_string<i8>>::from_ptr(
                remove_if_4::<basic_string<i8>, SanitizeD8FlagsClosure_3>(
                    VectorStringAllocator::begin(*(*this).flags),
                    VectorStringAllocator::end(*(*this).flags),
                    SanitizeD8FlagsClosure_3 { prefix },
                ),
            ),
            __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(*(*this).flags)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_3 {
    pub prefix: basic_string_view<i8, CharTraitsI8>,
}

impl SanitizeD8FlagsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        eq(flag_prefix(<basic_string<i8>>::to_string_view(flag)), (*this).prefix)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_4 {
    pub _empty: u8,
}

impl SanitizeD8FlagsClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        eq(
            flag_prefix(<basic_string<i8>>::to_string_view(flag)),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--max-inlined-bytecode-size".as_ptr(),
                __size: 27,
                _of: std::marker::PhantomData,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8FlagsClosure_5 {
    pub _empty: u8,
}

impl SanitizeD8FlagsClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        eq(
            flag_prefix(<basic_string<i8>>::to_string_view(flag)),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--max-inlined-bytecode-size-cumulative".as_ptr(),
                __size: 38,
                _of: std::marker::PhantomData,
            },
        )
    }
}

impl builder::Call<basic_string<i8>> for SanitizeD8FlagsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, existing: *const basic_string<i8>) -> bool {
        SanitizeD8FlagsClosure::call(this, existing)
    }
}

impl builder::Call<basic_string<i8>> for SanitizeD8FlagsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        SanitizeD8FlagsClosure_2::call(this, flag)
    }
}

impl builder::Call<basic_string<i8>> for SanitizeD8FlagsClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        SanitizeD8FlagsClosure_3::call(this, flag)
    }
}

impl builder::Call<basic_string<i8>> for SanitizeD8FlagsClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        SanitizeD8FlagsClosure_4::call(this, flag)
    }
}

impl builder::Call<basic_string<i8>> for SanitizeD8FlagsClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, flag: *const basic_string<i8>) -> bool {
        SanitizeD8FlagsClosure_5::call(this, flag)
    }
}

/// Parses "maglev" or "turbolev". Returns false for another name.
pub unsafe fn parse_d8_flag_profile(name: *const basic_string<i8>, profile: *mut D8FlagProfile) -> bool {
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
    ret: *mut VectorStringAllocator,
    rng: *mut Random,
    profile: D8FlagProfile,
    fixed_args: *const VectorStringAllocator,
) {
    *ret = VectorStringAllocator::new();
    let _flags = rt::guard(ret);
    let maybe = RandomD8FlagsClosure_3 { rng, flags: ret };
    // Adds FLAG=N, with N from min to max (both included).
    let mut add_value = RandomD8FlagsClosure { flags: ret, rng };
    let maybe_value = RandomD8FlagsClosure_2 { rng, add_value: &raw mut add_value };
    let single_threaded =
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_SINGLE_THREADED.p(), c"--single-threaded".as_ptr())
            || contains_flag(
                fixed_args,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"--single-threaded".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
            );
    let assert_types =
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_ASSERT_TYPES.p(), c"--assert-types".as_ptr())
            || contains_flag(
                fixed_args,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"--assert-types".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_NO_LAZY_FEEDBACK_ALLOCATION.p(),
        c"--no-lazy-feedback-allocation".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_NO_BASELINE_BATCH_COMPILATION.p(),
        c"--no-baseline-batch-compilation".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_PRIVATE_FIELD_BYTECODES.p(),
        c"--private-field-bytecodes".as_ptr(),
    );
    if matches!(profile, D8FlagProfile::Turbolev) {
        // Turbolev builds its graph with the Maglev graph builder, so the builtin
        // reducers of Maglev apply to it too.
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_TURBOLEV_DISABLE_BUILTIN_REDUCERS.p(),
            c"--maglev-disable-builtin-reducers".as_ptr(),
        );
        let small_size_zero = RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_TURBOLEV_SMALL_INLINED_SIZE_ZERO.p(),
            c"--max-inlined-bytecode-size-small=0".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_VERIFY_TURBOSHAFT.p(), c"--verify-turboshaft".as_ptr());
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_TURBOSHAFT_VERIFY_REDUCTIONS.p(),
            c"--turboshaft-verify-reductions".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_MAGLEV_RANGE_VERIFICATION.p(),
            c"--maglev-range-verification".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_ALWAYS_OSR_FROM_MAGLEV.p(),
            c"--always-osr-from-maglev".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_ADDITIVE_SAFE_INT_FEEDBACK.p(),
            c"--no-additive-safe-int-feedback".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOLEV_UNTAGGED_PHIS.p(),
            c"--no-turbolev-untagged-phis".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOLEV_TRUNCATED_INT32_PHIS.p(),
            c"--no-turbolev-truncated-int32-phis".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOLEV_NON_EAGER_INLINING.p(),
            c"--no-turbolev-non-eager-inlining".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOLEV_LOOP_PEELING.p(),
            c"--no-turbolev-non-eager-loop-peeling".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOLEV_OSR_LOOP_PEELING.p(),
            c"--no-turbolev-eager-loop-peeling-osr".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOSHAFT_LOAD_ELIMINATION.p(),
            c"--no-turboshaft-load-elimination".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBOSHAFT_LOOP_UNROLLING.p(),
            c"--no-turboshaft-loop-unrolling".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_OPTIMIZE_MAGLEV_TO_TURBOFAN.p(),
            c"--optimize-maglev-optimizes-to-turbofan".as_ptr(),
        );
        // --single-threaded and --assert-types turn off concurrent compilation. V8
        // also resets flags with a warning when concurrent inlining is on.
        if !single_threaded && !assert_types {
            RandomD8FlagsClosure_3::call(
                &raw const maybe,
                FLAGS_STRESS_CONCURRENT_INLINING.p(),
                c"--stress-concurrent-inlining".as_ptr(),
            );
            RandomD8FlagsClosure_3::call(
                &raw const maybe,
                FLAGS_STRESS_CONCURRENT_INLINING_ATTACH_CODE.p(),
                c"--stress-concurrent-inlining-attach-code".as_ptr(),
            );
        }
        RandomD8FlagsClosure_2::call(
            &raw const maybe_value,
            FLAGS_RECOMPILATION_QUEUE_LENGTH.p(),
            c"--concurrent-recompilation-queue-length".as_ptr(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MIN.p(),
            FLAGS_RECOMPILATION_QUEUE_LENGTH_MAX.p(),
        );
        RandomD8FlagsClosure_2::call(
            &raw const maybe_value,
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
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"--max-inlined-bytecode-size=".as_ptr(), {
                    to_string_isize(t.p(), size);
                    t.live()
                });
                VectorStringAllocator::push_back_move_string_basic_string(ret, t_2.live());
            }
            if Random::chance(rng, Tunable::call(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE.p())) {
                RandomD8FlagsClosure::call(
                    &raw const add_value,
                    c"--max-inlined-bytecode-size-cumulative".as_ptr(),
                    size,
                    size.wrapping_add(Tunable::as_int(FLAGS_TURBOLEV_INLINED_SIZE_CUMULATIVE_MAX.p()) as isize),
                );
            }
        }
        if !small_size_zero {
            RandomD8FlagsClosure_2::call(
                &raw const maybe_value,
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE.p(),
                c"--max-inlined-bytecode-size-small".as_ptr(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MIN.p(),
                FLAGS_TURBOLEV_SMALL_INLINED_SIZE_MAX.p(),
            );
        }
        RandomD8FlagsClosure_2::call(
            &raw const maybe_value,
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE.p(),
            c"--max-inlined-bytecode-size-small-with-heapnum-in-out".as_ptr(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MIN.p(),
            FLAGS_TURBOLEV_HEAP_NUM_INLINED_SIZE_MAX.p(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_MAGLEV_RANGE_ANALYSIS.p(),
            c"--no-maglev-range-analysis".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_STRING_CONCAT_ESCAPE_ANALYSIS.p(),
            c"--no-turboshaft-string-concat-escape-analysis".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_INSTRUCTION_SCHEDULING.p(),
            c"--turbo-instruction-scheduling".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_STRESS_INSTRUCTION_SCHEDULING.p(),
            c"--turbo-stress-instruction-scheduling".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBO_MOVE_OPTIMIZATION.p(),
            c"--no-turbo-move-optimization".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_TURBO_JT.p(), c"--no-turbo-jt".as_ptr());
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBO_STORE_ELIMINATION.p(),
            c"--no-turbo-store-elimination".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBO_LOOP_ROTATION.p(),
            c"--no-turbo-loop-rotation".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_TURBO_ALLOCATION_FOLDING.p(),
            c"--no-turbo-allocation-folding".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_TURBOSHAFT_VERIFY_LOAD_ELIMINATION.p(),
            c"--turboshaft-verify-load-elimination".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_TURBOSHAFT_VERIFY_TAGGEDNESS.p(),
            c"--turboshaft-verify-load-store-taggedness".as_ptr(),
        );
    } else {
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_MAGLEV_FUTURE.p(), c"--maglev-future".as_ptr());
        if RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_MAGLEV_NON_EAGER_INLINING.p(),
            c"--maglev-non-eager-inlining".as_ptr(),
        ) {
            // Without eager inlining, the calls stay for the later inliner.
            RandomD8FlagsClosure_3::call(
                &raw const maybe,
                FLAGS_MAGLEV_EAGER_INLINED_SIZE_ZERO.p(),
                c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
            );
            RandomD8FlagsClosure_3::call(
                &raw const maybe,
                FLAGS_MAGLEV_SMALL_INLINED_SIZE_ZERO.p(),
                c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(),
            );
        }
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_MAGLEV_DISABLE_BUILTIN_REDUCERS.p(),
            c"--maglev-disable-builtin-reducers".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_MAGLEV_UNTAGGED_PHIS.p(),
            c"--no-maglev-untagged-phis".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_NO_MAGLEV_LOOP_PEELING.p(),
            c"--no-maglev-loop-peeling".as_ptr(),
        );
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_OPTIMIZE_TO_MAGLEV.p(),
            c"--optimize-on-next-call-optimizes-to-maglev".as_ptr(),
        );
        // Like Fuzzilli, draw --maglev-as-top-tier only after --no-turbofan.
        if contains_flag(
            fixed_args,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--no-turbofan".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        ) {
            RandomD8FlagsClosure_3::call(
                &raw const maybe,
                FLAGS_MAGLEV_AS_TOP_TIER.p(),
                c"--maglev-as-top-tier".as_ptr(),
            );
        }
        RandomD8FlagsClosure_3::call(
            &raw const maybe,
            FLAGS_MAGLEV_INLINE_API_CALLS.p(),
            c"--maglev-inline-api-calls".as_ptr(),
        );
    }
    // The flags of both profiles. Turbolev also reads the Maglev assertions in
    // its graph builder and in Turboshaft.
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_MAGLEV_ASSERT.p(), c"--maglev-assert".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_MAGLEV_ASSERT_TYPES.p(), c"--maglev-assert-types".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_STRESS_IC.p(), c"--stress-ic".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_VERIFY_HEAP.p(), c"--verify-heap".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_FUTURE.p(), c"--future".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_JIT_FUZZING.p(), c"--jit-fuzzing".as_ptr());
    let no_sparkplug =
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_SPARKPLUG.p(), c"--no-sparkplug".as_ptr())
            || contains_flag(
                fixed_args,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"--no-sparkplug".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            );
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_SHARED_STRINGS.p(), c"--shared-strings".as_ptr());
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_PROTO_ASSIGN_SEQ_OPT_COUNT_ONE.p(),
        c"--proto-assign-seq-opt-count=1".as_ptr(),
    );
    let verify_roll = Random::double(rng);
    if verify_roll < Tunable::call(FLAGS_VERIFY_BYTECODE_FULL.p()) {
        VectorStringAllocator::emplace_back_i8_array::<23>(ret, rt::literal(b"--verify-bytecode-full\0"));
    } else if verify_roll
        < Tunable::call(FLAGS_VERIFY_BYTECODE_FULL.p()) + Tunable::call(FLAGS_VERIFY_BYTECODE_LIGHT.p())
    {
        VectorStringAllocator::emplace_back_i8_array::<24>(ret, rt::literal(b"--verify-bytecode-light\0"));
    }
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_STRESS_LAZY_SOURCE_POSITIONS.p(),
        c"--stress-lazy-source-positions".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_STRESS_LAZY.p(), c"--stress-lazy".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_LAZY.p(), c"--no-lazy".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_LAZY_EVAL.p(), c"--no-lazy-eval".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_ALWAYS_OSR.p(), c"--always-osr".as_ptr());
    if !no_sparkplug {
        RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_ALWAYS_SPARKPLUG.p(), c"--always-sparkplug".as_ptr());
    }
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_FORCE_SLOW_PATH.p(), c"--force-slow-path".as_ptr());
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_STRESS_GC_DURING_COMPILATION.p(),
        c"--stress-gc-during-compilation".as_ptr(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_FEEDBACK_ALLOCATION_COUNT.p(),
        c"--invocation-count-for-feedback-allocation".as_ptr(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MIN.p(),
        FLAGS_FEEDBACK_ALLOCATION_COUNT_MAX.p(),
    );
    if Random::chance(rng, Tunable::call(FLAGS_DEOPT_EVERY_N_TIMES.p())) {
        let n = *(DEOPT_EVERY_N_TIMES_VALUES.p() as *const i32)
            .add(Random::index(rng, size_array_3::<i32, 7>(DEOPT_EVERY_N_TIMES_VALUES.p())));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"--deopt-every-n-times=".as_ptr(), {
                to_string(t.p(), n);
                t.live()
            });
            VectorStringAllocator::push_back_move_string_basic_string(ret, t_2.live());
        }
    }
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_USE_IC.p(), c"--no-use-ic".as_ptr());
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_DISABLE_LOOP_STACK_CHECKS.p(),
        c"--disable-loop-stack-checks".as_ptr(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_STACK_SIZE.p(),
        c"--stack-size".as_ptr(),
        FLAGS_STACK_SIZE_MIN.p(),
        FLAGS_STACK_SIZE_MAX.p(),
    );
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_SSE3.p(), c"--no-enable-sse3".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_SSSE3.p(), c"--no-enable-ssse3".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_SSE41.p(), c"--no-enable-sse4-1".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_SSE42.p(), c"--no-enable-sse4-2".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_AVX.p(), c"--no-enable-avx".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_AVX2.p(), c"--no-enable-avx2".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_SAHF.p(), c"--no-enable-sahf".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_FMA3.p(), c"--no-enable-fma3".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_BMI1.p(), c"--no-enable-bmi1".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_BMI2.p(), c"--no-enable-bmi2".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_LZCNT.p(), c"--no-enable-lzcnt".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_ENABLE_POPCNT.p(), c"--no-enable-popcnt".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_MAGLEV_INLINING.p(), c"--no-maglev-inlining".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_MAGLEV_POLY_CALLS.p(), c"--no-maglev-poly-calls".as_ptr());
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_NO_MAGLEV_ESCAPE_ANALYSIS.p(),
        c"--no-maglev-escape-analysis".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_NO_MAGLEV_OPTIMISTIC_PEELED_LOOPS.p(),
        c"--no-maglev-optimistic-peeled-loops".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_MAGLEV_TRUNCATION.p(), c"--no-maglev-truncation".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_MAGLEV_CSE.p(), c"--no-maglev-cse".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_STRESS_COMPACTION.p(), c"--stress-compaction".as_ptr());
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_STRESS_COMPACTION_RANDOM.p(),
        c"--stress-compaction-random".as_ptr(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_STRESS_MARKING.p(),
        c"--stress-marking".as_ptr(),
        FLAGS_STRESS_MARKING_MIN.p(),
        FLAGS_STRESS_MARKING_MAX.p(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_STRESS_SCAVENGE.p(),
        c"--stress-scavenge".as_ptr(),
        FLAGS_STRESS_SCAVENGE_MIN.p(),
        FLAGS_STRESS_SCAVENGE_MAX.p(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_GC_INTERVAL.p(),
        c"--gc-interval".as_ptr(),
        FLAGS_GC_INTERVAL_MIN.p(),
        FLAGS_GC_INTERVAL_MAX.p(),
    );
    RandomD8FlagsClosure_2::call(
        &raw const maybe_value,
        FLAGS_RANDOM_GC_INTERVAL.p(),
        c"--random-gc-interval".as_ptr(),
        FLAGS_RANDOM_GC_INTERVAL_MIN.p(),
        FLAGS_RANDOM_GC_INTERVAL_MAX.p(),
    );
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_STRESS_FLUSH_CODE.p(), c"--stress-flush-code".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_NO_FLUSH_BYTECODE.p(), c"--no-flush-bytecode".as_ptr());
    RandomD8FlagsClosure_3::call(&raw const maybe, FLAGS_MINOR_MS.p(), c"--minor-ms".as_ptr());
    if RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_SCAVENGER_CHAOS_MODE.p(),
        c"--scavenger-chaos-mode".as_ptr(),
    ) {
        RandomD8FlagsClosure::call(
            &raw const add_value,
            c"--scavenger-chaos-mode-threshold".as_ptr(),
            Tunable::as_int(FLAGS_SCAVENGER_CHAOS_THRESHOLD_MIN.p()) as isize,
            Tunable::as_int(FLAGS_SCAVENGER_CHAOS_THRESHOLD_MAX.p()) as isize,
        );
    }
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_STRESS_DESCRIPTOR_ARRAY_TRIMMING.p(),
        c"--stress-descriptor-array-trimming".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_STRESS_OBJECT_PINNING.p(),
        c"--stress-scavenger-conservative-object-pinning-random".as_ptr(),
    );
    RandomD8FlagsClosure_3::call(
        &raw const maybe,
        FLAGS_PRECISE_OBJECT_PINNING.p(),
        c"--precise-object-pinning".as_ptr(),
    );
    sanitize_d8_flags(ret, fixed_args);
    core::mem::forget(_flags);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8FlagsClosure_3 {
    pub rng: *mut Random,
    pub flags: *mut VectorStringAllocator,
}

impl RandomD8FlagsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, probability: *const Tunable, mut flag: *const i8) -> bool {
        if Random::chance((*this).rng, Tunable::call(probability)) {
            VectorStringAllocator::emplace_back_18::<*const i8>((*this).flags, &raw mut flag);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8FlagsClosure {
    pub flags: *mut VectorStringAllocator,
    pub rng: *mut Random,
}

impl RandomD8FlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const i8, min: isize, max: isize) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string((*this).flags, {
                add_move_move(
                    t_4.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(t.p(), flag, rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            c"=".as_ptr(),
                        );
                        t_2.live()
                    },
                    {
                        to_string_isize(t_3.p(), Random::range((*this).rng, min, max));
                        t_3.live()
                    },
                );
                t_4.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8FlagsClosure_2 {
    pub rng: *mut Random,
    pub add_value: *mut RandomD8FlagsClosure,
}

impl RandomD8FlagsClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        probability: *const Tunable,
        flag: *const i8,
        min: *const Tunable,
        max: *const Tunable,
    ) -> bool {
        if !Random::chance((*this).rng, Tunable::call(probability)) {
            return false;
        }
        RandomD8FlagsClosure::call(
            (*this).add_value,
            flag,
            Tunable::as_int(min) as isize,
            Tunable::as_int(max) as isize,
        );
        true
    }
}

/// Combines a target-hitting flag set `base` with a fresh random flag draw
/// `extra`. Keeps each flag of `base` with probability flags.target_keep_chance,
/// appends new flags from `extra`, and removes orphan or clashing flags.
pub unsafe fn combine_d8_flags(
    ret: *mut VectorStringAllocator,
    base: *const VectorStringAllocator,
    extra: *const VectorStringAllocator,
    rng: *mut Random,
    fixed_args: *const VectorStringAllocator,
) {
    *ret = VectorStringAllocator::new();
    let _combined = rt::guard(ret);
    for flag in rt::each(VectorStringAllocator::begin_const(base).__i, VectorStringAllocator::end_const(base).__i) {
        if Random::chance(rng, Tunable::call(FLAGS_TARGET_KEEP_CHANCE.p())) {
            VectorStringAllocator::push_back_string_basic_string_2(ret, flag);
        }
    }
    for flag in rt::each(VectorStringAllocator::begin_const(extra).__i, VectorStringAllocator::end_const(extra).__i) {
        VectorStringAllocator::push_back_string_basic_string_2(ret, flag);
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
