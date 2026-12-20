// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flag-definitions.h

use crate::include::v8_internal::{KB, MB};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::common::globals::{kDefaultMaxWasmCodeSpaceSizeMb, kMaxCommittedWasmCodeMB, kMaxUInt32};
use crate::src::flags::flags::{FlagValue, FlagValues};
use crate::src::wasm::wasm_constants::kGenericWrapperBudget;
use crate::src::wasm::wasm_limits::{kV8MaxWasmDefinedFunctions, kV8MaxWasmModuleSize, kV8MaxWasmTableSize};

//
// Flags in all modes.
//

/// Experimental features: Features that are still considered experimental and
/// which are not ready for fuzz testing should be defined using this macro. The
/// feature will then imply --experimental, which will indicate to the user that
/// they are running an experimental configuration of V8. Experimental features
/// are always disabled by default. When these features mature, the flag should
/// first turn into a regular feature flag (still disabled by default) and then
/// ideally be staged behind (for example) --future before being enabled by
/// default.
pub const FLAGDEFAULT_experimental: bool = false;

pub static FLAGDEFAULT_experimental_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_experimental);

pub const FLAGDEFAULT_array_destructure_bytecode: bool = false;

pub static FLAGDEFAULT_array_destructure_bytecode_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_array_destructure_bytecode);

/// Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
/// configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
/// existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
/// 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
///    causes d8 to print a warning).
/// 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
pub const FLAGDEFAULT_test_only_unsafe: bool = false;

pub static FLAGDEFAULT_test_only_unsafe_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_test_only_unsafe);

pub const FLAGDEFAULT_disallow_unsafe_flags: bool = false;

pub static FLAGDEFAULT_disallow_unsafe_flags_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_disallow_unsafe_flags);

/// Developer features: These flags expose features that are only meant to be
/// used by developers for diagnosing purposes. These features should be robust
/// but crashes will not be considered security problems as they do not affect
/// users in production.
pub const FLAGDEFAULT_developer_only_features: bool = false;

pub static FLAGDEFAULT_developer_only_features_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_developer_only_features);

pub const FLAGDEFAULT_disallow_developer_only_features: bool = false;

pub static FLAGDEFAULT_disallow_developer_only_features_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_disallow_developer_only_features);

pub static FLAGDEFAULT_flag_processing_mode: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

/// Flags for language modes and experimental language features.
pub const FLAGDEFAULT_use_strict: bool = false;

pub static FLAGDEFAULT_use_strict_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_strict);

pub const FLAGDEFAULT_trace_temporal: bool = false;

pub static FLAGDEFAULT_trace_temporal_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_temporal);

pub const FLAGDEFAULT_js_postmessage_share_immutable_arraybuffer: bool = true;

pub static FLAGDEFAULT_js_postmessage_share_immutable_arraybuffer_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_js_postmessage_share_immutable_arraybuffer);

pub const FLAGDEFAULT_builtin_subclassing: bool = true;

pub static FLAGDEFAULT_builtin_subclassing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_builtin_subclassing);

/// If the following flag is set to `true`, the SharedArrayBuffer constructor is
/// enabled per context depending on the callback set via
/// `SetSharedArrayBufferConstructorEnabledCallback`. If no callback is set, the
/// SharedArrayBuffer constructor is disabled.
pub const FLAGDEFAULT_enable_sharedarraybuffer_per_context: bool = false;

pub static FLAGDEFAULT_enable_sharedarraybuffer_per_context_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_sharedarraybuffer_per_context);

pub const FLAGDEFAULT_js_nonextensible_applies_to_private: bool = false;

pub static FLAGDEFAULT_js_nonextensible_applies_to_private_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_js_nonextensible_applies_to_private);

pub const FLAGDEFAULT_for_of_optimization: bool = false;

pub static FLAGDEFAULT_for_of_optimization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_for_of_optimization);

pub const FLAGDEFAULT_enable_queue_microtask: bool = false;

pub static FLAGDEFAULT_enable_queue_microtask_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_queue_microtask);

pub const FLAGDEFAULT_icu_timezone_data: bool = true;

pub static FLAGDEFAULT_icu_timezone_data_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_icu_timezone_data);

pub static FLAGDEFAULT_icu_datetime_compat_lang: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_intl_date_time_pattern_generator_cache_eviction: bool = false;

pub static FLAGDEFAULT_intl_date_time_pattern_generator_cache_eviction_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_intl_date_time_pattern_generator_cache_eviction);

pub const FLAGDEFAULT_use_icu4x_normalizer: bool = false;

pub static FLAGDEFAULT_use_icu4x_normalizer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_icu4x_normalizer);

pub const FLAGDEFAULT_ecma402_icu4x_plural_rules: bool = false;

pub static FLAGDEFAULT_ecma402_icu4x_plural_rules_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_ecma402_icu4x_plural_rules);

pub const FLAGDEFAULT_stress_snapshot: bool = false;

pub static FLAGDEFAULT_stress_snapshot_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_snapshot);

pub const FLAGDEFAULT_lite_mode: bool = false;

pub static FLAGDEFAULT_lite_mode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_lite_mode);

pub const FLAGDEFAULT_enable_allocation_folding: bool = true;

pub static FLAGDEFAULT_enable_allocation_folding_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_allocation_folding);

impl FlagValues {
    pub const enable_allocation_folding: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub static FlagValues_enable_allocation_folding_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::enable_allocation_folding);

pub const FLAGDEFAULT_disable_write_barriers: bool = false;

pub static FLAGDEFAULT_disable_write_barriers_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_disable_write_barriers);

impl FlagValues {
    pub const disable_write_barriers: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_disable_write_barriers_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::disable_write_barriers);

pub const FLAGDEFAULT_enable_unconditional_write_barriers: bool = false;

pub static FLAGDEFAULT_enable_unconditional_write_barriers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_unconditional_write_barriers);

impl FlagValues {
    pub const enable_unconditional_write_barriers: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_single_generation: bool = false;

pub static FLAGDEFAULT_single_generation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_single_generation);

impl FlagValues {
    pub const single_generation: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_conservative_stack_scanning: bool = false;

pub static FLAGDEFAULT_conservative_stack_scanning_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_conservative_stack_scanning);

pub const FLAGDEFAULT_direct_handle: bool = false;

pub static FLAGDEFAULT_direct_handle_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_direct_handle);

impl FlagValues {
    pub const direct_handle: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_direct_handle_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::direct_handle);

pub const FLAGDEFAULT_scavenger_conservative_object_pinning: bool = false;

pub static FLAGDEFAULT_scavenger_conservative_object_pinning_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_scavenger_conservative_object_pinning);

pub const FLAGDEFAULT_stress_scavenger_conservative_object_pinning: bool = false;

pub static FLAGDEFAULT_stress_scavenger_conservative_object_pinning_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_scavenger_conservative_object_pinning);

pub const FLAGDEFAULT_stress_scavenger_conservative_object_pinning_random: bool = false;

pub static FLAGDEFAULT_stress_scavenger_conservative_object_pinning_random_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_scavenger_conservative_object_pinning_random);

pub const FLAGDEFAULT_scavenger_precise_object_pinning: bool = false;

pub static FLAGDEFAULT_scavenger_precise_object_pinning_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_scavenger_precise_object_pinning);

pub const FLAGDEFAULT_scavenger_updates_allocation_limit: bool = true;

pub static FLAGDEFAULT_scavenger_updates_allocation_limit_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_scavenger_updates_allocation_limit);

pub const FLAGDEFAULT_precise_object_pinning: bool = false;

pub static FLAGDEFAULT_precise_object_pinning_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_precise_object_pinning);

pub const FLAGDEFAULT_scavenger_promote_quarantined_pages: bool = true;

pub static FLAGDEFAULT_scavenger_promote_quarantined_pages_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_scavenger_promote_quarantined_pages);

pub const FLAGDEFAULT_scavenger_chaos_mode: bool = false;

pub static FLAGDEFAULT_scavenger_chaos_mode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_scavenger_chaos_mode);

pub const FLAGDEFAULT_scavenger_chaos_mode_threshold: u32 = 50;

pub static FLAGDEFAULT_scavenger_chaos_mode_threshold_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_scavenger_chaos_mode_threshold);

pub const FLAGDEFAULT_scavenger_high_survival_threshold: u32 = 70;

pub static FLAGDEFAULT_scavenger_high_survival_threshold_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_scavenger_high_survival_threshold);

pub const FLAGDEFAULT_scavenger_high_survival_promotion: bool = true;

pub static FLAGDEFAULT_scavenger_high_survival_promotion_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_scavenger_high_survival_promotion);

pub const FLAGDEFAULT_scavenger_fast_growth: bool = false;

pub static FLAGDEFAULT_scavenger_fast_growth_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_scavenger_fast_growth);

pub const FLAGDEFAULT_local_off_stack_check: bool = false;

pub static FLAGDEFAULT_local_off_stack_check_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_local_off_stack_check);

pub const FLAGDEFAULT_force_emit_interrupt_budget_checks: bool = false;

pub static FLAGDEFAULT_force_emit_interrupt_budget_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_force_emit_interrupt_budget_checks);

pub const FLAGDEFAULT_maglev: bool = true;

pub static FLAGDEFAULT_maglev_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev);

pub const FLAGDEFAULT_maglev_future: bool = false;

pub static FLAGDEFAULT_maglev_future_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_future);

pub const FLAGDEFAULT_optimize_on_next_call_optimizes_to_maglev: bool = false;

pub static FLAGDEFAULT_optimize_on_next_call_optimizes_to_maglev_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_optimize_on_next_call_optimizes_to_maglev);

/// We stress maglev by setting a very low interrupt budget for maglev. This
/// way, we still gather *some* feedback before compiling optimized code.
pub const FLAGDEFAULT_stress_maglev: bool = false;

pub static FLAGDEFAULT_stress_maglev_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_maglev);

pub const FLAGDEFAULT_maglev_max_small_graph_size: i32 = 10;

pub static FLAGDEFAULT_maglev_max_small_graph_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maglev_max_small_graph_size);

pub const FLAGDEFAULT_maglev_as_top_tier: bool = false;

pub static FLAGDEFAULT_maglev_as_top_tier_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_as_top_tier);

pub const FLAGDEFAULT_maglev_inlining: bool = true;

pub static FLAGDEFAULT_maglev_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_inlining);

pub const FLAGDEFAULT_maglev_disable_builtin_reducers: bool = false;

pub static FLAGDEFAULT_maglev_disable_builtin_reducers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_disable_builtin_reducers);

pub const FLAGDEFAULT_maglev_loop_peeling: bool = true;

pub static FLAGDEFAULT_maglev_loop_peeling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_loop_peeling);

pub const FLAGDEFAULT_maglev_optimistic_peeled_loops: bool = true;

pub static FLAGDEFAULT_maglev_optimistic_peeled_loops_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_optimistic_peeled_loops);

pub const FLAGDEFAULT_maglev_loop_peeling_max_size: i32 = 400;

pub static FLAGDEFAULT_maglev_loop_peeling_max_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maglev_loop_peeling_max_size);

pub const FLAGDEFAULT_maglev_loop_peeling_max_size_cumulative: i32 = 900;

pub static FLAGDEFAULT_maglev_loop_peeling_max_size_cumulative_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maglev_loop_peeling_max_size_cumulative);

pub const FLAGDEFAULT_maglev_deopt_data_on_background: bool = true;

pub static FLAGDEFAULT_maglev_deopt_data_on_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_deopt_data_on_background);

pub const FLAGDEFAULT_maglev_build_code_on_background: bool = true;

pub static FLAGDEFAULT_maglev_build_code_on_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_build_code_on_background);

pub const FLAGDEFAULT_maglev_destroy_on_background: bool = true;

pub static FLAGDEFAULT_maglev_destroy_on_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_destroy_on_background);

pub const FLAGDEFAULT_maglev_inline_api_calls: bool = false;

pub static FLAGDEFAULT_maglev_inline_api_calls_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_inline_api_calls);

pub const FLAGDEFAULT_maglev_cons_string_elision: bool = true;

pub static FLAGDEFAULT_maglev_cons_string_elision_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_cons_string_elision);

pub const FLAGDEFAULT_maglev_poly_calls: bool = true;

pub static FLAGDEFAULT_maglev_poly_calls_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_poly_calls);

pub const FLAGDEFAULT_maglev_truncation: bool = true;

pub static FLAGDEFAULT_maglev_truncation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_truncation);

pub const FLAGDEFAULT_trace_maglev_truncation: bool = false;

pub static FLAGDEFAULT_trace_maglev_truncation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev_truncation);

pub const FLAGDEFAULT_turbolev_truncated_int32_phis: bool = true;

pub static FLAGDEFAULT_turbolev_truncated_int32_phis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_truncated_int32_phis);

/// TODO(victorgomes): Consider renaming this to turbolev range analysis, since
/// it doesn't not enable this pass in the maglev pipeline?
pub const FLAGDEFAULT_maglev_range_analysis: bool = true;

pub static FLAGDEFAULT_maglev_range_analysis_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_range_analysis);

pub const FLAGDEFAULT_trace_maglev_range_analysis: bool = false;

pub static FLAGDEFAULT_trace_maglev_range_analysis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_range_analysis);

pub const FLAGDEFAULT_trace_maglev_kna: bool = false;

pub static FLAGDEFAULT_trace_maglev_kna_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev_kna);

pub const FLAGDEFAULT_maglev_use_unreliable_maps: bool = true;

pub static FLAGDEFAULT_maglev_use_unreliable_maps_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_use_unreliable_maps);

pub const FLAGDEFAULT_maglev_range_verification: bool = false;

pub static FLAGDEFAULT_maglev_range_verification_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_range_verification);

pub const FLAGDEFAULT_maglev_verify_dominance: bool = false;

pub static FLAGDEFAULT_maglev_verify_dominance_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_verify_dominance);

pub const FLAGDEFAULT_concurrent_maglev_max_threads: u32 = 2;

pub static FLAGDEFAULT_concurrent_maglev_max_threads_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_concurrent_maglev_max_threads);

pub const FLAGDEFAULT_concurrent_maglev_high_priority_threads: bool = false;

pub static FLAGDEFAULT_concurrent_maglev_high_priority_threads_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_maglev_high_priority_threads);

pub const FLAGDEFAULT_max_maglev_inline_depth: i32 = 1;

pub static FLAGDEFAULT_max_maglev_inline_depth_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_max_maglev_inline_depth);

pub const FLAGDEFAULT_max_maglev_hard_inline_depth: i32 = 10;

pub static FLAGDEFAULT_max_maglev_hard_inline_depth_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_hard_inline_depth);

pub const FLAGDEFAULT_max_maglev_inlined_bytecode_size: i32 = 100;

pub static FLAGDEFAULT_max_maglev_inlined_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_inlined_bytecode_size);

pub const FLAGDEFAULT_max_maglev_inlined_bytecode_size_cumulative: i32 = 920;

pub static FLAGDEFAULT_max_maglev_inlined_bytecode_size_cumulative_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_inlined_bytecode_size_cumulative);

pub const FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_total: i32 = 3000;

pub static FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_total_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_total);

pub const FLAGDEFAULT_max_maglev_inlined_bytecode_size_small: i32 = 27;

pub static FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_inlined_bytecode_size_small);

pub const FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out: i32 = 75;

pub static FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out);

pub const FLAGDEFAULT_min_maglev_inlining_frequency: f64 = 0.95;

pub static FLAGDEFAULT_min_maglev_inlining_frequency_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_min_maglev_inlining_frequency);

/// This is just to avoid some corner cases, especially since we allow
/// recursive inlining.
pub const FLAGDEFAULT_max_turbolev_inline_depth: i32 = 50;

pub static FLAGDEFAULT_max_turbolev_inline_depth_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_turbolev_inline_depth);

pub const FLAGDEFAULT_maglev_reuse_stack_slots: bool = true;

pub static FLAGDEFAULT_maglev_reuse_stack_slots_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_reuse_stack_slots);

pub const FLAGDEFAULT_maglev_untagged_phis: bool = true;

pub static FLAGDEFAULT_maglev_untagged_phis_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_untagged_phis);

pub const FLAGDEFAULT_maglev_untagged_phis_bisect_limit: i32 = -1;

pub static FLAGDEFAULT_maglev_untagged_phis_bisect_limit_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maglev_untagged_phis_bisect_limit);

pub const FLAGDEFAULT_turbolev_untagged_phis: bool = true;

pub static FLAGDEFAULT_turbolev_untagged_phis_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbolev_untagged_phis);

pub const FLAGDEFAULT_maglev_hoist_osr_value_phi_untagging: bool = true;

pub static FLAGDEFAULT_maglev_hoist_osr_value_phi_untagging_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_hoist_osr_value_phi_untagging);

pub const FLAGDEFAULT_maglev_speculative_hoist_phi_untagging: bool = false;

pub static FLAGDEFAULT_maglev_speculative_hoist_phi_untagging_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_speculative_hoist_phi_untagging);

pub const FLAGDEFAULT_maglev_cse: bool = true;

pub static FLAGDEFAULT_maglev_cse_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_cse);

pub const FLAGDEFAULT_maglev_non_eager_inlining: bool = false;

pub static FLAGDEFAULT_maglev_non_eager_inlining_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_non_eager_inlining);

pub const FLAGDEFAULT_turbolev_non_eager_inlining: bool = true;

pub static FLAGDEFAULT_turbolev_non_eager_inlining_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_non_eager_inlining);

pub const FLAGDEFAULT_turbolev_non_eager_loop_peeling: bool = true;

pub static FLAGDEFAULT_turbolev_non_eager_loop_peeling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_non_eager_loop_peeling);

pub const FLAGDEFAULT_turbolev_eager_loop_peeling_osr: bool = true;

pub static FLAGDEFAULT_turbolev_eager_loop_peeling_osr_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_eager_loop_peeling_osr);

pub const FLAGDEFAULT_turbolev_trace_loop_peeling: bool = false;

pub static FLAGDEFAULT_turbolev_trace_loop_peeling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_trace_loop_peeling);

pub static FLAGDEFAULT_maglev_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub static FLAGDEFAULT_maglev_print_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_maglev_assert: bool = false;

pub static FLAGDEFAULT_maglev_assert_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_assert);

pub const FLAGDEFAULT_maglev_assert_stack_size: bool = true;

pub static FLAGDEFAULT_maglev_assert_stack_size_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_assert_stack_size);

impl FlagValues {
    pub const maglev_assert_stack_size: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_maglev_assert_types: bool = false;

pub static FLAGDEFAULT_maglev_assert_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_assert_types);

pub const FLAGDEFAULT_maglev_break_on_entry: bool = false;

pub static FLAGDEFAULT_maglev_break_on_entry_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_break_on_entry);

pub const FLAGDEFAULT_maglev_print_bytecode: bool = false;

pub static FLAGDEFAULT_maglev_print_bytecode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_print_bytecode);

pub const FLAGDEFAULT_maglev_print_feedback: bool = true;

pub static FLAGDEFAULT_maglev_print_feedback_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_print_feedback);

pub const FLAGDEFAULT_maglev_print_inlined: bool = true;

pub static FLAGDEFAULT_maglev_print_inlined_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_print_inlined);

pub const FLAGDEFAULT_maglev_print_provenance: bool = true;

pub static FLAGDEFAULT_maglev_print_provenance_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_print_provenance);

pub const FLAGDEFAULT_print_maglev_code: bool = false;

pub static FLAGDEFAULT_print_maglev_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_maglev_code);

pub const FLAGDEFAULT_trace_with_compilation_id: bool = true;

pub static FLAGDEFAULT_trace_with_compilation_id_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_with_compilation_id);

pub const FLAGDEFAULT_trace_maglev_graph_building: bool = false;

pub static FLAGDEFAULT_trace_maglev_graph_building_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_graph_building);

pub const FLAGDEFAULT_trace_maglev_graph_optimizer: bool = false;

pub static FLAGDEFAULT_trace_maglev_graph_optimizer_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_graph_optimizer);

pub const FLAGDEFAULT_trace_maglev_loop_speeling: bool = false;

pub static FLAGDEFAULT_trace_maglev_loop_speeling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_loop_speeling);

pub const FLAGDEFAULT_trace_maglev_inlining: bool = false;

pub static FLAGDEFAULT_trace_maglev_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev_inlining);

pub const FLAGDEFAULT_trace_maglev_kna_processor: bool = false;

pub static FLAGDEFAULT_trace_maglev_kna_processor_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_kna_processor);

pub const FLAGDEFAULT_trace_maglev_scope_info: bool = false;

pub static FLAGDEFAULT_trace_maglev_scope_info_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev_scope_info);

pub const FLAGDEFAULT_trace_maglev: bool = false;

pub static FLAGDEFAULT_trace_maglev_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev);

pub static FLAGDEFAULT_trace_maglev_file_prefix: rt::Const<*const i8> = rt::Const::new(c"maglev".as_ptr());

pub const FLAGDEFAULT_print_maglev_deopt_verbose: bool = false;

pub static FLAGDEFAULT_print_maglev_deopt_verbose_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_print_maglev_deopt_verbose);

pub const FLAGDEFAULT_print_maglev_graph: bool = false;

pub static FLAGDEFAULT_print_maglev_graph_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_maglev_graph);

pub const FLAGDEFAULT_print_maglev_graphs: bool = false;

pub static FLAGDEFAULT_print_maglev_graphs_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_maglev_graphs);

pub const FLAGDEFAULT_trace_maglev_phi_untagging: bool = false;

pub static FLAGDEFAULT_trace_maglev_phi_untagging_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_phi_untagging);

pub const FLAGDEFAULT_trace_maglev_regalloc: bool = false;

pub static FLAGDEFAULT_trace_maglev_regalloc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_maglev_regalloc);

pub const FLAGDEFAULT_maglev_stats: bool = false;

pub static FLAGDEFAULT_maglev_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_stats);

pub const FLAGDEFAULT_maglev_stats_nvp: bool = false;

pub static FLAGDEFAULT_maglev_stats_nvp_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_stats_nvp);

/// TODO(v8:7700): Remove once stable.
pub const FLAGDEFAULT_maglev_function_context_specialization: bool = true;

pub static FLAGDEFAULT_maglev_function_context_specialization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_function_context_specialization);

pub const FLAGDEFAULT_additive_safe_int_feedback: bool = true;

pub static FLAGDEFAULT_additive_safe_int_feedback_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_additive_safe_int_feedback);

pub const FLAGDEFAULT_turbolev_additive_safe_int_feedback: bool = true;

