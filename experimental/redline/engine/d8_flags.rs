// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/d8_flags.cc, experimental/redline/engine/d8_flags.h

use crate::experimental::redline::copies::lib::__algorithm::any_of::{any_of___wrap_iter_string_ptr_Lambda, any_of_ce63};
use crate::experimental::redline::copies::lib::__algorithm::find_if::{
    __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_9f9e0,
    __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_a7fe5,
};
use crate::experimental::redline::copies::lib::__algorithm::remove_if::{
    __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_bfb2f,
    __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_d5cbc,
};
use crate::experimental::redline::copies::lib::__iterator::size::size_i32_7;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::imports::strtoll;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__algorithm::iter_swap::iter_swap_22dd;
use crate::src::copies::lib::__iterator::wrap_iter::{op_cmp_string_ptr, op_eq___wrap_iter_string_ptr_ref};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize};

pub static kFlagsSingleThreaded: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsSingleThreaded() {
    Tunable::ctor(
        kFlagsSingleThreaded.p(),
        string_view { __data_: c"flags.single_threaded".as_ptr(), __size_: 21 },
        0.0,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --single-threaded: synchronous tier-up compilation without background threads"
                .as_ptr(),
            __size_: 92,
        },
    );
}

pub static kFlagsNoLazyFeedbackAllocation: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoLazyFeedbackAllocation() {
    Tunable::ctor(
        kFlagsNoLazyFeedbackAllocation.p(),
        string_view { __data_: c"flags.no_lazy_feedback_allocation".as_ptr(), __size_: 33 },
        0.8,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability of --no-lazy-feedback-allocation: a function gets its feedback vector at its first call"
                    .as_ptr(),
            __size_: 99,
        },
    );
}

pub static kFlagsNoBaselineBatchCompilation: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoBaselineBatchCompilation() {
    Tunable::ctor(
        kFlagsNoBaselineBatchCompilation.p(),
        string_view { __data_: c"flags.no_baseline_batch_compilation".as_ptr(), __size_: 35 },
        0.8,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-baseline-batch-compilation".as_ptr(), __size_: 46 },
    );
}

pub static kFlagsMaglevFuture: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevFuture() {
    Tunable::ctor(
        kFlagsMaglevFuture.p(),
        string_view { __data_: c"flags.maglev_future".as_ptr(), __size_: 19 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"probability of --maglev-future".as_ptr(), __size_: 30 },
    );
}

pub static kFlagsMaglevNonEagerInlining: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevNonEagerInlining() {
    Tunable::ctor(
        kFlagsMaglevNonEagerInlining.p(),
        string_view { __data_: c"flags.maglev_non_eager_inlining".as_ptr(), __size_: 31 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"probability of --maglev-non-eager-inlining".as_ptr(), __size_: 42 },
    );
}

pub static kFlagsMaglevEagerInlinedSizeZero: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevEagerInlinedSizeZero() {
    Tunable::ctor(
        kFlagsMaglevEagerInlinedSizeZero.p(),
        string_view { __data_: c"flags.maglev_eager_inlined_size_zero".as_ptr(), __size_: 36 },
        0.35,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability of --max-maglev-eager-inlined-bytecode-size=0, when --maglev-non-eager-inlining is on"
                    .as_ptr(),
            __size_: 97,
        },
    );
}

pub static kFlagsMaglevSmallInlinedSizeZero: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevSmallInlinedSizeZero() {
    Tunable::ctor(
        kFlagsMaglevSmallInlinedSizeZero.p(),
        string_view { __data_: c"flags.maglev_small_inlined_size_zero".as_ptr(), __size_: 36 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability of --max-maglev-inlined-bytecode-size-small=0, when --maglev-non-eager-inlining is on"
                    .as_ptr(),
            __size_: 97,
        },
    );
}

pub static kFlagsMaglevDisableBuiltinReducers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevDisableBuiltinReducers() {
    Tunable::ctor(
        kFlagsMaglevDisableBuiltinReducers.p(),
        string_view { __data_: c"flags.maglev_disable_builtin_reducers".as_ptr(), __size_: 37 },
        0.15,
        0.0,
        1.0,
        string_view { __data_: c"probability of --maglev-disable-builtin-reducers".as_ptr(), __size_: 48 },
    );
}

