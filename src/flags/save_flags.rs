// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/save-flags.cc, src/flags/save-flags.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_Flag;
use crate::src::copies::lib::__optional::comparison::op_ne_bool_bool_0_optional_bool_ref;
use crate::src::flags::flags::{FlagValue, Flags, v8_flags};
use crate::src::flags::flags_impl::Flag;

impl SaveFlags {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).saved_flags_ = vector_Flag::new();
        (*this).SAVED_efficiency_mode = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_battery_saver_mode = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_memory_saver_mode = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_armv7 = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_vfp3 = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_32dregs = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_neon = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_sudiv = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_enable_armv8 = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).SAVED_testing_maybe_bool_flag = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        let all_flags = Flags();
        vector_Flag::__Cr_assign_T_T_319_1d1c1(&raw mut (*this).saved_flags_, all_flags.begin(), all_flags.end());
        for flag in rt::each(all_flags.begin(), all_flags.end()) {
            // Prevent {Flag} from freeing pre-existing owned strings during the scope;
            // ownership is restored in {~SaveFlags}.
            (*flag).owns_ptr_ = false;
        }
        //
        // Flags in all modes.
        //

        // Experimental features: Features that are still considered experimental and
        // which are not ready for fuzz testing should be defined using this macro. The
        // feature will then imply --experimental, which will indicate to the user that
        // they are running an experimental configuration of V8. Experimental features
        // are always disabled by default. When these features mature, the flag should
        // first turn into a regular feature flag (still disabled by default) and then
        // ideally be staged behind (for example) --future before being enabled by
        // default.
        (*this).SAVED_experimental = (*v8_flags.p()).experimental.value();
        (*this).SAVED_array_destructure_bytecode = (*v8_flags.p()).array_destructure_bytecode.value();
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        (*this).SAVED_test_only_unsafe = (*v8_flags.p()).test_only_unsafe.value();
        (*this).SAVED_disallow_unsafe_flags = (*v8_flags.p()).disallow_unsafe_flags.value();
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        (*this).SAVED_developer_only_features = (*v8_flags.p()).developer_only_features.value();
        (*this).SAVED_disallow_developer_only_features = (*v8_flags.p()).disallow_developer_only_features.value();
        (*this).SAVED_flag_processing_mode = (*v8_flags.p()).flag_processing_mode.value();
        // Flags for language modes and experimental language features.
        (*this).SAVED_use_strict = (*v8_flags.p()).use_strict.value();
        (*this).SAVED_trace_temporal = (*v8_flags.p()).trace_temporal.value();
        (*this).SAVED_js_postmessage_share_immutable_arraybuffer =
            (*v8_flags.p()).js_postmessage_share_immutable_arraybuffer.value();
        (*this).SAVED_builtin_subclassing = (*v8_flags.p()).builtin_subclassing.value();
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `SetSharedArrayBufferConstructorEnabledCallback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        (*this).SAVED_enable_sharedarraybuffer_per_context =
            (*v8_flags.p()).enable_sharedarraybuffer_per_context.value();
        (*this).SAVED_js_nonextensible_applies_to_private = (*v8_flags.p()).js_nonextensible_applies_to_private.value();
        (*this).SAVED_for_of_optimization = (*v8_flags.p()).for_of_optimization.value();
        (*this).SAVED_enable_queue_microtask = (*v8_flags.p()).enable_queue_microtask.value();
        (*this).SAVED_icu_timezone_data = (*v8_flags.p()).icu_timezone_data.value();
        (*this).SAVED_icu_datetime_compat_lang = (*v8_flags.p()).icu_datetime_compat_lang.value();
        (*this).SAVED_intl_date_time_pattern_generator_cache_eviction =
            (*v8_flags.p()).intl_date_time_pattern_generator_cache_eviction.value();
        (*this).SAVED_use_icu4x_normalizer = (*v8_flags.p()).use_icu4x_normalizer.value();
        (*this).SAVED_ecma402_icu4x_plural_rules = (*v8_flags.p()).ecma402_icu4x_plural_rules.value();
        (*this).SAVED_stress_snapshot = (*v8_flags.p()).stress_snapshot.value();
        (*this).SAVED_lite_mode = (*v8_flags.p()).lite_mode.value();
        (*this).SAVED_conservative_stack_scanning = (*v8_flags.p()).conservative_stack_scanning.value();
        (*this).SAVED_scavenger_conservative_object_pinning =
            (*v8_flags.p()).scavenger_conservative_object_pinning.value();
        (*this).SAVED_stress_scavenger_conservative_object_pinning =
            (*v8_flags.p()).stress_scavenger_conservative_object_pinning.value();
        (*this).SAVED_stress_scavenger_conservative_object_pinning_random =
            (*v8_flags.p()).stress_scavenger_conservative_object_pinning_random.value();
        (*this).SAVED_scavenger_precise_object_pinning = (*v8_flags.p()).scavenger_precise_object_pinning.value();
        (*this).SAVED_scavenger_updates_allocation_limit = (*v8_flags.p()).scavenger_updates_allocation_limit.value();
        (*this).SAVED_precise_object_pinning = (*v8_flags.p()).precise_object_pinning.value();
        (*this).SAVED_scavenger_promote_quarantined_pages = (*v8_flags.p()).scavenger_promote_quarantined_pages.value();
        (*this).SAVED_scavenger_chaos_mode = (*v8_flags.p()).scavenger_chaos_mode.value();
        (*this).SAVED_scavenger_chaos_mode_threshold = (*v8_flags.p()).scavenger_chaos_mode_threshold.value();
        (*this).SAVED_scavenger_high_survival_threshold = (*v8_flags.p()).scavenger_high_survival_threshold.value();
        (*this).SAVED_scavenger_high_survival_promotion = (*v8_flags.p()).scavenger_high_survival_promotion.value();
        (*this).SAVED_scavenger_fast_growth = (*v8_flags.p()).scavenger_fast_growth.value();
        (*this).SAVED_force_emit_interrupt_budget_checks = (*v8_flags.p()).force_emit_interrupt_budget_checks.value();
        (*this).SAVED_maglev = (*v8_flags.p()).maglev.value();
        (*this).SAVED_maglev_future = (*v8_flags.p()).maglev_future.value();
        (*this).SAVED_optimize_on_next_call_optimizes_to_maglev =
            (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.value();
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        (*this).SAVED_stress_maglev = (*v8_flags.p()).stress_maglev.value();
        (*this).SAVED_maglev_max_small_graph_size = (*v8_flags.p()).maglev_max_small_graph_size.value();
        (*this).SAVED_maglev_as_top_tier = (*v8_flags.p()).maglev_as_top_tier.value();
        (*this).SAVED_maglev_inlining = (*v8_flags.p()).maglev_inlining.value();
        (*this).SAVED_maglev_disable_builtin_reducers = (*v8_flags.p()).maglev_disable_builtin_reducers.value();
        (*this).SAVED_maglev_loop_peeling = (*v8_flags.p()).maglev_loop_peeling.value();
        (*this).SAVED_maglev_optimistic_peeled_loops = (*v8_flags.p()).maglev_optimistic_peeled_loops.value();
        (*this).SAVED_maglev_loop_peeling_max_size = (*v8_flags.p()).maglev_loop_peeling_max_size.value();
        (*this).SAVED_maglev_loop_peeling_max_size_cumulative =
            (*v8_flags.p()).maglev_loop_peeling_max_size_cumulative.value();
        (*this).SAVED_maglev_deopt_data_on_background = (*v8_flags.p()).maglev_deopt_data_on_background.value();
        (*this).SAVED_maglev_build_code_on_background = (*v8_flags.p()).maglev_build_code_on_background.value();
        (*this).SAVED_maglev_destroy_on_background = (*v8_flags.p()).maglev_destroy_on_background.value();
        (*this).SAVED_maglev_inline_api_calls = (*v8_flags.p()).maglev_inline_api_calls.value();
        (*this).SAVED_maglev_cons_string_elision = (*v8_flags.p()).maglev_cons_string_elision.value();
        (*this).SAVED_maglev_poly_calls = (*v8_flags.p()).maglev_poly_calls.value();
        (*this).SAVED_maglev_truncation = (*v8_flags.p()).maglev_truncation.value();
        (*this).SAVED_trace_maglev_truncation = (*v8_flags.p()).trace_maglev_truncation.value();
        (*this).SAVED_turbolev_truncated_int32_phis = (*v8_flags.p()).turbolev_truncated_int32_phis.value();
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        (*this).SAVED_maglev_range_analysis = (*v8_flags.p()).maglev_range_analysis.value();
        (*this).SAVED_trace_maglev_range_analysis = (*v8_flags.p()).trace_maglev_range_analysis.value();
        (*this).SAVED_trace_maglev_kna = (*v8_flags.p()).trace_maglev_kna.value();
        (*this).SAVED_maglev_use_unreliable_maps = (*v8_flags.p()).maglev_use_unreliable_maps.value();
        (*this).SAVED_maglev_range_verification = (*v8_flags.p()).maglev_range_verification.value();
        (*this).SAVED_maglev_verify_dominance = (*v8_flags.p()).maglev_verify_dominance.value();
        (*this).SAVED_concurrent_maglev_max_threads = (*v8_flags.p()).concurrent_maglev_max_threads.value();
        (*this).SAVED_concurrent_maglev_high_priority_threads =
            (*v8_flags.p()).concurrent_maglev_high_priority_threads.value();
        (*this).SAVED_max_maglev_inline_depth = (*v8_flags.p()).max_maglev_inline_depth.value();
        (*this).SAVED_max_maglev_hard_inline_depth = (*v8_flags.p()).max_maglev_hard_inline_depth.value();
        (*this).SAVED_max_maglev_inlined_bytecode_size = (*v8_flags.p()).max_maglev_inlined_bytecode_size.value();
        (*this).SAVED_max_maglev_inlined_bytecode_size_cumulative =
            (*v8_flags.p()).max_maglev_inlined_bytecode_size_cumulative.value();
        (*this).SAVED_max_maglev_inlined_bytecode_size_small_total =
            (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_total.value();
        (*this).SAVED_max_maglev_inlined_bytecode_size_small =
            (*v8_flags.p()).max_maglev_inlined_bytecode_size_small.value();
        (*this).SAVED_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out =
            (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value();
        (*this).SAVED_min_maglev_inlining_frequency = (*v8_flags.p()).min_maglev_inlining_frequency.value();
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        (*this).SAVED_max_turbolev_inline_depth = (*v8_flags.p()).max_turbolev_inline_depth.value();
        (*this).SAVED_maglev_reuse_stack_slots = (*v8_flags.p()).maglev_reuse_stack_slots.value();
        (*this).SAVED_maglev_untagged_phis = (*v8_flags.p()).maglev_untagged_phis.value();
        (*this).SAVED_maglev_untagged_phis_bisect_limit = (*v8_flags.p()).maglev_untagged_phis_bisect_limit.value();
        (*this).SAVED_turbolev_untagged_phis = (*v8_flags.p()).turbolev_untagged_phis.value();
        (*this).SAVED_maglev_hoist_osr_value_phi_untagging =
            (*v8_flags.p()).maglev_hoist_osr_value_phi_untagging.value();
        (*this).SAVED_maglev_speculative_hoist_phi_untagging =
            (*v8_flags.p()).maglev_speculative_hoist_phi_untagging.value();
        (*this).SAVED_maglev_cse = (*v8_flags.p()).maglev_cse.value();
        (*this).SAVED_maglev_non_eager_inlining = (*v8_flags.p()).maglev_non_eager_inlining.value();
        (*this).SAVED_turbolev_non_eager_inlining = (*v8_flags.p()).turbolev_non_eager_inlining.value();
        (*this).SAVED_turbolev_non_eager_loop_peeling = (*v8_flags.p()).turbolev_non_eager_loop_peeling.value();
        (*this).SAVED_turbolev_eager_loop_peeling_osr = (*v8_flags.p()).turbolev_eager_loop_peeling_osr.value();
        (*this).SAVED_turbolev_trace_loop_peeling = (*v8_flags.p()).turbolev_trace_loop_peeling.value();
        (*this).SAVED_maglev_filter = (*v8_flags.p()).maglev_filter.value();
        (*this).SAVED_maglev_print_filter = (*v8_flags.p()).maglev_print_filter.value();
        (*this).SAVED_maglev_assert = (*v8_flags.p()).maglev_assert.value();
        (*this).SAVED_maglev_assert_types = (*v8_flags.p()).maglev_assert_types.value();
        (*this).SAVED_maglev_break_on_entry = (*v8_flags.p()).maglev_break_on_entry.value();
        (*this).SAVED_maglev_print_bytecode = (*v8_flags.p()).maglev_print_bytecode.value();
        (*this).SAVED_maglev_print_feedback = (*v8_flags.p()).maglev_print_feedback.value();
        (*this).SAVED_maglev_print_inlined = (*v8_flags.p()).maglev_print_inlined.value();
        (*this).SAVED_maglev_print_provenance = (*v8_flags.p()).maglev_print_provenance.value();
        (*this).SAVED_print_maglev_code = (*v8_flags.p()).print_maglev_code.value();
        (*this).SAVED_trace_with_compilation_id = (*v8_flags.p()).trace_with_compilation_id.value();
        (*this).SAVED_trace_maglev_graph_building = (*v8_flags.p()).trace_maglev_graph_building.value();
        (*this).SAVED_trace_maglev_graph_optimizer = (*v8_flags.p()).trace_maglev_graph_optimizer.value();
        (*this).SAVED_trace_maglev_loop_speeling = (*v8_flags.p()).trace_maglev_loop_speeling.value();
        (*this).SAVED_trace_maglev_inlining = (*v8_flags.p()).trace_maglev_inlining.value();
        (*this).SAVED_trace_maglev_kna_processor = (*v8_flags.p()).trace_maglev_kna_processor.value();
        (*this).SAVED_trace_maglev_scope_info = (*v8_flags.p()).trace_maglev_scope_info.value();
        (*this).SAVED_trace_maglev = (*v8_flags.p()).trace_maglev.value();
        (*this).SAVED_trace_maglev_file_prefix = (*v8_flags.p()).trace_maglev_file_prefix.value();
        (*this).SAVED_print_maglev_deopt_verbose = (*v8_flags.p()).print_maglev_deopt_verbose.value();
        (*this).SAVED_print_maglev_graph = (*v8_flags.p()).print_maglev_graph.value();
        (*this).SAVED_print_maglev_graphs = (*v8_flags.p()).print_maglev_graphs.value();
        (*this).SAVED_trace_maglev_phi_untagging = (*v8_flags.p()).trace_maglev_phi_untagging.value();
        (*this).SAVED_trace_maglev_regalloc = (*v8_flags.p()).trace_maglev_regalloc.value();
        (*this).SAVED_maglev_stats = (*v8_flags.p()).maglev_stats.value();
        (*this).SAVED_maglev_stats_nvp = (*v8_flags.p()).maglev_stats_nvp.value();
        // TODO(v8:7700): Remove once stable.
        (*this).SAVED_maglev_function_context_specialization =
            (*v8_flags.p()).maglev_function_context_specialization.value();
        (*this).SAVED_additive_safe_int_feedback = (*v8_flags.p()).additive_safe_int_feedback.value();
        (*this).SAVED_turbolev_additive_safe_int_feedback = (*v8_flags.p()).turbolev_additive_safe_int_feedback.value();
        (*this).SAVED_enable_enumerated_keyed_access_bytecode =
            (*v8_flags.p()).enable_enumerated_keyed_access_bytecode.value();
        (*this).SAVED_script_context_cells = (*v8_flags.p()).script_context_cells.value();
        (*this).SAVED_function_context_cells = (*v8_flags.p()).function_context_cells.value();
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        (*this).SAVED_function_context_cells_max_size = (*v8_flags.p()).function_context_cells_max_size.value();
        (*this).SAVED_empty_context_extension_dep = (*v8_flags.p()).empty_context_extension_dep.value();
        (*this).SAVED_json_stringify_fast_path = (*v8_flags.p()).json_stringify_fast_path.value();
        (*this).SAVED_json_parse_max_heuristically_internalized_strings =
            (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.value();
        (*this).SAVED_trace_json_parse_internalization = (*v8_flags.p()).trace_json_parse_internalization.value();
        // TODO(jgruber): Remove this flag.
        (*this).SAVED_cache_property_key_string_adds = (*v8_flags.p()).cache_property_key_string_adds.value();
        (*this).SAVED_smi_string_cache_size = (*v8_flags.p()).smi_string_cache_size.value();
        (*this).SAVED_double_string_cache_size = (*v8_flags.p()).double_string_cache_size.value();
        (*this).SAVED_trace_number_string_cache = (*v8_flags.p()).trace_number_string_cache.value();
        (*this).SAVED_maglev_inline_date_accessors = (*v8_flags.p()).maglev_inline_date_accessors.value();
        (*this).SAVED_turbofan_inline_date_accessors = (*v8_flags.p()).turbofan_inline_date_accessors.value();
        (*this).SAVED_inline_date_accessors = (*v8_flags.p()).inline_date_accessors.value();
        (*this).SAVED_extensible_ro_snapshot = (*v8_flags.p()).extensible_ro_snapshot.value();
        (*this).SAVED_max_opt = (*v8_flags.p()).max_opt.value();
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        (*this).SAVED_efficiency_mode = (*v8_flags.p()).efficiency_mode.value();
        (*this).SAVED_battery_saver_mode = (*v8_flags.p()).battery_saver_mode.value();
        (*this).SAVED_memory_saver_mode = (*v8_flags.p()).memory_saver_mode.value();
        (*this).SAVED_efficiency_mode_disable_turbofan = (*v8_flags.p()).efficiency_mode_disable_turbofan.value();
        (*this).SAVED_efficiency_mode_delay_turbofan_multiply =
            (*v8_flags.p()).efficiency_mode_delay_turbofan_multiply.value();
        // Flag to select wasm trace mark type
        (*this).SAVED_wasm_trace_native = (*v8_flags.p()).wasm_trace_native.value();
        (*this).SAVED_jitless = (*v8_flags.p()).jitless.value();
        (*this).SAVED_disable_optimizing_compilers = (*v8_flags.p()).disable_optimizing_compilers.value();
        (*this).SAVED_memory_protection_keys = (*v8_flags.p()).memory_protection_keys.value();
        (*this).SAVED_force_memory_protection_keys = (*v8_flags.p()).force_memory_protection_keys.value();
        (*this).SAVED_assert_types = (*v8_flags.p()).assert_types.value();
        (*this).SAVED_turboshaft_assert_types = (*v8_flags.p()).turboshaft_assert_types.value();
        // Enable verification of SimplifiedLowering in debug builds.
        (*this).SAVED_verify_simplified_lowering = (*v8_flags.p()).verify_simplified_lowering.value();
        (*this).SAVED_trace_compilation_dependencies = (*v8_flags.p()).trace_compilation_dependencies.value();
        (*this).SAVED_unmap_holes = (*v8_flags.p()).unmap_holes.value();
        // Flags for experimental implementation features.
        (*this).SAVED_page_promotion = (*v8_flags.p()).page_promotion.value();
        (*this).SAVED_page_promotion_on_evacuation_failure =
            (*v8_flags.p()).page_promotion_on_evacuation_failure.value();
        (*this).SAVED_page_promotion_threshold = (*v8_flags.p()).page_promotion_threshold.value();
        (*this).SAVED_minor_ms_page_promotion_threshold = (*v8_flags.p()).minor_ms_page_promotion_threshold.value();
        (*this).SAVED_minor_ms_page_promotion_max_lab_threshold =
            (*v8_flags.p()).minor_ms_page_promotion_max_lab_threshold.value();
        (*this).SAVED_minor_ms_max_page_age = (*v8_flags.p()).minor_ms_max_page_age.value();
        (*this).SAVED_trace_page_promotions = (*v8_flags.p()).trace_page_promotions.value();
        (*this).SAVED_trace_resize_large_object = (*v8_flags.p()).trace_resize_large_object.value();
        (*this).SAVED_track_field_types = (*v8_flags.p()).track_field_types.value();
        (*this).SAVED_trace_block_coverage = (*v8_flags.p()).trace_block_coverage.value();
        (*this).SAVED_trace_protector_invalidation = (*v8_flags.p()).trace_protector_invalidation.value();
        (*this).SAVED_zero_unused_memory = (*v8_flags.p()).zero_unused_memory.value();
        (*this).SAVED_high_end_android = (*v8_flags.p()).high_end_android.value();
        (*this).SAVED_high_end_android_physical_memory_threshold =
            (*v8_flags.p()).high_end_android_physical_memory_threshold.value();
        // Flags for data representation optimizations
        (*this).SAVED_unbox_double_arrays = (*v8_flags.p()).unbox_double_arrays.value();
        // Tiering: Sparkplug / feedback vector allocation.
        (*this).SAVED_invocation_count_for_feedback_allocation =
            (*v8_flags.p()).invocation_count_for_feedback_allocation.value();
        (*this).SAVED_invocation_count_for_maglev = (*v8_flags.p()).invocation_count_for_maglev.value();
        (*this).SAVED_invocation_count_for_maglev_osr = (*v8_flags.p()).invocation_count_for_maglev_osr.value();
        (*this).SAVED_osr_from_maglev = (*v8_flags.p()).osr_from_maglev.value();
        (*this).SAVED_osr_from_maglev_interrupt_scale_factor =
            (*v8_flags.p()).osr_from_maglev_interrupt_scale_factor.value();
        (*this).SAVED_always_osr_from_maglev = (*v8_flags.p()).always_osr_from_maglev.value();
        // Tiering: Turbofan.
        (*this).SAVED_invocation_count_for_turbofan = (*v8_flags.p()).invocation_count_for_turbofan.value();
        (*this).SAVED_invocation_count_for_osr = (*v8_flags.p()).invocation_count_for_osr.value();
        (*this).SAVED_invocation_count_for_osr_factor_while_tiering_in_progress =
            (*v8_flags.p()).invocation_count_for_osr_factor_while_tiering_in_progress.value();
        (*this).SAVED_osr_to_tierup = (*v8_flags.p()).osr_to_tierup.value();
        (*this).SAVED_minimum_invocations_after_ic_update = (*v8_flags.p()).minimum_invocations_after_ic_update.value();
        (*this).SAVED_minimum_invocations_before_optimization =
            (*v8_flags.p()).minimum_invocations_before_optimization.value();
        // Tiering: JIT fuzzing.
        //
        // When --jit-fuzzing is enabled, various tiering related thresholds are
        // lowered so that the different JIT tiers are reached roughly within a few
        // dozen executions of the code instead of a few hundred or thousand. As a rule
        // of thumb, aiming for things to happen 5x to 10x sooner in this mode than
        // they otherwise would is probably not unreasonable.
        //
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        (*this).SAVED_jit_fuzzing = (*v8_flags.p()).jit_fuzzing.value();
        (*this).SAVED_use_std_math_pow = (*v8_flags.p()).use_std_math_pow.value();
        // Flags for inline caching and feedback vectors.
        (*this).SAVED_use_ic = (*v8_flags.p()).use_ic.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        (*this).SAVED_lazy_feedback_allocation = (*v8_flags.p()).lazy_feedback_allocation.value();
        (*this).SAVED_stress_ic = (*v8_flags.p()).stress_ic.value();
        // Flags for Ignition.
        (*this).SAVED_ignition_elide_noneffectful_bytecodes =
            (*v8_flags.p()).ignition_elide_noneffectful_bytecodes.value();
        (*this).SAVED_ignition_reo = (*v8_flags.p()).ignition_reo.value();
        (*this).SAVED_ignition_filter_expression_positions =
            (*v8_flags.p()).ignition_filter_expression_positions.value();
        (*this).SAVED_ignition_share_named_property_feedback =
            (*v8_flags.p()).ignition_share_named_property_feedback.value();
        (*this).SAVED_ignition_elide_redundant_tdz_checks = (*v8_flags.p()).ignition_elide_redundant_tdz_checks.value();
        (*this).SAVED_print_bytecode = (*v8_flags.p()).print_bytecode.value();
        (*this).SAVED_enable_lazy_source_positions = (*v8_flags.p()).enable_lazy_source_positions.value();
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        (*this).SAVED_stress_lazy_source_positions = (*v8_flags.p()).stress_lazy_source_positions.value();
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        (*this).SAVED_stress_lazy = (*v8_flags.p()).stress_lazy.value();
        (*this).SAVED_print_bytecode_filter = (*v8_flags.p()).print_bytecode_filter.value();
        (*this).SAVED_omit_default_ctors = (*v8_flags.p()).omit_default_ctors.value();
        (*this).SAVED_trace_ignition_codegen = (*v8_flags.p()).trace_ignition_codegen.value();
        (*this).SAVED_trace_track_allocation_sites = (*v8_flags.p()).trace_track_allocation_sites.value();
        (*this).SAVED_trace_migration = (*v8_flags.p()).trace_migration.value();
        (*this).SAVED_trace_generalization = (*v8_flags.p()).trace_generalization.value();
        // Flags for Sparkplug

        (*this).SAVED_sparkplug = (*v8_flags.p()).sparkplug.value();
        (*this).SAVED_always_sparkplug = (*v8_flags.p()).always_sparkplug.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        (*this).SAVED_baseline_batch_compilation = (*v8_flags.p()).baseline_batch_compilation.value();
        (*this).SAVED_concurrent_sparkplug = (*v8_flags.p()).concurrent_sparkplug.value();
        (*this).SAVED_concurrent_sparkplug_max_threads = (*v8_flags.p()).concurrent_sparkplug_max_threads.value();
        (*this).SAVED_concurrent_sparkplug_high_priority_threads =
            (*v8_flags.p()).concurrent_sparkplug_high_priority_threads.value();
        (*this).SAVED_sparkplug_filter = (*v8_flags.p()).sparkplug_filter.value();
        (*this).SAVED_sparkplug_needs_short_builtins = (*v8_flags.p()).sparkplug_needs_short_builtins.value();
        (*this).SAVED_baseline_batch_compilation_threshold =
            (*v8_flags.p()).baseline_batch_compilation_threshold.value();
        (*this).SAVED_trace_baseline = (*v8_flags.p()).trace_baseline.value();
        (*this).SAVED_trace_baseline_batch_compilation = (*v8_flags.p()).trace_baseline_batch_compilation.value();
        // Internalize into a shared string table in the shared isolate
        (*this).SAVED_shared_strings = (*v8_flags.p()).shared_strings.value();
        (*this).SAVED_initial_shared_heap_size = (*v8_flags.p()).initial_shared_heap_size.value();
        (*this).SAVED_max_shared_heap_size = (*v8_flags.p()).max_shared_heap_size.value();
        (*this).SAVED_concurrent_builtin_generation = (*v8_flags.p()).concurrent_builtin_generation.value();
        // Flags for concurrent recompilation.
        (*this).SAVED_concurrent_recompilation = (*v8_flags.p()).concurrent_recompilation.value();
        (*this).SAVED_trace_concurrent_recompilation = (*v8_flags.p()).trace_concurrent_recompilation.value();
        (*this).SAVED_concurrent_recompilation_queue_length =
            (*v8_flags.p()).concurrent_recompilation_queue_length.value();
        (*this).SAVED_concurrent_recompilation_delay = (*v8_flags.p()).concurrent_recompilation_delay.value();
        (*this).SAVED_concurrent_recompilation_front_running =
            (*v8_flags.p()).concurrent_recompilation_front_running.value();
        (*this).SAVED_concurrent_turbofan_max_threads = (*v8_flags.p()).concurrent_turbofan_max_threads.value();
        (*this).SAVED_stress_concurrent_inlining = (*v8_flags.p()).stress_concurrent_inlining.value();
        (*this).SAVED_maglev_overwrite_budget = (*v8_flags.p()).maglev_overwrite_budget.value();
        (*this).SAVED_maglev_overwrite_osr_budget = (*v8_flags.p()).maglev_overwrite_osr_budget.value();
        (*this).SAVED_stress_concurrent_inlining_attach_code =
            (*v8_flags.p()).stress_concurrent_inlining_attach_code.value();
        (*this).SAVED_max_serializer_nesting = (*v8_flags.p()).max_serializer_nesting.value();
        (*this).SAVED_trace_heap_broker_verbose = (*v8_flags.p()).trace_heap_broker_verbose.value();
        (*this).SAVED_trace_heap_broker = (*v8_flags.p()).trace_heap_broker.value();
        // Flags for stress-testing the compiler.
        (*this).SAVED_stress_runs = (*v8_flags.p()).stress_runs.value();
        (*this).SAVED_deopt_every_n_times = (*v8_flags.p()).deopt_every_n_times.value();
        (*this).SAVED_print_deopt_stress = (*v8_flags.p()).print_deopt_stress.value();
        (*this).SAVED_disable_loop_stack_checks = (*v8_flags.p()).disable_loop_stack_checks.value();
        // Flags for TurboFan.

        (*this).SAVED_turbofan = (*v8_flags.p()).turbofan.value();
        (*this).SAVED_turbo_wasm_address_reassociation = (*v8_flags.p()).turbo_wasm_address_reassociation.value();
        (*this).SAVED_concurrent_turbo_tracing = (*v8_flags.p()).concurrent_turbo_tracing.value();
        (*this).SAVED_optimize_maglev_optimizes_to_turbofan =
            (*v8_flags.p()).optimize_maglev_optimizes_to_turbofan.value();
        (*this).SAVED_turbo_filter = (*v8_flags.p()).turbo_filter.value();
        (*this).SAVED_trace_turbo = (*v8_flags.p()).trace_turbo.value();
        (*this).SAVED_trace_turbo_path = (*v8_flags.p()).trace_turbo_path.value();
        (*this).SAVED_trace_turbo_filter = (*v8_flags.p()).trace_turbo_filter.value();
        (*this).SAVED_trace_turbo_graph = (*v8_flags.p()).trace_turbo_graph.value();
        (*this).SAVED_trace_turbo_scheduled = (*v8_flags.p()).trace_turbo_scheduled.value();
        (*this).SAVED_trace_turbo_file_prefix = (*v8_flags.p()).trace_turbo_file_prefix.value();
        (*this).SAVED_trace_turbo_cfg_file = (*v8_flags.p()).trace_turbo_cfg_file.value();
        (*this).SAVED_trace_turbo_types = (*v8_flags.p()).trace_turbo_types.value();
        (*this).SAVED_trace_turbo_scheduler = (*v8_flags.p()).trace_turbo_scheduler.value();
        (*this).SAVED_trace_turbo_reduction = (*v8_flags.p()).trace_turbo_reduction.value();
        (*this).SAVED_trace_turbo_bailouts = (*v8_flags.p()).trace_turbo_bailouts.value();
        (*this).SAVED_trace_turbo_stack_accesses = (*v8_flags.p()).trace_turbo_stack_accesses.value();
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        (*this).SAVED_fuzzing_and_concurrent_recompilation =
            (*v8_flags.p()).fuzzing_and_concurrent_recompilation.value();
        (*this).SAVED_turbo_verify = (*v8_flags.p()).turbo_verify.value();
        (*this).SAVED_turbo_verify_machine_graph = (*v8_flags.p()).turbo_verify_machine_graph.value();
        (*this).SAVED_trace_verify_csa = (*v8_flags.p()).trace_verify_csa.value();
        (*this).SAVED_csa_trap_on_node = (*v8_flags.p()).csa_trap_on_node.value();
        (*this).SAVED_builtins_effects_src = (*v8_flags.p()).builtins_effects_src.value();
        (*this).SAVED_turbo_stats = (*v8_flags.p()).turbo_stats.value();
        (*this).SAVED_turbo_stats_nvp = (*v8_flags.p()).turbo_stats_nvp.value();
        (*this).SAVED_turbo_stats_wasm = (*v8_flags.p()).turbo_stats_wasm.value();
        (*this).SAVED_turbo_inlining = (*v8_flags.p()).turbo_inlining.value();
        (*this).SAVED_forin_enumerator_holder = (*v8_flags.p()).forin_enumerator_holder.value();
        (*this).SAVED_turbo_elide_frames = (*v8_flags.p()).turbo_elide_frames.value();
        (*this).SAVED_max_inlined_bytecode_size = (*v8_flags.p()).max_inlined_bytecode_size.value();
        // {max_inlined_bytecode_size_cumulative} and
        // {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
        // case. By being not too high, we ensure that Turbofan compilation doesn't take
        // too long.
        // Still, inlining very small functions is usually very beneficial (removes call
        // overhead, enable better load elimination and escape analysis, removes heap
        // number allocations...), so small functions usually ignore the limits above
        // and use {max_inlined_bytecode_size_small_total} instead.
        (*this).SAVED_max_inlined_bytecode_size_cumulative =
            (*v8_flags.p()).max_inlined_bytecode_size_cumulative.value();
        (*this).SAVED_max_inlined_bytecode_size_absolute = (*v8_flags.p()).max_inlined_bytecode_size_absolute.value();
        (*this).SAVED_max_inlined_bytecode_size_small_total =
            (*v8_flags.p()).max_inlined_bytecode_size_small_total.value();
        (*this).SAVED_reserve_inline_budget_scale_factor = (*v8_flags.p()).reserve_inline_budget_scale_factor.value();
        (*this).SAVED_max_inlined_bytecode_size_small = (*v8_flags.p()).max_inlined_bytecode_size_small.value();
        (*this).SAVED_max_inlined_bytecode_size_small_with_heapnum_in_out =
            (*v8_flags.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.value();
        (*this).SAVED_max_optimized_bytecode_size = (*v8_flags.p()).max_optimized_bytecode_size.value();
        (*this).SAVED_max_maglev_optimized_bytecode_size = (*v8_flags.p()).max_maglev_optimized_bytecode_size.value();
        (*this).SAVED_min_inlining_frequency = (*v8_flags.p()).min_inlining_frequency.value();
        (*this).SAVED_stress_inline = (*v8_flags.p()).stress_inline.value();
        (*this).SAVED_trace_turbo_inlining = (*v8_flags.p()).trace_turbo_inlining.value();
        (*this).SAVED_turbo_inline_array_builtins = (*v8_flags.p()).turbo_inline_array_builtins.value();
        (*this).SAVED_use_osr = (*v8_flags.p()).use_osr.value();
        (*this).SAVED_maglev_osr = (*v8_flags.p()).maglev_osr.value();
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        (*this).SAVED_max_maglev_eager_inlined_bytecode_size =
            (*v8_flags.p()).max_maglev_eager_inlined_bytecode_size.value();
        (*this).SAVED_max_turbolev_eager_inlined_bytecode_size =
            (*v8_flags.p()).max_turbolev_eager_inlined_bytecode_size.value();
        (*this).SAVED_concurrent_osr = (*v8_flags.p()).concurrent_osr.value();
        (*this).SAVED_maglev_allocation_folding = (*v8_flags.p()).maglev_allocation_folding.value();
        (*this).SAVED_maglev_escape_analysis = (*v8_flags.p()).maglev_escape_analysis.value();
        (*this).SAVED_trace_maglev_escape_analysis = (*v8_flags.p()).trace_maglev_escape_analysis.value();
        (*this).SAVED_trace_osr = (*v8_flags.p()).trace_osr.value();
        (*this).SAVED_log_or_trace_osr = (*v8_flags.p()).log_or_trace_osr.value();
        (*this).SAVED_analyze_environment_liveness = (*v8_flags.p()).analyze_environment_liveness.value();
        (*this).SAVED_trace_environment_liveness = (*v8_flags.p()).trace_environment_liveness.value();
        (*this).SAVED_turbo_load_elimination = (*v8_flags.p()).turbo_load_elimination.value();
        (*this).SAVED_trace_turbo_load_elimination = (*v8_flags.p()).trace_turbo_load_elimination.value();
        (*this).SAVED_turbo_profiling = (*v8_flags.p()).turbo_profiling.value();
        (*this).SAVED_turbo_profiling_verbose = (*v8_flags.p()).turbo_profiling_verbose.value();
        (*this).SAVED_turbo_profiling_output = (*v8_flags.p()).turbo_profiling_output.value();
        (*this).SAVED_reorder_builtins = (*v8_flags.p()).reorder_builtins.value();
        (*this).SAVED_abort_on_bad_builtin_profile_data = (*v8_flags.p()).abort_on_bad_builtin_profile_data.value();
        (*this).SAVED_warn_about_builtin_profile_data = (*v8_flags.p()).warn_about_builtin_profile_data.value();
        (*this).SAVED_dump_builtins_hashes_to_file = (*v8_flags.p()).dump_builtins_hashes_to_file.value();
        (*this).SAVED_turbo_verify_allocation = (*v8_flags.p()).turbo_verify_allocation.value();
        (*this).SAVED_turbo_move_optimization = (*v8_flags.p()).turbo_move_optimization.value();
        (*this).SAVED_turbo_jt = (*v8_flags.p()).turbo_jt.value();
        (*this).SAVED_turbo_loop_peeling = (*v8_flags.p()).turbo_loop_peeling.value();
        (*this).SAVED_turbo_loop_variable = (*v8_flags.p()).turbo_loop_variable.value();
        (*this).SAVED_turbo_loop_rotation = (*v8_flags.p()).turbo_loop_rotation.value();
        (*this).SAVED_turbo_cf_optimization = (*v8_flags.p()).turbo_cf_optimization.value();
        (*this).SAVED_turbo_escape = (*v8_flags.p()).turbo_escape.value();
        (*this).SAVED_turbo_allocation_folding = (*v8_flags.p()).turbo_allocation_folding.value();
        (*this).SAVED_turbo_instruction_scheduling = (*v8_flags.p()).turbo_instruction_scheduling.value();
        (*this).SAVED_experimental_turbo_instruction_scheduling =
            (*v8_flags.p()).experimental_turbo_instruction_scheduling.value();
        (*this).SAVED_turbo_stress_instruction_scheduling = (*v8_flags.p()).turbo_stress_instruction_scheduling.value();
        (*this).SAVED_trace_turbo_instruction_scheduling = (*v8_flags.p()).trace_turbo_instruction_scheduling.value();
        (*this).SAVED_turbo_store_elimination = (*v8_flags.p()).turbo_store_elimination.value();
        (*this).SAVED_trace_store_elimination = (*v8_flags.p()).trace_store_elimination.value();
        (*this).SAVED_turbo_rewrite_far_jumps = (*v8_flags.p()).turbo_rewrite_far_jumps.value();
        (*this).SAVED_stress_gc_during_compilation = (*v8_flags.p()).stress_gc_during_compilation.value();
        (*this).SAVED_turbo_fast_api_calls = (*v8_flags.p()).turbo_fast_api_calls.value();
        (*this).SAVED_fast_api_allow_float_in_sim = (*v8_flags.p()).fast_api_allow_float_in_sim.value();
        (*this).SAVED_turbo_inline_js_wasm_calls = (*v8_flags.p()).turbo_inline_js_wasm_calls.value();
        (*this).SAVED_turbo_optimize_inlined_js_wasm_wrappers =
            (*v8_flags.p()).turbo_optimize_inlined_js_wasm_wrappers.value();
        (*this).SAVED_turbo_optimize_apply = (*v8_flags.p()).turbo_optimize_apply.value();
        (*this).SAVED_turbo_optimize_math_minmax = (*v8_flags.p()).turbo_optimize_math_minmax.value();
        (*this).SAVED_turboshaft = (*v8_flags.p()).turboshaft.value();
        (*this).SAVED_turboshaft_enable_debug_features = (*v8_flags.p()).turboshaft_enable_debug_features.value();
        (*this).SAVED_turboshaft_wasm_load_elimination = (*v8_flags.p()).turboshaft_wasm_load_elimination.value();
        (*this).SAVED_wasm_in_js_inlining_body = (*v8_flags.p()).wasm_in_js_inlining_body.value();
        (*this).SAVED_wasm_in_js_inlining_wrapper = (*v8_flags.p()).wasm_in_js_inlining_wrapper.value();
        (*this).SAVED_wasm_in_js_inlining_opt = (*v8_flags.p()).wasm_in_js_inlining_opt.value();
        (*this).SAVED_turboshaft_load_elimination = (*v8_flags.p()).turboshaft_load_elimination.value();
        (*this).SAVED_turboshaft_loop_unrolling = (*v8_flags.p()).turboshaft_loop_unrolling.value();
        (*this).SAVED_turboshaft_loop_optimization = (*v8_flags.p()).turboshaft_loop_optimization.value();
        (*this).SAVED_turboshaft_random_rescheduling = (*v8_flags.p()).turboshaft_random_rescheduling.value();
        (*this).SAVED_turboshaft_string_concat_escape_analysis =
            (*v8_flags.p()).turboshaft_string_concat_escape_analysis.value();
        (*this).SAVED_turboshaft_max_inline_string_equal_length =
            (*v8_flags.p()).turboshaft_max_inline_string_equal_length.value();
        (*this).SAVED_turboshaft_trusted_load_elimination = (*v8_flags.p()).turboshaft_trusted_load_elimination.value();
        (*this).SAVED_turboshaft_typed_optimizations = (*v8_flags.p()).turboshaft_typed_optimizations.value();
        (*this).SAVED_turbolev = (*v8_flags.p()).turbolev.value();
        (*this).SAVED_print_turbolev_frontend = (*v8_flags.p()).print_turbolev_frontend.value();
        (*this).SAVED_turbolev_phase_filter = (*v8_flags.p()).turbolev_phase_filter.value();
        (*this).SAVED_print_turbolev_inline_functions = (*v8_flags.p()).print_turbolev_inline_functions.value();
        (*this).SAVED_turbolev_future = (*v8_flags.p()).turbolev_future.value();
        (*this).SAVED_turbolev_escape_analysis = (*v8_flags.p()).turbolev_escape_analysis.value();
        (*this).SAVED_trace_turbolev_escape_analysis = (*v8_flags.p()).trace_turbolev_escape_analysis.value();
        (*this).SAVED_typed_array_length_loading = (*v8_flags.p()).typed_array_length_loading.value();
        (*this).SAVED_deduplicate_heap_number_requests = (*v8_flags.p()).deduplicate_heap_number_requests.value();
        (*this).SAVED_profile_guided_optimization = (*v8_flags.p()).profile_guided_optimization.value();
        (*this).SAVED_profile_guided_optimization_for_empty_feedback_vector =
            (*v8_flags.p()).profile_guided_optimization_for_empty_feedback_vector.value();
        (*this).SAVED_invocation_count_for_early_optimization =
            (*v8_flags.p()).invocation_count_for_early_optimization.value();
        (*this).SAVED_invocation_count_for_maglev_with_delay =
            (*v8_flags.p()).invocation_count_for_maglev_with_delay.value();
        // Favor memory over execution speed.
        (*this).SAVED_optimize_for_size = (*v8_flags.p()).optimize_for_size.value();
        (*this).SAVED_reopt_after_lazy_deopts = (*v8_flags.p()).reopt_after_lazy_deopts.value();
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        (*this).SAVED_verify_get_js_builtin_state = (*v8_flags.p()).verify_get_js_builtin_state.value();
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        (*this).SAVED_experimental_fuzzing = (*v8_flags.p()).experimental_fuzzing.value();
        (*this).SAVED_future = (*v8_flags.p()).future.value();
        (*this).SAVED_harmony = (*v8_flags.p()).harmony.value();
        (*this).SAVED_js_staging = (*v8_flags.p()).js_staging.value();
        (*this).SAVED_wasm_staging = (*v8_flags.p()).wasm_staging.value();
        (*this).SAVED_js_shipping = (*v8_flags.p()).js_shipping.value();
        (*this).SAVED_harmony_shipping = (*v8_flags.p()).harmony_shipping.value();
        (*this).SAVED_harmony_shadow_realm = (*v8_flags.p()).harmony_shadow_realm.value();
        (*this).SAVED_harmony_intl_best_fit_matcher = (*v8_flags.p()).harmony_intl_best_fit_matcher.value();
        (*this).SAVED_js_decorators = (*v8_flags.p()).js_decorators.value();
        (*this).SAVED_js_source_phase_imports = (*v8_flags.p()).js_source_phase_imports.value();
        (*this).SAVED_sparkplug_inline_smi = (*v8_flags.p()).sparkplug_inline_smi.value();
        (*this).SAVED_wasm_instruction_tracing = (*v8_flags.p()).wasm_instruction_tracing.value();
        (*this).SAVED_wasm_shared = (*v8_flags.p()).wasm_shared.value();
        (*this).SAVED_wasm_fp16 = (*v8_flags.p()).wasm_fp16.value();
        (*this).SAVED_wasm_memory_control = (*v8_flags.p()).wasm_memory_control.value();
        (*this).SAVED_wasm_wasmfx = (*v8_flags.p()).wasm_wasmfx.value();
        (*this).SAVED_wasm_compilation_hints = (*v8_flags.p()).wasm_compilation_hints.value();
        (*this).SAVED_wasm_growable_stacks = (*v8_flags.p()).wasm_growable_stacks.value();
        (*this).SAVED_wasm_stringref = (*v8_flags.p()).wasm_stringref.value();
        (*this).SAVED_wasm_imported_strings_utf8 = (*v8_flags.p()).wasm_imported_strings_utf8.value();
        (*this).SAVED_wasm_acquire_release = (*v8_flags.p()).wasm_acquire_release.value();
        (*this).SAVED_wasm_compact_imports = (*v8_flags.p()).wasm_compact_imports.value();
        (*this).SAVED_js_immutable_arraybuffer = (*v8_flags.p()).js_immutable_arraybuffer.value();
        (*this).SAVED_js_import_bytes = (*v8_flags.p()).js_import_bytes.value();
        (*this).SAVED_js_defer_import_eval = (*v8_flags.p()).js_defer_import_eval.value();
        (*this).SAVED_js_regexp_buffer_boundaries = (*v8_flags.p()).js_regexp_buffer_boundaries.value();
        (*this).SAVED_always_specialize_for_script_context =
            (*v8_flags.p()).always_specialize_for_script_context.value();
        (*this).SAVED_wasm_custom_descriptors = (*v8_flags.p()).wasm_custom_descriptors.value();
        (*this).SAVED_wasm_revectorize = (*v8_flags.p()).wasm_revectorize.value();
        (*this).SAVED_wasm_wide_arithmetic = (*v8_flags.p()).wasm_wide_arithmetic.value();
        (*this).SAVED_harmony_import_attributes = (*v8_flags.p()).harmony_import_attributes.value();
        (*this).SAVED_harmony_temporal = (*v8_flags.p()).harmony_temporal.value();
        (*this).SAVED_js_esm_ns_reexport = (*v8_flags.p()).js_esm_ns_reexport.value();
        (*this).SAVED_js_iterator_join = (*v8_flags.p()).js_iterator_join.value();
        (*this).SAVED_js_iterator_sequencing = (*v8_flags.p()).js_iterator_sequencing.value();
        (*this).SAVED_js_joint_iteration = (*v8_flags.p()).js_joint_iteration.value();
        (*this).SAVED_js_pr_3883 = (*v8_flags.p()).js_pr_3883.value();
        (*this).SAVED_js_iterator_includes = (*v8_flags.p()).js_iterator_includes.value();
        (*this).SAVED_js_import_text = (*v8_flags.p()).js_import_text.value();
        (*this).SAVED_wasm_legacy_eh = (*v8_flags.p()).wasm_legacy_eh.value();
        (*this).SAVED_sparkplug_plus = (*v8_flags.p()).sparkplug_plus.value();
        (*this).SAVED_homomorphic_ic = (*v8_flags.p()).homomorphic_ic.value();
        (*this).SAVED_code_cache_source_hash_sha256 = (*v8_flags.p()).code_cache_source_hash_sha256.value();
        // Non-feature flags for WebAssembly.

        (*this).SAVED_wasm_generic_wrapper = (*v8_flags.p()).wasm_generic_wrapper.value();
        (*this).SAVED_wasm_unsafe_fast_api_wrapper = (*v8_flags.p()).wasm_unsafe_fast_api_wrapper.value();
        (*this).SAVED_wasm_num_compilation_tasks = (*v8_flags.p()).wasm_num_compilation_tasks.value();
        (*this).SAVED_trace_wasm_offheap_memory = (*v8_flags.p()).trace_wasm_offheap_memory.value();
        (*this).SAVED_print_wasm_offheap_memory_size = (*v8_flags.p()).print_wasm_offheap_memory_size.value();
        (*this).SAVED_wasm_test_streaming = (*v8_flags.p()).wasm_test_streaming.value();
        (*this).SAVED_wasm_native_module_cache = (*v8_flags.p()).wasm_native_module_cache.value();
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        (*this).SAVED_wasm_max_mem_pages = (*v8_flags.p()).wasm_max_mem_pages.value();
        (*this).SAVED_wasm_max_table_size = (*v8_flags.p()).wasm_max_table_size.value();
        (*this).SAVED_wasm_max_committed_code_mb = (*v8_flags.p()).wasm_max_committed_code_mb.value();
        (*this).SAVED_wasm_max_code_space_size_mb = (*v8_flags.p()).wasm_max_code_space_size_mb.value();
        (*this).SAVED_wasm_tier_up = (*v8_flags.p()).wasm_tier_up.value();
        (*this).SAVED_wasm_dynamic_tiering = (*v8_flags.p()).wasm_dynamic_tiering.value();
        (*this).SAVED_wasm_sync_tier_up = (*v8_flags.p()).wasm_sync_tier_up.value();
        (*this).SAVED_wasm_tiering_budget = (*v8_flags.p()).wasm_tiering_budget.value();
        (*this).SAVED_wasm_wrapper_tiering_budget = (*v8_flags.p()).wasm_wrapper_tiering_budget.value();
        (*this).SAVED_max_wasm_functions = (*v8_flags.p()).max_wasm_functions.value();
        (*this).SAVED_wasm_caching_threshold = (*v8_flags.p()).wasm_caching_threshold.value();
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        (*this).SAVED_wasm_caching_hard_threshold = (*v8_flags.p()).wasm_caching_hard_threshold.value();
        (*this).SAVED_wasm_caching_timeout_ms = (*v8_flags.p()).wasm_caching_timeout_ms.value();
        (*this).SAVED_trace_wasm_compilation_times = (*v8_flags.p()).trace_wasm_compilation_times.value();
        (*this).SAVED_wasm_tier_up_filter = (*v8_flags.p()).wasm_tier_up_filter.value();
        (*this).SAVED_wasm_eager_tier_up_function = (*v8_flags.p()).wasm_eager_tier_up_function.value();
        (*this).SAVED_stress_wasm_stack_switching = (*v8_flags.p()).stress_wasm_stack_switching.value();
        (*this).SAVED_wasm_stack_switching_stack_size = (*v8_flags.p()).wasm_stack_switching_stack_size.value();
        (*this).SAVED_wasm_stack_pool_capacity_mb = (*v8_flags.p()).wasm_stack_pool_capacity_mb.value();
        (*this).SAVED_liftoff = (*v8_flags.p()).liftoff.value();
        (*this).SAVED_liftoff_only = (*v8_flags.p()).liftoff_only.value();
        (*this).SAVED_trace_wasm_memory = (*v8_flags.p()).trace_wasm_memory.value();
        (*this).SAVED_trace_wasm_globals = (*v8_flags.p()).trace_wasm_globals.value();
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        (*this).SAVED_wasm_tier_mask_for_testing = (*v8_flags.p()).wasm_tier_mask_for_testing.value();
        (*this).SAVED_wasm_debug_mask_for_testing = (*v8_flags.p()).wasm_debug_mask_for_testing.value();
        (*this).SAVED_wasm_pgo_to_file = (*v8_flags.p()).wasm_pgo_to_file.value();
        (*this).SAVED_wasm_pgo_from_file = (*v8_flags.p()).wasm_pgo_from_file.value();
        (*this).SAVED_dump_wasm_module_path = (*v8_flags.p()).dump_wasm_module_path.value();
        (*this).SAVED_wasm_fast_api = (*v8_flags.p()).wasm_fast_api.value();
        (*this).SAVED_wasm_assert_types = (*v8_flags.p()).wasm_assert_types.value();
        (*this).SAVED_wasm_deopt = (*v8_flags.p()).wasm_deopt.value();
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        (*this).SAVED_wasm_deopts_per_function_limit = (*v8_flags.p()).wasm_deopts_per_function_limit.value();
        // Unsafe additions to the GC proposal for performance experiments.
        (*this).SAVED_wasm_assume_ref_cast_succeeds = (*v8_flags.p()).wasm_assume_ref_cast_succeeds.value();
        (*this).SAVED_wasm_ref_cast_nop = (*v8_flags.p()).wasm_ref_cast_nop.value();
        (*this).SAVED_wasm_skip_null_checks = (*v8_flags.p()).wasm_skip_null_checks.value();
        (*this).SAVED_wasm_skip_bounds_checks = (*v8_flags.p()).wasm_skip_bounds_checks.value();
        // Experimental variants of the Custom Descriptors prototype implementation.
        (*this).SAVED_wasm_js_interop = (*v8_flags.p()).wasm_js_interop.value();
        (*this).SAVED_wasm_custom_descriptors_permitted = (*v8_flags.p()).wasm_custom_descriptors_permitted.value();
        (*this).SAVED_wasm_merged_descriptors = (*v8_flags.p()).wasm_merged_descriptors.value();
        (*this).SAVED_wasm_bounds_checks = (*v8_flags.p()).wasm_bounds_checks.value();
        (*this).SAVED_wasm_stack_checks = (*v8_flags.p()).wasm_stack_checks.value();
        (*this).SAVED_wasm_enforce_bounds_checks = (*v8_flags.p()).wasm_enforce_bounds_checks.value();
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        (*this).SAVED_wasm_partial_oob_writes_are_noops = (*v8_flags.p()).wasm_partial_oob_writes_are_noops.value();
        (*this).SAVED_wasm_math_intrinsics = (*v8_flags.p()).wasm_math_intrinsics.value();
        (*this).SAVED_wasm_inlining = (*v8_flags.p()).wasm_inlining.value();
        (*this).SAVED_wasm_inlining_budget = (*v8_flags.p()).wasm_inlining_budget.value();
        (*this).SAVED_wasm_inlining_max_size = (*v8_flags.p()).wasm_inlining_max_size.value();
        (*this).SAVED_wasm_inlining_factor = (*v8_flags.p()).wasm_inlining_factor.value();
        (*this).SAVED_wasm_inlining_min_budget = (*v8_flags.p()).wasm_inlining_min_budget.value();
        (*this).SAVED_wasm_inlining_ignore_call_counts = (*v8_flags.p()).wasm_inlining_ignore_call_counts.value();
        (*this).SAVED_trace_wasm_inlining = (*v8_flags.p()).trace_wasm_inlining.value();
        (*this).SAVED_trace_wasm_typer = (*v8_flags.p()).trace_wasm_typer.value();
        (*this).SAVED_trace_wasm_simd_shuffle = (*v8_flags.p()).trace_wasm_simd_shuffle.value();
        (*this).SAVED_wasm_inlining_call_indirect = (*v8_flags.p()).wasm_inlining_call_indirect.value();
        (*this).SAVED_wasm_bulkmem_inlining = (*v8_flags.p()).wasm_bulkmem_inlining.value();
        (*this).SAVED_wasm_loop_unrolling = (*v8_flags.p()).wasm_loop_unrolling.value();
        (*this).SAVED_wasm_random_rescheduling = (*v8_flags.p()).wasm_random_rescheduling.value();
        (*this).SAVED_wasm_loop_peeling = (*v8_flags.p()).wasm_loop_peeling.value();
        (*this).SAVED_wasm_loop_peeling_max_size = (*v8_flags.p()).wasm_loop_peeling_max_size.value();
        (*this).SAVED_trace_wasm_loop_peeling = (*v8_flags.p()).trace_wasm_loop_peeling.value();
        (*this).SAVED_wasm_fuzzer_gen_test = (*v8_flags.p()).wasm_fuzzer_gen_test.value();
        (*this).SAVED_print_wasm_code = (*v8_flags.p()).print_wasm_code.value();
        (*this).SAVED_print_wasm_code_function_index = (*v8_flags.p()).print_wasm_code_function_index.value();
        (*this).SAVED_print_wasm_stub_code = (*v8_flags.p()).print_wasm_stub_code.value();
        (*this).SAVED_wasm_lazy_compilation = (*v8_flags.p()).wasm_lazy_compilation.value();
        (*this).SAVED_wasm_code_gc = (*v8_flags.p()).wasm_code_gc.value();
        (*this).SAVED_trace_wasm_code_gc = (*v8_flags.p()).trace_wasm_code_gc.value();
        (*this).SAVED_stress_wasm_code_gc = (*v8_flags.p()).stress_wasm_code_gc.value();
        (*this).SAVED_wasm_max_initial_code_space_reservation =
            (*v8_flags.p()).wasm_max_initial_code_space_reservation.value();
        (*this).SAVED_stress_wasm_memory_moving = (*v8_flags.p()).stress_wasm_memory_moving.value();
        (*this).SAVED_flush_liftoff_code = (*v8_flags.p()).flush_liftoff_code.value();
        (*this).SAVED_stress_branch_hinting = (*v8_flags.p()).stress_branch_hinting.value();
        (*this).SAVED_wasm_max_module_size = (*v8_flags.p()).wasm_max_module_size.value();
        (*this).SAVED_wasm_disassembly_max_mb = (*v8_flags.p()).wasm_disassembly_max_mb.value();
        (*this).SAVED_wasm_capi_thread_pool_size = (*v8_flags.p()).wasm_capi_thread_pool_size.value();
        (*this).SAVED_trace_wasm = (*v8_flags.p()).trace_wasm.value();
        // Flags for WASM SIMD256 revectorize

        (*this).SAVED_trace_wasm_revectorize = (*v8_flags.p()).trace_wasm_revectorize.value();
        (*this).SAVED_wasm_memory64_trap_handling = (*v8_flags.p()).wasm_memory64_trap_handling.value();
        (*this).SAVED_wasm_jitless_if_available_for_testing =
            (*v8_flags.p()).wasm_jitless_if_available_for_testing.value();
        (*this).SAVED_wasm_allow_mixed_eh_for_testing = (*v8_flags.p()).wasm_allow_mixed_eh_for_testing.value();
        (*this).SAVED_wasm_code_coverage = (*v8_flags.p()).wasm_code_coverage.value();
        (*this).SAVED_trace_wasm_compilation_hints = (*v8_flags.p()).trace_wasm_compilation_hints.value();
        (*this).SAVED_wasm_generate_compilation_hints = (*v8_flags.p()).wasm_generate_compilation_hints.value();
        (*this).SAVED_trace_wasm_generate_compilation_hints =
            (*v8_flags.p()).trace_wasm_generate_compilation_hints.value();
        (*this).SAVED_stress_sampling_allocation_profiler = (*v8_flags.p()).stress_sampling_allocation_profiler.value();
        // Garbage collections flags.
        (*this).SAVED_lazy_new_space_shrinking = (*v8_flags.p()).lazy_new_space_shrinking.value();
        (*this).SAVED_min_semi_space_size = (*v8_flags.p()).min_semi_space_size.value();
        (*this).SAVED_max_semi_space_size = (*v8_flags.p()).max_semi_space_size.value();
        (*this).SAVED_semi_space_growth_factor = (*v8_flags.p()).semi_space_growth_factor.value();
        (*this).SAVED_max_old_space_size = (*v8_flags.p()).max_old_space_size.value();
        (*this).SAVED_max_heap_size = (*v8_flags.p()).max_heap_size.value();
        (*this).SAVED_initial_heap_size = (*v8_flags.p()).initial_heap_size.value();
        (*this).SAVED_initial_old_space_size = (*v8_flags.p()).initial_old_space_size.value();
        (*this).SAVED_preconfigured_old_space_size = (*v8_flags.p()).preconfigured_old_space_size.value();
        (*this).SAVED_gc_global = (*v8_flags.p()).gc_global.value();
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        (*this).SAVED_random_gc_interval = (*v8_flags.p()).random_gc_interval.value();
        (*this).SAVED_gc_interval = (*v8_flags.p()).gc_interval.value();
        (*this).SAVED_cppgc_random_gc_interval = (*v8_flags.p()).cppgc_random_gc_interval.value();
        (*this).SAVED_dispatch_table_gc_interval = (*v8_flags.p()).dispatch_table_gc_interval.value();
        (*this).SAVED_retain_maps_for_n_gc = (*v8_flags.p()).retain_maps_for_n_gc.value();
        (*this).SAVED_trace_gc = (*v8_flags.p()).trace_gc.value();
        (*this).SAVED_trace_gc_nvp = (*v8_flags.p()).trace_gc_nvp.value();
        (*this).SAVED_trace_gc_ignore_scavenger = (*v8_flags.p()).trace_gc_ignore_scavenger.value();
        (*this).SAVED_trace_memory_reducer = (*v8_flags.p()).trace_memory_reducer.value();
        (*this).SAVED_trace_gc_verbose = (*v8_flags.p()).trace_gc_verbose.value();
        (*this).SAVED_trace_gc_freelists = (*v8_flags.p()).trace_gc_freelists.value();
        (*this).SAVED_trace_gc_freelists_verbose = (*v8_flags.p()).trace_gc_freelists_verbose.value();
        (*this).SAVED_trace_gc_heap_layout = (*v8_flags.p()).trace_gc_heap_layout.value();
        (*this).SAVED_trace_gc_heap_layout_ignore_minor_gc =
            (*v8_flags.p()).trace_gc_heap_layout_ignore_minor_gc.value();
        (*this).SAVED_trace_evacuation_candidates = (*v8_flags.p()).trace_evacuation_candidates.value();
        (*this).SAVED_trace_pending_allocations = (*v8_flags.p()).trace_pending_allocations.value();
        (*this).SAVED_trace_allocation_stack_interval = (*v8_flags.p()).trace_allocation_stack_interval.value();
        (*this).SAVED_trace_duplicate_threshold_kb = (*v8_flags.p()).trace_duplicate_threshold_kb.value();
        (*this).SAVED_trace_fragmentation = (*v8_flags.p()).trace_fragmentation.value();
        (*this).SAVED_trace_fragmentation_verbose = (*v8_flags.p()).trace_fragmentation_verbose.value();
        (*this).SAVED_minor_ms_trace_fragmentation = (*v8_flags.p()).minor_ms_trace_fragmentation.value();
        (*this).SAVED_trace_evacuation = (*v8_flags.p()).trace_evacuation.value();
        (*this).SAVED_trace_mutator_utilization = (*v8_flags.p()).trace_mutator_utilization.value();
        (*this).SAVED_incremental_marking = (*v8_flags.p()).incremental_marking.value();
        (*this).SAVED_incremental_marking_task = (*v8_flags.p()).incremental_marking_task.value();
        (*this).SAVED_incremental_marking_soft_trigger = (*v8_flags.p()).incremental_marking_soft_trigger.value();
        (*this).SAVED_incremental_marking_hard_trigger = (*v8_flags.p()).incremental_marking_hard_trigger.value();
        (*this).SAVED_incremental_marking_unified_schedule =
            (*v8_flags.p()).incremental_marking_unified_schedule.value();
        (*this).SAVED_trace_unmapper = (*v8_flags.p()).trace_unmapper.value();
        (*this).SAVED_parallel_scavenge = (*v8_flags.p()).parallel_scavenge.value();
        (*this).SAVED_minor_gc_task = (*v8_flags.p()).minor_gc_task.value();
        (*this).SAVED_minor_gc_task_trigger = (*v8_flags.p()).minor_gc_task_trigger.value();
        (*this).SAVED_minor_gc_task_with_lower_priority = (*v8_flags.p()).minor_gc_task_with_lower_priority.value();
        (*this).SAVED_trace_parallel_scavenge = (*v8_flags.p()).trace_parallel_scavenge.value();
        (*this).SAVED_cppgc_young_generation = (*v8_flags.p()).cppgc_young_generation.value();
        (*this).SAVED_optimize_gc_for_battery = (*v8_flags.p()).optimize_gc_for_battery.value();
        (*this).SAVED_concurrent_marking = (*v8_flags.p()).concurrent_marking.value();
        (*this).SAVED_concurrent_marking_max_worker_num = (*v8_flags.p()).concurrent_marking_max_worker_num.value();
        (*this).SAVED_concurrent_array_buffer_sweeping = (*v8_flags.p()).concurrent_array_buffer_sweeping.value();
        (*this).SAVED_stress_concurrent_allocation = (*v8_flags.p()).stress_concurrent_allocation.value();
        (*this).SAVED_parallel_marking = (*v8_flags.p()).parallel_marking.value();
        (*this).SAVED_ephemeron_fixpoint_iterations = (*v8_flags.p()).ephemeron_fixpoint_iterations.value();
        (*this).SAVED_trace_concurrent_marking = (*v8_flags.p()).trace_concurrent_marking.value();
        (*this).SAVED_concurrent_sweeping = (*v8_flags.p()).concurrent_sweeping.value();
        (*this).SAVED_parallel_compaction = (*v8_flags.p()).parallel_compaction.value();
        (*this).SAVED_parallel_pointer_update = (*v8_flags.p()).parallel_pointer_update.value();
        (*this).SAVED_parallel_gc_clearing = (*v8_flags.p()).parallel_gc_clearing.value();
        (*this).SAVED_detect_ineffective_gcs_near_heap_limit =
            (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit.value();
        (*this).SAVED_enforce_global_heap_limit = (*v8_flags.p()).enforce_global_heap_limit.value();
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::kMaxByteLength.
        (*this).SAVED_maximum_global_heap_limit_factor = (*v8_flags.p()).maximum_global_heap_limit_factor.value();
        (*this).SAVED_ineffective_gc_size_threshold = (*v8_flags.p()).ineffective_gc_size_threshold.value();
        (*this).SAVED_ineffective_gc_mutator_utilization_threshold =
            (*v8_flags.p()).ineffective_gc_mutator_utilization_threshold.value();
        (*this).SAVED_trace_incremental_marking = (*v8_flags.p()).trace_incremental_marking.value();
        (*this).SAVED_print_gc_clearing_dependency_graph = (*v8_flags.p()).print_gc_clearing_dependency_graph.value();
        (*this).SAVED_trace_stress_marking = (*v8_flags.p()).trace_stress_marking.value();
        (*this).SAVED_trace_stress_scavenge = (*v8_flags.p()).trace_stress_scavenge.value();
        (*this).SAVED_track_gc_object_stats = (*v8_flags.p()).track_gc_object_stats.value();
        (*this).SAVED_trace_gc_object_stats = (*v8_flags.p()).trace_gc_object_stats.value();
        (*this).SAVED_trace_zone_stats = (*v8_flags.p()).trace_zone_stats.value();
        (*this).SAVED_zone_stats_tolerance = (*v8_flags.p()).zone_stats_tolerance.value();
        (*this).SAVED_trace_zone_type_stats = (*v8_flags.p()).trace_zone_type_stats.value();
        (*this).SAVED_gc_stats = (*v8_flags.p()).gc_stats.value();
        (*this).SAVED_trace_gc_object_stats_all_objects = (*v8_flags.p()).trace_gc_object_stats_all_objects.value();
        (*this).SAVED_track_detached_contexts = (*v8_flags.p()).track_detached_contexts.value();
        (*this).SAVED_trace_detached_contexts = (*v8_flags.p()).trace_detached_contexts.value();
        (*this).SAVED_safepoint_bump_qos_class = (*v8_flags.p()).safepoint_bump_qos_class.value();
        (*this).SAVED_freeze_forces_marking_finalization = (*v8_flags.p()).freeze_forces_marking_finalization.value();
        (*this).SAVED_move_object_start = (*v8_flags.p()).move_object_start.value();
        (*this).SAVED_memory_reducer = (*v8_flags.p()).memory_reducer.value();
        (*this).SAVED_memory_reducer_for_small_heaps = (*v8_flags.p()).memory_reducer_for_small_heaps.value();
        (*this).SAVED_memory_reducer_gc_count = (*v8_flags.p()).memory_reducer_gc_count.value();
        (*this).SAVED_memory_reducer_delay_ms = (*v8_flags.p()).memory_reducer_delay_ms.value();
        (*this).SAVED_gc_memory_reducer_start_delay_ms = (*v8_flags.p()).gc_memory_reducer_start_delay_ms.value();
        (*this).SAVED_memory_reducer_limit_based = (*v8_flags.p()).memory_reducer_limit_based.value();
        (*this).SAVED_external_memory_max_growing_factor = (*v8_flags.p()).external_memory_max_growing_factor.value();
        (*this).SAVED_external_memory_max_reasonable_size = (*v8_flags.p()).external_memory_max_reasonable_size.value();
        (*this).SAVED_sqrt_allocation_limits = (*v8_flags.p()).sqrt_allocation_limits.value();
        (*this).SAVED_sqrt_allocation_limits_factor = (*v8_flags.p()).sqrt_allocation_limits_factor.value();
        (*this).SAVED_sqrt_allocation_limits_slow_factor = (*v8_flags.p()).sqrt_allocation_limits_slow_factor.value();
        (*this).SAVED_sqrt_allocation_limits_minimal_factor =
            (*v8_flags.p()).sqrt_allocation_limits_minimal_factor.value();
        (*this).SAVED_sqrt_allocation_limits_min_growing_factor =
            (*v8_flags.p()).sqrt_allocation_limits_min_growing_factor.value();
        (*this).SAVED_sqrt_allocation_limits_max_growing_factor =
            (*v8_flags.p()).sqrt_allocation_limits_max_growing_factor.value();
        (*this).SAVED_gc_speed_uses_counters = (*v8_flags.p()).gc_speed_uses_counters.value();
        (*this).SAVED_heap_growing_percent = (*v8_flags.p()).heap_growing_percent.value();
        (*this).SAVED_v8_os_page_size = (*v8_flags.p()).v8_os_page_size.value();
        (*this).SAVED_allocation_buffer_parking = (*v8_flags.p()).allocation_buffer_parking.value();
        (*this).SAVED_compact = (*v8_flags.p()).compact.value();
        (*this).SAVED_compact_code_space = (*v8_flags.p()).compact_code_space.value();
        (*this).SAVED_compact_on_every_full_gc = (*v8_flags.p()).compact_on_every_full_gc.value();
        (*this).SAVED_compaction_on_regular_gcs = (*v8_flags.p()).compaction_on_regular_gcs.value();
        (*this).SAVED_compact_with_stack = (*v8_flags.p()).compact_with_stack.value();
        (*this).SAVED_compaction_max_evacuated_bytes_mb = (*v8_flags.p()).compaction_max_evacuated_bytes_mb.value();
        (*this).SAVED_compaction_max_evacuated_bytes_mb_for_reduce_memory =
            (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.value();
        (*this).SAVED_compaction_max_evacuated_bytes_mb_for_optimize_memory =
            (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory.value();
        (*this).SAVED_compaction_target_fragmentation_percent_for_reduce_memory =
            (*v8_flags.p()).compaction_target_fragmentation_percent_for_reduce_memory.value();
        (*this).SAVED_compaction_target_fragmentation_percent_for_optimize_memory =
            (*v8_flags.p()).compaction_target_fragmentation_percent_for_optimize_memory.value();
        (*this).SAVED_shortcut_strings_with_stack = (*v8_flags.p()).shortcut_strings_with_stack.value();
        (*this).SAVED_stress_compaction = (*v8_flags.p()).stress_compaction.value();
        (*this).SAVED_resize_large_object = (*v8_flags.p()).resize_large_object.value();
        (*this).SAVED_stress_compaction_random = (*v8_flags.p()).stress_compaction_random.value();
        (*this).SAVED_stress_descriptor_array_trimming = (*v8_flags.p()).stress_descriptor_array_trimming.value();
        (*this).SAVED_flush_baseline_code = (*v8_flags.p()).flush_baseline_code.value();
        (*this).SAVED_flush_bytecode = (*v8_flags.p()).flush_bytecode.value();
        (*this).SAVED_bytecode_old_time = (*v8_flags.p()).bytecode_old_time.value();
        (*this).SAVED_stress_flush_code = (*v8_flags.p()).stress_flush_code.value();
        (*this).SAVED_trace_flush_code = (*v8_flags.p()).trace_flush_code.value();
        (*this).SAVED_use_marking_progress_bar = (*v8_flags.p()).use_marking_progress_bar.value();
        (*this).SAVED_fixed_margin_for_input_handling = (*v8_flags.p()).fixed_margin_for_input_handling.value();
        (*this).SAVED_optimize_for_input_handling = (*v8_flags.p()).optimize_for_input_handling.value();
        (*this).SAVED_stress_per_context_marking_worklist = (*v8_flags.p()).stress_per_context_marking_worklist.value();
        (*this).SAVED_stress_incremental_marking = (*v8_flags.p()).stress_incremental_marking.value();
        (*this).SAVED_memory_pool = (*v8_flags.p()).memory_pool.value();
        (*this).SAVED_memory_pool_share_memory_on_teardown =
            (*v8_flags.p()).memory_pool_share_memory_on_teardown.value();
        (*this).SAVED_memory_pool_release_on_malloc_failures =
            (*v8_flags.p()).memory_pool_release_on_malloc_failures.value();
        (*this).SAVED_memory_pool_timeout = (*v8_flags.p()).memory_pool_timeout.value();
        (*this).SAVED_large_page_pool = (*v8_flags.p()).large_page_pool.value();
        (*this).SAVED_max_large_page_pool_size = (*v8_flags.p()).max_large_page_pool_size.value();
        (*this).SAVED_managed_zone_memory = (*v8_flags.p()).managed_zone_memory.value();
        (*this).SAVED_managed_zone_memory_for_isolate_independent_memory =
            (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory.value();
        (*this).SAVED_fuzzer_gc_analysis = (*v8_flags.p()).fuzzer_gc_analysis.value();
        (*this).SAVED_stress_marking = (*v8_flags.p()).stress_marking.value();
        (*this).SAVED_stress_scavenge = (*v8_flags.p()).stress_scavenge.value();
        (*this).SAVED_reclaim_unmodified_wrappers = (*v8_flags.p()).reclaim_unmodified_wrappers.value();
        (*this).SAVED_parallel_reclaim_unmodified_wrappers =
            (*v8_flags.p()).parallel_reclaim_unmodified_wrappers.value();
        (*this).SAVED_concurrent_marking_high_priority_threads =
            (*v8_flags.p()).concurrent_marking_high_priority_threads.value();
        (*this).SAVED_disable_abortjs = (*v8_flags.p()).disable_abortjs.value();
        (*this).SAVED_randomize_all_allocations = (*v8_flags.p()).randomize_all_allocations.value();
        (*this).SAVED_manual_evacuation_candidates_selection =
            (*v8_flags.p()).manual_evacuation_candidates_selection.value();
        (*this).SAVED_clear_free_memory = (*v8_flags.p()).clear_free_memory.value();
        (*this).SAVED_idle_gc_on_context_disposal = (*v8_flags.p()).idle_gc_on_context_disposal.value();
        (*this).SAVED_trace_context_disposal = (*v8_flags.p()).trace_context_disposal.value();
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        (*this).SAVED_cppheap_incremental_marking = (*v8_flags.p()).cppheap_incremental_marking.value();
        (*this).SAVED_cppheap_concurrent_marking = (*v8_flags.p()).cppheap_concurrent_marking.value();
        (*this).SAVED_memory_balancer = (*v8_flags.p()).memory_balancer.value();
        (*this).SAVED_memory_balancer_c_value = (*v8_flags.p()).memory_balancer_c_value.value();
        (*this).SAVED_trace_memory_balancer = (*v8_flags.p()).trace_memory_balancer.value();
        (*this).SAVED_enable_sse3 = (*v8_flags.p()).enable_sse3.value();
        (*this).SAVED_enable_ssse3 = (*v8_flags.p()).enable_ssse3.value();
        (*this).SAVED_enable_sse4_1 = (*v8_flags.p()).enable_sse4_1.value();
        (*this).SAVED_enable_sse4_2 = (*v8_flags.p()).enable_sse4_2.value();
        (*this).SAVED_enable_sahf = (*v8_flags.p()).enable_sahf.value();
        (*this).SAVED_enable_avx = (*v8_flags.p()).enable_avx.value();
        (*this).SAVED_enable_avx2 = (*v8_flags.p()).enable_avx2.value();
        (*this).SAVED_enable_avx_vnni = (*v8_flags.p()).enable_avx_vnni.value();
        (*this).SAVED_enable_avx_vnni_int8 = (*v8_flags.p()).enable_avx_vnni_int8.value();
        (*this).SAVED_enable_fma3 = (*v8_flags.p()).enable_fma3.value();
        (*this).SAVED_enable_f16c = (*v8_flags.p()).enable_f16c.value();
        (*this).SAVED_enable_bmi1 = (*v8_flags.p()).enable_bmi1.value();
        (*this).SAVED_enable_bmi2 = (*v8_flags.p()).enable_bmi2.value();
        (*this).SAVED_enable_lzcnt = (*v8_flags.p()).enable_lzcnt.value();
        (*this).SAVED_enable_popcnt = (*v8_flags.p()).enable_popcnt.value();
        (*this).SAVED_arm_arch = (*v8_flags.p()).arm_arch.value();
        (*this).SAVED_force_long_branches = (*v8_flags.p()).force_long_branches.value();
        (*this).SAVED_mcpu = (*v8_flags.p()).mcpu.value();
        (*this).SAVED_partial_constant_pool = (*v8_flags.p()).partial_constant_pool.value();
        (*this).SAVED_sim_arm64_optional_features = (*v8_flags.p()).sim_arm64_optional_features.value();
        (*this).SAVED_sim_arm64_tbi = (*v8_flags.p()).sim_arm64_tbi.value();
        (*this).SAVED_intel_jcc_erratum_mitigation = (*v8_flags.p()).intel_jcc_erratum_mitigation.value();
        // Controlling source positions for Torque/CSA code.
        (*this).SAVED_enable_source_at_csa_bind = (*v8_flags.p()).enable_source_at_csa_bind.value();
        // Deprecated ARM flags (replaced by arm_arch).
        (*this).SAVED_enable_armv7 = (*v8_flags.p()).enable_armv7.value();
        (*this).SAVED_enable_vfp3 = (*v8_flags.p()).enable_vfp3.value();
        (*this).SAVED_enable_32dregs = (*v8_flags.p()).enable_32dregs.value();
        (*this).SAVED_enable_neon = (*v8_flags.p()).enable_neon.value();
        (*this).SAVED_enable_sudiv = (*v8_flags.p()).enable_sudiv.value();
        (*this).SAVED_enable_armv8 = (*v8_flags.p()).enable_armv8.value();
        // regexp-macro-assembler-*.cc
        (*this).SAVED_enable_regexp_unaligned_accesses = (*v8_flags.p()).enable_regexp_unaligned_accesses.value();
        // api.cc
        (*this).SAVED_script_streaming = (*v8_flags.p()).script_streaming.value();
        (*this).SAVED_stress_background_compile = (*v8_flags.p()).stress_background_compile.value();
        (*this).SAVED_concurrent_cache_deserialization = (*v8_flags.p()).concurrent_cache_deserialization.value();
        (*this).SAVED_merge_background_deserialized_script_with_compilation_cache =
            (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache.value();
        (*this).SAVED_verify_code_merge = (*v8_flags.p()).verify_code_merge.value();
        // bootstrapper.cc
        (*this).SAVED_expose_gc = (*v8_flags.p()).expose_gc.value();
        (*this).SAVED_expose_gc_as = (*v8_flags.p()).expose_gc_as.value();
        (*this).SAVED_expose_externalize_string = (*v8_flags.p()).expose_externalize_string.value();
        (*this).SAVED_expose_statistics = (*v8_flags.p()).expose_statistics.value();
        (*this).SAVED_expose_trigger_failure = (*v8_flags.p()).expose_trigger_failure.value();
        (*this).SAVED_stack_trace_limit = (*v8_flags.p()).stack_trace_limit.value();
        (*this).SAVED_builtins_in_stack_traces = (*v8_flags.p()).builtins_in_stack_traces.value();
        (*this).SAVED_experimental_stack_trace_frames = (*v8_flags.p()).experimental_stack_trace_frames.value();
        (*this).SAVED_disallow_code_generation_from_strings =
            (*v8_flags.p()).disallow_code_generation_from_strings.value();
        (*this).SAVED_expose_async_hooks = (*v8_flags.p()).expose_async_hooks.value();
        (*this).SAVED_expose_cputracemark_as = (*v8_flags.p()).expose_cputracemark_as.value();
        (*this).SAVED_experimental_report_exceptions_from_callbacks =
            (*v8_flags.p()).experimental_report_exceptions_from_callbacks.value();
        // builtins.cc
        (*this).SAVED_allow_unsafe_function_constructor = (*v8_flags.p()).allow_unsafe_function_constructor.value();
        (*this).SAVED_force_slow_path = (*v8_flags.p()).force_slow_path.value();
        (*this).SAVED_test_small_max_function_context_stub_size =
            (*v8_flags.p()).test_small_max_function_context_stub_size.value();
        (*this).SAVED_fast_api_indexof = (*v8_flags.p()).fast_api_indexof.value();
        (*this).SAVED_fast_api_iterable_to_list = (*v8_flags.p()).fast_api_iterable_to_list.value();
        (*this).SAVED_inline_new = (*v8_flags.p()).inline_new.value();
        // bytecode-generator.cc
        (*this).SAVED_switch_table_spread_threshold = (*v8_flags.p()).switch_table_spread_threshold.value();
        (*this).SAVED_switch_table_min_cases = (*v8_flags.p()).switch_table_min_cases.value();
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        (*this).SAVED_stress_lazy_compilation = (*v8_flags.p()).stress_lazy_compilation.value();
        // codegen-ia32.cc / codegen-arm.cc
        (*this).SAVED_trace = (*v8_flags.p()).trace.value();
        // codegen.cc
        (*this).SAVED_lazy = (*v8_flags.p()).lazy.value();
        (*this).SAVED_lazy_eval = (*v8_flags.p()).lazy_eval.value();
        (*this).SAVED_lazy_streaming = (*v8_flags.p()).lazy_streaming.value();
        (*this).SAVED_max_lazy = (*v8_flags.p()).max_lazy.value();
        (*this).SAVED_compile_hints_magic = (*v8_flags.p()).compile_hints_magic.value();
        (*this).SAVED_trace_opt = (*v8_flags.p()).trace_opt.value();
        (*this).SAVED_trace_opt_status = (*v8_flags.p()).trace_opt_status.value();
        (*this).SAVED_trace_opt_verbose = (*v8_flags.p()).trace_opt_verbose.value();
        (*this).SAVED_trace_opt_stats = (*v8_flags.p()).trace_opt_stats.value();
        (*this).SAVED_trace_deopt = (*v8_flags.p()).trace_deopt.value();
        (*this).SAVED_log_deopt = (*v8_flags.p()).log_deopt.value();
        (*this).SAVED_trace_deopt_verbose = (*v8_flags.p()).trace_deopt_verbose.value();
        (*this).SAVED_trace_file_names = (*v8_flags.p()).trace_file_names.value();
        (*this).SAVED_always_osr = (*v8_flags.p()).always_osr.value();
        (*this).SAVED_trace_serializer = (*v8_flags.p()).trace_serializer.value();
        // Dumpling flags end.
        // compilation-cache.cc
        (*this).SAVED_compilation_cache = (*v8_flags.p()).compilation_cache.value();
        (*this).SAVED_cache_prototype_transitions = (*v8_flags.p()).cache_prototype_transitions.value();
        // lazy-compile-dispatcher.cc
        (*this).SAVED_lazy_compile_dispatcher = (*v8_flags.p()).lazy_compile_dispatcher.value();
        (*this).SAVED_lazy_compile_dispatcher_max_threads = (*v8_flags.p()).lazy_compile_dispatcher_max_threads.value();
        (*this).SAVED_trace_compiler_dispatcher = (*v8_flags.p()).trace_compiler_dispatcher.value();
        (*this).SAVED_parallel_compile_tasks_for_eager_toplevel =
            (*v8_flags.p()).parallel_compile_tasks_for_eager_toplevel.value();
        (*this).SAVED_parallel_compile_tasks_for_lazy = (*v8_flags.p()).parallel_compile_tasks_for_lazy.value();
        // cpu-profiler.cc
        (*this).SAVED_cpu_profiler_sampling_interval = (*v8_flags.p()).cpu_profiler_sampling_interval.value();
        // debugger
        (*this).SAVED_simulator_debugger = (*v8_flags.p()).simulator_debugger.value();
        (*this).SAVED_trace_side_effect_free_debug_evaluate =
            (*v8_flags.p()).trace_side_effect_free_debug_evaluate.value();
        (*this).SAVED_hard_abort = (*v8_flags.p()).hard_abort.value();
        // disassembler
        (*this).SAVED_log_colour = (*v8_flags.p()).log_colour.value();
        // inspector
        (*this).SAVED_expose_inspector_scripts = (*v8_flags.p()).expose_inspector_scripts.value();
        // execution.cc
        //
        // Note: the value of this flag may not match what is actually available. In
        // particular, on MacOS, so-called "secondary threads" only get 512kB by
        // default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
        // Blink's V8Initializer::InitializeWorker function for a place where custom
        // thread stack sizes are configured.
        //
        // In other words, be careful about using this process-wide flag.
        (*this).SAVED_stack_size = (*v8_flags.p()).stack_size.value();
        // frames.cc
        (*this).SAVED_max_stack_trace_source_length = (*v8_flags.p()).max_stack_trace_source_length.value();
        // execution.cc, messages.cc
        (*this).SAVED_clear_exceptions_on_js_entry = (*v8_flags.p()).clear_exceptions_on_js_entry.value();
        (*this).SAVED_use_original_message_for_stack_trace =
            (*v8_flags.p()).use_original_message_for_stack_trace.value();
        // counters.cc
        (*this).SAVED_histogram_interval = (*v8_flags.p()).histogram_interval.value();
        // heap-snapshot-generator.cc
        (*this).SAVED_heap_profiler_trace_objects = (*v8_flags.p()).heap_profiler_trace_objects.value();
        (*this).SAVED_heap_profiler_use_embedder_graph = (*v8_flags.p()).heap_profiler_use_embedder_graph.value();
        (*this).SAVED_heap_snapshot_on_oom = (*v8_flags.p()).heap_snapshot_on_oom.value();
        (*this).SAVED_heap_snapshot_path = (*v8_flags.p()).heap_snapshot_path.value();
        (*this).SAVED_heap_snapshot_on_gc = (*v8_flags.p()).heap_snapshot_on_gc.value();
        (*this).SAVED_heap_snapshot_string_limit = (*v8_flags.p()).heap_snapshot_string_limit.value();
        (*this).SAVED_profile_heap_snapshot = (*v8_flags.p()).profile_heap_snapshot.value();
        // sampling-heap-profiler.cc
        (*this).SAVED_sampling_heap_profiler_suppress_randomness =
            (*v8_flags.p()).sampling_heap_profiler_suppress_randomness.value();
        // ic.cc
        (*this).SAVED_log_ic = (*v8_flags.p()).log_ic.value();
        (*this).SAVED_max_valid_polymorphic_map_count = (*v8_flags.p()).max_valid_polymorphic_map_count.value();
        (*this).SAVED_clone_object_sidestep_transitions = (*v8_flags.p()).clone_object_sidestep_transitions.value();
        // map-inl.h
        (*this).SAVED_fast_properties_soft_limit = (*v8_flags.p()).fast_properties_soft_limit.value();
        (*this).SAVED_native_code_counters = (*v8_flags.p()).native_code_counters.value();
        (*this).SAVED_super_ic = (*v8_flags.p()).super_ic.value();
        (*this).SAVED_mega_dom_ic = (*v8_flags.p()).mega_dom_ic.value();
        (*this).SAVED_homomorphic_ic_count = (*v8_flags.p()).homomorphic_ic_count.value();
        // objects.cc
        (*this).SAVED_trace_prototype_users = (*v8_flags.p()).trace_prototype_users.value();
        (*this).SAVED_trace_for_in_enumerate = (*v8_flags.p()).trace_for_in_enumerate.value();
        (*this).SAVED_log_maps = (*v8_flags.p()).log_maps.value();
        (*this).SAVED_log_maps_details = (*v8_flags.p()).log_maps_details.value();
        // parser.cc
        (*this).SAVED_allow_natives_syntax = (*v8_flags.p()).allow_natives_syntax.value();
        (*this).SAVED_allow_natives_for_differential_fuzzing =
            (*v8_flags.p()).allow_natives_for_differential_fuzzing.value();
        (*this).SAVED_parse_only = (*v8_flags.p()).parse_only.value();
        // isolate.cc
        (*this).SAVED_async_stack_traces = (*v8_flags.p()).async_stack_traces.value();
        (*this).SAVED_stack_trace_on_illegal = (*v8_flags.p()).stack_trace_on_illegal.value();
        (*this).SAVED_abort_on_uncaught_exception = (*v8_flags.p()).abort_on_uncaught_exception.value();
        (*this).SAVED_correctness_fuzzer_suppressions = (*v8_flags.p()).correctness_fuzzer_suppressions.value();
        (*this).SAVED_correctness_fuzzer_cross_arch_suppressions =
            (*v8_flags.p()).correctness_fuzzer_cross_arch_suppressions.value();
        (*this).SAVED_rehash_snapshot = (*v8_flags.p()).rehash_snapshot.value();
        (*this).SAVED_hash_seed = (*v8_flags.p()).hash_seed.value();
        (*this).SAVED_random_seed = (*v8_flags.p()).random_seed.value();
        (*this).SAVED_fuzzer_random_seed = (*v8_flags.p()).fuzzer_random_seed.value();
        (*this).SAVED_hashes_collide = (*v8_flags.p()).hashes_collide.value();
        (*this).SAVED_trace_rail = (*v8_flags.p()).trace_rail.value();
        (*this).SAVED_print_all_exceptions = (*v8_flags.p()).print_all_exceptions.value();
        (*this).SAVED_adjust_os_scheduling_parameters = (*v8_flags.p()).adjust_os_scheduling_parameters.value();
        (*this).SAVED_experimental_flush_embedded_blob_icache =
            (*v8_flags.p()).experimental_flush_embedded_blob_icache.value();
        // Flags for short builtin calls feature

        (*this).SAVED_short_builtin_calls = (*v8_flags.p()).short_builtin_calls.value();
        (*this).SAVED_trace_code_range_allocation = (*v8_flags.p()).trace_code_range_allocation.value();
        (*this).SAVED_better_code_range_allocation = (*v8_flags.p()).better_code_range_allocation.value();
        (*this).SAVED_abort_on_far_code_range = (*v8_flags.p()).abort_on_far_code_range.value();
        // runtime.cc
        (*this).SAVED_runtime_call_stats = (*v8_flags.p()).runtime_call_stats.value();
        (*this).SAVED_rcs = (*v8_flags.p()).rcs.value();
        (*this).SAVED_rcs_cpu_time = (*v8_flags.p()).rcs_cpu_time.value();
        // snapshot-common.cc
        (*this).SAVED_verify_snapshot_checksum = (*v8_flags.p()).verify_snapshot_checksum.value();
        (*this).SAVED_profile_deserialization = (*v8_flags.p()).profile_deserialization.value();
        (*this).SAVED_trace_deserialization = (*v8_flags.p()).trace_deserialization.value();
        (*this).SAVED_serialization_statistics = (*v8_flags.p()).serialization_statistics.value();
        // Regexp
        (*this).SAVED_regexp_optimization = (*v8_flags.p()).regexp_optimization.value();
        (*this).SAVED_regexp_atomic_loop = (*v8_flags.p()).regexp_atomic_loop.value();
        (*this).SAVED_regexp_unroll = (*v8_flags.p()).regexp_unroll.value();
        (*this).SAVED_regexp_masked_dispatch = (*v8_flags.p()).regexp_masked_dispatch.value();
        (*this).SAVED_regexp_quick_check = (*v8_flags.p()).regexp_quick_check.value();
        (*this).SAVED_regexp_interpret_all = (*v8_flags.p()).regexp_interpret_all.value();
        // The regexp engine runs in one of three modes. The default is single-tier:
        // compile directly to native code on first use, expressed as tier-up with a
        // zero-tick threshold so that regexp_tier_up_ticks stays a usable knob. A
        // nonzero tick count selects the two-tier pipeline (interpret, then compile);
        // regexp_interpret_all never compiles to native code (and is implied by
        // jitless).
        //
        // regexp_jit_all is an explicit alias for the single-tier default. Its
        // implications are strong on purpose: layering a second, conflicting mode on
        // top of it (e.g. --regexp-jit-all --regexp-interpret-all) is then a flag
        // contradiction rather than silently resolving to one of them.
        (*this).SAVED_regexp_tier_up = (*v8_flags.p()).regexp_tier_up.value();
        (*this).SAVED_regexp_tier_up_ticks = (*v8_flags.p()).regexp_tier_up_ticks.value();
        (*this).SAVED_regexp_jit_all = (*v8_flags.p()).regexp_jit_all.value();
        // clang-format on
        (*this).SAVED_regexp_peephole_optimization = (*v8_flags.p()).regexp_peephole_optimization.value();
        (*this).SAVED_regexp_results_cache = (*v8_flags.p()).regexp_results_cache.value();
        (*this).SAVED_regexp_assemble_from_bytecode = (*v8_flags.p()).regexp_assemble_from_bytecode.value();
        (*this).SAVED_regexp_simd_in_rc = (*v8_flags.p()).regexp_simd_in_rc.value();
        (*this).SAVED_enable_experimental_regexp_engine = (*v8_flags.p()).enable_experimental_regexp_engine.value();
        (*this).SAVED_default_to_experimental_regexp_engine =
            (*v8_flags.p()).default_to_experimental_regexp_engine.value();
        (*this).SAVED_experimental_regexp_engine_capture_group_opt =
            (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.value();
        (*this).SAVED_experimental_regexp_engine_capture_group_opt_max_memory_usage =
            (*v8_flags.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage.value();
        (*this).SAVED_trace_experimental_regexp_engine = (*v8_flags.p()).trace_experimental_regexp_engine.value();
        (*this).SAVED_enable_experimental_regexp_engine_on_excessive_backtracks =
            (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks.value();
        (*this).SAVED_regexp_backtracks_before_fallback = (*v8_flags.p()).regexp_backtracks_before_fallback.value();
        (*this).SAVED_regexp_simd = (*v8_flags.p()).regexp_simd.value();
        (*this).SAVED_trace_read_only_promotion = (*v8_flags.p()).trace_read_only_promotion.value();
        (*this).SAVED_trace_read_only_promotion_verbose = (*v8_flags.p()).trace_read_only_promotion_verbose.value();
        // Testing flags for flag-definitions-unittest.cc
        (*this).SAVED_testing_bool_flag = (*v8_flags.p()).testing_bool_flag.value();
        (*this).SAVED_testing_maybe_bool_flag = (*v8_flags.p()).testing_maybe_bool_flag.value();
        (*this).SAVED_testing_int_flag = (*v8_flags.p()).testing_int_flag.value();
        (*this).SAVED_testing_float_flag = (*v8_flags.p()).testing_float_flag.value();
        (*this).SAVED_testing_string_flag = (*v8_flags.p()).testing_string_flag.value();
        (*this).SAVED_testing_prng_seed = (*v8_flags.p()).testing_prng_seed.value();
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        (*this).SAVED_testing_bool_flag_A = (*v8_flags.p()).testing_bool_flag_A.value();
        (*this).SAVED_testing_bool_flag_B = (*v8_flags.p()).testing_bool_flag_B.value();
        (*this).SAVED_testing_bool_flag_C = (*v8_flags.p()).testing_bool_flag_C.value();
        (*this).SAVED_strict_termination_checks = (*v8_flags.p()).strict_termination_checks.value();
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        (*this).SAVED_fuzzing = (*v8_flags.p()).fuzzing.value();
        (*this).SAVED_hole_fuzzing = (*v8_flags.p()).hole_fuzzing.value();
        (*this).SAVED_sandbox_testing = (*v8_flags.p()).sandbox_testing.value();
        (*this).SAVED_validate_generated_code_include_code =
            (*v8_flags.p()).validate_generated_code_include_code.value();
        (*this).SAVED_validate_generated_code_non_fatal = (*v8_flags.p()).validate_generated_code_non_fatal.value();
        (*this).SAVED_sandbox_trap_fuzzing = (*v8_flags.p()).sandbox_trap_fuzzing.value();
        (*this).SAVED_verify_bytecode_light = (*v8_flags.p()).verify_bytecode_light.value();
        (*this).SAVED_verify_bytecode_full = (*v8_flags.p()).verify_bytecode_full.value();
        (*this).SAVED_sandbox_prohibit_insecure_mode = (*v8_flags.p()).sandbox_prohibit_insecure_mode.value();
        (*this).SAVED_freeze_flags_after_init = (*v8_flags.p()).freeze_flags_after_init.value();
        // mksnapshot.cc
        (*this).SAVED_embedded_src = (*v8_flags.p()).embedded_src.value();
        (*this).SAVED_embedded_variant = (*v8_flags.p()).embedded_variant.value();
        (*this).SAVED_startup_src = (*v8_flags.p()).startup_src.value();
        (*this).SAVED_startup_blob = (*v8_flags.p()).startup_blob.value();
        (*this).SAVED_target_arch = (*v8_flags.p()).target_arch.value();
        (*this).SAVED_target_os = (*v8_flags.p()).target_os.value();
        (*this).SAVED_target_is_simulator = (*v8_flags.p()).target_is_simulator.value();
        (*this).SAVED_turbo_profiling_input = (*v8_flags.p()).turbo_profiling_input.value();
        (*this).SAVED_turbo_log_builtins_count_input = (*v8_flags.p()).turbo_log_builtins_count_input.value();
        // On some platforms, the .text section only has execute permissions.
        (*this).SAVED_text_is_readable = (*v8_flags.p()).text_is_readable.value();
        //
        // Minor mark sweep collector flags.
        //
        (*this).SAVED_trace_minor_ms_parallel_marking = (*v8_flags.p()).trace_minor_ms_parallel_marking.value();
        (*this).SAVED_minor_ms = (*v8_flags.p()).minor_ms.value();
        (*this).SAVED_concurrent_minor_ms_marking = (*v8_flags.p()).concurrent_minor_ms_marking.value();
        (*this).SAVED_minor_ms_min_new_space_capacity_for_concurrent_marking_mb =
            (*v8_flags.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value();
        (*this).SAVED_minor_ms_concurrent_marking_trigger = (*v8_flags.p()).minor_ms_concurrent_marking_trigger.value();
        (*this).SAVED_minor_ms_min_lab_size_kb = (*v8_flags.p()).minor_ms_min_lab_size_kb.value();
        (*this).SAVED_handle_weak_ref_weakly_in_minor_gc = (*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc.value();
        //
        // Dev shell flags
        //

        (*this).SAVED_help = (*v8_flags.p()).help.value();
        (*this).SAVED_print_flag_values = (*v8_flags.p()).print_flag_values.value();
        (*this).SAVED_print_feature_flags_json = (*v8_flags.p()).print_feature_flags_json.value();
        // Slow histograms are also enabled via --dump-counters in d8.
        (*this).SAVED_slow_histograms = (*v8_flags.p()).slow_histograms.value();
        (*this).SAVED_use_external_strings = (*v8_flags.p()).use_external_strings.value();
        (*this).SAVED_map_counters = (*v8_flags.p()).map_counters.value();
        (*this).SAVED_mock_arraybuffer_allocator = (*v8_flags.p()).mock_arraybuffer_allocator.value();
        (*this).SAVED_mock_arraybuffer_allocator_limit = (*v8_flags.p()).mock_arraybuffer_allocator_limit.value();
        (*this).SAVED_multi_mapped_mock_allocator = (*v8_flags.p()).multi_mapped_mock_allocator.value();
        //
        // Logging and profiling flags
        //
        // Logging flag dependencies are also set separately in
        // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
        // list in v8.cc to properly set v8_flags.log and automatically enable it with
        // --log-all.

        // log.cc
        (*this).SAVED_logfile = (*v8_flags.p()).logfile.value();
        (*this).SAVED_logfile_per_isolate = (*v8_flags.p()).logfile_per_isolate.value();
        (*this).SAVED_log = (*v8_flags.p()).log.value();
        (*this).SAVED_log_all = (*v8_flags.p()).log_all.value();
        (*this).SAVED_log_internal_timer_events = (*v8_flags.p()).log_internal_timer_events.value();
        (*this).SAVED_log_timer_events = (*v8_flags.p()).log_timer_events.value();
        (*this).SAVED_log_source_code = (*v8_flags.p()).log_source_code.value();
        (*this).SAVED_log_source_position = (*v8_flags.p()).log_source_position.value();
        (*this).SAVED_log_code = (*v8_flags.p()).log_code.value();
        (*this).SAVED_log_feedback_vector = (*v8_flags.p()).log_feedback_vector.value();
        (*this).SAVED_log_code_disassemble = (*v8_flags.p()).log_code_disassemble.value();
        (*this).SAVED_log_function_events = (*v8_flags.p()).log_function_events.value();
        (*this).SAVED_detailed_line_info = (*v8_flags.p()).detailed_line_info.value();
        (*this).SAVED_prof_include_idle = (*v8_flags.p()).prof_include_idle.value();
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        (*this).SAVED_prof_sampling_interval = (*v8_flags.p()).prof_sampling_interval.value();
        (*this).SAVED_prof_cpp = (*v8_flags.p()).prof_cpp.value();
        (*this).SAVED_prof_browser_mode = (*v8_flags.p()).prof_browser_mode.value();
        (*this).SAVED_prof = (*v8_flags.p()).prof.value();
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        (*this).SAVED_ll_prof = (*v8_flags.p()).ll_prof.value();
        (*this).SAVED_perf_basic_prof = (*v8_flags.p()).perf_basic_prof.value();
        (*this).SAVED_perf_basic_prof_path = (*v8_flags.p()).perf_basic_prof_path.value();
        (*this).SAVED_perf_basic_prof_only_functions = (*v8_flags.p()).perf_basic_prof_only_functions.value();
        (*this).SAVED_perf_prof = (*v8_flags.p()).perf_prof.value();
        (*this).SAVED_perf_prof_path = (*v8_flags.p()).perf_prof_path.value();
        (*this).SAVED_perf_prof_annotate_wasm = (*v8_flags.p()).perf_prof_annotate_wasm.value();
        (*this).SAVED_perf_prof_delete_file = (*v8_flags.p()).perf_prof_delete_file.value();
        (*this).SAVED_perf_prof_unwinding_info = (*v8_flags.p()).perf_prof_unwinding_info.value();
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        (*this).SAVED_gc_fake_mmap = (*v8_flags.p()).gc_fake_mmap.value();
        (*this).SAVED_redirect_code_traces = (*v8_flags.p()).redirect_code_traces.value();
        (*this).SAVED_redirect_code_traces_to = (*v8_flags.p()).redirect_code_traces_to.value();
        (*this).SAVED_print_opt_source = (*v8_flags.p()).print_opt_source.value();
        (*this).SAVED_vtune_prof_annotate_wasm = (*v8_flags.p()).vtune_prof_annotate_wasm.value();
        (*this).SAVED_win64_unwinding_info = (*v8_flags.p()).win64_unwinding_info.value();
        (*this).SAVED_interpreted_frames_native_stack = (*v8_flags.p()).interpreted_frames_native_stack.value();
        (*this).SAVED_print_builtin_size = (*v8_flags.p()).print_builtin_size.value();
        //
        // Predictable mode related flags.
        //

        (*this).SAVED_predictable = (*v8_flags.p()).predictable.value();
        (*this).SAVED_predictable_gc_schedule = (*v8_flags.p()).predictable_gc_schedule.value();
        //
        // Threading related flags.
        //

        (*this).SAVED_single_threaded = (*v8_flags.p()).single_threaded.value();
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        (*this).SAVED_single_threaded_gc = (*v8_flags.p()).single_threaded_gc.value();
        (*this).SAVED_single_threaded_gc_in_background = (*v8_flags.p()).single_threaded_gc_in_background.value();
        (*this).SAVED_parallel_pause_for_gc_in_background = (*v8_flags.p()).parallel_pause_for_gc_in_background.value();
        (*this).SAVED_incremental_marking_for_gc_in_background =
            (*v8_flags.p()).incremental_marking_for_gc_in_background.value();
        (*this).SAVED_shared_heap = (*v8_flags.p()).shared_heap.value();
        (*this).SAVED_empty_shared_heap = (*v8_flags.p()).empty_shared_heap.value();
        (*this).SAVED_proto_assign_seq_opt = (*v8_flags.p()).proto_assign_seq_opt.value();
        (*this).SAVED_proto_assign_seq_opt_count = (*v8_flags.p()).proto_assign_seq_opt_count.value();
        (*this).SAVED_proto_assign_seq_lazy_func_opt = (*v8_flags.p()).proto_assign_seq_lazy_func_opt.value();
        (*this).SAVED_private_field_bytecodes = (*v8_flags.p()).private_field_bytecodes.value();
        (*this).SAVED_track_array_buffer_views = (*v8_flags.p()).track_array_buffer_views.value();
        (*this).SAVED_superspreading = (*v8_flags.p()).superspreading.value();
        (*this).SAVED_fast_proxy_ic = (*v8_flags.p()).fast_proxy_ic.value();
        (*this).SAVED_is_standalone_d8_shell = (*v8_flags.p()).is_standalone_d8_shell.value();
        // Runs a program as security POC. This mode is used to determine whether a bug
        // in a program is a security problem. V8 supports many different configurations
        // and modes that are sometimes incomplete or incompatible. The flag aims at
        // providing guidance on what is actually considered a security issue. The flag
        // must be passed as first argument.
        //
        // Note: The mode may be insufficient and/or incomplete. Passing this flag does
        // not guarantee a bug will be classified as a valid vulnerability. The V8 team
        // reserves the right to make the final determination on security impact during
        // triage. See docs/security/triaging.md.
        // Note: Unsafe-flag implications for `run_as_security_poc` and
        // `run_as_sandbox_security_poc` are defined near `disallow_unsafe_flags` above
        // so they take effect before `DISALLOW_UNSAFE_FLAG` implications.
        (*this).SAVED_run_as_security_poc = (*v8_flags.p()).run_as_security_poc.value();
        // Runs a program as sandbox security POC. This mode is used to determine
        // whether a bug in a program can lead to a sandbox violation. The mode enables
        // the memory corruption APIs and as such allows to directly modify untrusted V8
        // heap contents. V8 supports many different configurations and modes that are
        // sometimes incomplete or incompatible. The flag aims at providing guidance on
        // what is actually considered a security issue. The flag must be passed as
        // first argument.
        //
        // Note: The mode may be insufficient and/or incomplete. Passing this flag does
        // not guarantee a bug will be classified as a valid vulnerability. The V8 team
        // reserves the right to make the final determination on security impact during
        // triage. See docs/security/triaging.md.
        (*this).SAVED_run_as_sandbox_security_poc = (*v8_flags.p()).run_as_sandbox_security_poc.value();
    }

    pub unsafe fn dtor(this: *mut Self) {
        let all_flags = Flags();
        for i in 0..all_flags.size() {
            Flag::ReleaseDynamicAllocations(all_flags.op_index(i));
            *all_flags.op_index(i) = *vector_Flag::op_index(&raw mut (*this).saved_flags_, i);
        }
        //
        // Flags in all modes.
        //

        // Experimental features: Features that are still considered experimental and
        // which are not ready for fuzz testing should be defined using this macro. The
        // feature will then imply --experimental, which will indicate to the user that
        // they are running an experimental configuration of V8. Experimental features
        // are always disabled by default. When these features mature, the flag should
        // first turn into a regular feature flag (still disabled by default) and then
        // ideally be staged behind (for example) --future before being enabled by
        // default.
        if (*this).SAVED_experimental != (*v8_flags.p()).experimental.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).experimental, (*this).SAVED_experimental);
        }
        if (*this).SAVED_array_destructure_bytecode != (*v8_flags.p()).array_destructure_bytecode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).array_destructure_bytecode,
                (*this).SAVED_array_destructure_bytecode,
            );
        }
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        if (*this).SAVED_test_only_unsafe != (*v8_flags.p()).test_only_unsafe.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).test_only_unsafe,
                (*this).SAVED_test_only_unsafe,
            );
        }
        if (*this).SAVED_disallow_unsafe_flags != (*v8_flags.p()).disallow_unsafe_flags.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).disallow_unsafe_flags,
                (*this).SAVED_disallow_unsafe_flags,
            );
        }
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        if (*this).SAVED_developer_only_features != (*v8_flags.p()).developer_only_features.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).developer_only_features,
                (*this).SAVED_developer_only_features,
            );
        }
        if (*this).SAVED_disallow_developer_only_features != (*v8_flags.p()).disallow_developer_only_features.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).disallow_developer_only_features,
                (*this).SAVED_disallow_developer_only_features,
            );
        }
        if (*this).SAVED_flag_processing_mode != (*v8_flags.p()).flag_processing_mode.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).flag_processing_mode,
                (*this).SAVED_flag_processing_mode,
            );
        }
        // Flags for language modes and experimental language features.
        if (*this).SAVED_use_strict != (*v8_flags.p()).use_strict.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).use_strict, (*this).SAVED_use_strict);
        }
        if (*this).SAVED_trace_temporal != (*v8_flags.p()).trace_temporal.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_temporal, (*this).SAVED_trace_temporal);
        }
        if (*this).SAVED_js_postmessage_share_immutable_arraybuffer
            != (*v8_flags.p()).js_postmessage_share_immutable_arraybuffer.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_postmessage_share_immutable_arraybuffer,
                (*this).SAVED_js_postmessage_share_immutable_arraybuffer,
            );
        }
        if (*this).SAVED_builtin_subclassing != (*v8_flags.p()).builtin_subclassing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).builtin_subclassing,
                (*this).SAVED_builtin_subclassing,
            );
        }
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `SetSharedArrayBufferConstructorEnabledCallback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        if (*this).SAVED_enable_sharedarraybuffer_per_context
            != (*v8_flags.p()).enable_sharedarraybuffer_per_context.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_sharedarraybuffer_per_context,
                (*this).SAVED_enable_sharedarraybuffer_per_context,
            );
        }
        if (*this).SAVED_js_nonextensible_applies_to_private
            != (*v8_flags.p()).js_nonextensible_applies_to_private.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_nonextensible_applies_to_private,
                (*this).SAVED_js_nonextensible_applies_to_private,
            );
        }
        if (*this).SAVED_for_of_optimization != (*v8_flags.p()).for_of_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).for_of_optimization,
                (*this).SAVED_for_of_optimization,
            );
        }
        if (*this).SAVED_enable_queue_microtask != (*v8_flags.p()).enable_queue_microtask.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_queue_microtask,
                (*this).SAVED_enable_queue_microtask,
            );
        }
        if (*this).SAVED_icu_timezone_data != (*v8_flags.p()).icu_timezone_data.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).icu_timezone_data,
                (*this).SAVED_icu_timezone_data,
            );
        }
        if (*this).SAVED_icu_datetime_compat_lang != (*v8_flags.p()).icu_datetime_compat_lang.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).icu_datetime_compat_lang,
                (*this).SAVED_icu_datetime_compat_lang,
            );
        }
        if (*this).SAVED_intl_date_time_pattern_generator_cache_eviction
            != (*v8_flags.p()).intl_date_time_pattern_generator_cache_eviction.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).intl_date_time_pattern_generator_cache_eviction,
                (*this).SAVED_intl_date_time_pattern_generator_cache_eviction,
            );
        }
        if (*this).SAVED_use_icu4x_normalizer != (*v8_flags.p()).use_icu4x_normalizer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).use_icu4x_normalizer,
                (*this).SAVED_use_icu4x_normalizer,
            );
        }
        if (*this).SAVED_ecma402_icu4x_plural_rules != (*v8_flags.p()).ecma402_icu4x_plural_rules.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).ecma402_icu4x_plural_rules,
                (*this).SAVED_ecma402_icu4x_plural_rules,
            );
        }
        if (*this).SAVED_stress_snapshot != (*v8_flags.p()).stress_snapshot.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).stress_snapshot, (*this).SAVED_stress_snapshot);
        }
        if (*this).SAVED_lite_mode != (*v8_flags.p()).lite_mode.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).lite_mode, (*this).SAVED_lite_mode);
        }
        if (*this).SAVED_conservative_stack_scanning != (*v8_flags.p()).conservative_stack_scanning.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).conservative_stack_scanning,
                (*this).SAVED_conservative_stack_scanning,
            );
        }
        if (*this).SAVED_scavenger_conservative_object_pinning
            != (*v8_flags.p()).scavenger_conservative_object_pinning.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_conservative_object_pinning,
                (*this).SAVED_scavenger_conservative_object_pinning,
            );
        }
        if (*this).SAVED_stress_scavenger_conservative_object_pinning
            != (*v8_flags.p()).stress_scavenger_conservative_object_pinning.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_scavenger_conservative_object_pinning,
                (*this).SAVED_stress_scavenger_conservative_object_pinning,
            );
        }
        if (*this).SAVED_stress_scavenger_conservative_object_pinning_random
            != (*v8_flags.p()).stress_scavenger_conservative_object_pinning_random.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_scavenger_conservative_object_pinning_random,
                (*this).SAVED_stress_scavenger_conservative_object_pinning_random,
            );
        }
        if (*this).SAVED_scavenger_precise_object_pinning != (*v8_flags.p()).scavenger_precise_object_pinning.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_precise_object_pinning,
                (*this).SAVED_scavenger_precise_object_pinning,
            );
        }
        if (*this).SAVED_scavenger_updates_allocation_limit
            != (*v8_flags.p()).scavenger_updates_allocation_limit.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_updates_allocation_limit,
                (*this).SAVED_scavenger_updates_allocation_limit,
            );
        }
        if (*this).SAVED_precise_object_pinning != (*v8_flags.p()).precise_object_pinning.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).precise_object_pinning,
                (*this).SAVED_precise_object_pinning,
            );
        }
        if (*this).SAVED_scavenger_promote_quarantined_pages
            != (*v8_flags.p()).scavenger_promote_quarantined_pages.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_promote_quarantined_pages,
                (*this).SAVED_scavenger_promote_quarantined_pages,
            );
        }
        if (*this).SAVED_scavenger_chaos_mode != (*v8_flags.p()).scavenger_chaos_mode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_chaos_mode,
                (*this).SAVED_scavenger_chaos_mode,
            );
        }
        if (*this).SAVED_scavenger_chaos_mode_threshold != (*v8_flags.p()).scavenger_chaos_mode_threshold.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).scavenger_chaos_mode_threshold,
                (*this).SAVED_scavenger_chaos_mode_threshold,
            );
        }
        if (*this).SAVED_scavenger_high_survival_threshold != (*v8_flags.p()).scavenger_high_survival_threshold.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).scavenger_high_survival_threshold,
                (*this).SAVED_scavenger_high_survival_threshold,
            );
        }
        if (*this).SAVED_scavenger_high_survival_promotion != (*v8_flags.p()).scavenger_high_survival_promotion.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_high_survival_promotion,
                (*this).SAVED_scavenger_high_survival_promotion,
            );
        }
        if (*this).SAVED_scavenger_fast_growth != (*v8_flags.p()).scavenger_fast_growth.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).scavenger_fast_growth,
                (*this).SAVED_scavenger_fast_growth,
            );
        }
        if (*this).SAVED_force_emit_interrupt_budget_checks
            != (*v8_flags.p()).force_emit_interrupt_budget_checks.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).force_emit_interrupt_budget_checks,
                (*this).SAVED_force_emit_interrupt_budget_checks,
            );
        }
        if (*this).SAVED_maglev != (*v8_flags.p()).maglev.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev, (*this).SAVED_maglev);
        }
        if (*this).SAVED_maglev_future != (*v8_flags.p()).maglev_future.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_future, (*this).SAVED_maglev_future);
        }
        if (*this).SAVED_optimize_on_next_call_optimizes_to_maglev
            != (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev,
                (*this).SAVED_optimize_on_next_call_optimizes_to_maglev,
            );
        }
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        if (*this).SAVED_stress_maglev != (*v8_flags.p()).stress_maglev.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).stress_maglev, (*this).SAVED_stress_maglev);
        }
        if (*this).SAVED_maglev_max_small_graph_size != (*v8_flags.p()).maglev_max_small_graph_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maglev_max_small_graph_size,
                (*this).SAVED_maglev_max_small_graph_size,
            );
        }
        if (*this).SAVED_maglev_as_top_tier != (*v8_flags.p()).maglev_as_top_tier.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_as_top_tier,
                (*this).SAVED_maglev_as_top_tier,
            );
        }
        if (*this).SAVED_maglev_inlining != (*v8_flags.p()).maglev_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_inlining, (*this).SAVED_maglev_inlining);
        }
        if (*this).SAVED_maglev_disable_builtin_reducers != (*v8_flags.p()).maglev_disable_builtin_reducers.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_disable_builtin_reducers,
                (*this).SAVED_maglev_disable_builtin_reducers,
            );
        }
        if (*this).SAVED_maglev_loop_peeling != (*v8_flags.p()).maglev_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_loop_peeling,
                (*this).SAVED_maglev_loop_peeling,
            );
        }
        if (*this).SAVED_maglev_optimistic_peeled_loops != (*v8_flags.p()).maglev_optimistic_peeled_loops.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_optimistic_peeled_loops,
                (*this).SAVED_maglev_optimistic_peeled_loops,
            );
        }
        if (*this).SAVED_maglev_loop_peeling_max_size != (*v8_flags.p()).maglev_loop_peeling_max_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maglev_loop_peeling_max_size,
                (*this).SAVED_maglev_loop_peeling_max_size,
            );
        }
        if (*this).SAVED_maglev_loop_peeling_max_size_cumulative
            != (*v8_flags.p()).maglev_loop_peeling_max_size_cumulative.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maglev_loop_peeling_max_size_cumulative,
                (*this).SAVED_maglev_loop_peeling_max_size_cumulative,
            );
        }
        if (*this).SAVED_maglev_deopt_data_on_background != (*v8_flags.p()).maglev_deopt_data_on_background.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_deopt_data_on_background,
                (*this).SAVED_maglev_deopt_data_on_background,
            );
        }
        if (*this).SAVED_maglev_build_code_on_background != (*v8_flags.p()).maglev_build_code_on_background.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_build_code_on_background,
                (*this).SAVED_maglev_build_code_on_background,
            );
        }
        if (*this).SAVED_maglev_destroy_on_background != (*v8_flags.p()).maglev_destroy_on_background.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_destroy_on_background,
                (*this).SAVED_maglev_destroy_on_background,
            );
        }
        if (*this).SAVED_maglev_inline_api_calls != (*v8_flags.p()).maglev_inline_api_calls.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_inline_api_calls,
                (*this).SAVED_maglev_inline_api_calls,
            );
        }
        if (*this).SAVED_maglev_cons_string_elision != (*v8_flags.p()).maglev_cons_string_elision.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_cons_string_elision,
                (*this).SAVED_maglev_cons_string_elision,
            );
        }
        if (*this).SAVED_maglev_poly_calls != (*v8_flags.p()).maglev_poly_calls.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_poly_calls,
                (*this).SAVED_maglev_poly_calls,
            );
        }
        if (*this).SAVED_maglev_truncation != (*v8_flags.p()).maglev_truncation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_truncation,
                (*this).SAVED_maglev_truncation,
            );
        }
        if (*this).SAVED_trace_maglev_truncation != (*v8_flags.p()).trace_maglev_truncation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_truncation,
                (*this).SAVED_trace_maglev_truncation,
            );
        }
        if (*this).SAVED_turbolev_truncated_int32_phis != (*v8_flags.p()).turbolev_truncated_int32_phis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_truncated_int32_phis,
                (*this).SAVED_turbolev_truncated_int32_phis,
            );
        }
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        if (*this).SAVED_maglev_range_analysis != (*v8_flags.p()).maglev_range_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_range_analysis,
                (*this).SAVED_maglev_range_analysis,
            );
        }
        if (*this).SAVED_trace_maglev_range_analysis != (*v8_flags.p()).trace_maglev_range_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_range_analysis,
                (*this).SAVED_trace_maglev_range_analysis,
            );
        }
        if (*this).SAVED_trace_maglev_kna != (*v8_flags.p()).trace_maglev_kna.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_kna,
                (*this).SAVED_trace_maglev_kna,
            );
        }
        if (*this).SAVED_maglev_use_unreliable_maps != (*v8_flags.p()).maglev_use_unreliable_maps.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_use_unreliable_maps,
                (*this).SAVED_maglev_use_unreliable_maps,
            );
        }
        if (*this).SAVED_maglev_range_verification != (*v8_flags.p()).maglev_range_verification.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_range_verification,
                (*this).SAVED_maglev_range_verification,
            );
        }
        if (*this).SAVED_maglev_verify_dominance != (*v8_flags.p()).maglev_verify_dominance.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_verify_dominance,
                (*this).SAVED_maglev_verify_dominance,
            );
        }
        if (*this).SAVED_concurrent_maglev_max_threads != (*v8_flags.p()).concurrent_maglev_max_threads.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).concurrent_maglev_max_threads,
                (*this).SAVED_concurrent_maglev_max_threads,
            );
        }
        if (*this).SAVED_concurrent_maglev_high_priority_threads
            != (*v8_flags.p()).concurrent_maglev_high_priority_threads.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_maglev_high_priority_threads,
                (*this).SAVED_concurrent_maglev_high_priority_threads,
            );
        }
        if (*this).SAVED_max_maglev_inline_depth != (*v8_flags.p()).max_maglev_inline_depth.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inline_depth,
                (*this).SAVED_max_maglev_inline_depth,
            );
        }
        if (*this).SAVED_max_maglev_hard_inline_depth != (*v8_flags.p()).max_maglev_hard_inline_depth.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_hard_inline_depth,
                (*this).SAVED_max_maglev_hard_inline_depth,
            );
        }
        if (*this).SAVED_max_maglev_inlined_bytecode_size != (*v8_flags.p()).max_maglev_inlined_bytecode_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inlined_bytecode_size,
                (*this).SAVED_max_maglev_inlined_bytecode_size,
            );
        }
        if (*this).SAVED_max_maglev_inlined_bytecode_size_cumulative
            != (*v8_flags.p()).max_maglev_inlined_bytecode_size_cumulative.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inlined_bytecode_size_cumulative,
                (*this).SAVED_max_maglev_inlined_bytecode_size_cumulative,
            );
        }
        if (*this).SAVED_max_maglev_inlined_bytecode_size_small_total
            != (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_total.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_total,
                (*this).SAVED_max_maglev_inlined_bytecode_size_small_total,
            );
        }
        if (*this).SAVED_max_maglev_inlined_bytecode_size_small
            != (*v8_flags.p()).max_maglev_inlined_bytecode_size_small.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inlined_bytecode_size_small,
                (*this).SAVED_max_maglev_inlined_bytecode_size_small,
            );
        }
        if (*this).SAVED_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
            != (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out,
                (*this).SAVED_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out,
            );
        }
        if (*this).SAVED_min_maglev_inlining_frequency != (*v8_flags.p()).min_maglev_inlining_frequency.value() {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).min_maglev_inlining_frequency,
                (*this).SAVED_min_maglev_inlining_frequency,
            );
        }
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        if (*this).SAVED_max_turbolev_inline_depth != (*v8_flags.p()).max_turbolev_inline_depth.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_turbolev_inline_depth,
                (*this).SAVED_max_turbolev_inline_depth,
            );
        }
        if (*this).SAVED_maglev_reuse_stack_slots != (*v8_flags.p()).maglev_reuse_stack_slots.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_reuse_stack_slots,
                (*this).SAVED_maglev_reuse_stack_slots,
            );
        }
        if (*this).SAVED_maglev_untagged_phis != (*v8_flags.p()).maglev_untagged_phis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_untagged_phis,
                (*this).SAVED_maglev_untagged_phis,
            );
        }
        if (*this).SAVED_maglev_untagged_phis_bisect_limit != (*v8_flags.p()).maglev_untagged_phis_bisect_limit.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maglev_untagged_phis_bisect_limit,
                (*this).SAVED_maglev_untagged_phis_bisect_limit,
            );
        }
        if (*this).SAVED_turbolev_untagged_phis != (*v8_flags.p()).turbolev_untagged_phis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_untagged_phis,
                (*this).SAVED_turbolev_untagged_phis,
            );
        }
        if (*this).SAVED_maglev_hoist_osr_value_phi_untagging
            != (*v8_flags.p()).maglev_hoist_osr_value_phi_untagging.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_hoist_osr_value_phi_untagging,
                (*this).SAVED_maglev_hoist_osr_value_phi_untagging,
            );
        }
        if (*this).SAVED_maglev_speculative_hoist_phi_untagging
            != (*v8_flags.p()).maglev_speculative_hoist_phi_untagging.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_speculative_hoist_phi_untagging,
                (*this).SAVED_maglev_speculative_hoist_phi_untagging,
            );
        }
        if (*this).SAVED_maglev_cse != (*v8_flags.p()).maglev_cse.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_cse, (*this).SAVED_maglev_cse);
        }
        if (*this).SAVED_maglev_non_eager_inlining != (*v8_flags.p()).maglev_non_eager_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_non_eager_inlining,
                (*this).SAVED_maglev_non_eager_inlining,
            );
        }
        if (*this).SAVED_turbolev_non_eager_inlining != (*v8_flags.p()).turbolev_non_eager_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_non_eager_inlining,
                (*this).SAVED_turbolev_non_eager_inlining,
            );
        }
        if (*this).SAVED_turbolev_non_eager_loop_peeling != (*v8_flags.p()).turbolev_non_eager_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_non_eager_loop_peeling,
                (*this).SAVED_turbolev_non_eager_loop_peeling,
            );
        }
        if (*this).SAVED_turbolev_eager_loop_peeling_osr != (*v8_flags.p()).turbolev_eager_loop_peeling_osr.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_eager_loop_peeling_osr,
                (*this).SAVED_turbolev_eager_loop_peeling_osr,
            );
        }
        if (*this).SAVED_turbolev_trace_loop_peeling != (*v8_flags.p()).turbolev_trace_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_trace_loop_peeling,
                (*this).SAVED_turbolev_trace_loop_peeling,
            );
        }
        if (*this).SAVED_maglev_filter != (*v8_flags.p()).maglev_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).maglev_filter,
                (*this).SAVED_maglev_filter,
            );
        }
        if (*this).SAVED_maglev_print_filter != (*v8_flags.p()).maglev_print_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).maglev_print_filter,
                (*this).SAVED_maglev_print_filter,
            );
        }
        if (*this).SAVED_maglev_assert != (*v8_flags.p()).maglev_assert.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_assert, (*this).SAVED_maglev_assert);
        }
        if (*this).SAVED_maglev_assert_types != (*v8_flags.p()).maglev_assert_types.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_assert_types,
                (*this).SAVED_maglev_assert_types,
            );
        }
        if (*this).SAVED_maglev_break_on_entry != (*v8_flags.p()).maglev_break_on_entry.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_break_on_entry,
                (*this).SAVED_maglev_break_on_entry,
            );
        }
        if (*this).SAVED_maglev_print_bytecode != (*v8_flags.p()).maglev_print_bytecode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_print_bytecode,
                (*this).SAVED_maglev_print_bytecode,
            );
        }
        if (*this).SAVED_maglev_print_feedback != (*v8_flags.p()).maglev_print_feedback.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_print_feedback,
                (*this).SAVED_maglev_print_feedback,
            );
        }
        if (*this).SAVED_maglev_print_inlined != (*v8_flags.p()).maglev_print_inlined.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_print_inlined,
                (*this).SAVED_maglev_print_inlined,
            );
        }
        if (*this).SAVED_maglev_print_provenance != (*v8_flags.p()).maglev_print_provenance.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_print_provenance,
                (*this).SAVED_maglev_print_provenance,
            );
        }
        if (*this).SAVED_print_maglev_code != (*v8_flags.p()).print_maglev_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_maglev_code,
                (*this).SAVED_print_maglev_code,
            );
        }
        if (*this).SAVED_trace_with_compilation_id != (*v8_flags.p()).trace_with_compilation_id.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_with_compilation_id,
                (*this).SAVED_trace_with_compilation_id,
            );
        }
        if (*this).SAVED_trace_maglev_graph_building != (*v8_flags.p()).trace_maglev_graph_building.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_graph_building,
                (*this).SAVED_trace_maglev_graph_building,
            );
        }
        if (*this).SAVED_trace_maglev_graph_optimizer != (*v8_flags.p()).trace_maglev_graph_optimizer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_graph_optimizer,
                (*this).SAVED_trace_maglev_graph_optimizer,
            );
        }
        if (*this).SAVED_trace_maglev_loop_speeling != (*v8_flags.p()).trace_maglev_loop_speeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_loop_speeling,
                (*this).SAVED_trace_maglev_loop_speeling,
            );
        }
        if (*this).SAVED_trace_maglev_inlining != (*v8_flags.p()).trace_maglev_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_inlining,
                (*this).SAVED_trace_maglev_inlining,
            );
        }
        if (*this).SAVED_trace_maglev_kna_processor != (*v8_flags.p()).trace_maglev_kna_processor.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_kna_processor,
                (*this).SAVED_trace_maglev_kna_processor,
            );
        }
        if (*this).SAVED_trace_maglev_scope_info != (*v8_flags.p()).trace_maglev_scope_info.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_scope_info,
                (*this).SAVED_trace_maglev_scope_info,
            );
        }
        if (*this).SAVED_trace_maglev != (*v8_flags.p()).trace_maglev.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_maglev, (*this).SAVED_trace_maglev);
        }
        if (*this).SAVED_trace_maglev_file_prefix != (*v8_flags.p()).trace_maglev_file_prefix.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).trace_maglev_file_prefix,
                (*this).SAVED_trace_maglev_file_prefix,
            );
        }
        if (*this).SAVED_print_maglev_deopt_verbose != (*v8_flags.p()).print_maglev_deopt_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_maglev_deopt_verbose,
                (*this).SAVED_print_maglev_deopt_verbose,
            );
        }
        if (*this).SAVED_print_maglev_graph != (*v8_flags.p()).print_maglev_graph.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_maglev_graph,
                (*this).SAVED_print_maglev_graph,
            );
        }
        if (*this).SAVED_print_maglev_graphs != (*v8_flags.p()).print_maglev_graphs.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_maglev_graphs,
                (*this).SAVED_print_maglev_graphs,
            );
        }
        if (*this).SAVED_trace_maglev_phi_untagging != (*v8_flags.p()).trace_maglev_phi_untagging.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_phi_untagging,
                (*this).SAVED_trace_maglev_phi_untagging,
            );
        }
        if (*this).SAVED_trace_maglev_regalloc != (*v8_flags.p()).trace_maglev_regalloc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_regalloc,
                (*this).SAVED_trace_maglev_regalloc,
            );
        }
        if (*this).SAVED_maglev_stats != (*v8_flags.p()).maglev_stats.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_stats, (*this).SAVED_maglev_stats);
        }
        if (*this).SAVED_maglev_stats_nvp != (*v8_flags.p()).maglev_stats_nvp.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_stats_nvp,
                (*this).SAVED_maglev_stats_nvp,
            );
        }
        // TODO(v8:7700): Remove once stable.
        if (*this).SAVED_maglev_function_context_specialization
            != (*v8_flags.p()).maglev_function_context_specialization.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_function_context_specialization,
                (*this).SAVED_maglev_function_context_specialization,
            );
        }
        if (*this).SAVED_additive_safe_int_feedback != (*v8_flags.p()).additive_safe_int_feedback.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).additive_safe_int_feedback,
                (*this).SAVED_additive_safe_int_feedback,
            );
        }
        if (*this).SAVED_turbolev_additive_safe_int_feedback
            != (*v8_flags.p()).turbolev_additive_safe_int_feedback.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_additive_safe_int_feedback,
                (*this).SAVED_turbolev_additive_safe_int_feedback,
            );
        }
        if (*this).SAVED_enable_enumerated_keyed_access_bytecode
            != (*v8_flags.p()).enable_enumerated_keyed_access_bytecode.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_enumerated_keyed_access_bytecode,
                (*this).SAVED_enable_enumerated_keyed_access_bytecode,
            );
        }
        if (*this).SAVED_script_context_cells != (*v8_flags.p()).script_context_cells.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).script_context_cells,
                (*this).SAVED_script_context_cells,
            );
        }
        if (*this).SAVED_function_context_cells != (*v8_flags.p()).function_context_cells.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).function_context_cells,
                (*this).SAVED_function_context_cells,
            );
        }
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        if (*this).SAVED_function_context_cells_max_size != (*v8_flags.p()).function_context_cells_max_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).function_context_cells_max_size,
                (*this).SAVED_function_context_cells_max_size,
            );
        }
        if (*this).SAVED_empty_context_extension_dep != (*v8_flags.p()).empty_context_extension_dep.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).empty_context_extension_dep,
                (*this).SAVED_empty_context_extension_dep,
            );
        }
        if (*this).SAVED_json_stringify_fast_path != (*v8_flags.p()).json_stringify_fast_path.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).json_stringify_fast_path,
                (*this).SAVED_json_stringify_fast_path,
            );
        }
        if (*this).SAVED_json_parse_max_heuristically_internalized_strings
            != (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).json_parse_max_heuristically_internalized_strings,
                (*this).SAVED_json_parse_max_heuristically_internalized_strings,
            );
        }
        if (*this).SAVED_trace_json_parse_internalization != (*v8_flags.p()).trace_json_parse_internalization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_json_parse_internalization,
                (*this).SAVED_trace_json_parse_internalization,
            );
        }
        // TODO(jgruber): Remove this flag.
        if (*this).SAVED_cache_property_key_string_adds != (*v8_flags.p()).cache_property_key_string_adds.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).cache_property_key_string_adds,
                (*this).SAVED_cache_property_key_string_adds,
            );
        }
        if (*this).SAVED_smi_string_cache_size != (*v8_flags.p()).smi_string_cache_size.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).smi_string_cache_size,
                (*this).SAVED_smi_string_cache_size,
            );
        }
        if (*this).SAVED_double_string_cache_size != (*v8_flags.p()).double_string_cache_size.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).double_string_cache_size,
                (*this).SAVED_double_string_cache_size,
            );
        }
        if (*this).SAVED_trace_number_string_cache != (*v8_flags.p()).trace_number_string_cache.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_number_string_cache,
                (*this).SAVED_trace_number_string_cache,
            );
        }
        if (*this).SAVED_maglev_inline_date_accessors != (*v8_flags.p()).maglev_inline_date_accessors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_inline_date_accessors,
                (*this).SAVED_maglev_inline_date_accessors,
            );
        }
        if (*this).SAVED_turbofan_inline_date_accessors != (*v8_flags.p()).turbofan_inline_date_accessors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbofan_inline_date_accessors,
                (*this).SAVED_turbofan_inline_date_accessors,
            );
        }
        if (*this).SAVED_inline_date_accessors != (*v8_flags.p()).inline_date_accessors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).inline_date_accessors,
                (*this).SAVED_inline_date_accessors,
            );
        }
        if (*this).SAVED_extensible_ro_snapshot != (*v8_flags.p()).extensible_ro_snapshot.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).extensible_ro_snapshot,
                (*this).SAVED_extensible_ro_snapshot,
            );
        }
        if (*this).SAVED_max_opt != (*v8_flags.p()).max_opt.value() {
            FlagValue::<u32>::Overwrite_u32(&raw mut (*v8_flags.p()).max_opt, (*this).SAVED_max_opt);
        }
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_efficiency_mode,
            &(*v8_flags.p()).efficiency_mode.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).efficiency_mode,
                (*this).SAVED_efficiency_mode,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_battery_saver_mode,
            &(*v8_flags.p()).battery_saver_mode.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).battery_saver_mode,
                (*this).SAVED_battery_saver_mode,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_memory_saver_mode,
            &(*v8_flags.p()).memory_saver_mode.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).memory_saver_mode,
                (*this).SAVED_memory_saver_mode,
            );
        }
        if (*this).SAVED_efficiency_mode_disable_turbofan != (*v8_flags.p()).efficiency_mode_disable_turbofan.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).efficiency_mode_disable_turbofan,
                (*this).SAVED_efficiency_mode_disable_turbofan,
            );
        }
        if (*this).SAVED_efficiency_mode_delay_turbofan_multiply
            != (*v8_flags.p()).efficiency_mode_delay_turbofan_multiply.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).efficiency_mode_delay_turbofan_multiply,
                (*this).SAVED_efficiency_mode_delay_turbofan_multiply,
            );
        }
        // Flag to select wasm trace mark type
        if (*this).SAVED_wasm_trace_native != (*v8_flags.p()).wasm_trace_native.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).wasm_trace_native,
                (*this).SAVED_wasm_trace_native,
            );
        }
        if (*this).SAVED_jitless != (*v8_flags.p()).jitless.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).jitless, (*this).SAVED_jitless);
        }
        if (*this).SAVED_disable_optimizing_compilers != (*v8_flags.p()).disable_optimizing_compilers.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).disable_optimizing_compilers,
                (*this).SAVED_disable_optimizing_compilers,
            );
        }
        if (*this).SAVED_memory_protection_keys != (*v8_flags.p()).memory_protection_keys.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).memory_protection_keys,
                (*this).SAVED_memory_protection_keys,
            );
        }
        if (*this).SAVED_force_memory_protection_keys != (*v8_flags.p()).force_memory_protection_keys.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).force_memory_protection_keys,
                (*this).SAVED_force_memory_protection_keys,
            );
        }
        if (*this).SAVED_assert_types != (*v8_flags.p()).assert_types.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).assert_types, (*this).SAVED_assert_types);
        }
        if (*this).SAVED_turboshaft_assert_types != (*v8_flags.p()).turboshaft_assert_types.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_assert_types,
                (*this).SAVED_turboshaft_assert_types,
            );
        }
        // Enable verification of SimplifiedLowering in debug builds.
        if (*this).SAVED_verify_simplified_lowering != (*v8_flags.p()).verify_simplified_lowering.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_simplified_lowering,
                (*this).SAVED_verify_simplified_lowering,
            );
        }
        if (*this).SAVED_trace_compilation_dependencies != (*v8_flags.p()).trace_compilation_dependencies.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_compilation_dependencies,
                (*this).SAVED_trace_compilation_dependencies,
            );
        }
        if (*this).SAVED_unmap_holes != (*v8_flags.p()).unmap_holes.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).unmap_holes, (*this).SAVED_unmap_holes);
        }
        // Flags for experimental implementation features.
        if (*this).SAVED_page_promotion != (*v8_flags.p()).page_promotion.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).page_promotion, (*this).SAVED_page_promotion);
        }
        if (*this).SAVED_page_promotion_on_evacuation_failure
            != (*v8_flags.p()).page_promotion_on_evacuation_failure.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).page_promotion_on_evacuation_failure,
                (*this).SAVED_page_promotion_on_evacuation_failure,
            );
        }
        if (*this).SAVED_page_promotion_threshold != (*v8_flags.p()).page_promotion_threshold.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).page_promotion_threshold,
                (*this).SAVED_page_promotion_threshold,
            );
        }
        if (*this).SAVED_minor_ms_page_promotion_threshold != (*v8_flags.p()).minor_ms_page_promotion_threshold.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).minor_ms_page_promotion_threshold,
                (*this).SAVED_minor_ms_page_promotion_threshold,
            );
        }
        if (*this).SAVED_minor_ms_page_promotion_max_lab_threshold
            != (*v8_flags.p()).minor_ms_page_promotion_max_lab_threshold.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).minor_ms_page_promotion_max_lab_threshold,
                (*this).SAVED_minor_ms_page_promotion_max_lab_threshold,
            );
        }
        if (*this).SAVED_minor_ms_max_page_age != (*v8_flags.p()).minor_ms_max_page_age.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).minor_ms_max_page_age,
                (*this).SAVED_minor_ms_max_page_age,
            );
        }
        if (*this).SAVED_trace_page_promotions != (*v8_flags.p()).trace_page_promotions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_page_promotions,
                (*this).SAVED_trace_page_promotions,
            );
        }
        if (*this).SAVED_trace_resize_large_object != (*v8_flags.p()).trace_resize_large_object.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_resize_large_object,
                (*this).SAVED_trace_resize_large_object,
            );
        }
        if (*this).SAVED_track_field_types != (*v8_flags.p()).track_field_types.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).track_field_types,
                (*this).SAVED_track_field_types,
            );
        }
        if (*this).SAVED_trace_block_coverage != (*v8_flags.p()).trace_block_coverage.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_block_coverage,
                (*this).SAVED_trace_block_coverage,
            );
        }
        if (*this).SAVED_trace_protector_invalidation != (*v8_flags.p()).trace_protector_invalidation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_protector_invalidation,
                (*this).SAVED_trace_protector_invalidation,
            );
        }
        if (*this).SAVED_zero_unused_memory != (*v8_flags.p()).zero_unused_memory.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).zero_unused_memory,
                (*this).SAVED_zero_unused_memory,
            );
        }
        if (*this).SAVED_high_end_android != (*v8_flags.p()).high_end_android.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).high_end_android,
                (*this).SAVED_high_end_android,
            );
        }
        if (*this).SAVED_high_end_android_physical_memory_threshold
            != (*v8_flags.p()).high_end_android_physical_memory_threshold.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).high_end_android_physical_memory_threshold,
                (*this).SAVED_high_end_android_physical_memory_threshold,
            );
        }
        // Flags for data representation optimizations
        if (*this).SAVED_unbox_double_arrays != (*v8_flags.p()).unbox_double_arrays.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).unbox_double_arrays,
                (*this).SAVED_unbox_double_arrays,
            );
        }
        // Tiering: Sparkplug / feedback vector allocation.
        if (*this).SAVED_invocation_count_for_feedback_allocation
            != (*v8_flags.p()).invocation_count_for_feedback_allocation.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_feedback_allocation,
                (*this).SAVED_invocation_count_for_feedback_allocation,
            );
        }
        if (*this).SAVED_invocation_count_for_maglev != (*v8_flags.p()).invocation_count_for_maglev.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_maglev,
                (*this).SAVED_invocation_count_for_maglev,
            );
        }
        if (*this).SAVED_invocation_count_for_maglev_osr != (*v8_flags.p()).invocation_count_for_maglev_osr.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_maglev_osr,
                (*this).SAVED_invocation_count_for_maglev_osr,
            );
        }
        if (*this).SAVED_osr_from_maglev != (*v8_flags.p()).osr_from_maglev.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).osr_from_maglev, (*this).SAVED_osr_from_maglev);
        }
        if (*this).SAVED_osr_from_maglev_interrupt_scale_factor
            != (*v8_flags.p()).osr_from_maglev_interrupt_scale_factor.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).osr_from_maglev_interrupt_scale_factor,
                (*this).SAVED_osr_from_maglev_interrupt_scale_factor,
            );
        }
        if (*this).SAVED_always_osr_from_maglev != (*v8_flags.p()).always_osr_from_maglev.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).always_osr_from_maglev,
                (*this).SAVED_always_osr_from_maglev,
            );
        }
        // Tiering: Turbofan.
        if (*this).SAVED_invocation_count_for_turbofan != (*v8_flags.p()).invocation_count_for_turbofan.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_turbofan,
                (*this).SAVED_invocation_count_for_turbofan,
            );
        }
        if (*this).SAVED_invocation_count_for_osr != (*v8_flags.p()).invocation_count_for_osr.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_osr,
                (*this).SAVED_invocation_count_for_osr,
            );
        }
        if (*this).SAVED_invocation_count_for_osr_factor_while_tiering_in_progress
            != (*v8_flags.p()).invocation_count_for_osr_factor_while_tiering_in_progress.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).invocation_count_for_osr_factor_while_tiering_in_progress,
                (*this).SAVED_invocation_count_for_osr_factor_while_tiering_in_progress,
            );
        }
        if (*this).SAVED_osr_to_tierup != (*v8_flags.p()).osr_to_tierup.value() {
            FlagValue::<u32>::Overwrite_u32(&raw mut (*v8_flags.p()).osr_to_tierup, (*this).SAVED_osr_to_tierup);
        }
        if (*this).SAVED_minimum_invocations_after_ic_update
            != (*v8_flags.p()).minimum_invocations_after_ic_update.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).minimum_invocations_after_ic_update,
                (*this).SAVED_minimum_invocations_after_ic_update,
            );
        }
        if (*this).SAVED_minimum_invocations_before_optimization
            != (*v8_flags.p()).minimum_invocations_before_optimization.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).minimum_invocations_before_optimization,
                (*this).SAVED_minimum_invocations_before_optimization,
            );
        }
        // Tiering: JIT fuzzing.
        //
        // When --jit-fuzzing is enabled, various tiering related thresholds are
        // lowered so that the different JIT tiers are reached roughly within a few
        // dozen executions of the code instead of a few hundred or thousand. As a rule
        // of thumb, aiming for things to happen 5x to 10x sooner in this mode than
        // they otherwise would is probably not unreasonable.
        //
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        if (*this).SAVED_jit_fuzzing != (*v8_flags.p()).jit_fuzzing.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).jit_fuzzing, (*this).SAVED_jit_fuzzing);
        }
        if (*this).SAVED_use_std_math_pow != (*v8_flags.p()).use_std_math_pow.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).use_std_math_pow,
                (*this).SAVED_use_std_math_pow,
            );
        }
        // Flags for inline caching and feedback vectors.
        if (*this).SAVED_use_ic != (*v8_flags.p()).use_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).use_ic, (*this).SAVED_use_ic);
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if (*this).SAVED_lazy_feedback_allocation != (*v8_flags.p()).lazy_feedback_allocation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).lazy_feedback_allocation,
                (*this).SAVED_lazy_feedback_allocation,
            );
        }
        if (*this).SAVED_stress_ic != (*v8_flags.p()).stress_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).stress_ic, (*this).SAVED_stress_ic);
        }
        // Flags for Ignition.
        if (*this).SAVED_ignition_elide_noneffectful_bytecodes
            != (*v8_flags.p()).ignition_elide_noneffectful_bytecodes.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).ignition_elide_noneffectful_bytecodes,
                (*this).SAVED_ignition_elide_noneffectful_bytecodes,
            );
        }
        if (*this).SAVED_ignition_reo != (*v8_flags.p()).ignition_reo.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).ignition_reo, (*this).SAVED_ignition_reo);
        }
        if (*this).SAVED_ignition_filter_expression_positions
            != (*v8_flags.p()).ignition_filter_expression_positions.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).ignition_filter_expression_positions,
                (*this).SAVED_ignition_filter_expression_positions,
            );
        }
        if (*this).SAVED_ignition_share_named_property_feedback
            != (*v8_flags.p()).ignition_share_named_property_feedback.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).ignition_share_named_property_feedback,
                (*this).SAVED_ignition_share_named_property_feedback,
            );
        }
        if (*this).SAVED_ignition_elide_redundant_tdz_checks
            != (*v8_flags.p()).ignition_elide_redundant_tdz_checks.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).ignition_elide_redundant_tdz_checks,
                (*this).SAVED_ignition_elide_redundant_tdz_checks,
            );
        }
        if (*this).SAVED_print_bytecode != (*v8_flags.p()).print_bytecode.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).print_bytecode, (*this).SAVED_print_bytecode);
        }
        if (*this).SAVED_enable_lazy_source_positions != (*v8_flags.p()).enable_lazy_source_positions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_lazy_source_positions,
                (*this).SAVED_enable_lazy_source_positions,
            );
        }
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if (*this).SAVED_stress_lazy_source_positions != (*v8_flags.p()).stress_lazy_source_positions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_lazy_source_positions,
                (*this).SAVED_stress_lazy_source_positions,
            );
        }
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if (*this).SAVED_stress_lazy != (*v8_flags.p()).stress_lazy.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).stress_lazy, (*this).SAVED_stress_lazy);
        }
        if (*this).SAVED_print_bytecode_filter != (*v8_flags.p()).print_bytecode_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).print_bytecode_filter,
                (*this).SAVED_print_bytecode_filter,
            );
        }
        if (*this).SAVED_omit_default_ctors != (*v8_flags.p()).omit_default_ctors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).omit_default_ctors,
                (*this).SAVED_omit_default_ctors,
            );
        }
        if (*this).SAVED_trace_ignition_codegen != (*v8_flags.p()).trace_ignition_codegen.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_ignition_codegen,
                (*this).SAVED_trace_ignition_codegen,
            );
        }
        if (*this).SAVED_trace_track_allocation_sites != (*v8_flags.p()).trace_track_allocation_sites.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_track_allocation_sites,
                (*this).SAVED_trace_track_allocation_sites,
            );
        }
        if (*this).SAVED_trace_migration != (*v8_flags.p()).trace_migration.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_migration, (*this).SAVED_trace_migration);
        }
        if (*this).SAVED_trace_generalization != (*v8_flags.p()).trace_generalization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_generalization,
                (*this).SAVED_trace_generalization,
            );
        }
        // Flags for Sparkplug

        if (*this).SAVED_sparkplug != (*v8_flags.p()).sparkplug.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).sparkplug, (*this).SAVED_sparkplug);
        }
        if (*this).SAVED_always_sparkplug != (*v8_flags.p()).always_sparkplug.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).always_sparkplug,
                (*this).SAVED_always_sparkplug,
            );
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if (*this).SAVED_baseline_batch_compilation != (*v8_flags.p()).baseline_batch_compilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).baseline_batch_compilation,
                (*this).SAVED_baseline_batch_compilation,
            );
        }
        if (*this).SAVED_concurrent_sparkplug != (*v8_flags.p()).concurrent_sparkplug.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_sparkplug,
                (*this).SAVED_concurrent_sparkplug,
            );
        }
        if (*this).SAVED_concurrent_sparkplug_max_threads != (*v8_flags.p()).concurrent_sparkplug_max_threads.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).concurrent_sparkplug_max_threads,
                (*this).SAVED_concurrent_sparkplug_max_threads,
            );
        }
        if (*this).SAVED_concurrent_sparkplug_high_priority_threads
            != (*v8_flags.p()).concurrent_sparkplug_high_priority_threads.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_sparkplug_high_priority_threads,
                (*this).SAVED_concurrent_sparkplug_high_priority_threads,
            );
        }
        if (*this).SAVED_sparkplug_filter != (*v8_flags.p()).sparkplug_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).sparkplug_filter,
                (*this).SAVED_sparkplug_filter,
            );
        }
        if (*this).SAVED_sparkplug_needs_short_builtins != (*v8_flags.p()).sparkplug_needs_short_builtins.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sparkplug_needs_short_builtins,
                (*this).SAVED_sparkplug_needs_short_builtins,
            );
        }
        if (*this).SAVED_baseline_batch_compilation_threshold
            != (*v8_flags.p()).baseline_batch_compilation_threshold.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).baseline_batch_compilation_threshold,
                (*this).SAVED_baseline_batch_compilation_threshold,
            );
        }
        if (*this).SAVED_trace_baseline != (*v8_flags.p()).trace_baseline.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_baseline, (*this).SAVED_trace_baseline);
        }
        if (*this).SAVED_trace_baseline_batch_compilation != (*v8_flags.p()).trace_baseline_batch_compilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_baseline_batch_compilation,
                (*this).SAVED_trace_baseline_batch_compilation,
            );
        }
        // Internalize into a shared string table in the shared isolate
        if (*this).SAVED_shared_strings != (*v8_flags.p()).shared_strings.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).shared_strings, (*this).SAVED_shared_strings);
        }
        if (*this).SAVED_initial_shared_heap_size != (*v8_flags.p()).initial_shared_heap_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).initial_shared_heap_size,
                (*this).SAVED_initial_shared_heap_size,
            );
        }
        if (*this).SAVED_max_shared_heap_size != (*v8_flags.p()).max_shared_heap_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).max_shared_heap_size,
                (*this).SAVED_max_shared_heap_size,
            );
        }
        if (*this).SAVED_concurrent_builtin_generation != (*v8_flags.p()).concurrent_builtin_generation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_builtin_generation,
                (*this).SAVED_concurrent_builtin_generation,
            );
        }
        // Flags for concurrent recompilation.
        if (*this).SAVED_concurrent_recompilation != (*v8_flags.p()).concurrent_recompilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_recompilation,
                (*this).SAVED_concurrent_recompilation,
            );
        }
        if (*this).SAVED_trace_concurrent_recompilation != (*v8_flags.p()).trace_concurrent_recompilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_concurrent_recompilation,
                (*this).SAVED_trace_concurrent_recompilation,
            );
        }
        if (*this).SAVED_concurrent_recompilation_queue_length
            != (*v8_flags.p()).concurrent_recompilation_queue_length.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).concurrent_recompilation_queue_length,
                (*this).SAVED_concurrent_recompilation_queue_length,
            );
        }
        if (*this).SAVED_concurrent_recompilation_delay != (*v8_flags.p()).concurrent_recompilation_delay.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).concurrent_recompilation_delay,
                (*this).SAVED_concurrent_recompilation_delay,
            );
        }
        if (*this).SAVED_concurrent_recompilation_front_running
            != (*v8_flags.p()).concurrent_recompilation_front_running.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_recompilation_front_running,
                (*this).SAVED_concurrent_recompilation_front_running,
            );
        }
        if (*this).SAVED_concurrent_turbofan_max_threads != (*v8_flags.p()).concurrent_turbofan_max_threads.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).concurrent_turbofan_max_threads,
                (*this).SAVED_concurrent_turbofan_max_threads,
            );
        }
        if (*this).SAVED_stress_concurrent_inlining != (*v8_flags.p()).stress_concurrent_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_concurrent_inlining,
                (*this).SAVED_stress_concurrent_inlining,
            );
        }
        if (*this).SAVED_maglev_overwrite_budget != (*v8_flags.p()).maglev_overwrite_budget.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_overwrite_budget,
                (*this).SAVED_maglev_overwrite_budget,
            );
        }
        if (*this).SAVED_maglev_overwrite_osr_budget != (*v8_flags.p()).maglev_overwrite_osr_budget.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_overwrite_osr_budget,
                (*this).SAVED_maglev_overwrite_osr_budget,
            );
        }
        if (*this).SAVED_stress_concurrent_inlining_attach_code
            != (*v8_flags.p()).stress_concurrent_inlining_attach_code.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_concurrent_inlining_attach_code,
                (*this).SAVED_stress_concurrent_inlining_attach_code,
            );
        }
        if (*this).SAVED_max_serializer_nesting != (*v8_flags.p()).max_serializer_nesting.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_serializer_nesting,
                (*this).SAVED_max_serializer_nesting,
            );
        }
        if (*this).SAVED_trace_heap_broker_verbose != (*v8_flags.p()).trace_heap_broker_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_heap_broker_verbose,
                (*this).SAVED_trace_heap_broker_verbose,
            );
        }
        if (*this).SAVED_trace_heap_broker != (*v8_flags.p()).trace_heap_broker.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_heap_broker,
                (*this).SAVED_trace_heap_broker,
            );
        }
        // Flags for stress-testing the compiler.
        if (*this).SAVED_stress_runs != (*v8_flags.p()).stress_runs.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).stress_runs, (*this).SAVED_stress_runs);
        }
        if (*this).SAVED_deopt_every_n_times != (*v8_flags.p()).deopt_every_n_times.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).deopt_every_n_times,
                (*this).SAVED_deopt_every_n_times,
            );
        }
        if (*this).SAVED_print_deopt_stress != (*v8_flags.p()).print_deopt_stress.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_deopt_stress,
                (*this).SAVED_print_deopt_stress,
            );
        }
        if (*this).SAVED_disable_loop_stack_checks != (*v8_flags.p()).disable_loop_stack_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).disable_loop_stack_checks,
                (*this).SAVED_disable_loop_stack_checks,
            );
        }
        // Flags for TurboFan.

        if (*this).SAVED_turbofan != (*v8_flags.p()).turbofan.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbofan, (*this).SAVED_turbofan);
        }
        if (*this).SAVED_turbo_wasm_address_reassociation != (*v8_flags.p()).turbo_wasm_address_reassociation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_wasm_address_reassociation,
                (*this).SAVED_turbo_wasm_address_reassociation,
            );
        }
        if (*this).SAVED_concurrent_turbo_tracing != (*v8_flags.p()).concurrent_turbo_tracing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_turbo_tracing,
                (*this).SAVED_concurrent_turbo_tracing,
            );
        }
        if (*this).SAVED_optimize_maglev_optimizes_to_turbofan
            != (*v8_flags.p()).optimize_maglev_optimizes_to_turbofan.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).optimize_maglev_optimizes_to_turbofan,
                (*this).SAVED_optimize_maglev_optimizes_to_turbofan,
            );
        }
        if (*this).SAVED_turbo_filter != (*v8_flags.p()).turbo_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).turbo_filter, (*this).SAVED_turbo_filter);
        }
        if (*this).SAVED_trace_turbo != (*v8_flags.p()).trace_turbo.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_turbo, (*this).SAVED_trace_turbo);
        }
        if (*this).SAVED_trace_turbo_path != (*v8_flags.p()).trace_turbo_path.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).trace_turbo_path,
                (*this).SAVED_trace_turbo_path,
            );
        }
        if (*this).SAVED_trace_turbo_filter != (*v8_flags.p()).trace_turbo_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).trace_turbo_filter,
                (*this).SAVED_trace_turbo_filter,
            );
        }
        if (*this).SAVED_trace_turbo_graph != (*v8_flags.p()).trace_turbo_graph.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_graph,
                (*this).SAVED_trace_turbo_graph,
            );
        }
        if (*this).SAVED_trace_turbo_scheduled != (*v8_flags.p()).trace_turbo_scheduled.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_scheduled,
                (*this).SAVED_trace_turbo_scheduled,
            );
        }
        if (*this).SAVED_trace_turbo_file_prefix != (*v8_flags.p()).trace_turbo_file_prefix.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).trace_turbo_file_prefix,
                (*this).SAVED_trace_turbo_file_prefix,
            );
        }
        if (*this).SAVED_trace_turbo_cfg_file != (*v8_flags.p()).trace_turbo_cfg_file.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).trace_turbo_cfg_file,
                (*this).SAVED_trace_turbo_cfg_file,
            );
        }
        if (*this).SAVED_trace_turbo_types != (*v8_flags.p()).trace_turbo_types.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_types,
                (*this).SAVED_trace_turbo_types,
            );
        }
        if (*this).SAVED_trace_turbo_scheduler != (*v8_flags.p()).trace_turbo_scheduler.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_scheduler,
                (*this).SAVED_trace_turbo_scheduler,
            );
        }
        if (*this).SAVED_trace_turbo_reduction != (*v8_flags.p()).trace_turbo_reduction.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_reduction,
                (*this).SAVED_trace_turbo_reduction,
            );
        }
        if (*this).SAVED_trace_turbo_bailouts != (*v8_flags.p()).trace_turbo_bailouts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_bailouts,
                (*this).SAVED_trace_turbo_bailouts,
            );
        }
        if (*this).SAVED_trace_turbo_stack_accesses != (*v8_flags.p()).trace_turbo_stack_accesses.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_stack_accesses,
                (*this).SAVED_trace_turbo_stack_accesses,
            );
        }
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        if (*this).SAVED_fuzzing_and_concurrent_recompilation
            != (*v8_flags.p()).fuzzing_and_concurrent_recompilation.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).fuzzing_and_concurrent_recompilation,
                (*this).SAVED_fuzzing_and_concurrent_recompilation,
            );
        }
        if (*this).SAVED_turbo_verify != (*v8_flags.p()).turbo_verify.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_verify, (*this).SAVED_turbo_verify);
        }
        if (*this).SAVED_turbo_verify_machine_graph != (*v8_flags.p()).turbo_verify_machine_graph.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).turbo_verify_machine_graph,
                (*this).SAVED_turbo_verify_machine_graph,
            );
        }
        if (*this).SAVED_trace_verify_csa != (*v8_flags.p()).trace_verify_csa.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_verify_csa,
                (*this).SAVED_trace_verify_csa,
            );
        }
        if (*this).SAVED_csa_trap_on_node != (*v8_flags.p()).csa_trap_on_node.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).csa_trap_on_node,
                (*this).SAVED_csa_trap_on_node,
            );
        }
        if (*this).SAVED_builtins_effects_src != (*v8_flags.p()).builtins_effects_src.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).builtins_effects_src,
                (*this).SAVED_builtins_effects_src,
            );
        }
        if (*this).SAVED_turbo_stats != (*v8_flags.p()).turbo_stats.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_stats, (*this).SAVED_turbo_stats);
        }
        if (*this).SAVED_turbo_stats_nvp != (*v8_flags.p()).turbo_stats_nvp.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_stats_nvp, (*this).SAVED_turbo_stats_nvp);
        }
        if (*this).SAVED_turbo_stats_wasm != (*v8_flags.p()).turbo_stats_wasm.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_stats_wasm,
                (*this).SAVED_turbo_stats_wasm,
            );
        }
        if (*this).SAVED_turbo_inlining != (*v8_flags.p()).turbo_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_inlining, (*this).SAVED_turbo_inlining);
        }
        if (*this).SAVED_forin_enumerator_holder != (*v8_flags.p()).forin_enumerator_holder.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).forin_enumerator_holder,
                (*this).SAVED_forin_enumerator_holder,
            );
        }
        if (*this).SAVED_turbo_elide_frames != (*v8_flags.p()).turbo_elide_frames.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_elide_frames,
                (*this).SAVED_turbo_elide_frames,
            );
        }
        if (*this).SAVED_max_inlined_bytecode_size != (*v8_flags.p()).max_inlined_bytecode_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size,
                (*this).SAVED_max_inlined_bytecode_size,
            );
        }
        // {max_inlined_bytecode_size_cumulative} and
        // {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
        // case. By being not too high, we ensure that Turbofan compilation doesn't take
        // too long.
        // Still, inlining very small functions is usually very beneficial (removes call
        // overhead, enable better load elimination and escape analysis, removes heap
        // number allocations...), so small functions usually ignore the limits above
        // and use {max_inlined_bytecode_size_small_total} instead.
        if (*this).SAVED_max_inlined_bytecode_size_cumulative
            != (*v8_flags.p()).max_inlined_bytecode_size_cumulative.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size_cumulative,
                (*this).SAVED_max_inlined_bytecode_size_cumulative,
            );
        }
        if (*this).SAVED_max_inlined_bytecode_size_absolute
            != (*v8_flags.p()).max_inlined_bytecode_size_absolute.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size_absolute,
                (*this).SAVED_max_inlined_bytecode_size_absolute,
            );
        }
        if (*this).SAVED_max_inlined_bytecode_size_small_total
            != (*v8_flags.p()).max_inlined_bytecode_size_small_total.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size_small_total,
                (*this).SAVED_max_inlined_bytecode_size_small_total,
            );
        }
        if (*this).SAVED_reserve_inline_budget_scale_factor
            != (*v8_flags.p()).reserve_inline_budget_scale_factor.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).reserve_inline_budget_scale_factor,
                (*this).SAVED_reserve_inline_budget_scale_factor,
            );
        }
        if (*this).SAVED_max_inlined_bytecode_size_small != (*v8_flags.p()).max_inlined_bytecode_size_small.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size_small,
                (*this).SAVED_max_inlined_bytecode_size_small,
            );
        }
        if (*this).SAVED_max_inlined_bytecode_size_small_with_heapnum_in_out
            != (*v8_flags.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_inlined_bytecode_size_small_with_heapnum_in_out,
                (*this).SAVED_max_inlined_bytecode_size_small_with_heapnum_in_out,
            );
        }
        if (*this).SAVED_max_optimized_bytecode_size != (*v8_flags.p()).max_optimized_bytecode_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_optimized_bytecode_size,
                (*this).SAVED_max_optimized_bytecode_size,
            );
        }
        if (*this).SAVED_max_maglev_optimized_bytecode_size
            != (*v8_flags.p()).max_maglev_optimized_bytecode_size.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_optimized_bytecode_size,
                (*this).SAVED_max_maglev_optimized_bytecode_size,
            );
        }
        if (*this).SAVED_min_inlining_frequency != (*v8_flags.p()).min_inlining_frequency.value() {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).min_inlining_frequency,
                (*this).SAVED_min_inlining_frequency,
            );
        }
        if (*this).SAVED_stress_inline != (*v8_flags.p()).stress_inline.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).stress_inline, (*this).SAVED_stress_inline);
        }
        if (*this).SAVED_trace_turbo_inlining != (*v8_flags.p()).trace_turbo_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_inlining,
                (*this).SAVED_trace_turbo_inlining,
            );
        }
        if (*this).SAVED_turbo_inline_array_builtins != (*v8_flags.p()).turbo_inline_array_builtins.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_inline_array_builtins,
                (*this).SAVED_turbo_inline_array_builtins,
            );
        }
        if (*this).SAVED_use_osr != (*v8_flags.p()).use_osr.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).use_osr, (*this).SAVED_use_osr);
        }
        if (*this).SAVED_maglev_osr != (*v8_flags.p()).maglev_osr.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).maglev_osr, (*this).SAVED_maglev_osr);
        }
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        if (*this).SAVED_max_maglev_eager_inlined_bytecode_size
            != (*v8_flags.p()).max_maglev_eager_inlined_bytecode_size.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_maglev_eager_inlined_bytecode_size,
                (*this).SAVED_max_maglev_eager_inlined_bytecode_size,
            );
        }
        if (*this).SAVED_max_turbolev_eager_inlined_bytecode_size
            != (*v8_flags.p()).max_turbolev_eager_inlined_bytecode_size.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_turbolev_eager_inlined_bytecode_size,
                (*this).SAVED_max_turbolev_eager_inlined_bytecode_size,
            );
        }
        if (*this).SAVED_concurrent_osr != (*v8_flags.p()).concurrent_osr.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).concurrent_osr, (*this).SAVED_concurrent_osr);
        }
        if (*this).SAVED_maglev_allocation_folding != (*v8_flags.p()).maglev_allocation_folding.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maglev_allocation_folding,
                (*this).SAVED_maglev_allocation_folding,
            );
        }
        if (*this).SAVED_maglev_escape_analysis != (*v8_flags.p()).maglev_escape_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).maglev_escape_analysis,
                (*this).SAVED_maglev_escape_analysis,
            );
        }
        if (*this).SAVED_trace_maglev_escape_analysis != (*v8_flags.p()).trace_maglev_escape_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_maglev_escape_analysis,
                (*this).SAVED_trace_maglev_escape_analysis,
            );
        }
        if (*this).SAVED_trace_osr != (*v8_flags.p()).trace_osr.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_osr, (*this).SAVED_trace_osr);
        }
        if (*this).SAVED_log_or_trace_osr != (*v8_flags.p()).log_or_trace_osr.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_or_trace_osr,
                (*this).SAVED_log_or_trace_osr,
            );
        }
        if (*this).SAVED_analyze_environment_liveness != (*v8_flags.p()).analyze_environment_liveness.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).analyze_environment_liveness,
                (*this).SAVED_analyze_environment_liveness,
            );
        }
        if (*this).SAVED_trace_environment_liveness != (*v8_flags.p()).trace_environment_liveness.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_environment_liveness,
                (*this).SAVED_trace_environment_liveness,
            );
        }
        if (*this).SAVED_turbo_load_elimination != (*v8_flags.p()).turbo_load_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_load_elimination,
                (*this).SAVED_turbo_load_elimination,
            );
        }
        if (*this).SAVED_trace_turbo_load_elimination != (*v8_flags.p()).trace_turbo_load_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_load_elimination,
                (*this).SAVED_trace_turbo_load_elimination,
            );
        }
        if (*this).SAVED_turbo_profiling != (*v8_flags.p()).turbo_profiling.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_profiling, (*this).SAVED_turbo_profiling);
        }
        if (*this).SAVED_turbo_profiling_verbose != (*v8_flags.p()).turbo_profiling_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_profiling_verbose,
                (*this).SAVED_turbo_profiling_verbose,
            );
        }
        if (*this).SAVED_turbo_profiling_output != (*v8_flags.p()).turbo_profiling_output.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).turbo_profiling_output,
                (*this).SAVED_turbo_profiling_output,
            );
        }
        if (*this).SAVED_reorder_builtins != (*v8_flags.p()).reorder_builtins.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).reorder_builtins,
                (*this).SAVED_reorder_builtins,
            );
        }
        if (*this).SAVED_abort_on_bad_builtin_profile_data != (*v8_flags.p()).abort_on_bad_builtin_profile_data.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).abort_on_bad_builtin_profile_data,
                (*this).SAVED_abort_on_bad_builtin_profile_data,
            );
        }
        if (*this).SAVED_warn_about_builtin_profile_data != (*v8_flags.p()).warn_about_builtin_profile_data.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).warn_about_builtin_profile_data,
                (*this).SAVED_warn_about_builtin_profile_data,
            );
        }
        if (*this).SAVED_dump_builtins_hashes_to_file != (*v8_flags.p()).dump_builtins_hashes_to_file.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).dump_builtins_hashes_to_file,
                (*this).SAVED_dump_builtins_hashes_to_file,
            );
        }
        if (*this).SAVED_turbo_verify_allocation != (*v8_flags.p()).turbo_verify_allocation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_verify_allocation,
                (*this).SAVED_turbo_verify_allocation,
            );
        }
        if (*this).SAVED_turbo_move_optimization != (*v8_flags.p()).turbo_move_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_move_optimization,
                (*this).SAVED_turbo_move_optimization,
            );
        }
        if (*this).SAVED_turbo_jt != (*v8_flags.p()).turbo_jt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_jt, (*this).SAVED_turbo_jt);
        }
        if (*this).SAVED_turbo_loop_peeling != (*v8_flags.p()).turbo_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_loop_peeling,
                (*this).SAVED_turbo_loop_peeling,
            );
        }
        if (*this).SAVED_turbo_loop_variable != (*v8_flags.p()).turbo_loop_variable.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_loop_variable,
                (*this).SAVED_turbo_loop_variable,
            );
        }
        if (*this).SAVED_turbo_loop_rotation != (*v8_flags.p()).turbo_loop_rotation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_loop_rotation,
                (*this).SAVED_turbo_loop_rotation,
            );
        }
        if (*this).SAVED_turbo_cf_optimization != (*v8_flags.p()).turbo_cf_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_cf_optimization,
                (*this).SAVED_turbo_cf_optimization,
            );
        }
        if (*this).SAVED_turbo_escape != (*v8_flags.p()).turbo_escape.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbo_escape, (*this).SAVED_turbo_escape);
        }
        if (*this).SAVED_turbo_allocation_folding != (*v8_flags.p()).turbo_allocation_folding.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_allocation_folding,
                (*this).SAVED_turbo_allocation_folding,
            );
        }
        if (*this).SAVED_turbo_instruction_scheduling != (*v8_flags.p()).turbo_instruction_scheduling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_instruction_scheduling,
                (*this).SAVED_turbo_instruction_scheduling,
            );
        }
        if (*this).SAVED_experimental_turbo_instruction_scheduling
            != (*v8_flags.p()).experimental_turbo_instruction_scheduling.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_turbo_instruction_scheduling,
                (*this).SAVED_experimental_turbo_instruction_scheduling,
            );
        }
        if (*this).SAVED_turbo_stress_instruction_scheduling
            != (*v8_flags.p()).turbo_stress_instruction_scheduling.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_stress_instruction_scheduling,
                (*this).SAVED_turbo_stress_instruction_scheduling,
            );
        }
        if (*this).SAVED_trace_turbo_instruction_scheduling
            != (*v8_flags.p()).trace_turbo_instruction_scheduling.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbo_instruction_scheduling,
                (*this).SAVED_trace_turbo_instruction_scheduling,
            );
        }
        if (*this).SAVED_turbo_store_elimination != (*v8_flags.p()).turbo_store_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_store_elimination,
                (*this).SAVED_turbo_store_elimination,
            );
        }
        if (*this).SAVED_trace_store_elimination != (*v8_flags.p()).trace_store_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_store_elimination,
                (*this).SAVED_trace_store_elimination,
            );
        }
        if (*this).SAVED_turbo_rewrite_far_jumps != (*v8_flags.p()).turbo_rewrite_far_jumps.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_rewrite_far_jumps,
                (*this).SAVED_turbo_rewrite_far_jumps,
            );
        }
        if (*this).SAVED_stress_gc_during_compilation != (*v8_flags.p()).stress_gc_during_compilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_gc_during_compilation,
                (*this).SAVED_stress_gc_during_compilation,
            );
        }
        if (*this).SAVED_turbo_fast_api_calls != (*v8_flags.p()).turbo_fast_api_calls.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_fast_api_calls,
                (*this).SAVED_turbo_fast_api_calls,
            );
        }
        if (*this).SAVED_fast_api_allow_float_in_sim != (*v8_flags.p()).fast_api_allow_float_in_sim.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).fast_api_allow_float_in_sim,
                (*this).SAVED_fast_api_allow_float_in_sim,
            );
        }
        if (*this).SAVED_turbo_inline_js_wasm_calls != (*v8_flags.p()).turbo_inline_js_wasm_calls.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_inline_js_wasm_calls,
                (*this).SAVED_turbo_inline_js_wasm_calls,
            );
        }
        if (*this).SAVED_turbo_optimize_inlined_js_wasm_wrappers
            != (*v8_flags.p()).turbo_optimize_inlined_js_wasm_wrappers.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_optimize_inlined_js_wasm_wrappers,
                (*this).SAVED_turbo_optimize_inlined_js_wasm_wrappers,
            );
        }
        if (*this).SAVED_turbo_optimize_apply != (*v8_flags.p()).turbo_optimize_apply.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_optimize_apply,
                (*this).SAVED_turbo_optimize_apply,
            );
        }
        if (*this).SAVED_turbo_optimize_math_minmax != (*v8_flags.p()).turbo_optimize_math_minmax.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbo_optimize_math_minmax,
                (*this).SAVED_turbo_optimize_math_minmax,
            );
        }
        if (*this).SAVED_turboshaft != (*v8_flags.p()).turboshaft.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turboshaft, (*this).SAVED_turboshaft);
        }
        if (*this).SAVED_turboshaft_enable_debug_features != (*v8_flags.p()).turboshaft_enable_debug_features.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_enable_debug_features,
                (*this).SAVED_turboshaft_enable_debug_features,
            );
        }
        if (*this).SAVED_turboshaft_wasm_load_elimination != (*v8_flags.p()).turboshaft_wasm_load_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_wasm_load_elimination,
                (*this).SAVED_turboshaft_wasm_load_elimination,
            );
        }
        if (*this).SAVED_wasm_in_js_inlining_body != (*v8_flags.p()).wasm_in_js_inlining_body.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_in_js_inlining_body,
                (*this).SAVED_wasm_in_js_inlining_body,
            );
        }
        if (*this).SAVED_wasm_in_js_inlining_wrapper != (*v8_flags.p()).wasm_in_js_inlining_wrapper.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_in_js_inlining_wrapper,
                (*this).SAVED_wasm_in_js_inlining_wrapper,
            );
        }
        if (*this).SAVED_wasm_in_js_inlining_opt != (*v8_flags.p()).wasm_in_js_inlining_opt.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_in_js_inlining_opt,
                (*this).SAVED_wasm_in_js_inlining_opt,
            );
        }
        if (*this).SAVED_turboshaft_load_elimination != (*v8_flags.p()).turboshaft_load_elimination.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_load_elimination,
                (*this).SAVED_turboshaft_load_elimination,
            );
        }
        if (*this).SAVED_turboshaft_loop_unrolling != (*v8_flags.p()).turboshaft_loop_unrolling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_loop_unrolling,
                (*this).SAVED_turboshaft_loop_unrolling,
            );
        }
        if (*this).SAVED_turboshaft_loop_optimization != (*v8_flags.p()).turboshaft_loop_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_loop_optimization,
                (*this).SAVED_turboshaft_loop_optimization,
            );
        }
        if (*this).SAVED_turboshaft_random_rescheduling != (*v8_flags.p()).turboshaft_random_rescheduling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_random_rescheduling,
                (*this).SAVED_turboshaft_random_rescheduling,
            );
        }
        if (*this).SAVED_turboshaft_string_concat_escape_analysis
            != (*v8_flags.p()).turboshaft_string_concat_escape_analysis.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_string_concat_escape_analysis,
                (*this).SAVED_turboshaft_string_concat_escape_analysis,
            );
        }
        if (*this).SAVED_turboshaft_max_inline_string_equal_length
            != (*v8_flags.p()).turboshaft_max_inline_string_equal_length.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).turboshaft_max_inline_string_equal_length,
                (*this).SAVED_turboshaft_max_inline_string_equal_length,
            );
        }
        if (*this).SAVED_turboshaft_trusted_load_elimination
            != (*v8_flags.p()).turboshaft_trusted_load_elimination.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_trusted_load_elimination,
                (*this).SAVED_turboshaft_trusted_load_elimination,
            );
        }
        if (*this).SAVED_turboshaft_typed_optimizations != (*v8_flags.p()).turboshaft_typed_optimizations.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turboshaft_typed_optimizations,
                (*this).SAVED_turboshaft_typed_optimizations,
            );
        }
        if (*this).SAVED_turbolev != (*v8_flags.p()).turbolev.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbolev, (*this).SAVED_turbolev);
        }
        if (*this).SAVED_print_turbolev_frontend != (*v8_flags.p()).print_turbolev_frontend.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_turbolev_frontend,
                (*this).SAVED_print_turbolev_frontend,
            );
        }
        if (*this).SAVED_turbolev_phase_filter != (*v8_flags.p()).turbolev_phase_filter.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).turbolev_phase_filter,
                (*this).SAVED_turbolev_phase_filter,
            );
        }
        if (*this).SAVED_print_turbolev_inline_functions != (*v8_flags.p()).print_turbolev_inline_functions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_turbolev_inline_functions,
                (*this).SAVED_print_turbolev_inline_functions,
            );
        }
        if (*this).SAVED_turbolev_future != (*v8_flags.p()).turbolev_future.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).turbolev_future, (*this).SAVED_turbolev_future);
        }
        if (*this).SAVED_turbolev_escape_analysis != (*v8_flags.p()).turbolev_escape_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).turbolev_escape_analysis,
                (*this).SAVED_turbolev_escape_analysis,
            );
        }
        if (*this).SAVED_trace_turbolev_escape_analysis != (*v8_flags.p()).trace_turbolev_escape_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_turbolev_escape_analysis,
                (*this).SAVED_trace_turbolev_escape_analysis,
            );
        }
        if (*this).SAVED_typed_array_length_loading != (*v8_flags.p()).typed_array_length_loading.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).typed_array_length_loading,
                (*this).SAVED_typed_array_length_loading,
            );
        }
        if (*this).SAVED_deduplicate_heap_number_requests != (*v8_flags.p()).deduplicate_heap_number_requests.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).deduplicate_heap_number_requests,
                (*this).SAVED_deduplicate_heap_number_requests,
            );
        }
        if (*this).SAVED_profile_guided_optimization != (*v8_flags.p()).profile_guided_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).profile_guided_optimization,
                (*this).SAVED_profile_guided_optimization,
            );
        }
        if (*this).SAVED_profile_guided_optimization_for_empty_feedback_vector
            != (*v8_flags.p()).profile_guided_optimization_for_empty_feedback_vector.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).profile_guided_optimization_for_empty_feedback_vector,
                (*this).SAVED_profile_guided_optimization_for_empty_feedback_vector,
            );
        }
        if (*this).SAVED_invocation_count_for_early_optimization
            != (*v8_flags.p()).invocation_count_for_early_optimization.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_early_optimization,
                (*this).SAVED_invocation_count_for_early_optimization,
            );
        }
        if (*this).SAVED_invocation_count_for_maglev_with_delay
            != (*v8_flags.p()).invocation_count_for_maglev_with_delay.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).invocation_count_for_maglev_with_delay,
                (*this).SAVED_invocation_count_for_maglev_with_delay,
            );
        }
        // Favor memory over execution speed.
        if (*this).SAVED_optimize_for_size != (*v8_flags.p()).optimize_for_size.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).optimize_for_size,
                (*this).SAVED_optimize_for_size,
            );
        }
        if (*this).SAVED_reopt_after_lazy_deopts != (*v8_flags.p()).reopt_after_lazy_deopts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).reopt_after_lazy_deopts,
                (*this).SAVED_reopt_after_lazy_deopts,
            );
        }
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        if (*this).SAVED_verify_get_js_builtin_state != (*v8_flags.p()).verify_get_js_builtin_state.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_get_js_builtin_state,
                (*this).SAVED_verify_get_js_builtin_state,
            );
        }
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        if (*this).SAVED_experimental_fuzzing != (*v8_flags.p()).experimental_fuzzing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_fuzzing,
                (*this).SAVED_experimental_fuzzing,
            );
        }
        if (*this).SAVED_future != (*v8_flags.p()).future.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).future, (*this).SAVED_future);
        }
        if (*this).SAVED_harmony != (*v8_flags.p()).harmony.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).harmony, (*this).SAVED_harmony);
        }
        if (*this).SAVED_js_staging != (*v8_flags.p()).js_staging.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_staging, (*this).SAVED_js_staging);
        }
        if (*this).SAVED_wasm_staging != (*v8_flags.p()).wasm_staging.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_staging, (*this).SAVED_wasm_staging);
        }
        if (*this).SAVED_js_shipping != (*v8_flags.p()).js_shipping.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_shipping, (*this).SAVED_js_shipping);
        }
        if (*this).SAVED_harmony_shipping != (*v8_flags.p()).harmony_shipping.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).harmony_shipping,
                (*this).SAVED_harmony_shipping,
            );
        }
        if (*this).SAVED_harmony_shadow_realm != (*v8_flags.p()).harmony_shadow_realm.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).harmony_shadow_realm,
                (*this).SAVED_harmony_shadow_realm,
            );
        }
        if (*this).SAVED_harmony_intl_best_fit_matcher != (*v8_flags.p()).harmony_intl_best_fit_matcher.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).harmony_intl_best_fit_matcher,
                (*this).SAVED_harmony_intl_best_fit_matcher,
            );
        }
        if (*this).SAVED_js_decorators != (*v8_flags.p()).js_decorators.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_decorators, (*this).SAVED_js_decorators);
        }
        if (*this).SAVED_js_source_phase_imports != (*v8_flags.p()).js_source_phase_imports.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_source_phase_imports,
                (*this).SAVED_js_source_phase_imports,
            );
        }
        if (*this).SAVED_sparkplug_inline_smi != (*v8_flags.p()).sparkplug_inline_smi.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sparkplug_inline_smi,
                (*this).SAVED_sparkplug_inline_smi,
            );
        }
        if (*this).SAVED_wasm_instruction_tracing != (*v8_flags.p()).wasm_instruction_tracing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_instruction_tracing,
                (*this).SAVED_wasm_instruction_tracing,
            );
        }
        if (*this).SAVED_wasm_shared != (*v8_flags.p()).wasm_shared.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_shared, (*this).SAVED_wasm_shared);
        }
        if (*this).SAVED_wasm_fp16 != (*v8_flags.p()).wasm_fp16.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_fp16, (*this).SAVED_wasm_fp16);
        }
        if (*this).SAVED_wasm_memory_control != (*v8_flags.p()).wasm_memory_control.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_memory_control,
                (*this).SAVED_wasm_memory_control,
            );
        }
        if (*this).SAVED_wasm_wasmfx != (*v8_flags.p()).wasm_wasmfx.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_wasmfx, (*this).SAVED_wasm_wasmfx);
        }
        if (*this).SAVED_wasm_compilation_hints != (*v8_flags.p()).wasm_compilation_hints.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_compilation_hints,
                (*this).SAVED_wasm_compilation_hints,
            );
        }
        if (*this).SAVED_wasm_growable_stacks != (*v8_flags.p()).wasm_growable_stacks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_growable_stacks,
                (*this).SAVED_wasm_growable_stacks,
            );
        }
        if (*this).SAVED_wasm_stringref != (*v8_flags.p()).wasm_stringref.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_stringref, (*this).SAVED_wasm_stringref);
        }
        if (*this).SAVED_wasm_imported_strings_utf8 != (*v8_flags.p()).wasm_imported_strings_utf8.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_imported_strings_utf8,
                (*this).SAVED_wasm_imported_strings_utf8,
            );
        }
        if (*this).SAVED_wasm_acquire_release != (*v8_flags.p()).wasm_acquire_release.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_acquire_release,
                (*this).SAVED_wasm_acquire_release,
            );
        }
        if (*this).SAVED_wasm_compact_imports != (*v8_flags.p()).wasm_compact_imports.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_compact_imports,
                (*this).SAVED_wasm_compact_imports,
            );
        }
        if (*this).SAVED_js_immutable_arraybuffer != (*v8_flags.p()).js_immutable_arraybuffer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_immutable_arraybuffer,
                (*this).SAVED_js_immutable_arraybuffer,
            );
        }
        if (*this).SAVED_js_import_bytes != (*v8_flags.p()).js_import_bytes.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_import_bytes, (*this).SAVED_js_import_bytes);
        }
        if (*this).SAVED_js_defer_import_eval != (*v8_flags.p()).js_defer_import_eval.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_defer_import_eval,
                (*this).SAVED_js_defer_import_eval,
            );
        }
        if (*this).SAVED_js_regexp_buffer_boundaries != (*v8_flags.p()).js_regexp_buffer_boundaries.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_regexp_buffer_boundaries,
                (*this).SAVED_js_regexp_buffer_boundaries,
            );
        }
        if (*this).SAVED_always_specialize_for_script_context
            != (*v8_flags.p()).always_specialize_for_script_context.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).always_specialize_for_script_context,
                (*this).SAVED_always_specialize_for_script_context,
            );
        }
        if (*this).SAVED_wasm_custom_descriptors != (*v8_flags.p()).wasm_custom_descriptors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_custom_descriptors,
                (*this).SAVED_wasm_custom_descriptors,
            );
        }
        if (*this).SAVED_wasm_revectorize != (*v8_flags.p()).wasm_revectorize.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_revectorize,
                (*this).SAVED_wasm_revectorize,
            );
        }
        if (*this).SAVED_wasm_wide_arithmetic != (*v8_flags.p()).wasm_wide_arithmetic.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_wide_arithmetic,
                (*this).SAVED_wasm_wide_arithmetic,
            );
        }
        if (*this).SAVED_harmony_import_attributes != (*v8_flags.p()).harmony_import_attributes.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).harmony_import_attributes,
                (*this).SAVED_harmony_import_attributes,
            );
        }
        if (*this).SAVED_harmony_temporal != (*v8_flags.p()).harmony_temporal.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).harmony_temporal,
                (*this).SAVED_harmony_temporal,
            );
        }
        if (*this).SAVED_js_esm_ns_reexport != (*v8_flags.p()).js_esm_ns_reexport.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_esm_ns_reexport,
                (*this).SAVED_js_esm_ns_reexport,
            );
        }
        if (*this).SAVED_js_iterator_join != (*v8_flags.p()).js_iterator_join.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_iterator_join,
                (*this).SAVED_js_iterator_join,
            );
        }
        if (*this).SAVED_js_iterator_sequencing != (*v8_flags.p()).js_iterator_sequencing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_iterator_sequencing,
                (*this).SAVED_js_iterator_sequencing,
            );
        }
        if (*this).SAVED_js_joint_iteration != (*v8_flags.p()).js_joint_iteration.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_joint_iteration,
                (*this).SAVED_js_joint_iteration,
            );
        }
        if (*this).SAVED_js_pr_3883 != (*v8_flags.p()).js_pr_3883.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_pr_3883, (*this).SAVED_js_pr_3883);
        }
        if (*this).SAVED_js_iterator_includes != (*v8_flags.p()).js_iterator_includes.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).js_iterator_includes,
                (*this).SAVED_js_iterator_includes,
            );
        }
        if (*this).SAVED_js_import_text != (*v8_flags.p()).js_import_text.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).js_import_text, (*this).SAVED_js_import_text);
        }
        if (*this).SAVED_wasm_legacy_eh != (*v8_flags.p()).wasm_legacy_eh.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_legacy_eh, (*this).SAVED_wasm_legacy_eh);
        }
        if (*this).SAVED_sparkplug_plus != (*v8_flags.p()).sparkplug_plus.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).sparkplug_plus, (*this).SAVED_sparkplug_plus);
        }
        if (*this).SAVED_homomorphic_ic != (*v8_flags.p()).homomorphic_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).homomorphic_ic, (*this).SAVED_homomorphic_ic);
        }
        if (*this).SAVED_code_cache_source_hash_sha256 != (*v8_flags.p()).code_cache_source_hash_sha256.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).code_cache_source_hash_sha256,
                (*this).SAVED_code_cache_source_hash_sha256,
            );
        }
        // Non-feature flags for WebAssembly.

        if (*this).SAVED_wasm_generic_wrapper != (*v8_flags.p()).wasm_generic_wrapper.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_generic_wrapper,
                (*this).SAVED_wasm_generic_wrapper,
            );
        }
        if (*this).SAVED_wasm_unsafe_fast_api_wrapper != (*v8_flags.p()).wasm_unsafe_fast_api_wrapper.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_unsafe_fast_api_wrapper,
                (*this).SAVED_wasm_unsafe_fast_api_wrapper,
            );
        }
        if (*this).SAVED_wasm_num_compilation_tasks != (*v8_flags.p()).wasm_num_compilation_tasks.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_num_compilation_tasks,
                (*this).SAVED_wasm_num_compilation_tasks,
            );
        }
        if (*this).SAVED_trace_wasm_offheap_memory != (*v8_flags.p()).trace_wasm_offheap_memory.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_offheap_memory,
                (*this).SAVED_trace_wasm_offheap_memory,
            );
        }
        if (*this).SAVED_print_wasm_offheap_memory_size != (*v8_flags.p()).print_wasm_offheap_memory_size.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_wasm_offheap_memory_size,
                (*this).SAVED_print_wasm_offheap_memory_size,
            );
        }
        if (*this).SAVED_wasm_test_streaming != (*v8_flags.p()).wasm_test_streaming.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_test_streaming,
                (*this).SAVED_wasm_test_streaming,
            );
        }
        if (*this).SAVED_wasm_native_module_cache != (*v8_flags.p()).wasm_native_module_cache.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_native_module_cache,
                (*this).SAVED_wasm_native_module_cache,
            );
        }
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        if (*this).SAVED_wasm_max_mem_pages != (*v8_flags.p()).wasm_max_mem_pages.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).wasm_max_mem_pages,
                (*this).SAVED_wasm_max_mem_pages,
            );
        }
        if (*this).SAVED_wasm_max_table_size != (*v8_flags.p()).wasm_max_table_size.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).wasm_max_table_size,
                (*this).SAVED_wasm_max_table_size,
            );
        }
        if (*this).SAVED_wasm_max_committed_code_mb != (*v8_flags.p()).wasm_max_committed_code_mb.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).wasm_max_committed_code_mb,
                (*this).SAVED_wasm_max_committed_code_mb,
            );
        }
        if (*this).SAVED_wasm_max_code_space_size_mb != (*v8_flags.p()).wasm_max_code_space_size_mb.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).wasm_max_code_space_size_mb,
                (*this).SAVED_wasm_max_code_space_size_mb,
            );
        }
        if (*this).SAVED_wasm_tier_up != (*v8_flags.p()).wasm_tier_up.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_tier_up, (*this).SAVED_wasm_tier_up);
        }
        if (*this).SAVED_wasm_dynamic_tiering != (*v8_flags.p()).wasm_dynamic_tiering.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_dynamic_tiering,
                (*this).SAVED_wasm_dynamic_tiering,
            );
        }
        if (*this).SAVED_wasm_sync_tier_up != (*v8_flags.p()).wasm_sync_tier_up.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_sync_tier_up,
                (*this).SAVED_wasm_sync_tier_up,
            );
        }
        if (*this).SAVED_wasm_tiering_budget != (*v8_flags.p()).wasm_tiering_budget.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_tiering_budget,
                (*this).SAVED_wasm_tiering_budget,
            );
        }
        if (*this).SAVED_wasm_wrapper_tiering_budget != (*v8_flags.p()).wasm_wrapper_tiering_budget.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_wrapper_tiering_budget,
                (*this).SAVED_wasm_wrapper_tiering_budget,
            );
        }
        if (*this).SAVED_max_wasm_functions != (*v8_flags.p()).max_wasm_functions.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_wasm_functions,
                (*this).SAVED_max_wasm_functions,
            );
        }
        if (*this).SAVED_wasm_caching_threshold != (*v8_flags.p()).wasm_caching_threshold.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_caching_threshold,
                (*this).SAVED_wasm_caching_threshold,
            );
        }
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        if (*this).SAVED_wasm_caching_hard_threshold != (*v8_flags.p()).wasm_caching_hard_threshold.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_caching_hard_threshold,
                (*this).SAVED_wasm_caching_hard_threshold,
            );
        }
        if (*this).SAVED_wasm_caching_timeout_ms != (*v8_flags.p()).wasm_caching_timeout_ms.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_caching_timeout_ms,
                (*this).SAVED_wasm_caching_timeout_ms,
            );
        }
        if (*this).SAVED_trace_wasm_compilation_times != (*v8_flags.p()).trace_wasm_compilation_times.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_compilation_times,
                (*this).SAVED_trace_wasm_compilation_times,
            );
        }
        if (*this).SAVED_wasm_tier_up_filter != (*v8_flags.p()).wasm_tier_up_filter.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_tier_up_filter,
                (*this).SAVED_wasm_tier_up_filter,
            );
        }
        if (*this).SAVED_wasm_eager_tier_up_function != (*v8_flags.p()).wasm_eager_tier_up_function.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_eager_tier_up_function,
                (*this).SAVED_wasm_eager_tier_up_function,
            );
        }
        if (*this).SAVED_stress_wasm_stack_switching != (*v8_flags.p()).stress_wasm_stack_switching.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_wasm_stack_switching,
                (*this).SAVED_stress_wasm_stack_switching,
            );
        }
        if (*this).SAVED_wasm_stack_switching_stack_size != (*v8_flags.p()).wasm_stack_switching_stack_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_stack_switching_stack_size,
                (*this).SAVED_wasm_stack_switching_stack_size,
            );
        }
        if (*this).SAVED_wasm_stack_pool_capacity_mb != (*v8_flags.p()).wasm_stack_pool_capacity_mb.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_stack_pool_capacity_mb,
                (*this).SAVED_wasm_stack_pool_capacity_mb,
            );
        }
        if (*this).SAVED_liftoff != (*v8_flags.p()).liftoff.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).liftoff, (*this).SAVED_liftoff);
        }
        if (*this).SAVED_liftoff_only != (*v8_flags.p()).liftoff_only.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).liftoff_only, (*this).SAVED_liftoff_only);
        }
        if (*this).SAVED_trace_wasm_memory != (*v8_flags.p()).trace_wasm_memory.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_memory,
                (*this).SAVED_trace_wasm_memory,
            );
        }
        if (*this).SAVED_trace_wasm_globals != (*v8_flags.p()).trace_wasm_globals.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_globals,
                (*this).SAVED_trace_wasm_globals,
            );
        }
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        if (*this).SAVED_wasm_tier_mask_for_testing != (*v8_flags.p()).wasm_tier_mask_for_testing.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_tier_mask_for_testing,
                (*this).SAVED_wasm_tier_mask_for_testing,
            );
        }
        if (*this).SAVED_wasm_debug_mask_for_testing != (*v8_flags.p()).wasm_debug_mask_for_testing.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_debug_mask_for_testing,
                (*this).SAVED_wasm_debug_mask_for_testing,
            );
        }
        if (*this).SAVED_wasm_pgo_to_file != (*v8_flags.p()).wasm_pgo_to_file.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_pgo_to_file,
                (*this).SAVED_wasm_pgo_to_file,
            );
        }
        if (*this).SAVED_wasm_pgo_from_file != (*v8_flags.p()).wasm_pgo_from_file.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_pgo_from_file,
                (*this).SAVED_wasm_pgo_from_file,
            );
        }
        if (*this).SAVED_dump_wasm_module_path != (*v8_flags.p()).dump_wasm_module_path.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).dump_wasm_module_path,
                (*this).SAVED_dump_wasm_module_path,
            );
        }
        if (*this).SAVED_wasm_fast_api != (*v8_flags.p()).wasm_fast_api.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_fast_api, (*this).SAVED_wasm_fast_api);
        }
        if (*this).SAVED_wasm_assert_types != (*v8_flags.p()).wasm_assert_types.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_assert_types,
                (*this).SAVED_wasm_assert_types,
            );
        }
        if (*this).SAVED_wasm_deopt != (*v8_flags.p()).wasm_deopt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_deopt, (*this).SAVED_wasm_deopt);
        }
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        if (*this).SAVED_wasm_deopts_per_function_limit != (*v8_flags.p()).wasm_deopts_per_function_limit.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_deopts_per_function_limit,
                (*this).SAVED_wasm_deopts_per_function_limit,
            );
        }
        // Unsafe additions to the GC proposal for performance experiments.
        if (*this).SAVED_wasm_assume_ref_cast_succeeds != (*v8_flags.p()).wasm_assume_ref_cast_succeeds.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_assume_ref_cast_succeeds,
                (*this).SAVED_wasm_assume_ref_cast_succeeds,
            );
        }
        if (*this).SAVED_wasm_ref_cast_nop != (*v8_flags.p()).wasm_ref_cast_nop.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_ref_cast_nop,
                (*this).SAVED_wasm_ref_cast_nop,
            );
        }
        if (*this).SAVED_wasm_skip_null_checks != (*v8_flags.p()).wasm_skip_null_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_skip_null_checks,
                (*this).SAVED_wasm_skip_null_checks,
            );
        }
        if (*this).SAVED_wasm_skip_bounds_checks != (*v8_flags.p()).wasm_skip_bounds_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_skip_bounds_checks,
                (*this).SAVED_wasm_skip_bounds_checks,
            );
        }
        // Experimental variants of the Custom Descriptors prototype implementation.
        if (*this).SAVED_wasm_js_interop != (*v8_flags.p()).wasm_js_interop.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_js_interop, (*this).SAVED_wasm_js_interop);
        }
        if (*this).SAVED_wasm_custom_descriptors_permitted != (*v8_flags.p()).wasm_custom_descriptors_permitted.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_custom_descriptors_permitted,
                (*this).SAVED_wasm_custom_descriptors_permitted,
            );
        }
        if (*this).SAVED_wasm_merged_descriptors != (*v8_flags.p()).wasm_merged_descriptors.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_merged_descriptors,
                (*this).SAVED_wasm_merged_descriptors,
            );
        }
        if (*this).SAVED_wasm_bounds_checks != (*v8_flags.p()).wasm_bounds_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_bounds_checks,
                (*this).SAVED_wasm_bounds_checks,
            );
        }
        if (*this).SAVED_wasm_stack_checks != (*v8_flags.p()).wasm_stack_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_stack_checks,
                (*this).SAVED_wasm_stack_checks,
            );
        }
        if (*this).SAVED_wasm_enforce_bounds_checks != (*v8_flags.p()).wasm_enforce_bounds_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_enforce_bounds_checks,
                (*this).SAVED_wasm_enforce_bounds_checks,
            );
        }
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        if (*this).SAVED_wasm_partial_oob_writes_are_noops != (*v8_flags.p()).wasm_partial_oob_writes_are_noops.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_partial_oob_writes_are_noops,
                (*this).SAVED_wasm_partial_oob_writes_are_noops,
            );
        }
        if (*this).SAVED_wasm_math_intrinsics != (*v8_flags.p()).wasm_math_intrinsics.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_math_intrinsics,
                (*this).SAVED_wasm_math_intrinsics,
            );
        }
        if (*this).SAVED_wasm_inlining != (*v8_flags.p()).wasm_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_inlining, (*this).SAVED_wasm_inlining);
        }
        if (*this).SAVED_wasm_inlining_budget != (*v8_flags.p()).wasm_inlining_budget.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_inlining_budget,
                (*this).SAVED_wasm_inlining_budget,
            );
        }
        if (*this).SAVED_wasm_inlining_max_size != (*v8_flags.p()).wasm_inlining_max_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_inlining_max_size,
                (*this).SAVED_wasm_inlining_max_size,
            );
        }
        if (*this).SAVED_wasm_inlining_factor != (*v8_flags.p()).wasm_inlining_factor.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_inlining_factor,
                (*this).SAVED_wasm_inlining_factor,
            );
        }
        if (*this).SAVED_wasm_inlining_min_budget != (*v8_flags.p()).wasm_inlining_min_budget.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_inlining_min_budget,
                (*this).SAVED_wasm_inlining_min_budget,
            );
        }
        if (*this).SAVED_wasm_inlining_ignore_call_counts != (*v8_flags.p()).wasm_inlining_ignore_call_counts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_inlining_ignore_call_counts,
                (*this).SAVED_wasm_inlining_ignore_call_counts,
            );
        }
        if (*this).SAVED_trace_wasm_inlining != (*v8_flags.p()).trace_wasm_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_inlining,
                (*this).SAVED_trace_wasm_inlining,
            );
        }
        if (*this).SAVED_trace_wasm_typer != (*v8_flags.p()).trace_wasm_typer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_typer,
                (*this).SAVED_trace_wasm_typer,
            );
        }
        if (*this).SAVED_trace_wasm_simd_shuffle != (*v8_flags.p()).trace_wasm_simd_shuffle.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_simd_shuffle,
                (*this).SAVED_trace_wasm_simd_shuffle,
            );
        }
        if (*this).SAVED_wasm_inlining_call_indirect != (*v8_flags.p()).wasm_inlining_call_indirect.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_inlining_call_indirect,
                (*this).SAVED_wasm_inlining_call_indirect,
            );
        }
        if (*this).SAVED_wasm_bulkmem_inlining != (*v8_flags.p()).wasm_bulkmem_inlining.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_bulkmem_inlining,
                (*this).SAVED_wasm_bulkmem_inlining,
            );
        }
        if (*this).SAVED_wasm_loop_unrolling != (*v8_flags.p()).wasm_loop_unrolling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_loop_unrolling,
                (*this).SAVED_wasm_loop_unrolling,
            );
        }
        if (*this).SAVED_wasm_random_rescheduling != (*v8_flags.p()).wasm_random_rescheduling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_random_rescheduling,
                (*this).SAVED_wasm_random_rescheduling,
            );
        }
        if (*this).SAVED_wasm_loop_peeling != (*v8_flags.p()).wasm_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_loop_peeling,
                (*this).SAVED_wasm_loop_peeling,
            );
        }
        if (*this).SAVED_wasm_loop_peeling_max_size != (*v8_flags.p()).wasm_loop_peeling_max_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_loop_peeling_max_size,
                (*this).SAVED_wasm_loop_peeling_max_size,
            );
        }
        if (*this).SAVED_trace_wasm_loop_peeling != (*v8_flags.p()).trace_wasm_loop_peeling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_loop_peeling,
                (*this).SAVED_trace_wasm_loop_peeling,
            );
        }
        if (*this).SAVED_wasm_fuzzer_gen_test != (*v8_flags.p()).wasm_fuzzer_gen_test.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_fuzzer_gen_test,
                (*this).SAVED_wasm_fuzzer_gen_test,
            );
        }
        if (*this).SAVED_print_wasm_code != (*v8_flags.p()).print_wasm_code.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).print_wasm_code, (*this).SAVED_print_wasm_code);
        }
        if (*this).SAVED_print_wasm_code_function_index != (*v8_flags.p()).print_wasm_code_function_index.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).print_wasm_code_function_index,
                (*this).SAVED_print_wasm_code_function_index,
            );
        }
        if (*this).SAVED_print_wasm_stub_code != (*v8_flags.p()).print_wasm_stub_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_wasm_stub_code,
                (*this).SAVED_print_wasm_stub_code,
            );
        }
        if (*this).SAVED_wasm_lazy_compilation != (*v8_flags.p()).wasm_lazy_compilation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_lazy_compilation,
                (*this).SAVED_wasm_lazy_compilation,
            );
        }
        if (*this).SAVED_wasm_code_gc != (*v8_flags.p()).wasm_code_gc.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).wasm_code_gc, (*this).SAVED_wasm_code_gc);
        }
        if (*this).SAVED_trace_wasm_code_gc != (*v8_flags.p()).trace_wasm_code_gc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_code_gc,
                (*this).SAVED_trace_wasm_code_gc,
            );
        }
        if (*this).SAVED_stress_wasm_code_gc != (*v8_flags.p()).stress_wasm_code_gc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_wasm_code_gc,
                (*this).SAVED_stress_wasm_code_gc,
            );
        }
        if (*this).SAVED_wasm_max_initial_code_space_reservation
            != (*v8_flags.p()).wasm_max_initial_code_space_reservation.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_max_initial_code_space_reservation,
                (*this).SAVED_wasm_max_initial_code_space_reservation,
            );
        }
        if (*this).SAVED_stress_wasm_memory_moving != (*v8_flags.p()).stress_wasm_memory_moving.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_wasm_memory_moving,
                (*this).SAVED_stress_wasm_memory_moving,
            );
        }
        if (*this).SAVED_flush_liftoff_code != (*v8_flags.p()).flush_liftoff_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).flush_liftoff_code,
                (*this).SAVED_flush_liftoff_code,
            );
        }
        if (*this).SAVED_stress_branch_hinting != (*v8_flags.p()).stress_branch_hinting.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_branch_hinting,
                (*this).SAVED_stress_branch_hinting,
            );
        }
        if (*this).SAVED_wasm_max_module_size != (*v8_flags.p()).wasm_max_module_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_max_module_size,
                (*this).SAVED_wasm_max_module_size,
            );
        }
        if (*this).SAVED_wasm_disassembly_max_mb != (*v8_flags.p()).wasm_disassembly_max_mb.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).wasm_disassembly_max_mb,
                (*this).SAVED_wasm_disassembly_max_mb,
            );
        }
        if (*this).SAVED_wasm_capi_thread_pool_size != (*v8_flags.p()).wasm_capi_thread_pool_size.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).wasm_capi_thread_pool_size,
                (*this).SAVED_wasm_capi_thread_pool_size,
            );
        }
        if (*this).SAVED_trace_wasm != (*v8_flags.p()).trace_wasm.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_wasm, (*this).SAVED_trace_wasm);
        }
        // Flags for WASM SIMD256 revectorize

        if (*this).SAVED_trace_wasm_revectorize != (*v8_flags.p()).trace_wasm_revectorize.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_revectorize,
                (*this).SAVED_trace_wasm_revectorize,
            );
        }
        if (*this).SAVED_wasm_memory64_trap_handling != (*v8_flags.p()).wasm_memory64_trap_handling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_memory64_trap_handling,
                (*this).SAVED_wasm_memory64_trap_handling,
            );
        }
        if (*this).SAVED_wasm_jitless_if_available_for_testing
            != (*v8_flags.p()).wasm_jitless_if_available_for_testing.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_jitless_if_available_for_testing,
                (*this).SAVED_wasm_jitless_if_available_for_testing,
            );
        }
        if (*this).SAVED_wasm_allow_mixed_eh_for_testing != (*v8_flags.p()).wasm_allow_mixed_eh_for_testing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing,
                (*this).SAVED_wasm_allow_mixed_eh_for_testing,
            );
        }
        if (*this).SAVED_wasm_code_coverage != (*v8_flags.p()).wasm_code_coverage.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_code_coverage,
                (*this).SAVED_wasm_code_coverage,
            );
        }
        if (*this).SAVED_trace_wasm_compilation_hints != (*v8_flags.p()).trace_wasm_compilation_hints.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_compilation_hints,
                (*this).SAVED_trace_wasm_compilation_hints,
            );
        }
        if (*this).SAVED_wasm_generate_compilation_hints != (*v8_flags.p()).wasm_generate_compilation_hints.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).wasm_generate_compilation_hints,
                (*this).SAVED_wasm_generate_compilation_hints,
            );
        }
        if (*this).SAVED_trace_wasm_generate_compilation_hints
            != (*v8_flags.p()).trace_wasm_generate_compilation_hints.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_wasm_generate_compilation_hints,
                (*this).SAVED_trace_wasm_generate_compilation_hints,
            );
        }
        if (*this).SAVED_stress_sampling_allocation_profiler
            != (*v8_flags.p()).stress_sampling_allocation_profiler.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).stress_sampling_allocation_profiler,
                (*this).SAVED_stress_sampling_allocation_profiler,
            );
        }
        // Garbage collections flags.
        if (*this).SAVED_lazy_new_space_shrinking != (*v8_flags.p()).lazy_new_space_shrinking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).lazy_new_space_shrinking,
                (*this).SAVED_lazy_new_space_shrinking,
            );
        }
        if (*this).SAVED_min_semi_space_size != (*v8_flags.p()).min_semi_space_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).min_semi_space_size,
                (*this).SAVED_min_semi_space_size,
            );
        }
        if (*this).SAVED_max_semi_space_size != (*v8_flags.p()).max_semi_space_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).max_semi_space_size,
                (*this).SAVED_max_semi_space_size,
            );
        }
        if (*this).SAVED_semi_space_growth_factor != (*v8_flags.p()).semi_space_growth_factor.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).semi_space_growth_factor,
                (*this).SAVED_semi_space_growth_factor,
            );
        }
        if (*this).SAVED_max_old_space_size != (*v8_flags.p()).max_old_space_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).max_old_space_size,
                (*this).SAVED_max_old_space_size,
            );
        }
        if (*this).SAVED_max_heap_size != (*v8_flags.p()).max_heap_size.value() {
            FlagValue::<usize>::Overwrite_usize(&raw mut (*v8_flags.p()).max_heap_size, (*this).SAVED_max_heap_size);
        }
        if (*this).SAVED_initial_heap_size != (*v8_flags.p()).initial_heap_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).initial_heap_size,
                (*this).SAVED_initial_heap_size,
            );
        }
        if (*this).SAVED_initial_old_space_size != (*v8_flags.p()).initial_old_space_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).initial_old_space_size,
                (*this).SAVED_initial_old_space_size,
            );
        }
        if (*this).SAVED_preconfigured_old_space_size != (*v8_flags.p()).preconfigured_old_space_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).preconfigured_old_space_size,
                (*this).SAVED_preconfigured_old_space_size,
            );
        }
        if (*this).SAVED_gc_global != (*v8_flags.p()).gc_global.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).gc_global, (*this).SAVED_gc_global);
        }
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        if (*this).SAVED_random_gc_interval != (*v8_flags.p()).random_gc_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).random_gc_interval,
                (*this).SAVED_random_gc_interval,
            );
        }
        if (*this).SAVED_gc_interval != (*v8_flags.p()).gc_interval.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).gc_interval, (*this).SAVED_gc_interval);
        }
        if (*this).SAVED_cppgc_random_gc_interval != (*v8_flags.p()).cppgc_random_gc_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).cppgc_random_gc_interval,
                (*this).SAVED_cppgc_random_gc_interval,
            );
        }
        if (*this).SAVED_dispatch_table_gc_interval != (*v8_flags.p()).dispatch_table_gc_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).dispatch_table_gc_interval,
                (*this).SAVED_dispatch_table_gc_interval,
            );
        }
        if (*this).SAVED_retain_maps_for_n_gc != (*v8_flags.p()).retain_maps_for_n_gc.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).retain_maps_for_n_gc,
                (*this).SAVED_retain_maps_for_n_gc,
            );
        }
        if (*this).SAVED_trace_gc != (*v8_flags.p()).trace_gc.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_gc, (*this).SAVED_trace_gc);
        }
        if (*this).SAVED_trace_gc_nvp != (*v8_flags.p()).trace_gc_nvp.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_gc_nvp, (*this).SAVED_trace_gc_nvp);
        }
        if (*this).SAVED_trace_gc_ignore_scavenger != (*v8_flags.p()).trace_gc_ignore_scavenger.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_ignore_scavenger,
                (*this).SAVED_trace_gc_ignore_scavenger,
            );
        }
        if (*this).SAVED_trace_memory_reducer != (*v8_flags.p()).trace_memory_reducer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_memory_reducer,
                (*this).SAVED_trace_memory_reducer,
            );
        }
        if (*this).SAVED_trace_gc_verbose != (*v8_flags.p()).trace_gc_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_verbose,
                (*this).SAVED_trace_gc_verbose,
            );
        }
        if (*this).SAVED_trace_gc_freelists != (*v8_flags.p()).trace_gc_freelists.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_freelists,
                (*this).SAVED_trace_gc_freelists,
            );
        }
        if (*this).SAVED_trace_gc_freelists_verbose != (*v8_flags.p()).trace_gc_freelists_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_freelists_verbose,
                (*this).SAVED_trace_gc_freelists_verbose,
            );
        }
        if (*this).SAVED_trace_gc_heap_layout != (*v8_flags.p()).trace_gc_heap_layout.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_heap_layout,
                (*this).SAVED_trace_gc_heap_layout,
            );
        }
        if (*this).SAVED_trace_gc_heap_layout_ignore_minor_gc
            != (*v8_flags.p()).trace_gc_heap_layout_ignore_minor_gc.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_heap_layout_ignore_minor_gc,
                (*this).SAVED_trace_gc_heap_layout_ignore_minor_gc,
            );
        }
        if (*this).SAVED_trace_evacuation_candidates != (*v8_flags.p()).trace_evacuation_candidates.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_evacuation_candidates,
                (*this).SAVED_trace_evacuation_candidates,
            );
        }
        if (*this).SAVED_trace_pending_allocations != (*v8_flags.p()).trace_pending_allocations.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_pending_allocations,
                (*this).SAVED_trace_pending_allocations,
            );
        }
        if (*this).SAVED_trace_allocation_stack_interval != (*v8_flags.p()).trace_allocation_stack_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).trace_allocation_stack_interval,
                (*this).SAVED_trace_allocation_stack_interval,
            );
        }
        if (*this).SAVED_trace_duplicate_threshold_kb != (*v8_flags.p()).trace_duplicate_threshold_kb.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).trace_duplicate_threshold_kb,
                (*this).SAVED_trace_duplicate_threshold_kb,
            );
        }
        if (*this).SAVED_trace_fragmentation != (*v8_flags.p()).trace_fragmentation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_fragmentation,
                (*this).SAVED_trace_fragmentation,
            );
        }
        if (*this).SAVED_trace_fragmentation_verbose != (*v8_flags.p()).trace_fragmentation_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_fragmentation_verbose,
                (*this).SAVED_trace_fragmentation_verbose,
            );
        }
        if (*this).SAVED_minor_ms_trace_fragmentation != (*v8_flags.p()).minor_ms_trace_fragmentation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).minor_ms_trace_fragmentation,
                (*this).SAVED_minor_ms_trace_fragmentation,
            );
        }
        if (*this).SAVED_trace_evacuation != (*v8_flags.p()).trace_evacuation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_evacuation,
                (*this).SAVED_trace_evacuation,
            );
        }
        if (*this).SAVED_trace_mutator_utilization != (*v8_flags.p()).trace_mutator_utilization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_mutator_utilization,
                (*this).SAVED_trace_mutator_utilization,
            );
        }
        if (*this).SAVED_incremental_marking != (*v8_flags.p()).incremental_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).incremental_marking,
                (*this).SAVED_incremental_marking,
            );
        }
        if (*this).SAVED_incremental_marking_task != (*v8_flags.p()).incremental_marking_task.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).incremental_marking_task,
                (*this).SAVED_incremental_marking_task,
            );
        }
        if (*this).SAVED_incremental_marking_soft_trigger != (*v8_flags.p()).incremental_marking_soft_trigger.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).incremental_marking_soft_trigger,
                (*this).SAVED_incremental_marking_soft_trigger,
            );
        }
        if (*this).SAVED_incremental_marking_hard_trigger != (*v8_flags.p()).incremental_marking_hard_trigger.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).incremental_marking_hard_trigger,
                (*this).SAVED_incremental_marking_hard_trigger,
            );
        }
        if (*this).SAVED_incremental_marking_unified_schedule
            != (*v8_flags.p()).incremental_marking_unified_schedule.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).incremental_marking_unified_schedule,
                (*this).SAVED_incremental_marking_unified_schedule,
            );
        }
        if (*this).SAVED_trace_unmapper != (*v8_flags.p()).trace_unmapper.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_unmapper, (*this).SAVED_trace_unmapper);
        }
        if (*this).SAVED_parallel_scavenge != (*v8_flags.p()).parallel_scavenge.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_scavenge,
                (*this).SAVED_parallel_scavenge,
            );
        }
        if (*this).SAVED_minor_gc_task != (*v8_flags.p()).minor_gc_task.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).minor_gc_task, (*this).SAVED_minor_gc_task);
        }
        if (*this).SAVED_minor_gc_task_trigger != (*v8_flags.p()).minor_gc_task_trigger.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).minor_gc_task_trigger,
                (*this).SAVED_minor_gc_task_trigger,
            );
        }
        if (*this).SAVED_minor_gc_task_with_lower_priority != (*v8_flags.p()).minor_gc_task_with_lower_priority.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).minor_gc_task_with_lower_priority,
                (*this).SAVED_minor_gc_task_with_lower_priority,
            );
        }
        if (*this).SAVED_trace_parallel_scavenge != (*v8_flags.p()).trace_parallel_scavenge.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_parallel_scavenge,
                (*this).SAVED_trace_parallel_scavenge,
            );
        }
        if (*this).SAVED_cppgc_young_generation != (*v8_flags.p()).cppgc_young_generation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).cppgc_young_generation,
                (*this).SAVED_cppgc_young_generation,
            );
        }
        if (*this).SAVED_optimize_gc_for_battery != (*v8_flags.p()).optimize_gc_for_battery.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).optimize_gc_for_battery,
                (*this).SAVED_optimize_gc_for_battery,
            );
        }
        if (*this).SAVED_concurrent_marking != (*v8_flags.p()).concurrent_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_marking,
                (*this).SAVED_concurrent_marking,
            );
        }
        if (*this).SAVED_concurrent_marking_max_worker_num != (*v8_flags.p()).concurrent_marking_max_worker_num.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).concurrent_marking_max_worker_num,
                (*this).SAVED_concurrent_marking_max_worker_num,
            );
        }
        if (*this).SAVED_concurrent_array_buffer_sweeping != (*v8_flags.p()).concurrent_array_buffer_sweeping.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping,
                (*this).SAVED_concurrent_array_buffer_sweeping,
            );
        }
        if (*this).SAVED_stress_concurrent_allocation != (*v8_flags.p()).stress_concurrent_allocation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_concurrent_allocation,
                (*this).SAVED_stress_concurrent_allocation,
            );
        }
        if (*this).SAVED_parallel_marking != (*v8_flags.p()).parallel_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_marking,
                (*this).SAVED_parallel_marking,
            );
        }
        if (*this).SAVED_ephemeron_fixpoint_iterations != (*v8_flags.p()).ephemeron_fixpoint_iterations.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).ephemeron_fixpoint_iterations,
                (*this).SAVED_ephemeron_fixpoint_iterations,
            );
        }
        if (*this).SAVED_trace_concurrent_marking != (*v8_flags.p()).trace_concurrent_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_concurrent_marking,
                (*this).SAVED_trace_concurrent_marking,
            );
        }
        if (*this).SAVED_concurrent_sweeping != (*v8_flags.p()).concurrent_sweeping.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_sweeping,
                (*this).SAVED_concurrent_sweeping,
            );
        }
        if (*this).SAVED_parallel_compaction != (*v8_flags.p()).parallel_compaction.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_compaction,
                (*this).SAVED_parallel_compaction,
            );
        }
        if (*this).SAVED_parallel_pointer_update != (*v8_flags.p()).parallel_pointer_update.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_pointer_update,
                (*this).SAVED_parallel_pointer_update,
            );
        }
        if (*this).SAVED_parallel_gc_clearing != (*v8_flags.p()).parallel_gc_clearing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_gc_clearing,
                (*this).SAVED_parallel_gc_clearing,
            );
        }
        if (*this).SAVED_detect_ineffective_gcs_near_heap_limit
            != (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit,
                (*this).SAVED_detect_ineffective_gcs_near_heap_limit,
            );
        }
        if (*this).SAVED_enforce_global_heap_limit != (*v8_flags.p()).enforce_global_heap_limit.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enforce_global_heap_limit,
                (*this).SAVED_enforce_global_heap_limit,
            );
        }
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::kMaxByteLength.
        if (*this).SAVED_maximum_global_heap_limit_factor != (*v8_flags.p()).maximum_global_heap_limit_factor.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).maximum_global_heap_limit_factor,
                (*this).SAVED_maximum_global_heap_limit_factor,
            );
        }
        if (*this).SAVED_ineffective_gc_size_threshold != (*v8_flags.p()).ineffective_gc_size_threshold.value() {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).ineffective_gc_size_threshold,
                (*this).SAVED_ineffective_gc_size_threshold,
            );
        }
        if (*this).SAVED_ineffective_gc_mutator_utilization_threshold
            != (*v8_flags.p()).ineffective_gc_mutator_utilization_threshold.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).ineffective_gc_mutator_utilization_threshold,
                (*this).SAVED_ineffective_gc_mutator_utilization_threshold,
            );
        }
        if (*this).SAVED_trace_incremental_marking != (*v8_flags.p()).trace_incremental_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_incremental_marking,
                (*this).SAVED_trace_incremental_marking,
            );
        }
        if (*this).SAVED_print_gc_clearing_dependency_graph
            != (*v8_flags.p()).print_gc_clearing_dependency_graph.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_gc_clearing_dependency_graph,
                (*this).SAVED_print_gc_clearing_dependency_graph,
            );
        }
        if (*this).SAVED_trace_stress_marking != (*v8_flags.p()).trace_stress_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_stress_marking,
                (*this).SAVED_trace_stress_marking,
            );
        }
        if (*this).SAVED_trace_stress_scavenge != (*v8_flags.p()).trace_stress_scavenge.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_stress_scavenge,
                (*this).SAVED_trace_stress_scavenge,
            );
        }
        if (*this).SAVED_track_gc_object_stats != (*v8_flags.p()).track_gc_object_stats.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).track_gc_object_stats,
                (*this).SAVED_track_gc_object_stats,
            );
        }
        if (*this).SAVED_trace_gc_object_stats != (*v8_flags.p()).trace_gc_object_stats.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_object_stats,
                (*this).SAVED_trace_gc_object_stats,
            );
        }
        if (*this).SAVED_trace_zone_stats != (*v8_flags.p()).trace_zone_stats.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_zone_stats,
                (*this).SAVED_trace_zone_stats,
            );
        }
        if (*this).SAVED_zone_stats_tolerance != (*v8_flags.p()).zone_stats_tolerance.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).zone_stats_tolerance,
                (*this).SAVED_zone_stats_tolerance,
            );
        }
        if (*this).SAVED_trace_zone_type_stats != (*v8_flags.p()).trace_zone_type_stats.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_zone_type_stats,
                (*this).SAVED_trace_zone_type_stats,
            );
        }
        if (*this).SAVED_gc_stats != (*v8_flags.p()).gc_stats.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).gc_stats, (*this).SAVED_gc_stats);
        }
        if (*this).SAVED_trace_gc_object_stats_all_objects != (*v8_flags.p()).trace_gc_object_stats_all_objects.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_gc_object_stats_all_objects,
                (*this).SAVED_trace_gc_object_stats_all_objects,
            );
        }
        if (*this).SAVED_track_detached_contexts != (*v8_flags.p()).track_detached_contexts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).track_detached_contexts,
                (*this).SAVED_track_detached_contexts,
            );
        }
        if (*this).SAVED_trace_detached_contexts != (*v8_flags.p()).trace_detached_contexts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_detached_contexts,
                (*this).SAVED_trace_detached_contexts,
            );
        }
        if (*this).SAVED_safepoint_bump_qos_class != (*v8_flags.p()).safepoint_bump_qos_class.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).safepoint_bump_qos_class,
                (*this).SAVED_safepoint_bump_qos_class,
            );
        }
        if (*this).SAVED_freeze_forces_marking_finalization
            != (*v8_flags.p()).freeze_forces_marking_finalization.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).freeze_forces_marking_finalization,
                (*this).SAVED_freeze_forces_marking_finalization,
            );
        }
        if (*this).SAVED_move_object_start != (*v8_flags.p()).move_object_start.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).move_object_start,
                (*this).SAVED_move_object_start,
            );
        }
        if (*this).SAVED_memory_reducer != (*v8_flags.p()).memory_reducer.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).memory_reducer, (*this).SAVED_memory_reducer);
        }
        if (*this).SAVED_memory_reducer_for_small_heaps != (*v8_flags.p()).memory_reducer_for_small_heaps.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).memory_reducer_for_small_heaps,
                (*this).SAVED_memory_reducer_for_small_heaps,
            );
        }
        if (*this).SAVED_memory_reducer_gc_count != (*v8_flags.p()).memory_reducer_gc_count.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).memory_reducer_gc_count,
                (*this).SAVED_memory_reducer_gc_count,
            );
        }
        if (*this).SAVED_memory_reducer_delay_ms != (*v8_flags.p()).memory_reducer_delay_ms.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).memory_reducer_delay_ms,
                (*this).SAVED_memory_reducer_delay_ms,
            );
        }
        if (*this).SAVED_gc_memory_reducer_start_delay_ms != (*v8_flags.p()).gc_memory_reducer_start_delay_ms.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).gc_memory_reducer_start_delay_ms,
                (*this).SAVED_gc_memory_reducer_start_delay_ms,
            );
        }
        if (*this).SAVED_memory_reducer_limit_based != (*v8_flags.p()).memory_reducer_limit_based.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).memory_reducer_limit_based,
                (*this).SAVED_memory_reducer_limit_based,
            );
        }
        if (*this).SAVED_external_memory_max_growing_factor
            != (*v8_flags.p()).external_memory_max_growing_factor.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).external_memory_max_growing_factor,
                (*this).SAVED_external_memory_max_growing_factor,
            );
        }
        if (*this).SAVED_external_memory_max_reasonable_size
            != (*v8_flags.p()).external_memory_max_reasonable_size.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).external_memory_max_reasonable_size,
                (*this).SAVED_external_memory_max_reasonable_size,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits != (*v8_flags.p()).sqrt_allocation_limits.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits,
                (*this).SAVED_sqrt_allocation_limits,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits_factor != (*v8_flags.p()).sqrt_allocation_limits_factor.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits_factor,
                (*this).SAVED_sqrt_allocation_limits_factor,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits_slow_factor
            != (*v8_flags.p()).sqrt_allocation_limits_slow_factor.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits_slow_factor,
                (*this).SAVED_sqrt_allocation_limits_slow_factor,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits_minimal_factor
            != (*v8_flags.p()).sqrt_allocation_limits_minimal_factor.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits_minimal_factor,
                (*this).SAVED_sqrt_allocation_limits_minimal_factor,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits_min_growing_factor
            != (*v8_flags.p()).sqrt_allocation_limits_min_growing_factor.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits_min_growing_factor,
                (*this).SAVED_sqrt_allocation_limits_min_growing_factor,
            );
        }
        if (*this).SAVED_sqrt_allocation_limits_max_growing_factor
            != (*v8_flags.p()).sqrt_allocation_limits_max_growing_factor.value()
        {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).sqrt_allocation_limits_max_growing_factor,
                (*this).SAVED_sqrt_allocation_limits_max_growing_factor,
            );
        }
        if (*this).SAVED_gc_speed_uses_counters != (*v8_flags.p()).gc_speed_uses_counters.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).gc_speed_uses_counters,
                (*this).SAVED_gc_speed_uses_counters,
            );
        }
        if (*this).SAVED_heap_growing_percent != (*v8_flags.p()).heap_growing_percent.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).heap_growing_percent,
                (*this).SAVED_heap_growing_percent,
            );
        }
        if (*this).SAVED_v8_os_page_size != (*v8_flags.p()).v8_os_page_size.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).v8_os_page_size, (*this).SAVED_v8_os_page_size);
        }
        if (*this).SAVED_allocation_buffer_parking != (*v8_flags.p()).allocation_buffer_parking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).allocation_buffer_parking,
                (*this).SAVED_allocation_buffer_parking,
            );
        }
        if (*this).SAVED_compact != (*v8_flags.p()).compact.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).compact, (*this).SAVED_compact);
        }
        if (*this).SAVED_compact_code_space != (*v8_flags.p()).compact_code_space.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compact_code_space,
                (*this).SAVED_compact_code_space,
            );
        }
        if (*this).SAVED_compact_on_every_full_gc != (*v8_flags.p()).compact_on_every_full_gc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compact_on_every_full_gc,
                (*this).SAVED_compact_on_every_full_gc,
            );
        }
        if (*this).SAVED_compaction_on_regular_gcs != (*v8_flags.p()).compaction_on_regular_gcs.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compaction_on_regular_gcs,
                (*this).SAVED_compaction_on_regular_gcs,
            );
        }
        if (*this).SAVED_compact_with_stack != (*v8_flags.p()).compact_with_stack.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compact_with_stack,
                (*this).SAVED_compact_with_stack,
            );
        }
        if (*this).SAVED_compaction_max_evacuated_bytes_mb != (*v8_flags.p()).compaction_max_evacuated_bytes_mb.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).compaction_max_evacuated_bytes_mb,
                (*this).SAVED_compaction_max_evacuated_bytes_mb,
            );
        }
        if (*this).SAVED_compaction_max_evacuated_bytes_mb_for_reduce_memory
            != (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory,
                (*this).SAVED_compaction_max_evacuated_bytes_mb_for_reduce_memory,
            );
        }
        if (*this).SAVED_compaction_max_evacuated_bytes_mb_for_optimize_memory
            != (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory,
                (*this).SAVED_compaction_max_evacuated_bytes_mb_for_optimize_memory,
            );
        }
        if (*this).SAVED_compaction_target_fragmentation_percent_for_reduce_memory
            != (*v8_flags.p()).compaction_target_fragmentation_percent_for_reduce_memory.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).compaction_target_fragmentation_percent_for_reduce_memory,
                (*this).SAVED_compaction_target_fragmentation_percent_for_reduce_memory,
            );
        }
        if (*this).SAVED_compaction_target_fragmentation_percent_for_optimize_memory
            != (*v8_flags.p()).compaction_target_fragmentation_percent_for_optimize_memory.value()
        {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).compaction_target_fragmentation_percent_for_optimize_memory,
                (*this).SAVED_compaction_target_fragmentation_percent_for_optimize_memory,
            );
        }
        if (*this).SAVED_shortcut_strings_with_stack != (*v8_flags.p()).shortcut_strings_with_stack.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).shortcut_strings_with_stack,
                (*this).SAVED_shortcut_strings_with_stack,
            );
        }
        if (*this).SAVED_stress_compaction != (*v8_flags.p()).stress_compaction.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_compaction,
                (*this).SAVED_stress_compaction,
            );
        }
        if (*this).SAVED_resize_large_object != (*v8_flags.p()).resize_large_object.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).resize_large_object,
                (*this).SAVED_resize_large_object,
            );
        }
        if (*this).SAVED_stress_compaction_random != (*v8_flags.p()).stress_compaction_random.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_compaction_random,
                (*this).SAVED_stress_compaction_random,
            );
        }
        if (*this).SAVED_stress_descriptor_array_trimming != (*v8_flags.p()).stress_descriptor_array_trimming.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_descriptor_array_trimming,
                (*this).SAVED_stress_descriptor_array_trimming,
            );
        }
        if (*this).SAVED_flush_baseline_code != (*v8_flags.p()).flush_baseline_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).flush_baseline_code,
                (*this).SAVED_flush_baseline_code,
            );
        }
        if (*this).SAVED_flush_bytecode != (*v8_flags.p()).flush_bytecode.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).flush_bytecode, (*this).SAVED_flush_bytecode);
        }
        if (*this).SAVED_bytecode_old_time != (*v8_flags.p()).bytecode_old_time.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).bytecode_old_time,
                (*this).SAVED_bytecode_old_time,
            );
        }
        if (*this).SAVED_stress_flush_code != (*v8_flags.p()).stress_flush_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_flush_code,
                (*this).SAVED_stress_flush_code,
            );
        }
        if (*this).SAVED_trace_flush_code != (*v8_flags.p()).trace_flush_code.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_flush_code,
                (*this).SAVED_trace_flush_code,
            );
        }
        if (*this).SAVED_use_marking_progress_bar != (*v8_flags.p()).use_marking_progress_bar.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).use_marking_progress_bar,
                (*this).SAVED_use_marking_progress_bar,
            );
        }
        if (*this).SAVED_fixed_margin_for_input_handling != (*v8_flags.p()).fixed_margin_for_input_handling.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).fixed_margin_for_input_handling,
                (*this).SAVED_fixed_margin_for_input_handling,
            );
        }
        if (*this).SAVED_optimize_for_input_handling != (*v8_flags.p()).optimize_for_input_handling.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).optimize_for_input_handling,
                (*this).SAVED_optimize_for_input_handling,
            );
        }
        if (*this).SAVED_stress_per_context_marking_worklist
            != (*v8_flags.p()).stress_per_context_marking_worklist.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_per_context_marking_worklist,
                (*this).SAVED_stress_per_context_marking_worklist,
            );
        }
        if (*this).SAVED_stress_incremental_marking != (*v8_flags.p()).stress_incremental_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_incremental_marking,
                (*this).SAVED_stress_incremental_marking,
            );
        }
        if (*this).SAVED_memory_pool != (*v8_flags.p()).memory_pool.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).memory_pool, (*this).SAVED_memory_pool);
        }
        if (*this).SAVED_memory_pool_share_memory_on_teardown
            != (*v8_flags.p()).memory_pool_share_memory_on_teardown.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).memory_pool_share_memory_on_teardown,
                (*this).SAVED_memory_pool_share_memory_on_teardown,
            );
        }
        if (*this).SAVED_memory_pool_release_on_malloc_failures
            != (*v8_flags.p()).memory_pool_release_on_malloc_failures.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).memory_pool_release_on_malloc_failures,
                (*this).SAVED_memory_pool_release_on_malloc_failures,
            );
        }
        if (*this).SAVED_memory_pool_timeout != (*v8_flags.p()).memory_pool_timeout.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).memory_pool_timeout,
                (*this).SAVED_memory_pool_timeout,
            );
        }
        if (*this).SAVED_large_page_pool != (*v8_flags.p()).large_page_pool.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).large_page_pool, (*this).SAVED_large_page_pool);
        }
        if (*this).SAVED_max_large_page_pool_size != (*v8_flags.p()).max_large_page_pool_size.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).max_large_page_pool_size,
                (*this).SAVED_max_large_page_pool_size,
            );
        }
        if (*this).SAVED_managed_zone_memory != (*v8_flags.p()).managed_zone_memory.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).managed_zone_memory,
                (*this).SAVED_managed_zone_memory,
            );
        }
        if (*this).SAVED_managed_zone_memory_for_isolate_independent_memory
            != (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory,
                (*this).SAVED_managed_zone_memory_for_isolate_independent_memory,
            );
        }
        if (*this).SAVED_fuzzer_gc_analysis != (*v8_flags.p()).fuzzer_gc_analysis.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).fuzzer_gc_analysis,
                (*this).SAVED_fuzzer_gc_analysis,
            );
        }
        if (*this).SAVED_stress_marking != (*v8_flags.p()).stress_marking.value() {
            FlagValue::<u32>::Overwrite_u32(&raw mut (*v8_flags.p()).stress_marking, (*this).SAVED_stress_marking);
        }
        if (*this).SAVED_stress_scavenge != (*v8_flags.p()).stress_scavenge.value() {
            FlagValue::<u32>::Overwrite_u32(&raw mut (*v8_flags.p()).stress_scavenge, (*this).SAVED_stress_scavenge);
        }
        if (*this).SAVED_reclaim_unmodified_wrappers != (*v8_flags.p()).reclaim_unmodified_wrappers.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).reclaim_unmodified_wrappers,
                (*this).SAVED_reclaim_unmodified_wrappers,
            );
        }
        if (*this).SAVED_parallel_reclaim_unmodified_wrappers
            != (*v8_flags.p()).parallel_reclaim_unmodified_wrappers.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_reclaim_unmodified_wrappers,
                (*this).SAVED_parallel_reclaim_unmodified_wrappers,
            );
        }
        if (*this).SAVED_concurrent_marking_high_priority_threads
            != (*v8_flags.p()).concurrent_marking_high_priority_threads.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_marking_high_priority_threads,
                (*this).SAVED_concurrent_marking_high_priority_threads,
            );
        }
        if (*this).SAVED_disable_abortjs != (*v8_flags.p()).disable_abortjs.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).disable_abortjs, (*this).SAVED_disable_abortjs);
        }
        if (*this).SAVED_randomize_all_allocations != (*v8_flags.p()).randomize_all_allocations.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).randomize_all_allocations,
                (*this).SAVED_randomize_all_allocations,
            );
        }
        if (*this).SAVED_manual_evacuation_candidates_selection
            != (*v8_flags.p()).manual_evacuation_candidates_selection.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).manual_evacuation_candidates_selection,
                (*this).SAVED_manual_evacuation_candidates_selection,
            );
        }
        if (*this).SAVED_clear_free_memory != (*v8_flags.p()).clear_free_memory.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).clear_free_memory,
                (*this).SAVED_clear_free_memory,
            );
        }
        if (*this).SAVED_idle_gc_on_context_disposal != (*v8_flags.p()).idle_gc_on_context_disposal.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).idle_gc_on_context_disposal,
                (*this).SAVED_idle_gc_on_context_disposal,
            );
        }
        if (*this).SAVED_trace_context_disposal != (*v8_flags.p()).trace_context_disposal.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_context_disposal,
                (*this).SAVED_trace_context_disposal,
            );
        }
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        if (*this).SAVED_cppheap_incremental_marking != (*v8_flags.p()).cppheap_incremental_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).cppheap_incremental_marking,
                (*this).SAVED_cppheap_incremental_marking,
            );
        }
        if (*this).SAVED_cppheap_concurrent_marking != (*v8_flags.p()).cppheap_concurrent_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).cppheap_concurrent_marking,
                (*this).SAVED_cppheap_concurrent_marking,
            );
        }
        if (*this).SAVED_memory_balancer != (*v8_flags.p()).memory_balancer.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).memory_balancer, (*this).SAVED_memory_balancer);
        }
        if (*this).SAVED_memory_balancer_c_value != (*v8_flags.p()).memory_balancer_c_value.value() {
            FlagValue::<f64>::Overwrite(
                &raw mut (*v8_flags.p()).memory_balancer_c_value,
                (*this).SAVED_memory_balancer_c_value,
            );
        }
        if (*this).SAVED_trace_memory_balancer != (*v8_flags.p()).trace_memory_balancer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_memory_balancer,
                (*this).SAVED_trace_memory_balancer,
            );
        }
        if (*this).SAVED_enable_sse3 != (*v8_flags.p()).enable_sse3.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_sse3, (*this).SAVED_enable_sse3);
        }
        if (*this).SAVED_enable_ssse3 != (*v8_flags.p()).enable_ssse3.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_ssse3, (*this).SAVED_enable_ssse3);
        }
        if (*this).SAVED_enable_sse4_1 != (*v8_flags.p()).enable_sse4_1.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_sse4_1, (*this).SAVED_enable_sse4_1);
        }
        if (*this).SAVED_enable_sse4_2 != (*v8_flags.p()).enable_sse4_2.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_sse4_2, (*this).SAVED_enable_sse4_2);
        }
        if (*this).SAVED_enable_sahf != (*v8_flags.p()).enable_sahf.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_sahf, (*this).SAVED_enable_sahf);
        }
        if (*this).SAVED_enable_avx != (*v8_flags.p()).enable_avx.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_avx, (*this).SAVED_enable_avx);
        }
        if (*this).SAVED_enable_avx2 != (*v8_flags.p()).enable_avx2.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_avx2, (*this).SAVED_enable_avx2);
        }
        if (*this).SAVED_enable_avx_vnni != (*v8_flags.p()).enable_avx_vnni.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_avx_vnni, (*this).SAVED_enable_avx_vnni);
        }
        if (*this).SAVED_enable_avx_vnni_int8 != (*v8_flags.p()).enable_avx_vnni_int8.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_avx_vnni_int8,
                (*this).SAVED_enable_avx_vnni_int8,
            );
        }
        if (*this).SAVED_enable_fma3 != (*v8_flags.p()).enable_fma3.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_fma3, (*this).SAVED_enable_fma3);
        }
        if (*this).SAVED_enable_f16c != (*v8_flags.p()).enable_f16c.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_f16c, (*this).SAVED_enable_f16c);
        }
        if (*this).SAVED_enable_bmi1 != (*v8_flags.p()).enable_bmi1.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_bmi1, (*this).SAVED_enable_bmi1);
        }
        if (*this).SAVED_enable_bmi2 != (*v8_flags.p()).enable_bmi2.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_bmi2, (*this).SAVED_enable_bmi2);
        }
        if (*this).SAVED_enable_lzcnt != (*v8_flags.p()).enable_lzcnt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_lzcnt, (*this).SAVED_enable_lzcnt);
        }
        if (*this).SAVED_enable_popcnt != (*v8_flags.p()).enable_popcnt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).enable_popcnt, (*this).SAVED_enable_popcnt);
        }
        if (*this).SAVED_arm_arch != (*v8_flags.p()).arm_arch.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).arm_arch, (*this).SAVED_arm_arch);
        }
        if (*this).SAVED_force_long_branches != (*v8_flags.p()).force_long_branches.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).force_long_branches,
                (*this).SAVED_force_long_branches,
            );
        }
        if (*this).SAVED_mcpu != (*v8_flags.p()).mcpu.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).mcpu, (*this).SAVED_mcpu);
        }
        if (*this).SAVED_partial_constant_pool != (*v8_flags.p()).partial_constant_pool.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).partial_constant_pool,
                (*this).SAVED_partial_constant_pool,
            );
        }
        if (*this).SAVED_sim_arm64_optional_features != (*v8_flags.p()).sim_arm64_optional_features.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).sim_arm64_optional_features,
                (*this).SAVED_sim_arm64_optional_features,
            );
        }
        if (*this).SAVED_sim_arm64_tbi != (*v8_flags.p()).sim_arm64_tbi.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).sim_arm64_tbi, (*this).SAVED_sim_arm64_tbi);
        }
        if (*this).SAVED_intel_jcc_erratum_mitigation != (*v8_flags.p()).intel_jcc_erratum_mitigation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).intel_jcc_erratum_mitigation,
                (*this).SAVED_intel_jcc_erratum_mitigation,
            );
        }
        // Controlling source positions for Torque/CSA code.
        if (*this).SAVED_enable_source_at_csa_bind != (*v8_flags.p()).enable_source_at_csa_bind.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_source_at_csa_bind,
                (*this).SAVED_enable_source_at_csa_bind,
            );
        }
        // Deprecated ARM flags (replaced by arm_arch).
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_armv7,
            &(*v8_flags.p()).enable_armv7.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_armv7,
                (*this).SAVED_enable_armv7,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_vfp3,
            &(*v8_flags.p()).enable_vfp3.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_vfp3,
                (*this).SAVED_enable_vfp3,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_32dregs,
            &(*v8_flags.p()).enable_32dregs.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_32dregs,
                (*this).SAVED_enable_32dregs,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_neon,
            &(*v8_flags.p()).enable_neon.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_neon,
                (*this).SAVED_enable_neon,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_sudiv,
            &(*v8_flags.p()).enable_sudiv.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_sudiv,
                (*this).SAVED_enable_sudiv,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_enable_armv8,
            &(*v8_flags.p()).enable_armv8.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).enable_armv8,
                (*this).SAVED_enable_armv8,
            );
        }
        // regexp-macro-assembler-*.cc
        if (*this).SAVED_enable_regexp_unaligned_accesses != (*v8_flags.p()).enable_regexp_unaligned_accesses.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_regexp_unaligned_accesses,
                (*this).SAVED_enable_regexp_unaligned_accesses,
            );
        }
        // api.cc
        if (*this).SAVED_script_streaming != (*v8_flags.p()).script_streaming.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).script_streaming,
                (*this).SAVED_script_streaming,
            );
        }
        if (*this).SAVED_stress_background_compile != (*v8_flags.p()).stress_background_compile.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stress_background_compile,
                (*this).SAVED_stress_background_compile,
            );
        }
        if (*this).SAVED_concurrent_cache_deserialization != (*v8_flags.p()).concurrent_cache_deserialization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_cache_deserialization,
                (*this).SAVED_concurrent_cache_deserialization,
            );
        }
        if (*this).SAVED_merge_background_deserialized_script_with_compilation_cache
            != (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
                (*this).SAVED_merge_background_deserialized_script_with_compilation_cache,
            );
        }
        if (*this).SAVED_verify_code_merge != (*v8_flags.p()).verify_code_merge.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_code_merge,
                (*this).SAVED_verify_code_merge,
            );
        }
        // bootstrapper.cc
        if (*this).SAVED_expose_gc != (*v8_flags.p()).expose_gc.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).expose_gc, (*this).SAVED_expose_gc);
        }
        if (*this).SAVED_expose_gc_as != (*v8_flags.p()).expose_gc_as.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).expose_gc_as, (*this).SAVED_expose_gc_as);
        }
        if (*this).SAVED_expose_externalize_string != (*v8_flags.p()).expose_externalize_string.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).expose_externalize_string,
                (*this).SAVED_expose_externalize_string,
            );
        }
        if (*this).SAVED_expose_statistics != (*v8_flags.p()).expose_statistics.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).expose_statistics,
                (*this).SAVED_expose_statistics,
            );
        }
        if (*this).SAVED_expose_trigger_failure != (*v8_flags.p()).expose_trigger_failure.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).expose_trigger_failure,
                (*this).SAVED_expose_trigger_failure,
            );
        }
        if (*this).SAVED_stack_trace_limit != (*v8_flags.p()).stack_trace_limit.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).stack_trace_limit,
                (*this).SAVED_stack_trace_limit,
            );
        }
        if (*this).SAVED_builtins_in_stack_traces != (*v8_flags.p()).builtins_in_stack_traces.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).builtins_in_stack_traces,
                (*this).SAVED_builtins_in_stack_traces,
            );
        }
        if (*this).SAVED_experimental_stack_trace_frames != (*v8_flags.p()).experimental_stack_trace_frames.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_stack_trace_frames,
                (*this).SAVED_experimental_stack_trace_frames,
            );
        }
        if (*this).SAVED_disallow_code_generation_from_strings
            != (*v8_flags.p()).disallow_code_generation_from_strings.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).disallow_code_generation_from_strings,
                (*this).SAVED_disallow_code_generation_from_strings,
            );
        }
        if (*this).SAVED_expose_async_hooks != (*v8_flags.p()).expose_async_hooks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).expose_async_hooks,
                (*this).SAVED_expose_async_hooks,
            );
        }
        if (*this).SAVED_expose_cputracemark_as != (*v8_flags.p()).expose_cputracemark_as.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).expose_cputracemark_as,
                (*this).SAVED_expose_cputracemark_as,
            );
        }
        if (*this).SAVED_experimental_report_exceptions_from_callbacks
            != (*v8_flags.p()).experimental_report_exceptions_from_callbacks.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_report_exceptions_from_callbacks,
                (*this).SAVED_experimental_report_exceptions_from_callbacks,
            );
        }
        // builtins.cc
        if (*this).SAVED_allow_unsafe_function_constructor != (*v8_flags.p()).allow_unsafe_function_constructor.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).allow_unsafe_function_constructor,
                (*this).SAVED_allow_unsafe_function_constructor,
            );
        }
        if (*this).SAVED_force_slow_path != (*v8_flags.p()).force_slow_path.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).force_slow_path, (*this).SAVED_force_slow_path);
        }
        if (*this).SAVED_test_small_max_function_context_stub_size
            != (*v8_flags.p()).test_small_max_function_context_stub_size.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).test_small_max_function_context_stub_size,
                (*this).SAVED_test_small_max_function_context_stub_size,
            );
        }
        if (*this).SAVED_fast_api_indexof != (*v8_flags.p()).fast_api_indexof.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).fast_api_indexof,
                (*this).SAVED_fast_api_indexof,
            );
        }
        if (*this).SAVED_fast_api_iterable_to_list != (*v8_flags.p()).fast_api_iterable_to_list.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).fast_api_iterable_to_list,
                (*this).SAVED_fast_api_iterable_to_list,
            );
        }
        if (*this).SAVED_inline_new != (*v8_flags.p()).inline_new.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).inline_new, (*this).SAVED_inline_new);
        }
        // bytecode-generator.cc
        if (*this).SAVED_switch_table_spread_threshold != (*v8_flags.p()).switch_table_spread_threshold.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).switch_table_spread_threshold,
                (*this).SAVED_switch_table_spread_threshold,
            );
        }
        if (*this).SAVED_switch_table_min_cases != (*v8_flags.p()).switch_table_min_cases.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).switch_table_min_cases,
                (*this).SAVED_switch_table_min_cases,
            );
        }
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        if (*this).SAVED_stress_lazy_compilation != (*v8_flags.p()).stress_lazy_compilation.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).stress_lazy_compilation,
                (*this).SAVED_stress_lazy_compilation,
            );
        }
        // codegen-ia32.cc / codegen-arm.cc
        if (*this).SAVED_trace != (*v8_flags.p()).trace.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace, (*this).SAVED_trace);
        }
        // codegen.cc
        if (*this).SAVED_lazy != (*v8_flags.p()).lazy.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).lazy, (*this).SAVED_lazy);
        }
        if (*this).SAVED_lazy_eval != (*v8_flags.p()).lazy_eval.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).lazy_eval, (*this).SAVED_lazy_eval);
        }
        if (*this).SAVED_lazy_streaming != (*v8_flags.p()).lazy_streaming.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).lazy_streaming, (*this).SAVED_lazy_streaming);
        }
        if (*this).SAVED_max_lazy != (*v8_flags.p()).max_lazy.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).max_lazy, (*this).SAVED_max_lazy);
        }
        if (*this).SAVED_compile_hints_magic != (*v8_flags.p()).compile_hints_magic.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compile_hints_magic,
                (*this).SAVED_compile_hints_magic,
            );
        }
        if (*this).SAVED_trace_opt != (*v8_flags.p()).trace_opt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_opt, (*this).SAVED_trace_opt);
        }
        if (*this).SAVED_trace_opt_status != (*v8_flags.p()).trace_opt_status.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_opt_status,
                (*this).SAVED_trace_opt_status,
            );
        }
        if (*this).SAVED_trace_opt_verbose != (*v8_flags.p()).trace_opt_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_opt_verbose,
                (*this).SAVED_trace_opt_verbose,
            );
        }
        if (*this).SAVED_trace_opt_stats != (*v8_flags.p()).trace_opt_stats.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_opt_stats, (*this).SAVED_trace_opt_stats);
        }
        if (*this).SAVED_trace_deopt != (*v8_flags.p()).trace_deopt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_deopt, (*this).SAVED_trace_deopt);
        }
        if (*this).SAVED_log_deopt != (*v8_flags.p()).log_deopt.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_deopt, (*this).SAVED_log_deopt);
        }
        if (*this).SAVED_trace_deopt_verbose != (*v8_flags.p()).trace_deopt_verbose.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_deopt_verbose,
                (*this).SAVED_trace_deopt_verbose,
            );
        }
        if (*this).SAVED_trace_file_names != (*v8_flags.p()).trace_file_names.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_file_names,
                (*this).SAVED_trace_file_names,
            );
        }
        if (*this).SAVED_always_osr != (*v8_flags.p()).always_osr.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).always_osr, (*this).SAVED_always_osr);
        }
        if (*this).SAVED_trace_serializer != (*v8_flags.p()).trace_serializer.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_serializer,
                (*this).SAVED_trace_serializer,
            );
        }
        // Dumpling flags end.
        // compilation-cache.cc
        if (*this).SAVED_compilation_cache != (*v8_flags.p()).compilation_cache.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).compilation_cache,
                (*this).SAVED_compilation_cache,
            );
        }
        if (*this).SAVED_cache_prototype_transitions != (*v8_flags.p()).cache_prototype_transitions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).cache_prototype_transitions,
                (*this).SAVED_cache_prototype_transitions,
            );
        }
        // lazy-compile-dispatcher.cc
        if (*this).SAVED_lazy_compile_dispatcher != (*v8_flags.p()).lazy_compile_dispatcher.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).lazy_compile_dispatcher,
                (*this).SAVED_lazy_compile_dispatcher,
            );
        }
        if (*this).SAVED_lazy_compile_dispatcher_max_threads
            != (*v8_flags.p()).lazy_compile_dispatcher_max_threads.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).lazy_compile_dispatcher_max_threads,
                (*this).SAVED_lazy_compile_dispatcher_max_threads,
            );
        }
        if (*this).SAVED_trace_compiler_dispatcher != (*v8_flags.p()).trace_compiler_dispatcher.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_compiler_dispatcher,
                (*this).SAVED_trace_compiler_dispatcher,
            );
        }
        if (*this).SAVED_parallel_compile_tasks_for_eager_toplevel
            != (*v8_flags.p()).parallel_compile_tasks_for_eager_toplevel.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_compile_tasks_for_eager_toplevel,
                (*this).SAVED_parallel_compile_tasks_for_eager_toplevel,
            );
        }
        if (*this).SAVED_parallel_compile_tasks_for_lazy != (*v8_flags.p()).parallel_compile_tasks_for_lazy.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_compile_tasks_for_lazy,
                (*this).SAVED_parallel_compile_tasks_for_lazy,
            );
        }
        // cpu-profiler.cc
        if (*this).SAVED_cpu_profiler_sampling_interval != (*v8_flags.p()).cpu_profiler_sampling_interval.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).cpu_profiler_sampling_interval,
                (*this).SAVED_cpu_profiler_sampling_interval,
            );
        }
        // debugger
        if (*this).SAVED_simulator_debugger != (*v8_flags.p()).simulator_debugger.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).simulator_debugger,
                (*this).SAVED_simulator_debugger,
            );
        }
        if (*this).SAVED_trace_side_effect_free_debug_evaluate
            != (*v8_flags.p()).trace_side_effect_free_debug_evaluate.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_side_effect_free_debug_evaluate,
                (*this).SAVED_trace_side_effect_free_debug_evaluate,
            );
        }
        if (*this).SAVED_hard_abort != (*v8_flags.p()).hard_abort.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).hard_abort, (*this).SAVED_hard_abort);
        }
        // disassembler
        if (*this).SAVED_log_colour != (*v8_flags.p()).log_colour.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_colour, (*this).SAVED_log_colour);
        }
        // inspector
        if (*this).SAVED_expose_inspector_scripts != (*v8_flags.p()).expose_inspector_scripts.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).expose_inspector_scripts,
                (*this).SAVED_expose_inspector_scripts,
            );
        }
        // execution.cc
        //
        // Note: the value of this flag may not match what is actually available. In
        // particular, on MacOS, so-called "secondary threads" only get 512kB by
        // default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
        // Blink's V8Initializer::InitializeWorker function for a place where custom
        // thread stack sizes are configured.
        //
        // In other words, be careful about using this process-wide flag.
        if (*this).SAVED_stack_size != (*v8_flags.p()).stack_size.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).stack_size, (*this).SAVED_stack_size);
        }
        // frames.cc
        if (*this).SAVED_max_stack_trace_source_length != (*v8_flags.p()).max_stack_trace_source_length.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_stack_trace_source_length,
                (*this).SAVED_max_stack_trace_source_length,
            );
        }
        // execution.cc, messages.cc
        if (*this).SAVED_clear_exceptions_on_js_entry != (*v8_flags.p()).clear_exceptions_on_js_entry.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).clear_exceptions_on_js_entry,
                (*this).SAVED_clear_exceptions_on_js_entry,
            );
        }
        if (*this).SAVED_use_original_message_for_stack_trace
            != (*v8_flags.p()).use_original_message_for_stack_trace.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).use_original_message_for_stack_trace,
                (*this).SAVED_use_original_message_for_stack_trace,
            );
        }
        // counters.cc
        if (*this).SAVED_histogram_interval != (*v8_flags.p()).histogram_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).histogram_interval,
                (*this).SAVED_histogram_interval,
            );
        }
        // heap-snapshot-generator.cc
        if (*this).SAVED_heap_profiler_trace_objects != (*v8_flags.p()).heap_profiler_trace_objects.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).heap_profiler_trace_objects,
                (*this).SAVED_heap_profiler_trace_objects,
            );
        }
        if (*this).SAVED_heap_profiler_use_embedder_graph != (*v8_flags.p()).heap_profiler_use_embedder_graph.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph,
                (*this).SAVED_heap_profiler_use_embedder_graph,
            );
        }
        if (*this).SAVED_heap_snapshot_on_oom != (*v8_flags.p()).heap_snapshot_on_oom.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).heap_snapshot_on_oom,
                (*this).SAVED_heap_snapshot_on_oom,
            );
        }
        if (*this).SAVED_heap_snapshot_path != (*v8_flags.p()).heap_snapshot_path.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).heap_snapshot_path,
                (*this).SAVED_heap_snapshot_path,
            );
        }
        if (*this).SAVED_heap_snapshot_on_gc != (*v8_flags.p()).heap_snapshot_on_gc.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).heap_snapshot_on_gc,
                (*this).SAVED_heap_snapshot_on_gc,
            );
        }
        if (*this).SAVED_heap_snapshot_string_limit != (*v8_flags.p()).heap_snapshot_string_limit.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).heap_snapshot_string_limit,
                (*this).SAVED_heap_snapshot_string_limit,
            );
        }
        if (*this).SAVED_profile_heap_snapshot != (*v8_flags.p()).profile_heap_snapshot.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).profile_heap_snapshot,
                (*this).SAVED_profile_heap_snapshot,
            );
        }
        // sampling-heap-profiler.cc
        if (*this).SAVED_sampling_heap_profiler_suppress_randomness
            != (*v8_flags.p()).sampling_heap_profiler_suppress_randomness.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness,
                (*this).SAVED_sampling_heap_profiler_suppress_randomness,
            );
        }
        // ic.cc
        if (*this).SAVED_log_ic != (*v8_flags.p()).log_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_ic, (*this).SAVED_log_ic);
        }
        if (*this).SAVED_max_valid_polymorphic_map_count != (*v8_flags.p()).max_valid_polymorphic_map_count.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).max_valid_polymorphic_map_count,
                (*this).SAVED_max_valid_polymorphic_map_count,
            );
        }
        if (*this).SAVED_clone_object_sidestep_transitions != (*v8_flags.p()).clone_object_sidestep_transitions.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).clone_object_sidestep_transitions,
                (*this).SAVED_clone_object_sidestep_transitions,
            );
        }
        // map-inl.h
        if (*this).SAVED_fast_properties_soft_limit != (*v8_flags.p()).fast_properties_soft_limit.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).fast_properties_soft_limit,
                (*this).SAVED_fast_properties_soft_limit,
            );
        }
        if (*this).SAVED_native_code_counters != (*v8_flags.p()).native_code_counters.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).native_code_counters,
                (*this).SAVED_native_code_counters,
            );
        }
        if (*this).SAVED_super_ic != (*v8_flags.p()).super_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).super_ic, (*this).SAVED_super_ic);
        }
        if (*this).SAVED_mega_dom_ic != (*v8_flags.p()).mega_dom_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).mega_dom_ic, (*this).SAVED_mega_dom_ic);
        }
        if (*this).SAVED_homomorphic_ic_count != (*v8_flags.p()).homomorphic_ic_count.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).homomorphic_ic_count,
                (*this).SAVED_homomorphic_ic_count,
            );
        }
        // objects.cc
        if (*this).SAVED_trace_prototype_users != (*v8_flags.p()).trace_prototype_users.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_prototype_users,
                (*this).SAVED_trace_prototype_users,
            );
        }
        if (*this).SAVED_trace_for_in_enumerate != (*v8_flags.p()).trace_for_in_enumerate.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_for_in_enumerate,
                (*this).SAVED_trace_for_in_enumerate,
            );
        }
        if (*this).SAVED_log_maps != (*v8_flags.p()).log_maps.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_maps, (*this).SAVED_log_maps);
        }
        if (*this).SAVED_log_maps_details != (*v8_flags.p()).log_maps_details.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_maps_details,
                (*this).SAVED_log_maps_details,
            );
        }
        // parser.cc
        if (*this).SAVED_allow_natives_syntax != (*v8_flags.p()).allow_natives_syntax.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).allow_natives_syntax,
                (*this).SAVED_allow_natives_syntax,
            );
        }
        if (*this).SAVED_allow_natives_for_differential_fuzzing
            != (*v8_flags.p()).allow_natives_for_differential_fuzzing.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).allow_natives_for_differential_fuzzing,
                (*this).SAVED_allow_natives_for_differential_fuzzing,
            );
        }
        if (*this).SAVED_parse_only != (*v8_flags.p()).parse_only.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).parse_only, (*this).SAVED_parse_only);
        }
        // isolate.cc
        if (*this).SAVED_async_stack_traces != (*v8_flags.p()).async_stack_traces.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).async_stack_traces,
                (*this).SAVED_async_stack_traces,
            );
        }
        if (*this).SAVED_stack_trace_on_illegal != (*v8_flags.p()).stack_trace_on_illegal.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).stack_trace_on_illegal,
                (*this).SAVED_stack_trace_on_illegal,
            );
        }
        if (*this).SAVED_abort_on_uncaught_exception != (*v8_flags.p()).abort_on_uncaught_exception.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).abort_on_uncaught_exception,
                (*this).SAVED_abort_on_uncaught_exception,
            );
        }
        if (*this).SAVED_correctness_fuzzer_suppressions != (*v8_flags.p()).correctness_fuzzer_suppressions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).correctness_fuzzer_suppressions,
                (*this).SAVED_correctness_fuzzer_suppressions,
            );
        }
        if (*this).SAVED_correctness_fuzzer_cross_arch_suppressions
            != (*v8_flags.p()).correctness_fuzzer_cross_arch_suppressions.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).correctness_fuzzer_cross_arch_suppressions,
                (*this).SAVED_correctness_fuzzer_cross_arch_suppressions,
            );
        }
        if (*this).SAVED_rehash_snapshot != (*v8_flags.p()).rehash_snapshot.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).rehash_snapshot, (*this).SAVED_rehash_snapshot);
        }
        if (*this).SAVED_hash_seed != (*v8_flags.p()).hash_seed.value() {
            FlagValue::<usize>::Overwrite_usize(&raw mut (*v8_flags.p()).hash_seed, (*this).SAVED_hash_seed);
        }
        if (*this).SAVED_random_seed != (*v8_flags.p()).random_seed.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).random_seed, (*this).SAVED_random_seed);
        }
        if (*this).SAVED_fuzzer_random_seed != (*v8_flags.p()).fuzzer_random_seed.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).fuzzer_random_seed,
                (*this).SAVED_fuzzer_random_seed,
            );
        }
        if (*this).SAVED_hashes_collide != (*v8_flags.p()).hashes_collide.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).hashes_collide, (*this).SAVED_hashes_collide);
        }
        if (*this).SAVED_trace_rail != (*v8_flags.p()).trace_rail.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).trace_rail, (*this).SAVED_trace_rail);
        }
        if (*this).SAVED_print_all_exceptions != (*v8_flags.p()).print_all_exceptions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_all_exceptions,
                (*this).SAVED_print_all_exceptions,
            );
        }
        if (*this).SAVED_adjust_os_scheduling_parameters != (*v8_flags.p()).adjust_os_scheduling_parameters.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).adjust_os_scheduling_parameters,
                (*this).SAVED_adjust_os_scheduling_parameters,
            );
        }
        if (*this).SAVED_experimental_flush_embedded_blob_icache
            != (*v8_flags.p()).experimental_flush_embedded_blob_icache.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_flush_embedded_blob_icache,
                (*this).SAVED_experimental_flush_embedded_blob_icache,
            );
        }
        // Flags for short builtin calls feature

        if (*this).SAVED_short_builtin_calls != (*v8_flags.p()).short_builtin_calls.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).short_builtin_calls,
                (*this).SAVED_short_builtin_calls,
            );
        }
        if (*this).SAVED_trace_code_range_allocation != (*v8_flags.p()).trace_code_range_allocation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_code_range_allocation,
                (*this).SAVED_trace_code_range_allocation,
            );
        }
        if (*this).SAVED_better_code_range_allocation != (*v8_flags.p()).better_code_range_allocation.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).better_code_range_allocation,
                (*this).SAVED_better_code_range_allocation,
            );
        }
        if (*this).SAVED_abort_on_far_code_range != (*v8_flags.p()).abort_on_far_code_range.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).abort_on_far_code_range,
                (*this).SAVED_abort_on_far_code_range,
            );
        }
        // runtime.cc
        if (*this).SAVED_runtime_call_stats != (*v8_flags.p()).runtime_call_stats.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).runtime_call_stats,
                (*this).SAVED_runtime_call_stats,
            );
        }
        if (*this).SAVED_rcs != (*v8_flags.p()).rcs.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).rcs, (*this).SAVED_rcs);
        }
        if (*this).SAVED_rcs_cpu_time != (*v8_flags.p()).rcs_cpu_time.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).rcs_cpu_time, (*this).SAVED_rcs_cpu_time);
        }
        // snapshot-common.cc
        if (*this).SAVED_verify_snapshot_checksum != (*v8_flags.p()).verify_snapshot_checksum.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_snapshot_checksum,
                (*this).SAVED_verify_snapshot_checksum,
            );
        }
        if (*this).SAVED_profile_deserialization != (*v8_flags.p()).profile_deserialization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).profile_deserialization,
                (*this).SAVED_profile_deserialization,
            );
        }
        if (*this).SAVED_trace_deserialization != (*v8_flags.p()).trace_deserialization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_deserialization,
                (*this).SAVED_trace_deserialization,
            );
        }
        if (*this).SAVED_serialization_statistics != (*v8_flags.p()).serialization_statistics.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).serialization_statistics,
                (*this).SAVED_serialization_statistics,
            );
        }
        // Regexp
        if (*this).SAVED_regexp_optimization != (*v8_flags.p()).regexp_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_optimization,
                (*this).SAVED_regexp_optimization,
            );
        }
        if (*this).SAVED_regexp_atomic_loop != (*v8_flags.p()).regexp_atomic_loop.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_atomic_loop,
                (*this).SAVED_regexp_atomic_loop,
            );
        }
        if (*this).SAVED_regexp_unroll != (*v8_flags.p()).regexp_unroll.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).regexp_unroll, (*this).SAVED_regexp_unroll);
        }
        if (*this).SAVED_regexp_masked_dispatch != (*v8_flags.p()).regexp_masked_dispatch.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_masked_dispatch,
                (*this).SAVED_regexp_masked_dispatch,
            );
        }
        if (*this).SAVED_regexp_quick_check != (*v8_flags.p()).regexp_quick_check.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_quick_check,
                (*this).SAVED_regexp_quick_check,
            );
        }
        if (*this).SAVED_regexp_interpret_all != (*v8_flags.p()).regexp_interpret_all.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_interpret_all,
                (*this).SAVED_regexp_interpret_all,
            );
        }
        // The regexp engine runs in one of three modes. The default is single-tier:
        // compile directly to native code on first use, expressed as tier-up with a
        // zero-tick threshold so that regexp_tier_up_ticks stays a usable knob. A
        // nonzero tick count selects the two-tier pipeline (interpret, then compile);
        // regexp_interpret_all never compiles to native code (and is implied by
        // jitless).
        //
        // regexp_jit_all is an explicit alias for the single-tier default. Its
        // implications are strong on purpose: layering a second, conflicting mode on
        // top of it (e.g. --regexp-jit-all --regexp-interpret-all) is then a flag
        // contradiction rather than silently resolving to one of them.
        if (*this).SAVED_regexp_tier_up != (*v8_flags.p()).regexp_tier_up.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).regexp_tier_up, (*this).SAVED_regexp_tier_up);
        }
        if (*this).SAVED_regexp_tier_up_ticks != (*v8_flags.p()).regexp_tier_up_ticks.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).regexp_tier_up_ticks,
                (*this).SAVED_regexp_tier_up_ticks,
            );
        }
        if (*this).SAVED_regexp_jit_all != (*v8_flags.p()).regexp_jit_all.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).regexp_jit_all, (*this).SAVED_regexp_jit_all);
        }
        // clang-format on
        if (*this).SAVED_regexp_peephole_optimization != (*v8_flags.p()).regexp_peephole_optimization.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_peephole_optimization,
                (*this).SAVED_regexp_peephole_optimization,
            );
        }
        if (*this).SAVED_regexp_results_cache != (*v8_flags.p()).regexp_results_cache.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_results_cache,
                (*this).SAVED_regexp_results_cache,
            );
        }
        if (*this).SAVED_regexp_assemble_from_bytecode != (*v8_flags.p()).regexp_assemble_from_bytecode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_assemble_from_bytecode,
                (*this).SAVED_regexp_assemble_from_bytecode,
            );
        }
        if (*this).SAVED_regexp_simd_in_rc != (*v8_flags.p()).regexp_simd_in_rc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).regexp_simd_in_rc,
                (*this).SAVED_regexp_simd_in_rc,
            );
        }
        if (*this).SAVED_enable_experimental_regexp_engine != (*v8_flags.p()).enable_experimental_regexp_engine.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_experimental_regexp_engine,
                (*this).SAVED_enable_experimental_regexp_engine,
            );
        }
        if (*this).SAVED_default_to_experimental_regexp_engine
            != (*v8_flags.p()).default_to_experimental_regexp_engine.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).default_to_experimental_regexp_engine,
                (*this).SAVED_default_to_experimental_regexp_engine,
            );
        }
        if (*this).SAVED_experimental_regexp_engine_capture_group_opt
            != (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).experimental_regexp_engine_capture_group_opt,
                (*this).SAVED_experimental_regexp_engine_capture_group_opt,
            );
        }
        if (*this).SAVED_experimental_regexp_engine_capture_group_opt_max_memory_usage
            != (*v8_flags.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage.value()
        {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage,
                (*this).SAVED_experimental_regexp_engine_capture_group_opt_max_memory_usage,
            );
        }
        if (*this).SAVED_trace_experimental_regexp_engine != (*v8_flags.p()).trace_experimental_regexp_engine.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_experimental_regexp_engine,
                (*this).SAVED_trace_experimental_regexp_engine,
            );
        }
        if (*this).SAVED_enable_experimental_regexp_engine_on_excessive_backtracks
            != (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
                (*this).SAVED_enable_experimental_regexp_engine_on_excessive_backtracks,
            );
        }
        if (*this).SAVED_regexp_backtracks_before_fallback != (*v8_flags.p()).regexp_backtracks_before_fallback.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).regexp_backtracks_before_fallback,
                (*this).SAVED_regexp_backtracks_before_fallback,
            );
        }
        if (*this).SAVED_regexp_simd != (*v8_flags.p()).regexp_simd.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).regexp_simd, (*this).SAVED_regexp_simd);
        }
        if (*this).SAVED_trace_read_only_promotion != (*v8_flags.p()).trace_read_only_promotion.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_read_only_promotion,
                (*this).SAVED_trace_read_only_promotion,
            );
        }
        if (*this).SAVED_trace_read_only_promotion_verbose != (*v8_flags.p()).trace_read_only_promotion_verbose.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_read_only_promotion_verbose,
                (*this).SAVED_trace_read_only_promotion_verbose,
            );
        }
        // Testing flags for flag-definitions-unittest.cc
        if (*this).SAVED_testing_bool_flag != (*v8_flags.p()).testing_bool_flag.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).testing_bool_flag,
                (*this).SAVED_testing_bool_flag,
            );
        }
        if op_ne_bool_bool_0_optional_bool_ref(
            &raw const (*this).SAVED_testing_maybe_bool_flag,
            &(*v8_flags.p()).testing_maybe_bool_flag.value(),
        ) {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                &raw mut (*v8_flags.p()).testing_maybe_bool_flag,
                (*this).SAVED_testing_maybe_bool_flag,
            );
        }
        if (*this).SAVED_testing_int_flag != (*v8_flags.p()).testing_int_flag.value() {
            FlagValue::<i32>::Overwrite_i32(&raw mut (*v8_flags.p()).testing_int_flag, (*this).SAVED_testing_int_flag);
        }
        if (*this).SAVED_testing_float_flag != (*v8_flags.p()).testing_float_flag.value() {
            FlagValue::<f64>::Overwrite(&raw mut (*v8_flags.p()).testing_float_flag, (*this).SAVED_testing_float_flag);
        }
        if (*this).SAVED_testing_string_flag != (*v8_flags.p()).testing_string_flag.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).testing_string_flag,
                (*this).SAVED_testing_string_flag,
            );
        }
        if (*this).SAVED_testing_prng_seed != (*v8_flags.p()).testing_prng_seed.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).testing_prng_seed,
                (*this).SAVED_testing_prng_seed,
            );
        }
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        if (*this).SAVED_testing_bool_flag_A != (*v8_flags.p()).testing_bool_flag_A.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).testing_bool_flag_A,
                (*this).SAVED_testing_bool_flag_A,
            );
        }
        if (*this).SAVED_testing_bool_flag_B != (*v8_flags.p()).testing_bool_flag_B.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).testing_bool_flag_B,
                (*this).SAVED_testing_bool_flag_B,
            );
        }
        if (*this).SAVED_testing_bool_flag_C != (*v8_flags.p()).testing_bool_flag_C.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).testing_bool_flag_C,
                (*this).SAVED_testing_bool_flag_C,
            );
        }
        if (*this).SAVED_strict_termination_checks != (*v8_flags.p()).strict_termination_checks.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).strict_termination_checks,
                (*this).SAVED_strict_termination_checks,
            );
        }
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        if (*this).SAVED_fuzzing != (*v8_flags.p()).fuzzing.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).fuzzing, (*this).SAVED_fuzzing);
        }
        if (*this).SAVED_hole_fuzzing != (*v8_flags.p()).hole_fuzzing.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).hole_fuzzing, (*this).SAVED_hole_fuzzing);
        }
        if (*this).SAVED_sandbox_testing != (*v8_flags.p()).sandbox_testing.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).sandbox_testing, (*this).SAVED_sandbox_testing);
        }
        if (*this).SAVED_validate_generated_code_include_code
            != (*v8_flags.p()).validate_generated_code_include_code.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).validate_generated_code_include_code,
                (*this).SAVED_validate_generated_code_include_code,
            );
        }
        if (*this).SAVED_validate_generated_code_non_fatal != (*v8_flags.p()).validate_generated_code_non_fatal.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).validate_generated_code_non_fatal,
                (*this).SAVED_validate_generated_code_non_fatal,
            );
        }
        if (*this).SAVED_sandbox_trap_fuzzing != (*v8_flags.p()).sandbox_trap_fuzzing.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sandbox_trap_fuzzing,
                (*this).SAVED_sandbox_trap_fuzzing,
            );
        }
        if (*this).SAVED_verify_bytecode_light != (*v8_flags.p()).verify_bytecode_light.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_bytecode_light,
                (*this).SAVED_verify_bytecode_light,
            );
        }
        if (*this).SAVED_verify_bytecode_full != (*v8_flags.p()).verify_bytecode_full.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).verify_bytecode_full,
                (*this).SAVED_verify_bytecode_full,
            );
        }
        if (*this).SAVED_sandbox_prohibit_insecure_mode != (*v8_flags.p()).sandbox_prohibit_insecure_mode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).sandbox_prohibit_insecure_mode,
                (*this).SAVED_sandbox_prohibit_insecure_mode,
            );
        }
        if (*this).SAVED_freeze_flags_after_init != (*v8_flags.p()).freeze_flags_after_init.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).freeze_flags_after_init,
                (*this).SAVED_freeze_flags_after_init,
            );
        }
        // mksnapshot.cc
        if (*this).SAVED_embedded_src != (*v8_flags.p()).embedded_src.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).embedded_src, (*this).SAVED_embedded_src);
        }
        if (*this).SAVED_embedded_variant != (*v8_flags.p()).embedded_variant.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).embedded_variant,
                (*this).SAVED_embedded_variant,
            );
        }
        if (*this).SAVED_startup_src != (*v8_flags.p()).startup_src.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).startup_src, (*this).SAVED_startup_src);
        }
        if (*this).SAVED_startup_blob != (*v8_flags.p()).startup_blob.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).startup_blob, (*this).SAVED_startup_blob);
        }
        if (*this).SAVED_target_arch != (*v8_flags.p()).target_arch.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).target_arch, (*this).SAVED_target_arch);
        }
        if (*this).SAVED_target_os != (*v8_flags.p()).target_os.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).target_os, (*this).SAVED_target_os);
        }
        if (*this).SAVED_target_is_simulator != (*v8_flags.p()).target_is_simulator.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).target_is_simulator,
                (*this).SAVED_target_is_simulator,
            );
        }
        if (*this).SAVED_turbo_profiling_input != (*v8_flags.p()).turbo_profiling_input.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).turbo_profiling_input,
                (*this).SAVED_turbo_profiling_input,
            );
        }
        if (*this).SAVED_turbo_log_builtins_count_input != (*v8_flags.p()).turbo_log_builtins_count_input.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).turbo_log_builtins_count_input,
                (*this).SAVED_turbo_log_builtins_count_input,
            );
        }
        // On some platforms, the .text section only has execute permissions.
        if (*this).SAVED_text_is_readable != (*v8_flags.p()).text_is_readable.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).text_is_readable,
                (*this).SAVED_text_is_readable,
            );
        }
        //
        // Minor mark sweep collector flags.
        //
        if (*this).SAVED_trace_minor_ms_parallel_marking != (*v8_flags.p()).trace_minor_ms_parallel_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).trace_minor_ms_parallel_marking,
                (*this).SAVED_trace_minor_ms_parallel_marking,
            );
        }
        if (*this).SAVED_minor_ms != (*v8_flags.p()).minor_ms.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).minor_ms, (*this).SAVED_minor_ms);
        }
        if (*this).SAVED_concurrent_minor_ms_marking != (*v8_flags.p()).concurrent_minor_ms_marking.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).concurrent_minor_ms_marking,
                (*this).SAVED_concurrent_minor_ms_marking,
            );
        }
        if (*this).SAVED_minor_ms_min_new_space_capacity_for_concurrent_marking_mb
            != (*v8_flags.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb,
                (*this).SAVED_minor_ms_min_new_space_capacity_for_concurrent_marking_mb,
            );
        }
        if (*this).SAVED_minor_ms_concurrent_marking_trigger
            != (*v8_flags.p()).minor_ms_concurrent_marking_trigger.value()
        {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).minor_ms_concurrent_marking_trigger,
                (*this).SAVED_minor_ms_concurrent_marking_trigger,
            );
        }
        if (*this).SAVED_minor_ms_min_lab_size_kb != (*v8_flags.p()).minor_ms_min_lab_size_kb.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).minor_ms_min_lab_size_kb,
                (*this).SAVED_minor_ms_min_lab_size_kb,
            );
        }
        if (*this).SAVED_handle_weak_ref_weakly_in_minor_gc
            != (*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc,
                (*this).SAVED_handle_weak_ref_weakly_in_minor_gc,
            );
        }
        //
        // Dev shell flags
        //

        if (*this).SAVED_help != (*v8_flags.p()).help.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).help, (*this).SAVED_help);
        }
        if (*this).SAVED_print_flag_values != (*v8_flags.p()).print_flag_values.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_flag_values,
                (*this).SAVED_print_flag_values,
            );
        }
        if (*this).SAVED_print_feature_flags_json != (*v8_flags.p()).print_feature_flags_json.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_feature_flags_json,
                (*this).SAVED_print_feature_flags_json,
            );
        }
        // Slow histograms are also enabled via --dump-counters in d8.
        if (*this).SAVED_slow_histograms != (*v8_flags.p()).slow_histograms.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).slow_histograms, (*this).SAVED_slow_histograms);
        }
        if (*this).SAVED_use_external_strings != (*v8_flags.p()).use_external_strings.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).use_external_strings,
                (*this).SAVED_use_external_strings,
            );
        }
        if (*this).SAVED_map_counters != (*v8_flags.p()).map_counters.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).map_counters, (*this).SAVED_map_counters);
        }
        if (*this).SAVED_mock_arraybuffer_allocator != (*v8_flags.p()).mock_arraybuffer_allocator.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).mock_arraybuffer_allocator,
                (*this).SAVED_mock_arraybuffer_allocator,
            );
        }
        if (*this).SAVED_mock_arraybuffer_allocator_limit != (*v8_flags.p()).mock_arraybuffer_allocator_limit.value() {
            FlagValue::<usize>::Overwrite_usize(
                &raw mut (*v8_flags.p()).mock_arraybuffer_allocator_limit,
                (*this).SAVED_mock_arraybuffer_allocator_limit,
            );
        }
        if (*this).SAVED_multi_mapped_mock_allocator != (*v8_flags.p()).multi_mapped_mock_allocator.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).multi_mapped_mock_allocator,
                (*this).SAVED_multi_mapped_mock_allocator,
            );
        }
        //
        // Logging and profiling flags
        //
        // Logging flag dependencies are also set separately in
        // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
        // list in v8.cc to properly set v8_flags.log and automatically enable it with
        // --log-all.

        // log.cc
        if (*this).SAVED_logfile != (*v8_flags.p()).logfile.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).logfile, (*this).SAVED_logfile);
        }
        if (*this).SAVED_logfile_per_isolate != (*v8_flags.p()).logfile_per_isolate.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).logfile_per_isolate,
                (*this).SAVED_logfile_per_isolate,
            );
        }
        if (*this).SAVED_log != (*v8_flags.p()).log.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log, (*this).SAVED_log);
        }
        if (*this).SAVED_log_all != (*v8_flags.p()).log_all.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_all, (*this).SAVED_log_all);
        }
        if (*this).SAVED_log_internal_timer_events != (*v8_flags.p()).log_internal_timer_events.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_internal_timer_events,
                (*this).SAVED_log_internal_timer_events,
            );
        }
        if (*this).SAVED_log_timer_events != (*v8_flags.p()).log_timer_events.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_timer_events,
                (*this).SAVED_log_timer_events,
            );
        }
        if (*this).SAVED_log_source_code != (*v8_flags.p()).log_source_code.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_source_code, (*this).SAVED_log_source_code);
        }
        if (*this).SAVED_log_source_position != (*v8_flags.p()).log_source_position.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_source_position,
                (*this).SAVED_log_source_position,
            );
        }
        if (*this).SAVED_log_code != (*v8_flags.p()).log_code.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).log_code, (*this).SAVED_log_code);
        }
        if (*this).SAVED_log_feedback_vector != (*v8_flags.p()).log_feedback_vector.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_feedback_vector,
                (*this).SAVED_log_feedback_vector,
            );
        }
        if (*this).SAVED_log_code_disassemble != (*v8_flags.p()).log_code_disassemble.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_code_disassemble,
                (*this).SAVED_log_code_disassemble,
            );
        }
        if (*this).SAVED_log_function_events != (*v8_flags.p()).log_function_events.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).log_function_events,
                (*this).SAVED_log_function_events,
            );
        }
        if (*this).SAVED_detailed_line_info != (*v8_flags.p()).detailed_line_info.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).detailed_line_info,
                (*this).SAVED_detailed_line_info,
            );
        }
        if (*this).SAVED_prof_include_idle != (*v8_flags.p()).prof_include_idle.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).prof_include_idle,
                (*this).SAVED_prof_include_idle,
            );
        }
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        if (*this).SAVED_prof_sampling_interval != (*v8_flags.p()).prof_sampling_interval.value() {
            FlagValue::<i32>::Overwrite_i32(
                &raw mut (*v8_flags.p()).prof_sampling_interval,
                (*this).SAVED_prof_sampling_interval,
            );
        }
        if (*this).SAVED_prof_cpp != (*v8_flags.p()).prof_cpp.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).prof_cpp, (*this).SAVED_prof_cpp);
        }
        if (*this).SAVED_prof_browser_mode != (*v8_flags.p()).prof_browser_mode.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).prof_browser_mode,
                (*this).SAVED_prof_browser_mode,
            );
        }
        if (*this).SAVED_prof != (*v8_flags.p()).prof.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).prof, (*this).SAVED_prof);
        }
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        if (*this).SAVED_ll_prof != (*v8_flags.p()).ll_prof.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).ll_prof, (*this).SAVED_ll_prof);
        }
        if (*this).SAVED_perf_basic_prof != (*v8_flags.p()).perf_basic_prof.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).perf_basic_prof, (*this).SAVED_perf_basic_prof);
        }
        if (*this).SAVED_perf_basic_prof_path != (*v8_flags.p()).perf_basic_prof_path.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).perf_basic_prof_path,
                (*this).SAVED_perf_basic_prof_path,
            );
        }
        if (*this).SAVED_perf_basic_prof_only_functions != (*v8_flags.p()).perf_basic_prof_only_functions.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).perf_basic_prof_only_functions,
                (*this).SAVED_perf_basic_prof_only_functions,
            );
        }
        if (*this).SAVED_perf_prof != (*v8_flags.p()).perf_prof.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).perf_prof, (*this).SAVED_perf_prof);
        }
        if (*this).SAVED_perf_prof_path != (*v8_flags.p()).perf_prof_path.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).perf_prof_path,
                (*this).SAVED_perf_prof_path,
            );
        }
        if (*this).SAVED_perf_prof_annotate_wasm != (*v8_flags.p()).perf_prof_annotate_wasm.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).perf_prof_annotate_wasm,
                (*this).SAVED_perf_prof_annotate_wasm,
            );
        }
        if (*this).SAVED_perf_prof_delete_file != (*v8_flags.p()).perf_prof_delete_file.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).perf_prof_delete_file,
                (*this).SAVED_perf_prof_delete_file,
            );
        }
        if (*this).SAVED_perf_prof_unwinding_info != (*v8_flags.p()).perf_prof_unwinding_info.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).perf_prof_unwinding_info,
                (*this).SAVED_perf_prof_unwinding_info,
            );
        }
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        if (*this).SAVED_gc_fake_mmap != (*v8_flags.p()).gc_fake_mmap.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(&raw mut (*v8_flags.p()).gc_fake_mmap, (*this).SAVED_gc_fake_mmap);
        }
        if (*this).SAVED_redirect_code_traces != (*v8_flags.p()).redirect_code_traces.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).redirect_code_traces,
                (*this).SAVED_redirect_code_traces,
            );
        }
        if (*this).SAVED_redirect_code_traces_to != (*v8_flags.p()).redirect_code_traces_to.value() {
            FlagValue::<*const i8>::Overwrite_i8_ptr(
                &raw mut (*v8_flags.p()).redirect_code_traces_to,
                (*this).SAVED_redirect_code_traces_to,
            );
        }
        if (*this).SAVED_print_opt_source != (*v8_flags.p()).print_opt_source.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_opt_source,
                (*this).SAVED_print_opt_source,
            );
        }
        if (*this).SAVED_vtune_prof_annotate_wasm != (*v8_flags.p()).vtune_prof_annotate_wasm.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).vtune_prof_annotate_wasm,
                (*this).SAVED_vtune_prof_annotate_wasm,
            );
        }
        if (*this).SAVED_win64_unwinding_info != (*v8_flags.p()).win64_unwinding_info.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).win64_unwinding_info,
                (*this).SAVED_win64_unwinding_info,
            );
        }
        if (*this).SAVED_interpreted_frames_native_stack != (*v8_flags.p()).interpreted_frames_native_stack.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).interpreted_frames_native_stack,
                (*this).SAVED_interpreted_frames_native_stack,
            );
        }
        if (*this).SAVED_print_builtin_size != (*v8_flags.p()).print_builtin_size.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).print_builtin_size,
                (*this).SAVED_print_builtin_size,
            );
        }
        //
        // Predictable mode related flags.
        //

        if (*this).SAVED_predictable != (*v8_flags.p()).predictable.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).predictable, (*this).SAVED_predictable);
        }
        if (*this).SAVED_predictable_gc_schedule != (*v8_flags.p()).predictable_gc_schedule.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).predictable_gc_schedule,
                (*this).SAVED_predictable_gc_schedule,
            );
        }
        //
        // Threading related flags.
        //

        if (*this).SAVED_single_threaded != (*v8_flags.p()).single_threaded.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).single_threaded, (*this).SAVED_single_threaded);
        }
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        if (*this).SAVED_single_threaded_gc != (*v8_flags.p()).single_threaded_gc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).single_threaded_gc,
                (*this).SAVED_single_threaded_gc,
            );
        }
        if (*this).SAVED_single_threaded_gc_in_background != (*v8_flags.p()).single_threaded_gc_in_background.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).single_threaded_gc_in_background,
                (*this).SAVED_single_threaded_gc_in_background,
            );
        }
        if (*this).SAVED_parallel_pause_for_gc_in_background
            != (*v8_flags.p()).parallel_pause_for_gc_in_background.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).parallel_pause_for_gc_in_background,
                (*this).SAVED_parallel_pause_for_gc_in_background,
            );
        }
        if (*this).SAVED_incremental_marking_for_gc_in_background
            != (*v8_flags.p()).incremental_marking_for_gc_in_background.value()
        {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).incremental_marking_for_gc_in_background,
                (*this).SAVED_incremental_marking_for_gc_in_background,
            );
        }
        if (*this).SAVED_shared_heap != (*v8_flags.p()).shared_heap.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).shared_heap, (*this).SAVED_shared_heap);
        }
        if (*this).SAVED_empty_shared_heap != (*v8_flags.p()).empty_shared_heap.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).empty_shared_heap,
                (*this).SAVED_empty_shared_heap,
            );
        }
        if (*this).SAVED_proto_assign_seq_opt != (*v8_flags.p()).proto_assign_seq_opt.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).proto_assign_seq_opt,
                (*this).SAVED_proto_assign_seq_opt,
            );
        }
        if (*this).SAVED_proto_assign_seq_opt_count != (*v8_flags.p()).proto_assign_seq_opt_count.value() {
            FlagValue::<u32>::Overwrite_u32(
                &raw mut (*v8_flags.p()).proto_assign_seq_opt_count,
                (*this).SAVED_proto_assign_seq_opt_count,
            );
        }
        if (*this).SAVED_proto_assign_seq_lazy_func_opt != (*v8_flags.p()).proto_assign_seq_lazy_func_opt.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).proto_assign_seq_lazy_func_opt,
                (*this).SAVED_proto_assign_seq_lazy_func_opt,
            );
        }
        if (*this).SAVED_private_field_bytecodes != (*v8_flags.p()).private_field_bytecodes.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).private_field_bytecodes,
                (*this).SAVED_private_field_bytecodes,
            );
        }
        if (*this).SAVED_track_array_buffer_views != (*v8_flags.p()).track_array_buffer_views.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).track_array_buffer_views,
                (*this).SAVED_track_array_buffer_views,
            );
        }
        if (*this).SAVED_superspreading != (*v8_flags.p()).superspreading.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).superspreading, (*this).SAVED_superspreading);
        }
        if (*this).SAVED_fast_proxy_ic != (*v8_flags.p()).fast_proxy_ic.value() {
            FlagValue::<bool>::Overwrite_bool(&raw mut (*v8_flags.p()).fast_proxy_ic, (*this).SAVED_fast_proxy_ic);
        }
        if (*this).SAVED_is_standalone_d8_shell != (*v8_flags.p()).is_standalone_d8_shell.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).is_standalone_d8_shell,
                (*this).SAVED_is_standalone_d8_shell,
            );
        }
        // Runs a program as security POC. This mode is used to determine whether a bug
        // in a program is a security problem. V8 supports many different configurations
        // and modes that are sometimes incomplete or incompatible. The flag aims at
        // providing guidance on what is actually considered a security issue. The flag
        // must be passed as first argument.
        //
        // Note: The mode may be insufficient and/or incomplete. Passing this flag does
        // not guarantee a bug will be classified as a valid vulnerability. The V8 team
        // reserves the right to make the final determination on security impact during
        // triage. See docs/security/triaging.md.
        // Note: Unsafe-flag implications for `run_as_security_poc` and
        // `run_as_sandbox_security_poc` are defined near `disallow_unsafe_flags` above
        // so they take effect before `DISALLOW_UNSAFE_FLAG` implications.
        if (*this).SAVED_run_as_security_poc != (*v8_flags.p()).run_as_security_poc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).run_as_security_poc,
                (*this).SAVED_run_as_security_poc,
            );
        }
        // Runs a program as sandbox security POC. This mode is used to determine
        // whether a bug in a program can lead to a sandbox violation. The mode enables
        // the memory corruption APIs and as such allows to directly modify untrusted V8
        // heap contents. V8 supports many different configurations and modes that are
        // sometimes incomplete or incompatible. The flag aims at providing guidance on
        // what is actually considered a security issue. The flag must be passed as
        // first argument.
        //
        // Note: The mode may be insufficient and/or incomplete. Passing this flag does
        // not guarantee a bug will be classified as a valid vulnerability. The V8 team
        // reserves the right to make the final determination on security impact during
        // triage. See docs/security/triaging.md.
        if (*this).SAVED_run_as_sandbox_security_poc != (*v8_flags.p()).run_as_sandbox_security_poc.value() {
            FlagValue::<bool>::Overwrite_bool(
                &raw mut (*v8_flags.p()).run_as_sandbox_security_poc,
                (*this).SAVED_run_as_sandbox_security_poc,
            );
        }
        vector_Flag::__Cr_dtor_6810b(&raw mut (*this).saved_flags_);
    }
}

/// TODO(clemensb): Clean up usages of {SaveFlags} that only set flags for an
/// entire test (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveFlags {
    pub saved_flags_: vector_Flag,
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
    pub SAVED_experimental: bool,
    pub SAVED_array_destructure_bytecode: bool,
    /// Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
    /// configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
    /// existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
    /// 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
    ///    causes d8 to print a warning).
    /// 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
    pub SAVED_test_only_unsafe: bool,
    pub SAVED_disallow_unsafe_flags: bool,
    /// Developer features: These flags expose features that are only meant to be
    /// used by developers for diagnosing purposes. These features should be robust
    /// but crashes will not be considered security problems as they do not affect
    /// users in production.
    pub SAVED_developer_only_features: bool,
    pub SAVED_disallow_developer_only_features: bool,
    pub SAVED_flag_processing_mode: *const i8,
    /// Flags for language modes and experimental language features.
    pub SAVED_use_strict: bool,
    pub SAVED_trace_temporal: bool,
    pub SAVED_js_postmessage_share_immutable_arraybuffer: bool,
    pub SAVED_builtin_subclassing: bool,
    /// If the following flag is set to `true`, the SharedArrayBuffer constructor is
    /// enabled per context depending on the callback set via
    /// `SetSharedArrayBufferConstructorEnabledCallback`. If no callback is set, the
    /// SharedArrayBuffer constructor is disabled.
    pub SAVED_enable_sharedarraybuffer_per_context: bool,
    pub SAVED_js_nonextensible_applies_to_private: bool,
    pub SAVED_for_of_optimization: bool,
    pub SAVED_enable_queue_microtask: bool,
    pub SAVED_icu_timezone_data: bool,
    pub SAVED_icu_datetime_compat_lang: *const i8,
    pub SAVED_intl_date_time_pattern_generator_cache_eviction: bool,
    pub SAVED_use_icu4x_normalizer: bool,
    pub SAVED_ecma402_icu4x_plural_rules: bool,
    pub SAVED_stress_snapshot: bool,
    pub SAVED_lite_mode: bool,
    pub SAVED_conservative_stack_scanning: bool,
    pub SAVED_scavenger_conservative_object_pinning: bool,
    pub SAVED_stress_scavenger_conservative_object_pinning: bool,
    pub SAVED_stress_scavenger_conservative_object_pinning_random: bool,
    pub SAVED_scavenger_precise_object_pinning: bool,
    pub SAVED_scavenger_updates_allocation_limit: bool,
    pub SAVED_precise_object_pinning: bool,
    pub SAVED_scavenger_promote_quarantined_pages: bool,
    pub SAVED_scavenger_chaos_mode: bool,
    pub SAVED_scavenger_chaos_mode_threshold: u32,
    pub SAVED_scavenger_high_survival_threshold: u32,
    pub SAVED_scavenger_high_survival_promotion: bool,
    pub SAVED_scavenger_fast_growth: bool,
    pub SAVED_force_emit_interrupt_budget_checks: bool,
    pub SAVED_maglev: bool,
    pub SAVED_maglev_future: bool,
    pub SAVED_optimize_on_next_call_optimizes_to_maglev: bool,
    /// We stress maglev by setting a very low interrupt budget for maglev. This
    /// way, we still gather *some* feedback before compiling optimized code.
    pub SAVED_stress_maglev: bool,
    pub SAVED_maglev_max_small_graph_size: i32,
    pub SAVED_maglev_as_top_tier: bool,
    pub SAVED_maglev_inlining: bool,
    pub SAVED_maglev_disable_builtin_reducers: bool,
    pub SAVED_maglev_loop_peeling: bool,
    pub SAVED_maglev_optimistic_peeled_loops: bool,
    pub SAVED_maglev_loop_peeling_max_size: i32,
    pub SAVED_maglev_loop_peeling_max_size_cumulative: i32,
    pub SAVED_maglev_deopt_data_on_background: bool,
    pub SAVED_maglev_build_code_on_background: bool,
    pub SAVED_maglev_destroy_on_background: bool,
    pub SAVED_maglev_inline_api_calls: bool,
    pub SAVED_maglev_cons_string_elision: bool,
    pub SAVED_maglev_poly_calls: bool,
    pub SAVED_maglev_truncation: bool,
    pub SAVED_trace_maglev_truncation: bool,
    pub SAVED_turbolev_truncated_int32_phis: bool,
    /// TODO(victorgomes): Consider renaming this to turbolev range analysis, since
    /// it doesn't not enable this pass in the maglev pipeline?
    pub SAVED_maglev_range_analysis: bool,
    pub SAVED_trace_maglev_range_analysis: bool,
    pub SAVED_trace_maglev_kna: bool,
    pub SAVED_maglev_use_unreliable_maps: bool,
    pub SAVED_maglev_range_verification: bool,
    pub SAVED_maglev_verify_dominance: bool,
    pub SAVED_concurrent_maglev_max_threads: u32,
    pub SAVED_concurrent_maglev_high_priority_threads: bool,
    pub SAVED_max_maglev_inline_depth: i32,
    pub SAVED_max_maglev_hard_inline_depth: i32,
    pub SAVED_max_maglev_inlined_bytecode_size: i32,
    pub SAVED_max_maglev_inlined_bytecode_size_cumulative: i32,
    pub SAVED_max_maglev_inlined_bytecode_size_small_total: i32,
    pub SAVED_max_maglev_inlined_bytecode_size_small: i32,
    pub SAVED_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out: i32,
    pub SAVED_min_maglev_inlining_frequency: f64,
    /// This is just to avoid some corner cases, especially since we allow
    /// recursive inlining.
    pub SAVED_max_turbolev_inline_depth: i32,
    pub SAVED_maglev_reuse_stack_slots: bool,
    pub SAVED_maglev_untagged_phis: bool,
    pub SAVED_maglev_untagged_phis_bisect_limit: i32,
    pub SAVED_turbolev_untagged_phis: bool,
    pub SAVED_maglev_hoist_osr_value_phi_untagging: bool,
    pub SAVED_maglev_speculative_hoist_phi_untagging: bool,
    pub SAVED_maglev_cse: bool,
    pub SAVED_maglev_non_eager_inlining: bool,
    pub SAVED_turbolev_non_eager_inlining: bool,
    pub SAVED_turbolev_non_eager_loop_peeling: bool,
    pub SAVED_turbolev_eager_loop_peeling_osr: bool,
    pub SAVED_turbolev_trace_loop_peeling: bool,
    pub SAVED_maglev_filter: *const i8,
    pub SAVED_maglev_print_filter: *const i8,
    pub SAVED_maglev_assert: bool,
    pub SAVED_maglev_assert_types: bool,
    pub SAVED_maglev_break_on_entry: bool,
    pub SAVED_maglev_print_bytecode: bool,
    pub SAVED_maglev_print_feedback: bool,
    pub SAVED_maglev_print_inlined: bool,
    pub SAVED_maglev_print_provenance: bool,
    pub SAVED_print_maglev_code: bool,
    pub SAVED_trace_with_compilation_id: bool,
    pub SAVED_trace_maglev_graph_building: bool,
    pub SAVED_trace_maglev_graph_optimizer: bool,
    pub SAVED_trace_maglev_loop_speeling: bool,
    pub SAVED_trace_maglev_inlining: bool,
    pub SAVED_trace_maglev_kna_processor: bool,
    pub SAVED_trace_maglev_scope_info: bool,
    pub SAVED_trace_maglev: bool,
    pub SAVED_trace_maglev_file_prefix: *const i8,
    pub SAVED_print_maglev_deopt_verbose: bool,
    pub SAVED_print_maglev_graph: bool,
    pub SAVED_print_maglev_graphs: bool,
    pub SAVED_trace_maglev_phi_untagging: bool,
    pub SAVED_trace_maglev_regalloc: bool,
    pub SAVED_maglev_stats: bool,
    pub SAVED_maglev_stats_nvp: bool,
    /// TODO(v8:7700): Remove once stable.
    pub SAVED_maglev_function_context_specialization: bool,
    pub SAVED_additive_safe_int_feedback: bool,
    pub SAVED_turbolev_additive_safe_int_feedback: bool,
    pub SAVED_enable_enumerated_keyed_access_bytecode: bool,
    pub SAVED_script_context_cells: bool,
    pub SAVED_function_context_cells: bool,
    /// JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
    /// regresses with size > 3. Be careful when changing this.
    pub SAVED_function_context_cells_max_size: i32,
    pub SAVED_empty_context_extension_dep: bool,
    pub SAVED_json_stringify_fast_path: bool,
    pub SAVED_json_parse_max_heuristically_internalized_strings: u32,
    pub SAVED_trace_json_parse_internalization: bool,
    /// TODO(jgruber): Remove this flag.
    pub SAVED_cache_property_key_string_adds: bool,
    pub SAVED_smi_string_cache_size: u32,
    pub SAVED_double_string_cache_size: u32,
    pub SAVED_trace_number_string_cache: bool,
    pub SAVED_maglev_inline_date_accessors: bool,
    pub SAVED_turbofan_inline_date_accessors: bool,
    pub SAVED_inline_date_accessors: bool,
    pub SAVED_extensible_ro_snapshot: bool,
    pub SAVED_max_opt: u32,
    /// Flags to override efficiency and battery saver mode settings for debugging
    /// and testing.
    pub SAVED_efficiency_mode: __Cr_optional_15d95<bool>,
    pub SAVED_battery_saver_mode: __Cr_optional_15d95<bool>,
    pub SAVED_memory_saver_mode: __Cr_optional_15d95<bool>,
    pub SAVED_efficiency_mode_disable_turbofan: bool,
    pub SAVED_efficiency_mode_delay_turbofan_multiply: i32,
    /// Flag to select wasm trace mark type
    pub SAVED_wasm_trace_native: *const i8,
    pub SAVED_jitless: bool,
    pub SAVED_disable_optimizing_compilers: bool,
    pub SAVED_memory_protection_keys: bool,
    pub SAVED_force_memory_protection_keys: bool,
    pub SAVED_assert_types: bool,
    pub SAVED_turboshaft_assert_types: bool,
    /// Enable verification of SimplifiedLowering in debug builds.
    pub SAVED_verify_simplified_lowering: bool,
    pub SAVED_trace_compilation_dependencies: bool,
    pub SAVED_unmap_holes: bool,
    /// Flags for experimental implementation features.
    pub SAVED_page_promotion: bool,
    pub SAVED_page_promotion_on_evacuation_failure: bool,
    pub SAVED_page_promotion_threshold: i32,
    pub SAVED_minor_ms_page_promotion_threshold: i32,
    pub SAVED_minor_ms_page_promotion_max_lab_threshold: i32,
    pub SAVED_minor_ms_max_page_age: u32,
    pub SAVED_trace_page_promotions: bool,
    pub SAVED_trace_resize_large_object: bool,
    pub SAVED_track_field_types: bool,
    pub SAVED_trace_block_coverage: bool,
    pub SAVED_trace_protector_invalidation: bool,
    pub SAVED_zero_unused_memory: bool,
    pub SAVED_high_end_android: bool,
    pub SAVED_high_end_android_physical_memory_threshold: u32,
    /// Flags for data representation optimizations
    pub SAVED_unbox_double_arrays: bool,
    /// Tiering: Sparkplug / feedback vector allocation.
    pub SAVED_invocation_count_for_feedback_allocation: i32,
    pub SAVED_invocation_count_for_maglev: i32,
    pub SAVED_invocation_count_for_maglev_osr: i32,
    pub SAVED_osr_from_maglev: i32,
    pub SAVED_osr_from_maglev_interrupt_scale_factor: f64,
    pub SAVED_always_osr_from_maglev: bool,
    /// Tiering: Turbofan.
    pub SAVED_invocation_count_for_turbofan: i32,
    pub SAVED_invocation_count_for_osr: i32,
    pub SAVED_invocation_count_for_osr_factor_while_tiering_in_progress: f64,
    pub SAVED_osr_to_tierup: u32,
    pub SAVED_minimum_invocations_after_ic_update: i32,
    pub SAVED_minimum_invocations_before_optimization: i32,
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
    pub SAVED_jit_fuzzing: bool,
    pub SAVED_use_std_math_pow: bool,
    /// Flags for inline caching and feedback vectors.
    pub SAVED_use_ic: bool,
    /// Note: when fuzzing, it's typically desired to disable it as that allows
    /// reaching higher JIT tiers faster (although a hard implication isn't used, to
    /// avoid having production path untested).
    pub SAVED_lazy_feedback_allocation: bool,
    pub SAVED_stress_ic: bool,
    /// Flags for Ignition.
    pub SAVED_ignition_elide_noneffectful_bytecodes: bool,
    pub SAVED_ignition_reo: bool,
    pub SAVED_ignition_filter_expression_positions: bool,
    pub SAVED_ignition_share_named_property_feedback: bool,
    pub SAVED_ignition_elide_redundant_tdz_checks: bool,
    pub SAVED_print_bytecode: bool,
    pub SAVED_enable_lazy_source_positions: bool,
    /// Note: when fuzzing, it's typically desired to enable it (except for sandbox
    /// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
    /// violations).
    pub SAVED_stress_lazy_source_positions: bool,
    /// Compile functions twice and ensure that the generated bytecode is the same.
    /// This can help find bugs such as crbug.com/1394403 as it avoids the need for
    /// bytecode aging to kick in to trigger the recomplication.
    ///
    /// Note: when fuzzing, it's typically desired to enable it (except for sandbox
    /// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
    /// violations).
    pub SAVED_stress_lazy: bool,
    pub SAVED_print_bytecode_filter: *const i8,
    pub SAVED_omit_default_ctors: bool,
    pub SAVED_trace_ignition_codegen: bool,
    pub SAVED_trace_track_allocation_sites: bool,
    pub SAVED_trace_migration: bool,
    pub SAVED_trace_generalization: bool,
    // Flags for Sparkplug
    pub SAVED_sparkplug: bool,
    pub SAVED_always_sparkplug: bool,
    /// Note: when fuzzing, it's typically desired to disable it as that allows
    /// reaching higher JIT tiers faster (although a hard implication isn't used, to
    /// avoid having production path untested).
    pub SAVED_baseline_batch_compilation: bool,
    pub SAVED_concurrent_sparkplug: bool,
    pub SAVED_concurrent_sparkplug_max_threads: u32,
    pub SAVED_concurrent_sparkplug_high_priority_threads: bool,
    pub SAVED_sparkplug_filter: *const i8,
    pub SAVED_sparkplug_needs_short_builtins: bool,
    pub SAVED_baseline_batch_compilation_threshold: i32,
    pub SAVED_trace_baseline: bool,
    pub SAVED_trace_baseline_batch_compilation: bool,
    /// Internalize into a shared string table in the shared isolate
    pub SAVED_shared_strings: bool,
    pub SAVED_initial_shared_heap_size: usize,
    pub SAVED_max_shared_heap_size: usize,
    pub SAVED_concurrent_builtin_generation: bool,
    /// Flags for concurrent recompilation.
    pub SAVED_concurrent_recompilation: bool,
    pub SAVED_trace_concurrent_recompilation: bool,
    pub SAVED_concurrent_recompilation_queue_length: i32,
    pub SAVED_concurrent_recompilation_delay: i32,
    pub SAVED_concurrent_recompilation_front_running: bool,
    pub SAVED_concurrent_turbofan_max_threads: u32,
    pub SAVED_stress_concurrent_inlining: bool,
    pub SAVED_maglev_overwrite_budget: bool,
    pub SAVED_maglev_overwrite_osr_budget: bool,
    pub SAVED_stress_concurrent_inlining_attach_code: bool,
    pub SAVED_max_serializer_nesting: i32,
    pub SAVED_trace_heap_broker_verbose: bool,
    pub SAVED_trace_heap_broker: bool,
    /// Flags for stress-testing the compiler.
    pub SAVED_stress_runs: i32,
    pub SAVED_deopt_every_n_times: i32,
    pub SAVED_print_deopt_stress: bool,
    pub SAVED_disable_loop_stack_checks: bool,
    // Flags for TurboFan.
    pub SAVED_turbofan: bool,
    pub SAVED_turbo_wasm_address_reassociation: bool,
    pub SAVED_concurrent_turbo_tracing: bool,
    pub SAVED_optimize_maglev_optimizes_to_turbofan: bool,
    pub SAVED_turbo_filter: *const i8,
    pub SAVED_trace_turbo: bool,
    pub SAVED_trace_turbo_path: *const i8,
    pub SAVED_trace_turbo_filter: *const i8,
    pub SAVED_trace_turbo_graph: bool,
    pub SAVED_trace_turbo_scheduled: bool,
    pub SAVED_trace_turbo_file_prefix: *const i8,
    pub SAVED_trace_turbo_cfg_file: *const i8,
    pub SAVED_trace_turbo_types: bool,
    pub SAVED_trace_turbo_scheduler: bool,
    pub SAVED_trace_turbo_reduction: bool,
    pub SAVED_trace_turbo_bailouts: bool,
    pub SAVED_trace_turbo_stack_accesses: bool,
    /// When fuzzing and concurrent compilation is enabled, disable Turbofan
    /// tracing flags since reading/printing heap state is not thread-safe and
    /// leads to false positives on TSAN bots.
    /// TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
    /// flags instead, and remove this section.
    pub SAVED_fuzzing_and_concurrent_recompilation: bool,
    pub SAVED_turbo_verify: bool,
    pub SAVED_turbo_verify_machine_graph: *const i8,
    pub SAVED_trace_verify_csa: bool,
    pub SAVED_csa_trap_on_node: *const i8,
    pub SAVED_builtins_effects_src: *const i8,
    pub SAVED_turbo_stats: bool,
    pub SAVED_turbo_stats_nvp: bool,
    pub SAVED_turbo_stats_wasm: bool,
    pub SAVED_turbo_inlining: bool,
    pub SAVED_forin_enumerator_holder: bool,
    pub SAVED_turbo_elide_frames: bool,
    pub SAVED_max_inlined_bytecode_size: i32,
    /// {max_inlined_bytecode_size_cumulative} and
    /// {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
    /// case. By being not too high, we ensure that Turbofan compilation doesn't take
    /// too long.
    /// Still, inlining very small functions is usually very beneficial (removes call
    /// overhead, enable better load elimination and escape analysis, removes heap
    /// number allocations...), so small functions usually ignore the limits above
    /// and use {max_inlined_bytecode_size_small_total} instead.
    pub SAVED_max_inlined_bytecode_size_cumulative: i32,
    pub SAVED_max_inlined_bytecode_size_absolute: i32,
    pub SAVED_max_inlined_bytecode_size_small_total: i32,
    pub SAVED_reserve_inline_budget_scale_factor: f64,
    pub SAVED_max_inlined_bytecode_size_small: i32,
    pub SAVED_max_inlined_bytecode_size_small_with_heapnum_in_out: i32,
    pub SAVED_max_optimized_bytecode_size: i32,
    pub SAVED_max_maglev_optimized_bytecode_size: i32,
    pub SAVED_min_inlining_frequency: f64,
    pub SAVED_stress_inline: bool,
    pub SAVED_trace_turbo_inlining: bool,
    pub SAVED_turbo_inline_array_builtins: bool,
    pub SAVED_use_osr: bool,
    pub SAVED_maglev_osr: bool,
    /// Threshold to determine if a function is eager or non-eager inlined. Separate
    /// cumulative budgets (small vs. large) still apply regardless of the inlining
    /// type.
    pub SAVED_max_maglev_eager_inlined_bytecode_size: i32,
    pub SAVED_max_turbolev_eager_inlined_bytecode_size: i32,
    pub SAVED_concurrent_osr: bool,
    pub SAVED_maglev_allocation_folding: i32,
    pub SAVED_maglev_escape_analysis: bool,
    pub SAVED_trace_maglev_escape_analysis: bool,
    pub SAVED_trace_osr: bool,
    pub SAVED_log_or_trace_osr: bool,
    pub SAVED_analyze_environment_liveness: bool,
    pub SAVED_trace_environment_liveness: bool,
    pub SAVED_turbo_load_elimination: bool,
    pub SAVED_trace_turbo_load_elimination: bool,
    pub SAVED_turbo_profiling: bool,
    pub SAVED_turbo_profiling_verbose: bool,
    pub SAVED_turbo_profiling_output: *const i8,
    pub SAVED_reorder_builtins: bool,
    pub SAVED_abort_on_bad_builtin_profile_data: bool,
    pub SAVED_warn_about_builtin_profile_data: bool,
    pub SAVED_dump_builtins_hashes_to_file: *const i8,
    pub SAVED_turbo_verify_allocation: bool,
    pub SAVED_turbo_move_optimization: bool,
    pub SAVED_turbo_jt: bool,
    pub SAVED_turbo_loop_peeling: bool,
    pub SAVED_turbo_loop_variable: bool,
    pub SAVED_turbo_loop_rotation: bool,
    pub SAVED_turbo_cf_optimization: bool,
    pub SAVED_turbo_escape: bool,
    pub SAVED_turbo_allocation_folding: bool,
    pub SAVED_turbo_instruction_scheduling: bool,
    pub SAVED_experimental_turbo_instruction_scheduling: bool,
    pub SAVED_turbo_stress_instruction_scheduling: bool,
    pub SAVED_trace_turbo_instruction_scheduling: bool,
    pub SAVED_turbo_store_elimination: bool,
    pub SAVED_trace_store_elimination: bool,
    pub SAVED_turbo_rewrite_far_jumps: bool,
    pub SAVED_stress_gc_during_compilation: bool,
    pub SAVED_turbo_fast_api_calls: bool,
    pub SAVED_fast_api_allow_float_in_sim: bool,
    pub SAVED_turbo_inline_js_wasm_calls: bool,
    pub SAVED_turbo_optimize_inlined_js_wasm_wrappers: bool,
    pub SAVED_turbo_optimize_apply: bool,
    pub SAVED_turbo_optimize_math_minmax: bool,
    pub SAVED_turboshaft: bool,
    pub SAVED_turboshaft_enable_debug_features: bool,
    pub SAVED_turboshaft_wasm_load_elimination: bool,
    pub SAVED_wasm_in_js_inlining_body: bool,
    pub SAVED_wasm_in_js_inlining_wrapper: bool,
    pub SAVED_wasm_in_js_inlining_opt: bool,
    pub SAVED_turboshaft_load_elimination: bool,
    pub SAVED_turboshaft_loop_unrolling: bool,
    pub SAVED_turboshaft_loop_optimization: bool,
    pub SAVED_turboshaft_random_rescheduling: bool,
    pub SAVED_turboshaft_string_concat_escape_analysis: bool,
    pub SAVED_turboshaft_max_inline_string_equal_length: u32,
    pub SAVED_turboshaft_trusted_load_elimination: bool,
    pub SAVED_turboshaft_typed_optimizations: bool,
    pub SAVED_turbolev: bool,
    pub SAVED_print_turbolev_frontend: bool,
    pub SAVED_turbolev_phase_filter: *const i8,
    pub SAVED_print_turbolev_inline_functions: bool,
    pub SAVED_turbolev_future: bool,
    pub SAVED_turbolev_escape_analysis: bool,
    pub SAVED_trace_turbolev_escape_analysis: bool,
    pub SAVED_typed_array_length_loading: bool,
    pub SAVED_deduplicate_heap_number_requests: bool,
    pub SAVED_profile_guided_optimization: bool,
    pub SAVED_profile_guided_optimization_for_empty_feedback_vector: bool,
    pub SAVED_invocation_count_for_early_optimization: i32,
    pub SAVED_invocation_count_for_maglev_with_delay: i32,
    /// Favor memory over execution speed.
    pub SAVED_optimize_for_size: bool,
    pub SAVED_reopt_after_lazy_deopts: bool,
    /// This verification doesn't work for debugger tests which set breakpoints
    /// into builtin functions and thus make certain core JS builtins look like
    /// they are not used.
    pub SAVED_verify_get_js_builtin_state: bool,
    // Declare command-line flags for V8 features.
    /// This flag implies experimental features for our fuzzers without needing to
    /// stage them yet. Once sufficiently stable, they should be moved to
    /// --future, --wasm-staging or a similar flag that indicates its readiness
    /// for staging.
    pub SAVED_experimental_fuzzing: bool,
    pub SAVED_future: bool,
    pub SAVED_harmony: bool,
    pub SAVED_js_staging: bool,
    pub SAVED_wasm_staging: bool,
    pub SAVED_js_shipping: bool,
    pub SAVED_harmony_shipping: bool,
    pub SAVED_harmony_shadow_realm: bool,
    pub SAVED_harmony_intl_best_fit_matcher: bool,
    pub SAVED_js_decorators: bool,
    pub SAVED_js_source_phase_imports: bool,
    pub SAVED_sparkplug_inline_smi: bool,
    pub SAVED_wasm_instruction_tracing: bool,
    pub SAVED_wasm_shared: bool,
    pub SAVED_wasm_fp16: bool,
    pub SAVED_wasm_memory_control: bool,
    pub SAVED_wasm_wasmfx: bool,
    pub SAVED_wasm_compilation_hints: bool,
    pub SAVED_wasm_growable_stacks: bool,
    pub SAVED_wasm_stringref: bool,
    pub SAVED_wasm_imported_strings_utf8: bool,
    pub SAVED_wasm_acquire_release: bool,
    pub SAVED_wasm_compact_imports: bool,
    pub SAVED_js_immutable_arraybuffer: bool,
    pub SAVED_js_import_bytes: bool,
    pub SAVED_js_defer_import_eval: bool,
    pub SAVED_js_regexp_buffer_boundaries: bool,
    pub SAVED_always_specialize_for_script_context: bool,
    pub SAVED_wasm_custom_descriptors: bool,
    pub SAVED_wasm_revectorize: bool,
    pub SAVED_wasm_wide_arithmetic: bool,
    pub SAVED_harmony_import_attributes: bool,
    pub SAVED_harmony_temporal: bool,
    pub SAVED_js_esm_ns_reexport: bool,
    pub SAVED_js_iterator_join: bool,
    pub SAVED_js_iterator_sequencing: bool,
    pub SAVED_js_joint_iteration: bool,
    pub SAVED_js_pr_3883: bool,
    pub SAVED_js_iterator_includes: bool,
    pub SAVED_js_import_text: bool,
    pub SAVED_wasm_legacy_eh: bool,
    pub SAVED_sparkplug_plus: bool,
    pub SAVED_homomorphic_ic: bool,
    pub SAVED_code_cache_source_hash_sha256: bool,
    // Non-feature flags for WebAssembly.
    pub SAVED_wasm_generic_wrapper: bool,
    pub SAVED_wasm_unsafe_fast_api_wrapper: bool,
    pub SAVED_wasm_num_compilation_tasks: i32,
    pub SAVED_trace_wasm_offheap_memory: bool,
    pub SAVED_print_wasm_offheap_memory_size: bool,
    pub SAVED_wasm_test_streaming: bool,
    pub SAVED_wasm_native_module_cache: bool,
    /// The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
    pub SAVED_wasm_max_mem_pages: u32,
    pub SAVED_wasm_max_table_size: u32,
    pub SAVED_wasm_max_committed_code_mb: u32,
    pub SAVED_wasm_max_code_space_size_mb: u32,
    pub SAVED_wasm_tier_up: bool,
    pub SAVED_wasm_dynamic_tiering: bool,
    pub SAVED_wasm_sync_tier_up: bool,
    pub SAVED_wasm_tiering_budget: i32,
    pub SAVED_wasm_wrapper_tiering_budget: i32,
    pub SAVED_max_wasm_functions: i32,
    pub SAVED_wasm_caching_threshold: i32,
    /// Note: wasm_caching_hard_threshold should always be larger than
    /// wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
    /// will be ignored.
    pub SAVED_wasm_caching_hard_threshold: i32,
    pub SAVED_wasm_caching_timeout_ms: i32,
    pub SAVED_trace_wasm_compilation_times: bool,
    pub SAVED_wasm_tier_up_filter: i32,
    pub SAVED_wasm_eager_tier_up_function: i32,
    pub SAVED_stress_wasm_stack_switching: bool,
    pub SAVED_wasm_stack_switching_stack_size: i32,
    pub SAVED_wasm_stack_pool_capacity_mb: i32,
    pub SAVED_liftoff: bool,
    pub SAVED_liftoff_only: bool,
    pub SAVED_trace_wasm_memory: bool,
    pub SAVED_trace_wasm_globals: bool,
    /// Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
    /// together with {liftoff} and {no_wasm_tier_up} to force some functions to be
    /// compiled with TurboFan or for debug.
    pub SAVED_wasm_tier_mask_for_testing: i32,
    pub SAVED_wasm_debug_mask_for_testing: i32,
    pub SAVED_wasm_pgo_to_file: bool,
    pub SAVED_wasm_pgo_from_file: bool,
    pub SAVED_dump_wasm_module_path: *const i8,
    pub SAVED_wasm_fast_api: bool,
    pub SAVED_wasm_assert_types: bool,
    pub SAVED_wasm_deopt: bool,
    /// Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
    /// frames of the same function on the stack, many more deopts can happen.
    pub SAVED_wasm_deopts_per_function_limit: usize,
    /// Unsafe additions to the GC proposal for performance experiments.
    pub SAVED_wasm_assume_ref_cast_succeeds: bool,
    pub SAVED_wasm_ref_cast_nop: bool,
    pub SAVED_wasm_skip_null_checks: bool,
    pub SAVED_wasm_skip_bounds_checks: bool,
    /// Experimental variants of the Custom Descriptors prototype implementation.
    pub SAVED_wasm_js_interop: bool,
    pub SAVED_wasm_custom_descriptors_permitted: bool,
    pub SAVED_wasm_merged_descriptors: bool,
    pub SAVED_wasm_bounds_checks: bool,
    pub SAVED_wasm_stack_checks: bool,
    pub SAVED_wasm_enforce_bounds_checks: bool,
    /// The Arm architecture does not specify the results in memory of
    /// partially-in-bound writes, which does not align with the wasm spec. This
    /// affects when trap handlers can be used for OOB detection; however, Mac
    /// systems with Apple silicon currently do provide trapping behaviour for
    /// partially-out-of-bound writes, so we assume we can rely on that on MacOS,
    /// since doing so provides better performance for writes.
    pub SAVED_wasm_partial_oob_writes_are_noops: bool,
    pub SAVED_wasm_math_intrinsics: bool,
    pub SAVED_wasm_inlining: bool,
    pub SAVED_wasm_inlining_budget: usize,
    pub SAVED_wasm_inlining_max_size: usize,
    pub SAVED_wasm_inlining_factor: usize,
    pub SAVED_wasm_inlining_min_budget: usize,
    pub SAVED_wasm_inlining_ignore_call_counts: bool,
    pub SAVED_trace_wasm_inlining: bool,
    pub SAVED_trace_wasm_typer: bool,
    pub SAVED_trace_wasm_simd_shuffle: bool,
    pub SAVED_wasm_inlining_call_indirect: bool,
    pub SAVED_wasm_bulkmem_inlining: bool,
    pub SAVED_wasm_loop_unrolling: bool,
    pub SAVED_wasm_random_rescheduling: bool,
    pub SAVED_wasm_loop_peeling: bool,
    pub SAVED_wasm_loop_peeling_max_size: usize,
    pub SAVED_trace_wasm_loop_peeling: bool,
    pub SAVED_wasm_fuzzer_gen_test: bool,
    pub SAVED_print_wasm_code: bool,
    pub SAVED_print_wasm_code_function_index: i32,
    pub SAVED_print_wasm_stub_code: bool,
    pub SAVED_wasm_lazy_compilation: bool,
    pub SAVED_wasm_code_gc: bool,
    pub SAVED_trace_wasm_code_gc: bool,
    pub SAVED_stress_wasm_code_gc: bool,
    pub SAVED_wasm_max_initial_code_space_reservation: i32,
    pub SAVED_stress_wasm_memory_moving: bool,
    pub SAVED_flush_liftoff_code: bool,
    pub SAVED_stress_branch_hinting: bool,
    pub SAVED_wasm_max_module_size: usize,
    pub SAVED_wasm_disassembly_max_mb: usize,
    pub SAVED_wasm_capi_thread_pool_size: i32,
    pub SAVED_trace_wasm: bool,
    // Flags for WASM SIMD256 revectorize
    pub SAVED_trace_wasm_revectorize: bool,
    pub SAVED_wasm_memory64_trap_handling: bool,
    pub SAVED_wasm_jitless_if_available_for_testing: bool,
    pub SAVED_wasm_allow_mixed_eh_for_testing: bool,
    pub SAVED_wasm_code_coverage: bool,
    pub SAVED_trace_wasm_compilation_hints: bool,
    pub SAVED_wasm_generate_compilation_hints: bool,
    pub SAVED_trace_wasm_generate_compilation_hints: bool,
    pub SAVED_stress_sampling_allocation_profiler: i32,
    /// Garbage collections flags.
    pub SAVED_lazy_new_space_shrinking: bool,
    pub SAVED_min_semi_space_size: usize,
    pub SAVED_max_semi_space_size: usize,
    pub SAVED_semi_space_growth_factor: i32,
    pub SAVED_max_old_space_size: usize,
    pub SAVED_max_heap_size: usize,
    pub SAVED_initial_heap_size: usize,
    pub SAVED_initial_old_space_size: usize,
    pub SAVED_preconfigured_old_space_size: usize,
    pub SAVED_gc_global: bool,
    /// TODO(12950): The next three flags only have an effect if
    /// V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
    /// config. That currently breaks Node's parallel/test-domain-error-types test
    /// though.
    pub SAVED_random_gc_interval: i32,
    pub SAVED_gc_interval: i32,
    pub SAVED_cppgc_random_gc_interval: i32,
    pub SAVED_dispatch_table_gc_interval: i32,
    pub SAVED_retain_maps_for_n_gc: i32,
    pub SAVED_trace_gc: bool,
    pub SAVED_trace_gc_nvp: bool,
    pub SAVED_trace_gc_ignore_scavenger: bool,
    pub SAVED_trace_memory_reducer: bool,
    pub SAVED_trace_gc_verbose: bool,
    pub SAVED_trace_gc_freelists: bool,
    pub SAVED_trace_gc_freelists_verbose: bool,
    pub SAVED_trace_gc_heap_layout: bool,
    pub SAVED_trace_gc_heap_layout_ignore_minor_gc: bool,
    pub SAVED_trace_evacuation_candidates: bool,
    pub SAVED_trace_pending_allocations: bool,
    pub SAVED_trace_allocation_stack_interval: i32,
    pub SAVED_trace_duplicate_threshold_kb: i32,
    pub SAVED_trace_fragmentation: bool,
    pub SAVED_trace_fragmentation_verbose: bool,
    pub SAVED_minor_ms_trace_fragmentation: bool,
    pub SAVED_trace_evacuation: bool,
    pub SAVED_trace_mutator_utilization: bool,
    pub SAVED_incremental_marking: bool,
    pub SAVED_incremental_marking_task: bool,
    pub SAVED_incremental_marking_soft_trigger: i32,
    pub SAVED_incremental_marking_hard_trigger: i32,
    pub SAVED_incremental_marking_unified_schedule: bool,
    pub SAVED_trace_unmapper: bool,
    pub SAVED_parallel_scavenge: bool,
    pub SAVED_minor_gc_task: bool,
    pub SAVED_minor_gc_task_trigger: u32,
    pub SAVED_minor_gc_task_with_lower_priority: bool,
    pub SAVED_trace_parallel_scavenge: bool,
    pub SAVED_cppgc_young_generation: bool,
    pub SAVED_optimize_gc_for_battery: bool,
    pub SAVED_concurrent_marking: bool,
    pub SAVED_concurrent_marking_max_worker_num: u32,
    pub SAVED_concurrent_array_buffer_sweeping: bool,
    pub SAVED_stress_concurrent_allocation: bool,
    pub SAVED_parallel_marking: bool,
    pub SAVED_ephemeron_fixpoint_iterations: i32,
    pub SAVED_trace_concurrent_marking: bool,
    pub SAVED_concurrent_sweeping: bool,
    pub SAVED_parallel_compaction: bool,
    pub SAVED_parallel_pointer_update: bool,
    pub SAVED_parallel_gc_clearing: bool,
    pub SAVED_detect_ineffective_gcs_near_heap_limit: bool,
    pub SAVED_enforce_global_heap_limit: bool,
    /// Since the maximum v8_limit is 4Gb, this aligns with
    /// ArrayBuffer::kMaxByteLength.
    pub SAVED_maximum_global_heap_limit_factor: i32,
    pub SAVED_ineffective_gc_size_threshold: f64,
    pub SAVED_ineffective_gc_mutator_utilization_threshold: f64,
    pub SAVED_trace_incremental_marking: bool,
    pub SAVED_print_gc_clearing_dependency_graph: bool,
    pub SAVED_trace_stress_marking: bool,
    pub SAVED_trace_stress_scavenge: bool,
    pub SAVED_track_gc_object_stats: bool,
    pub SAVED_trace_gc_object_stats: bool,
    pub SAVED_trace_zone_stats: bool,
    pub SAVED_zone_stats_tolerance: usize,
    pub SAVED_trace_zone_type_stats: bool,
    pub SAVED_gc_stats: i32,
    pub SAVED_trace_gc_object_stats_all_objects: bool,
    pub SAVED_track_detached_contexts: bool,
    pub SAVED_trace_detached_contexts: bool,
    pub SAVED_safepoint_bump_qos_class: bool,
    pub SAVED_freeze_forces_marking_finalization: bool,
    pub SAVED_move_object_start: bool,
    pub SAVED_memory_reducer: bool,
    pub SAVED_memory_reducer_for_small_heaps: bool,
    pub SAVED_memory_reducer_gc_count: u32,
    pub SAVED_memory_reducer_delay_ms: u32,
    pub SAVED_gc_memory_reducer_start_delay_ms: u32,
    pub SAVED_memory_reducer_limit_based: bool,
    pub SAVED_external_memory_max_growing_factor: f64,
    pub SAVED_external_memory_max_reasonable_size: i32,
    pub SAVED_sqrt_allocation_limits: bool,
    pub SAVED_sqrt_allocation_limits_factor: i32,
    pub SAVED_sqrt_allocation_limits_slow_factor: i32,
    pub SAVED_sqrt_allocation_limits_minimal_factor: i32,
    pub SAVED_sqrt_allocation_limits_min_growing_factor: f64,
    pub SAVED_sqrt_allocation_limits_max_growing_factor: f64,
    pub SAVED_gc_speed_uses_counters: bool,
    pub SAVED_heap_growing_percent: i32,
    pub SAVED_v8_os_page_size: i32,
    pub SAVED_allocation_buffer_parking: bool,
    pub SAVED_compact: bool,
    pub SAVED_compact_code_space: bool,
    pub SAVED_compact_on_every_full_gc: bool,
    pub SAVED_compaction_on_regular_gcs: bool,
    pub SAVED_compact_with_stack: bool,
    pub SAVED_compaction_max_evacuated_bytes_mb: i32,
    pub SAVED_compaction_max_evacuated_bytes_mb_for_reduce_memory: i32,
    pub SAVED_compaction_max_evacuated_bytes_mb_for_optimize_memory: i32,
    pub SAVED_compaction_target_fragmentation_percent_for_reduce_memory: i32,
    pub SAVED_compaction_target_fragmentation_percent_for_optimize_memory: i32,
    pub SAVED_shortcut_strings_with_stack: bool,
    pub SAVED_stress_compaction: bool,
    pub SAVED_resize_large_object: bool,
    pub SAVED_stress_compaction_random: bool,
    pub SAVED_stress_descriptor_array_trimming: bool,
    pub SAVED_flush_baseline_code: bool,
    pub SAVED_flush_bytecode: bool,
    pub SAVED_bytecode_old_time: i32,
    pub SAVED_stress_flush_code: bool,
    pub SAVED_trace_flush_code: bool,
    pub SAVED_use_marking_progress_bar: bool,
    pub SAVED_fixed_margin_for_input_handling: i32,
    pub SAVED_optimize_for_input_handling: bool,
    pub SAVED_stress_per_context_marking_worklist: bool,
    pub SAVED_stress_incremental_marking: bool,
    pub SAVED_memory_pool: bool,
    pub SAVED_memory_pool_share_memory_on_teardown: bool,
    pub SAVED_memory_pool_release_on_malloc_failures: bool,
    pub SAVED_memory_pool_timeout: usize,
    pub SAVED_large_page_pool: bool,
    pub SAVED_max_large_page_pool_size: usize,
    pub SAVED_managed_zone_memory: bool,
    pub SAVED_managed_zone_memory_for_isolate_independent_memory: bool,
    pub SAVED_fuzzer_gc_analysis: bool,
    pub SAVED_stress_marking: u32,
    pub SAVED_stress_scavenge: u32,
    pub SAVED_reclaim_unmodified_wrappers: bool,
    pub SAVED_parallel_reclaim_unmodified_wrappers: bool,
    pub SAVED_concurrent_marking_high_priority_threads: bool,
    pub SAVED_disable_abortjs: bool,
    pub SAVED_randomize_all_allocations: bool,
    pub SAVED_manual_evacuation_candidates_selection: bool,
    pub SAVED_clear_free_memory: bool,
    pub SAVED_idle_gc_on_context_disposal: bool,
    pub SAVED_trace_context_disposal: bool,
    /// v8::CppHeap flags that allow fine-grained control of how C++ memory is
    /// reclaimed in the garbage collector.
    pub SAVED_cppheap_incremental_marking: bool,
    pub SAVED_cppheap_concurrent_marking: bool,
    pub SAVED_memory_balancer: bool,
    pub SAVED_memory_balancer_c_value: f64,
    pub SAVED_trace_memory_balancer: bool,
    pub SAVED_enable_sse3: bool,
    pub SAVED_enable_ssse3: bool,
    pub SAVED_enable_sse4_1: bool,
    pub SAVED_enable_sse4_2: bool,
    pub SAVED_enable_sahf: bool,
    pub SAVED_enable_avx: bool,
    pub SAVED_enable_avx2: bool,
    pub SAVED_enable_avx_vnni: bool,
    pub SAVED_enable_avx_vnni_int8: bool,
    pub SAVED_enable_fma3: bool,
    pub SAVED_enable_f16c: bool,
    pub SAVED_enable_bmi1: bool,
    pub SAVED_enable_bmi2: bool,
    pub SAVED_enable_lzcnt: bool,
    pub SAVED_enable_popcnt: bool,
    pub SAVED_arm_arch: *const i8,
    pub SAVED_force_long_branches: bool,
    pub SAVED_mcpu: *const i8,
    pub SAVED_partial_constant_pool: bool,
    pub SAVED_sim_arm64_optional_features: *const i8,
    pub SAVED_sim_arm64_tbi: bool,
    pub SAVED_intel_jcc_erratum_mitigation: bool,
    /// Controlling source positions for Torque/CSA code.
    pub SAVED_enable_source_at_csa_bind: bool,
    /// Deprecated ARM flags (replaced by arm_arch).
    pub SAVED_enable_armv7: __Cr_optional_15d95<bool>,
    pub SAVED_enable_vfp3: __Cr_optional_15d95<bool>,
    pub SAVED_enable_32dregs: __Cr_optional_15d95<bool>,
    pub SAVED_enable_neon: __Cr_optional_15d95<bool>,
    pub SAVED_enable_sudiv: __Cr_optional_15d95<bool>,
    pub SAVED_enable_armv8: __Cr_optional_15d95<bool>,
    /// regexp-macro-assembler-*.cc
    pub SAVED_enable_regexp_unaligned_accesses: bool,
    /// api.cc
    pub SAVED_script_streaming: bool,
    pub SAVED_stress_background_compile: bool,
    pub SAVED_concurrent_cache_deserialization: bool,
    pub SAVED_merge_background_deserialized_script_with_compilation_cache: bool,
    pub SAVED_verify_code_merge: bool,
    /// bootstrapper.cc
    pub SAVED_expose_gc: bool,
    pub SAVED_expose_gc_as: *const i8,
    pub SAVED_expose_externalize_string: bool,
    pub SAVED_expose_statistics: bool,
    pub SAVED_expose_trigger_failure: bool,
    pub SAVED_stack_trace_limit: i32,
    pub SAVED_builtins_in_stack_traces: bool,
    pub SAVED_experimental_stack_trace_frames: bool,
    pub SAVED_disallow_code_generation_from_strings: bool,
    pub SAVED_expose_async_hooks: bool,
    pub SAVED_expose_cputracemark_as: *const i8,
    pub SAVED_experimental_report_exceptions_from_callbacks: bool,
    /// builtins.cc
    pub SAVED_allow_unsafe_function_constructor: bool,
    pub SAVED_force_slow_path: bool,
    pub SAVED_test_small_max_function_context_stub_size: bool,
    pub SAVED_fast_api_indexof: bool,
    pub SAVED_fast_api_iterable_to_list: bool,
    pub SAVED_inline_new: bool,
    /// bytecode-generator.cc
    pub SAVED_switch_table_spread_threshold: i32,
    pub SAVED_switch_table_min_cases: u32,
    /// Note that enabling this stress mode might result in a failure to compile
    /// even a top-level code.
    pub SAVED_stress_lazy_compilation: u32,
    /// codegen-ia32.cc / codegen-arm.cc
    pub SAVED_trace: bool,
    /// codegen.cc
    pub SAVED_lazy: bool,
    pub SAVED_lazy_eval: bool,
    pub SAVED_lazy_streaming: bool,
    pub SAVED_max_lazy: bool,
    pub SAVED_compile_hints_magic: bool,
    pub SAVED_trace_opt: bool,
    pub SAVED_trace_opt_status: bool,
    pub SAVED_trace_opt_verbose: bool,
    pub SAVED_trace_opt_stats: bool,
    pub SAVED_trace_deopt: bool,
    pub SAVED_log_deopt: bool,
    pub SAVED_trace_deopt_verbose: bool,
    pub SAVED_trace_file_names: bool,
    pub SAVED_always_osr: bool,
    pub SAVED_trace_serializer: bool,
    // Dumpling flags end.
    /// compilation-cache.cc
    pub SAVED_compilation_cache: bool,
    pub SAVED_cache_prototype_transitions: bool,
    /// lazy-compile-dispatcher.cc
    pub SAVED_lazy_compile_dispatcher: bool,
    pub SAVED_lazy_compile_dispatcher_max_threads: u32,
    pub SAVED_trace_compiler_dispatcher: bool,
    pub SAVED_parallel_compile_tasks_for_eager_toplevel: bool,
    pub SAVED_parallel_compile_tasks_for_lazy: bool,
    /// cpu-profiler.cc
    pub SAVED_cpu_profiler_sampling_interval: u32,
    /// debugger
    pub SAVED_simulator_debugger: bool,
    pub SAVED_trace_side_effect_free_debug_evaluate: bool,
    pub SAVED_hard_abort: bool,
    /// disassembler
    pub SAVED_log_colour: bool,
    /// inspector
    pub SAVED_expose_inspector_scripts: bool,
    /// execution.cc
    ///
    /// Note: the value of this flag may not match what is actually available. In
    /// particular, on MacOS, so-called "secondary threads" only get 512kB by
    /// default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
    /// Blink's V8Initializer::InitializeWorker function for a place where custom
    /// thread stack sizes are configured.
    ///
    /// In other words, be careful about using this process-wide flag.
    pub SAVED_stack_size: i32,
    /// frames.cc
    pub SAVED_max_stack_trace_source_length: i32,
    /// execution.cc, messages.cc
    pub SAVED_clear_exceptions_on_js_entry: bool,
    pub SAVED_use_original_message_for_stack_trace: bool,
    /// counters.cc
    pub SAVED_histogram_interval: i32,
    /// heap-snapshot-generator.cc
    pub SAVED_heap_profiler_trace_objects: bool,
    pub SAVED_heap_profiler_use_embedder_graph: bool,
    pub SAVED_heap_snapshot_on_oom: bool,
    pub SAVED_heap_snapshot_path: *const i8,
    pub SAVED_heap_snapshot_on_gc: i32,
    pub SAVED_heap_snapshot_string_limit: u32,
    pub SAVED_profile_heap_snapshot: bool,
    /// sampling-heap-profiler.cc
    pub SAVED_sampling_heap_profiler_suppress_randomness: bool,
    /// ic.cc
    pub SAVED_log_ic: bool,
    pub SAVED_max_valid_polymorphic_map_count: i32,
    pub SAVED_clone_object_sidestep_transitions: bool,
    /// map-inl.h
    pub SAVED_fast_properties_soft_limit: i32,
    pub SAVED_native_code_counters: bool,
    pub SAVED_super_ic: bool,
    pub SAVED_mega_dom_ic: bool,
    pub SAVED_homomorphic_ic_count: u32,
    /// objects.cc
    pub SAVED_trace_prototype_users: bool,
    pub SAVED_trace_for_in_enumerate: bool,
    pub SAVED_log_maps: bool,
    pub SAVED_log_maps_details: bool,
    /// parser.cc
    pub SAVED_allow_natives_syntax: bool,
    pub SAVED_allow_natives_for_differential_fuzzing: bool,
    pub SAVED_parse_only: bool,
    /// isolate.cc
    pub SAVED_async_stack_traces: bool,
    pub SAVED_stack_trace_on_illegal: bool,
    pub SAVED_abort_on_uncaught_exception: bool,
    pub SAVED_correctness_fuzzer_suppressions: bool,
    pub SAVED_correctness_fuzzer_cross_arch_suppressions: bool,
    pub SAVED_rehash_snapshot: bool,
    pub SAVED_hash_seed: usize,
    pub SAVED_random_seed: i32,
    pub SAVED_fuzzer_random_seed: i32,
    pub SAVED_hashes_collide: bool,
    pub SAVED_trace_rail: bool,
    pub SAVED_print_all_exceptions: bool,
    pub SAVED_adjust_os_scheduling_parameters: bool,
    pub SAVED_experimental_flush_embedded_blob_icache: bool,
    // Flags for short builtin calls feature
    pub SAVED_short_builtin_calls: bool,
    pub SAVED_trace_code_range_allocation: bool,
    pub SAVED_better_code_range_allocation: bool,
    pub SAVED_abort_on_far_code_range: bool,
    /// runtime.cc
    pub SAVED_runtime_call_stats: bool,
    pub SAVED_rcs: bool,
    pub SAVED_rcs_cpu_time: bool,
    /// snapshot-common.cc
    pub SAVED_verify_snapshot_checksum: bool,
    pub SAVED_profile_deserialization: bool,
    pub SAVED_trace_deserialization: bool,
    pub SAVED_serialization_statistics: bool,
    /// Regexp
    pub SAVED_regexp_optimization: bool,
    pub SAVED_regexp_atomic_loop: bool,
    pub SAVED_regexp_unroll: bool,
    pub SAVED_regexp_masked_dispatch: bool,
    pub SAVED_regexp_quick_check: bool,
    pub SAVED_regexp_interpret_all: bool,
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
    pub SAVED_regexp_tier_up: bool,
    pub SAVED_regexp_tier_up_ticks: i32,
    pub SAVED_regexp_jit_all: bool,
    /// clang-format on
    pub SAVED_regexp_peephole_optimization: bool,
    pub SAVED_regexp_results_cache: bool,
    pub SAVED_regexp_assemble_from_bytecode: bool,
    pub SAVED_regexp_simd_in_rc: bool,
    pub SAVED_enable_experimental_regexp_engine: bool,
    pub SAVED_default_to_experimental_regexp_engine: bool,
    pub SAVED_experimental_regexp_engine_capture_group_opt: bool,
    pub SAVED_experimental_regexp_engine_capture_group_opt_max_memory_usage: usize,
    pub SAVED_trace_experimental_regexp_engine: bool,
    pub SAVED_enable_experimental_regexp_engine_on_excessive_backtracks: bool,
    pub SAVED_regexp_backtracks_before_fallback: u32,
    pub SAVED_regexp_simd: bool,
    pub SAVED_trace_read_only_promotion: bool,
    pub SAVED_trace_read_only_promotion_verbose: bool,
    /// Testing flags for flag-definitions-unittest.cc
    pub SAVED_testing_bool_flag: bool,
    pub SAVED_testing_maybe_bool_flag: __Cr_optional_15d95<bool>,
    pub SAVED_testing_int_flag: i32,
    pub SAVED_testing_float_flag: f64,
    pub SAVED_testing_string_flag: *const i8,
    pub SAVED_testing_prng_seed: i32,
    /// Testing flags for testing implicaton order in flag-definitions-unittest.cc
    pub SAVED_testing_bool_flag_A: bool,
    pub SAVED_testing_bool_flag_B: bool,
    pub SAVED_testing_bool_flag_C: bool,
    pub SAVED_strict_termination_checks: bool,
    /// WARNING: Avoid adding implications to this flag unless they always make
    /// sense. Unnecessary implications reduce default configuration coverage and
    /// limit fuzzer exploration. Prefer flag randomization in fuzzer configs
    /// instead.
    pub SAVED_fuzzing: bool,
    pub SAVED_hole_fuzzing: bool,
    pub SAVED_sandbox_testing: bool,
    pub SAVED_validate_generated_code_include_code: bool,
    pub SAVED_validate_generated_code_non_fatal: bool,
    pub SAVED_sandbox_trap_fuzzing: bool,
    pub SAVED_verify_bytecode_light: bool,
    pub SAVED_verify_bytecode_full: bool,
    pub SAVED_sandbox_prohibit_insecure_mode: bool,
    pub SAVED_freeze_flags_after_init: bool,
    /// mksnapshot.cc
    pub SAVED_embedded_src: *const i8,
    pub SAVED_embedded_variant: *const i8,
    pub SAVED_startup_src: *const i8,
    pub SAVED_startup_blob: *const i8,
    pub SAVED_target_arch: *const i8,
    pub SAVED_target_os: *const i8,
    pub SAVED_target_is_simulator: bool,
    pub SAVED_turbo_profiling_input: *const i8,
    pub SAVED_turbo_log_builtins_count_input: *const i8,
    /// On some platforms, the .text section only has execute permissions.
    pub SAVED_text_is_readable: bool,
    ///
    /// Minor mark sweep collector flags.
    ///
    pub SAVED_trace_minor_ms_parallel_marking: bool,
    pub SAVED_minor_ms: bool,
    pub SAVED_concurrent_minor_ms_marking: bool,
    pub SAVED_minor_ms_min_new_space_capacity_for_concurrent_marking_mb: u32,
    pub SAVED_minor_ms_concurrent_marking_trigger: u32,
    pub SAVED_minor_ms_min_lab_size_kb: usize,
    pub SAVED_handle_weak_ref_weakly_in_minor_gc: bool,
    //
    // Dev shell flags
    //
    pub SAVED_help: bool,
    pub SAVED_print_flag_values: bool,
    pub SAVED_print_feature_flags_json: bool,
    /// Slow histograms are also enabled via --dump-counters in d8.
    pub SAVED_slow_histograms: bool,
    pub SAVED_use_external_strings: bool,
    pub SAVED_map_counters: *const i8,
    pub SAVED_mock_arraybuffer_allocator: bool,
    pub SAVED_mock_arraybuffer_allocator_limit: usize,
    pub SAVED_multi_mapped_mock_allocator: bool,
    //
    // Logging and profiling flags
    //
    // Logging flag dependencies are also set separately in
    // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
    // list in v8.cc to properly set v8_flags.log and automatically enable it with
    // --log-all.
    /// log.cc
    pub SAVED_logfile: *const i8,
    pub SAVED_logfile_per_isolate: bool,
    pub SAVED_log: bool,
    pub SAVED_log_all: bool,
    pub SAVED_log_internal_timer_events: bool,
    pub SAVED_log_timer_events: bool,
    pub SAVED_log_source_code: bool,
    pub SAVED_log_source_position: bool,
    pub SAVED_log_code: bool,
    pub SAVED_log_feedback_vector: bool,
    pub SAVED_log_code_disassemble: bool,
    pub SAVED_log_function_events: bool,
    pub SAVED_detailed_line_info: bool,
    pub SAVED_prof_include_idle: bool,
    // Phones and tablets have processors that are much slower than desktop
    // and laptop computers for which current heuristics are tuned.
    pub SAVED_prof_sampling_interval: i32,
    pub SAVED_prof_cpp: bool,
    pub SAVED_prof_browser_mode: bool,
    pub SAVED_prof: bool,
    /// Enable low-level linux profiler.
    /// When active, V8 will log code events (like code creation and code moving)
    /// to v8.log and will signal code-moving GC events to synchronize system-level
    /// profilers (like Linux perf) with V8's heap relocations via fake mmaps.
    pub SAVED_ll_prof: bool,
    pub SAVED_perf_basic_prof: bool,
    pub SAVED_perf_basic_prof_path: *const i8,
    pub SAVED_perf_basic_prof_only_functions: bool,
    pub SAVED_perf_prof: bool,
    pub SAVED_perf_prof_path: *const i8,
    pub SAVED_perf_prof_annotate_wasm: bool,
    pub SAVED_perf_prof_delete_file: bool,
    pub SAVED_perf_prof_unwinding_info: bool,
    /// Specify the name of the file for fake gc mmap used in ll_prof.
    /// V8 will perform a temporary mmap/munmap on this file during a code-moving GC
    /// event, which injects a marker into the system-level profiler (e.g. perf)
    /// stream to align/synchronize V8 code log timestamps with the system trace.
    pub SAVED_gc_fake_mmap: *const i8,
    pub SAVED_redirect_code_traces: bool,
    pub SAVED_redirect_code_traces_to: *const i8,
    pub SAVED_print_opt_source: bool,
    pub SAVED_vtune_prof_annotate_wasm: bool,
    pub SAVED_win64_unwinding_info: bool,
    pub SAVED_interpreted_frames_native_stack: bool,
    pub SAVED_print_builtin_size: bool,
    //
    // Predictable mode related flags.
    //
    pub SAVED_predictable: bool,
    pub SAVED_predictable_gc_schedule: bool,
    //
    // Threading related flags.
    //
    pub SAVED_single_threaded: bool,
    ///
    /// Parallel and concurrent GC (Orinoco) related flags.
    ///
    pub SAVED_single_threaded_gc: bool,
    pub SAVED_single_threaded_gc_in_background: bool,
    pub SAVED_parallel_pause_for_gc_in_background: bool,
    pub SAVED_incremental_marking_for_gc_in_background: bool,
    pub SAVED_shared_heap: bool,
    pub SAVED_empty_shared_heap: bool,
    pub SAVED_proto_assign_seq_opt: bool,
    pub SAVED_proto_assign_seq_opt_count: u32,
    pub SAVED_proto_assign_seq_lazy_func_opt: bool,
    pub SAVED_private_field_bytecodes: bool,
    pub SAVED_track_array_buffer_views: bool,
    pub SAVED_superspreading: bool,
    pub SAVED_fast_proxy_ic: bool,
    pub SAVED_is_standalone_d8_shell: bool,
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
    pub SAVED_run_as_security_poc: bool,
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
    pub SAVED_run_as_sandbox_security_poc: bool,
}

impl rt::Destroy for SaveFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveFlags) { SaveFlags::dtor(this) }
}