pub static FLAGDEFAULT_turbolev_additive_safe_int_feedback_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_additive_safe_int_feedback);

pub const FLAGDEFAULT_turbofan_additive_safe_int_feedback: bool = false;

pub static FLAGDEFAULT_turbofan_additive_safe_int_feedback_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbofan_additive_safe_int_feedback);

impl FlagValues {
    pub const turbofan_additive_safe_int_feedback: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_enable_enumerated_keyed_access_bytecode: bool = true;

pub static FLAGDEFAULT_enable_enumerated_keyed_access_bytecode_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_enumerated_keyed_access_bytecode);

pub const FLAGDEFAULT_dict_property_const_tracking: bool = false;

pub static FLAGDEFAULT_dict_property_const_tracking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_dict_property_const_tracking);

pub const FLAGDEFAULT_script_context_cells: bool = true;

pub static FLAGDEFAULT_script_context_cells_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_script_context_cells);

pub const FLAGDEFAULT_function_context_cells: bool = true;

pub static FLAGDEFAULT_function_context_cells_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_function_context_cells);

/// JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
/// regresses with size > 3. Be careful when changing this.
pub const FLAGDEFAULT_function_context_cells_max_size: i32 = 2;

pub static FLAGDEFAULT_function_context_cells_max_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_function_context_cells_max_size);

pub const FLAGDEFAULT_empty_context_extension_dep: bool = true;

pub static FLAGDEFAULT_empty_context_extension_dep_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_empty_context_extension_dep);

pub const FLAGDEFAULT_json_stringify_fast_path: bool = true;

pub static FLAGDEFAULT_json_stringify_fast_path_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_json_stringify_fast_path);

pub const FLAGDEFAULT_json_parse_max_heuristically_internalized_strings: u32 = 100_000;

pub static FLAGDEFAULT_json_parse_max_heuristically_internalized_strings_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_json_parse_max_heuristically_internalized_strings);

pub const FLAGDEFAULT_trace_json_parse_internalization: bool = false;

pub static FLAGDEFAULT_trace_json_parse_internalization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_json_parse_internalization);

/// TODO(jgruber): Remove this flag.
pub const FLAGDEFAULT_cache_property_key_string_adds: bool = true;

pub static FLAGDEFAULT_cache_property_key_string_adds_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_cache_property_key_string_adds);

pub const FLAGDEFAULT_smi_string_cache_size: u32 = 8192;

pub static FLAGDEFAULT_smi_string_cache_size_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_smi_string_cache_size);

pub const FLAGDEFAULT_double_string_cache_size: u32 = 4096;

pub static FLAGDEFAULT_double_string_cache_size_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_double_string_cache_size);

pub const FLAGDEFAULT_trace_number_string_cache: bool = false;

pub static FLAGDEFAULT_trace_number_string_cache_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_number_string_cache);

pub const FLAGDEFAULT_maglev_inline_date_accessors: bool = false;

pub static FLAGDEFAULT_maglev_inline_date_accessors_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_inline_date_accessors);

pub const FLAGDEFAULT_turbofan_inline_date_accessors: bool = false;

pub static FLAGDEFAULT_turbofan_inline_date_accessors_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbofan_inline_date_accessors);

pub const FLAGDEFAULT_inline_date_accessors: bool = true;

pub static FLAGDEFAULT_inline_date_accessors_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_inline_date_accessors);

pub const FLAGDEFAULT_extensible_ro_snapshot: bool = true;

pub static FLAGDEFAULT_extensible_ro_snapshot_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_extensible_ro_snapshot);

pub const FLAGDEFAULT_max_opt: u32 = 999;

pub static FLAGDEFAULT_max_opt_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_max_opt);

/// Flags to override efficiency and battery saver mode settings for debugging
/// and testing.
pub static FLAGDEFAULT_efficiency_mode: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_battery_saver_mode: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_memory_saver_mode: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub const FLAGDEFAULT_efficiency_mode_disable_turbofan: bool = false;

pub static FLAGDEFAULT_efficiency_mode_disable_turbofan_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_efficiency_mode_disable_turbofan);

pub const FLAGDEFAULT_efficiency_mode_delay_turbofan_multiply: i32 = 3;

pub static FLAGDEFAULT_efficiency_mode_delay_turbofan_multiply_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_efficiency_mode_delay_turbofan_multiply);

/// Flag to select wasm trace mark type
pub static FLAGDEFAULT_wasm_trace_native: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_jitless: bool = false;

pub static FLAGDEFAULT_jitless_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_jitless);

pub const FLAGDEFAULT_disable_optimizing_compilers: bool = false;

pub static FLAGDEFAULT_disable_optimizing_compilers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_disable_optimizing_compilers);

pub const FLAGDEFAULT_memory_protection_keys: bool = true;

pub static FLAGDEFAULT_memory_protection_keys_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_memory_protection_keys);

pub const FLAGDEFAULT_force_memory_protection_keys: bool = false;

pub static FLAGDEFAULT_force_memory_protection_keys_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_force_memory_protection_keys);

pub const FLAGDEFAULT_assert_types: bool = false;

pub static FLAGDEFAULT_assert_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_assert_types);

pub const FLAGDEFAULT_turboshaft_assert_types: bool = false;

pub static FLAGDEFAULT_turboshaft_assert_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turboshaft_assert_types);

/// Enable verification of SimplifiedLowering in debug builds.
pub const FLAGDEFAULT_verify_simplified_lowering: bool = false;

pub static FLAGDEFAULT_verify_simplified_lowering_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_verify_simplified_lowering);

pub const FLAGDEFAULT_trace_compilation_dependencies: bool = false;

pub static FLAGDEFAULT_trace_compilation_dependencies_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_compilation_dependencies);

pub const FLAGDEFAULT_unmap_holes: bool = true;

pub static FLAGDEFAULT_unmap_holes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_unmap_holes);

pub const FLAGDEFAULT_allocation_site_tracking: bool = true;

pub static FLAGDEFAULT_allocation_site_tracking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_allocation_site_tracking);

/// Flags for experimental implementation features.
pub const FLAGDEFAULT_page_promotion: bool = true;

pub static FLAGDEFAULT_page_promotion_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_page_promotion);

pub const FLAGDEFAULT_page_promotion_on_evacuation_failure: bool = true;

pub static FLAGDEFAULT_page_promotion_on_evacuation_failure_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_page_promotion_on_evacuation_failure);

pub const FLAGDEFAULT_page_promotion_threshold: i32 = 70;

pub static FLAGDEFAULT_page_promotion_threshold_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_page_promotion_threshold);

pub const FLAGDEFAULT_minor_ms_page_promotion_threshold: i32 = 50;

pub static FLAGDEFAULT_minor_ms_page_promotion_threshold_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_minor_ms_page_promotion_threshold);

pub const FLAGDEFAULT_minor_ms_page_promotion_max_lab_threshold: i32 = 30;

pub static FLAGDEFAULT_minor_ms_page_promotion_max_lab_threshold_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_minor_ms_page_promotion_max_lab_threshold);

pub const FLAGDEFAULT_minor_ms_max_page_age: u32 = 4;

pub static FLAGDEFAULT_minor_ms_max_page_age_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_minor_ms_max_page_age);

pub const FLAGDEFAULT_trace_page_promotions: bool = false;

pub static FLAGDEFAULT_trace_page_promotions_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_page_promotions);

pub const FLAGDEFAULT_trace_resize_large_object: bool = false;

pub static FLAGDEFAULT_trace_resize_large_object_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_resize_large_object);

pub const FLAGDEFAULT_track_field_types: bool = true;

pub static FLAGDEFAULT_track_field_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_track_field_types);

pub const FLAGDEFAULT_trace_block_coverage: bool = false;

pub static FLAGDEFAULT_trace_block_coverage_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_block_coverage);

pub const FLAGDEFAULT_trace_protector_invalidation: bool = false;

pub static FLAGDEFAULT_trace_protector_invalidation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_protector_invalidation);

pub const FLAGDEFAULT_zero_unused_memory: bool = true;

pub static FLAGDEFAULT_zero_unused_memory_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_zero_unused_memory);

pub const FLAGDEFAULT_high_end_android: bool = false;

pub static FLAGDEFAULT_high_end_android_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_high_end_android);

pub const FLAGDEFAULT_high_end_android_physical_memory_threshold: u32 = 8;

pub static FLAGDEFAULT_high_end_android_physical_memory_threshold_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_high_end_android_physical_memory_threshold);

pub const FLAGDEFAULT_minor_ms_shortcut_strings: bool = false;

pub static FLAGDEFAULT_minor_ms_shortcut_strings_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_minor_ms_shortcut_strings);

impl FlagValues {
    pub const minor_ms_shortcut_strings: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

/// TODO(jkummerow): This currently adds too much load on the stub cache.
pub const FLAGDEFAULT_internalize_on_the_fly: bool = true;

pub static FLAGDEFAULT_internalize_on_the_fly_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_internalize_on_the_fly);

impl FlagValues {
    pub const internalize_on_the_fly: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

/// Flags for data representation optimizations
pub const FLAGDEFAULT_unbox_double_arrays: bool = true;

pub static FLAGDEFAULT_unbox_double_arrays_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_unbox_double_arrays);

pub const FLAGDEFAULT_string_slices: bool = true;

pub static FLAGDEFAULT_string_slices_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_string_slices);

impl FlagValues {
    pub const string_slices: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

/// Tiering: Sparkplug / feedback vector allocation.
pub const FLAGDEFAULT_invocation_count_for_feedback_allocation: i32 = 8;

pub static FLAGDEFAULT_invocation_count_for_feedback_allocation_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_feedback_allocation);

pub const FLAGDEFAULT_invocation_count_for_maglev: i32 = 400;

pub static FLAGDEFAULT_invocation_count_for_maglev_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_maglev);

pub const FLAGDEFAULT_invocation_count_for_maglev_osr: i32 = 100;

pub static FLAGDEFAULT_invocation_count_for_maglev_osr_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_maglev_osr);

pub const FLAGDEFAULT_osr_from_maglev: i32 = 3;

pub static FLAGDEFAULT_osr_from_maglev_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_osr_from_maglev);

pub const FLAGDEFAULT_osr_from_maglev_interrupt_scale_factor: f64 = 0.8;

pub static FLAGDEFAULT_osr_from_maglev_interrupt_scale_factor_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_osr_from_maglev_interrupt_scale_factor);

pub const FLAGDEFAULT_always_osr_from_maglev: bool = false;

pub static FLAGDEFAULT_always_osr_from_maglev_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_always_osr_from_maglev);

/// Tiering: Turbofan.
pub const FLAGDEFAULT_invocation_count_for_turbofan: i32 = 3000;

pub static FLAGDEFAULT_invocation_count_for_turbofan_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_turbofan);

pub const FLAGDEFAULT_invocation_count_for_osr: i32 = 500;

pub static FLAGDEFAULT_invocation_count_for_osr_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_invocation_count_for_osr);

pub const FLAGDEFAULT_invocation_count_for_osr_factor_while_tiering_in_progress: f64 = 3.0;

pub static FLAGDEFAULT_invocation_count_for_osr_factor_while_tiering_in_progress_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_osr_factor_while_tiering_in_progress);

pub const FLAGDEFAULT_osr_to_tierup: u32 = 1;

pub static FLAGDEFAULT_osr_to_tierup_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_osr_to_tierup);

pub const FLAGDEFAULT_minimum_invocations_after_ic_update: i32 = 500;

pub static FLAGDEFAULT_minimum_invocations_after_ic_update_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_minimum_invocations_after_ic_update);

pub const FLAGDEFAULT_minimum_invocations_before_optimization: i32 = 2;

pub static FLAGDEFAULT_minimum_invocations_before_optimization_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_minimum_invocations_before_optimization);

/// Tiering: JIT fuzzing.
///
/// When --jit-fuzzing is enabled, various tiering related thresholds are
/// lowered so that the different JIT tiers are reached roughly within a few
/// dozen executions of the code instead of a few hundred or thousand. As a rule
/// of thumb, aiming for things to happen 5x to 10x sooner in this mode than
/// they otherwise would is probably not unreasonable.
///
/// WARNING: Avoid adding implications to this flag unless they always make
/// sense. Unnecessary implications reduce default configuration coverage and
/// limit fuzzer exploration. Prefer flag randomization in fuzzer configs
/// instead.
pub const FLAGDEFAULT_jit_fuzzing: bool = false;

pub static FLAGDEFAULT_jit_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_jit_fuzzing);

pub const FLAGDEFAULT_use_std_math_pow: bool = true;

pub static FLAGDEFAULT_use_std_math_pow_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_std_math_pow);

/// Flags for inline caching and feedback vectors.
pub const FLAGDEFAULT_use_ic: bool = true;

pub static FLAGDEFAULT_use_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_ic);

/// Note: when fuzzing, it's typically desired to disable it as that allows
/// reaching higher JIT tiers faster (although a hard implication isn't used, to
/// avoid having production path untested).
pub const FLAGDEFAULT_lazy_feedback_allocation: bool = true;

pub static FLAGDEFAULT_lazy_feedback_allocation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_lazy_feedback_allocation);

pub const FLAGDEFAULT_stress_ic: bool = false;

pub static FLAGDEFAULT_stress_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_ic);

/// Flags for Ignition.
pub const FLAGDEFAULT_ignition_elide_noneffectful_bytecodes: bool = true;

pub static FLAGDEFAULT_ignition_elide_noneffectful_bytecodes_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_ignition_elide_noneffectful_bytecodes);

pub const FLAGDEFAULT_ignition_reo: bool = true;

pub static FLAGDEFAULT_ignition_reo_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_ignition_reo);

pub const FLAGDEFAULT_ignition_filter_expression_positions: bool = true;

pub static FLAGDEFAULT_ignition_filter_expression_positions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_ignition_filter_expression_positions);

pub const FLAGDEFAULT_ignition_share_named_property_feedback: bool = true;

pub static FLAGDEFAULT_ignition_share_named_property_feedback_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_ignition_share_named_property_feedback);

pub const FLAGDEFAULT_ignition_elide_redundant_tdz_checks: bool = true;

pub static FLAGDEFAULT_ignition_elide_redundant_tdz_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_ignition_elide_redundant_tdz_checks);

pub const FLAGDEFAULT_print_bytecode: bool = false;

pub static FLAGDEFAULT_print_bytecode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_bytecode);

pub const FLAGDEFAULT_enable_lazy_source_positions: bool = true;

pub static FLAGDEFAULT_enable_lazy_source_positions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_lazy_source_positions);

/// Note: when fuzzing, it's typically desired to enable it (except for sandbox
/// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
/// violations).
pub const FLAGDEFAULT_stress_lazy_source_positions: bool = false;

pub static FLAGDEFAULT_stress_lazy_source_positions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_lazy_source_positions);

/// Compile functions twice and ensure that the generated bytecode is the same.
/// This can help find bugs such as crbug.com/1394403 as it avoids the need for
/// bytecode aging to kick in to trigger the recomplication.
///
/// Note: when fuzzing, it's typically desired to enable it (except for sandbox
/// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
/// violations).
pub const FLAGDEFAULT_stress_lazy: bool = false;

pub static FLAGDEFAULT_stress_lazy_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_lazy);

pub static FLAGDEFAULT_print_bytecode_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_omit_default_ctors: bool = true;

pub static FLAGDEFAULT_omit_default_ctors_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_omit_default_ctors);

pub const FLAGDEFAULT_trace_ignition_codegen: bool = false;

pub static FLAGDEFAULT_trace_ignition_codegen_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_ignition_codegen);

pub const FLAGDEFAULT_trace_track_allocation_sites: bool = false;

pub static FLAGDEFAULT_trace_track_allocation_sites_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_track_allocation_sites);

pub const FLAGDEFAULT_trace_migration: bool = false;

pub static FLAGDEFAULT_trace_migration_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_migration);

pub const FLAGDEFAULT_trace_generalization: bool = false;

pub static FLAGDEFAULT_trace_generalization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_generalization);

// Flags for Sparkplug

pub const FLAGDEFAULT_sparkplug: bool = true;

pub static FLAGDEFAULT_sparkplug_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sparkplug);

pub const FLAGDEFAULT_always_sparkplug: bool = false;

pub static FLAGDEFAULT_always_sparkplug_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_always_sparkplug);

/// Note: when fuzzing, it's typically desired to disable it as that allows
/// reaching higher JIT tiers faster (although a hard implication isn't used, to
/// avoid having production path untested).
pub const FLAGDEFAULT_baseline_batch_compilation: bool = true;

pub static FLAGDEFAULT_baseline_batch_compilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_baseline_batch_compilation);

pub const FLAGDEFAULT_concurrent_sparkplug: bool = true;

pub static FLAGDEFAULT_concurrent_sparkplug_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_concurrent_sparkplug);

pub const FLAGDEFAULT_concurrent_sparkplug_max_threads: u32 = 1;

pub static FLAGDEFAULT_concurrent_sparkplug_max_threads_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_concurrent_sparkplug_max_threads);

pub const FLAGDEFAULT_concurrent_sparkplug_high_priority_threads: bool = false;

pub static FLAGDEFAULT_concurrent_sparkplug_high_priority_threads_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_sparkplug_high_priority_threads);

pub static FLAGDEFAULT_sparkplug_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_sparkplug_needs_short_builtins: bool = false;

pub static FLAGDEFAULT_sparkplug_needs_short_builtins_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_sparkplug_needs_short_builtins);

pub const FLAGDEFAULT_baseline_batch_compilation_threshold: i32 = 4 * KB;

pub static FLAGDEFAULT_baseline_batch_compilation_threshold_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_baseline_batch_compilation_threshold);

pub const FLAGDEFAULT_trace_baseline: bool = false;

pub static FLAGDEFAULT_trace_baseline_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_baseline);

pub const FLAGDEFAULT_trace_baseline_batch_compilation: bool = false;

pub static FLAGDEFAULT_trace_baseline_batch_compilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_baseline_batch_compilation);

/// Internalize into a shared string table in the shared isolate
pub const FLAGDEFAULT_shared_strings: bool = false;

pub static FLAGDEFAULT_shared_strings_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_shared_strings);

pub const FLAGDEFAULT_shared_string_table: bool = false;

pub static FLAGDEFAULT_shared_string_table_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_shared_string_table);

impl FlagValues {
    pub const shared_string_table: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_shared_string_table_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::shared_string_table);

pub const FLAGDEFAULT_always_use_string_forwarding_table: bool = false;

pub static FLAGDEFAULT_always_use_string_forwarding_table_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_always_use_string_forwarding_table);

impl FlagValues {
    pub const always_use_string_forwarding_table: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_initial_shared_heap_size: usize = 0;

pub static FLAGDEFAULT_initial_shared_heap_size_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_initial_shared_heap_size);

pub const FLAGDEFAULT_max_shared_heap_size: usize = 0;

pub static FLAGDEFAULT_max_shared_heap_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_max_shared_heap_size);

pub const FLAGDEFAULT_concurrent_builtin_generation: bool = false;

pub static FLAGDEFAULT_concurrent_builtin_generation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_builtin_generation);

/// Flags for concurrent recompilation.
pub const FLAGDEFAULT_concurrent_recompilation: bool = true;

pub static FLAGDEFAULT_concurrent_recompilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_recompilation);

pub const FLAGDEFAULT_trace_concurrent_recompilation: bool = false;

pub static FLAGDEFAULT_trace_concurrent_recompilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_concurrent_recompilation);

pub const FLAGDEFAULT_concurrent_recompilation_queue_length: i32 = 8;

pub static FLAGDEFAULT_concurrent_recompilation_queue_length_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_concurrent_recompilation_queue_length);

pub const FLAGDEFAULT_concurrent_recompilation_delay: i32 = 0;

pub static FLAGDEFAULT_concurrent_recompilation_delay_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_concurrent_recompilation_delay);

pub const FLAGDEFAULT_concurrent_recompilation_front_running: bool = true;

pub static FLAGDEFAULT_concurrent_recompilation_front_running_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_recompilation_front_running);

pub const FLAGDEFAULT_concurrent_turbofan_max_threads: u32 = 4;

pub static FLAGDEFAULT_concurrent_turbofan_max_threads_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_concurrent_turbofan_max_threads);

pub const FLAGDEFAULT_stress_concurrent_inlining: bool = false;

pub static FLAGDEFAULT_stress_concurrent_inlining_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_concurrent_inlining);

pub const FLAGDEFAULT_maglev_overwrite_budget: bool = false;

pub static FLAGDEFAULT_maglev_overwrite_budget_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_overwrite_budget);

pub const FLAGDEFAULT_maglev_overwrite_osr_budget: bool = false;

pub static FLAGDEFAULT_maglev_overwrite_osr_budget_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_maglev_overwrite_osr_budget);

pub const FLAGDEFAULT_stress_concurrent_inlining_attach_code: bool = false;

pub static FLAGDEFAULT_stress_concurrent_inlining_attach_code_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_concurrent_inlining_attach_code);

pub const FLAGDEFAULT_max_serializer_nesting: i32 = 25;

pub static FLAGDEFAULT_max_serializer_nesting_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_max_serializer_nesting);

pub const FLAGDEFAULT_trace_heap_broker_verbose: bool = false;

pub static FLAGDEFAULT_trace_heap_broker_verbose_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_heap_broker_verbose);

pub const FLAGDEFAULT_trace_heap_broker: bool = false;

pub static FLAGDEFAULT_trace_heap_broker_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_heap_broker);

/// Flags for stress-testing the compiler.
pub const FLAGDEFAULT_stress_runs: i32 = 0;

pub static FLAGDEFAULT_stress_runs_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_stress_runs);

pub const FLAGDEFAULT_deopt_every_n_times: i32 = 0;

pub static FLAGDEFAULT_deopt_every_n_times_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_deopt_every_n_times);

pub const FLAGDEFAULT_print_deopt_stress: bool = false;

pub static FLAGDEFAULT_print_deopt_stress_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_deopt_stress);

pub const FLAGDEFAULT_disable_loop_stack_checks: bool = false;

pub static FLAGDEFAULT_disable_loop_stack_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_disable_loop_stack_checks);

// Flags for TurboFan.

pub const FLAGDEFAULT_turbofan: bool = true;

pub static FLAGDEFAULT_turbofan_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbofan);

pub const FLAGDEFAULT_turbo_wasm_address_reassociation: bool = true;

pub static FLAGDEFAULT_turbo_wasm_address_reassociation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_wasm_address_reassociation);