pub static kFlagsNoMaglevUntaggedPhis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevUntaggedPhis() {
    Tunable::ctor(
        kFlagsNoMaglevUntaggedPhis.p(),
        string_view { __data_: c"flags.no_maglev_untagged_phis".as_ptr(), __size_: 29 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-untagged-phis".as_ptr(), __size_: 40 },
    );
}

pub static kFlagsNoMaglevLoopPeeling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevLoopPeeling() {
    Tunable::ctor(
        kFlagsNoMaglevLoopPeeling.p(),
        string_view { __data_: c"flags.no_maglev_loop_peeling".as_ptr(), __size_: 28 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-loop-peeling".as_ptr(), __size_: 39 },
    );
}

pub static kFlagsMaglevAssert: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevAssert() {
    Tunable::ctor(
        kFlagsMaglevAssert.p(),
        string_view { __data_: c"flags.maglev_assert".as_ptr(), __size_: 19 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability of --maglev-assert".as_ptr(), __size_: 30 },
    );
}

pub static kFlagsMaglevAssertTypes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevAssertTypes() {
    Tunable::ctor(
        kFlagsMaglevAssertTypes.p(),
        string_view { __data_: c"flags.maglev_assert_types".as_ptr(), __size_: 25 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --maglev-assert-types".as_ptr(), __size_: 36 },
    );
}

pub static kFlagsOptimizeToMaglev: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsOptimizeToMaglev() {
    Tunable::ctor(
        kFlagsOptimizeToMaglev.p(),
        string_view { __data_: c"flags.optimize_to_maglev".as_ptr(), __size_: 24 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability of --optimize-on-next-call-optimizes-to-maglev".as_ptr(), __size_: 58 },
    );
}

pub static kFlagsStressIc: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressIc() {
    Tunable::ctor(
        kFlagsStressIc.p(),
        string_view { __data_: c"flags.stress_ic".as_ptr(), __size_: 15 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-ic".as_ptr(), __size_: 26 },
    );
}

pub static kFlagsVerifyHeap: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsVerifyHeap() {
    Tunable::ctor(
        kFlagsVerifyHeap.p(),
        string_view { __data_: c"flags.verify_heap".as_ptr(), __size_: 17 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --verify-heap".as_ptr(), __size_: 28 },
    );
}

pub static kFlagsPrivateFieldBytecodes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsPrivateFieldBytecodes() {
    Tunable::ctor(
        kFlagsPrivateFieldBytecodes.p(),
        string_view { __data_: c"flags.private_field_bytecodes".as_ptr(), __size_: 29 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability of --private-field-bytecodes".as_ptr(), __size_: 40 },
    );
}

pub static kFlagsTurbolevSmallInlinedSizeZero: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevSmallInlinedSizeZero() {
    Tunable::ctor(kFlagsTurbolevSmallInlinedSizeZero.p(), string_view { __data_: c"flags.turbolev_small_inlined_size_zero".as_ptr(), __size_: 38 }, 0.3, 0.0, 1.0, string_view { __data_: c"Turbolev profile: probability of --max-inlined-bytecode-size-small=0, so that small callees stay for the later inliner".as_ptr(), __size_: 118 });
}

pub static kFlagsVerifyTurboshaft: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsVerifyTurboshaft() {
    Tunable::ctor(
        kFlagsVerifyTurboshaft.p(),
        string_view { __data_: c"flags.verify_turboshaft".as_ptr(), __size_: 23 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --verify-turboshaft".as_ptr(), __size_: 52 },
    );
}

pub static kFlagsTurboshaftVerifyReductions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurboshaftVerifyReductions() {
    Tunable::ctor(
        kFlagsTurboshaftVerifyReductions.p(),
        string_view { __data_: c"flags.turboshaft_verify_reductions".as_ptr(), __size_: 34 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --turboshaft-verify-reductions".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kFlagsMaglevRangeVerification: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevRangeVerification() {
    Tunable::ctor(
        kFlagsMaglevRangeVerification.p(),
        string_view { __data_: c"flags.maglev_range_verification".as_ptr(), __size_: 31 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --maglev-range-verification".as_ptr(), __size_: 60 },
    );
}

pub static kFlagsAlwaysOsrFromMaglev: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsAlwaysOsrFromMaglev() {
    Tunable::ctor(
        kFlagsAlwaysOsrFromMaglev.p(),
        string_view { __data_: c"flags.always_osr_from_maglev".as_ptr(), __size_: 28 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --always-osr-from-maglev".as_ptr(), __size_: 57 },
    );
}

pub static kFlagsNoAdditiveSafeIntFeedback: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoAdditiveSafeIntFeedback() {
    Tunable::ctor(
        kFlagsNoAdditiveSafeIntFeedback.p(),
        string_view { __data_: c"flags.no_additive_safe_int_feedback".as_ptr(), __size_: 35 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-additive-safe-int-feedback".as_ptr(),
            __size_: 64,
        },
    );
}

pub static kFlagsTurbolevDisableBuiltinReducers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevDisableBuiltinReducers() {
    Tunable::ctor(
        kFlagsTurbolevDisableBuiltinReducers.p(),
        string_view { __data_: c"flags.turbolev_disable_builtin_reducers".as_ptr(), __size_: 39 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --maglev-disable-builtin-reducers".as_ptr(),
            __size_: 66,
        },
    );
}

pub static kFlagsNoTurbolevUntaggedPhis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurbolevUntaggedPhis() {
    Tunable::ctor(
        kFlagsNoTurbolevUntaggedPhis.p(),
        string_view { __data_: c"flags.no_turbolev_untagged_phis".as_ptr(), __size_: 31 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-turbolev-untagged-phis".as_ptr(), __size_: 60 },
    );
}

pub static kFlagsNoTurbolevTruncatedInt32Phis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurbolevTruncatedInt32Phis() {
    Tunable::ctor(
        kFlagsNoTurbolevTruncatedInt32Phis.p(),
        string_view { __data_: c"flags.no_turbolev_truncated_int32_phis".as_ptr(), __size_: 38 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turbolev-truncated-int32-phis".as_ptr(),
            __size_: 67,
        },
    );
}

pub static kFlagsNoTurbolevNonEagerInlining: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurbolevNonEagerInlining() {
    Tunable::ctor(
        kFlagsNoTurbolevNonEagerInlining.p(),
        string_view { __data_: c"flags.no_turbolev_non_eager_inlining".as_ptr(), __size_: 36 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turbolev-non-eager-inlining".as_ptr(),
            __size_: 65,
        },
    );
}

pub static kFlagsNoTurbolevLoopPeeling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurbolevLoopPeeling() {
    Tunable::ctor(
        kFlagsNoTurbolevLoopPeeling.p(),
        string_view { __data_: c"flags.no_turbolev_loop_peeling".as_ptr(), __size_: 30 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turbolev-non-eager-loop-peeling".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kFlagsNoTurbolevOsrLoopPeeling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurbolevOsrLoopPeeling() {
    Tunable::ctor(
        kFlagsNoTurbolevOsrLoopPeeling.p(),
        string_view { __data_: c"flags.no_turbolev_osr_loop_peeling".as_ptr(), __size_: 34 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turbolev-eager-loop-peeling-osr".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kFlagsNoTurboshaftLoadElimination: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboshaftLoadElimination() {
    Tunable::ctor(
        kFlagsNoTurboshaftLoadElimination.p(),
        string_view { __data_: c"flags.no_turboshaft_load_elimination".as_ptr(), __size_: 36 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turboshaft-load-elimination".as_ptr(),
            __size_: 65,
        },
    );
}

pub static kFlagsNoTurboshaftLoopUnrolling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboshaftLoopUnrolling() {
    Tunable::ctor(
        kFlagsNoTurboshaftLoopUnrolling.p(),
        string_view { __data_: c"flags.no_turboshaft_loop_unrolling".as_ptr(), __size_: 34 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turboshaft-loop-unrolling".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kFlagsFuture: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsFuture() {
    Tunable::ctor(
        kFlagsFuture.p(),
        string_view { __data_: c"flags.future".as_ptr(), __size_: 12 },
        0.8,
        0.0,
        1.0,
        string_view { __data_: c"probability of --future: the staged V8 features".as_ptr(), __size_: 47 },
    );
}

pub static kFlagsJitFuzzing: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsJitFuzzing() {
    Tunable::ctor(
        kFlagsJitFuzzing.p(),
        string_view { __data_: c"flags.jit_fuzzing".as_ptr(), __size_: 17 },
        0.8,
        0.0,
        1.0,
        string_view { __data_: c"probability of --jit-fuzzing: lower tier-up thresholds".as_ptr(), __size_: 54 },
    );
}

pub static kFlagsNoSparkplug: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoSparkplug() {
    Tunable::ctor(
        kFlagsNoSparkplug.p(),
        string_view { __data_: c"flags.no_sparkplug".as_ptr(), __size_: 18 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-sparkplug".as_ptr(), __size_: 29 },
    );
}

pub static kFlagsSharedStrings: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsSharedStrings() {
    Tunable::ctor(
        kFlagsSharedStrings.p(),
        string_view { __data_: c"flags.shared_strings".as_ptr(), __size_: 20 },
        0.125,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --shared-strings: shared strings and shared heap".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kFlagsProtoAssignSeqOptCountOne: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsProtoAssignSeqOptCountOne() {
    Tunable::ctor(
        kFlagsProtoAssignSeqOptCountOne.p(),
        string_view { __data_: c"flags.proto_assign_seq_opt_count_one".as_ptr(), __size_: 36 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"probability of --proto-assign-seq-opt-count=1".as_ptr(), __size_: 45 },
    );
}

pub static kFlagsVerifyBytecodeFull: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsVerifyBytecodeFull() {
    Tunable::ctor(
        kFlagsVerifyBytecodeFull.p(),
        string_view { __data_: c"flags.verify_bytecode_full".as_ptr(), __size_: 26 },
        0.335,
        0.0,
        1.0,
        string_view { __data_: c"probability of --verify-bytecode-full".as_ptr(), __size_: 37 },
    );
}

pub static kFlagsVerifyBytecodeLight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsVerifyBytecodeLight() {
    Tunable::ctor(
        kFlagsVerifyBytecodeLight.p(),
        string_view { __data_: c"flags.verify_bytecode_light".as_ptr(), __size_: 27 },
        0.335,
        0.0,
        1.0,
        string_view { __data_: c"probability of --verify-bytecode-light".as_ptr(), __size_: 38 },
    );
}

pub static kFlagsAssertTypes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsAssertTypes() {
    Tunable::ctor(
        kFlagsAssertTypes.p(),
        string_view { __data_: c"flags.assert_types".as_ptr(), __size_: 18 },
        0.0,
        0.0,
        1.0,
        string_view { __data_: c"probability of --assert-types".as_ptr(), __size_: 29 },
    );
}

pub static kFlagsStressLazySourcePositions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressLazySourcePositions() {
    Tunable::ctor(
        kFlagsStressLazySourcePositions.p(),
        string_view { __data_: c"flags.stress_lazy_source_positions".as_ptr(), __size_: 34 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-lazy-source-positions".as_ptr(), __size_: 45 },
    );
}

pub static kFlagsStressLazy: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressLazy() {
    Tunable::ctor(
        kFlagsStressLazy.p(),
        string_view { __data_: c"flags.stress_lazy".as_ptr(), __size_: 17 },
        0.9,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-lazy".as_ptr(), __size_: 28 },
    );
}

pub static kFlagsNoLazy: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoLazy() {
    Tunable::ctor(
        kFlagsNoLazy.p(),
        string_view { __data_: c"flags.no_lazy".as_ptr(), __size_: 13 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-lazy".as_ptr(), __size_: 24 },
    );
}

pub static kFlagsNoLazyEval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoLazyEval() {
    Tunable::ctor(
        kFlagsNoLazyEval.p(),
        string_view { __data_: c"flags.no_lazy_eval".as_ptr(), __size_: 18 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-lazy-eval".as_ptr(), __size_: 29 },
    );
}

pub static kFlagsAlwaysOsr: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsAlwaysOsr() {
    Tunable::ctor(
        kFlagsAlwaysOsr.p(),
        string_view { __data_: c"flags.always_osr".as_ptr(), __size_: 16 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --always-osr".as_ptr(), __size_: 27 },
    );
}

pub static kFlagsAlwaysSparkplug: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsAlwaysSparkplug() {
    Tunable::ctor(
        kFlagsAlwaysSparkplug.p(),
        string_view { __data_: c"flags.always_sparkplug".as_ptr(), __size_: 22 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --always-sparkplug".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsForceSlowPath: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsForceSlowPath() {
    Tunable::ctor(
        kFlagsForceSlowPath.p(),
        string_view { __data_: c"flags.force_slow_path".as_ptr(), __size_: 21 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --force-slow-path".as_ptr(), __size_: 32 },
    );
}

pub static kFlagsStressGcDuringCompilation: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressGcDuringCompilation() {
    Tunable::ctor(
        kFlagsStressGcDuringCompilation.p(),
        string_view { __data_: c"flags.stress_gc_during_compilation".as_ptr(), __size_: 34 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-gc-during-compilation".as_ptr(), __size_: 45 },
    );
}

pub static kFlagsFeedbackAllocationCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsFeedbackAllocationCount() {
    Tunable::ctor(
        kFlagsFeedbackAllocationCount.p(),
        string_view { __data_: c"flags.invocation_count_for_feedback_allocation".as_ptr(), __size_: 46 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --invocation-count-for-feedback-allocation=N".as_ptr(), __size_: 59 },
    );
}

pub static kFlagsFeedbackAllocationCountMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsFeedbackAllocationCountMin() {
    Tunable::ctor(
        kFlagsFeedbackAllocationCountMin.p(),
        string_view { __data_: c"flags.invocation_count_for_feedback_allocation_min".as_ptr(), __size_: 50 },
        0.0,
        0.0,
        1e03,
        string_view { __data_: c"smallest N of --invocation-count-for-feedback-allocation=N".as_ptr(), __size_: 58 },
    );
}

pub static kFlagsFeedbackAllocationCountMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsFeedbackAllocationCountMax() {
    Tunable::ctor(
        kFlagsFeedbackAllocationCountMax.p(),
        string_view { __data_: c"flags.invocation_count_for_feedback_allocation_max".as_ptr(), __size_: 50 },
        8.0,
        0.0,
        1e03,
        string_view { __data_: c"largest N of --invocation-count-for-feedback-allocation=N".as_ptr(), __size_: 57 },
    );
}

pub static kFlagsDeoptEveryNTimes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsDeoptEveryNTimes() {
    Tunable::ctor(
        kFlagsDeoptEveryNTimes.p(),
        string_view { __data_: c"flags.deopt_every_n_times".as_ptr(), __size_: 25 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --deopt-every-n-times=N, with N from the list of Fuzzilli".as_ptr(),
            __size_: 72,
        },
    );
}

pub static kFlagsNoUseIc: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoUseIc() {
    Tunable::ctor(
        kFlagsNoUseIc.p(),
        string_view { __data_: c"flags.no_use_ic".as_ptr(), __size_: 15 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --no-use-ic: the inline caches collect no feedback".as_ptr(),
            __size_: 65,
        },
    );
}

pub static kFlagsDisableLoopStackChecks: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsDisableLoopStackChecks() {
    Tunable::ctor(
        kFlagsDisableLoopStackChecks.p(),
        string_view { __data_: c"flags.disable_loop_stack_checks".as_ptr(), __size_: 31 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --disable-loop-stack-checks".as_ptr(), __size_: 42 },
    );
}

pub static kFlagsStackSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStackSize() {
    Tunable::ctor(
        kFlagsStackSize.p(),
        string_view { __data_: c"flags.stack_size".as_ptr(), __size_: 16 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stack-size=N".as_ptr(), __size_: 29 },
    );
}

pub static kFlagsStackSizeMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStackSizeMin() {
    Tunable::ctor(
        kFlagsStackSizeMin.p(),
        string_view { __data_: c"flags.stack_size_min".as_ptr(), __size_: 20 },
        54.0,
        54.0,
        984.0,
        string_view { __data_: c"smallest N of --stack-size=N, in KB".as_ptr(), __size_: 35 },
    );
}

pub static kFlagsStackSizeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStackSizeMax() {
    Tunable::ctor(
        kFlagsStackSizeMax.p(),
        string_view { __data_: c"flags.stack_size_max".as_ptr(), __size_: 20 },
        863.0,
        54.0,
        984.0,
        string_view { __data_: c"largest N of --stack-size=N, in KB".as_ptr(), __size_: 34 },
    );
}

pub static kFlagsNoEnableSse3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableSse3() {
    Tunable::ctor(
        kFlagsNoEnableSse3.p(),
        string_view { __data_: c"flags.no_enable_sse3".as_ptr(), __size_: 20 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-sse3".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableSsse3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableSsse3() {
    Tunable::ctor(
        kFlagsNoEnableSsse3.p(),
        string_view { __data_: c"flags.no_enable_ssse3".as_ptr(), __size_: 21 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-ssse3".as_ptr(), __size_: 32 },
    );
}

pub static kFlagsNoEnableSse41: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableSse41() {
    Tunable::ctor(
        kFlagsNoEnableSse41.p(),
        string_view { __data_: c"flags.no_enable_sse4_1".as_ptr(), __size_: 22 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-sse4-1".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsNoEnableSse42: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableSse42() {
    Tunable::ctor(
        kFlagsNoEnableSse42.p(),
        string_view { __data_: c"flags.no_enable_sse4_2".as_ptr(), __size_: 22 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-sse4-2".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsNoEnableAvx: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableAvx() {
    Tunable::ctor(
        kFlagsNoEnableAvx.p(),
        string_view { __data_: c"flags.no_enable_avx".as_ptr(), __size_: 19 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-avx".as_ptr(), __size_: 30 },
    );
}

pub static kFlagsNoEnableAvx2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableAvx2() {
    Tunable::ctor(
        kFlagsNoEnableAvx2.p(),
        string_view { __data_: c"flags.no_enable_avx2".as_ptr(), __size_: 20 },
        0.0083,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-avx2".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableSahf: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableSahf() {
    Tunable::ctor(
        kFlagsNoEnableSahf.p(),
        string_view { __data_: c"flags.no_enable_sahf".as_ptr(), __size_: 20 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-sahf".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableFma3: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableFma3() {
    Tunable::ctor(
        kFlagsNoEnableFma3.p(),
        string_view { __data_: c"flags.no_enable_fma3".as_ptr(), __size_: 20 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-fma3".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableBmi1: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableBmi1() {
    Tunable::ctor(
        kFlagsNoEnableBmi1.p(),
        string_view { __data_: c"flags.no_enable_bmi1".as_ptr(), __size_: 20 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-bmi1".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableBmi2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableBmi2() {
    Tunable::ctor(
        kFlagsNoEnableBmi2.p(),
        string_view { __data_: c"flags.no_enable_bmi2".as_ptr(), __size_: 20 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-bmi2".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsNoEnableLzcnt: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnableLzcnt() {
    Tunable::ctor(
        kFlagsNoEnableLzcnt.p(),
        string_view { __data_: c"flags.no_enable_lzcnt".as_ptr(), __size_: 21 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-lzcnt".as_ptr(), __size_: 32 },
    );
}

pub static kFlagsNoEnablePopcnt: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoEnablePopcnt() {
    Tunable::ctor(
        kFlagsNoEnablePopcnt.p(),
        string_view { __data_: c"flags.no_enable_popcnt".as_ptr(), __size_: 22 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-enable-popcnt".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsNoMaglevInlining: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevInlining() {
    Tunable::ctor(
        kFlagsNoMaglevInlining.p(),
        string_view { __data_: c"flags.no_maglev_inlining".as_ptr(), __size_: 24 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-inlining".as_ptr(), __size_: 35 },
    );
}

pub static kFlagsNoMaglevPolyCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevPolyCalls() {
    Tunable::ctor(
        kFlagsNoMaglevPolyCalls.p(),
        string_view { __data_: c"flags.no_maglev_poly_calls".as_ptr(), __size_: 26 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-poly-calls".as_ptr(), __size_: 37 },
    );
}

pub static kFlagsNoMaglevEscapeAnalysis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevEscapeAnalysis() {
    Tunable::ctor(
        kFlagsNoMaglevEscapeAnalysis.p(),
        string_view { __data_: c"flags.no_maglev_escape_analysis".as_ptr(), __size_: 31 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-escape-analysis".as_ptr(), __size_: 42 },
    );
}

pub static kFlagsNoMaglevOptimisticPeeledLoops: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevOptimisticPeeledLoops() {
    Tunable::ctor(
        kFlagsNoMaglevOptimisticPeeledLoops.p(),
        string_view { __data_: c"flags.no_maglev_optimistic_peeled_loops".as_ptr(), __size_: 39 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-optimistic-peeled-loops".as_ptr(), __size_: 50 },
    );
}

pub static kFlagsNoMaglevTruncation: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevTruncation() {
    Tunable::ctor(
        kFlagsNoMaglevTruncation.p(),
        string_view { __data_: c"flags.no_maglev_truncation".as_ptr(), __size_: 26 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-truncation".as_ptr(), __size_: 37 },
    );
}

pub static kFlagsNoMaglevCse: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevCse() {
    Tunable::ctor(
        kFlagsNoMaglevCse.p(),
        string_view { __data_: c"flags.no_maglev_cse".as_ptr(), __size_: 19 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-maglev-cse".as_ptr(), __size_: 30 },
    );
}

pub static kFlagsStressCompaction: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressCompaction() {
    Tunable::ctor(
        kFlagsStressCompaction.p(),
        string_view { __data_: c"flags.stress_compaction".as_ptr(), __size_: 23 },
        0.03,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-compaction".as_ptr(), __size_: 34 },
    );
}

pub static kFlagsStressCompactionRandom: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressCompactionRandom() {
    Tunable::ctor(
        kFlagsStressCompactionRandom.p(),
        string_view { __data_: c"flags.stress_compaction_random".as_ptr(), __size_: 30 },
        0.03,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-compaction-random".as_ptr(), __size_: 41 },
    );
}

pub static kFlagsStressMarking: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressMarking() {
    Tunable::ctor(
        kFlagsStressMarking.p(),
        string_view { __data_: c"flags.stress_marking".as_ptr(), __size_: 20 },
        0.04,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-marking=N".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsStressMarkingMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressMarkingMin() {
    Tunable::ctor(
        kFlagsStressMarkingMin.p(),
        string_view { __data_: c"flags.stress_marking_min".as_ptr(), __size_: 24 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"smallest N of --stress-marking=N".as_ptr(), __size_: 32 },
    );
}

pub static kFlagsStressMarkingMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressMarkingMax() {
    Tunable::ctor(
        kFlagsStressMarkingMax.p(),
        string_view { __data_: c"flags.stress_marking_max".as_ptr(), __size_: 24 },
        1e02,
        0.0,
        1e02,
        string_view { __data_: c"largest N of --stress-marking=N".as_ptr(), __size_: 31 },
    );
}

pub static kFlagsStressScavenge: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressScavenge() {
    Tunable::ctor(
        kFlagsStressScavenge.p(),
        string_view { __data_: c"flags.stress_scavenge".as_ptr(), __size_: 21 },
        0.04,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-scavenge=N".as_ptr(), __size_: 34 },
    );
}

pub static kFlagsStressScavengeMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressScavengeMin() {
    Tunable::ctor(
        kFlagsStressScavengeMin.p(),
        string_view { __data_: c"flags.stress_scavenge_min".as_ptr(), __size_: 25 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"smallest N of --stress-scavenge=N".as_ptr(), __size_: 33 },
    );
}

pub static kFlagsStressScavengeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressScavengeMax() {
    Tunable::ctor(
        kFlagsStressScavengeMax.p(),
        string_view { __data_: c"flags.stress_scavenge_max".as_ptr(), __size_: 25 },
        1e02,
        0.0,
        1e02,
        string_view { __data_: c"largest N of --stress-scavenge=N".as_ptr(), __size_: 32 },
    );
}

pub static kFlagsGcInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsGcInterval() {
    Tunable::ctor(
        kFlagsGcInterval.p(),
        string_view { __data_: c"flags.gc_interval".as_ptr(), __size_: 17 },
        0.02,
        0.0,
        1.0,
        string_view { __data_: c"probability of --gc-interval=N".as_ptr(), __size_: 30 },
    );
}

pub static kFlagsGcIntervalMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsGcIntervalMin() {
    Tunable::ctor(
        kFlagsGcIntervalMin.p(),
        string_view { __data_: c"flags.gc_interval_min".as_ptr(), __size_: 21 },
        1e02,
        1.0,
        1e06,
        string_view { __data_: c"smallest N of --gc-interval=N".as_ptr(), __size_: 29 },
    );
}

pub static kFlagsGcIntervalMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsGcIntervalMax() {
    Tunable::ctor(
        kFlagsGcIntervalMax.p(),
        string_view { __data_: c"flags.gc_interval_max".as_ptr(), __size_: 21 },
        1e04,
        1.0,
        1e06,
        string_view { __data_: c"largest N of --gc-interval=N".as_ptr(), __size_: 28 },
    );
}

pub static kFlagsRandomGcInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRandomGcInterval() {
    Tunable::ctor(
        kFlagsRandomGcInterval.p(),
        string_view { __data_: c"flags.random_gc_interval".as_ptr(), __size_: 24 },
        0.02,
        0.0,
        1.0,
        string_view { __data_: c"probability of --random-gc-interval=N".as_ptr(), __size_: 37 },
    );
}

pub static kFlagsRandomGcIntervalMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRandomGcIntervalMin() {
    Tunable::ctor(
        kFlagsRandomGcIntervalMin.p(),
        string_view { __data_: c"flags.random_gc_interval_min".as_ptr(), __size_: 28 },
        1e03,
        1.0,
        1e06,
        string_view { __data_: c"smallest N of --random-gc-interval=N".as_ptr(), __size_: 36 },
    );
}

pub static kFlagsRandomGcIntervalMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRandomGcIntervalMax() {
    Tunable::ctor(
        kFlagsRandomGcIntervalMax.p(),
        string_view { __data_: c"flags.random_gc_interval_max".as_ptr(), __size_: 28 },
        1e04,
        1.0,
        1e06,
        string_view { __data_: c"largest N of --random-gc-interval=N".as_ptr(), __size_: 35 },
    );
}

pub static kFlagsStressFlushCode: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressFlushCode() {
    Tunable::ctor(
        kFlagsStressFlushCode.p(),
        string_view { __data_: c"flags.stress_flush_code".as_ptr(), __size_: 23 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-flush-code".as_ptr(), __size_: 34 },
    );
}

pub static kFlagsNoFlushBytecode: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoFlushBytecode() {
    Tunable::ctor(
        kFlagsNoFlushBytecode.p(),
        string_view { __data_: c"flags.no_flush_bytecode".as_ptr(), __size_: 23 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --no-flush-bytecode".as_ptr(), __size_: 34 },
    );
}

pub static kFlagsMinorMs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMinorMs() {
    Tunable::ctor(
        kFlagsMinorMs.p(),
        string_view { __data_: c"flags.minor_ms".as_ptr(), __size_: 14 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --minor-ms".as_ptr(), __size_: 25 },
    );
}

pub static kFlagsScavengerChaosMode: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsScavengerChaosMode() {
    Tunable::ctor(
        kFlagsScavengerChaosMode.p(),
        string_view { __data_: c"flags.scavenger_chaos_mode".as_ptr(), __size_: 26 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --scavenger-chaos-mode, together with --scavenger-chaos-mode-threshold=N"
                .as_ptr(),
            __size_: 87,
        },
    );
}

pub static kFlagsScavengerChaosThresholdMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsScavengerChaosThresholdMin() {
    Tunable::ctor(
        kFlagsScavengerChaosThresholdMin.p(),
        string_view { __data_: c"flags.scavenger_chaos_mode_threshold_min".as_ptr(), __size_: 40 },
        0.0,
        0.0,
        1e02,
        string_view { __data_: c"smallest N of --scavenger-chaos-mode-threshold=N".as_ptr(), __size_: 48 },
    );
}

pub static kFlagsScavengerChaosThresholdMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsScavengerChaosThresholdMax() {
    Tunable::ctor(
        kFlagsScavengerChaosThresholdMax.p(),
        string_view { __data_: c"flags.scavenger_chaos_mode_threshold_max".as_ptr(), __size_: 40 },
        1e02,
        0.0,
        1e02,
        string_view { __data_: c"largest N of --scavenger-chaos-mode-threshold=N".as_ptr(), __size_: 47 },
    );
}

pub static kFlagsStressDescriptorArrayTrimming: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressDescriptorArrayTrimming() {
    Tunable::ctor(
        kFlagsStressDescriptorArrayTrimming.p(),
        string_view { __data_: c"flags.stress_descriptor_array_trimming".as_ptr(), __size_: 38 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --stress-descriptor-array-trimming".as_ptr(), __size_: 49 },
    );
}

pub static kFlagsStressObjectPinning: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressObjectPinning() {
    Tunable::ctor(
        kFlagsStressObjectPinning.p(),
        string_view { __data_: c"flags.stress_scavenger_conservative_object_pinning_random".as_ptr(), __size_: 57 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of --stress-scavenger-conservative-object-pinning-random".as_ptr(),
            __size_: 68,
        },
    );
}

pub static kFlagsPreciseObjectPinning: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsPreciseObjectPinning() {
    Tunable::ctor(
        kFlagsPreciseObjectPinning.p(),
        string_view { __data_: c"flags.precise_object_pinning".as_ptr(), __size_: 28 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability of --precise-object-pinning".as_ptr(), __size_: 39 },
    );
}

pub static kFlagsMaglevAsTopTier: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevAsTopTier() {
    Tunable::ctor(kFlagsMaglevAsTopTier.p(), string_view { __data_: c"flags.maglev_as_top_tier".as_ptr(), __size_: 24 }, 0.5, 0.0, 1.0, string_view { __data_: c"Maglev profile: probability of --maglev-as-top-tier, when the d8 flags of the configuration have --no-turbofan".as_ptr(), __size_: 110 });
}

pub static kFlagsMaglevInlineApiCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsMaglevInlineApiCalls() {
    Tunable::ctor(
        kFlagsMaglevInlineApiCalls.p(),
        string_view { __data_: c"flags.maglev_inline_api_calls".as_ptr(), __size_: 29 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Maglev profile: probability of --maglev-inline-api-calls".as_ptr(), __size_: 56 },
    );
}

pub static kFlagsOptimizeMaglevToTurbofan: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsOptimizeMaglevToTurbofan() {
    Tunable::ctor(
        kFlagsOptimizeMaglevToTurbofan.p(),
        string_view { __data_: c"flags.optimize_maglev_to_turbofan".as_ptr(), __size_: 33 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --optimize-maglev-optimizes-to-turbofan".as_ptr(),
            __size_: 72,
        },
    );
}

pub static kFlagsStressConcurrentInlining: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressConcurrentInlining() {
    Tunable::ctor(
        kFlagsStressConcurrentInlining.p(),
        string_view { __data_: c"flags.stress_concurrent_inlining".as_ptr(), __size_: 32 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --stress-concurrent-inlining".as_ptr(), __size_: 61 },
    );
}

pub static kFlagsStressConcurrentInliningAttachCode: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressConcurrentInliningAttachCode() {
    Tunable::ctor(
        kFlagsStressConcurrentInliningAttachCode.p(),
        string_view { __data_: c"flags.stress_concurrent_inlining_attach_code".as_ptr(), __size_: 44 },
        0.05,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --stress-concurrent-inlining-attach-code".as_ptr(),
            __size_: 73,
        },
    );
}

pub static kFlagsRecompilationQueueLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationQueueLength() {
    Tunable::ctor(
        kFlagsRecompilationQueueLength.p(),
        string_view { __data_: c"flags.concurrent_recompilation_queue_length".as_ptr(), __size_: 43 },
        0.04,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --concurrent-recompilation-queue-length=N".as_ptr(),
            __size_: 74,
        },
    );
}

pub static kFlagsRecompilationQueueLengthMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationQueueLengthMin() {
    Tunable::ctor(
        kFlagsRecompilationQueueLengthMin.p(),
        string_view { __data_: c"flags.concurrent_recompilation_queue_length_min".as_ptr(), __size_: 47 },
        4.0,
        1.0,
        1e03,
        string_view { __data_: c"smallest N of --concurrent-recompilation-queue-length=N".as_ptr(), __size_: 55 },
    );
}

pub static kFlagsRecompilationQueueLengthMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationQueueLengthMax() {
    Tunable::ctor(
        kFlagsRecompilationQueueLengthMax.p(),
        string_view { __data_: c"flags.concurrent_recompilation_queue_length_max".as_ptr(), __size_: 47 },
        64.0,
        1.0,
        1e03,
        string_view { __data_: c"largest N of --concurrent-recompilation-queue-length=N".as_ptr(), __size_: 54 },
    );
}

pub static kFlagsRecompilationDelay: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationDelay() {
    Tunable::ctor(kFlagsRecompilationDelay.p(), string_view { __data_: c"flags.concurrent_recompilation_delay".as_ptr(), __size_: 36 }, 0.04, 0.0, 1.0, string_view { __data_: c"Turbolev profile: probability of --concurrent-recompilation-delay=N: a delay of N ms for each concurrent compilation job".as_ptr(), __size_: 120 });
}

pub static kFlagsRecompilationDelayMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationDelayMin() {
    Tunable::ctor(
        kFlagsRecompilationDelayMin.p(),
        string_view { __data_: c"flags.concurrent_recompilation_delay_min".as_ptr(), __size_: 40 },
        1.0,
        0.0,
        1e04,
        string_view { __data_: c"smallest N of --concurrent-recompilation-delay=N".as_ptr(), __size_: 48 },
    );
}

pub static kFlagsRecompilationDelayMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsRecompilationDelayMax() {
    Tunable::ctor(
        kFlagsRecompilationDelayMax.p(),
        string_view { __data_: c"flags.concurrent_recompilation_delay_max".as_ptr(), __size_: 40 },
        5e02,
        0.0,
        1e04,
        string_view { __data_: c"largest N of --concurrent-recompilation-delay=N".as_ptr(), __size_: 47 },
    );
}

pub static kFlagsTurbolevInlinedSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevInlinedSize() {
    Tunable::ctor(
        kFlagsTurbolevInlinedSize.p(),
        string_view { __data_: c"flags.turbolev_inlined_size".as_ptr(), __size_: 27 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --max-inlined-bytecode-size=N".as_ptr(),
            __size_: 62,
        },
    );
}

pub static kFlagsTurbolevInlinedSizeMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevInlinedSizeMin() {
    Tunable::ctor(
        kFlagsTurbolevInlinedSizeMin.p(),
        string_view { __data_: c"flags.turbolev_inlined_size_min".as_ptr(), __size_: 31 },
        0.0,
        0.0,
        1e05,
        string_view { __data_: c"smallest N of --max-inlined-bytecode-size=N".as_ptr(), __size_: 43 },
    );
}

pub static kFlagsTurbolevInlinedSizeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevInlinedSizeMax() {
    Tunable::ctor(
        kFlagsTurbolevInlinedSizeMax.p(),
        string_view { __data_: c"flags.turbolev_inlined_size_max".as_ptr(), __size_: 31 },
        9.2e02,
        0.0,
        1e05,
        string_view { __data_: c"largest N of --max-inlined-bytecode-size=N".as_ptr(), __size_: 42 },
    );
}

pub static kFlagsTurbolevInlinedSizeCumulative: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevInlinedSizeCumulative() {
    Tunable::ctor(kFlagsTurbolevInlinedSizeCumulative.p(), string_view { __data_: c"flags.turbolev_inlined_size_cumulative".as_ptr(), __size_: 38 }, 1.0, 0.0, 1.0, string_view { __data_: c"Turbolev profile: probability of --max-inlined-bytecode-size-cumulative=N+M, when --max-inlined-bytecode-size=N is drawn".as_ptr(), __size_: 120 });
}

pub static kFlagsTurbolevInlinedSizeCumulativeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevInlinedSizeCumulativeMax() {
    Tunable::ctor(
        kFlagsTurbolevInlinedSizeCumulativeMax.p(),
        string_view { __data_: c"flags.turbolev_inlined_size_cumulative_extra_max".as_ptr(), __size_: 48 },
        9.2e02,
        0.0,
        1e05,
        string_view { __data_: c"largest M of --max-inlined-bytecode-size-cumulative=N+M".as_ptr(), __size_: 55 },
    );
}

pub static kFlagsTurbolevSmallInlinedSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevSmallInlinedSize() {
    Tunable::ctor(
        kFlagsTurbolevSmallInlinedSize.p(),
        string_view { __data_: c"flags.turbolev_small_inlined_size".as_ptr(), __size_: 33 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_:
                c"Turbolev profile: probability of --max-inlined-bytecode-size-small=N, when the size 0 is not drawn"
                    .as_ptr(),
            __size_: 98,
        },
    );
}

pub static kFlagsTurbolevSmallInlinedSizeMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevSmallInlinedSizeMin() {
    Tunable::ctor(
        kFlagsTurbolevSmallInlinedSizeMin.p(),
        string_view { __data_: c"flags.turbolev_small_inlined_size_min".as_ptr(), __size_: 37 },
        0.0,
        0.0,
        1e05,
        string_view { __data_: c"smallest N of --max-inlined-bytecode-size-small=N".as_ptr(), __size_: 49 },
    );
}

pub static kFlagsTurbolevSmallInlinedSizeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevSmallInlinedSizeMax() {
    Tunable::ctor(
        kFlagsTurbolevSmallInlinedSizeMax.p(),
        string_view { __data_: c"flags.turbolev_small_inlined_size_max".as_ptr(), __size_: 37 },
        54.0,
        0.0,
        1e05,
        string_view { __data_: c"largest N of --max-inlined-bytecode-size-small=N".as_ptr(), __size_: 48 },
    );
}

pub static kFlagsTurbolevHeapNumInlinedSize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevHeapNumInlinedSize() {
    Tunable::ctor(
        kFlagsTurbolevHeapNumInlinedSize.p(),
        string_view { __data_: c"flags.turbolev_heapnum_inlined_size".as_ptr(), __size_: 35 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --max-inlined-bytecode-size-small-with-heapnum-in-out=N"
                .as_ptr(),
            __size_: 88,
        },
    );
}

pub static kFlagsTurbolevHeapNumInlinedSizeMin: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevHeapNumInlinedSizeMin() {
    Tunable::ctor(
        kFlagsTurbolevHeapNumInlinedSizeMin.p(),
        string_view { __data_: c"flags.turbolev_heapnum_inlined_size_min".as_ptr(), __size_: 39 },
        0.0,
        0.0,
        1e05,
        string_view {
            __data_: c"smallest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kFlagsTurbolevHeapNumInlinedSizeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurbolevHeapNumInlinedSizeMax() {
    Tunable::ctor(
        kFlagsTurbolevHeapNumInlinedSizeMax.p(),
        string_view { __data_: c"flags.turbolev_heapnum_inlined_size_max".as_ptr(), __size_: 39 },
        1.5e02,
        0.0,
        1e05,
        string_view {
            __data_: c"largest N of --max-inlined-bytecode-size-small-with-heapnum-in-out=N".as_ptr(),
            __size_: 68,
        },
    );
}

pub static kFlagsNoMaglevRangeAnalysis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoMaglevRangeAnalysis() {
    Tunable::ctor(
        kFlagsNoMaglevRangeAnalysis.p(),
        string_view { __data_: c"flags.no_maglev_range_analysis".as_ptr(), __size_: 30 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-maglev-range-analysis".as_ptr(), __size_: 59 },
    );
}

pub static kFlagsNoStringConcatEscapeAnalysis: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoStringConcatEscapeAnalysis() {
    Tunable::ctor(
        kFlagsNoStringConcatEscapeAnalysis.p(),
        string_view { __data_: c"flags.no_turboshaft_string_concat_escape_analysis".as_ptr(), __size_: 49 },
        0.025,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turboshaft-string-concat-escape-analysis".as_ptr(),
            __size_: 78,
        },
    );
}

pub static kFlagsInstructionScheduling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsInstructionScheduling() {
    Tunable::ctor(
        kFlagsInstructionScheduling.p(),
        string_view { __data_: c"flags.turbo_instruction_scheduling".as_ptr(), __size_: 34 },
        0.075,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --turbo-instruction-scheduling".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kFlagsStressInstructionScheduling: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsStressInstructionScheduling() {
    Tunable::ctor(
        kFlagsStressInstructionScheduling.p(),
        string_view { __data_: c"flags.turbo_stress_instruction_scheduling".as_ptr(), __size_: 41 },
        0.075,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --turbo-stress-instruction-scheduling".as_ptr(),
            __size_: 70,
        },
    );
}

pub static kFlagsNoTurboMoveOptimization: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboMoveOptimization() {
    Tunable::ctor(
        kFlagsNoTurboMoveOptimization.p(),
        string_view { __data_: c"flags.no_turbo_move_optimization".as_ptr(), __size_: 32 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-turbo-move-optimization".as_ptr(), __size_: 61 },
    );
}

pub static kFlagsNoTurboJt: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboJt() {
    Tunable::ctor(
        kFlagsNoTurboJt.p(),
        string_view { __data_: c"flags.no_turbo_jt".as_ptr(), __size_: 17 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-turbo-jt".as_ptr(), __size_: 46 },
    );
}

pub static kFlagsNoTurboStoreElimination: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboStoreElimination() {
    Tunable::ctor(
        kFlagsNoTurboStoreElimination.p(),
        string_view { __data_: c"flags.no_turbo_store_elimination".as_ptr(), __size_: 32 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-turbo-store-elimination".as_ptr(), __size_: 61 },
    );
}

pub static kFlagsNoTurboLoopRotation: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboLoopRotation() {
    Tunable::ctor(
        kFlagsNoTurboLoopRotation.p(),
        string_view { __data_: c"flags.no_turbo_loop_rotation".as_ptr(), __size_: 28 },
        0.025,
        0.0,
        1.0,
        string_view { __data_: c"Turbolev profile: probability of --no-turbo-loop-rotation".as_ptr(), __size_: 57 },
    );
}

pub static kFlagsNoTurboAllocationFolding: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsNoTurboAllocationFolding() {
    Tunable::ctor(
        kFlagsNoTurboAllocationFolding.p(),
        string_view { __data_: c"flags.no_turbo_allocation_folding".as_ptr(), __size_: 33 },
        0.025,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --no-turbo-allocation-folding".as_ptr(),
            __size_: 62,
        },
    );
}

pub static kFlagsTurboshaftVerifyLoadElimination: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurboshaftVerifyLoadElimination() {
    Tunable::ctor(
        kFlagsTurboshaftVerifyLoadElimination.p(),
        string_view { __data_: c"flags.turboshaft_verify_load_elimination".as_ptr(), __size_: 40 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --turboshaft-verify-load-elimination".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kFlagsTurboshaftVerifyTaggedness: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTurboshaftVerifyTaggedness() {
    Tunable::ctor(
        kFlagsTurboshaftVerifyTaggedness.p(),
        string_view { __data_: c"flags.turboshaft_verify_load_store_taggedness".as_ptr(), __size_: 45 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"Turbolev profile: probability of --turboshaft-verify-load-store-taggedness".as_ptr(),
            __size_: 74,
        },
    );
}

// The values of --deopt-every-n-times=N in the V8 profile of Fuzzilli.
pub static kDeoptEveryNTimesValues: rt::Const<[i32; 7]> = rt::Const::new([100, 250, 500, 1000, 2500, 5000, 10000]);

pub static kFlagsTargetGuidedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetGuidedChance() {
    Tunable::ctor(
        kFlagsTargetGuidedChance.p(),
        string_view { __data_: c"flags.target_guided_chance".as_ptr(), __size_: 26 },
        0.75,
        0.0,
        1.0,
        string_view {
            __data_:
                c"change-based fuzzing: probability that a new target process picks flags that reached target edges"
                    .as_ptr(),
            __size_: 97,
        },
    );
}

pub static kFlagsTargetGuidedWarmup: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetGuidedWarmup() {
    Tunable::ctor(
        kFlagsTargetGuidedWarmup.p(),
        string_view { __data_: c"flags.target_guided_warmup".as_ptr(), __size_: 26 },
        4.0,
        0.0,
        1e03,
        string_view {
            __data_:
                c"change-based fuzzing: completed children before flags.target_guided_chance scales with the miss rate"
                    .as_ptr(),
            __size_: 100,
        },
    );
}

pub static kFlagsTargetMutateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetMutateChance() {
    Tunable::ctor(
        kFlagsTargetMutateChance.p(),
        string_view { __data_: c"flags.target_mutate_chance".as_ptr(), __size_: 26 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that target-guided flags are combined with a fresh random flag draw".as_ptr(),
            __size_: 79,
        },
    );
}

pub static kFlagsTargetKeepChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetKeepChance() {
    Tunable::ctor(
        kFlagsTargetKeepChance.p(),
        string_view { __data_: c"flags.target_keep_chance".as_ptr(), __size_: 24 },
        0.85,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that CombineD8Flags keeps each flag of the base set".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kFlagsTargetTournament: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetTournament() {
    Tunable::ctor(
        kFlagsTargetTournament.p(),
        string_view { __data_: c"flags.target_tournament".as_ptr(), __size_: 23 },
        4.0,
        1.0,
        32.0,
        string_view { __data_: c"tournament size when picking target-hitting flags".as_ptr(), __size_: 49 },
    );
}

pub static kFlagsTargetProbeExecs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFlagsTargetProbeExecs() {
    Tunable::ctor(
        kFlagsTargetProbeExecs.p(),
        string_view { __data_: c"flags.target_probe_execs".as_ptr(), __size_: 24 },
        64.0,
        0.0,
        1e04,
        string_view {
            __data_: c"change-based fuzzing: executions without a target hit before a child respawns".as_ptr(),
            __size_: 77,
        },
    );
}

pub unsafe fn FlagPrefix(flag: string_view) -> string_view {
    let eq: usize = flag.find(b'=' as i8, 0);
    if eq == usize::MAX { flag } else { flag.__Cr_substr_usize_usize_const_620df(0, eq) }
}

pub unsafe fn FlagIntValue(flag: *const string) -> isize {
    let eq = string::find(flag, b'=' as i8, 0);
    (if eq == usize::MAX {
        -1i64
    } else {
        strtoll(string::c_str(flag).add(eq).add(1), std::ptr::null_mut::<*mut i8>(), 10)
    }) as isize
}

pub unsafe fn ContainsFlag(list: *const vector_string, name: string_view) -> bool {
    any_of_ce63(
        vector_string::__Cr_begin_const_912fb(list),
        vector_string::__Cr_end_const_a4519(list),
        ContainsFlag_Lambda { name },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsFlag_Lambda {
    pub name: string_view,
}

impl ContainsFlag_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const string) -> bool {
        op_eq_i8_char_traits_i8_1((*this).name, string::to_string_view(f))
    }
}

pub unsafe fn SanitizeD8Flags(mut flags: *mut vector_string, fixed_args: *const vector_string) {
    let mut deduped = vector_string::__Cr_new_5aa64();
    let _deduped = rt::guard(&raw mut deduped);
    vector_string::__Cr_reserve_usize_5c159(&raw mut deduped, vector_string::__Cr_size_const_b1cb9(flags));
    let range_1: *mut vector_string = flags;
    for flag in rt::each(vector_string::__Cr_begin_03773(range_1).__i_, vector_string::__Cr_end_a9b74(range_1).__i_) {
        let prefix = FlagPrefix(string::to_string_view(flag));
        let seen = any_of___wrap_iter_string_ptr_Lambda(
            vector_string::__Cr_begin_03773(&raw mut deduped),
            vector_string::__Cr_end_a9b74(&raw mut deduped),
            SanitizeD8Flags_Lambda_477 { prefix },
        );
        if !seen {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut deduped, flag);
        }
    }
    vector_string::__Cr_op_assign_vector_string_ref_03688(flags, &raw mut deduped);
    let has_fixed = SanitizeD8Flags_Lambda_486 { fixed_args };
    let has_any = SanitizeD8Flags_Lambda_489 { flags: &raw mut flags, fixed_args };
    let remove_exact = SanitizeD8Flags_Lambda_492 { flags: &raw mut flags };
    let remove_prefix = SanitizeD8Flags_Lambda_498 { flags: &raw mut flags };
    // --maglev-as-top-tier turns off Turbofan and Turbolev, and turns on Maglev.
    // Thus it clashes with these flags.
    if SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--turbofan".as_ptr(), __size_: 10 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--turbolev".as_ptr(), __size_: 10 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--turbolev-future".as_ptr(), __size_: 17 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--no-maglev".as_ptr(), __size_: 11 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--jitless".as_ptr(), __size_: 9 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--lite-mode".as_ptr(), __size_: 11 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--disable-optimizing-compilers".as_ptr(), __size_: 30 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--maglev-as-top-tier".as_ptr(), __size_: 20 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--stress-concurrent-inlining".as_ptr(), __size_: 28 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--stress-concurrent-inlining-attach-code".as_ptr(), __size_: 40 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--assert-types".as_ptr(), __size_: 14 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--single-threaded".as_ptr(), __size_: 17 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--maglev-as-top-tier".as_ptr(), __size_: 20 },
        );
    }
    if SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--assert-types".as_ptr(), __size_: 14 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--single-threaded".as_ptr(), __size_: 17 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--no-concurrent-recompilation".as_ptr(), __size_: 29 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--no-turbofan".as_ptr(), __size_: 13 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--jitless".as_ptr(), __size_: 9 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--lite-mode".as_ptr(), __size_: 11 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--disable-optimizing-compilers".as_ptr(), __size_: 30 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--maglev-as-top-tier".as_ptr(), __size_: 20 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--turboshaft-assert-types".as_ptr(), __size_: 25 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--stress-concurrent-inlining".as_ptr(), __size_: 28 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--stress-concurrent-inlining-attach-code".as_ptr(), __size_: 40 },
        );
    }
    // --always-sparkplug turns --sparkplug back on, so keep at most one.
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--always-sparkplug".as_ptr(), __size_: 18 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--sparkplug".as_ptr(), __size_: 11 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--no-sparkplug".as_ptr(), __size_: 14 },
        );
    } else if SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--no-sparkplug".as_ptr(), __size_: 14 },
    ) || SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--jitless".as_ptr(), __size_: 9 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--always-sparkplug".as_ptr(), __size_: 18 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--verify-bytecode-light".as_ptr(), __size_: 23 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-verify-bytecode-full".as_ptr(), __size_: 25 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--verify-bytecode-full".as_ptr(), __size_: 22 },
        );
    }
    if SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--verify-bytecode-full".as_ptr(), __size_: 22 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-verify-bytecode-light".as_ptr(), __size_: 26 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--verify-bytecode-light".as_ptr(), __size_: 23 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-turbofan".as_ptr(), __size_: 13 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--jitless".as_ptr(), __size_: 9 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--lite-mode".as_ptr(), __size_: 11 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--disable-optimizing-compilers".as_ptr(), __size_: 30 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--always-osr-from-maglev".as_ptr(), __size_: 24 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--optimize-maglev-optimizes-to-turbofan".as_ptr(), __size_: 39 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--jitless".as_ptr(), __size_: 9 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--lite-mode".as_ptr(), __size_: 11 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--disable-optimizing-compilers".as_ptr(), __size_: 30 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--maglev-future".as_ptr(), __size_: 15 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--verify-turboshaft".as_ptr(), __size_: 19 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--jit-fuzzing".as_ptr(), __size_: 13 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-turbofan".as_ptr(), __size_: 13 },
    ) && SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-maglev".as_ptr(), __size_: 11 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--jit-fuzzing".as_ptr(), __size_: 13 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--max-lazy".as_ptr(), __size_: 10 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--jit-fuzzing".as_ptr(), __size_: 13 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--no-lazy".as_ptr(), __size_: 9 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--sandbox-fuzzing".as_ptr(), __size_: 17 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--sandbox-testing".as_ptr(), __size_: 17 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--stress-lazy".as_ptr(), __size_: 13 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--stress-lazy-source-positions".as_ptr(), __size_: 30 },
        );
    }
    if SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--empty-shared-heap".as_ptr(), __size_: 19 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--shared-strings".as_ptr(), __size_: 16 },
        );
    }
    if !SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--maglev-non-eager-inlining".as_ptr(), __size_: 27 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-maglev-non-eager-inlining".as_ptr(), __size_: 30 },
    ) {
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(), __size_: 42 },
        );
        SanitizeD8Flags_Lambda_492::call(
            &raw const remove_exact,
            string_view { __data_: c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(), __size_: 42 },
        );
    }
    if !SanitizeD8Flags_Lambda_489::call(
        &raw const has_any,
        string_view { __data_: c"--scavenger-chaos-mode".as_ptr(), __size_: 22 },
    ) || SanitizeD8Flags_Lambda_486::call(
        &raw const has_fixed,
        string_view { __data_: c"--no-scavenger-chaos-mode".as_ptr(), __size_: 25 },
    ) {
        SanitizeD8Flags_Lambda_498::call(
            &raw const remove_prefix,
            string_view { __data_: c"--scavenger-chaos-mode-threshold".as_ptr(), __size_: 32 },
        );
    }
    let size_it = __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_a7fe5(
        vector_string::__Cr_begin_03773(flags),
        vector_string::__Cr_end_a9b74(flags),
        SanitizeD8Flags_Lambda_582 { _empty: 0 },
    );
    let cum_it = __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_9f9e0(
        vector_string::__Cr_begin_03773(flags),
        vector_string::__Cr_end_a9b74(flags),
        SanitizeD8Flags_Lambda_586 { _empty: 0 },
    );
    let a_2 = vector_string::__Cr_end_a9b74(flags);
    if !op_eq___wrap_iter_string_ptr_ref(cum_it, a_2) {
        let a_4 = vector_string::__Cr_end_a9b74(flags);
        if op_eq___wrap_iter_string_ptr_ref(size_it, a_4)
            || FlagIntValue(cum_it.__Cr_op_deref_const_52dff()) < FlagIntValue(size_it.__Cr_op_deref_const_52dff())
        {
            vector_string::__Cr_erase___wrap_iter_const_string_ptr_e4503(
                flags,
                __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(cum_it),
            );
        } else if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_string_ptr(cum_it, size_it),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            iter_swap_22dd(size_it, cum_it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_477 {
    pub prefix: string_view,
}

impl SanitizeD8Flags_Lambda_477 {
    #[inline]
    pub unsafe fn call(this: *const Self, existing: *const string) -> bool {
        op_eq_i8_char_traits_i8_1(FlagPrefix(string::to_string_view(existing)), (*this).prefix)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_486 {
    pub fixed_args: *const vector_string,
}

impl SanitizeD8Flags_Lambda_486 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: string_view) -> bool { ContainsFlag((*this).fixed_args, name) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_489 {
    pub flags: *mut *mut vector_string,
    pub fixed_args: *const vector_string,
}

impl SanitizeD8Flags_Lambda_489 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: string_view) -> bool {
        ContainsFlag(*(*this).flags, name) || ContainsFlag((*this).fixed_args, name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_492 {
    pub flags: *mut *mut vector_string,
}

impl SanitizeD8Flags_Lambda_492 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: string_view) {
        vector_string::erase___wrap_iter_const_string_ptr___wrap_iter_const_(
            *(*this).flags,
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
                __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_bfb2f(
                    vector_string::__Cr_begin_03773(*(*this).flags),
                    vector_string::__Cr_end_a9b74(*(*this).flags),
                    SanitizeD8Flags_Lambda_call_Lambda_495 { name },
                ),
            ),
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
                vector_string::__Cr_end_a9b74(*(*this).flags),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_call_Lambda_495 {
    pub name: string_view,
}

impl SanitizeD8Flags_Lambda_call_Lambda_495 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const string) -> bool {
        op_eq_i8_char_traits_i8_1((*this).name, string::to_string_view(flag))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_498 {
    pub flags: *mut *mut vector_string,
}

impl SanitizeD8Flags_Lambda_498 {
    #[inline]
    pub unsafe fn call(this: *const Self, prefix: string_view) {
        vector_string::erase___wrap_iter_const_string_ptr___wrap_iter_const_(
            *(*this).flags,
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
                __Cr_remove_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_d5cbc(
                    vector_string::__Cr_begin_03773(*(*this).flags),
                    vector_string::__Cr_end_a9b74(*(*this).flags),
                    SanitizeD8Flags_Lambda_call_Lambda_500 { prefix },
                ),
            ),
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648(
                vector_string::__Cr_end_a9b74(*(*this).flags),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_call_Lambda_500 {
    pub prefix: string_view,
}

impl SanitizeD8Flags_Lambda_call_Lambda_500 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const string) -> bool {
        op_eq_i8_char_traits_i8_1(FlagPrefix(string::to_string_view(flag)), (*this).prefix)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_582 {
    pub _empty: u8,
}

impl SanitizeD8Flags_Lambda_582 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const string) -> bool {
        op_eq_i8_char_traits_i8_1(
            FlagPrefix(string::to_string_view(flag)),
            string_view { __data_: c"--max-inlined-bytecode-size".as_ptr(), __size_: 27 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeD8Flags_Lambda_586 {
    pub _empty: u8,
}

impl SanitizeD8Flags_Lambda_586 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const string) -> bool {
        op_eq_i8_char_traits_i8_1(
            FlagPrefix(string::to_string_view(flag)),
            string_view { __data_: c"--max-inlined-bytecode-size-cumulative".as_ptr(), __size_: 38 },
        )
    }
}

pub unsafe fn ParseD8FlagProfile(name: *const string, profile: *mut D8FlagProfile) -> bool {
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"maglev".as_ptr()) {
        *profile = d8_flag_profile::kMaglev;
        return true;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"turbolev".as_ptr()) {
        *profile = d8_flag_profile::kTurbolev;
        return true;
    }
    false
}

pub unsafe fn D8FlagProfileName(profile: D8FlagProfile) -> *const i8 {
    if profile == d8_flag_profile::kTurbolev { c"turbolev".as_ptr() } else { c"maglev".as_ptr() }
}

pub unsafe fn RandomD8Flags(
    ret: *mut vector_string,
    rng: *mut Random,
    profile: D8FlagProfile,
    fixed_args: *const vector_string,
) {
    *ret = vector_string::__Cr_new_5aa64();
    let _flags = rt::guard(ret);
    let maybe = RandomD8Flags_Lambda_619 { rng, flags: ret };
    // Adds FLAG=N, with N from min to max (both included).
    let mut add_value = RandomD8Flags_Lambda_627 { flags: ret, rng };
    let maybe_value = RandomD8Flags_Lambda_631 { rng, add_value: &raw mut add_value };
    let single_threaded: bool =
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsSingleThreaded.p(), c"--single-threaded".as_ptr())
            || ContainsFlag(fixed_args, string_view { __data_: c"--single-threaded".as_ptr(), __size_: 17 });
    let assert_types: bool =
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsAssertTypes.p(), c"--assert-types".as_ptr())
            || ContainsFlag(fixed_args, string_view { __data_: c"--assert-types".as_ptr(), __size_: 14 });
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsNoLazyFeedbackAllocation.p(),
        c"--no-lazy-feedback-allocation".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsNoBaselineBatchCompilation.p(),
        c"--no-baseline-batch-compilation".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsPrivateFieldBytecodes.p(),
        c"--private-field-bytecodes".as_ptr(),
    );
    if profile == d8_flag_profile::kTurbolev {
        // Turbolev builds its graph with the Maglev graph builder, so the builtin
        // reducers of Maglev apply to it too.
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsTurbolevDisableBuiltinReducers.p(),
            c"--maglev-disable-builtin-reducers".as_ptr(),
        );
        let small_size_zero = RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsTurbolevSmallInlinedSizeZero.p(),
            c"--max-inlined-bytecode-size-small=0".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsVerifyTurboshaft.p(), c"--verify-turboshaft".as_ptr());
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsTurboshaftVerifyReductions.p(),
            c"--turboshaft-verify-reductions".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsMaglevRangeVerification.p(),
            c"--maglev-range-verification".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsAlwaysOsrFromMaglev.p(),
            c"--always-osr-from-maglev".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoAdditiveSafeIntFeedback.p(),
            c"--no-additive-safe-int-feedback".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurbolevUntaggedPhis.p(),
            c"--no-turbolev-untagged-phis".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurbolevTruncatedInt32Phis.p(),
            c"--no-turbolev-truncated-int32-phis".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurbolevNonEagerInlining.p(),
            c"--no-turbolev-non-eager-inlining".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurbolevLoopPeeling.p(),
            c"--no-turbolev-non-eager-loop-peeling".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurbolevOsrLoopPeeling.p(),
            c"--no-turbolev-eager-loop-peeling-osr".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboshaftLoadElimination.p(),
            c"--no-turboshaft-load-elimination".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboshaftLoopUnrolling.p(),
            c"--no-turboshaft-loop-unrolling".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsOptimizeMaglevToTurbofan.p(),
            c"--optimize-maglev-optimizes-to-turbofan".as_ptr(),
        );
        // --single-threaded and --assert-types turn off concurrent compilation. V8
        // also resets flags with a warning when concurrent inlining is on.
        if !single_threaded && !assert_types {
            RandomD8Flags_Lambda_619::call(
                &raw const maybe,
                kFlagsStressConcurrentInlining.p(),
                c"--stress-concurrent-inlining".as_ptr(),
            );
            RandomD8Flags_Lambda_619::call(
                &raw const maybe,
                kFlagsStressConcurrentInliningAttachCode.p(),
                c"--stress-concurrent-inlining-attach-code".as_ptr(),
            );
        }
        RandomD8Flags_Lambda_631::call(
            &raw const maybe_value,
            kFlagsRecompilationQueueLength.p(),
            c"--concurrent-recompilation-queue-length".as_ptr(),
            kFlagsRecompilationQueueLengthMin.p(),
            kFlagsRecompilationQueueLengthMax.p(),
        );
        RandomD8Flags_Lambda_631::call(
            &raw const maybe_value,
            kFlagsRecompilationDelay.p(),
            c"--concurrent-recompilation-delay".as_ptr(),
            kFlagsRecompilationDelayMin.p(),
            kFlagsRecompilationDelayMax.p(),
        );
        // The inlining limits of the bytecode budget fuzzer of V8. The cumulative
        // limit is N+M, where N is the limit for one function.
        if Random::Chance(rng, Tunable::call(kFlagsTurbolevInlinedSize.p())) {
            let size = Random::Range(
                rng,
                Tunable::AsInt(kFlagsTurbolevInlinedSizeMin.p()) as isize,
                Tunable::AsInt(kFlagsTurbolevInlinedSizeMax.p()) as isize,
            );
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"--max-inlined-bytecode-size=".as_ptr(), {
                    to_string_isize(t_2.p(), size);
                    t_2.live()
                });
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
            if Random::Chance(rng, Tunable::call(kFlagsTurbolevInlinedSizeCumulative.p())) {
                RandomD8Flags_Lambda_627::call(
                    &raw const add_value,
                    c"--max-inlined-bytecode-size-cumulative".as_ptr(),
                    size,
                    size.wrapping_add(Tunable::AsInt(kFlagsTurbolevInlinedSizeCumulativeMax.p()) as isize),
                );
            }
        }
        if !small_size_zero {
            RandomD8Flags_Lambda_631::call(
                &raw const maybe_value,
                kFlagsTurbolevSmallInlinedSize.p(),
                c"--max-inlined-bytecode-size-small".as_ptr(),
                kFlagsTurbolevSmallInlinedSizeMin.p(),
                kFlagsTurbolevSmallInlinedSizeMax.p(),
            );
        }
        RandomD8Flags_Lambda_631::call(
            &raw const maybe_value,
            kFlagsTurbolevHeapNumInlinedSize.p(),
            c"--max-inlined-bytecode-size-small-with-heapnum-in-out".as_ptr(),
            kFlagsTurbolevHeapNumInlinedSizeMin.p(),
            kFlagsTurbolevHeapNumInlinedSizeMax.p(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoMaglevRangeAnalysis.p(),
            c"--no-maglev-range-analysis".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoStringConcatEscapeAnalysis.p(),
            c"--no-turboshaft-string-concat-escape-analysis".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsInstructionScheduling.p(),
            c"--turbo-instruction-scheduling".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsStressInstructionScheduling.p(),
            c"--turbo-stress-instruction-scheduling".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboMoveOptimization.p(),
            c"--no-turbo-move-optimization".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoTurboJt.p(), c"--no-turbo-jt".as_ptr());
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboStoreElimination.p(),
            c"--no-turbo-store-elimination".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboLoopRotation.p(),
            c"--no-turbo-loop-rotation".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoTurboAllocationFolding.p(),
            c"--no-turbo-allocation-folding".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsTurboshaftVerifyLoadElimination.p(),
            c"--turboshaft-verify-load-elimination".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsTurboshaftVerifyTaggedness.p(),
            c"--turboshaft-verify-load-store-taggedness".as_ptr(),
        );
    } else {
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsMaglevFuture.p(), c"--maglev-future".as_ptr());
        if RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsMaglevNonEagerInlining.p(),
            c"--maglev-non-eager-inlining".as_ptr(),
        ) {
            // Without eager inlining, the calls stay for the later inliner.
            RandomD8Flags_Lambda_619::call(
                &raw const maybe,
                kFlagsMaglevEagerInlinedSizeZero.p(),
                c"--max-maglev-eager-inlined-bytecode-size=0".as_ptr(),
            );
            RandomD8Flags_Lambda_619::call(
                &raw const maybe,
                kFlagsMaglevSmallInlinedSizeZero.p(),
                c"--max-maglev-inlined-bytecode-size-small=0".as_ptr(),
            );
        }
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsMaglevDisableBuiltinReducers.p(),
            c"--maglev-disable-builtin-reducers".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoMaglevUntaggedPhis.p(),
            c"--no-maglev-untagged-phis".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsNoMaglevLoopPeeling.p(),
            c"--no-maglev-loop-peeling".as_ptr(),
        );
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsOptimizeToMaglev.p(),
            c"--optimize-on-next-call-optimizes-to-maglev".as_ptr(),
        );
        // Like Fuzzilli, draw --maglev-as-top-tier only after --no-turbofan.
        if ContainsFlag(fixed_args, string_view { __data_: c"--no-turbofan".as_ptr(), __size_: 13 }) {
            RandomD8Flags_Lambda_619::call(
                &raw const maybe,
                kFlagsMaglevAsTopTier.p(),
                c"--maglev-as-top-tier".as_ptr(),
            );
        }
        RandomD8Flags_Lambda_619::call(
            &raw const maybe,
            kFlagsMaglevInlineApiCalls.p(),
            c"--maglev-inline-api-calls".as_ptr(),
        );
    }
    // The flags of both profiles. Turbolev also reads the Maglev assertions in
    // its graph builder and in Turboshaft.
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsMaglevAssert.p(), c"--maglev-assert".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsMaglevAssertTypes.p(), c"--maglev-assert-types".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsStressIc.p(), c"--stress-ic".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsVerifyHeap.p(), c"--verify-heap".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsFuture.p(), c"--future".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsJitFuzzing.p(), c"--jit-fuzzing".as_ptr());
    let no_sparkplug: bool =
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoSparkplug.p(), c"--no-sparkplug".as_ptr())
            || ContainsFlag(fixed_args, string_view { __data_: c"--no-sparkplug".as_ptr(), __size_: 14 });
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsSharedStrings.p(), c"--shared-strings".as_ptr());
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsProtoAssignSeqOptCountOne.p(),
        c"--proto-assign-seq-opt-count=1".as_ptr(),
    );
    let verify_roll = Random::Double(rng);
    if verify_roll < Tunable::call(kFlagsVerifyBytecodeFull.p()) {
        vector_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_49507(
            ret,
            c"--verify-bytecode-full".as_ptr() as *const [i8; 23],
        );
    } else if verify_roll < Tunable::call(kFlagsVerifyBytecodeFull.p()) + Tunable::call(kFlagsVerifyBytecodeLight.p()) {
        vector_string::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_40393(
            ret,
            c"--verify-bytecode-light".as_ptr() as *const [i8; 24],
        );
    }
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsStressLazySourcePositions.p(),
        c"--stress-lazy-source-positions".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsStressLazy.p(), c"--stress-lazy".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoLazy.p(), c"--no-lazy".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoLazyEval.p(), c"--no-lazy-eval".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsAlwaysOsr.p(), c"--always-osr".as_ptr());
    if !no_sparkplug {
        RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsAlwaysSparkplug.p(), c"--always-sparkplug".as_ptr());
    }
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsForceSlowPath.p(), c"--force-slow-path".as_ptr());
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsStressGcDuringCompilation.p(),
        c"--stress-gc-during-compilation".as_ptr(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsFeedbackAllocationCount.p(),
        c"--invocation-count-for-feedback-allocation".as_ptr(),
        kFlagsFeedbackAllocationCountMin.p(),
        kFlagsFeedbackAllocationCountMax.p(),
    );
    if Random::Chance(rng, Tunable::call(kFlagsDeoptEveryNTimes.p())) {
        let n = *(kDeoptEveryNTimesValues.p() as *const i32)
            .add(Random::Index(rng, size_i32_7(kDeoptEveryNTimesValues.p())));
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"--deopt-every-n-times=".as_ptr(), {
                to_string_i32(t_4.p(), n);
                t_4.live()
            });
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_3.live());
        }
    }
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoUseIc.p(), c"--no-use-ic".as_ptr());
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsDisableLoopStackChecks.p(),
        c"--disable-loop-stack-checks".as_ptr(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsStackSize.p(),
        c"--stack-size".as_ptr(),
        kFlagsStackSizeMin.p(),
        kFlagsStackSizeMax.p(),
    );
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableSse3.p(), c"--no-enable-sse3".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableSsse3.p(), c"--no-enable-ssse3".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableSse41.p(), c"--no-enable-sse4-1".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableSse42.p(), c"--no-enable-sse4-2".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableAvx.p(), c"--no-enable-avx".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableAvx2.p(), c"--no-enable-avx2".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableSahf.p(), c"--no-enable-sahf".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableFma3.p(), c"--no-enable-fma3".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableBmi1.p(), c"--no-enable-bmi1".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableBmi2.p(), c"--no-enable-bmi2".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnableLzcnt.p(), c"--no-enable-lzcnt".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoEnablePopcnt.p(), c"--no-enable-popcnt".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoMaglevInlining.p(), c"--no-maglev-inlining".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoMaglevPolyCalls.p(), c"--no-maglev-poly-calls".as_ptr());
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsNoMaglevEscapeAnalysis.p(),
        c"--no-maglev-escape-analysis".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsNoMaglevOptimisticPeeledLoops.p(),
        c"--no-maglev-optimistic-peeled-loops".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoMaglevTruncation.p(), c"--no-maglev-truncation".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoMaglevCse.p(), c"--no-maglev-cse".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsStressCompaction.p(), c"--stress-compaction".as_ptr());
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsStressCompactionRandom.p(),
        c"--stress-compaction-random".as_ptr(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsStressMarking.p(),
        c"--stress-marking".as_ptr(),
        kFlagsStressMarkingMin.p(),
        kFlagsStressMarkingMax.p(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsStressScavenge.p(),
        c"--stress-scavenge".as_ptr(),
        kFlagsStressScavengeMin.p(),
        kFlagsStressScavengeMax.p(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsGcInterval.p(),
        c"--gc-interval".as_ptr(),
        kFlagsGcIntervalMin.p(),
        kFlagsGcIntervalMax.p(),
    );
    RandomD8Flags_Lambda_631::call(
        &raw const maybe_value,
        kFlagsRandomGcInterval.p(),
        c"--random-gc-interval".as_ptr(),
        kFlagsRandomGcIntervalMin.p(),
        kFlagsRandomGcIntervalMax.p(),
    );
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsStressFlushCode.p(), c"--stress-flush-code".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsNoFlushBytecode.p(), c"--no-flush-bytecode".as_ptr());
    RandomD8Flags_Lambda_619::call(&raw const maybe, kFlagsMinorMs.p(), c"--minor-ms".as_ptr());
    if RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsScavengerChaosMode.p(),
        c"--scavenger-chaos-mode".as_ptr(),
    ) {
        RandomD8Flags_Lambda_627::call(
            &raw const add_value,
            c"--scavenger-chaos-mode-threshold".as_ptr(),
            Tunable::AsInt(kFlagsScavengerChaosThresholdMin.p()) as isize,
            Tunable::AsInt(kFlagsScavengerChaosThresholdMax.p()) as isize,
        );
    }
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsStressDescriptorArrayTrimming.p(),
        c"--stress-descriptor-array-trimming".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsStressObjectPinning.p(),
        c"--stress-scavenger-conservative-object-pinning-random".as_ptr(),
    );
    RandomD8Flags_Lambda_619::call(
        &raw const maybe,
        kFlagsPreciseObjectPinning.p(),
        c"--precise-object-pinning".as_ptr(),
    );
    SanitizeD8Flags(ret, fixed_args);
    _flags.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8Flags_Lambda_619 {
    pub rng: *mut Random,
    pub flags: *mut vector_string,
}

impl RandomD8Flags_Lambda_619 {
    #[inline]
    pub unsafe fn call(this: *const Self, probability: *const Tunable, mut flag: *const i8) -> bool {
        if Random::Chance((*this).rng, Tunable::call(probability)) {
            vector_string::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1084_5fba9((*this).flags, &raw mut flag);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8Flags_Lambda_627 {
    pub flags: *mut vector_string,
    pub rng: *mut Random,
}

impl RandomD8Flags_Lambda_627 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *const i8, min: isize, max: isize) {
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1((*this).flags, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                string::ctor_0(t_3.p(), flag, rt::zeroed!(allocator_i8));
                                t_3.live()
                            },
                            c"=".as_ptr(),
                        );
                        t_2.live()
                    },
                    {
                        to_string_isize(t_4.p(), Random::Range((*this).rng, min, max));
                        t_4.live()
                    },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomD8Flags_Lambda_631 {
    pub rng: *mut Random,
    pub add_value: *mut RandomD8Flags_Lambda_627,
}

impl RandomD8Flags_Lambda_631 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        probability: *const Tunable,
        flag: *const i8,
        min: *const Tunable,
        max: *const Tunable,
    ) -> bool {
        if !Random::Chance((*this).rng, Tunable::call(probability)) {
            return false;
        }
        RandomD8Flags_Lambda_627::call(
            (*this).add_value,
            flag,
            Tunable::AsInt(min) as isize,
            Tunable::AsInt(max) as isize,
        );
        true
    }
}

pub unsafe fn CombineD8Flags(
    ret: *mut vector_string,
    base: *const vector_string,
    extra: *const vector_string,
    rng: *mut Random,
    fixed_args: *const vector_string,
) {
    *ret = vector_string::__Cr_new_5aa64();
    let _combined = rt::guard(ret);
    for flag in
        rt::each(vector_string::__Cr_begin_const_912fb(base).__i_, vector_string::__Cr_end_const_a4519(base).__i_)
    {
        if Random::Chance(rng, Tunable::call(kFlagsTargetKeepChance.p())) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, flag);
        }
    }
    for flag in
        rt::each(vector_string::__Cr_begin_const_912fb(extra).__i_, vector_string::__Cr_end_const_a4519(extra).__i_)
    {
        vector_string::__Cr_push_back_string_ref_ccded(ret, flag);
    }
    SanitizeD8Flags(ret, fixed_args);
    _combined.forget();
}

pub unsafe fn TargetGuidedChance() -> f64 { Tunable::call(kFlagsTargetGuidedChance.p()) }

pub unsafe fn TargetGuidedWarmup() -> i32 { Tunable::AsInt(kFlagsTargetGuidedWarmup.p()) }

pub unsafe fn EffectiveTargetGuidedChance(completed_children: usize, hit_children: usize) -> f64 {
    let base = Tunable::call(kFlagsTargetGuidedChance.p());
    let warmup = (Tunable::AsInt(kFlagsTargetGuidedWarmup.p()) as isize).max(0) as usize;
    if completed_children == 0 || completed_children < warmup {
        return base;
    }
    let hit_rate: f64 = rt::clamp(hit_children as f64 / completed_children as f64, 0.0f64, 1.0f64);
    base * (1.0 - hit_rate)
}

pub unsafe fn TargetMutateChance() -> f64 { Tunable::call(kFlagsTargetMutateChance.p()) }

pub unsafe fn TargetTournament() -> i32 { Tunable::AsInt(kFlagsTargetTournament.p()) }

pub unsafe fn TargetProbeExecs() -> i32 { Tunable::AsInt(kFlagsTargetProbeExecs.p()) }

// The flag profiles of RandomD8Flags. Both profiles draw the common tier-up,
// checking and bytecode flags, the flags of the Maglev graph builder, the CPU
// feature flags and the garbage collection stress flags. kMaglev adds Maglev
// features and inlining limits.
// kTurbolev adds the Turbolev, Turboshaft and backend features, the inlining
// limits of Turbolev, the concurrent recompilation flags and the
// --stress-concurrent-inlining flags.
pub type D8FlagProfile = i32;
pub mod d8_flag_profile {
    pub const kMaglev: i32 = 0;
    pub const kTurbolev: i32 = 1;
}
