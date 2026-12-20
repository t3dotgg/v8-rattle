// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags.cc, src/flags/flags.h
// What libv8.so has in another form than src/flags/flags.rs, or alone.

use super::*;
use crate::lib::tuple::TupleFlagPtr;

impl FlagList {
    /// Reset some contradictory flags provided on the command line during
    /// fuzzing.
    pub unsafe fn resolve_contradictions_when_fuzzing() {
        if !V8_FLAGS.fuzzing.to_value() {
            return;
        }
        rt::scoped!(vector<TupleFlagPtr, allocator<TupleFlagPtr>>, contradictions = vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::new());
        // List of flags that lead to known contradictory cycles when both
        // deviate from their defaults. One of them will be reset with precedence
        // left to right.
        if V8_FLAGS.always_osr_from_maglev.to_value() || V8_FLAGS.disable_optimizing_compilers.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[180], &raw mut (*FLAGS.p())[148]);
        }
        if V8_FLAGS.always_osr_from_maglev.to_value() || V8_FLAGS.jitless.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[180], &raw mut (*FLAGS.p())[147]);
        }
        if V8_FLAGS.always_osr_from_maglev.to_value() || V8_FLAGS.lite_mode.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[180], &raw mut (*FLAGS.p())[21]);
        }
        if V8_FLAGS.always_osr_from_maglev.to_value() || V8_FLAGS.turbofan.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[180], &raw mut (*FLAGS.p())[241]);
        }
        if V8_FLAGS.always_osr_from_maglev.to_value() || V8_FLAGS.turboshaft.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[180], &raw mut (*FLAGS.p())[339]);
        }
        if V8_FLAGS.osr_from_maglev.to_value() != 0 || V8_FLAGS.disable_optimizing_compilers.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[178], &raw mut (*FLAGS.p())[148]);
        }
        if V8_FLAGS.osr_from_maglev.to_value() != 0 || V8_FLAGS.jitless.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[178], &raw mut (*FLAGS.p())[147]);
        }
        if V8_FLAGS.osr_from_maglev.to_value() != 0 || V8_FLAGS.lite_mode.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[178], &raw mut (*FLAGS.p())[21]);
        }
        if V8_FLAGS.osr_from_maglev.to_value() != 0 || V8_FLAGS.turbofan.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[178], &raw mut (*FLAGS.p())[241]);
        }
        if V8_FLAGS.osr_from_maglev.to_value() != 0 || V8_FLAGS.turboshaft.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[178], &raw mut (*FLAGS.p())[339]);
        }
        if V8_FLAGS.assert_types.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[151], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.assert_types.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[151], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.maglev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[43]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value()
            || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.stress_maglev.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[45]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.wasm_in_js_inlining_body.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[342]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.turbolev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[360]);
        }
        if V8_FLAGS.disable_optimizing_compilers.to_value() || V8_FLAGS.wasm_in_js_inlining_wrapper.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[148], &raw mut (*FLAGS.p())[343]);
        }
        if V8_FLAGS.empty_shared_heap.to_value() || V8_FLAGS.shared_strings.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[986], &raw mut (*FLAGS.p())[218]);
        }
        if V8_FLAGS.empty_shared_heap.to_value() || FlagValues::SHARED_STRING_TABLE.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[986], &raw mut (*FLAGS.p())[219]);
        }
        if V8_FLAGS.empty_shared_heap.to_value() || V8_FLAGS.wasm_shared.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[986], &raw mut (*FLAGS.p())[392]);
        }
        if V8_FLAGS.jit_fuzzing.to_value() || V8_FLAGS.max_lazy.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[187], &raw mut (*FLAGS.p())[742]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.maglev_as_top_tier.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[47]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.maglev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[43]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.stress_maglev.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[45]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.turbolev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[360]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.wasm_in_js_inlining_wrapper.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[343]);
        }
        if V8_FLAGS.jitless.to_value() || V8_FLAGS.wasm_in_js_inlining_body.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[342]);
        }
        if V8_FLAGS.jitless.to_value() || FlagValues::VERIFY_TURBOSHAFT.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[147], &raw mut (*FLAGS.p())[371]);
        }
        if V8_FLAGS.wasm_jitless_if_available_for_testing.to_value() || V8_FLAGS.turbolev.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[521], &raw mut (*FLAGS.p())[356]);
        }
        if V8_FLAGS.wasm_jitless_if_available_for_testing.to_value() || V8_FLAGS.turbolev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[521], &raw mut (*FLAGS.p())[360]);
        }
        if V8_FLAGS.wasm_jitless_if_available_for_testing.to_value() || V8_FLAGS.wasm_in_js_inlining_wrapper.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[521], &raw mut (*FLAGS.p())[343]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.maglev_as_top_tier.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[47]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.maglev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[43]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.predictable_gc_schedule.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[979]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.stress_maglev.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[45]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.turbolev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[360]);
        }
        if V8_FLAGS.lite_mode.to_value() || V8_FLAGS.wasm_in_js_inlining_body.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[342]);
        }
        if V8_FLAGS.lite_mode.to_value() || FlagValues::VERIFY_TURBOSHAFT.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[21], &raw mut (*FLAGS.p())[371]);
        }
        if V8_FLAGS.maglev_as_top_tier.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[47], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.maglev_as_top_tier.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[47], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.maglev_as_top_tier.to_value() || V8_FLAGS.turbolev_future.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[47], &raw mut (*FLAGS.p())[360]);
        }
        if V8_FLAGS.optimize_for_size.to_value() || V8_FLAGS.predictable_gc_schedule.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[376], &raw mut (*FLAGS.p())[979]);
        }
        if V8_FLAGS.predictable.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[978], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.predictable_gc_schedule.to_value() || V8_FLAGS.stress_compaction.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[979], &raw mut (*FLAGS.p())[639]);
        }
        if V8_FLAGS.stress_scavenger_conservative_object_pinning.to_value()
            || V8_FLAGS.predictable_gc_schedule.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[29], &raw mut (*FLAGS.p())[979]);
        }
        if V8_FLAGS.stress_scavenger_conservative_object_pinning_random.to_value()
            || V8_FLAGS.predictable_gc_schedule.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[30], &raw mut (*FLAGS.p())[979]);
        }
        if V8_FLAGS.single_threaded.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[980], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.wasm_test_streaming.to_value() || V8_FLAGS.predictable.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[430], &raw mut (*FLAGS.p())[978]);
        }
        if V8_FLAGS.stress_concurrent_inlining.to_value() || V8_FLAGS.turboshaft_assert_types.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[230], &raw mut (*FLAGS.p())[152]);
        }
        if V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() || V8_FLAGS.turboshaft_assert_types.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[233], &raw mut (*FLAGS.p())[152]);
        }
        if V8_FLAGS.turboshaft.to_value() || V8_FLAGS.stress_concurrent_inlining.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[339], &raw mut (*FLAGS.p())[230]);
        }
        if V8_FLAGS.turboshaft.to_value() || V8_FLAGS.stress_concurrent_inlining_attach_code.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[339], &raw mut (*FLAGS.p())[233]);
        }
        if V8_FLAGS.minor_ms.to_value() || V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[892], &raw mut (*FLAGS.p())[899]);
        }
        // These stresses enable additional CHECKs that are classified as
        // non-issues by the sandbox fuzzer crash filters, and hence may result in
        // masking real issues from the fuzzer.
        if V8_FLAGS.stress_lazy_source_positions.to_value() || FlagValues::SANDBOX_FUZZING.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[199], &raw mut (*FLAGS.p())[872]);
        }
        if V8_FLAGS.stress_lazy_source_positions.to_value() || V8_FLAGS.sandbox_testing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[199], &raw mut (*FLAGS.p())[868]);
        }
        if V8_FLAGS.stress_lazy.to_value() || FlagValues::SANDBOX_FUZZING.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[200], &raw mut (*FLAGS.p())[872]);
        }
        if V8_FLAGS.stress_lazy.to_value() || V8_FLAGS.sandbox_testing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[200], &raw mut (*FLAGS.p())[868]);
        }
        // List of flags that shouldn't be used when --fuzzing or
        // --correctness-fuzzer-suppressions is passed. These flags will be reset
        // to their defaults.

        // https://crbug.com/419424082
        if V8_FLAGS.default_to_experimental_regexp_engine.to_value()
            || V8_FLAGS.correctness_fuzzer_suppressions.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[847], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.enable_experimental_regexp_engine.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[846], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value()
            || V8_FLAGS.correctness_fuzzer_suppressions.to_value()
        {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[848], &raw mut (*FLAGS.p())[800]);
        }
        // https://crbug.com/369652671
        if V8_FLAGS.stress_lazy_compilation.to_value() != 0 || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[737], &raw mut (*FLAGS.p())[800]);
        }
        // https://crbug.com/380327159
        if V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[273], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.turbo_stats_nvp.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[274], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.turbo_stats_wasm.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[275], &raw mut (*FLAGS.p())[800]);
        }
        // Don't use any asserting modes with differential fuzzing as it ignores
        // crashes anyways and sometimes can't digest the output from these
        // flags.
        if V8_FLAGS.assert_types.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[151], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.maglev_assert_types.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[96], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.turboshaft_assert_types.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[152], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.verify_bytecode_full.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[876], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.verify_bytecode_light.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[875], &raw mut (*FLAGS.p())[800]);
        }
        if V8_FLAGS.wasm_assert_types.to_value() || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[468], &raw mut (*FLAGS.p())[800]);
        }
        // Not useful for differential fuzzing: https://crbug.com/496356383
        if V8_FLAGS.heap_snapshot_on_gc.to_value() != 0 || V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[777], &raw mut (*FLAGS.p())[800]);
        }
        // https://crbug.com/369974230
        if V8_FLAGS.expose_async_hooks.to_value() || V8_FLAGS.fuzzing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[726], &raw mut (*FLAGS.p())[866]);
        }
        // https://crbug.com/371061101
        if V8_FLAGS.parallel_compile_tasks_for_lazy.to_value() || V8_FLAGS.fuzzing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[760], &raw mut (*FLAGS.p())[866]);
        }
        // https://crbug.com/366671002
        if V8_FLAGS.stress_snapshot.to_value() || V8_FLAGS.fuzzing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[20], &raw mut (*FLAGS.p())[866]);
        }
        // https://crbug.com/393401455
        if V8_FLAGS.turboshaft.to_value() || V8_FLAGS.fuzzing.to_value() {
            vector::<TupleFlagPtr, allocator<TupleFlagPtr>>::emplace_back_with_2_args::<
                *mut Flag,
                *mut Flag,
                *mut Flag,
                *mut Flag,
            >(&raw mut contradictions, &raw mut (*FLAGS.p())[339], &raw mut (*FLAGS.p())[866]);
        }
        let mut begin = vector::begin_mut(&raw mut contradictions);
        let end = vector::end_mut(&raw mut contradictions);
        while !eq_wrap_iter(begin, end) {
            'next: {
                let (flag1, flag2) = (*begin.deref()).parts();
                if flag1.is_null() || flag2.is_null() {
                    break 'next;
                }
                if Flag::is_default(flag1) || Flag::is_default(flag2) {
                    break 'next;
                }
                // Ensure we never reset the fuzzing or POC verification flags.
                check!(
                    !Flag::points_to(flag1, &raw mut (*V8_FLAGS.p()).fuzzing as *const rt::c_void),
                    c"!flag1->PointsTo(&v8_flags.fuzzing)"
                );
                check!(
                    !Flag::points_to(
                        flag1,
                        &raw mut (*V8_FLAGS.p()).correctness_fuzzer_suppressions as *const rt::c_void
                    ),
                    c"!flag1->PointsTo(&v8_flags.correctness_fuzzer_suppressions)"
                );
                check!(
                    !Flag::points_to(
                        flag1,
                        &raw mut (*V8_FLAGS.p()).correctness_fuzzer_cross_arch_suppressions as *const rt::c_void
                    ),
                    c"!flag1->PointsTo(&v8_flags.correctness_fuzzer_cross_arch_suppressions)"
                );
                check!(
                    !Flag::points_to(flag1, SANDBOX_FUZZING_STATIC.p() as *const rt::c_void),
                    c"!flag1->PointsTo(&v8_flags.sandbox_fuzzing)"
                );
                check!(
                    !Flag::points_to(flag1, &raw mut (*V8_FLAGS.p()).sandbox_testing as *const rt::c_void),
                    c"!flag1->PointsTo(&v8_flags.sandbox_testing)"
                );
                check!(
                    !Flag::points_to(flag1, &raw mut (*V8_FLAGS.p()).run_as_security_poc as *const rt::c_void),
                    c"!flag1->PointsTo(&v8_flags.run_as_security_poc)"
                );
                check!(
                    !Flag::points_to(flag1, &raw mut (*V8_FLAGS.p()).run_as_sandbox_security_poc as *const rt::c_void),
                    c"!flag1->PointsTo(&v8_flags.run_as_sandbox_security_poc)"
                );
                ostream::shl(
                    print_str(
                        print_str(print_str(cerr.p(), c"Warning: resetting flag --".as_ptr()), Flag::name(flag1)),
                        c" due to conflicting flags".as_ptr(),
                    ),
                    Some(endl),
                );
                Flag::reset(flag1);
            }
            __wrap_iter::<*mut TupleFlagPtr>::inc(&raw mut begin);
        }
        if !is_power_of_two_u32(V8_FLAGS.homomorphic_ic_count.value()) {
            print_str(cerr.p(), c"Warning: resetting flag --homomorphic-ic-count due to invalid value\n".as_ptr());
            Flag::reset(&raw mut (*FLAGS.p())[789]);
        }
        if (V8_FLAGS.trace_turbo.to_value() || V8_FLAGS.trace_turbo_graph.to_value())
            && V8_FLAGS.fuzzing_and_concurrent_recompilation.to_value()
        {
            print_str(cerr.p(), c"Use --nofuzzing-and-concurrent-recompilation to force enable --trace-turbo, and friends. This is not thread-safe.\n".as_ptr());
        }
    }
}