pub const FLAGDEFAULT_concurrent_turbo_tracing: bool = false;

pub static FLAGDEFAULT_concurrent_turbo_tracing_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_turbo_tracing);

pub const FLAGDEFAULT_optimize_maglev_optimizes_to_turbofan: bool = false;

pub static FLAGDEFAULT_optimize_maglev_optimizes_to_turbofan_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_optimize_maglev_optimizes_to_turbofan);

pub static FLAGDEFAULT_turbo_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_trace_turbo: bool = false;

pub static FLAGDEFAULT_trace_turbo_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo);

pub static FLAGDEFAULT_trace_turbo_path: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_trace_turbo_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_trace_turbo_graph: bool = false;

pub static FLAGDEFAULT_trace_turbo_graph_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_graph);

pub const FLAGDEFAULT_trace_turbo_scheduled: bool = false;

pub static FLAGDEFAULT_trace_turbo_scheduled_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_scheduled);

pub static FLAGDEFAULT_trace_turbo_file_prefix: rt::Const<*const i8> = rt::Const::new(c"turbo".as_ptr());

pub static FLAGDEFAULT_trace_turbo_cfg_file: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_trace_turbo_types: bool = true;

pub static FLAGDEFAULT_trace_turbo_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_types);

pub const FLAGDEFAULT_trace_turbo_scheduler: bool = false;

pub static FLAGDEFAULT_trace_turbo_scheduler_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_scheduler);

pub const FLAGDEFAULT_trace_turbo_reduction: bool = false;

pub static FLAGDEFAULT_trace_turbo_reduction_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_reduction);

pub const FLAGDEFAULT_trace_turbo_bailouts: bool = false;

pub static FLAGDEFAULT_trace_turbo_bailouts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_bailouts);

pub const FLAGDEFAULT_trace_turbo_trimming: bool = false;

pub static FLAGDEFAULT_trace_turbo_trimming_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_trimming);

impl FlagValues {
    pub const trace_turbo_trimming: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_turbo_jt: bool = false;

pub static FLAGDEFAULT_trace_turbo_jt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_jt);

impl FlagValues {
    pub const trace_turbo_jt: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_turbo_ceq: bool = false;

pub static FLAGDEFAULT_trace_turbo_ceq_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_ceq);

impl FlagValues {
    pub const trace_turbo_ceq: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_turbo_loop: bool = false;

pub static FLAGDEFAULT_trace_turbo_loop_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_loop);

impl FlagValues {
    pub const trace_turbo_loop: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_turbo_alloc: bool = false;

pub static FLAGDEFAULT_trace_turbo_alloc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_alloc);

impl FlagValues {
    pub const trace_turbo_alloc: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_all_uses: bool = false;

pub static FLAGDEFAULT_trace_all_uses_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_all_uses);

impl FlagValues {
    pub const trace_all_uses: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_representation: bool = false;

pub static FLAGDEFAULT_trace_representation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_representation);

impl FlagValues {
    pub const trace_representation: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_turbo_stack_accesses: bool = false;

pub static FLAGDEFAULT_trace_turbo_stack_accesses_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_turbo_stack_accesses);

/// When fuzzing and concurrent compilation is enabled, disable Turbofan
/// tracing flags since reading/printing heap state is not thread-safe and
/// leads to false positives on TSAN bots.
/// TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
/// flags instead, and remove this section.
pub const FLAGDEFAULT_fuzzing_and_concurrent_recompilation: bool = true;

pub static FLAGDEFAULT_fuzzing_and_concurrent_recompilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_fuzzing_and_concurrent_recompilation);

pub const FLAGDEFAULT_turbo_verify: bool = false;

pub static FLAGDEFAULT_turbo_verify_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_verify);

pub static FLAGDEFAULT_turbo_verify_machine_graph: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

/// Define the flag as read-only-false so that code still compiles even in the
/// non-ENABLE_VERIFY_CSA configuration.
pub const FLAGDEFAULT_verify_csa: bool = false;

pub static FLAGDEFAULT_verify_csa_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_csa);

impl FlagValues {
    pub const verify_csa: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_verify_csa: bool = false;

pub static FLAGDEFAULT_trace_verify_csa_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_verify_csa);

pub static FLAGDEFAULT_csa_trap_on_node: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_builtins_effects_src: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_fixed_array_bounds_checks: bool = true;

pub static FLAGDEFAULT_fixed_array_bounds_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_fixed_array_bounds_checks);

impl FlagValues {
    pub const fixed_array_bounds_checks: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_turbo_stats: bool = false;

pub static FLAGDEFAULT_turbo_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_stats);

pub const FLAGDEFAULT_turbo_stats_nvp: bool = false;

pub static FLAGDEFAULT_turbo_stats_nvp_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_stats_nvp);

pub const FLAGDEFAULT_turbo_stats_wasm: bool = false;

pub static FLAGDEFAULT_turbo_stats_wasm_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_stats_wasm);

pub const FLAGDEFAULT_turbo_splitting: bool = true;

pub static FLAGDEFAULT_turbo_splitting_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_splitting);

impl FlagValues {
    pub const turbo_splitting: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_turbo_inlining: bool = true;

pub static FLAGDEFAULT_turbo_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_inlining);

pub const FLAGDEFAULT_forin_enumerator_holder: bool = true;

pub static FLAGDEFAULT_forin_enumerator_holder_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_forin_enumerator_holder);

pub const FLAGDEFAULT_turbo_elide_frames: bool = true;

pub static FLAGDEFAULT_turbo_elide_frames_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_elide_frames);

pub const FLAGDEFAULT_max_inlined_bytecode_size: i32 = 460;

pub static FLAGDEFAULT_max_inlined_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size);

/// {max_inlined_bytecode_size_cumulative} and
/// {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
/// case. By being not too high, we ensure that Turbofan compilation doesn't take
/// too long.
/// Still, inlining very small functions is usually very beneficial (removes call
/// overhead, enable better load elimination and escape analysis, removes heap
/// number allocations...), so small functions usually ignore the limits above
/// and use {max_inlined_bytecode_size_small_total} instead.
pub const FLAGDEFAULT_max_inlined_bytecode_size_cumulative: i32 = 920;

pub static FLAGDEFAULT_max_inlined_bytecode_size_cumulative_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size_cumulative);

pub const FLAGDEFAULT_max_inlined_bytecode_size_absolute: i32 = 4600;

pub static FLAGDEFAULT_max_inlined_bytecode_size_absolute_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size_absolute);

pub const FLAGDEFAULT_max_inlined_bytecode_size_small_total: i32 = 30000;

pub static FLAGDEFAULT_max_inlined_bytecode_size_small_total_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size_small_total);

pub const FLAGDEFAULT_reserve_inline_budget_scale_factor: f64 = 1.2;

pub static FLAGDEFAULT_reserve_inline_budget_scale_factor_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_reserve_inline_budget_scale_factor);

pub const FLAGDEFAULT_max_inlined_bytecode_size_small: i32 = 30;

pub static FLAGDEFAULT_max_inlined_bytecode_size_small_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size_small);

pub const FLAGDEFAULT_max_inlined_bytecode_size_small_with_heapnum_in_out: i32 = 75;

pub static FLAGDEFAULT_max_inlined_bytecode_size_small_with_heapnum_in_out_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_inlined_bytecode_size_small_with_heapnum_in_out);

pub const FLAGDEFAULT_max_optimized_bytecode_size: i32 = 60 * KB;

pub static FLAGDEFAULT_max_optimized_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_optimized_bytecode_size);

pub const FLAGDEFAULT_max_maglev_optimized_bytecode_size: i32 = 512 * KB;

pub static FLAGDEFAULT_max_maglev_optimized_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_optimized_bytecode_size);

pub const FLAGDEFAULT_min_inlining_frequency: f64 = 0.15;

pub static FLAGDEFAULT_min_inlining_frequency_: rt::Const<f64> = rt::Const::new(FLAGDEFAULT_min_inlining_frequency);

pub const FLAGDEFAULT_stress_inline: bool = false;

pub static FLAGDEFAULT_stress_inline_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_inline);

pub const FLAGDEFAULT_trace_turbo_inlining: bool = false;

pub static FLAGDEFAULT_trace_turbo_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_inlining);

pub const FLAGDEFAULT_turbo_inline_array_builtins: bool = true;

pub static FLAGDEFAULT_turbo_inline_array_builtins_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_inline_array_builtins);

pub const FLAGDEFAULT_use_osr: bool = true;

pub static FLAGDEFAULT_use_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_osr);

pub const FLAGDEFAULT_maglev_osr: bool = true;

pub static FLAGDEFAULT_maglev_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_osr);

/// Threshold to determine if a function is eager or non-eager inlined. Separate
/// cumulative budgets (small vs. large) still apply regardless of the inlining
/// type.
pub const FLAGDEFAULT_max_maglev_eager_inlined_bytecode_size: i32 = 30;

pub static FLAGDEFAULT_max_maglev_eager_inlined_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_maglev_eager_inlined_bytecode_size);

pub const FLAGDEFAULT_max_turbolev_eager_inlined_bytecode_size: i32 = 30;

pub static FLAGDEFAULT_max_turbolev_eager_inlined_bytecode_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_turbolev_eager_inlined_bytecode_size);

pub const FLAGDEFAULT_concurrent_osr: bool = true;

pub static FLAGDEFAULT_concurrent_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_concurrent_osr);

pub const FLAGDEFAULT_maglev_allocation_folding: i32 = 2;

pub static FLAGDEFAULT_maglev_allocation_folding_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maglev_allocation_folding);

pub const FLAGDEFAULT_maglev_escape_analysis: bool = true;

pub static FLAGDEFAULT_maglev_escape_analysis_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_maglev_escape_analysis);

pub const FLAGDEFAULT_trace_maglev_escape_analysis: bool = false;

pub static FLAGDEFAULT_trace_maglev_escape_analysis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_maglev_escape_analysis);

/// TODO(dmercadier): fix and re-enable string builder.
pub const FLAGDEFAULT_turbo_string_builder: bool = false;

pub static FLAGDEFAULT_turbo_string_builder_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_string_builder);

pub const FLAGDEFAULT_trace_osr: bool = false;

pub static FLAGDEFAULT_trace_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_osr);

pub const FLAGDEFAULT_log_or_trace_osr: bool = false;

pub static FLAGDEFAULT_log_or_trace_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_or_trace_osr);

pub const FLAGDEFAULT_analyze_environment_liveness: bool = true;

pub static FLAGDEFAULT_analyze_environment_liveness_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_analyze_environment_liveness);

pub const FLAGDEFAULT_trace_environment_liveness: bool = false;

pub static FLAGDEFAULT_trace_environment_liveness_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_environment_liveness);

pub const FLAGDEFAULT_turbo_load_elimination: bool = true;

pub static FLAGDEFAULT_turbo_load_elimination_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_load_elimination);

pub const FLAGDEFAULT_trace_turbo_load_elimination: bool = false;

pub static FLAGDEFAULT_trace_turbo_load_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_turbo_load_elimination);

pub const FLAGDEFAULT_turbo_profiling: bool = false;

pub static FLAGDEFAULT_turbo_profiling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_profiling);

pub const FLAGDEFAULT_turbo_profiling_verbose: bool = false;

pub static FLAGDEFAULT_turbo_profiling_verbose_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_profiling_verbose);

pub static FLAGDEFAULT_turbo_profiling_output: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_reorder_builtins: bool = false;

pub static FLAGDEFAULT_reorder_builtins_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_reorder_builtins);

pub const FLAGDEFAULT_abort_on_bad_builtin_profile_data: bool = false;

pub static FLAGDEFAULT_abort_on_bad_builtin_profile_data_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_abort_on_bad_builtin_profile_data);

pub const FLAGDEFAULT_warn_about_builtin_profile_data: bool = false;

pub static FLAGDEFAULT_warn_about_builtin_profile_data_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_warn_about_builtin_profile_data);

pub static FLAGDEFAULT_dump_builtins_hashes_to_file: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_turbo_verify_allocation: bool = false;

pub static FLAGDEFAULT_turbo_verify_allocation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_verify_allocation);

pub const FLAGDEFAULT_turbo_move_optimization: bool = true;

pub static FLAGDEFAULT_turbo_move_optimization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_move_optimization);

pub const FLAGDEFAULT_turbo_jt: bool = true;

pub static FLAGDEFAULT_turbo_jt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_jt);

pub const FLAGDEFAULT_turbo_loop_peeling: bool = true;

pub static FLAGDEFAULT_turbo_loop_peeling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_loop_peeling);

pub const FLAGDEFAULT_turbo_loop_variable: bool = true;

pub static FLAGDEFAULT_turbo_loop_variable_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_loop_variable);

pub const FLAGDEFAULT_turbo_loop_rotation: bool = true;

pub static FLAGDEFAULT_turbo_loop_rotation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_loop_rotation);

pub const FLAGDEFAULT_turbo_cf_optimization: bool = true;

pub static FLAGDEFAULT_turbo_cf_optimization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_cf_optimization);

pub const FLAGDEFAULT_turbo_escape: bool = true;

pub static FLAGDEFAULT_turbo_escape_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_escape);

pub const FLAGDEFAULT_turbo_allocation_folding: bool = true;

pub static FLAGDEFAULT_turbo_allocation_folding_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_allocation_folding);

pub const FLAGDEFAULT_turbo_instruction_scheduling: bool = false;

pub static FLAGDEFAULT_turbo_instruction_scheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_instruction_scheduling);

pub const FLAGDEFAULT_experimental_turbo_instruction_scheduling: bool = false;

pub static FLAGDEFAULT_experimental_turbo_instruction_scheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_experimental_turbo_instruction_scheduling);

pub const FLAGDEFAULT_turbo_stress_instruction_scheduling: bool = false;

pub static FLAGDEFAULT_turbo_stress_instruction_scheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_stress_instruction_scheduling);

pub const FLAGDEFAULT_trace_turbo_instruction_scheduling: bool = false;

pub static FLAGDEFAULT_trace_turbo_instruction_scheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_turbo_instruction_scheduling);

pub const FLAGDEFAULT_turbo_store_elimination: bool = true;

pub static FLAGDEFAULT_turbo_store_elimination_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_store_elimination);

pub const FLAGDEFAULT_trace_store_elimination: bool = false;

pub static FLAGDEFAULT_trace_store_elimination_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_store_elimination);

pub const FLAGDEFAULT_turbo_typer_hardening: bool = true;

pub static FLAGDEFAULT_turbo_typer_hardening_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_typer_hardening);

impl FlagValues {
    pub const turbo_typer_hardening: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_turbo_rewrite_far_jumps: bool = true;

pub static FLAGDEFAULT_turbo_rewrite_far_jumps_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_rewrite_far_jumps);

pub const FLAGDEFAULT_stress_gc_during_compilation: bool = false;

pub static FLAGDEFAULT_stress_gc_during_compilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_gc_during_compilation);

pub const FLAGDEFAULT_turbo_fast_api_calls: bool = true;

pub static FLAGDEFAULT_turbo_fast_api_calls_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_fast_api_calls);

pub const FLAGDEFAULT_fast_api_allow_float_in_sim: bool = false;

pub static FLAGDEFAULT_fast_api_allow_float_in_sim_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_fast_api_allow_float_in_sim);

pub const FLAGDEFAULT_turbo_inline_js_wasm_calls: bool = true;

pub static FLAGDEFAULT_turbo_inline_js_wasm_calls_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_inline_js_wasm_calls);

pub const FLAGDEFAULT_turbo_optimize_inlined_js_wasm_wrappers: bool = false;

pub static FLAGDEFAULT_turbo_optimize_inlined_js_wasm_wrappers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_optimize_inlined_js_wasm_wrappers);

pub const FLAGDEFAULT_turbo_optimize_apply: bool = true;

pub static FLAGDEFAULT_turbo_optimize_apply_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbo_optimize_apply);

pub const FLAGDEFAULT_turbo_optimize_math_minmax: bool = true;

pub static FLAGDEFAULT_turbo_optimize_math_minmax_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbo_optimize_math_minmax);

pub const FLAGDEFAULT_turboshaft: bool = true;

pub static FLAGDEFAULT_turboshaft_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turboshaft);

pub const FLAGDEFAULT_turboshaft_enable_debug_features: bool = false;

pub static FLAGDEFAULT_turboshaft_enable_debug_features_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_enable_debug_features);

pub const FLAGDEFAULT_turboshaft_wasm_load_elimination: bool = true;

pub static FLAGDEFAULT_turboshaft_wasm_load_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_wasm_load_elimination);

pub const FLAGDEFAULT_wasm_in_js_inlining_body: bool = true;

pub static FLAGDEFAULT_wasm_in_js_inlining_body_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_in_js_inlining_body);

pub const FLAGDEFAULT_wasm_in_js_inlining_wrapper: bool = true;

pub static FLAGDEFAULT_wasm_in_js_inlining_wrapper_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_in_js_inlining_wrapper);

pub const FLAGDEFAULT_wasm_in_js_inlining_opt: bool = true;

pub static FLAGDEFAULT_wasm_in_js_inlining_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_in_js_inlining_opt);

pub const FLAGDEFAULT_turboshaft_load_elimination: bool = true;

pub static FLAGDEFAULT_turboshaft_load_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_load_elimination);

pub const FLAGDEFAULT_turboshaft_loop_unrolling: bool = true;

pub static FLAGDEFAULT_turboshaft_loop_unrolling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_loop_unrolling);

pub const FLAGDEFAULT_turboshaft_loop_optimization: bool = false;

pub static FLAGDEFAULT_turboshaft_loop_optimization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_loop_optimization);

pub const FLAGDEFAULT_turboshaft_random_rescheduling: bool = false;

pub static FLAGDEFAULT_turboshaft_random_rescheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_random_rescheduling);

pub const FLAGDEFAULT_turboshaft_string_concat_escape_analysis: bool = true;

pub static FLAGDEFAULT_turboshaft_string_concat_escape_analysis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_string_concat_escape_analysis);

pub const FLAGDEFAULT_turboshaft_max_inline_string_equal_length: u32 = 16;

pub static FLAGDEFAULT_turboshaft_max_inline_string_equal_length_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_turboshaft_max_inline_string_equal_length);

pub const FLAGDEFAULT_turboshaft_trusted_load_elimination: bool = true;

pub static FLAGDEFAULT_turboshaft_trusted_load_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trusted_load_elimination);

pub const FLAGDEFAULT_turboshaft_typed_optimizations: bool = false;

pub static FLAGDEFAULT_turboshaft_typed_optimizations_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_typed_optimizations);

pub const FLAGDEFAULT_wasm_simd_opt: bool = false;

pub static FLAGDEFAULT_wasm_simd_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_simd_opt);

pub const FLAGDEFAULT_future_wasm_simd_opt: bool = false;

pub static FLAGDEFAULT_future_wasm_simd_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_future_wasm_simd_opt);

impl FlagValues {
    pub const future_wasm_simd_opt: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_wasm_deinterleave_loads: bool = false;

pub static FLAGDEFAULT_wasm_deinterleave_loads_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_deinterleave_loads);

impl FlagValues {
    pub const wasm_deinterleave_loads: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_turbolev: bool = false;

pub static FLAGDEFAULT_turbolev_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbolev);

pub const FLAGDEFAULT_print_turbolev_frontend: bool = false;

pub static FLAGDEFAULT_print_turbolev_frontend_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_turbolev_frontend);

pub static FLAGDEFAULT_turbolev_phase_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_print_turbolev_inline_functions: bool = false;

pub static FLAGDEFAULT_print_turbolev_inline_functions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_print_turbolev_inline_functions);

pub const FLAGDEFAULT_turbolev_future: bool = false;

pub static FLAGDEFAULT_turbolev_future_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_turbolev_future);

pub const FLAGDEFAULT_turbolev_escape_analysis: bool = false;

pub static FLAGDEFAULT_turbolev_escape_analysis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turbolev_escape_analysis);

pub const FLAGDEFAULT_trace_turbolev_escape_analysis: bool = false;

pub static FLAGDEFAULT_trace_turbolev_escape_analysis_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_turbolev_escape_analysis);

pub const FLAGDEFAULT_typed_array_length_loading: bool = true;

pub static FLAGDEFAULT_typed_array_length_loading_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_typed_array_length_loading);

pub const FLAGDEFAULT_deduplicate_heap_number_requests: bool = false;

pub static FLAGDEFAULT_deduplicate_heap_number_requests_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_deduplicate_heap_number_requests);

pub const FLAGDEFAULT_turboshaft_trace_reduction: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_reduction_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_reduction);

impl FlagValues {
    pub const turboshaft_trace_reduction: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_turboshaft_trace_emitted: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_emitted_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_emitted);

impl FlagValues {
    pub const turboshaft_trace_emitted: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_turboshaft_trace_intermediate_reductions: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_intermediate_reductions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_intermediate_reductions);

pub const FLAGDEFAULT_turboshaft_trace_load_elimination: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_load_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_load_elimination);

impl FlagValues {
    pub const turboshaft_trace_load_elimination: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_turboshaft_trace_store_store_elimination: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_store_store_elimination_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_store_store_elimination);

pub const FLAGDEFAULT_turboshaft_trace_if_else_to_switch: bool = false;

pub static FLAGDEFAULT_turboshaft_trace_if_else_to_switch_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_turboshaft_trace_if_else_to_switch);

pub const FLAGDEFAULT_verify_turboshaft: bool = false;

pub static FLAGDEFAULT_verify_turboshaft_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_turboshaft);

impl FlagValues {
    pub const verify_turboshaft: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_profile_guided_optimization: bool = true;

pub static FLAGDEFAULT_profile_guided_optimization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_profile_guided_optimization);

pub const FLAGDEFAULT_profile_guided_optimization_for_empty_feedback_vector: bool = true;

pub static FLAGDEFAULT_profile_guided_optimization_for_empty_feedback_vector_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_profile_guided_optimization_for_empty_feedback_vector);

pub const FLAGDEFAULT_invocation_count_for_early_optimization: i32 = 30;

pub static FLAGDEFAULT_invocation_count_for_early_optimization_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_early_optimization);

pub const FLAGDEFAULT_invocation_count_for_maglev_with_delay: i32 = 600;

pub static FLAGDEFAULT_invocation_count_for_maglev_with_delay_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_invocation_count_for_maglev_with_delay);

/// Favor memory over execution speed.
pub const FLAGDEFAULT_optimize_for_size: bool = false;

pub static FLAGDEFAULT_optimize_for_size_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_optimize_for_size);

pub const FLAGDEFAULT_reopt_after_lazy_deopts: bool = true;

pub static FLAGDEFAULT_reopt_after_lazy_deopts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_reopt_after_lazy_deopts);

/// This verification doesn't work for debugger tests which set breakpoints
/// into builtin functions and thus make certain core JS builtins look like
/// they are not used.
pub const FLAGDEFAULT_verify_get_js_builtin_state: bool = false;

pub static FLAGDEFAULT_verify_get_js_builtin_state_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_verify_get_js_builtin_state);

// Declare command-line flags for V8 features.

/// This flag implies experimental features for our fuzzers without needing to
/// stage them yet. Once sufficiently stable, they should be moved to
/// --future, --wasm-staging or a similar flag that indicates its readiness
/// for staging.
pub const FLAGDEFAULT_experimental_fuzzing: bool = false;

pub static FLAGDEFAULT_experimental_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_experimental_fuzzing);

pub const FLAGDEFAULT_future: bool = false;

pub static FLAGDEFAULT_future_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_future);

pub const FLAGDEFAULT_harmony: bool = false;

pub static FLAGDEFAULT_harmony_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_harmony);

pub const FLAGDEFAULT_js_staging: bool = false;

pub static FLAGDEFAULT_js_staging_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_staging);

pub const FLAGDEFAULT_wasm_staging: bool = false;

pub static FLAGDEFAULT_wasm_staging_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_staging);

pub const FLAGDEFAULT_js_shipping: bool = true;

pub static FLAGDEFAULT_js_shipping_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_shipping);

pub const FLAGDEFAULT_harmony_shipping: bool = true;

pub static FLAGDEFAULT_harmony_shipping_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_harmony_shipping);

pub const FLAGDEFAULT_harmony_intl_best_fit_matcher: bool = false;

pub static FLAGDEFAULT_harmony_intl_best_fit_matcher_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_harmony_intl_best_fit_matcher);

pub const FLAGDEFAULT_harmony_shadow_realm: bool = false;

pub static FLAGDEFAULT_harmony_shadow_realm_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_harmony_shadow_realm);

pub const FLAGDEFAULT_js_decorators: bool = false;

pub static FLAGDEFAULT_js_decorators_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_decorators);

pub const FLAGDEFAULT_js_source_phase_imports: bool = false;

pub static FLAGDEFAULT_js_source_phase_imports_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_source_phase_imports);

pub const FLAGDEFAULT_sparkplug_inline_smi: bool = false;

pub static FLAGDEFAULT_sparkplug_inline_smi_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sparkplug_inline_smi);

pub const FLAGDEFAULT_wasm_compilation_hints: bool = false;

pub static FLAGDEFAULT_wasm_compilation_hints_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_compilation_hints);

pub const FLAGDEFAULT_wasm_fp16: bool = false;

pub static FLAGDEFAULT_wasm_fp16_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_fp16);

pub const FLAGDEFAULT_wasm_growable_stacks: bool = false;

pub static FLAGDEFAULT_wasm_growable_stacks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_growable_stacks);

pub const FLAGDEFAULT_wasm_instruction_tracing: bool = false;

pub static FLAGDEFAULT_wasm_instruction_tracing_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_instruction_tracing);

pub const FLAGDEFAULT_wasm_memory_control: bool = false;

pub static FLAGDEFAULT_wasm_memory_control_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_memory_control);

pub const FLAGDEFAULT_wasm_shared: bool = false;

pub static FLAGDEFAULT_wasm_shared_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_shared);

pub const FLAGDEFAULT_wasm_wasmfx: bool = false;

pub static FLAGDEFAULT_wasm_wasmfx_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_wasmfx);

pub const FLAGDEFAULT_wasm_acquire_release: bool = false;

pub static FLAGDEFAULT_wasm_acquire_release_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_acquire_release);

pub const FLAGDEFAULT_wasm_compact_imports: bool = false;

pub static FLAGDEFAULT_wasm_compact_imports_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_compact_imports);

pub const FLAGDEFAULT_wasm_imported_strings_utf8: bool = false;

pub static FLAGDEFAULT_wasm_imported_strings_utf8_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_imported_strings_utf8);

pub const FLAGDEFAULT_wasm_stringref: bool = false;

pub static FLAGDEFAULT_wasm_stringref_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_stringref);

pub const FLAGDEFAULT_always_specialize_for_script_context: bool = false;

pub static FLAGDEFAULT_always_specialize_for_script_context_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_always_specialize_for_script_context);

pub const FLAGDEFAULT_js_defer_import_eval: bool = false;

pub static FLAGDEFAULT_js_defer_import_eval_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_defer_import_eval);

pub const FLAGDEFAULT_js_immutable_arraybuffer: bool = false;

pub static FLAGDEFAULT_js_immutable_arraybuffer_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_js_immutable_arraybuffer);

pub const FLAGDEFAULT_js_import_bytes: bool = false;

pub static FLAGDEFAULT_js_import_bytes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_import_bytes);

pub const FLAGDEFAULT_js_regexp_buffer_boundaries: bool = false;

pub static FLAGDEFAULT_js_regexp_buffer_boundaries_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_js_regexp_buffer_boundaries);

pub const FLAGDEFAULT_wasm_custom_descriptors: bool = false;

pub static FLAGDEFAULT_wasm_custom_descriptors_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_custom_descriptors);

pub const FLAGDEFAULT_wasm_revectorize: bool = false;

pub static FLAGDEFAULT_wasm_revectorize_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_revectorize);

pub const FLAGDEFAULT_wasm_wide_arithmetic: bool = false;

pub static FLAGDEFAULT_wasm_wide_arithmetic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_wide_arithmetic);

pub const FLAGDEFAULT_code_cache_source_hash_sha256: bool = true;

pub static FLAGDEFAULT_code_cache_source_hash_sha256_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_code_cache_source_hash_sha256);

pub const FLAGDEFAULT_harmony_import_attributes: bool = true;

pub static FLAGDEFAULT_harmony_import_attributes_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_harmony_import_attributes);

pub const FLAGDEFAULT_harmony_temporal: bool = true;

pub static FLAGDEFAULT_harmony_temporal_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_harmony_temporal);

pub const FLAGDEFAULT_homomorphic_ic: bool = true;

pub static FLAGDEFAULT_homomorphic_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_homomorphic_ic);

pub const FLAGDEFAULT_js_esm_ns_reexport: bool = true;

pub static FLAGDEFAULT_js_esm_ns_reexport_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_esm_ns_reexport);

pub const FLAGDEFAULT_js_import_text: bool = true;

pub static FLAGDEFAULT_js_import_text_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_import_text);

pub const FLAGDEFAULT_js_iterator_includes: bool = true;

pub static FLAGDEFAULT_js_iterator_includes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_iterator_includes);

pub const FLAGDEFAULT_js_iterator_join: bool = true;

pub static FLAGDEFAULT_js_iterator_join_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_iterator_join);

pub const FLAGDEFAULT_js_iterator_sequencing: bool = true;

pub static FLAGDEFAULT_js_iterator_sequencing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_iterator_sequencing);

pub const FLAGDEFAULT_js_joint_iteration: bool = true;

pub static FLAGDEFAULT_js_joint_iteration_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_joint_iteration);

pub const FLAGDEFAULT_js_pr_3883: bool = true;

pub static FLAGDEFAULT_js_pr_3883_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_js_pr_3883);

pub const FLAGDEFAULT_sparkplug_plus: bool = true;

pub static FLAGDEFAULT_sparkplug_plus_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sparkplug_plus);

pub const FLAGDEFAULT_wasm_legacy_eh: bool = true;

pub static FLAGDEFAULT_wasm_legacy_eh_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_legacy_eh);

// Non-feature flags for WebAssembly.

pub const FLAGDEFAULT_wasm_generic_wrapper: bool = true;

pub static FLAGDEFAULT_wasm_generic_wrapper_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_generic_wrapper);

pub const FLAGDEFAULT_wasm_unsafe_fast_api_wrapper: bool = false;

pub static FLAGDEFAULT_wasm_unsafe_fast_api_wrapper_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_unsafe_fast_api_wrapper);

pub const FLAGDEFAULT_wasm_num_compilation_tasks: i32 = 128;

pub static FLAGDEFAULT_wasm_num_compilation_tasks_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_num_compilation_tasks);

pub const FLAGDEFAULT_trace_wasm_native_heap: bool = false;

pub static FLAGDEFAULT_trace_wasm_native_heap_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_native_heap);

impl FlagValues {
    pub const trace_wasm_native_heap: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_wasm_offheap_memory: bool = false;

pub static FLAGDEFAULT_trace_wasm_offheap_memory_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_offheap_memory);

pub const FLAGDEFAULT_print_wasm_offheap_memory_size: bool = false;

pub static FLAGDEFAULT_print_wasm_offheap_memory_size_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_print_wasm_offheap_memory_size);

pub const FLAGDEFAULT_trace_wasm_serialization: bool = false;

pub static FLAGDEFAULT_trace_wasm_serialization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_serialization);

impl FlagValues {
    pub const trace_wasm_serialization: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_wasm_test_streaming: bool = false;

pub static FLAGDEFAULT_wasm_test_streaming_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_test_streaming);

pub const FLAGDEFAULT_wasm_native_module_cache: bool = true;

pub static FLAGDEFAULT_wasm_native_module_cache_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_native_module_cache);

/// The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
pub const FLAGDEFAULT_wasm_max_mem_pages: u32 = kMaxUInt32;

pub static FLAGDEFAULT_wasm_max_mem_pages_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_wasm_max_mem_pages);

pub const FLAGDEFAULT_wasm_max_table_size: u32 = kV8MaxWasmTableSize as u32;

pub static FLAGDEFAULT_wasm_max_table_size_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_wasm_max_table_size);

pub const FLAGDEFAULT_wasm_max_committed_code_mb: u32 = kMaxCommittedWasmCodeMB;

pub static FLAGDEFAULT_wasm_max_committed_code_mb_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_wasm_max_committed_code_mb);

pub const FLAGDEFAULT_wasm_max_code_space_size_mb: u32 = kDefaultMaxWasmCodeSpaceSizeMb;

pub static FLAGDEFAULT_wasm_max_code_space_size_mb_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_wasm_max_code_space_size_mb);

pub const FLAGDEFAULT_wasm_tier_up: bool = true;

pub static FLAGDEFAULT_wasm_tier_up_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_tier_up);

pub const FLAGDEFAULT_wasm_dynamic_tiering: bool = true;

pub static FLAGDEFAULT_wasm_dynamic_tiering_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_dynamic_tiering);

pub const FLAGDEFAULT_wasm_sync_tier_up: bool = false;

pub static FLAGDEFAULT_wasm_sync_tier_up_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_sync_tier_up);

pub const FLAGDEFAULT_wasm_tiering_budget: i32 = 13_000_000;

pub static FLAGDEFAULT_wasm_tiering_budget_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_wasm_tiering_budget);

pub const FLAGDEFAULT_wasm_wrapper_tiering_budget: i32 = kGenericWrapperBudget as i32;

pub static FLAGDEFAULT_wasm_wrapper_tiering_budget_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_wrapper_tiering_budget);

pub const FLAGDEFAULT_max_wasm_functions: i32 = kV8MaxWasmDefinedFunctions as i32;

pub static FLAGDEFAULT_max_wasm_functions_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_max_wasm_functions);

pub const FLAGDEFAULT_wasm_caching_threshold: i32 = 1_000;

pub static FLAGDEFAULT_wasm_caching_threshold_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_wasm_caching_threshold);

/// Note: wasm_caching_hard_threshold should always be larger than
/// wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
/// will be ignored.
pub const FLAGDEFAULT_wasm_caching_hard_threshold: i32 = 1_000_000;

pub static FLAGDEFAULT_wasm_caching_hard_threshold_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_caching_hard_threshold);

pub const FLAGDEFAULT_wasm_caching_timeout_ms: i32 = 2000;

pub static FLAGDEFAULT_wasm_caching_timeout_ms_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_wasm_caching_timeout_ms);

pub const FLAGDEFAULT_trace_wasm_compilation_times: bool = false;

pub static FLAGDEFAULT_trace_wasm_compilation_times_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_compilation_times);

pub const FLAGDEFAULT_wasm_tier_up_filter: i32 = -1;

pub static FLAGDEFAULT_wasm_tier_up_filter_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_wasm_tier_up_filter);

pub const FLAGDEFAULT_wasm_eager_tier_up_function: i32 = -1;

pub static FLAGDEFAULT_wasm_eager_tier_up_function_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_eager_tier_up_function);

pub const FLAGDEFAULT_trace_wasm_decoder: bool = false;

pub static FLAGDEFAULT_trace_wasm_decoder_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_decoder);

impl FlagValues {
    pub const trace_wasm_decoder: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_wasm_compiler: bool = false;

pub static FLAGDEFAULT_trace_wasm_compiler_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_compiler);

impl FlagValues {
    pub const trace_wasm_compiler: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_wasm_streaming: bool = false;

pub static FLAGDEFAULT_trace_wasm_streaming_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_streaming);

impl FlagValues {
    pub const trace_wasm_streaming: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_wasm_stack_switching: bool = false;

pub static FLAGDEFAULT_trace_wasm_stack_switching_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_stack_switching);

impl FlagValues {
    pub const trace_wasm_stack_switching: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_stress_wasm_stack_switching: bool = false;

pub static FLAGDEFAULT_stress_wasm_stack_switching_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_wasm_stack_switching);

pub const FLAGDEFAULT_wasm_stack_switching_stack_size: i32 = 984;

pub static FLAGDEFAULT_wasm_stack_switching_stack_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_stack_switching_stack_size);

pub const FLAGDEFAULT_wasm_stack_pool_capacity_mb: i32 = 500;

pub static FLAGDEFAULT_wasm_stack_pool_capacity_mb_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_stack_pool_capacity_mb);

pub const FLAGDEFAULT_liftoff: bool = true;

pub static FLAGDEFAULT_liftoff_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_liftoff);

pub const FLAGDEFAULT_liftoff_only: bool = false;

pub static FLAGDEFAULT_liftoff_only_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_liftoff_only);

pub const FLAGDEFAULT_enable_testing_opcode_in_wasm: bool = false;

pub static FLAGDEFAULT_enable_testing_opcode_in_wasm_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_testing_opcode_in_wasm);

impl FlagValues {
    pub const enable_testing_opcode_in_wasm: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_enable_testing_opcode_in_wasm_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::enable_testing_opcode_in_wasm);

pub const FLAGDEFAULT_trace_liftoff: bool = false;

pub static FLAGDEFAULT_trace_liftoff_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_liftoff);

impl FlagValues {
    pub const trace_liftoff: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_wasm_memory: bool = false;

pub static FLAGDEFAULT_trace_wasm_memory_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_memory);

pub const FLAGDEFAULT_trace_wasm_globals: bool = false;

pub static FLAGDEFAULT_trace_wasm_globals_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_globals);

/// Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
/// together with {liftoff} and {no_wasm_tier_up} to force some functions to be
/// compiled with TurboFan or for debug.
pub const FLAGDEFAULT_wasm_tier_mask_for_testing: i32 = 0;

pub static FLAGDEFAULT_wasm_tier_mask_for_testing_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_tier_mask_for_testing);

pub const FLAGDEFAULT_wasm_debug_mask_for_testing: i32 = 0;

pub static FLAGDEFAULT_wasm_debug_mask_for_testing_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_debug_mask_for_testing);

pub const FLAGDEFAULT_wasm_pgo_to_file: bool = false;

pub static FLAGDEFAULT_wasm_pgo_to_file_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_pgo_to_file);

pub const FLAGDEFAULT_wasm_pgo_from_file: bool = false;

pub static FLAGDEFAULT_wasm_pgo_from_file_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_pgo_from_file);

pub const FLAGDEFAULT_dump_wasm_module: bool = false;

pub static FLAGDEFAULT_dump_wasm_module_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_dump_wasm_module);

impl FlagValues {
    pub const dump_wasm_module: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FLAGDEFAULT_dump_wasm_module_path: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_wasm_fast_api: bool = false;

pub static FLAGDEFAULT_wasm_fast_api_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_fast_api);

pub const FLAGDEFAULT_wasm_assert_types: bool = false;

pub static FLAGDEFAULT_wasm_assert_types_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_assert_types);

pub const FLAGDEFAULT_wasm_deopt: bool = true;

pub static FLAGDEFAULT_wasm_deopt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_deopt);

/// Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
/// frames of the same function on the stack, many more deopts can happen.
pub const FLAGDEFAULT_wasm_deopts_per_function_limit: usize = 10;

pub static FLAGDEFAULT_wasm_deopts_per_function_limit_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_wasm_deopts_per_function_limit);

/// Unsafe additions to the GC proposal for performance experiments.
pub const FLAGDEFAULT_wasm_assume_ref_cast_succeeds: bool = false;

pub static FLAGDEFAULT_wasm_assume_ref_cast_succeeds_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_assume_ref_cast_succeeds);

pub const FLAGDEFAULT_wasm_ref_cast_nop: bool = false;

pub static FLAGDEFAULT_wasm_ref_cast_nop_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_ref_cast_nop);

pub const FLAGDEFAULT_wasm_skip_null_checks: bool = false;

pub static FLAGDEFAULT_wasm_skip_null_checks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_skip_null_checks);

pub const FLAGDEFAULT_wasm_skip_bounds_checks: bool = false;

pub static FLAGDEFAULT_wasm_skip_bounds_checks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_skip_bounds_checks);

/// Experimental variants of the Custom Descriptors prototype implementation.
pub const FLAGDEFAULT_wasm_js_interop: bool = false;

pub static FLAGDEFAULT_wasm_js_interop_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_js_interop);

pub const FLAGDEFAULT_wasm_custom_descriptors_permitted: bool = true;

pub static FLAGDEFAULT_wasm_custom_descriptors_permitted_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_custom_descriptors_permitted);

pub const FLAGDEFAULT_wasm_merged_descriptors: bool = false;

pub static FLAGDEFAULT_wasm_merged_descriptors_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_merged_descriptors);

pub const FLAGDEFAULT_wasm_opt: bool = true;

pub static FLAGDEFAULT_wasm_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_opt);

impl FlagValues {
    pub const wasm_opt: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub static FlagValues_wasm_opt_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::wasm_opt);

pub const FLAGDEFAULT_wasm_bounds_checks: bool = true;

pub static FLAGDEFAULT_wasm_bounds_checks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_bounds_checks);

pub const FLAGDEFAULT_wasm_stack_checks: bool = true;

pub static FLAGDEFAULT_wasm_stack_checks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_stack_checks);

pub const FLAGDEFAULT_wasm_enforce_bounds_checks: bool = false;

pub static FLAGDEFAULT_wasm_enforce_bounds_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_enforce_bounds_checks);

/// The Arm architecture does not specify the results in memory of
/// partially-in-bound writes, which does not align with the wasm spec. This
/// affects when trap handlers can be used for OOB detection; however, Mac
/// systems with Apple silicon currently do provide trapping behaviour for
/// partially-out-of-bound writes, so we assume we can rely on that on MacOS,
/// since doing so provides better performance for writes.
pub const FLAGDEFAULT_wasm_partial_oob_writes_are_noops: bool = true;

pub static FLAGDEFAULT_wasm_partial_oob_writes_are_noops_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_partial_oob_writes_are_noops);

pub const FLAGDEFAULT_wasm_math_intrinsics: bool = true;

pub static FLAGDEFAULT_wasm_math_intrinsics_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_math_intrinsics);

pub const FLAGDEFAULT_wasm_inlining: bool = true;

pub static FLAGDEFAULT_wasm_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_inlining);

pub const FLAGDEFAULT_wasm_inlining_budget: usize = 5000;

pub static FLAGDEFAULT_wasm_inlining_budget_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_wasm_inlining_budget);

pub const FLAGDEFAULT_wasm_inlining_max_size: usize = 500;

pub static FLAGDEFAULT_wasm_inlining_max_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_wasm_inlining_max_size);

pub const FLAGDEFAULT_wasm_inlining_factor: usize = 3;

pub static FLAGDEFAULT_wasm_inlining_factor_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_wasm_inlining_factor);

pub const FLAGDEFAULT_wasm_inlining_min_budget: usize = 50;

pub static FLAGDEFAULT_wasm_inlining_min_budget_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_wasm_inlining_min_budget);

pub const FLAGDEFAULT_wasm_inlining_ignore_call_counts: bool = false;

pub static FLAGDEFAULT_wasm_inlining_ignore_call_counts_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_inlining_ignore_call_counts);

pub const FLAGDEFAULT_trace_wasm_inlining: bool = false;

pub static FLAGDEFAULT_trace_wasm_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_inlining);

pub const FLAGDEFAULT_trace_wasm_typer: bool = false;

pub static FLAGDEFAULT_trace_wasm_typer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_typer);

pub const FLAGDEFAULT_trace_wasm_simd_shuffle: bool = false;

pub static FLAGDEFAULT_trace_wasm_simd_shuffle_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_simd_shuffle);

pub const FLAGDEFAULT_wasm_inlining_call_indirect: bool = true;

pub static FLAGDEFAULT_wasm_inlining_call_indirect_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_inlining_call_indirect);

pub const FLAGDEFAULT_wasm_bulkmem_inlining: bool = true;

pub static FLAGDEFAULT_wasm_bulkmem_inlining_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_bulkmem_inlining);

pub const FLAGDEFAULT_wasm_loop_unrolling: bool = true;

pub static FLAGDEFAULT_wasm_loop_unrolling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_loop_unrolling);

pub const FLAGDEFAULT_wasm_random_rescheduling: bool = false;

pub static FLAGDEFAULT_wasm_random_rescheduling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_random_rescheduling);

pub const FLAGDEFAULT_wasm_loop_peeling: bool = true;

pub static FLAGDEFAULT_wasm_loop_peeling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_loop_peeling);

pub const FLAGDEFAULT_wasm_loop_peeling_max_size: usize = 1000;

pub static FLAGDEFAULT_wasm_loop_peeling_max_size_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_wasm_loop_peeling_max_size);

pub const FLAGDEFAULT_trace_wasm_loop_peeling: bool = false;

pub static FLAGDEFAULT_trace_wasm_loop_peeling_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_loop_peeling);

pub const FLAGDEFAULT_wasm_fuzzer_gen_test: bool = false;

pub static FLAGDEFAULT_wasm_fuzzer_gen_test_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_fuzzer_gen_test);

pub const FLAGDEFAULT_print_wasm_code: bool = false;

pub static FLAGDEFAULT_print_wasm_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_wasm_code);

pub const FLAGDEFAULT_print_wasm_code_function_index: i32 = -1;

pub static FLAGDEFAULT_print_wasm_code_function_index_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_print_wasm_code_function_index);

pub const FLAGDEFAULT_print_wasm_stub_code: bool = false;

pub static FLAGDEFAULT_print_wasm_stub_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_wasm_stub_code);

pub const FLAGDEFAULT_wasm_lazy_compilation: bool = true;

pub static FLAGDEFAULT_wasm_lazy_compilation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_lazy_compilation);

pub const FLAGDEFAULT_trace_wasm_lazy_compilation: bool = false;

pub static FLAGDEFAULT_trace_wasm_lazy_compilation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_lazy_compilation);

impl FlagValues {
    pub const trace_wasm_lazy_compilation: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_wasm_code_gc: bool = true;

pub static FLAGDEFAULT_wasm_code_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_code_gc);

pub const FLAGDEFAULT_trace_wasm_code_gc: bool = false;

pub static FLAGDEFAULT_trace_wasm_code_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_code_gc);

pub const FLAGDEFAULT_stress_wasm_code_gc: bool = false;

pub static FLAGDEFAULT_stress_wasm_code_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_wasm_code_gc);

pub const FLAGDEFAULT_wasm_max_initial_code_space_reservation: i32 = 0;

pub static FLAGDEFAULT_wasm_max_initial_code_space_reservation_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_max_initial_code_space_reservation);

pub const FLAGDEFAULT_stress_wasm_memory_moving: bool = false;

pub static FLAGDEFAULT_stress_wasm_memory_moving_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_wasm_memory_moving);

pub const FLAGDEFAULT_flush_liftoff_code: bool = true;

pub static FLAGDEFAULT_flush_liftoff_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_flush_liftoff_code);

pub const FLAGDEFAULT_stress_branch_hinting: bool = false;

pub static FLAGDEFAULT_stress_branch_hinting_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_branch_hinting);

pub const FLAGDEFAULT_wasm_max_module_size: usize = kV8MaxWasmModuleSize;

pub static FLAGDEFAULT_wasm_max_module_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_wasm_max_module_size);

pub const FLAGDEFAULT_wasm_disassembly_max_mb: usize = 1000;

pub static FLAGDEFAULT_wasm_disassembly_max_mb_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_wasm_disassembly_max_mb);

pub const FLAGDEFAULT_wasm_capi_thread_pool_size: i32 = 0;

pub static FLAGDEFAULT_wasm_capi_thread_pool_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_wasm_capi_thread_pool_size);

pub const FLAGDEFAULT_trace_wasm: bool = false;

pub static FLAGDEFAULT_trace_wasm_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm);

/// wasm instance management
pub const FLAGDEFAULT_trace_wasm_instances: bool = false;

pub static FLAGDEFAULT_trace_wasm_instances_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_instances);

impl FlagValues {
    pub const trace_wasm_instances: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

// Flags for WASM SIMD256 revectorize

pub const FLAGDEFAULT_trace_wasm_revectorize: bool = false;

pub static FLAGDEFAULT_trace_wasm_revectorize_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_wasm_revectorize);

pub const FLAGDEFAULT_wasm_memory64_trap_handling: bool = true;

pub static FLAGDEFAULT_wasm_memory64_trap_handling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_memory64_trap_handling);

pub const FLAGDEFAULT_wasm_jitless: bool = false;

pub static FLAGDEFAULT_wasm_jitless_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_jitless);

impl FlagValues {
    pub const wasm_jitless: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_wasm_jitless_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::wasm_jitless);

pub const FLAGDEFAULT_wasm_jitless_if_available_for_testing: bool = false;

pub static FLAGDEFAULT_wasm_jitless_if_available_for_testing_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_jitless_if_available_for_testing);

pub const FLAGDEFAULT_drumbrake_exnref: bool = false;

pub static FLAGDEFAULT_drumbrake_exnref_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_drumbrake_exnref);

pub const FLAGDEFAULT_wasm_allow_mixed_eh_for_testing: bool = false;

pub static FLAGDEFAULT_wasm_allow_mixed_eh_for_testing_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_allow_mixed_eh_for_testing);

pub const FLAGDEFAULT_wasm_code_coverage: bool = false;

pub static FLAGDEFAULT_wasm_code_coverage_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_wasm_code_coverage);

pub const FLAGDEFAULT_trace_wasm_compilation_hints: bool = false;

pub static FLAGDEFAULT_trace_wasm_compilation_hints_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_compilation_hints);

pub const FLAGDEFAULT_wasm_generate_compilation_hints: bool = false;

pub static FLAGDEFAULT_wasm_generate_compilation_hints_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_wasm_generate_compilation_hints);

pub const FLAGDEFAULT_trace_wasm_generate_compilation_hints: bool = false;

pub static FLAGDEFAULT_trace_wasm_generate_compilation_hints_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_wasm_generate_compilation_hints);

pub const FLAGDEFAULT_stress_sampling_allocation_profiler: i32 = 0;

pub static FLAGDEFAULT_stress_sampling_allocation_profiler_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_stress_sampling_allocation_profiler);

/// Garbage collections flags.
pub const FLAGDEFAULT_lazy_new_space_shrinking: bool = false;

pub static FLAGDEFAULT_lazy_new_space_shrinking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_lazy_new_space_shrinking);

pub const FLAGDEFAULT_min_semi_space_size: usize = 0;

pub static FLAGDEFAULT_min_semi_space_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_min_semi_space_size);

pub const FLAGDEFAULT_max_semi_space_size: usize = 0;

pub static FLAGDEFAULT_max_semi_space_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_max_semi_space_size);

pub const FLAGDEFAULT_semi_space_growth_factor: i32 = 2;

pub static FLAGDEFAULT_semi_space_growth_factor_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_semi_space_growth_factor);

pub const FLAGDEFAULT_max_old_space_size: usize = 0;

pub static FLAGDEFAULT_max_old_space_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_max_old_space_size);

pub const FLAGDEFAULT_max_heap_size: usize = 0;

pub static FLAGDEFAULT_max_heap_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_max_heap_size);

pub const FLAGDEFAULT_initial_heap_size: usize = 0;

pub static FLAGDEFAULT_initial_heap_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_initial_heap_size);

pub const FLAGDEFAULT_initial_old_space_size: usize = 0;

pub static FLAGDEFAULT_initial_old_space_size_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_initial_old_space_size);

pub const FLAGDEFAULT_preconfigured_old_space_size: usize = 32;

pub static FLAGDEFAULT_preconfigured_old_space_size_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_preconfigured_old_space_size);

pub const FLAGDEFAULT_gc_global: bool = false;

pub static FLAGDEFAULT_gc_global_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_gc_global);

/// TODO(12950): The next three flags only have an effect if
/// V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
/// config. That currently breaks Node's parallel/test-domain-error-types test
/// though.
pub const FLAGDEFAULT_random_gc_interval: i32 = 0;

pub static FLAGDEFAULT_random_gc_interval_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_random_gc_interval);

pub const FLAGDEFAULT_gc_interval: i32 = -1;

pub static FLAGDEFAULT_gc_interval_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_gc_interval);

pub const FLAGDEFAULT_cppgc_random_gc_interval: i32 = 0;

pub static FLAGDEFAULT_cppgc_random_gc_interval_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_cppgc_random_gc_interval);

pub const FLAGDEFAULT_dispatch_table_gc_interval: i32 = -1;

pub static FLAGDEFAULT_dispatch_table_gc_interval_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_dispatch_table_gc_interval);

pub const FLAGDEFAULT_retain_maps_for_n_gc: i32 = 2;

pub static FLAGDEFAULT_retain_maps_for_n_gc_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_retain_maps_for_n_gc);

pub const FLAGDEFAULT_trace_gc: bool = false;

pub static FLAGDEFAULT_trace_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc);

pub const FLAGDEFAULT_trace_gc_nvp: bool = false;

pub static FLAGDEFAULT_trace_gc_nvp_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc_nvp);

pub const FLAGDEFAULT_trace_gc_ignore_scavenger: bool = false;

pub static FLAGDEFAULT_trace_gc_ignore_scavenger_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_gc_ignore_scavenger);

pub const FLAGDEFAULT_trace_memory_reducer: bool = false;

pub static FLAGDEFAULT_trace_memory_reducer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_memory_reducer);

pub const FLAGDEFAULT_trace_gc_verbose: bool = false;

pub static FLAGDEFAULT_trace_gc_verbose_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc_verbose);

pub const FLAGDEFAULT_trace_gc_freelists: bool = false;

pub static FLAGDEFAULT_trace_gc_freelists_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc_freelists);

pub const FLAGDEFAULT_trace_gc_freelists_verbose: bool = false;

pub static FLAGDEFAULT_trace_gc_freelists_verbose_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_gc_freelists_verbose);

pub const FLAGDEFAULT_trace_gc_heap_layout: bool = false;

pub static FLAGDEFAULT_trace_gc_heap_layout_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc_heap_layout);

pub const FLAGDEFAULT_trace_gc_heap_layout_ignore_minor_gc: bool = true;

pub static FLAGDEFAULT_trace_gc_heap_layout_ignore_minor_gc_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_gc_heap_layout_ignore_minor_gc);

pub const FLAGDEFAULT_trace_evacuation_candidates: bool = false;

pub static FLAGDEFAULT_trace_evacuation_candidates_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_evacuation_candidates);

pub const FLAGDEFAULT_trace_pending_allocations: bool = false;

pub static FLAGDEFAULT_trace_pending_allocations_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_pending_allocations);

pub const FLAGDEFAULT_trace_allocation_stack_interval: i32 = -1;

pub static FLAGDEFAULT_trace_allocation_stack_interval_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_trace_allocation_stack_interval);

pub const FLAGDEFAULT_trace_duplicate_threshold_kb: i32 = 0;

pub static FLAGDEFAULT_trace_duplicate_threshold_kb_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_trace_duplicate_threshold_kb);

pub const FLAGDEFAULT_trace_fragmentation: bool = false;

pub static FLAGDEFAULT_trace_fragmentation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_fragmentation);

pub const FLAGDEFAULT_trace_fragmentation_verbose: bool = false;

pub static FLAGDEFAULT_trace_fragmentation_verbose_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_fragmentation_verbose);

pub const FLAGDEFAULT_minor_ms_trace_fragmentation: bool = false;

pub static FLAGDEFAULT_minor_ms_trace_fragmentation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_minor_ms_trace_fragmentation);

pub const FLAGDEFAULT_trace_evacuation: bool = false;

pub static FLAGDEFAULT_trace_evacuation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_evacuation);

pub const FLAGDEFAULT_trace_mutator_utilization: bool = false;

pub static FLAGDEFAULT_trace_mutator_utilization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_mutator_utilization);

pub const FLAGDEFAULT_incremental_marking: bool = true;

pub static FLAGDEFAULT_incremental_marking_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_incremental_marking);

pub const FLAGDEFAULT_incremental_marking_task: bool = true;

pub static FLAGDEFAULT_incremental_marking_task_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_incremental_marking_task);

pub const FLAGDEFAULT_incremental_marking_soft_trigger: i32 = 0;

pub static FLAGDEFAULT_incremental_marking_soft_trigger_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_incremental_marking_soft_trigger);

pub const FLAGDEFAULT_incremental_marking_hard_trigger: i32 = 0;

pub static FLAGDEFAULT_incremental_marking_hard_trigger_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_incremental_marking_hard_trigger);

pub const FLAGDEFAULT_incremental_marking_unified_schedule: bool = false;

pub static FLAGDEFAULT_incremental_marking_unified_schedule_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_incremental_marking_unified_schedule);

pub const FLAGDEFAULT_trace_unmapper: bool = false;

pub static FLAGDEFAULT_trace_unmapper_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_unmapper);

pub const FLAGDEFAULT_parallel_scavenge: bool = true;

pub static FLAGDEFAULT_parallel_scavenge_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parallel_scavenge);

pub const FLAGDEFAULT_minor_gc_task: bool = true;

pub static FLAGDEFAULT_minor_gc_task_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_minor_gc_task);

pub const FLAGDEFAULT_minor_gc_task_trigger: u32 = 80;

pub static FLAGDEFAULT_minor_gc_task_trigger_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_minor_gc_task_trigger);

pub const FLAGDEFAULT_minor_gc_task_with_lower_priority: bool = true;

pub static FLAGDEFAULT_minor_gc_task_with_lower_priority_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_minor_gc_task_with_lower_priority);

pub const FLAGDEFAULT_trace_parallel_scavenge: bool = false;

pub static FLAGDEFAULT_trace_parallel_scavenge_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_parallel_scavenge);

pub const FLAGDEFAULT_cppgc_young_generation: bool = false;

pub static FLAGDEFAULT_cppgc_young_generation_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_cppgc_young_generation);

pub const FLAGDEFAULT_optimize_gc_for_battery: bool = false;

pub static FLAGDEFAULT_optimize_gc_for_battery_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_optimize_gc_for_battery);

pub const FLAGDEFAULT_concurrent_marking: bool = true;

pub static FLAGDEFAULT_concurrent_marking_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_concurrent_marking);

pub const FLAGDEFAULT_concurrent_marking_max_worker_num: u32 = 7;

pub static FLAGDEFAULT_concurrent_marking_max_worker_num_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_concurrent_marking_max_worker_num);

pub const FLAGDEFAULT_concurrent_array_buffer_sweeping: bool = true;

pub static FLAGDEFAULT_concurrent_array_buffer_sweeping_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_array_buffer_sweeping);

pub const FLAGDEFAULT_stress_concurrent_allocation: bool = false;

pub static FLAGDEFAULT_stress_concurrent_allocation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_concurrent_allocation);

pub const FLAGDEFAULT_parallel_marking: bool = true;

pub static FLAGDEFAULT_parallel_marking_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parallel_marking);

pub const FLAGDEFAULT_ephemeron_fixpoint_iterations: i32 = 10;

pub static FLAGDEFAULT_ephemeron_fixpoint_iterations_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_ephemeron_fixpoint_iterations);

pub const FLAGDEFAULT_trace_concurrent_marking: bool = false;

pub static FLAGDEFAULT_trace_concurrent_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_concurrent_marking);

pub const FLAGDEFAULT_concurrent_sweeping: bool = true;

pub static FLAGDEFAULT_concurrent_sweeping_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_concurrent_sweeping);

pub const FLAGDEFAULT_parallel_compaction: bool = true;

pub static FLAGDEFAULT_parallel_compaction_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parallel_compaction);

pub const FLAGDEFAULT_parallel_pointer_update: bool = true;

pub static FLAGDEFAULT_parallel_pointer_update_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parallel_pointer_update);

pub const FLAGDEFAULT_parallel_gc_clearing: bool = true;

pub static FLAGDEFAULT_parallel_gc_clearing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parallel_gc_clearing);

pub const FLAGDEFAULT_detect_ineffective_gcs_near_heap_limit: bool = true;

pub static FLAGDEFAULT_detect_ineffective_gcs_near_heap_limit_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_detect_ineffective_gcs_near_heap_limit);

pub const FLAGDEFAULT_enforce_global_heap_limit: bool = false;

pub static FLAGDEFAULT_enforce_global_heap_limit_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enforce_global_heap_limit);

/// Since the maximum v8_limit is 4Gb, this aligns with
/// ArrayBuffer::kMaxByteLength.
pub const FLAGDEFAULT_maximum_global_heap_limit_factor: i32 = 8;

pub static FLAGDEFAULT_maximum_global_heap_limit_factor_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_maximum_global_heap_limit_factor);

pub const FLAGDEFAULT_ineffective_gc_size_threshold: f64 = 0.95;

pub static FLAGDEFAULT_ineffective_gc_size_threshold_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_ineffective_gc_size_threshold);

pub const FLAGDEFAULT_ineffective_gc_mutator_utilization_threshold: f64 = 0.4;

pub static FLAGDEFAULT_ineffective_gc_mutator_utilization_threshold_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_ineffective_gc_mutator_utilization_threshold);

pub const FLAGDEFAULT_trace_incremental_marking: bool = false;

pub static FLAGDEFAULT_trace_incremental_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_incremental_marking);

pub const FLAGDEFAULT_print_gc_clearing_dependency_graph: bool = false;

pub static FLAGDEFAULT_print_gc_clearing_dependency_graph_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_print_gc_clearing_dependency_graph);

pub const FLAGDEFAULT_trace_stress_marking: bool = false;

pub static FLAGDEFAULT_trace_stress_marking_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_stress_marking);

pub const FLAGDEFAULT_trace_stress_scavenge: bool = false;

pub static FLAGDEFAULT_trace_stress_scavenge_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_stress_scavenge);

pub const FLAGDEFAULT_track_gc_object_stats: bool = false;

pub static FLAGDEFAULT_track_gc_object_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_track_gc_object_stats);

pub const FLAGDEFAULT_trace_gc_object_stats: bool = false;

pub static FLAGDEFAULT_trace_gc_object_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_gc_object_stats);

pub const FLAGDEFAULT_trace_zone_stats: bool = false;

pub static FLAGDEFAULT_trace_zone_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_zone_stats);

pub const FLAGDEFAULT_zone_stats_tolerance: usize = (1 * MB) as usize;

pub static FLAGDEFAULT_zone_stats_tolerance_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_zone_stats_tolerance);

pub const FLAGDEFAULT_trace_zone_type_stats: bool = false;

pub static FLAGDEFAULT_trace_zone_type_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_zone_type_stats);

pub const FLAGDEFAULT_trace_backing_store: bool = false;

pub static FLAGDEFAULT_trace_backing_store_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_backing_store);

impl FlagValues {
    pub const trace_backing_store: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_gc_stats: i32 = 0;

pub static FLAGDEFAULT_gc_stats_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_gc_stats);

pub const FLAGDEFAULT_trace_gc_object_stats_all_objects: bool = false;

pub static FLAGDEFAULT_trace_gc_object_stats_all_objects_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_gc_object_stats_all_objects);

pub const FLAGDEFAULT_track_detached_contexts: bool = true;

pub static FLAGDEFAULT_track_detached_contexts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_track_detached_contexts);

pub const FLAGDEFAULT_trace_detached_contexts: bool = false;

pub static FLAGDEFAULT_trace_detached_contexts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_detached_contexts);

pub const FLAGDEFAULT_verify_heap: bool = false;

pub static FLAGDEFAULT_verify_heap_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_heap);

impl FlagValues {
    pub const verify_heap: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_verify_write_barriers: bool = false;

pub static FLAGDEFAULT_verify_write_barriers_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_write_barriers);

impl FlagValues {
    pub const verify_write_barriers: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_safepoint_bump_qos_class: bool = true;

pub static FLAGDEFAULT_safepoint_bump_qos_class_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_safepoint_bump_qos_class);

pub const FLAGDEFAULT_freeze_forces_marking_finalization: bool = false;

pub static FLAGDEFAULT_freeze_forces_marking_finalization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_freeze_forces_marking_finalization);

pub const FLAGDEFAULT_move_object_start: bool = true;

pub static FLAGDEFAULT_move_object_start_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_move_object_start);

pub const FLAGDEFAULT_memory_reducer: bool = true;

pub static FLAGDEFAULT_memory_reducer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_memory_reducer);

pub const FLAGDEFAULT_memory_reducer_for_small_heaps: bool = true;

pub static FLAGDEFAULT_memory_reducer_for_small_heaps_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_memory_reducer_for_small_heaps);

pub const FLAGDEFAULT_memory_reducer_gc_count: u32 = 2;

pub static FLAGDEFAULT_memory_reducer_gc_count_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_memory_reducer_gc_count);

pub const FLAGDEFAULT_memory_reducer_delay_ms: u32 = 8_000;

pub static FLAGDEFAULT_memory_reducer_delay_ms_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_memory_reducer_delay_ms);

pub const FLAGDEFAULT_gc_memory_reducer_start_delay_ms: u32 = 30_000;

pub static FLAGDEFAULT_gc_memory_reducer_start_delay_ms_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_gc_memory_reducer_start_delay_ms);

pub const FLAGDEFAULT_memory_reducer_limit_based: bool = false;

pub static FLAGDEFAULT_memory_reducer_limit_based_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_memory_reducer_limit_based);

pub const FLAGDEFAULT_external_memory_max_growing_factor: f64 = 1.1;

pub static FLAGDEFAULT_external_memory_max_growing_factor_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_external_memory_max_growing_factor);

pub const FLAGDEFAULT_external_memory_max_reasonable_size: i32 = 32;

pub static FLAGDEFAULT_external_memory_max_reasonable_size_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_external_memory_max_reasonable_size);

pub const FLAGDEFAULT_sqrt_allocation_limits: bool = true;

pub static FLAGDEFAULT_sqrt_allocation_limits_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits);

pub const FLAGDEFAULT_sqrt_allocation_limits_factor: i32 = 80;

pub static FLAGDEFAULT_sqrt_allocation_limits_factor_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits_factor);

pub const FLAGDEFAULT_sqrt_allocation_limits_slow_factor: i32 = 80;

pub static FLAGDEFAULT_sqrt_allocation_limits_slow_factor_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits_slow_factor);

pub const FLAGDEFAULT_sqrt_allocation_limits_minimal_factor: i32 = 20;

pub static FLAGDEFAULT_sqrt_allocation_limits_minimal_factor_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits_minimal_factor);

pub const FLAGDEFAULT_sqrt_allocation_limits_min_growing_factor: f64 = 1.1;

pub static FLAGDEFAULT_sqrt_allocation_limits_min_growing_factor_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits_min_growing_factor);

pub const FLAGDEFAULT_sqrt_allocation_limits_max_growing_factor: f64 = 4.0;

pub static FLAGDEFAULT_sqrt_allocation_limits_max_growing_factor_: rt::Const<f64> =
    rt::Const::new(FLAGDEFAULT_sqrt_allocation_limits_max_growing_factor);

pub const FLAGDEFAULT_gc_speed_uses_counters: bool = false;

pub static FLAGDEFAULT_gc_speed_uses_counters_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_gc_speed_uses_counters);

pub const FLAGDEFAULT_heap_growing_percent: i32 = 0;

pub static FLAGDEFAULT_heap_growing_percent_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_heap_growing_percent);

pub const FLAGDEFAULT_v8_os_page_size: i32 = 0;

pub static FLAGDEFAULT_v8_os_page_size_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_v8_os_page_size);

pub const FLAGDEFAULT_allocation_buffer_parking: bool = true;

pub static FLAGDEFAULT_allocation_buffer_parking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_allocation_buffer_parking);

pub const FLAGDEFAULT_compact: bool = true;

pub static FLAGDEFAULT_compact_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_compact);

pub const FLAGDEFAULT_compact_code_space: bool = true;

pub static FLAGDEFAULT_compact_code_space_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_compact_code_space);

pub const FLAGDEFAULT_compact_on_every_full_gc: bool = false;

pub static FLAGDEFAULT_compact_on_every_full_gc_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_compact_on_every_full_gc);

pub const FLAGDEFAULT_compaction_on_regular_gcs: bool = true;

pub static FLAGDEFAULT_compaction_on_regular_gcs_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_compaction_on_regular_gcs);

pub const FLAGDEFAULT_compact_with_stack: bool = true;

pub static FLAGDEFAULT_compact_with_stack_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_compact_with_stack);

pub const FLAGDEFAULT_compaction_max_evacuated_bytes_mb: i32 = 4;

pub static FLAGDEFAULT_compaction_max_evacuated_bytes_mb_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_compaction_max_evacuated_bytes_mb);

pub const FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_reduce_memory: i32 = 12;

pub static FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_reduce_memory_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_reduce_memory);

pub const FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_optimize_memory: i32 = 6;

pub static FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_optimize_memory_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_compaction_max_evacuated_bytes_mb_for_optimize_memory);

pub const FLAGDEFAULT_compaction_target_fragmentation_percent_for_reduce_memory: i32 = 20;

pub static FLAGDEFAULT_compaction_target_fragmentation_percent_for_reduce_memory_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_compaction_target_fragmentation_percent_for_reduce_memory);

pub const FLAGDEFAULT_compaction_target_fragmentation_percent_for_optimize_memory: i32 = 20;

pub static FLAGDEFAULT_compaction_target_fragmentation_percent_for_optimize_memory_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_compaction_target_fragmentation_percent_for_optimize_memory);

pub const FLAGDEFAULT_shortcut_strings_with_stack: bool = true;

pub static FLAGDEFAULT_shortcut_strings_with_stack_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_shortcut_strings_with_stack);

pub const FLAGDEFAULT_stress_compaction: bool = false;

pub static FLAGDEFAULT_stress_compaction_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_compaction);

pub const FLAGDEFAULT_resize_large_object: bool = true;

pub static FLAGDEFAULT_resize_large_object_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_resize_large_object);

pub const FLAGDEFAULT_stress_compaction_random: bool = false;

pub static FLAGDEFAULT_stress_compaction_random_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_compaction_random);

pub const FLAGDEFAULT_stress_descriptor_array_trimming: bool = false;

pub static FLAGDEFAULT_stress_descriptor_array_trimming_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_descriptor_array_trimming);

pub const FLAGDEFAULT_flush_baseline_code: bool = false;

pub static FLAGDEFAULT_flush_baseline_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_flush_baseline_code);

pub const FLAGDEFAULT_flush_bytecode: bool = true;

pub static FLAGDEFAULT_flush_bytecode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_flush_bytecode);

pub const FLAGDEFAULT_bytecode_old_time: i32 = 180;

pub static FLAGDEFAULT_bytecode_old_time_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_bytecode_old_time);

pub const FLAGDEFAULT_stress_flush_code: bool = false;

pub static FLAGDEFAULT_stress_flush_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stress_flush_code);

pub const FLAGDEFAULT_trace_flush_code: bool = false;

pub static FLAGDEFAULT_trace_flush_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_flush_code);

pub const FLAGDEFAULT_use_marking_progress_bar: bool = true;

pub static FLAGDEFAULT_use_marking_progress_bar_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_use_marking_progress_bar);

pub const FLAGDEFAULT_fixed_margin_for_input_handling: i32 = 32;

pub static FLAGDEFAULT_fixed_margin_for_input_handling_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_fixed_margin_for_input_handling);

pub const FLAGDEFAULT_optimize_for_input_handling: bool = true;

pub static FLAGDEFAULT_optimize_for_input_handling_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_optimize_for_input_handling);

pub const FLAGDEFAULT_stress_per_context_marking_worklist: bool = false;

pub static FLAGDEFAULT_stress_per_context_marking_worklist_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_per_context_marking_worklist);

pub const FLAGDEFAULT_stress_incremental_marking: bool = false;

pub static FLAGDEFAULT_stress_incremental_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_incremental_marking);

pub const FLAGDEFAULT_memory_pool: bool = true;

pub static FLAGDEFAULT_memory_pool_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_memory_pool);

pub const FLAGDEFAULT_memory_pool_share_memory_on_teardown: bool = true;

pub static FLAGDEFAULT_memory_pool_share_memory_on_teardown_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_memory_pool_share_memory_on_teardown);

pub const FLAGDEFAULT_memory_pool_release_on_malloc_failures: bool = false;

pub static FLAGDEFAULT_memory_pool_release_on_malloc_failures_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_memory_pool_release_on_malloc_failures);

pub const FLAGDEFAULT_memory_pool_timeout: usize = 8;

pub static FLAGDEFAULT_memory_pool_timeout_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_memory_pool_timeout);

pub const FLAGDEFAULT_large_page_pool: bool = true;

pub static FLAGDEFAULT_large_page_pool_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_large_page_pool);

pub const FLAGDEFAULT_max_large_page_pool_size: usize = 32;

pub static FLAGDEFAULT_max_large_page_pool_size_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_max_large_page_pool_size);

pub const FLAGDEFAULT_managed_zone_memory: bool = false;

pub static FLAGDEFAULT_managed_zone_memory_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_managed_zone_memory);

pub const FLAGDEFAULT_managed_zone_memory_for_isolate_independent_memory: bool = false;

pub static FLAGDEFAULT_managed_zone_memory_for_isolate_independent_memory_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_managed_zone_memory_for_isolate_independent_memory);

pub const FLAGDEFAULT_fuzzer_gc_analysis: bool = false;

pub static FLAGDEFAULT_fuzzer_gc_analysis_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_fuzzer_gc_analysis);

pub const FLAGDEFAULT_stress_marking: u32 = 0;

pub static FLAGDEFAULT_stress_marking_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_stress_marking);

pub const FLAGDEFAULT_stress_scavenge: u32 = 0;

pub static FLAGDEFAULT_stress_scavenge_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_stress_scavenge);

pub const FLAGDEFAULT_reclaim_unmodified_wrappers: bool = true;

pub static FLAGDEFAULT_reclaim_unmodified_wrappers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_reclaim_unmodified_wrappers);

pub const FLAGDEFAULT_parallel_reclaim_unmodified_wrappers: bool = true;

pub static FLAGDEFAULT_parallel_reclaim_unmodified_wrappers_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_parallel_reclaim_unmodified_wrappers);

pub const FLAGDEFAULT_concurrent_marking_high_priority_threads: bool = false;

pub static FLAGDEFAULT_concurrent_marking_high_priority_threads_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_marking_high_priority_threads);

pub const FLAGDEFAULT_disable_abortjs: bool = false;

pub static FLAGDEFAULT_disable_abortjs_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_disable_abortjs);

pub const FLAGDEFAULT_randomize_all_allocations: bool = false;

pub static FLAGDEFAULT_randomize_all_allocations_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_randomize_all_allocations);

pub const FLAGDEFAULT_manual_evacuation_candidates_selection: bool = false;

pub static FLAGDEFAULT_manual_evacuation_candidates_selection_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_manual_evacuation_candidates_selection);

pub const FLAGDEFAULT_clear_free_memory: bool = false;

pub static FLAGDEFAULT_clear_free_memory_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_clear_free_memory);

pub const FLAGDEFAULT_idle_gc_on_context_disposal: bool = true;

pub static FLAGDEFAULT_idle_gc_on_context_disposal_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_idle_gc_on_context_disposal);

pub const FLAGDEFAULT_trace_context_disposal: bool = false;

pub static FLAGDEFAULT_trace_context_disposal_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_context_disposal);

/// v8::CppHeap flags that allow fine-grained control of how C++ memory is
/// reclaimed in the garbage collector.
pub const FLAGDEFAULT_cppheap_incremental_marking: bool = false;

pub static FLAGDEFAULT_cppheap_incremental_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_cppheap_incremental_marking);

pub const FLAGDEFAULT_cppheap_concurrent_marking: bool = false;

pub static FLAGDEFAULT_cppheap_concurrent_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_cppheap_concurrent_marking);

pub const FLAGDEFAULT_memory_balancer: bool = false;

pub static FLAGDEFAULT_memory_balancer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_memory_balancer);

pub const FLAGDEFAULT_memory_balancer_c_value: f64 = 3e-10;

pub static FLAGDEFAULT_memory_balancer_c_value_: rt::Const<f64> = rt::Const::new(FLAGDEFAULT_memory_balancer_c_value);

pub const FLAGDEFAULT_trace_memory_balancer: bool = false;

pub static FLAGDEFAULT_trace_memory_balancer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_memory_balancer);

pub const FLAGDEFAULT_debug_code: bool = false;

pub static FLAGDEFAULT_debug_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_debug_code);

impl FlagValues {
    pub const debug_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trap_on_abort: bool = true;

pub static FLAGDEFAULT_trap_on_abort_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trap_on_abort);

impl FlagValues {
    pub const trap_on_abort: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_slow_debug_code: bool = false;

pub static FLAGDEFAULT_slow_debug_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_slow_debug_code);

impl FlagValues {
    pub const slow_debug_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_code_comments: bool = false;

pub static FLAGDEFAULT_code_comments_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_code_comments);

impl FlagValues {
    pub const code_comments: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_enable_sse3: bool = true;

pub static FLAGDEFAULT_enable_sse3_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_sse3);

pub const FLAGDEFAULT_enable_ssse3: bool = true;

pub static FLAGDEFAULT_enable_ssse3_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_ssse3);

pub const FLAGDEFAULT_enable_sse4_1: bool = true;

pub static FLAGDEFAULT_enable_sse4_1_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_sse4_1);

pub const FLAGDEFAULT_enable_sse4_2: bool = true;

pub static FLAGDEFAULT_enable_sse4_2_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_sse4_2);

pub const FLAGDEFAULT_enable_sahf: bool = true;

pub static FLAGDEFAULT_enable_sahf_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_sahf);

pub const FLAGDEFAULT_enable_avx: bool = true;

pub static FLAGDEFAULT_enable_avx_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_avx);

pub const FLAGDEFAULT_enable_avx2: bool = true;

pub static FLAGDEFAULT_enable_avx2_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_avx2);

pub const FLAGDEFAULT_enable_avx_vnni: bool = true;

pub static FLAGDEFAULT_enable_avx_vnni_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_avx_vnni);

pub const FLAGDEFAULT_enable_avx_vnni_int8: bool = true;

pub static FLAGDEFAULT_enable_avx_vnni_int8_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_avx_vnni_int8);

pub const FLAGDEFAULT_enable_fma3: bool = true;

pub static FLAGDEFAULT_enable_fma3_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_fma3);

pub const FLAGDEFAULT_enable_f16c: bool = true;

pub static FLAGDEFAULT_enable_f16c_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_f16c);

pub const FLAGDEFAULT_enable_bmi1: bool = true;

pub static FLAGDEFAULT_enable_bmi1_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_bmi1);

pub const FLAGDEFAULT_enable_bmi2: bool = true;

pub static FLAGDEFAULT_enable_bmi2_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_bmi2);

pub const FLAGDEFAULT_enable_lzcnt: bool = true;

pub static FLAGDEFAULT_enable_lzcnt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_lzcnt);

pub const FLAGDEFAULT_enable_popcnt: bool = true;

pub static FLAGDEFAULT_enable_popcnt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_popcnt);

pub static FLAGDEFAULT_arm_arch: rt::Const<*const i8> = rt::Const::new(c"armv8".as_ptr());

pub const FLAGDEFAULT_force_long_branches: bool = false;

pub static FLAGDEFAULT_force_long_branches_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_force_long_branches);

pub static FLAGDEFAULT_mcpu: rt::Const<*const i8> = rt::Const::new(c"auto".as_ptr());

pub const FLAGDEFAULT_partial_constant_pool: bool = true;

pub static FLAGDEFAULT_partial_constant_pool_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_partial_constant_pool);

pub static FLAGDEFAULT_sim_arm64_optional_features: rt::Const<*const i8> = rt::Const::new(c"none".as_ptr());

pub const FLAGDEFAULT_sim_arm64_tbi: bool = true;

pub static FLAGDEFAULT_sim_arm64_tbi_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sim_arm64_tbi);

pub const FLAGDEFAULT_intel_jcc_erratum_mitigation: bool = true;

pub static FLAGDEFAULT_intel_jcc_erratum_mitigation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_intel_jcc_erratum_mitigation);

/// Controlling source positions for Torque/CSA code.
pub const FLAGDEFAULT_enable_source_at_csa_bind: bool = false;

pub static FLAGDEFAULT_enable_source_at_csa_bind_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_source_at_csa_bind);

/// Deprecated ARM flags (replaced by arm_arch).
pub static FLAGDEFAULT_enable_armv7: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_enable_vfp3: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_enable_32dregs: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_enable_neon: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_enable_sudiv: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub static FLAGDEFAULT_enable_armv8: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

/// regexp-macro-assembler-*.cc
pub const FLAGDEFAULT_enable_regexp_unaligned_accesses: bool = true;

pub static FLAGDEFAULT_enable_regexp_unaligned_accesses_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_regexp_unaligned_accesses);

/// api.cc
pub const FLAGDEFAULT_script_streaming: bool = true;

pub static FLAGDEFAULT_script_streaming_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_script_streaming);

pub const FLAGDEFAULT_stress_background_compile: bool = false;

pub static FLAGDEFAULT_stress_background_compile_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_stress_background_compile);

pub const FLAGDEFAULT_concurrent_cache_deserialization: bool = true;

pub static FLAGDEFAULT_concurrent_cache_deserialization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_cache_deserialization);

pub const FLAGDEFAULT_merge_background_deserialized_script_with_compilation_cache: bool = true;

pub static FLAGDEFAULT_merge_background_deserialized_script_with_compilation_cache_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_merge_background_deserialized_script_with_compilation_cache);

pub const FLAGDEFAULT_verify_code_merge: bool = false;

pub static FLAGDEFAULT_verify_code_merge_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_code_merge);

/// bootstrapper.cc
pub const FLAGDEFAULT_expose_gc: bool = false;

pub static FLAGDEFAULT_expose_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_expose_gc);

pub static FLAGDEFAULT_expose_gc_as: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_expose_externalize_string: bool = false;

pub static FLAGDEFAULT_expose_externalize_string_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_expose_externalize_string);

pub const FLAGDEFAULT_expose_statistics: bool = false;

pub static FLAGDEFAULT_expose_statistics_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_expose_statistics);

pub const FLAGDEFAULT_expose_trigger_failure: bool = false;

pub static FLAGDEFAULT_expose_trigger_failure_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_expose_trigger_failure);

pub const FLAGDEFAULT_stack_trace_limit: i32 = 10;

pub static FLAGDEFAULT_stack_trace_limit_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_stack_trace_limit);

pub const FLAGDEFAULT_builtins_in_stack_traces: bool = false;

pub static FLAGDEFAULT_builtins_in_stack_traces_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_builtins_in_stack_traces);

pub const FLAGDEFAULT_experimental_stack_trace_frames: bool = false;

pub static FLAGDEFAULT_experimental_stack_trace_frames_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_experimental_stack_trace_frames);

pub const FLAGDEFAULT_disallow_code_generation_from_strings: bool = false;

pub static FLAGDEFAULT_disallow_code_generation_from_strings_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_disallow_code_generation_from_strings);

pub const FLAGDEFAULT_expose_async_hooks: bool = false;

pub static FLAGDEFAULT_expose_async_hooks_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_expose_async_hooks);

pub static FLAGDEFAULT_expose_cputracemark_as: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_experimental_report_exceptions_from_callbacks: bool = true;

pub static FLAGDEFAULT_experimental_report_exceptions_from_callbacks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_experimental_report_exceptions_from_callbacks);

/// builtins.cc
pub const FLAGDEFAULT_allow_unsafe_function_constructor: bool = false;

pub static FLAGDEFAULT_allow_unsafe_function_constructor_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_allow_unsafe_function_constructor);

pub const FLAGDEFAULT_force_slow_path: bool = false;

pub static FLAGDEFAULT_force_slow_path_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_force_slow_path);

pub const FLAGDEFAULT_test_small_max_function_context_stub_size: bool = false;

pub static FLAGDEFAULT_test_small_max_function_context_stub_size_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_test_small_max_function_context_stub_size);

pub const FLAGDEFAULT_fast_api_indexof: bool = true;

pub static FLAGDEFAULT_fast_api_indexof_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_fast_api_indexof);

pub const FLAGDEFAULT_fast_api_iterable_to_list: bool = true;

pub static FLAGDEFAULT_fast_api_iterable_to_list_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_fast_api_iterable_to_list);

pub const FLAGDEFAULT_inline_new: bool = true;

pub static FLAGDEFAULT_inline_new_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_inline_new);

/// bytecode-generator.cc
pub const FLAGDEFAULT_switch_table_spread_threshold: i32 = 3;

pub static FLAGDEFAULT_switch_table_spread_threshold_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_switch_table_spread_threshold);

pub const FLAGDEFAULT_switch_table_min_cases: u32 = 6;

pub static FLAGDEFAULT_switch_table_min_cases_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_switch_table_min_cases);

/// Note that enabling this stress mode might result in a failure to compile
/// even a top-level code.
pub const FLAGDEFAULT_stress_lazy_compilation: u32 = 0;

pub static FLAGDEFAULT_stress_lazy_compilation_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_stress_lazy_compilation);

/// codegen-ia32.cc / codegen-arm.cc
pub const FLAGDEFAULT_trace: bool = false;

pub static FLAGDEFAULT_trace_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace);

/// codegen.cc
pub const FLAGDEFAULT_lazy: bool = true;

pub static FLAGDEFAULT_lazy_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_lazy);

pub const FLAGDEFAULT_lazy_eval: bool = true;

pub static FLAGDEFAULT_lazy_eval_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_lazy_eval);

pub const FLAGDEFAULT_lazy_streaming: bool = true;

pub static FLAGDEFAULT_lazy_streaming_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_lazy_streaming);

pub const FLAGDEFAULT_max_lazy: bool = false;

pub static FLAGDEFAULT_max_lazy_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_max_lazy);

pub const FLAGDEFAULT_compile_hints_magic: bool = false;

pub static FLAGDEFAULT_compile_hints_magic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_compile_hints_magic);

pub const FLAGDEFAULT_trace_opt: bool = false;

pub static FLAGDEFAULT_trace_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_opt);

pub const FLAGDEFAULT_trace_opt_status: bool = false;

pub static FLAGDEFAULT_trace_opt_status_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_opt_status);

pub const FLAGDEFAULT_trace_opt_verbose: bool = false;

pub static FLAGDEFAULT_trace_opt_verbose_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_opt_verbose);

pub const FLAGDEFAULT_trace_opt_stats: bool = false;

pub static FLAGDEFAULT_trace_opt_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_opt_stats);

pub const FLAGDEFAULT_trace_deopt: bool = false;

pub static FLAGDEFAULT_trace_deopt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_deopt);

pub const FLAGDEFAULT_log_deopt: bool = false;

pub static FLAGDEFAULT_log_deopt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_deopt);

pub const FLAGDEFAULT_trace_deopt_verbose: bool = false;

pub static FLAGDEFAULT_trace_deopt_verbose_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_deopt_verbose);

pub const FLAGDEFAULT_trace_file_names: bool = false;

pub static FLAGDEFAULT_trace_file_names_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_file_names);

pub const FLAGDEFAULT_always_osr: bool = false;

pub static FLAGDEFAULT_always_osr_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_always_osr);

pub const FLAGDEFAULT_trace_serializer: bool = false;

pub static FLAGDEFAULT_trace_serializer_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_serializer);

// Dumpling flags end.

/// compilation-cache.cc
pub const FLAGDEFAULT_compilation_cache: bool = true;

pub static FLAGDEFAULT_compilation_cache_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_compilation_cache);

pub const FLAGDEFAULT_cache_prototype_transitions: bool = true;

pub static FLAGDEFAULT_cache_prototype_transitions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_cache_prototype_transitions);

/// lazy-compile-dispatcher.cc
pub const FLAGDEFAULT_lazy_compile_dispatcher: bool = false;

pub static FLAGDEFAULT_lazy_compile_dispatcher_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_lazy_compile_dispatcher);

pub const FLAGDEFAULT_lazy_compile_dispatcher_max_threads: u32 = 0;

pub static FLAGDEFAULT_lazy_compile_dispatcher_max_threads_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_lazy_compile_dispatcher_max_threads);

pub const FLAGDEFAULT_trace_compiler_dispatcher: bool = false;

pub static FLAGDEFAULT_trace_compiler_dispatcher_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_compiler_dispatcher);

pub const FLAGDEFAULT_parallel_compile_tasks_for_eager_toplevel: bool = false;

pub static FLAGDEFAULT_parallel_compile_tasks_for_eager_toplevel_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_parallel_compile_tasks_for_eager_toplevel);

pub const FLAGDEFAULT_parallel_compile_tasks_for_lazy: bool = false;

pub static FLAGDEFAULT_parallel_compile_tasks_for_lazy_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_parallel_compile_tasks_for_lazy);

/// cpu-profiler.cc
pub const FLAGDEFAULT_cpu_profiler_sampling_interval: u32 = 1000;

pub static FLAGDEFAULT_cpu_profiler_sampling_interval_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_cpu_profiler_sampling_interval);

/// debugger
pub const FLAGDEFAULT_simulator_debugger: bool = false;

pub static FLAGDEFAULT_simulator_debugger_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_simulator_debugger);

pub const FLAGDEFAULT_trace_side_effect_free_debug_evaluate: bool = false;

pub static FLAGDEFAULT_trace_side_effect_free_debug_evaluate_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_side_effect_free_debug_evaluate);

pub const FLAGDEFAULT_hard_abort: bool = true;

pub static FLAGDEFAULT_hard_abort_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_hard_abort);

pub const FLAGDEFAULT_fuzzilli_enable_optimized_code_coverage: bool = false;

pub static FLAGDEFAULT_fuzzilli_enable_optimized_code_coverage_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_fuzzilli_enable_optimized_code_coverage);

/// disassembler
pub const FLAGDEFAULT_log_colour: bool = true;

pub static FLAGDEFAULT_log_colour_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_colour);

/// inspector
pub const FLAGDEFAULT_expose_inspector_scripts: bool = false;

pub static FLAGDEFAULT_expose_inspector_scripts_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_expose_inspector_scripts);

/// execution.cc
///
/// Note: the value of this flag may not match what is actually available. In
/// particular, on MacOS, so-called "secondary threads" only get 512kB by
/// default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
/// Blink's V8Initializer::InitializeWorker function for a place where custom
/// thread stack sizes are configured.
///
/// In other words, be careful about using this process-wide flag.
pub const FLAGDEFAULT_stack_size: i32 = 984;

pub static FLAGDEFAULT_stack_size_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_stack_size);

/// frames.cc
pub const FLAGDEFAULT_max_stack_trace_source_length: i32 = 300;

pub static FLAGDEFAULT_max_stack_trace_source_length_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_stack_trace_source_length);

/// execution.cc, messages.cc
pub const FLAGDEFAULT_clear_exceptions_on_js_entry: bool = false;

pub static FLAGDEFAULT_clear_exceptions_on_js_entry_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_clear_exceptions_on_js_entry);

pub const FLAGDEFAULT_use_original_message_for_stack_trace: bool = true;

pub static FLAGDEFAULT_use_original_message_for_stack_trace_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_use_original_message_for_stack_trace);

/// counters.cc
pub const FLAGDEFAULT_histogram_interval: i32 = 600000;

pub static FLAGDEFAULT_histogram_interval_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_histogram_interval);

/// heap-snapshot-generator.cc
pub const FLAGDEFAULT_heap_profiler_trace_objects: bool = false;

pub static FLAGDEFAULT_heap_profiler_trace_objects_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_heap_profiler_trace_objects);

pub const FLAGDEFAULT_heap_profiler_use_embedder_graph: bool = true;

pub static FLAGDEFAULT_heap_profiler_use_embedder_graph_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_heap_profiler_use_embedder_graph);

pub const FLAGDEFAULT_heap_snapshot_on_oom: bool = false;

pub static FLAGDEFAULT_heap_snapshot_on_oom_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_heap_snapshot_on_oom);

pub static FLAGDEFAULT_heap_snapshot_path: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_heap_snapshot_on_gc: i32 = -1;

pub static FLAGDEFAULT_heap_snapshot_on_gc_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_heap_snapshot_on_gc);

pub const FLAGDEFAULT_heap_snapshot_string_limit: u32 = 1024;

pub static FLAGDEFAULT_heap_snapshot_string_limit_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_heap_snapshot_string_limit);

pub const FLAGDEFAULT_profile_heap_snapshot: bool = false;

pub static FLAGDEFAULT_profile_heap_snapshot_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_profile_heap_snapshot);

/// sampling-heap-profiler.cc
pub const FLAGDEFAULT_sampling_heap_profiler_suppress_randomness: bool = false;

pub static FLAGDEFAULT_sampling_heap_profiler_suppress_randomness_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_sampling_heap_profiler_suppress_randomness);

/// ic.cc
pub const FLAGDEFAULT_log_ic: bool = false;

pub static FLAGDEFAULT_log_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_ic);

pub const FLAGDEFAULT_fast_map_update: bool = false;

pub static FLAGDEFAULT_fast_map_update_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_fast_map_update);

impl FlagValues {
    pub const fast_map_update: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_max_valid_polymorphic_map_count: i32 = 4;

pub static FLAGDEFAULT_max_valid_polymorphic_map_count_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_max_valid_polymorphic_map_count);

pub const FLAGDEFAULT_clone_object_sidestep_transitions: bool = true;

pub static FLAGDEFAULT_clone_object_sidestep_transitions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_clone_object_sidestep_transitions);

/// map-inl.h
pub const FLAGDEFAULT_fast_properties_soft_limit: i32 = 12;

pub static FLAGDEFAULT_fast_properties_soft_limit_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_fast_properties_soft_limit);

pub const FLAGDEFAULT_native_code_counters: bool = false;

pub static FLAGDEFAULT_native_code_counters_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_native_code_counters);

pub const FLAGDEFAULT_super_ic: bool = true;

pub static FLAGDEFAULT_super_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_super_ic);

pub const FLAGDEFAULT_mega_dom_ic: bool = false;

pub static FLAGDEFAULT_mega_dom_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_mega_dom_ic);

pub const FLAGDEFAULT_homomorphic_ic_count: u32 = 8;

pub static FLAGDEFAULT_homomorphic_ic_count_: rt::Const<u32> = rt::Const::new(FLAGDEFAULT_homomorphic_ic_count);

/// objects.cc
pub const FLAGDEFAULT_trace_prototype_users: bool = false;

pub static FLAGDEFAULT_trace_prototype_users_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_prototype_users);

pub const FLAGDEFAULT_trace_for_in_enumerate: bool = false;

pub static FLAGDEFAULT_trace_for_in_enumerate_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_for_in_enumerate);

pub const FLAGDEFAULT_log_maps: bool = false;

pub static FLAGDEFAULT_log_maps_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_maps);

pub const FLAGDEFAULT_log_maps_details: bool = true;

pub static FLAGDEFAULT_log_maps_details_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_maps_details);

/// parser.cc
pub const FLAGDEFAULT_allow_natives_syntax: bool = false;

pub static FLAGDEFAULT_allow_natives_syntax_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_allow_natives_syntax);

pub const FLAGDEFAULT_allow_natives_for_differential_fuzzing: bool = false;

pub static FLAGDEFAULT_allow_natives_for_differential_fuzzing_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_allow_natives_for_differential_fuzzing);

pub const FLAGDEFAULT_parse_only: bool = false;

pub static FLAGDEFAULT_parse_only_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_parse_only);

/// isolate.cc
pub const FLAGDEFAULT_async_stack_traces: bool = true;

pub static FLAGDEFAULT_async_stack_traces_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_async_stack_traces);

pub const FLAGDEFAULT_stack_trace_on_illegal: bool = false;

pub static FLAGDEFAULT_stack_trace_on_illegal_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_stack_trace_on_illegal);

pub const FLAGDEFAULT_abort_on_uncaught_exception: bool = false;

pub static FLAGDEFAULT_abort_on_uncaught_exception_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_abort_on_uncaught_exception);

pub const FLAGDEFAULT_correctness_fuzzer_suppressions: bool = false;

pub static FLAGDEFAULT_correctness_fuzzer_suppressions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_correctness_fuzzer_suppressions);

pub const FLAGDEFAULT_correctness_fuzzer_cross_arch_suppressions: bool = false;

pub static FLAGDEFAULT_correctness_fuzzer_cross_arch_suppressions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_correctness_fuzzer_cross_arch_suppressions);

pub const FLAGDEFAULT_rehash_snapshot: bool = false;

pub static FLAGDEFAULT_rehash_snapshot_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_rehash_snapshot);

pub const FLAGDEFAULT_hash_seed: usize = 0;

pub static FLAGDEFAULT_hash_seed_: rt::Const<usize> = rt::Const::new(FLAGDEFAULT_hash_seed);

pub const FLAGDEFAULT_random_seed: i32 = 0;

pub static FLAGDEFAULT_random_seed_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_random_seed);

pub const FLAGDEFAULT_fuzzer_random_seed: i32 = 0;

pub static FLAGDEFAULT_fuzzer_random_seed_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_fuzzer_random_seed);

pub const FLAGDEFAULT_hashes_collide: bool = false;

pub static FLAGDEFAULT_hashes_collide_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_hashes_collide);

pub const FLAGDEFAULT_trace_rail: bool = false;

pub static FLAGDEFAULT_trace_rail_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_rail);

pub const FLAGDEFAULT_print_all_exceptions: bool = false;

pub static FLAGDEFAULT_print_all_exceptions_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_all_exceptions);

pub const FLAGDEFAULT_adjust_os_scheduling_parameters: bool = true;

pub static FLAGDEFAULT_adjust_os_scheduling_parameters_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_adjust_os_scheduling_parameters);

pub const FLAGDEFAULT_experimental_flush_embedded_blob_icache: bool = true;

pub static FLAGDEFAULT_experimental_flush_embedded_blob_icache_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_experimental_flush_embedded_blob_icache);

// Flags for short builtin calls feature

pub const FLAGDEFAULT_short_builtin_calls: bool = true;

pub static FLAGDEFAULT_short_builtin_calls_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_short_builtin_calls);

pub const FLAGDEFAULT_trace_code_range_allocation: bool = false;

pub static FLAGDEFAULT_trace_code_range_allocation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_code_range_allocation);

pub const FLAGDEFAULT_better_code_range_allocation: bool = true;

pub static FLAGDEFAULT_better_code_range_allocation_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_better_code_range_allocation);

pub const FLAGDEFAULT_abort_on_far_code_range: bool = false;

pub static FLAGDEFAULT_abort_on_far_code_range_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_abort_on_far_code_range);

/// runtime.cc
pub const FLAGDEFAULT_runtime_call_stats: bool = false;

pub static FLAGDEFAULT_runtime_call_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_runtime_call_stats);

pub const FLAGDEFAULT_rcs: bool = false;

pub static FLAGDEFAULT_rcs_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_rcs);

pub const FLAGDEFAULT_rcs_cpu_time: bool = false;

pub static FLAGDEFAULT_rcs_cpu_time_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_rcs_cpu_time);

/// snapshot-common.cc
pub const FLAGDEFAULT_verify_snapshot_checksum: bool = false;

pub static FLAGDEFAULT_verify_snapshot_checksum_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_verify_snapshot_checksum);

pub const FLAGDEFAULT_profile_deserialization: bool = false;

pub static FLAGDEFAULT_profile_deserialization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_profile_deserialization);

pub const FLAGDEFAULT_trace_deserialization: bool = false;

pub static FLAGDEFAULT_trace_deserialization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_deserialization);

pub const FLAGDEFAULT_serialization_statistics: bool = false;

pub static FLAGDEFAULT_serialization_statistics_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_serialization_statistics);

/// Regexp
pub const FLAGDEFAULT_regexp_optimization: bool = true;

pub static FLAGDEFAULT_regexp_optimization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_optimization);

pub const FLAGDEFAULT_regexp_atomic_loop: bool = true;

pub static FLAGDEFAULT_regexp_atomic_loop_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_atomic_loop);

pub const FLAGDEFAULT_regexp_unroll: bool = true;

pub static FLAGDEFAULT_regexp_unroll_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_unroll);

pub const FLAGDEFAULT_regexp_masked_dispatch: bool = true;

pub static FLAGDEFAULT_regexp_masked_dispatch_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_masked_dispatch);

pub const FLAGDEFAULT_regexp_quick_check: bool = true;

pub static FLAGDEFAULT_regexp_quick_check_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_quick_check);

pub const FLAGDEFAULT_regexp_interpret_all: bool = false;

pub static FLAGDEFAULT_regexp_interpret_all_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_interpret_all);

/// The regexp engine runs in one of three modes. The default is single-tier:
/// compile directly to native code on first use, expressed as tier-up with a
/// zero-tick threshold so that regexp_tier_up_ticks stays a usable knob. A
/// nonzero tick count selects the two-tier pipeline (interpret, then compile);
/// regexp_interpret_all never compiles to native code (and is implied by
/// jitless).
///
/// regexp_jit_all is an explicit alias for the single-tier default. Its
/// implications are strong on purpose: layering a second, conflicting mode on
/// top of it (e.g. --regexp-jit-all --regexp-interpret-all) is then a flag
/// contradiction rather than silently resolving to one of them.
pub const FLAGDEFAULT_regexp_tier_up: bool = true;

pub static FLAGDEFAULT_regexp_tier_up_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_tier_up);

pub const FLAGDEFAULT_regexp_tier_up_ticks: i32 = 0;

pub static FLAGDEFAULT_regexp_tier_up_ticks_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_regexp_tier_up_ticks);

pub const FLAGDEFAULT_regexp_jit_all: bool = false;

pub static FLAGDEFAULT_regexp_jit_all_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_jit_all);

/// clang-format on
pub const FLAGDEFAULT_regexp_peephole_optimization: bool = true;

pub static FLAGDEFAULT_regexp_peephole_optimization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_regexp_peephole_optimization);

pub const FLAGDEFAULT_regexp_results_cache: bool = true;

pub static FLAGDEFAULT_regexp_results_cache_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_results_cache);

pub const FLAGDEFAULT_regexp_assemble_from_bytecode: bool = false;

pub static FLAGDEFAULT_regexp_assemble_from_bytecode_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_regexp_assemble_from_bytecode);

pub const FLAGDEFAULT_regexp_simd_in_rc: bool = true;

pub static FLAGDEFAULT_regexp_simd_in_rc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_simd_in_rc);

pub const FLAGDEFAULT_trace_regexp_peephole_optimization: bool = false;

pub static FLAGDEFAULT_trace_regexp_peephole_optimization_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_regexp_peephole_optimization);

impl FlagValues {
    pub const trace_regexp_peephole_optimization: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_regexp_bytecodes: bool = false;

pub static FLAGDEFAULT_trace_regexp_bytecodes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_bytecodes);

pub const FLAGDEFAULT_trace_regexp_exec: bool = false;

pub static FLAGDEFAULT_trace_regexp_exec_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_exec);

pub const FLAGDEFAULT_trace_regexp_exec_ool_subjects: bool = false;

pub static FLAGDEFAULT_trace_regexp_exec_ool_subjects_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_regexp_exec_ool_subjects);

pub const FLAGDEFAULT_trace_regexp_assembler: bool = false;

pub static FLAGDEFAULT_trace_regexp_assembler_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_assembler);

impl FlagValues {
    pub const trace_regexp_assembler: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_trace_regexp_compiler: bool = false;

pub static FLAGDEFAULT_trace_regexp_compiler_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_compiler);

pub const FLAGDEFAULT_trace_regexp_graph_building: bool = false;

pub static FLAGDEFAULT_trace_regexp_graph_building_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_regexp_graph_building);

pub const FLAGDEFAULT_trace_regexp_parser: bool = false;

pub static FLAGDEFAULT_trace_regexp_parser_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_parser);

pub const FLAGDEFAULT_trace_regexp_graph: bool = false;

pub static FLAGDEFAULT_trace_regexp_graph_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_graph);

pub const FLAGDEFAULT_print_regexp_graph: bool = false;

pub static FLAGDEFAULT_print_regexp_graph_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_regexp_graph);

pub const FLAGDEFAULT_trace_regexp_tier_up: bool = false;

pub static FLAGDEFAULT_trace_regexp_tier_up_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_regexp_tier_up);

impl FlagValues {
    pub const trace_regexp_tier_up: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_enable_experimental_regexp_engine: bool = false;

pub static FLAGDEFAULT_enable_experimental_regexp_engine_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_experimental_regexp_engine);

pub const FLAGDEFAULT_default_to_experimental_regexp_engine: bool = false;

pub static FLAGDEFAULT_default_to_experimental_regexp_engine_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_default_to_experimental_regexp_engine);

pub const FLAGDEFAULT_experimental_regexp_engine_capture_group_opt: bool = false;

pub static FLAGDEFAULT_experimental_regexp_engine_capture_group_opt_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_experimental_regexp_engine_capture_group_opt);

pub const FLAGDEFAULT_experimental_regexp_engine_capture_group_opt_max_memory_usage: usize = 1024;

pub static FLAGDEFAULT_experimental_regexp_engine_capture_group_opt_max_memory_usage_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_experimental_regexp_engine_capture_group_opt_max_memory_usage);

pub const FLAGDEFAULT_trace_experimental_regexp_engine: bool = false;

pub static FLAGDEFAULT_trace_experimental_regexp_engine_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_experimental_regexp_engine);

pub const FLAGDEFAULT_enable_experimental_regexp_engine_on_excessive_backtracks: bool = false;

pub static FLAGDEFAULT_enable_experimental_regexp_engine_on_excessive_backtracks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_experimental_regexp_engine_on_excessive_backtracks);

pub const FLAGDEFAULT_regexp_backtracks_before_fallback: u32 = 50000;

pub static FLAGDEFAULT_regexp_backtracks_before_fallback_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_regexp_backtracks_before_fallback);

pub const FLAGDEFAULT_regexp_simd: bool = true;

pub static FLAGDEFAULT_regexp_simd_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_regexp_simd);

pub const FLAGDEFAULT_trace_read_only_promotion: bool = false;

pub static FLAGDEFAULT_trace_read_only_promotion_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_read_only_promotion);

pub const FLAGDEFAULT_trace_read_only_promotion_verbose: bool = false;

pub static FLAGDEFAULT_trace_read_only_promotion_verbose_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_read_only_promotion_verbose);

/// Testing flags for flag-definitions-unittest.cc
pub const FLAGDEFAULT_testing_bool_flag: bool = true;

pub static FLAGDEFAULT_testing_bool_flag_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_testing_bool_flag);

pub static FLAGDEFAULT_testing_maybe_bool_flag: rt::Const<__Cr_optional_15d95<bool>> = rt::Const::new(rt::zeroed());

pub const FLAGDEFAULT_testing_int_flag: i32 = 13;

pub static FLAGDEFAULT_testing_int_flag_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_testing_int_flag);

pub const FLAGDEFAULT_testing_float_flag: f64 = 2.5;

pub static FLAGDEFAULT_testing_float_flag_: rt::Const<f64> = rt::Const::new(FLAGDEFAULT_testing_float_flag);

pub static FLAGDEFAULT_testing_string_flag: rt::Const<*const i8> = rt::Const::new(c"Hello, world!".as_ptr());

pub const FLAGDEFAULT_testing_prng_seed: i32 = 42;

pub static FLAGDEFAULT_testing_prng_seed_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_testing_prng_seed);

/// Testing flags for testing implicaton order in flag-definitions-unittest.cc
pub const FLAGDEFAULT_testing_bool_flag_A: bool = false;

pub static FLAGDEFAULT_testing_bool_flag_A_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_testing_bool_flag_A);

pub const FLAGDEFAULT_testing_bool_flag_B: bool = true;

pub static FLAGDEFAULT_testing_bool_flag_B_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_testing_bool_flag_B);

pub const FLAGDEFAULT_testing_bool_flag_C: bool = false;

pub static FLAGDEFAULT_testing_bool_flag_C_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_testing_bool_flag_C);

pub const FLAGDEFAULT_strict_termination_checks: bool = false;

pub static FLAGDEFAULT_strict_termination_checks_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_strict_termination_checks);

/// WARNING: Avoid adding implications to this flag unless they always make
/// sense. Unnecessary implications reduce default configuration coverage and
/// limit fuzzer exploration. Prefer flag randomization in fuzzer configs
/// instead.
pub const FLAGDEFAULT_fuzzing: bool = false;

pub static FLAGDEFAULT_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_fuzzing);

pub const FLAGDEFAULT_hole_fuzzing: bool = false;

pub static FLAGDEFAULT_hole_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_hole_fuzzing);

pub const FLAGDEFAULT_sandbox_testing: bool = false;

pub static FLAGDEFAULT_sandbox_testing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sandbox_testing);

pub const FLAGDEFAULT_validate_generated_code: bool = false;

pub static FLAGDEFAULT_validate_generated_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_validate_generated_code);

impl FlagValues {
    pub const validate_generated_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_validate_generated_code_include_code: bool = false;

pub static FLAGDEFAULT_validate_generated_code_include_code_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_validate_generated_code_include_code);

pub const FLAGDEFAULT_validate_generated_code_non_fatal: bool = false;

pub static FLAGDEFAULT_validate_generated_code_non_fatal_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_validate_generated_code_non_fatal);

pub const FLAGDEFAULT_sandbox_fuzzing: bool = false;

pub static FLAGDEFAULT_sandbox_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sandbox_fuzzing);

impl FlagValues {
    pub const sandbox_fuzzing: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_sandbox_fuzzing_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::sandbox_fuzzing);

pub const FLAGDEFAULT_sandbox_trap_fuzzing: bool = false;

pub static FLAGDEFAULT_sandbox_trap_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sandbox_trap_fuzzing);

pub const FLAGDEFAULT_code_cache_fuzzing: bool = false;

pub static FLAGDEFAULT_code_cache_fuzzing_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_code_cache_fuzzing);

impl FlagValues {
    pub const code_cache_fuzzing: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub const FLAGDEFAULT_verify_bytecode_light: bool = false;

pub static FLAGDEFAULT_verify_bytecode_light_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_bytecode_light);

pub const FLAGDEFAULT_verify_bytecode_full: bool = false;

pub static FLAGDEFAULT_verify_bytecode_full_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_bytecode_full);

pub const FLAGDEFAULT_expose_memory_corruption_api: bool = false;

pub static FLAGDEFAULT_expose_memory_corruption_api_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_expose_memory_corruption_api);

impl FlagValues {
    pub const expose_memory_corruption_api: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_expose_memory_corruption_api_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::expose_memory_corruption_api);

pub const FLAGDEFAULT_sandbox_prohibit_insecure_mode: bool = false;

pub static FLAGDEFAULT_sandbox_prohibit_insecure_mode_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_sandbox_prohibit_insecure_mode);

pub const FLAGDEFAULT_freeze_flags_after_init: bool = true;

pub static FLAGDEFAULT_freeze_flags_after_init_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_freeze_flags_after_init);

pub const FLAGDEFAULT_cet_compatible: bool = false;

pub static FLAGDEFAULT_cet_compatible_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_cet_compatible);

impl FlagValues {
    pub const cet_compatible: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

/// mksnapshot.cc
pub static FLAGDEFAULT_embedded_src: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_embedded_variant: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_startup_src: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_startup_blob: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_target_arch: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_target_os: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_target_is_simulator: bool = false;

pub static FLAGDEFAULT_target_is_simulator_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_target_is_simulator);

pub static FLAGDEFAULT_turbo_profiling_input: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub static FLAGDEFAULT_turbo_log_builtins_count_input: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

/// On some platforms, the .text section only has execute permissions.
pub const FLAGDEFAULT_text_is_readable: bool = true;

pub static FLAGDEFAULT_text_is_readable_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_text_is_readable);

///
/// Minor mark sweep collector flags.
///
pub const FLAGDEFAULT_trace_minor_ms_parallel_marking: bool = false;

pub static FLAGDEFAULT_trace_minor_ms_parallel_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_minor_ms_parallel_marking);

pub const FLAGDEFAULT_minor_ms: bool = false;

pub static FLAGDEFAULT_minor_ms_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_minor_ms);

pub const FLAGDEFAULT_concurrent_minor_ms_marking: bool = true;

pub static FLAGDEFAULT_concurrent_minor_ms_marking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_concurrent_minor_ms_marking);

pub const FLAGDEFAULT_black_allocated_pages: bool = true;

pub static FLAGDEFAULT_black_allocated_pages_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_black_allocated_pages);

impl FlagValues {
    pub const black_allocated_pages: FlagValue<bool> = FlagValue::<bool> { value_: true };
}

pub const FLAGDEFAULT_sticky_mark_bits: bool = false;

pub static FLAGDEFAULT_sticky_mark_bits_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_sticky_mark_bits);

impl FlagValues {
    pub const sticky_mark_bits: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_sticky_mark_bits_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::sticky_mark_bits);

pub const FLAGDEFAULT_minor_ms_min_new_space_capacity_for_concurrent_marking_mb: u32 = 8;

pub static FLAGDEFAULT_minor_ms_min_new_space_capacity_for_concurrent_marking_mb_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_minor_ms_min_new_space_capacity_for_concurrent_marking_mb);

pub const FLAGDEFAULT_minor_ms_concurrent_marking_trigger: u32 = 90;

pub static FLAGDEFAULT_minor_ms_concurrent_marking_trigger_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_minor_ms_concurrent_marking_trigger);

pub const FLAGDEFAULT_minor_ms_min_lab_size_kb: usize = 0;

pub static FLAGDEFAULT_minor_ms_min_lab_size_kb_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_minor_ms_min_lab_size_kb);

pub const FLAGDEFAULT_handle_weak_ref_weakly_in_minor_gc: bool = true;

pub static FLAGDEFAULT_handle_weak_ref_weakly_in_minor_gc_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_handle_weak_ref_weakly_in_minor_gc);

//
// Dev shell flags
//

pub const FLAGDEFAULT_help: bool = false;

pub static FLAGDEFAULT_help_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_help);

pub const FLAGDEFAULT_print_flag_values: bool = false;

pub static FLAGDEFAULT_print_flag_values_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_flag_values);

pub const FLAGDEFAULT_print_feature_flags_json: bool = false;

pub static FLAGDEFAULT_print_feature_flags_json_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_print_feature_flags_json);

/// Slow histograms are also enabled via --dump-counters in d8.
pub const FLAGDEFAULT_slow_histograms: bool = false;

pub static FLAGDEFAULT_slow_histograms_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_slow_histograms);

pub const FLAGDEFAULT_use_external_strings: bool = false;

pub static FLAGDEFAULT_use_external_strings_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_use_external_strings);

pub static FLAGDEFAULT_map_counters: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub const FLAGDEFAULT_mock_arraybuffer_allocator: bool = false;

pub static FLAGDEFAULT_mock_arraybuffer_allocator_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_mock_arraybuffer_allocator);

pub const FLAGDEFAULT_mock_arraybuffer_allocator_limit: usize = 0;

pub static FLAGDEFAULT_mock_arraybuffer_allocator_limit_: rt::Const<usize> =
    rt::Const::new(FLAGDEFAULT_mock_arraybuffer_allocator_limit);

pub const FLAGDEFAULT_multi_mapped_mock_allocator: bool = false;

pub static FLAGDEFAULT_multi_mapped_mock_allocator_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_multi_mapped_mock_allocator);

//
// GDB JIT integration flags.
//

pub const FLAGDEFAULT_gdbjit: bool = false;

pub static FLAGDEFAULT_gdbjit_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_gdbjit);

impl FlagValues {
    pub const gdbjit: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_gdbjit_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::gdbjit);

pub const FLAGDEFAULT_gdbjit_full: bool = false;

pub static FLAGDEFAULT_gdbjit_full_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_gdbjit_full);

pub const FLAGDEFAULT_gdbjit_dump: bool = false;

pub static FLAGDEFAULT_gdbjit_dump_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_gdbjit_dump);

pub const FLAGDEFAULT_torque_dwarf: bool = false;

pub static FLAGDEFAULT_torque_dwarf_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_torque_dwarf);

impl FlagValues {
    pub const torque_dwarf: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FLAGDEFAULT_gdbjit_dump_filter: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub const FLAGDEFAULT_enable_slow_asserts: bool = false;

pub static FLAGDEFAULT_enable_slow_asserts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_enable_slow_asserts);

impl FlagValues {
    pub const enable_slow_asserts: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_enable_slow_asserts_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::enable_slow_asserts);

/// codegen-ia32.cc / codegen-arm.cc / macro-assembler-*.cc
pub const FLAGDEFAULT_print_ast: bool = false;

pub static FLAGDEFAULT_print_ast_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_ast);

impl FlagValues {
    pub const print_ast: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_ast_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_ast);

/// compiler.cc
pub const FLAGDEFAULT_print_scopes: bool = false;

pub static FLAGDEFAULT_print_scopes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_scopes);

impl FlagValues {
    pub const print_scopes: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_scopes_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_scopes);

/// contexts.cc
pub const FLAGDEFAULT_trace_contexts: bool = false;

pub static FLAGDEFAULT_trace_contexts_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_contexts);

impl FlagValues {
    pub const trace_contexts: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_contexts_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::trace_contexts);

/// heap.cc
pub const FLAGDEFAULT_code_stats: bool = false;

pub static FLAGDEFAULT_code_stats_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_code_stats);

impl FlagValues {
    pub const code_stats: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_code_stats_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::code_stats);

pub const FLAGDEFAULT_print_handles: bool = false;

pub static FLAGDEFAULT_print_handles_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_handles);

impl FlagValues {
    pub const print_handles: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_handles_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_handles);

pub const FLAGDEFAULT_check_handle_count: bool = false;

pub static FLAGDEFAULT_check_handle_count_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_check_handle_count);

pub const FLAGDEFAULT_print_global_handles: bool = false;

pub static FLAGDEFAULT_print_global_handles_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_global_handles);

impl FlagValues {
    pub const print_global_handles: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_global_handles_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::print_global_handles);

/// TurboFan debug-only flags.
pub const FLAGDEFAULT_trace_turbo_escape: bool = false;

pub static FLAGDEFAULT_trace_turbo_escape_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_turbo_escape);

impl FlagValues {
    pub const trace_turbo_escape: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_turbo_escape_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::trace_turbo_escape);

/// objects.cc
pub const FLAGDEFAULT_trace_module_status: bool = false;

pub static FLAGDEFAULT_trace_module_status_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_module_status);

impl FlagValues {
    pub const trace_module_status: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_module_status_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::trace_module_status);

pub const FLAGDEFAULT_trace_normalization: bool = false;

pub static FLAGDEFAULT_trace_normalization_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_normalization);

impl FlagValues {
    pub const trace_normalization: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_normalization_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::trace_normalization);

/// runtime.cc
pub const FLAGDEFAULT_trace_lazy: bool = false;

pub static FLAGDEFAULT_trace_lazy_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_lazy);

impl FlagValues {
    pub const trace_lazy: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_lazy_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::trace_lazy);

/// spaces.cc
pub const FLAGDEFAULT_trace_isolates: bool = false;

pub static FLAGDEFAULT_trace_isolates_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_trace_isolates);

impl FlagValues {
    pub const trace_isolates: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_isolates_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::trace_isolates);

/// Regexp
pub const FLAGDEFAULT_regexp_possessive_quantifier: bool = false;

pub static FLAGDEFAULT_regexp_possessive_quantifier_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_regexp_possessive_quantifier);

impl FlagValues {
    pub const regexp_possessive_quantifier: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

/// Debugger
pub const FLAGDEFAULT_print_break_location: bool = false;

pub static FLAGDEFAULT_print_break_location_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_break_location);

impl FlagValues {
    pub const print_break_location: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_break_location_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::print_break_location);

//
// Logging and profiling flags
//
// Logging flag dependencies are also set separately in
// V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
// list in v8.cc to properly set v8_flags.log and automatically enable it with
// --log-all.

/// log.cc
pub static FLAGDEFAULT_logfile: rt::Const<*const i8> = rt::Const::new(c"v8.log".as_ptr());

pub const FLAGDEFAULT_logfile_per_isolate: bool = true;

pub static FLAGDEFAULT_logfile_per_isolate_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_logfile_per_isolate);

pub const FLAGDEFAULT_log: bool = false;

pub static FLAGDEFAULT_log_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log);

pub const FLAGDEFAULT_log_all: bool = false;

pub static FLAGDEFAULT_log_all_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_all);

pub const FLAGDEFAULT_log_internal_timer_events: bool = false;

pub static FLAGDEFAULT_log_internal_timer_events_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_log_internal_timer_events);

pub const FLAGDEFAULT_log_timer_events: bool = false;

pub static FLAGDEFAULT_log_timer_events_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_timer_events);

pub const FLAGDEFAULT_log_source_code: bool = false;

pub static FLAGDEFAULT_log_source_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_source_code);

pub const FLAGDEFAULT_log_source_position: bool = false;

pub static FLAGDEFAULT_log_source_position_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_source_position);

pub const FLAGDEFAULT_log_code: bool = false;

pub static FLAGDEFAULT_log_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_code);

pub const FLAGDEFAULT_log_feedback_vector: bool = false;

pub static FLAGDEFAULT_log_feedback_vector_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_feedback_vector);

pub const FLAGDEFAULT_log_code_disassemble: bool = false;

pub static FLAGDEFAULT_log_code_disassemble_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_code_disassemble);

pub const FLAGDEFAULT_log_function_events: bool = false;

pub static FLAGDEFAULT_log_function_events_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_log_function_events);

pub const FLAGDEFAULT_detailed_line_info: bool = false;

pub static FLAGDEFAULT_detailed_line_info_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_detailed_line_info);

pub const FLAGDEFAULT_prof_include_idle: bool = false;

pub static FLAGDEFAULT_prof_include_idle_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_prof_include_idle);

pub const FLAGDEFAULT_perfetto_code_logger: bool = false;

pub static FLAGDEFAULT_perfetto_code_logger_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_perfetto_code_logger);

// Phones and tablets have processors that are much slower than desktop
// and laptop computers for which current heuristics are tuned.

pub const FLAGDEFAULT_prof_sampling_interval: i32 = 1000;

pub static FLAGDEFAULT_prof_sampling_interval_: rt::Const<i32> = rt::Const::new(FLAGDEFAULT_prof_sampling_interval);

pub const FLAGDEFAULT_prof_cpp: bool = false;

pub static FLAGDEFAULT_prof_cpp_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_prof_cpp);

pub const FLAGDEFAULT_prof_browser_mode: bool = true;

pub static FLAGDEFAULT_prof_browser_mode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_prof_browser_mode);

pub const FLAGDEFAULT_prof: bool = false;

pub static FLAGDEFAULT_prof_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_prof);

/// Enable low-level linux profiler.
/// When active, V8 will log code events (like code creation and code moving)
/// to v8.log and will signal code-moving GC events to synchronize system-level
/// profilers (like Linux perf) with V8's heap relocations via fake mmaps.
pub const FLAGDEFAULT_ll_prof: bool = false;

pub static FLAGDEFAULT_ll_prof_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_ll_prof);

pub const FLAGDEFAULT_perf_basic_prof: bool = false;

pub static FLAGDEFAULT_perf_basic_prof_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_perf_basic_prof);

pub static FLAGDEFAULT_perf_basic_prof_path: rt::Const<*const i8> = rt::Const::new(c"/tmp".as_ptr());

pub const FLAGDEFAULT_perf_basic_prof_only_functions: bool = false;

pub static FLAGDEFAULT_perf_basic_prof_only_functions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_perf_basic_prof_only_functions);

pub const FLAGDEFAULT_perf_prof: bool = false;

pub static FLAGDEFAULT_perf_prof_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_perf_prof);

pub static FLAGDEFAULT_perf_prof_path: rt::Const<*const i8> = rt::Const::new(c".".as_ptr());

pub const FLAGDEFAULT_perf_prof_annotate_wasm: bool = false;

pub static FLAGDEFAULT_perf_prof_annotate_wasm_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_perf_prof_annotate_wasm);

pub const FLAGDEFAULT_perf_prof_delete_file: bool = false;

pub static FLAGDEFAULT_perf_prof_delete_file_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_perf_prof_delete_file);

pub const FLAGDEFAULT_perf_prof_unwinding_info: bool = false;

pub static FLAGDEFAULT_perf_prof_unwinding_info_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_perf_prof_unwinding_info);

/// Specify the name of the file for fake gc mmap used in ll_prof.
/// V8 will perform a temporary mmap/munmap on this file during a code-moving GC
/// event, which injects a marker into the system-level profiler (e.g. perf)
/// stream to align/synchronize V8 code log timestamps with the system trace.
pub static FLAGDEFAULT_gc_fake_mmap: rt::Const<*const i8> = rt::Const::new(c"/tmp/__v8_gc__".as_ptr());

pub const FLAGDEFAULT_redirect_code_traces: bool = false;

pub static FLAGDEFAULT_redirect_code_traces_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_redirect_code_traces);

pub static FLAGDEFAULT_redirect_code_traces_to: rt::Const<*const i8> = rt::Const::new(std::ptr::null::<i8>());

pub const FLAGDEFAULT_print_opt_source: bool = false;

pub static FLAGDEFAULT_print_opt_source_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_opt_source);

pub const FLAGDEFAULT_vtune_prof_annotate_wasm: bool = false;

pub static FLAGDEFAULT_vtune_prof_annotate_wasm_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_vtune_prof_annotate_wasm);

pub const FLAGDEFAULT_win64_unwinding_info: bool = true;

pub static FLAGDEFAULT_win64_unwinding_info_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_win64_unwinding_info);

pub const FLAGDEFAULT_interpreted_frames_native_stack: bool = false;

pub static FLAGDEFAULT_interpreted_frames_native_stack_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_interpreted_frames_native_stack);

pub const FLAGDEFAULT_enable_etw_stack_walking: bool = false;

pub static FLAGDEFAULT_enable_etw_stack_walking_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_etw_stack_walking);

pub const FLAGDEFAULT_etw_trace_debug: bool = false;

pub static FLAGDEFAULT_etw_trace_debug_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_etw_trace_debug);

pub const FLAGDEFAULT_enable_etw_by_custom_filter_only: bool = false;

pub static FLAGDEFAULT_enable_etw_by_custom_filter_only_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_enable_etw_by_custom_filter_only);

pub const FLAGDEFAULT_print_builtin_size: bool = false;

pub static FLAGDEFAULT_print_builtin_size_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_builtin_size);

//
// Disassembler only flags
//

/// elements.cc
pub const FLAGDEFAULT_trace_elements_transitions: bool = false;

pub static FLAGDEFAULT_trace_elements_transitions_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_elements_transitions);

impl FlagValues {
    pub const trace_elements_transitions: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_elements_transitions_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::trace_elements_transitions);

pub const FLAGDEFAULT_trace_creation_allocation_sites: bool = false;

pub static FLAGDEFAULT_trace_creation_allocation_sites_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_trace_creation_allocation_sites);

impl FlagValues {
    pub const trace_creation_allocation_sites: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_trace_creation_allocation_sites_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::trace_creation_allocation_sites);

pub const FLAGDEFAULT_print_code: bool = false;

pub static FLAGDEFAULT_print_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_code);

impl FlagValues {
    pub const print_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_code_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_code);

pub const FLAGDEFAULT_print_opt_code: bool = false;

pub static FLAGDEFAULT_print_opt_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_opt_code);

impl FlagValues {
    pub const print_opt_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_opt_code_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_opt_code);

pub static FLAGDEFAULT_print_opt_code_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_print_code_verbose: bool = false;

pub static FLAGDEFAULT_print_code_verbose_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_code_verbose);

impl FlagValues {
    pub const print_code_verbose: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_code_verbose_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_code_verbose);

pub const FLAGDEFAULT_print_builtin_code: bool = false;

pub static FLAGDEFAULT_print_builtin_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_builtin_code);

impl FlagValues {
    pub const print_builtin_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_builtin_code_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_builtin_code);

pub static FLAGDEFAULT_print_builtin_code_filter: rt::Const<*const i8> = rt::Const::new(c"*".as_ptr());

pub const FLAGDEFAULT_print_regexp_code: bool = false;

pub static FLAGDEFAULT_print_regexp_code_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_regexp_code);

impl FlagValues {
    pub const print_regexp_code: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_regexp_code_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::print_regexp_code);

pub const FLAGDEFAULT_print_regexp_bytecode: bool = false;

pub static FLAGDEFAULT_print_regexp_bytecode_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_print_regexp_bytecode);

impl FlagValues {
    pub const print_regexp_bytecode: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_print_regexp_bytecode_: rt::Const<FlagValue<bool>> =
    rt::Const::new(FlagValues::print_regexp_bytecode);

//
// Predictable mode related flags.
//

pub const FLAGDEFAULT_predictable: bool = false;

pub static FLAGDEFAULT_predictable_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_predictable);

pub const FLAGDEFAULT_predictable_gc_schedule: bool = false;

pub static FLAGDEFAULT_predictable_gc_schedule_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_predictable_gc_schedule);

//
// Threading related flags.
//

pub const FLAGDEFAULT_single_threaded: bool = false;

pub static FLAGDEFAULT_single_threaded_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_single_threaded);

///
/// Parallel and concurrent GC (Orinoco) related flags.
///
pub const FLAGDEFAULT_single_threaded_gc: bool = false;

pub static FLAGDEFAULT_single_threaded_gc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_single_threaded_gc);

pub const FLAGDEFAULT_single_threaded_gc_in_background: bool = true;

pub static FLAGDEFAULT_single_threaded_gc_in_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_single_threaded_gc_in_background);

pub const FLAGDEFAULT_parallel_pause_for_gc_in_background: bool = true;

pub static FLAGDEFAULT_parallel_pause_for_gc_in_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_parallel_pause_for_gc_in_background);

pub const FLAGDEFAULT_incremental_marking_for_gc_in_background: bool = true;

pub static FLAGDEFAULT_incremental_marking_for_gc_in_background_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_incremental_marking_for_gc_in_background);

pub const FLAGDEFAULT_shared_heap: bool = false;

pub static FLAGDEFAULT_shared_heap_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_shared_heap);

pub const FLAGDEFAULT_empty_shared_heap: bool = false;

pub static FLAGDEFAULT_empty_shared_heap_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_empty_shared_heap);

pub const FLAGDEFAULT_proto_assign_seq_opt: bool = true;

pub static FLAGDEFAULT_proto_assign_seq_opt_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_proto_assign_seq_opt);

pub const FLAGDEFAULT_proto_assign_seq_opt_count: u32 = 2;

pub static FLAGDEFAULT_proto_assign_seq_opt_count_: rt::Const<u32> =
    rt::Const::new(FLAGDEFAULT_proto_assign_seq_opt_count);

pub const FLAGDEFAULT_proto_assign_seq_lazy_func_opt: bool = false;

pub static FLAGDEFAULT_proto_assign_seq_lazy_func_opt_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_proto_assign_seq_lazy_func_opt);

pub const FLAGDEFAULT_private_field_bytecodes: bool = false;

pub static FLAGDEFAULT_private_field_bytecodes_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_private_field_bytecodes);

pub const FLAGDEFAULT_track_array_buffer_views: bool = true;

pub static FLAGDEFAULT_track_array_buffer_views_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_track_array_buffer_views);

pub const FLAGDEFAULT_superspreading: bool = false;

pub static FLAGDEFAULT_superspreading_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_superspreading);

pub const FLAGDEFAULT_fast_proxy_ic: bool = true;

pub static FLAGDEFAULT_fast_proxy_ic_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_fast_proxy_ic);

pub const FLAGDEFAULT_is_standalone_d8_shell: bool = false;

pub static FLAGDEFAULT_is_standalone_d8_shell_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_is_standalone_d8_shell);

/// Runs a program as security POC. This mode is used to determine whether a bug
/// in a program is a security problem. V8 supports many different configurations
/// and modes that are sometimes incomplete or incompatible. The flag aims at
/// providing guidance on what is actually considered a security issue. The flag
/// must be passed as first argument.
///
/// Note: The mode may be insufficient and/or incomplete. Passing this flag does
/// not guarantee a bug will be classified as a valid vulnerability. The V8 team
/// reserves the right to make the final determination on security impact during
/// triage. See docs/security/triaging.md.
/// Note: Unsafe-flag implications for `run_as_security_poc` and
/// `run_as_sandbox_security_poc` are defined near `disallow_unsafe_flags` above
/// so they take effect before `DISALLOW_UNSAFE_FLAG` implications.
pub const FLAGDEFAULT_run_as_security_poc: bool = false;

pub static FLAGDEFAULT_run_as_security_poc_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_run_as_security_poc);

/// Runs a program as sandbox security POC. This mode is used to determine
/// whether a bug in a program can lead to a sandbox violation. The mode enables
/// the memory corruption APIs and as such allows to directly modify untrusted V8
/// heap contents. V8 supports many different configurations and modes that are
/// sometimes incomplete or incompatible. The flag aims at providing guidance on
/// what is actually considered a security issue. The flag must be passed as
/// first argument.
///
/// Note: The mode may be insufficient and/or incomplete. Passing this flag does
/// not guarantee a bug will be classified as a valid vulnerability. The V8 team
/// reserves the right to make the final determination on security impact during
/// triage. See docs/security/triaging.md.
pub const FLAGDEFAULT_run_as_sandbox_security_poc: bool = false;

pub static FLAGDEFAULT_run_as_sandbox_security_poc_: rt::Const<bool> =
    rt::Const::new(FLAGDEFAULT_run_as_sandbox_security_poc);

pub const FLAGDEFAULT_verify_predictable: bool = false;

pub static FLAGDEFAULT_verify_predictable_: rt::Const<bool> = rt::Const::new(FLAGDEFAULT_verify_predictable);

impl FlagValues {
    pub const verify_predictable: FlagValue<bool> = FlagValue::<bool> { value_: false };
}

pub static FlagValues_verify_predictable_: rt::Const<FlagValue<bool>> = rt::Const::new(FlagValues::verify_predictable);

pub const FLAGDEFAULT_dump_allocations_digest_at_alloc: i32 = -1;

pub static FLAGDEFAULT_dump_allocations_digest_at_alloc_: rt::Const<i32> =
    rt::Const::new(FLAGDEFAULT_dump_allocations_digest_at_alloc);

impl FlagValues {
    pub const dump_allocations_digest_at_alloc: FlagValue<i32> = FlagValue::<i32> { value_: -1 };
}
