// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/save-flags.cc, src/flags/save-flags.h

use crate::lib::optional::optional;
use crate::lib::vector::VectorFlagAllocator;
use crate::src::copies::lib::optional::ne_bool;
use crate::src::flags::flags::{FlagValue, V8_FLAGS, flags};
use crate::src::flags::flags_impl::Flag;

/// TODO(clemensb): Clean up usages of {SaveFlags} that only set flags for an
/// entire test (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveFlags {
    pub saved_flags: VectorFlagAllocator,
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
    pub saved_experimental: bool,
    pub saved_array_destructure_bytecode: bool,
    /// Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
    /// configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
    /// existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
    /// 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
    ///    causes d8 to print a warning).
    /// 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
    pub saved_test_only_unsafe: bool,
    pub saved_disallow_unsafe_flags: bool,
    /// Developer features: These flags expose features that are only meant to be
    /// used by developers for diagnosing purposes. These features should be robust
    /// but crashes will not be considered security problems as they do not affect
    /// users in production.
    pub saved_developer_only_features: bool,
    pub saved_disallow_developer_only_features: bool,
    pub saved_flag_processing_mode: *const i8,
    /// Flags for language modes and experimental language features.
    pub saved_use_strict: bool,
    pub saved_trace_temporal: bool,
    pub saved_js_postmessage_share_immutable_arraybuffer: bool,
    pub saved_builtin_subclassing: bool,
    /// If the following flag is set to `true`, the SharedArrayBuffer constructor is
    /// enabled per context depending on the callback set via
    /// `set_shared_array_buffer_constructor_enabled_callback`. If no callback is set, the
    /// SharedArrayBuffer constructor is disabled.
    pub saved_enable_sharedarraybuffer_per_context: bool,
    pub saved_js_nonextensible_applies_to_private: bool,
    pub saved_for_of_optimization: bool,
    pub saved_enable_queue_microtask: bool,
    pub saved_icu_timezone_data: bool,
    pub saved_icu_datetime_compat_lang: *const i8,
    pub saved_intl_date_time_pattern_generator_cache_eviction: bool,
    pub saved_use_icu4x_normalizer: bool,
    pub saved_ecma402_icu4x_plural_rules: bool,
    pub saved_stress_snapshot: bool,
    pub saved_lite_mode: bool,
    pub saved_conservative_stack_scanning: bool,
    pub saved_scavenger_conservative_object_pinning: bool,
    pub saved_stress_scavenger_conservative_object_pinning: bool,
    pub saved_stress_scavenger_conservative_object_pinning_random: bool,
    pub saved_scavenger_precise_object_pinning: bool,
    pub saved_scavenger_updates_allocation_limit: bool,
    pub saved_precise_object_pinning: bool,
    pub saved_scavenger_promote_quarantined_pages: bool,
    pub saved_scavenger_chaos_mode: bool,
    pub saved_scavenger_chaos_mode_threshold: u32,
    pub saved_scavenger_high_survival_threshold: u32,
    pub saved_scavenger_high_survival_promotion: bool,
    pub saved_scavenger_fast_growth: bool,
    pub saved_force_emit_interrupt_budget_checks: bool,
    pub saved_maglev: bool,
    pub saved_maglev_future: bool,
    pub saved_optimize_on_next_call_optimizes_to_maglev: bool,
    /// We stress maglev by setting a very low interrupt budget for maglev. This
    /// way, we still gather *some* feedback before compiling optimized code.
    pub saved_stress_maglev: bool,
    pub saved_maglev_max_small_graph_size: i32,
    pub saved_maglev_as_top_tier: bool,
    pub saved_maglev_inlining: bool,
    pub saved_maglev_disable_builtin_reducers: bool,
    pub saved_maglev_loop_peeling: bool,
    pub saved_maglev_optimistic_peeled_loops: bool,
    pub saved_maglev_loop_peeling_max_size: i32,
    pub saved_maglev_loop_peeling_max_size_cumulative: i32,
    pub saved_maglev_deopt_data_on_background: bool,
    pub saved_maglev_build_code_on_background: bool,
    pub saved_maglev_destroy_on_background: bool,
    pub saved_maglev_inline_api_calls: bool,
    pub saved_maglev_cons_string_elision: bool,
    pub saved_maglev_poly_calls: bool,
    pub saved_maglev_truncation: bool,
    pub saved_trace_maglev_truncation: bool,
    pub saved_turbolev_truncated_int32_phis: bool,
    /// TODO(victorgomes): Consider renaming this to turbolev range analysis, since
    /// it doesn't not enable this pass in the maglev pipeline?
    pub saved_maglev_range_analysis: bool,
    pub saved_trace_maglev_range_analysis: bool,
    pub saved_trace_maglev_kna: bool,
    pub saved_maglev_use_unreliable_maps: bool,
    pub saved_maglev_range_verification: bool,
    pub saved_maglev_verify_dominance: bool,
    pub saved_concurrent_maglev_max_threads: u32,
    pub saved_concurrent_maglev_high_priority_threads: bool,
    pub saved_max_maglev_inline_depth: i32,
    pub saved_max_maglev_hard_inline_depth: i32,
    pub saved_max_maglev_inlined_bytecode_size: i32,
    pub saved_max_maglev_inlined_bytecode_size_cumulative: i32,
    pub saved_max_maglev_inlined_bytecode_size_small_total: i32,
    pub saved_max_maglev_inlined_bytecode_size_small: i32,
    pub saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out: i32,
    pub saved_min_maglev_inlining_frequency: f64,
    /// This is just to avoid some corner cases, especially since we allow
    /// recursive inlining.
    pub saved_max_turbolev_inline_depth: i32,
    pub saved_maglev_reuse_stack_slots: bool,
    pub saved_maglev_untagged_phis: bool,
    pub saved_maglev_untagged_phis_bisect_limit: i32,
    pub saved_turbolev_untagged_phis: bool,
    pub saved_maglev_hoist_osr_value_phi_untagging: bool,
    pub saved_maglev_speculative_hoist_phi_untagging: bool,
    pub saved_maglev_cse: bool,
    pub saved_maglev_non_eager_inlining: bool,
    pub saved_turbolev_non_eager_inlining: bool,
    pub saved_turbolev_non_eager_loop_peeling: bool,
    pub saved_turbolev_eager_loop_peeling_osr: bool,
    pub saved_turbolev_trace_loop_peeling: bool,
    pub saved_maglev_filter: *const i8,
    pub saved_maglev_print_filter: *const i8,
    pub saved_maglev_assert: bool,
    pub saved_maglev_assert_types: bool,
    pub saved_maglev_break_on_entry: bool,
    pub saved_maglev_print_bytecode: bool,
    pub saved_maglev_print_feedback: bool,
    pub saved_maglev_print_inlined: bool,
    pub saved_maglev_print_provenance: bool,
    pub saved_print_maglev_code: bool,
    pub saved_trace_with_compilation_id: bool,
    pub saved_trace_maglev_graph_building: bool,
    pub saved_trace_maglev_graph_optimizer: bool,
    pub saved_trace_maglev_loop_speeling: bool,
    pub saved_trace_maglev_inlining: bool,
    pub saved_trace_maglev_kna_processor: bool,
    pub saved_trace_maglev_scope_info: bool,
    pub saved_trace_maglev: bool,
    pub saved_trace_maglev_file_prefix: *const i8,
    pub saved_print_maglev_deopt_verbose: bool,
    pub saved_print_maglev_graph: bool,
    pub saved_print_maglev_graphs: bool,
    pub saved_trace_maglev_phi_untagging: bool,
    pub saved_trace_maglev_regalloc: bool,
    pub saved_maglev_stats: bool,
    pub saved_maglev_stats_nvp: bool,
    /// TODO(v8:7700): Remove once stable.
    pub saved_maglev_function_context_specialization: bool,
    pub saved_additive_safe_int_feedback: bool,
    pub saved_turbolev_additive_safe_int_feedback: bool,
    pub saved_enable_enumerated_keyed_access_bytecode: bool,
    pub saved_script_context_cells: bool,
    pub saved_function_context_cells: bool,
    /// JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
    /// regresses with size > 3. Be careful when changing this.
    pub saved_function_context_cells_max_size: i32,
    pub saved_empty_context_extension_dep: bool,
    pub saved_json_stringify_fast_path: bool,
    pub saved_json_parse_max_heuristically_internalized_strings: u32,
    pub saved_trace_json_parse_internalization: bool,
    /// TODO(jgruber): Remove this flag.
    pub saved_cache_property_key_string_adds: bool,
    pub saved_smi_string_cache_size: u32,
    pub saved_double_string_cache_size: u32,
    pub saved_trace_number_string_cache: bool,
    pub saved_maglev_inline_date_accessors: bool,
    pub saved_turbofan_inline_date_accessors: bool,
    pub saved_inline_date_accessors: bool,
    pub saved_extensible_ro_snapshot: bool,
    pub saved_max_opt: u32,
    /// Flags to override efficiency and battery saver mode settings for debugging
    /// and testing.
    pub saved_efficiency_mode: optional<bool>,
    pub saved_battery_saver_mode: optional<bool>,
    pub saved_memory_saver_mode: optional<bool>,
    pub saved_efficiency_mode_disable_turbofan: bool,
    pub saved_efficiency_mode_delay_turbofan_multiply: i32,
    /// Flag to select wasm trace mark type
    pub saved_wasm_trace_native: *const i8,
    pub saved_jitless: bool,
    pub saved_disable_optimizing_compilers: bool,
    pub saved_memory_protection_keys: bool,
    pub saved_force_memory_protection_keys: bool,
    pub saved_assert_types: bool,
    pub saved_turboshaft_assert_types: bool,
    /// Enable verification of SimplifiedLowering in debug builds.
    pub saved_verify_simplified_lowering: bool,
    pub saved_trace_compilation_dependencies: bool,
    pub saved_unmap_holes: bool,
    /// Flags for experimental implementation features.
    pub saved_page_promotion: bool,
    pub saved_page_promotion_on_evacuation_failure: bool,
    pub saved_page_promotion_threshold: i32,
    pub saved_minor_ms_page_promotion_threshold: i32,
    pub saved_minor_ms_page_promotion_max_lab_threshold: i32,
    pub saved_minor_ms_max_page_age: u32,
    pub saved_trace_page_promotions: bool,
    pub saved_trace_resize_large_object: bool,
    pub saved_track_field_types: bool,
    pub saved_trace_block_coverage: bool,
    pub saved_trace_protector_invalidation: bool,
    pub saved_zero_unused_memory: bool,
    pub saved_high_end_android: bool,
    pub saved_high_end_android_physical_memory_threshold: u32,
    /// Flags for data representation optimizations
    pub saved_unbox_double_arrays: bool,
    /// Tiering: Sparkplug / feedback vector allocation.
    pub saved_invocation_count_for_feedback_allocation: i32,
    pub saved_invocation_count_for_maglev: i32,
    pub saved_invocation_count_for_maglev_osr: i32,
    pub saved_osr_from_maglev: i32,
    pub saved_osr_from_maglev_interrupt_scale_factor: f64,
    pub saved_always_osr_from_maglev: bool,
    /// Tiering: Turbofan.
    pub saved_invocation_count_for_turbofan: i32,
    pub saved_invocation_count_for_osr: i32,
    pub saved_invocation_count_for_osr_factor_while_tiering_in_progress: f64,
    pub saved_osr_to_tierup: u32,
    pub saved_minimum_invocations_after_ic_update: i32,
    pub saved_minimum_invocations_before_optimization: i32,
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
    pub saved_jit_fuzzing: bool,
    pub saved_use_std_math_pow: bool,
    /// Flags for inline caching and feedback vectors.
    pub saved_use_ic: bool,
    /// Note: when fuzzing, it's typically desired to disable it as that allows
    /// reaching higher JIT tiers faster (although a hard implication isn't used, to
    /// avoid having production path untested).
    pub saved_lazy_feedback_allocation: bool,
    pub saved_stress_ic: bool,
    /// Flags for Ignition.
    pub saved_ignition_elide_noneffectful_bytecodes: bool,
    pub saved_ignition_reo: bool,
    pub saved_ignition_filter_expression_positions: bool,
    pub saved_ignition_share_named_property_feedback: bool,
    pub saved_ignition_elide_redundant_tdz_checks: bool,
    pub saved_print_bytecode: bool,
    pub saved_enable_lazy_source_positions: bool,
    /// Note: when fuzzing, it's typically desired to enable it (except for sandbox
    /// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
    /// violations).
    pub saved_stress_lazy_source_positions: bool,
    /// Compile functions twice and ensure that the generated bytecode is the same.
    /// This can help find bugs such as crbug.com/1394403 as it avoids the need for
    /// bytecode aging to kick in to trigger the recomplication.
    ///
    /// Note: when fuzzing, it's typically desired to enable it (except for sandbox
    /// fuzzers since it might trigger benign CHECKs that could mask actual sandbox
    /// violations).
    pub saved_stress_lazy: bool,
    pub saved_print_bytecode_filter: *const i8,
    pub saved_omit_default_ctors: bool,
    pub saved_trace_ignition_codegen: bool,
    pub saved_trace_track_allocation_sites: bool,
    pub saved_trace_migration: bool,
    pub saved_trace_generalization: bool,
    // Flags for Sparkplug
    pub saved_sparkplug: bool,
    pub saved_always_sparkplug: bool,
    /// Note: when fuzzing, it's typically desired to disable it as that allows
    /// reaching higher JIT tiers faster (although a hard implication isn't used, to
    /// avoid having production path untested).
    pub saved_baseline_batch_compilation: bool,
    pub saved_concurrent_sparkplug: bool,
    pub saved_concurrent_sparkplug_max_threads: u32,
    pub saved_concurrent_sparkplug_high_priority_threads: bool,
    pub saved_sparkplug_filter: *const i8,
    pub saved_sparkplug_needs_short_builtins: bool,
    pub saved_baseline_batch_compilation_threshold: i32,
    pub saved_trace_baseline: bool,
    pub saved_trace_baseline_batch_compilation: bool,
    /// Internalize into a shared string table in the shared isolate
    pub saved_shared_strings: bool,
    pub saved_initial_shared_heap_size: usize,
    pub saved_max_shared_heap_size: usize,
    pub saved_concurrent_builtin_generation: bool,
    /// Flags for concurrent recompilation.
    pub saved_concurrent_recompilation: bool,
    pub saved_trace_concurrent_recompilation: bool,
    pub saved_concurrent_recompilation_queue_length: i32,
    pub saved_concurrent_recompilation_delay: i32,
    pub saved_concurrent_recompilation_front_running: bool,
    pub saved_concurrent_turbofan_max_threads: u32,
    pub saved_stress_concurrent_inlining: bool,
    pub saved_maglev_overwrite_budget: bool,
    pub saved_maglev_overwrite_osr_budget: bool,
    pub saved_stress_concurrent_inlining_attach_code: bool,
    pub saved_max_serializer_nesting: i32,
    pub saved_trace_heap_broker_verbose: bool,
    pub saved_trace_heap_broker: bool,
    /// Flags for stress-testing the compiler.
    pub saved_stress_runs: i32,
    pub saved_deopt_every_n_times: i32,
    pub saved_print_deopt_stress: bool,
    pub saved_disable_loop_stack_checks: bool,
    // Flags for TurboFan.
    pub saved_turbofan: bool,
    pub saved_turbo_wasm_address_reassociation: bool,
    pub saved_concurrent_turbo_tracing: bool,
    pub saved_optimize_maglev_optimizes_to_turbofan: bool,
    pub saved_turbo_filter: *const i8,
    pub saved_trace_turbo: bool,
    pub saved_trace_turbo_path: *const i8,
    pub saved_trace_turbo_filter: *const i8,
    pub saved_trace_turbo_graph: bool,
    pub saved_trace_turbo_scheduled: bool,
    pub saved_trace_turbo_file_prefix: *const i8,
    pub saved_trace_turbo_cfg_file: *const i8,
    pub saved_trace_turbo_types: bool,
    pub saved_trace_turbo_scheduler: bool,
    pub saved_trace_turbo_reduction: bool,
    pub saved_trace_turbo_bailouts: bool,
    pub saved_trace_turbo_stack_accesses: bool,
    /// When fuzzing and concurrent compilation is enabled, disable Turbofan
    /// tracing flags since reading/printing heap state is not thread-safe and
    /// leads to false positives on TSAN bots.
    /// TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
    /// flags instead, and remove this section.
    pub saved_fuzzing_and_concurrent_recompilation: bool,
    pub saved_turbo_verify: bool,
    pub saved_turbo_verify_machine_graph: *const i8,
    pub saved_trace_verify_csa: bool,
    pub saved_csa_trap_on_node: *const i8,
    pub saved_builtins_effects_src: *const i8,
    pub saved_turbo_stats: bool,
    pub saved_turbo_stats_nvp: bool,
    pub saved_turbo_stats_wasm: bool,
    pub saved_turbo_inlining: bool,
    pub saved_forin_enumerator_holder: bool,
    pub saved_turbo_elide_frames: bool,
    pub saved_max_inlined_bytecode_size: i32,
    /// {max_inlined_bytecode_size_cumulative} and
    /// {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
    /// case. By being not too high, we ensure that Turbofan compilation doesn't take
    /// too long.
    /// Still, inlining very small functions is usually very beneficial (removes call
    /// overhead, enable better load elimination and escape analysis, removes heap
    /// number allocations...), so small functions usually ignore the limits above
    /// and use {max_inlined_bytecode_size_small_total} instead.
    pub saved_max_inlined_bytecode_size_cumulative: i32,
    pub saved_max_inlined_bytecode_size_absolute: i32,
    pub saved_max_inlined_bytecode_size_small_total: i32,
    pub saved_reserve_inline_budget_scale_factor: f64,
    pub saved_max_inlined_bytecode_size_small: i32,
    pub saved_max_inlined_bytecode_size_small_with_heapnum_in_out: i32,
    pub saved_max_optimized_bytecode_size: i32,
    pub saved_max_maglev_optimized_bytecode_size: i32,
    pub saved_min_inlining_frequency: f64,
    pub saved_stress_inline: bool,
    pub saved_trace_turbo_inlining: bool,
    pub saved_turbo_inline_array_builtins: bool,
    pub saved_use_osr: bool,
    pub saved_maglev_osr: bool,
    /// Threshold to determine if a function is eager or non-eager inlined. Separate
    /// cumulative budgets (small vs. large) still apply regardless of the inlining
    /// type.
    pub saved_max_maglev_eager_inlined_bytecode_size: i32,
    pub saved_max_turbolev_eager_inlined_bytecode_size: i32,
    pub saved_concurrent_osr: bool,
    pub saved_maglev_allocation_folding: i32,
    pub saved_maglev_escape_analysis: bool,
    pub saved_trace_maglev_escape_analysis: bool,
    pub saved_trace_osr: bool,
    pub saved_log_or_trace_osr: bool,
    pub saved_analyze_environment_liveness: bool,
    pub saved_trace_environment_liveness: bool,
    pub saved_turbo_load_elimination: bool,
    pub saved_trace_turbo_load_elimination: bool,
    pub saved_turbo_profiling: bool,
    pub saved_turbo_profiling_verbose: bool,
    pub saved_turbo_profiling_output: *const i8,
    pub saved_reorder_builtins: bool,
    pub saved_abort_on_bad_builtin_profile_data: bool,
    pub saved_warn_about_builtin_profile_data: bool,
    pub saved_dump_builtins_hashes_to_file: *const i8,
    pub saved_turbo_verify_allocation: bool,
    pub saved_turbo_move_optimization: bool,
    pub saved_turbo_jt: bool,
    pub saved_turbo_loop_peeling: bool,
    pub saved_turbo_loop_variable: bool,
    pub saved_turbo_loop_rotation: bool,
    pub saved_turbo_cf_optimization: bool,
    pub saved_turbo_escape: bool,
    pub saved_turbo_allocation_folding: bool,
    pub saved_turbo_instruction_scheduling: bool,
    pub saved_experimental_turbo_instruction_scheduling: bool,
    pub saved_turbo_stress_instruction_scheduling: bool,
    pub saved_trace_turbo_instruction_scheduling: bool,
    pub saved_turbo_store_elimination: bool,
    pub saved_trace_store_elimination: bool,
    pub saved_turbo_rewrite_far_jumps: bool,
    pub saved_stress_gc_during_compilation: bool,
    pub saved_turbo_fast_api_calls: bool,
    pub saved_fast_api_allow_float_in_sim: bool,
    pub saved_turbo_inline_js_wasm_calls: bool,
    pub saved_turbo_optimize_inlined_js_wasm_wrappers: bool,
    pub saved_turbo_optimize_apply: bool,
    pub saved_turbo_optimize_math_minmax: bool,
    pub saved_turboshaft: bool,
    pub saved_turboshaft_enable_debug_features: bool,
    pub saved_turboshaft_wasm_load_elimination: bool,
    pub saved_wasm_in_js_inlining_body: bool,
    pub saved_wasm_in_js_inlining_wrapper: bool,
    pub saved_wasm_in_js_inlining_opt: bool,
    pub saved_turboshaft_load_elimination: bool,
    pub saved_turboshaft_loop_unrolling: bool,
    pub saved_turboshaft_loop_optimization: bool,
    pub saved_turboshaft_random_rescheduling: bool,
    pub saved_turboshaft_string_concat_escape_analysis: bool,
    pub saved_turboshaft_max_inline_string_equal_length: u32,
    pub saved_turboshaft_trusted_load_elimination: bool,
    pub saved_turboshaft_typed_optimizations: bool,
    pub saved_turbolev: bool,
    pub saved_print_turbolev_frontend: bool,
    pub saved_turbolev_phase_filter: *const i8,
    pub saved_print_turbolev_inline_functions: bool,
    pub saved_turbolev_future: bool,
    pub saved_turbolev_escape_analysis: bool,
    pub saved_trace_turbolev_escape_analysis: bool,
    pub saved_typed_array_length_loading: bool,
    pub saved_deduplicate_heap_number_requests: bool,
    pub saved_profile_guided_optimization: bool,
    pub saved_profile_guided_optimization_for_empty_feedback_vector: bool,
    pub saved_invocation_count_for_early_optimization: i32,
    pub saved_invocation_count_for_maglev_with_delay: i32,
    /// Favor memory over execution speed.
    pub saved_optimize_for_size: bool,
    pub saved_reopt_after_lazy_deopts: bool,
    /// This verification doesn't work for debugger tests which set breakpoints
    /// into builtin functions and thus make certain core JS builtins look like
    /// they are not used.
    pub saved_verify_get_js_builtin_state: bool,
    // Declare command-line flags for V8 features.
    /// This flag implies experimental features for our fuzzers without needing to
    /// stage them yet. Once sufficiently stable, they should be moved to
    /// --future, --wasm-staging or a similar flag that indicates its readiness
    /// for staging.
    pub saved_experimental_fuzzing: bool,
    pub saved_future: bool,
    pub saved_harmony: bool,
    pub saved_js_staging: bool,
    pub saved_wasm_staging: bool,
    pub saved_js_shipping: bool,
    pub saved_harmony_shipping: bool,
    pub saved_harmony_shadow_realm: bool,
    pub saved_harmony_intl_best_fit_matcher: bool,
    pub saved_js_decorators: bool,
    pub saved_js_source_phase_imports: bool,
    pub saved_sparkplug_inline_smi: bool,
    pub saved_wasm_instruction_tracing: bool,
    pub saved_wasm_shared: bool,
    pub saved_wasm_fp16: bool,
    pub saved_wasm_memory_control: bool,
    pub saved_wasm_wasmfx: bool,
    pub saved_wasm_compilation_hints: bool,
    pub saved_wasm_growable_stacks: bool,
    pub saved_wasm_stringref: bool,
    pub saved_wasm_imported_strings_utf8: bool,
    pub saved_wasm_acquire_release: bool,
    pub saved_wasm_compact_imports: bool,
    pub saved_js_immutable_arraybuffer: bool,
    pub saved_js_import_bytes: bool,
    pub saved_js_defer_import_eval: bool,
    pub saved_js_regexp_buffer_boundaries: bool,
    pub saved_always_specialize_for_script_context: bool,
    pub saved_wasm_custom_descriptors: bool,
    pub saved_wasm_revectorize: bool,
    pub saved_wasm_wide_arithmetic: bool,
    pub saved_harmony_import_attributes: bool,
    pub saved_harmony_temporal: bool,
    pub saved_js_esm_ns_reexport: bool,
    pub saved_js_iterator_join: bool,
    pub saved_js_iterator_sequencing: bool,
    pub saved_js_joint_iteration: bool,
    pub saved_js_pr_3883: bool,
    pub saved_js_iterator_includes: bool,
    pub saved_js_import_text: bool,
    pub saved_wasm_legacy_eh: bool,
    pub saved_sparkplug_plus: bool,
    pub saved_homomorphic_ic: bool,
    pub saved_code_cache_source_hash_sha256: bool,
    // Non-feature flags for WebAssembly.
    pub saved_wasm_generic_wrapper: bool,
    pub saved_wasm_unsafe_fast_api_wrapper: bool,
    pub saved_wasm_num_compilation_tasks: i32,
    pub saved_trace_wasm_offheap_memory: bool,
    pub saved_print_wasm_offheap_memory_size: bool,
    pub saved_wasm_test_streaming: bool,
    pub saved_wasm_native_module_cache: bool,
    /// The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
    pub saved_wasm_max_mem_pages: u32,
    pub saved_wasm_max_table_size: u32,
    pub saved_wasm_max_committed_code_mb: u32,
    pub saved_wasm_max_code_space_size_mb: u32,
    pub saved_wasm_tier_up: bool,
    pub saved_wasm_dynamic_tiering: bool,
    pub saved_wasm_sync_tier_up: bool,
    pub saved_wasm_tiering_budget: i32,
    pub saved_wasm_wrapper_tiering_budget: i32,
    pub saved_max_wasm_functions: i32,
    pub saved_wasm_caching_threshold: i32,
    /// Note: wasm_caching_hard_threshold should always be larger than
    /// wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
    /// will be ignored.
    pub saved_wasm_caching_hard_threshold: i32,
    pub saved_wasm_caching_timeout_ms: i32,
    pub saved_trace_wasm_compilation_times: bool,
    pub saved_wasm_tier_up_filter: i32,
    pub saved_wasm_eager_tier_up_function: i32,
    pub saved_stress_wasm_stack_switching: bool,
    pub saved_wasm_stack_switching_stack_size: i32,
    pub saved_wasm_stack_pool_capacity_mb: i32,
    pub saved_liftoff: bool,
    pub saved_liftoff_only: bool,
    pub saved_trace_wasm_memory: bool,
    pub saved_trace_wasm_globals: bool,
    /// Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
    /// together with {liftoff} and {no_wasm_tier_up} to force some functions to be
    /// compiled with TurboFan or for debug.
    pub saved_wasm_tier_mask_for_testing: i32,
    pub saved_wasm_debug_mask_for_testing: i32,
    pub saved_wasm_pgo_to_file: bool,
    pub saved_wasm_pgo_from_file: bool,
    pub saved_dump_wasm_module_path: *const i8,
    pub saved_wasm_fast_api: bool,
    pub saved_wasm_assert_types: bool,
    pub saved_wasm_deopt: bool,
    /// Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
    /// frames of the same function on the stack, many more deopts can happen.
    pub saved_wasm_deopts_per_function_limit: usize,
    /// Unsafe additions to the GC proposal for performance experiments.
    pub saved_wasm_assume_ref_cast_succeeds: bool,
    pub saved_wasm_ref_cast_nop: bool,
    pub saved_wasm_skip_null_checks: bool,
    pub saved_wasm_skip_bounds_checks: bool,
    /// Experimental variants of the Custom Descriptors prototype implementation.
    pub saved_wasm_js_interop: bool,
    pub saved_wasm_custom_descriptors_permitted: bool,
    pub saved_wasm_merged_descriptors: bool,
    pub saved_wasm_bounds_checks: bool,
    pub saved_wasm_stack_checks: bool,
    pub saved_wasm_enforce_bounds_checks: bool,
    /// The Arm architecture does not specify the results in memory of
    /// partially-in-bound writes, which does not align with the wasm spec. This
    /// affects when trap handlers can be used for OOB detection; however, Mac
    /// systems with Apple silicon currently do provide trapping behaviour for
    /// partially-out-of-bound writes, so we assume we can rely on that on MacOS,
    /// since doing so provides better performance for writes.
    pub saved_wasm_partial_oob_writes_are_noops: bool,
    pub saved_wasm_math_intrinsics: bool,
    pub saved_wasm_inlining: bool,
    pub saved_wasm_inlining_budget: usize,
    pub saved_wasm_inlining_max_size: usize,
    pub saved_wasm_inlining_factor: usize,
    pub saved_wasm_inlining_min_budget: usize,
    pub saved_wasm_inlining_ignore_call_counts: bool,
    pub saved_trace_wasm_inlining: bool,
    pub saved_trace_wasm_typer: bool,
    pub saved_trace_wasm_simd_shuffle: bool,
    pub saved_wasm_inlining_call_indirect: bool,
    pub saved_wasm_bulkmem_inlining: bool,
    pub saved_wasm_loop_unrolling: bool,
    pub saved_wasm_random_rescheduling: bool,
    pub saved_wasm_loop_peeling: bool,
    pub saved_wasm_loop_peeling_max_size: usize,
    pub saved_trace_wasm_loop_peeling: bool,
    pub saved_wasm_fuzzer_gen_test: bool,
    pub saved_print_wasm_code: bool,
    pub saved_print_wasm_code_function_index: i32,
    pub saved_print_wasm_stub_code: bool,
    pub saved_wasm_lazy_compilation: bool,
    pub saved_wasm_code_gc: bool,
    pub saved_trace_wasm_code_gc: bool,
    pub saved_stress_wasm_code_gc: bool,
    pub saved_wasm_max_initial_code_space_reservation: i32,
    pub saved_stress_wasm_memory_moving: bool,
    pub saved_flush_liftoff_code: bool,
    pub saved_stress_branch_hinting: bool,
    pub saved_wasm_max_module_size: usize,
    pub saved_wasm_disassembly_max_mb: usize,
    pub saved_wasm_capi_thread_pool_size: i32,
    pub saved_trace_wasm: bool,
    // Flags for WASM SIMD256 revectorize
    pub saved_trace_wasm_revectorize: bool,
    pub saved_wasm_memory64_trap_handling: bool,
    pub saved_wasm_jitless_if_available_for_testing: bool,
    pub saved_wasm_allow_mixed_eh_for_testing: bool,
    pub saved_wasm_code_coverage: bool,
    pub saved_trace_wasm_compilation_hints: bool,
    pub saved_wasm_generate_compilation_hints: bool,
    pub saved_trace_wasm_generate_compilation_hints: bool,
    pub saved_stress_sampling_allocation_profiler: i32,
    /// Garbage collections flags.
    pub saved_lazy_new_space_shrinking: bool,
    pub saved_min_semi_space_size: usize,
    pub saved_max_semi_space_size: usize,
    pub saved_semi_space_growth_factor: i32,
    pub saved_max_old_space_size: usize,
    pub saved_max_heap_size: usize,
    pub saved_initial_heap_size: usize,
    pub saved_initial_old_space_size: usize,
    pub saved_preconfigured_old_space_size: usize,
    pub saved_gc_global: bool,
    /// TODO(12950): The next three flags only have an effect if
    /// V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
    /// config. That currently breaks Node's parallel/test-domain-error-types test
    /// though.
    pub saved_random_gc_interval: i32,
    pub saved_gc_interval: i32,
    pub saved_cppgc_random_gc_interval: i32,
    pub saved_dispatch_table_gc_interval: i32,
    pub saved_retain_maps_for_n_gc: i32,
    pub saved_trace_gc: bool,
    pub saved_trace_gc_nvp: bool,
    pub saved_trace_gc_ignore_scavenger: bool,
    pub saved_trace_memory_reducer: bool,
    pub saved_trace_gc_verbose: bool,
    pub saved_trace_gc_freelists: bool,
    pub saved_trace_gc_freelists_verbose: bool,
    pub saved_trace_gc_heap_layout: bool,
    pub saved_trace_gc_heap_layout_ignore_minor_gc: bool,
    pub saved_trace_evacuation_candidates: bool,
    pub saved_trace_pending_allocations: bool,
    pub saved_trace_allocation_stack_interval: i32,
    pub saved_trace_duplicate_threshold_kb: i32,
    pub saved_trace_fragmentation: bool,
    pub saved_trace_fragmentation_verbose: bool,
    pub saved_minor_ms_trace_fragmentation: bool,
    pub saved_trace_evacuation: bool,
    pub saved_trace_mutator_utilization: bool,
    pub saved_incremental_marking: bool,
    pub saved_incremental_marking_task: bool,
    pub saved_incremental_marking_soft_trigger: i32,
    pub saved_incremental_marking_hard_trigger: i32,
    pub saved_incremental_marking_unified_schedule: bool,
    pub saved_trace_unmapper: bool,
    pub saved_parallel_scavenge: bool,
    pub saved_minor_gc_task: bool,
    pub saved_minor_gc_task_trigger: u32,
    pub saved_minor_gc_task_with_lower_priority: bool,
    pub saved_trace_parallel_scavenge: bool,
    pub saved_cppgc_young_generation: bool,
    pub saved_optimize_gc_for_battery: bool,
    pub saved_concurrent_marking: bool,
    pub saved_concurrent_marking_max_worker_num: u32,
    pub saved_concurrent_array_buffer_sweeping: bool,
    pub saved_stress_concurrent_allocation: bool,
    pub saved_parallel_marking: bool,
    pub saved_ephemeron_fixpoint_iterations: i32,
    pub saved_trace_concurrent_marking: bool,
    pub saved_concurrent_sweeping: bool,
    pub saved_parallel_compaction: bool,
    pub saved_parallel_pointer_update: bool,
    pub saved_parallel_gc_clearing: bool,
    pub saved_detect_ineffective_gcs_near_heap_limit: bool,
    pub saved_enforce_global_heap_limit: bool,
    /// Since the maximum v8_limit is 4Gb, this aligns with
    /// ArrayBuffer::MAX_BYTE_LENGTH.
    pub saved_maximum_global_heap_limit_factor: i32,
    pub saved_ineffective_gc_size_threshold: f64,
    pub saved_ineffective_gc_mutator_utilization_threshold: f64,
    pub saved_trace_incremental_marking: bool,
    pub saved_print_gc_clearing_dependency_graph: bool,
    pub saved_trace_stress_marking: bool,
    pub saved_trace_stress_scavenge: bool,
    pub saved_track_gc_object_stats: bool,
    pub saved_trace_gc_object_stats: bool,
    pub saved_trace_zone_stats: bool,
    pub saved_zone_stats_tolerance: usize,
    pub saved_trace_zone_type_stats: bool,
    pub saved_gc_stats: i32,
    pub saved_trace_gc_object_stats_all_objects: bool,
    pub saved_track_detached_contexts: bool,
    pub saved_trace_detached_contexts: bool,
    pub saved_safepoint_bump_qos_class: bool,
    pub saved_freeze_forces_marking_finalization: bool,
    pub saved_move_object_start: bool,
    pub saved_memory_reducer: bool,
    pub saved_memory_reducer_for_small_heaps: bool,
    pub saved_memory_reducer_gc_count: u32,
    pub saved_memory_reducer_delay_ms: u32,
    pub saved_gc_memory_reducer_start_delay_ms: u32,
    pub saved_memory_reducer_limit_based: bool,
    pub saved_external_memory_max_growing_factor: f64,
    pub saved_external_memory_max_reasonable_size: i32,
    pub saved_sqrt_allocation_limits: bool,
    pub saved_sqrt_allocation_limits_factor: i32,
    pub saved_sqrt_allocation_limits_slow_factor: i32,
    pub saved_sqrt_allocation_limits_minimal_factor: i32,
    pub saved_sqrt_allocation_limits_min_growing_factor: f64,
    pub saved_sqrt_allocation_limits_max_growing_factor: f64,
    pub saved_gc_speed_uses_counters: bool,
    pub saved_heap_growing_percent: i32,
    pub saved_v8_os_page_size: i32,
    pub saved_allocation_buffer_parking: bool,
    pub saved_compact: bool,
    pub saved_compact_code_space: bool,
    pub saved_compact_on_every_full_gc: bool,
    pub saved_compaction_on_regular_gcs: bool,
    pub saved_compact_with_stack: bool,
    pub saved_compaction_max_evacuated_bytes_mb: i32,
    pub saved_compaction_max_evacuated_bytes_mb_for_reduce_memory: i32,
    pub saved_compaction_max_evacuated_bytes_mb_for_optimize_memory: i32,
    pub saved_compaction_target_fragmentation_percent_for_reduce_memory: i32,
    pub saved_compaction_target_fragmentation_percent_for_optimize_memory: i32,
    pub saved_shortcut_strings_with_stack: bool,
    pub saved_stress_compaction: bool,
    pub saved_resize_large_object: bool,
    pub saved_stress_compaction_random: bool,
    pub saved_stress_descriptor_array_trimming: bool,
    pub saved_flush_baseline_code: bool,
    pub saved_flush_bytecode: bool,
    pub saved_bytecode_old_time: i32,
    pub saved_stress_flush_code: bool,
    pub saved_trace_flush_code: bool,
    pub saved_use_marking_progress_bar: bool,
    pub saved_fixed_margin_for_input_handling: i32,
    pub saved_optimize_for_input_handling: bool,
    pub saved_stress_per_context_marking_worklist: bool,
    pub saved_stress_incremental_marking: bool,
    pub saved_memory_pool: bool,
    pub saved_memory_pool_share_memory_on_teardown: bool,
    pub saved_memory_pool_release_on_malloc_failures: bool,
    pub saved_memory_pool_timeout: usize,
    pub saved_large_page_pool: bool,
    pub saved_max_large_page_pool_size: usize,
    pub saved_managed_zone_memory: bool,
    pub saved_managed_zone_memory_for_isolate_independent_memory: bool,
    pub saved_fuzzer_gc_analysis: bool,
    pub saved_stress_marking: u32,
    pub saved_stress_scavenge: u32,
    pub saved_reclaim_unmodified_wrappers: bool,
    pub saved_parallel_reclaim_unmodified_wrappers: bool,
    pub saved_concurrent_marking_high_priority_threads: bool,
    pub saved_disable_abortjs: bool,
    pub saved_randomize_all_allocations: bool,
    pub saved_manual_evacuation_candidates_selection: bool,
    pub saved_clear_free_memory: bool,
    pub saved_idle_gc_on_context_disposal: bool,
    pub saved_trace_context_disposal: bool,
    /// v8::CppHeap flags that allow fine-grained control of how C++ memory is
    /// reclaimed in the garbage collector.
    pub saved_cppheap_incremental_marking: bool,
    pub saved_cppheap_concurrent_marking: bool,
    pub saved_memory_balancer: bool,
    pub saved_memory_balancer_c_value: f64,
    pub saved_trace_memory_balancer: bool,
    pub saved_enable_sse3: bool,
    pub saved_enable_ssse3: bool,
    pub saved_enable_sse4_1: bool,
    pub saved_enable_sse4_2: bool,
    pub saved_enable_sahf: bool,
    pub saved_enable_avx: bool,
    pub saved_enable_avx2: bool,
    pub saved_enable_avx_vnni: bool,
    pub saved_enable_avx_vnni_int8: bool,
    pub saved_enable_fma3: bool,
    pub saved_enable_f16c: bool,
    pub saved_enable_bmi1: bool,
    pub saved_enable_bmi2: bool,
    pub saved_enable_lzcnt: bool,
    pub saved_enable_popcnt: bool,
    pub saved_arm_arch: *const i8,
    pub saved_force_long_branches: bool,
    pub saved_mcpu: *const i8,
    pub saved_partial_constant_pool: bool,
    pub saved_sim_arm64_optional_features: *const i8,
    pub saved_sim_arm64_tbi: bool,
    pub saved_intel_jcc_erratum_mitigation: bool,
    /// Controlling source positions for Torque/CSA code.
    pub saved_enable_source_at_csa_bind: bool,
    /// Deprecated ARM flags (replaced by arm_arch).
    pub saved_enable_armv7: optional<bool>,
    pub saved_enable_vfp3: optional<bool>,
    pub saved_enable_32dregs: optional<bool>,
    pub saved_enable_neon: optional<bool>,
    pub saved_enable_sudiv: optional<bool>,
    pub saved_enable_armv8: optional<bool>,
    /// regexp-macro-assembler-*.cc
    pub saved_enable_regexp_unaligned_accesses: bool,
    /// api.cc
    pub saved_script_streaming: bool,
    pub saved_stress_background_compile: bool,
    pub saved_concurrent_cache_deserialization: bool,
    pub saved_merge_background_deserialized_script_with_compilation_cache: bool,
    pub saved_verify_code_merge: bool,
    /// bootstrapper.cc
    pub saved_expose_gc: bool,
    pub saved_expose_gc_as: *const i8,
    pub saved_expose_externalize_string: bool,
    pub saved_expose_statistics: bool,
    pub saved_expose_trigger_failure: bool,
    pub saved_stack_trace_limit: i32,
    pub saved_builtins_in_stack_traces: bool,
    pub saved_experimental_stack_trace_frames: bool,
    pub saved_disallow_code_generation_from_strings: bool,
    pub saved_expose_async_hooks: bool,
    pub saved_expose_cputracemark_as: *const i8,
    pub saved_experimental_report_exceptions_from_callbacks: bool,
    /// builtins.cc
    pub saved_allow_unsafe_function_constructor: bool,
    pub saved_force_slow_path: bool,
    pub saved_test_small_max_function_context_stub_size: bool,
    pub saved_fast_api_indexof: bool,
    pub saved_fast_api_iterable_to_list: bool,
    pub saved_inline_new: bool,
    /// bytecode-generator.cc
    pub saved_switch_table_spread_threshold: i32,
    pub saved_switch_table_min_cases: u32,
    /// Note that enabling this stress mode might result in a failure to compile
    /// even a top-level code.
    pub saved_stress_lazy_compilation: u32,
    /// codegen-ia32.cc / codegen-arm.cc
    pub saved_trace: bool,
    /// codegen.cc
    pub saved_lazy: bool,
    pub saved_lazy_eval: bool,
    pub saved_lazy_streaming: bool,
    pub saved_max_lazy: bool,
    pub saved_compile_hints_magic: bool,
    pub saved_trace_opt: bool,
    pub saved_trace_opt_status: bool,
    pub saved_trace_opt_verbose: bool,
    pub saved_trace_opt_stats: bool,
    pub saved_trace_deopt: bool,
    pub saved_log_deopt: bool,
    pub saved_trace_deopt_verbose: bool,
    pub saved_trace_file_names: bool,
    pub saved_always_osr: bool,
    pub saved_trace_serializer: bool,
    // Dumpling flags end.
    /// compilation-cache.cc
    pub saved_compilation_cache: bool,
    pub saved_cache_prototype_transitions: bool,
    /// lazy-compile-dispatcher.cc
    pub saved_lazy_compile_dispatcher: bool,
    pub saved_lazy_compile_dispatcher_max_threads: u32,
    pub saved_trace_compiler_dispatcher: bool,
    pub saved_parallel_compile_tasks_for_eager_toplevel: bool,
    pub saved_parallel_compile_tasks_for_lazy: bool,
    /// cpu-profiler.cc
    pub saved_cpu_profiler_sampling_interval: u32,
    /// debugger
    pub saved_simulator_debugger: bool,
    pub saved_trace_side_effect_free_debug_evaluate: bool,
    pub saved_hard_abort: bool,
    /// disassembler
    pub saved_log_colour: bool,
    /// inspector
    pub saved_expose_inspector_scripts: bool,
    /// execution.cc
    ///
    /// Note: the value of this flag may not match what is actually available. In
    /// particular, on MacOS, so-called "secondary threads" only get 512kB by
    /// default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
    /// Blink's V8Initializer::InitializeWorker function for a place where custom
    /// thread stack sizes are configured.
    ///
    /// In other words, be careful about using this process-wide flag.
    pub saved_stack_size: i32,
    /// frames.cc
    pub saved_max_stack_trace_source_length: i32,
    /// execution.cc, messages.cc
    pub saved_clear_exceptions_on_js_entry: bool,
    pub saved_use_original_message_for_stack_trace: bool,
    /// counters.cc
    pub saved_histogram_interval: i32,
    /// heap-snapshot-generator.cc
    pub saved_heap_profiler_trace_objects: bool,
    pub saved_heap_profiler_use_embedder_graph: bool,
    pub saved_heap_snapshot_on_oom: bool,
    pub saved_heap_snapshot_path: *const i8,
    pub saved_heap_snapshot_on_gc: i32,
    pub saved_heap_snapshot_string_limit: u32,
    pub saved_profile_heap_snapshot: bool,
    /// sampling-heap-profiler.cc
    pub saved_sampling_heap_profiler_suppress_randomness: bool,
    /// ic.cc
    pub saved_log_ic: bool,
    pub saved_max_valid_polymorphic_map_count: i32,
    pub saved_clone_object_sidestep_transitions: bool,
    /// map-inl.h
    pub saved_fast_properties_soft_limit: i32,
    pub saved_native_code_counters: bool,
    pub saved_super_ic: bool,
    pub saved_mega_dom_ic: bool,
    pub saved_homomorphic_ic_count: u32,
    /// objects.cc
    pub saved_trace_prototype_users: bool,
    pub saved_trace_for_in_enumerate: bool,
    pub saved_log_maps: bool,
    pub saved_log_maps_details: bool,
    /// parser.cc
    pub saved_allow_natives_syntax: bool,
    pub saved_allow_natives_for_differential_fuzzing: bool,
    pub saved_parse_only: bool,
    /// isolate.cc
    pub saved_async_stack_traces: bool,
    pub saved_stack_trace_on_illegal: bool,
    pub saved_abort_on_uncaught_exception: bool,
    pub saved_correctness_fuzzer_suppressions: bool,
    pub saved_correctness_fuzzer_cross_arch_suppressions: bool,
    pub saved_rehash_snapshot: bool,
    pub saved_hash_seed: usize,
    pub saved_random_seed: i32,
    pub saved_fuzzer_random_seed: i32,
    pub saved_hashes_collide: bool,
    pub saved_trace_rail: bool,
    pub saved_print_all_exceptions: bool,
    pub saved_adjust_os_scheduling_parameters: bool,
    pub saved_experimental_flush_embedded_blob_icache: bool,
    // Flags for short builtin calls feature
    pub saved_short_builtin_calls: bool,
    pub saved_trace_code_range_allocation: bool,
    pub saved_better_code_range_allocation: bool,
    pub saved_abort_on_far_code_range: bool,
    /// runtime.cc
    pub saved_runtime_call_stats: bool,
    pub saved_rcs: bool,
    pub saved_rcs_cpu_time: bool,
    /// snapshot-common.cc
    pub saved_verify_snapshot_checksum: bool,
    pub saved_profile_deserialization: bool,
    pub saved_trace_deserialization: bool,
    pub saved_serialization_statistics: bool,
    /// Regexp
    pub saved_regexp_optimization: bool,
    pub saved_regexp_atomic_loop: bool,
    pub saved_regexp_unroll: bool,
    pub saved_regexp_masked_dispatch: bool,
    pub saved_regexp_quick_check: bool,
    pub saved_regexp_interpret_all: bool,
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
    pub saved_regexp_tier_up: bool,
    pub saved_regexp_tier_up_ticks: i32,
    pub saved_regexp_jit_all: bool,
    /// clang-format on
    pub saved_regexp_peephole_optimization: bool,
    pub saved_regexp_results_cache: bool,
    pub saved_regexp_assemble_from_bytecode: bool,
    pub saved_regexp_simd_in_rc: bool,
    pub saved_enable_experimental_regexp_engine: bool,
    pub saved_default_to_experimental_regexp_engine: bool,
    pub saved_experimental_regexp_engine_capture_group_opt: bool,
    pub saved_experimental_regexp_engine_capture_group_opt_max_memory_usage: usize,
    pub saved_trace_experimental_regexp_engine: bool,
    pub saved_enable_experimental_regexp_engine_on_excessive_backtracks: bool,
    pub saved_regexp_backtracks_before_fallback: u32,
    pub saved_regexp_simd: bool,
    pub saved_trace_read_only_promotion: bool,
    pub saved_trace_read_only_promotion_verbose: bool,
    /// Testing flags for flag-definitions-unittest.cc
    pub saved_testing_bool_flag: bool,
    pub saved_testing_maybe_bool_flag: optional<bool>,
    pub saved_testing_int_flag: i32,
    pub saved_testing_float_flag: f64,
    pub saved_testing_string_flag: *const i8,
    pub saved_testing_prng_seed: i32,
    /// Testing flags for testing implicaton order in flag-definitions-unittest.cc
    pub saved_testing_bool_flag_a: bool,
    pub saved_testing_bool_flag_b: bool,
    pub saved_testing_bool_flag_c: bool,
    pub saved_strict_termination_checks: bool,
    /// WARNING: Avoid adding implications to this flag unless they always make
    /// sense. Unnecessary implications reduce default configuration coverage and
    /// limit fuzzer exploration. Prefer flag randomization in fuzzer configs
    /// instead.
    pub saved_fuzzing: bool,
    pub saved_hole_fuzzing: bool,
    pub saved_sandbox_testing: bool,
    pub saved_validate_generated_code_include_code: bool,
    pub saved_validate_generated_code_non_fatal: bool,
    pub saved_sandbox_trap_fuzzing: bool,
    pub saved_verify_bytecode_light: bool,
    pub saved_verify_bytecode_full: bool,
    pub saved_sandbox_prohibit_insecure_mode: bool,
    pub saved_freeze_flags_after_init: bool,
    /// mksnapshot.cc
    pub saved_embedded_src: *const i8,
    pub saved_embedded_variant: *const i8,
    pub saved_startup_src: *const i8,
    pub saved_startup_blob: *const i8,
    pub saved_target_arch: *const i8,
    pub saved_target_os: *const i8,
    pub saved_target_is_simulator: bool,
    pub saved_turbo_profiling_input: *const i8,
    pub saved_turbo_log_builtins_count_input: *const i8,
    /// On some platforms, the .text section only has execute permissions.
    pub saved_text_is_readable: bool,
    ///
    /// Minor mark sweep collector flags.
    ///
    pub saved_trace_minor_ms_parallel_marking: bool,
    pub saved_minor_ms: bool,
    pub saved_concurrent_minor_ms_marking: bool,
    pub saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb: u32,
    pub saved_minor_ms_concurrent_marking_trigger: u32,
    pub saved_minor_ms_min_lab_size_kb: usize,
    pub saved_handle_weak_ref_weakly_in_minor_gc: bool,
    //
    // Dev shell flags
    //
    pub saved_help: bool,
    pub saved_print_flag_values: bool,
    pub saved_print_feature_flags_json: bool,
    /// Slow histograms are also enabled via --dump-counters in d8.
    pub saved_slow_histograms: bool,
    pub saved_use_external_strings: bool,
    pub saved_map_counters: *const i8,
    pub saved_mock_arraybuffer_allocator: bool,
    pub saved_mock_arraybuffer_allocator_limit: usize,
    pub saved_multi_mapped_mock_allocator: bool,
    //
    // Logging and profiling flags
    //
    // Logging flag dependencies are also set separately in
    // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
    // list in v8.cc to properly set v8_flags.log and automatically enable it with
    // --log-all.
    /// log.cc
    pub saved_logfile: *const i8,
    pub saved_logfile_per_isolate: bool,
    pub saved_log: bool,
    pub saved_log_all: bool,
    pub saved_log_internal_timer_events: bool,
    pub saved_log_timer_events: bool,
    pub saved_log_source_code: bool,
    pub saved_log_source_position: bool,
    pub saved_log_code: bool,
    pub saved_log_feedback_vector: bool,
    pub saved_log_code_disassemble: bool,
    pub saved_log_function_events: bool,
    pub saved_detailed_line_info: bool,
    pub saved_prof_include_idle: bool,
    // Phones and tablets have processors that are much slower than desktop
    // and laptop computers for which current heuristics are tuned.
    pub saved_prof_sampling_interval: i32,
    pub saved_prof_cpp: bool,
    pub saved_prof_browser_mode: bool,
    pub saved_prof: bool,
    /// Enable low-level linux profiler.
    /// When active, V8 will log code events (like code creation and code moving)
    /// to v8.log and will signal code-moving GC events to synchronize system-level
    /// profilers (like Linux perf) with V8's heap relocations via fake mmaps.
    pub saved_ll_prof: bool,
    pub saved_perf_basic_prof: bool,
    pub saved_perf_basic_prof_path: *const i8,
    pub saved_perf_basic_prof_only_functions: bool,
    pub saved_perf_prof: bool,
    pub saved_perf_prof_path: *const i8,
    pub saved_perf_prof_annotate_wasm: bool,
    pub saved_perf_prof_delete_file: bool,
    pub saved_perf_prof_unwinding_info: bool,
    /// Specify the name of the file for fake gc mmap used in ll_prof.
    /// V8 will perform a temporary mmap/munmap on this file during a code-moving GC
    /// event, which injects a marker into the system-level profiler (e.g. perf)
    /// stream to align/synchronize V8 code log timestamps with the system trace.
    pub saved_gc_fake_mmap: *const i8,
    pub saved_redirect_code_traces: bool,
    pub saved_redirect_code_traces_to: *const i8,
    pub saved_print_opt_source: bool,
    pub saved_vtune_prof_annotate_wasm: bool,
    pub saved_win64_unwinding_info: bool,
    pub saved_interpreted_frames_native_stack: bool,
    pub saved_print_builtin_size: bool,
    //
    // Predictable mode related flags.
    //
    pub saved_predictable: bool,
    pub saved_predictable_gc_schedule: bool,
    //
    // Threading related flags.
    //
    pub saved_single_threaded: bool,
    ///
    /// Parallel and concurrent GC (Orinoco) related flags.
    ///
    pub saved_single_threaded_gc: bool,
    pub saved_single_threaded_gc_in_background: bool,
    pub saved_parallel_pause_for_gc_in_background: bool,
    pub saved_incremental_marking_for_gc_in_background: bool,
    pub saved_shared_heap: bool,
    pub saved_empty_shared_heap: bool,
    pub saved_proto_assign_seq_opt: bool,
    pub saved_proto_assign_seq_opt_count: u32,
    pub saved_proto_assign_seq_lazy_func_opt: bool,
    pub saved_private_field_bytecodes: bool,
    pub saved_track_array_buffer_views: bool,
    pub saved_superspreading: bool,
    pub saved_fast_proxy_ic: bool,
    pub saved_is_standalone_d8_shell: bool,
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
    pub saved_run_as_security_poc: bool,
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
    pub saved_run_as_sandbox_security_poc: bool,
}

impl rt::Destroy for SaveFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveFlags) { SaveFlags::destroy(this) }
}

impl SaveFlags {
    pub unsafe fn construct(this: *mut Self) {
        (*this).saved_flags = VectorFlagAllocator::new();
        (*this).saved_efficiency_mode = optional::<bool>::new_bool();
        (*this).saved_battery_saver_mode = optional::<bool>::new_bool();
        (*this).saved_memory_saver_mode = optional::<bool>::new_bool();
        (*this).saved_enable_armv7 = optional::<bool>::new_bool();
        (*this).saved_enable_vfp3 = optional::<bool>::new_bool();
        (*this).saved_enable_32dregs = optional::<bool>::new_bool();
        (*this).saved_enable_neon = optional::<bool>::new_bool();
        (*this).saved_enable_sudiv = optional::<bool>::new_bool();
        (*this).saved_enable_armv8 = optional::<bool>::new_bool();
        (*this).saved_testing_maybe_bool_flag = optional::<bool>::new_bool();
        let all_flags = flags();
        VectorFlagAllocator::assign_first::<*mut Flag, *mut Flag, ()>(
            &raw mut (*this).saved_flags,
            all_flags.begin(),
            all_flags.end(),
        );
        for flag in rt::each(all_flags.begin(), all_flags.end()) {
            // Prevent {Flag} from freeing pre-existing owned strings during the scope;
            // ownership is restored in {~SaveFlags}.
            (*flag).owns_ptr = false;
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
        (*this).saved_experimental = (*V8_FLAGS.p()).experimental.value();
        (*this).saved_array_destructure_bytecode = (*V8_FLAGS.p()).array_destructure_bytecode.value();
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        (*this).saved_test_only_unsafe = (*V8_FLAGS.p()).test_only_unsafe.value();
        (*this).saved_disallow_unsafe_flags = (*V8_FLAGS.p()).disallow_unsafe_flags.value();
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        (*this).saved_developer_only_features = (*V8_FLAGS.p()).developer_only_features.value();
        (*this).saved_disallow_developer_only_features = (*V8_FLAGS.p()).disallow_developer_only_features.value();
        (*this).saved_flag_processing_mode = (*V8_FLAGS.p()).flag_processing_mode.value();
        // Flags for language modes and experimental language features.
        (*this).saved_use_strict = (*V8_FLAGS.p()).use_strict.value();
        (*this).saved_trace_temporal = (*V8_FLAGS.p()).trace_temporal.value();
        (*this).saved_js_postmessage_share_immutable_arraybuffer =
            (*V8_FLAGS.p()).js_postmessage_share_immutable_arraybuffer.value();
        (*this).saved_builtin_subclassing = (*V8_FLAGS.p()).builtin_subclassing.value();
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `set_shared_array_buffer_constructor_enabled_callback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        (*this).saved_enable_sharedarraybuffer_per_context =
            (*V8_FLAGS.p()).enable_sharedarraybuffer_per_context.value();
        (*this).saved_js_nonextensible_applies_to_private = (*V8_FLAGS.p()).js_nonextensible_applies_to_private.value();
        (*this).saved_for_of_optimization = (*V8_FLAGS.p()).for_of_optimization.value();
        (*this).saved_enable_queue_microtask = (*V8_FLAGS.p()).enable_queue_microtask.value();
        (*this).saved_icu_timezone_data = (*V8_FLAGS.p()).icu_timezone_data.value();
        (*this).saved_icu_datetime_compat_lang = (*V8_FLAGS.p()).icu_datetime_compat_lang.value();
        (*this).saved_intl_date_time_pattern_generator_cache_eviction =
            (*V8_FLAGS.p()).intl_date_time_pattern_generator_cache_eviction.value();
        (*this).saved_use_icu4x_normalizer = (*V8_FLAGS.p()).use_icu4x_normalizer.value();
        (*this).saved_ecma402_icu4x_plural_rules = (*V8_FLAGS.p()).ecma402_icu4x_plural_rules.value();
        (*this).saved_stress_snapshot = (*V8_FLAGS.p()).stress_snapshot.value();
        (*this).saved_lite_mode = (*V8_FLAGS.p()).lite_mode.value();
        (*this).saved_conservative_stack_scanning = (*V8_FLAGS.p()).conservative_stack_scanning.value();
        (*this).saved_scavenger_conservative_object_pinning =
            (*V8_FLAGS.p()).scavenger_conservative_object_pinning.value();
        (*this).saved_stress_scavenger_conservative_object_pinning =
            (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning.value();
        (*this).saved_stress_scavenger_conservative_object_pinning_random =
            (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning_random.value();
        (*this).saved_scavenger_precise_object_pinning = (*V8_FLAGS.p()).scavenger_precise_object_pinning.value();
        (*this).saved_scavenger_updates_allocation_limit = (*V8_FLAGS.p()).scavenger_updates_allocation_limit.value();
        (*this).saved_precise_object_pinning = (*V8_FLAGS.p()).precise_object_pinning.value();
        (*this).saved_scavenger_promote_quarantined_pages = (*V8_FLAGS.p()).scavenger_promote_quarantined_pages.value();
        (*this).saved_scavenger_chaos_mode = (*V8_FLAGS.p()).scavenger_chaos_mode.value();
        (*this).saved_scavenger_chaos_mode_threshold = (*V8_FLAGS.p()).scavenger_chaos_mode_threshold.value();
        (*this).saved_scavenger_high_survival_threshold = (*V8_FLAGS.p()).scavenger_high_survival_threshold.value();
        (*this).saved_scavenger_high_survival_promotion = (*V8_FLAGS.p()).scavenger_high_survival_promotion.value();
        (*this).saved_scavenger_fast_growth = (*V8_FLAGS.p()).scavenger_fast_growth.value();
        (*this).saved_force_emit_interrupt_budget_checks = (*V8_FLAGS.p()).force_emit_interrupt_budget_checks.value();
        (*this).saved_maglev = (*V8_FLAGS.p()).maglev.value();
        (*this).saved_maglev_future = (*V8_FLAGS.p()).maglev_future.value();
        (*this).saved_optimize_on_next_call_optimizes_to_maglev =
            (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev.value();
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        (*this).saved_stress_maglev = (*V8_FLAGS.p()).stress_maglev.value();
        (*this).saved_maglev_max_small_graph_size = (*V8_FLAGS.p()).maglev_max_small_graph_size.value();
        (*this).saved_maglev_as_top_tier = (*V8_FLAGS.p()).maglev_as_top_tier.value();
        (*this).saved_maglev_inlining = (*V8_FLAGS.p()).maglev_inlining.value();
        (*this).saved_maglev_disable_builtin_reducers = (*V8_FLAGS.p()).maglev_disable_builtin_reducers.value();
        (*this).saved_maglev_loop_peeling = (*V8_FLAGS.p()).maglev_loop_peeling.value();
        (*this).saved_maglev_optimistic_peeled_loops = (*V8_FLAGS.p()).maglev_optimistic_peeled_loops.value();
        (*this).saved_maglev_loop_peeling_max_size = (*V8_FLAGS.p()).maglev_loop_peeling_max_size.value();
        (*this).saved_maglev_loop_peeling_max_size_cumulative =
            (*V8_FLAGS.p()).maglev_loop_peeling_max_size_cumulative.value();
        (*this).saved_maglev_deopt_data_on_background = (*V8_FLAGS.p()).maglev_deopt_data_on_background.value();
        (*this).saved_maglev_build_code_on_background = (*V8_FLAGS.p()).maglev_build_code_on_background.value();
        (*this).saved_maglev_destroy_on_background = (*V8_FLAGS.p()).maglev_destroy_on_background.value();
        (*this).saved_maglev_inline_api_calls = (*V8_FLAGS.p()).maglev_inline_api_calls.value();
        (*this).saved_maglev_cons_string_elision = (*V8_FLAGS.p()).maglev_cons_string_elision.value();
        (*this).saved_maglev_poly_calls = (*V8_FLAGS.p()).maglev_poly_calls.value();
        (*this).saved_maglev_truncation = (*V8_FLAGS.p()).maglev_truncation.value();
        (*this).saved_trace_maglev_truncation = (*V8_FLAGS.p()).trace_maglev_truncation.value();
        (*this).saved_turbolev_truncated_int32_phis = (*V8_FLAGS.p()).turbolev_truncated_int32_phis.value();
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        (*this).saved_maglev_range_analysis = (*V8_FLAGS.p()).maglev_range_analysis.value();
        (*this).saved_trace_maglev_range_analysis = (*V8_FLAGS.p()).trace_maglev_range_analysis.value();
        (*this).saved_trace_maglev_kna = (*V8_FLAGS.p()).trace_maglev_kna.value();
        (*this).saved_maglev_use_unreliable_maps = (*V8_FLAGS.p()).maglev_use_unreliable_maps.value();
        (*this).saved_maglev_range_verification = (*V8_FLAGS.p()).maglev_range_verification.value();
        (*this).saved_maglev_verify_dominance = (*V8_FLAGS.p()).maglev_verify_dominance.value();
        (*this).saved_concurrent_maglev_max_threads = (*V8_FLAGS.p()).concurrent_maglev_max_threads.value();
        (*this).saved_concurrent_maglev_high_priority_threads =
            (*V8_FLAGS.p()).concurrent_maglev_high_priority_threads.value();
        (*this).saved_max_maglev_inline_depth = (*V8_FLAGS.p()).max_maglev_inline_depth.value();
        (*this).saved_max_maglev_hard_inline_depth = (*V8_FLAGS.p()).max_maglev_hard_inline_depth.value();
        (*this).saved_max_maglev_inlined_bytecode_size = (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size.value();
        (*this).saved_max_maglev_inlined_bytecode_size_cumulative =
            (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_cumulative.value();
        (*this).saved_max_maglev_inlined_bytecode_size_small_total =
            (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_total.value();
        (*this).saved_max_maglev_inlined_bytecode_size_small =
            (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small.value();
        (*this).saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out =
            (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value();
        (*this).saved_min_maglev_inlining_frequency = (*V8_FLAGS.p()).min_maglev_inlining_frequency.value();
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        (*this).saved_max_turbolev_inline_depth = (*V8_FLAGS.p()).max_turbolev_inline_depth.value();
        (*this).saved_maglev_reuse_stack_slots = (*V8_FLAGS.p()).maglev_reuse_stack_slots.value();
        (*this).saved_maglev_untagged_phis = (*V8_FLAGS.p()).maglev_untagged_phis.value();
        (*this).saved_maglev_untagged_phis_bisect_limit = (*V8_FLAGS.p()).maglev_untagged_phis_bisect_limit.value();
        (*this).saved_turbolev_untagged_phis = (*V8_FLAGS.p()).turbolev_untagged_phis.value();
        (*this).saved_maglev_hoist_osr_value_phi_untagging =
            (*V8_FLAGS.p()).maglev_hoist_osr_value_phi_untagging.value();
        (*this).saved_maglev_speculative_hoist_phi_untagging =
            (*V8_FLAGS.p()).maglev_speculative_hoist_phi_untagging.value();
        (*this).saved_maglev_cse = (*V8_FLAGS.p()).maglev_cse.value();
        (*this).saved_maglev_non_eager_inlining = (*V8_FLAGS.p()).maglev_non_eager_inlining.value();
        (*this).saved_turbolev_non_eager_inlining = (*V8_FLAGS.p()).turbolev_non_eager_inlining.value();
        (*this).saved_turbolev_non_eager_loop_peeling = (*V8_FLAGS.p()).turbolev_non_eager_loop_peeling.value();
        (*this).saved_turbolev_eager_loop_peeling_osr = (*V8_FLAGS.p()).turbolev_eager_loop_peeling_osr.value();
        (*this).saved_turbolev_trace_loop_peeling = (*V8_FLAGS.p()).turbolev_trace_loop_peeling.value();
        (*this).saved_maglev_filter = (*V8_FLAGS.p()).maglev_filter.value();
        (*this).saved_maglev_print_filter = (*V8_FLAGS.p()).maglev_print_filter.value();
        (*this).saved_maglev_assert = (*V8_FLAGS.p()).maglev_assert.value();
        (*this).saved_maglev_assert_types = (*V8_FLAGS.p()).maglev_assert_types.value();
        (*this).saved_maglev_break_on_entry = (*V8_FLAGS.p()).maglev_break_on_entry.value();
        (*this).saved_maglev_print_bytecode = (*V8_FLAGS.p()).maglev_print_bytecode.value();
        (*this).saved_maglev_print_feedback = (*V8_FLAGS.p()).maglev_print_feedback.value();
        (*this).saved_maglev_print_inlined = (*V8_FLAGS.p()).maglev_print_inlined.value();
        (*this).saved_maglev_print_provenance = (*V8_FLAGS.p()).maglev_print_provenance.value();
        (*this).saved_print_maglev_code = (*V8_FLAGS.p()).print_maglev_code.value();
        (*this).saved_trace_with_compilation_id = (*V8_FLAGS.p()).trace_with_compilation_id.value();
        (*this).saved_trace_maglev_graph_building = (*V8_FLAGS.p()).trace_maglev_graph_building.value();
        (*this).saved_trace_maglev_graph_optimizer = (*V8_FLAGS.p()).trace_maglev_graph_optimizer.value();
        (*this).saved_trace_maglev_loop_speeling = (*V8_FLAGS.p()).trace_maglev_loop_speeling.value();
        (*this).saved_trace_maglev_inlining = (*V8_FLAGS.p()).trace_maglev_inlining.value();
        (*this).saved_trace_maglev_kna_processor = (*V8_FLAGS.p()).trace_maglev_kna_processor.value();
        (*this).saved_trace_maglev_scope_info = (*V8_FLAGS.p()).trace_maglev_scope_info.value();
        (*this).saved_trace_maglev = (*V8_FLAGS.p()).trace_maglev.value();
        (*this).saved_trace_maglev_file_prefix = (*V8_FLAGS.p()).trace_maglev_file_prefix.value();
        (*this).saved_print_maglev_deopt_verbose = (*V8_FLAGS.p()).print_maglev_deopt_verbose.value();
        (*this).saved_print_maglev_graph = (*V8_FLAGS.p()).print_maglev_graph.value();
        (*this).saved_print_maglev_graphs = (*V8_FLAGS.p()).print_maglev_graphs.value();
        (*this).saved_trace_maglev_phi_untagging = (*V8_FLAGS.p()).trace_maglev_phi_untagging.value();
        (*this).saved_trace_maglev_regalloc = (*V8_FLAGS.p()).trace_maglev_regalloc.value();
        (*this).saved_maglev_stats = (*V8_FLAGS.p()).maglev_stats.value();
        (*this).saved_maglev_stats_nvp = (*V8_FLAGS.p()).maglev_stats_nvp.value();
        // TODO(v8:7700): Remove once stable.
        (*this).saved_maglev_function_context_specialization =
            (*V8_FLAGS.p()).maglev_function_context_specialization.value();
        (*this).saved_additive_safe_int_feedback = (*V8_FLAGS.p()).additive_safe_int_feedback.value();
        (*this).saved_turbolev_additive_safe_int_feedback = (*V8_FLAGS.p()).turbolev_additive_safe_int_feedback.value();
        (*this).saved_enable_enumerated_keyed_access_bytecode =
            (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode.value();
        (*this).saved_script_context_cells = (*V8_FLAGS.p()).script_context_cells.value();
        (*this).saved_function_context_cells = (*V8_FLAGS.p()).function_context_cells.value();
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        (*this).saved_function_context_cells_max_size = (*V8_FLAGS.p()).function_context_cells_max_size.value();
        (*this).saved_empty_context_extension_dep = (*V8_FLAGS.p()).empty_context_extension_dep.value();
        (*this).saved_json_stringify_fast_path = (*V8_FLAGS.p()).json_stringify_fast_path.value();
        (*this).saved_json_parse_max_heuristically_internalized_strings =
            (*V8_FLAGS.p()).json_parse_max_heuristically_internalized_strings.value();
        (*this).saved_trace_json_parse_internalization = (*V8_FLAGS.p()).trace_json_parse_internalization.value();
        // TODO(jgruber): Remove this flag.
        (*this).saved_cache_property_key_string_adds = (*V8_FLAGS.p()).cache_property_key_string_adds.value();
        (*this).saved_smi_string_cache_size = (*V8_FLAGS.p()).smi_string_cache_size.value();
        (*this).saved_double_string_cache_size = (*V8_FLAGS.p()).double_string_cache_size.value();
        (*this).saved_trace_number_string_cache = (*V8_FLAGS.p()).trace_number_string_cache.value();
        (*this).saved_maglev_inline_date_accessors = (*V8_FLAGS.p()).maglev_inline_date_accessors.value();
        (*this).saved_turbofan_inline_date_accessors = (*V8_FLAGS.p()).turbofan_inline_date_accessors.value();
        (*this).saved_inline_date_accessors = (*V8_FLAGS.p()).inline_date_accessors.value();
        (*this).saved_extensible_ro_snapshot = (*V8_FLAGS.p()).extensible_ro_snapshot.value();
        (*this).saved_max_opt = (*V8_FLAGS.p()).max_opt.value();
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        (*this).saved_efficiency_mode = (*V8_FLAGS.p()).efficiency_mode.value();
        (*this).saved_battery_saver_mode = (*V8_FLAGS.p()).battery_saver_mode.value();
        (*this).saved_memory_saver_mode = (*V8_FLAGS.p()).memory_saver_mode.value();
        (*this).saved_efficiency_mode_disable_turbofan = (*V8_FLAGS.p()).efficiency_mode_disable_turbofan.value();
        (*this).saved_efficiency_mode_delay_turbofan_multiply =
            (*V8_FLAGS.p()).efficiency_mode_delay_turbofan_multiply.value();
        // Flag to select wasm trace mark type
        (*this).saved_wasm_trace_native = (*V8_FLAGS.p()).wasm_trace_native.value();
        (*this).saved_jitless = (*V8_FLAGS.p()).jitless.value();
        (*this).saved_disable_optimizing_compilers = (*V8_FLAGS.p()).disable_optimizing_compilers.value();
        (*this).saved_memory_protection_keys = (*V8_FLAGS.p()).memory_protection_keys.value();
        (*this).saved_force_memory_protection_keys = (*V8_FLAGS.p()).force_memory_protection_keys.value();
        (*this).saved_assert_types = (*V8_FLAGS.p()).assert_types.value();
        (*this).saved_turboshaft_assert_types = (*V8_FLAGS.p()).turboshaft_assert_types.value();
        // Enable verification of SimplifiedLowering in debug builds.
        (*this).saved_verify_simplified_lowering = (*V8_FLAGS.p()).verify_simplified_lowering.value();
        (*this).saved_trace_compilation_dependencies = (*V8_FLAGS.p()).trace_compilation_dependencies.value();
        (*this).saved_unmap_holes = (*V8_FLAGS.p()).unmap_holes.value();
        // Flags for experimental implementation features.
        (*this).saved_page_promotion = (*V8_FLAGS.p()).page_promotion.value();
        (*this).saved_page_promotion_on_evacuation_failure =
            (*V8_FLAGS.p()).page_promotion_on_evacuation_failure.value();
        (*this).saved_page_promotion_threshold = (*V8_FLAGS.p()).page_promotion_threshold.value();
        (*this).saved_minor_ms_page_promotion_threshold = (*V8_FLAGS.p()).minor_ms_page_promotion_threshold.value();
        (*this).saved_minor_ms_page_promotion_max_lab_threshold =
            (*V8_FLAGS.p()).minor_ms_page_promotion_max_lab_threshold.value();
        (*this).saved_minor_ms_max_page_age = (*V8_FLAGS.p()).minor_ms_max_page_age.value();
        (*this).saved_trace_page_promotions = (*V8_FLAGS.p()).trace_page_promotions.value();
        (*this).saved_trace_resize_large_object = (*V8_FLAGS.p()).trace_resize_large_object.value();
        (*this).saved_track_field_types = (*V8_FLAGS.p()).track_field_types.value();
        (*this).saved_trace_block_coverage = (*V8_FLAGS.p()).trace_block_coverage.value();
        (*this).saved_trace_protector_invalidation = (*V8_FLAGS.p()).trace_protector_invalidation.value();
        (*this).saved_zero_unused_memory = (*V8_FLAGS.p()).zero_unused_memory.value();
        (*this).saved_high_end_android = (*V8_FLAGS.p()).high_end_android.value();
        (*this).saved_high_end_android_physical_memory_threshold =
            (*V8_FLAGS.p()).high_end_android_physical_memory_threshold.value();
        // Flags for data representation optimizations
        (*this).saved_unbox_double_arrays = (*V8_FLAGS.p()).unbox_double_arrays.value();
        // Tiering: Sparkplug / feedback vector allocation.
        (*this).saved_invocation_count_for_feedback_allocation =
            (*V8_FLAGS.p()).invocation_count_for_feedback_allocation.value();
        (*this).saved_invocation_count_for_maglev = (*V8_FLAGS.p()).invocation_count_for_maglev.value();
        (*this).saved_invocation_count_for_maglev_osr = (*V8_FLAGS.p()).invocation_count_for_maglev_osr.value();
        (*this).saved_osr_from_maglev = (*V8_FLAGS.p()).osr_from_maglev.value();
        (*this).saved_osr_from_maglev_interrupt_scale_factor =
            (*V8_FLAGS.p()).osr_from_maglev_interrupt_scale_factor.value();
        (*this).saved_always_osr_from_maglev = (*V8_FLAGS.p()).always_osr_from_maglev.value();
        // Tiering: Turbofan.
        (*this).saved_invocation_count_for_turbofan = (*V8_FLAGS.p()).invocation_count_for_turbofan.value();
        (*this).saved_invocation_count_for_osr = (*V8_FLAGS.p()).invocation_count_for_osr.value();
        (*this).saved_invocation_count_for_osr_factor_while_tiering_in_progress =
            (*V8_FLAGS.p()).invocation_count_for_osr_factor_while_tiering_in_progress.value();
        (*this).saved_osr_to_tierup = (*V8_FLAGS.p()).osr_to_tierup.value();
        (*this).saved_minimum_invocations_after_ic_update = (*V8_FLAGS.p()).minimum_invocations_after_ic_update.value();
        (*this).saved_minimum_invocations_before_optimization =
            (*V8_FLAGS.p()).minimum_invocations_before_optimization.value();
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
        (*this).saved_jit_fuzzing = (*V8_FLAGS.p()).jit_fuzzing.value();
        (*this).saved_use_std_math_pow = (*V8_FLAGS.p()).use_std_math_pow.value();
        // Flags for inline caching and feedback vectors.
        (*this).saved_use_ic = (*V8_FLAGS.p()).use_ic.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        (*this).saved_lazy_feedback_allocation = (*V8_FLAGS.p()).lazy_feedback_allocation.value();
        (*this).saved_stress_ic = (*V8_FLAGS.p()).stress_ic.value();
        // Flags for Ignition.
        (*this).saved_ignition_elide_noneffectful_bytecodes =
            (*V8_FLAGS.p()).ignition_elide_noneffectful_bytecodes.value();
        (*this).saved_ignition_reo = (*V8_FLAGS.p()).ignition_reo.value();
        (*this).saved_ignition_filter_expression_positions =
            (*V8_FLAGS.p()).ignition_filter_expression_positions.value();
        (*this).saved_ignition_share_named_property_feedback =
            (*V8_FLAGS.p()).ignition_share_named_property_feedback.value();
        (*this).saved_ignition_elide_redundant_tdz_checks = (*V8_FLAGS.p()).ignition_elide_redundant_tdz_checks.value();
        (*this).saved_print_bytecode = (*V8_FLAGS.p()).print_bytecode.value();
        (*this).saved_enable_lazy_source_positions = (*V8_FLAGS.p()).enable_lazy_source_positions.value();
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        (*this).saved_stress_lazy_source_positions = (*V8_FLAGS.p()).stress_lazy_source_positions.value();
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        (*this).saved_stress_lazy = (*V8_FLAGS.p()).stress_lazy.value();
        (*this).saved_print_bytecode_filter = (*V8_FLAGS.p()).print_bytecode_filter.value();
        (*this).saved_omit_default_ctors = (*V8_FLAGS.p()).omit_default_ctors.value();
        (*this).saved_trace_ignition_codegen = (*V8_FLAGS.p()).trace_ignition_codegen.value();
        (*this).saved_trace_track_allocation_sites = (*V8_FLAGS.p()).trace_track_allocation_sites.value();
        (*this).saved_trace_migration = (*V8_FLAGS.p()).trace_migration.value();
        (*this).saved_trace_generalization = (*V8_FLAGS.p()).trace_generalization.value();
        // Flags for Sparkplug

        (*this).saved_sparkplug = (*V8_FLAGS.p()).sparkplug.value();
        (*this).saved_always_sparkplug = (*V8_FLAGS.p()).always_sparkplug.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        (*this).saved_baseline_batch_compilation = (*V8_FLAGS.p()).baseline_batch_compilation.value();
        (*this).saved_concurrent_sparkplug = (*V8_FLAGS.p()).concurrent_sparkplug.value();
        (*this).saved_concurrent_sparkplug_max_threads = (*V8_FLAGS.p()).concurrent_sparkplug_max_threads.value();
        (*this).saved_concurrent_sparkplug_high_priority_threads =
            (*V8_FLAGS.p()).concurrent_sparkplug_high_priority_threads.value();
        (*this).saved_sparkplug_filter = (*V8_FLAGS.p()).sparkplug_filter.value();
        (*this).saved_sparkplug_needs_short_builtins = (*V8_FLAGS.p()).sparkplug_needs_short_builtins.value();
        (*this).saved_baseline_batch_compilation_threshold =
            (*V8_FLAGS.p()).baseline_batch_compilation_threshold.value();
        (*this).saved_trace_baseline = (*V8_FLAGS.p()).trace_baseline.value();
        (*this).saved_trace_baseline_batch_compilation = (*V8_FLAGS.p()).trace_baseline_batch_compilation.value();
        // Internalize into a shared string table in the shared isolate
        (*this).saved_shared_strings = (*V8_FLAGS.p()).shared_strings.value();
        (*this).saved_initial_shared_heap_size = (*V8_FLAGS.p()).initial_shared_heap_size.value();
        (*this).saved_max_shared_heap_size = (*V8_FLAGS.p()).max_shared_heap_size.value();
        (*this).saved_concurrent_builtin_generation = (*V8_FLAGS.p()).concurrent_builtin_generation.value();
        // Flags for concurrent recompilation.
        (*this).saved_concurrent_recompilation = (*V8_FLAGS.p()).concurrent_recompilation.value();
        (*this).saved_trace_concurrent_recompilation = (*V8_FLAGS.p()).trace_concurrent_recompilation.value();
        (*this).saved_concurrent_recompilation_queue_length =
            (*V8_FLAGS.p()).concurrent_recompilation_queue_length.value();
        (*this).saved_concurrent_recompilation_delay = (*V8_FLAGS.p()).concurrent_recompilation_delay.value();
        (*this).saved_concurrent_recompilation_front_running =
            (*V8_FLAGS.p()).concurrent_recompilation_front_running.value();
        (*this).saved_concurrent_turbofan_max_threads = (*V8_FLAGS.p()).concurrent_turbofan_max_threads.value();
        (*this).saved_stress_concurrent_inlining = (*V8_FLAGS.p()).stress_concurrent_inlining.value();
        (*this).saved_maglev_overwrite_budget = (*V8_FLAGS.p()).maglev_overwrite_budget.value();
        (*this).saved_maglev_overwrite_osr_budget = (*V8_FLAGS.p()).maglev_overwrite_osr_budget.value();
        (*this).saved_stress_concurrent_inlining_attach_code =
            (*V8_FLAGS.p()).stress_concurrent_inlining_attach_code.value();
        (*this).saved_max_serializer_nesting = (*V8_FLAGS.p()).max_serializer_nesting.value();
        (*this).saved_trace_heap_broker_verbose = (*V8_FLAGS.p()).trace_heap_broker_verbose.value();
        (*this).saved_trace_heap_broker = (*V8_FLAGS.p()).trace_heap_broker.value();
        // Flags for stress-testing the compiler.
        (*this).saved_stress_runs = (*V8_FLAGS.p()).stress_runs.value();
        (*this).saved_deopt_every_n_times = (*V8_FLAGS.p()).deopt_every_n_times.value();
        (*this).saved_print_deopt_stress = (*V8_FLAGS.p()).print_deopt_stress.value();
        (*this).saved_disable_loop_stack_checks = (*V8_FLAGS.p()).disable_loop_stack_checks.value();
        // Flags for TurboFan.

        (*this).saved_turbofan = (*V8_FLAGS.p()).turbofan.value();
        (*this).saved_turbo_wasm_address_reassociation = (*V8_FLAGS.p()).turbo_wasm_address_reassociation.value();
        (*this).saved_concurrent_turbo_tracing = (*V8_FLAGS.p()).concurrent_turbo_tracing.value();
        (*this).saved_optimize_maglev_optimizes_to_turbofan =
            (*V8_FLAGS.p()).optimize_maglev_optimizes_to_turbofan.value();
        (*this).saved_turbo_filter = (*V8_FLAGS.p()).turbo_filter.value();
        (*this).saved_trace_turbo = (*V8_FLAGS.p()).trace_turbo.value();
        (*this).saved_trace_turbo_path = (*V8_FLAGS.p()).trace_turbo_path.value();
        (*this).saved_trace_turbo_filter = (*V8_FLAGS.p()).trace_turbo_filter.value();
        (*this).saved_trace_turbo_graph = (*V8_FLAGS.p()).trace_turbo_graph.value();
        (*this).saved_trace_turbo_scheduled = (*V8_FLAGS.p()).trace_turbo_scheduled.value();
        (*this).saved_trace_turbo_file_prefix = (*V8_FLAGS.p()).trace_turbo_file_prefix.value();
        (*this).saved_trace_turbo_cfg_file = (*V8_FLAGS.p()).trace_turbo_cfg_file.value();
        (*this).saved_trace_turbo_types = (*V8_FLAGS.p()).trace_turbo_types.value();
        (*this).saved_trace_turbo_scheduler = (*V8_FLAGS.p()).trace_turbo_scheduler.value();
        (*this).saved_trace_turbo_reduction = (*V8_FLAGS.p()).trace_turbo_reduction.value();
        (*this).saved_trace_turbo_bailouts = (*V8_FLAGS.p()).trace_turbo_bailouts.value();
        (*this).saved_trace_turbo_stack_accesses = (*V8_FLAGS.p()).trace_turbo_stack_accesses.value();
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        (*this).saved_fuzzing_and_concurrent_recompilation =
            (*V8_FLAGS.p()).fuzzing_and_concurrent_recompilation.value();
        (*this).saved_turbo_verify = (*V8_FLAGS.p()).turbo_verify.value();
        (*this).saved_turbo_verify_machine_graph = (*V8_FLAGS.p()).turbo_verify_machine_graph.value();
        (*this).saved_trace_verify_csa = (*V8_FLAGS.p()).trace_verify_csa.value();
        (*this).saved_csa_trap_on_node = (*V8_FLAGS.p()).csa_trap_on_node.value();
        (*this).saved_builtins_effects_src = (*V8_FLAGS.p()).builtins_effects_src.value();
        (*this).saved_turbo_stats = (*V8_FLAGS.p()).turbo_stats.value();
        (*this).saved_turbo_stats_nvp = (*V8_FLAGS.p()).turbo_stats_nvp.value();
        (*this).saved_turbo_stats_wasm = (*V8_FLAGS.p()).turbo_stats_wasm.value();
        (*this).saved_turbo_inlining = (*V8_FLAGS.p()).turbo_inlining.value();
        (*this).saved_forin_enumerator_holder = (*V8_FLAGS.p()).forin_enumerator_holder.value();
        (*this).saved_turbo_elide_frames = (*V8_FLAGS.p()).turbo_elide_frames.value();
        (*this).saved_max_inlined_bytecode_size = (*V8_FLAGS.p()).max_inlined_bytecode_size.value();
        // {max_inlined_bytecode_size_cumulative} and
        // {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
        // case. By being not too high, we ensure that Turbofan compilation doesn't take
        // too long.
        // Still, inlining very small functions is usually very beneficial (removes call
        // overhead, enable better load elimination and escape analysis, removes heap
        // number allocations...), so small functions usually ignore the limits above
        // and use {max_inlined_bytecode_size_small_total} instead.
        (*this).saved_max_inlined_bytecode_size_cumulative =
            (*V8_FLAGS.p()).max_inlined_bytecode_size_cumulative.value();
        (*this).saved_max_inlined_bytecode_size_absolute = (*V8_FLAGS.p()).max_inlined_bytecode_size_absolute.value();
        (*this).saved_max_inlined_bytecode_size_small_total =
            (*V8_FLAGS.p()).max_inlined_bytecode_size_small_total.value();
        (*this).saved_reserve_inline_budget_scale_factor = (*V8_FLAGS.p()).reserve_inline_budget_scale_factor.value();
        (*this).saved_max_inlined_bytecode_size_small = (*V8_FLAGS.p()).max_inlined_bytecode_size_small.value();
        (*this).saved_max_inlined_bytecode_size_small_with_heapnum_in_out =
            (*V8_FLAGS.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.value();
        (*this).saved_max_optimized_bytecode_size = (*V8_FLAGS.p()).max_optimized_bytecode_size.value();
        (*this).saved_max_maglev_optimized_bytecode_size = (*V8_FLAGS.p()).max_maglev_optimized_bytecode_size.value();
        (*this).saved_min_inlining_frequency = (*V8_FLAGS.p()).min_inlining_frequency.value();
        (*this).saved_stress_inline = (*V8_FLAGS.p()).stress_inline.value();
        (*this).saved_trace_turbo_inlining = (*V8_FLAGS.p()).trace_turbo_inlining.value();
        (*this).saved_turbo_inline_array_builtins = (*V8_FLAGS.p()).turbo_inline_array_builtins.value();
        (*this).saved_use_osr = (*V8_FLAGS.p()).use_osr.value();
        (*this).saved_maglev_osr = (*V8_FLAGS.p()).maglev_osr.value();
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        (*this).saved_max_maglev_eager_inlined_bytecode_size =
            (*V8_FLAGS.p()).max_maglev_eager_inlined_bytecode_size.value();
        (*this).saved_max_turbolev_eager_inlined_bytecode_size =
            (*V8_FLAGS.p()).max_turbolev_eager_inlined_bytecode_size.value();
        (*this).saved_concurrent_osr = (*V8_FLAGS.p()).concurrent_osr.value();
        (*this).saved_maglev_allocation_folding = (*V8_FLAGS.p()).maglev_allocation_folding.value();
        (*this).saved_maglev_escape_analysis = (*V8_FLAGS.p()).maglev_escape_analysis.value();
        (*this).saved_trace_maglev_escape_analysis = (*V8_FLAGS.p()).trace_maglev_escape_analysis.value();
        (*this).saved_trace_osr = (*V8_FLAGS.p()).trace_osr.value();
        (*this).saved_log_or_trace_osr = (*V8_FLAGS.p()).log_or_trace_osr.value();
        (*this).saved_analyze_environment_liveness = (*V8_FLAGS.p()).analyze_environment_liveness.value();
        (*this).saved_trace_environment_liveness = (*V8_FLAGS.p()).trace_environment_liveness.value();
        (*this).saved_turbo_load_elimination = (*V8_FLAGS.p()).turbo_load_elimination.value();
        (*this).saved_trace_turbo_load_elimination = (*V8_FLAGS.p()).trace_turbo_load_elimination.value();
        (*this).saved_turbo_profiling = (*V8_FLAGS.p()).turbo_profiling.value();
        (*this).saved_turbo_profiling_verbose = (*V8_FLAGS.p()).turbo_profiling_verbose.value();
        (*this).saved_turbo_profiling_output = (*V8_FLAGS.p()).turbo_profiling_output.value();
        (*this).saved_reorder_builtins = (*V8_FLAGS.p()).reorder_builtins.value();
        (*this).saved_abort_on_bad_builtin_profile_data = (*V8_FLAGS.p()).abort_on_bad_builtin_profile_data.value();
        (*this).saved_warn_about_builtin_profile_data = (*V8_FLAGS.p()).warn_about_builtin_profile_data.value();
        (*this).saved_dump_builtins_hashes_to_file = (*V8_FLAGS.p()).dump_builtins_hashes_to_file.value();
        (*this).saved_turbo_verify_allocation = (*V8_FLAGS.p()).turbo_verify_allocation.value();
        (*this).saved_turbo_move_optimization = (*V8_FLAGS.p()).turbo_move_optimization.value();
        (*this).saved_turbo_jt = (*V8_FLAGS.p()).turbo_jt.value();
        (*this).saved_turbo_loop_peeling = (*V8_FLAGS.p()).turbo_loop_peeling.value();
        (*this).saved_turbo_loop_variable = (*V8_FLAGS.p()).turbo_loop_variable.value();
        (*this).saved_turbo_loop_rotation = (*V8_FLAGS.p()).turbo_loop_rotation.value();
        (*this).saved_turbo_cf_optimization = (*V8_FLAGS.p()).turbo_cf_optimization.value();
        (*this).saved_turbo_escape = (*V8_FLAGS.p()).turbo_escape.value();
        (*this).saved_turbo_allocation_folding = (*V8_FLAGS.p()).turbo_allocation_folding.value();
        (*this).saved_turbo_instruction_scheduling = (*V8_FLAGS.p()).turbo_instruction_scheduling.value();
        (*this).saved_experimental_turbo_instruction_scheduling =
            (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling.value();
        (*this).saved_turbo_stress_instruction_scheduling = (*V8_FLAGS.p()).turbo_stress_instruction_scheduling.value();
        (*this).saved_trace_turbo_instruction_scheduling = (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.value();
        (*this).saved_turbo_store_elimination = (*V8_FLAGS.p()).turbo_store_elimination.value();
        (*this).saved_trace_store_elimination = (*V8_FLAGS.p()).trace_store_elimination.value();
        (*this).saved_turbo_rewrite_far_jumps = (*V8_FLAGS.p()).turbo_rewrite_far_jumps.value();
        (*this).saved_stress_gc_during_compilation = (*V8_FLAGS.p()).stress_gc_during_compilation.value();
        (*this).saved_turbo_fast_api_calls = (*V8_FLAGS.p()).turbo_fast_api_calls.value();
        (*this).saved_fast_api_allow_float_in_sim = (*V8_FLAGS.p()).fast_api_allow_float_in_sim.value();
        (*this).saved_turbo_inline_js_wasm_calls = (*V8_FLAGS.p()).turbo_inline_js_wasm_calls.value();
        (*this).saved_turbo_optimize_inlined_js_wasm_wrappers =
            (*V8_FLAGS.p()).turbo_optimize_inlined_js_wasm_wrappers.value();
        (*this).saved_turbo_optimize_apply = (*V8_FLAGS.p()).turbo_optimize_apply.value();
        (*this).saved_turbo_optimize_math_minmax = (*V8_FLAGS.p()).turbo_optimize_math_minmax.value();
        (*this).saved_turboshaft = (*V8_FLAGS.p()).turboshaft.value();
        (*this).saved_turboshaft_enable_debug_features = (*V8_FLAGS.p()).turboshaft_enable_debug_features.value();
        (*this).saved_turboshaft_wasm_load_elimination = (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.value();
        (*this).saved_wasm_in_js_inlining_body = (*V8_FLAGS.p()).wasm_in_js_inlining_body.value();
        (*this).saved_wasm_in_js_inlining_wrapper = (*V8_FLAGS.p()).wasm_in_js_inlining_wrapper.value();
        (*this).saved_wasm_in_js_inlining_opt = (*V8_FLAGS.p()).wasm_in_js_inlining_opt.value();
        (*this).saved_turboshaft_load_elimination = (*V8_FLAGS.p()).turboshaft_load_elimination.value();
        (*this).saved_turboshaft_loop_unrolling = (*V8_FLAGS.p()).turboshaft_loop_unrolling.value();
        (*this).saved_turboshaft_loop_optimization = (*V8_FLAGS.p()).turboshaft_loop_optimization.value();
        (*this).saved_turboshaft_random_rescheduling = (*V8_FLAGS.p()).turboshaft_random_rescheduling.value();
        (*this).saved_turboshaft_string_concat_escape_analysis =
            (*V8_FLAGS.p()).turboshaft_string_concat_escape_analysis.value();
        (*this).saved_turboshaft_max_inline_string_equal_length =
            (*V8_FLAGS.p()).turboshaft_max_inline_string_equal_length.value();
        (*this).saved_turboshaft_trusted_load_elimination = (*V8_FLAGS.p()).turboshaft_trusted_load_elimination.value();
        (*this).saved_turboshaft_typed_optimizations = (*V8_FLAGS.p()).turboshaft_typed_optimizations.value();
        (*this).saved_turbolev = (*V8_FLAGS.p()).turbolev.value();
        (*this).saved_print_turbolev_frontend = (*V8_FLAGS.p()).print_turbolev_frontend.value();
        (*this).saved_turbolev_phase_filter = (*V8_FLAGS.p()).turbolev_phase_filter.value();
        (*this).saved_print_turbolev_inline_functions = (*V8_FLAGS.p()).print_turbolev_inline_functions.value();
        (*this).saved_turbolev_future = (*V8_FLAGS.p()).turbolev_future.value();
        (*this).saved_turbolev_escape_analysis = (*V8_FLAGS.p()).turbolev_escape_analysis.value();
        (*this).saved_trace_turbolev_escape_analysis = (*V8_FLAGS.p()).trace_turbolev_escape_analysis.value();
        (*this).saved_typed_array_length_loading = (*V8_FLAGS.p()).typed_array_length_loading.value();
        (*this).saved_deduplicate_heap_number_requests = (*V8_FLAGS.p()).deduplicate_heap_number_requests.value();
        (*this).saved_profile_guided_optimization = (*V8_FLAGS.p()).profile_guided_optimization.value();
        (*this).saved_profile_guided_optimization_for_empty_feedback_vector =
            (*V8_FLAGS.p()).profile_guided_optimization_for_empty_feedback_vector.value();
        (*this).saved_invocation_count_for_early_optimization =
            (*V8_FLAGS.p()).invocation_count_for_early_optimization.value();
        (*this).saved_invocation_count_for_maglev_with_delay =
            (*V8_FLAGS.p()).invocation_count_for_maglev_with_delay.value();
        // Favor memory over execution speed.
        (*this).saved_optimize_for_size = (*V8_FLAGS.p()).optimize_for_size.value();
        (*this).saved_reopt_after_lazy_deopts = (*V8_FLAGS.p()).reopt_after_lazy_deopts.value();
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        (*this).saved_verify_get_js_builtin_state = (*V8_FLAGS.p()).verify_get_js_builtin_state.value();
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        (*this).saved_experimental_fuzzing = (*V8_FLAGS.p()).experimental_fuzzing.value();
        (*this).saved_future = (*V8_FLAGS.p()).future.value();
        (*this).saved_harmony = (*V8_FLAGS.p()).harmony.value();
        (*this).saved_js_staging = (*V8_FLAGS.p()).js_staging.value();
        (*this).saved_wasm_staging = (*V8_FLAGS.p()).wasm_staging.value();
        (*this).saved_js_shipping = (*V8_FLAGS.p()).js_shipping.value();
        (*this).saved_harmony_shipping = (*V8_FLAGS.p()).harmony_shipping.value();
        (*this).saved_harmony_shadow_realm = (*V8_FLAGS.p()).harmony_shadow_realm.value();
        (*this).saved_harmony_intl_best_fit_matcher = (*V8_FLAGS.p()).harmony_intl_best_fit_matcher.value();
        (*this).saved_js_decorators = (*V8_FLAGS.p()).js_decorators.value();
        (*this).saved_js_source_phase_imports = (*V8_FLAGS.p()).js_source_phase_imports.value();
        (*this).saved_sparkplug_inline_smi = (*V8_FLAGS.p()).sparkplug_inline_smi.value();
        (*this).saved_wasm_instruction_tracing = (*V8_FLAGS.p()).wasm_instruction_tracing.value();
        (*this).saved_wasm_shared = (*V8_FLAGS.p()).wasm_shared.value();
        (*this).saved_wasm_fp16 = (*V8_FLAGS.p()).wasm_fp16.value();
        (*this).saved_wasm_memory_control = (*V8_FLAGS.p()).wasm_memory_control.value();
        (*this).saved_wasm_wasmfx = (*V8_FLAGS.p()).wasm_wasmfx.value();
        (*this).saved_wasm_compilation_hints = (*V8_FLAGS.p()).wasm_compilation_hints.value();
        (*this).saved_wasm_growable_stacks = (*V8_FLAGS.p()).wasm_growable_stacks.value();
        (*this).saved_wasm_stringref = (*V8_FLAGS.p()).wasm_stringref.value();
        (*this).saved_wasm_imported_strings_utf8 = (*V8_FLAGS.p()).wasm_imported_strings_utf8.value();
        (*this).saved_wasm_acquire_release = (*V8_FLAGS.p()).wasm_acquire_release.value();
        (*this).saved_wasm_compact_imports = (*V8_FLAGS.p()).wasm_compact_imports.value();
        (*this).saved_js_immutable_arraybuffer = (*V8_FLAGS.p()).js_immutable_arraybuffer.value();
        (*this).saved_js_import_bytes = (*V8_FLAGS.p()).js_import_bytes.value();
        (*this).saved_js_defer_import_eval = (*V8_FLAGS.p()).js_defer_import_eval.value();
        (*this).saved_js_regexp_buffer_boundaries = (*V8_FLAGS.p()).js_regexp_buffer_boundaries.value();
        (*this).saved_always_specialize_for_script_context =
            (*V8_FLAGS.p()).always_specialize_for_script_context.value();
        (*this).saved_wasm_custom_descriptors = (*V8_FLAGS.p()).wasm_custom_descriptors.value();
        (*this).saved_wasm_revectorize = (*V8_FLAGS.p()).wasm_revectorize.value();
        (*this).saved_wasm_wide_arithmetic = (*V8_FLAGS.p()).wasm_wide_arithmetic.value();
        (*this).saved_harmony_import_attributes = (*V8_FLAGS.p()).harmony_import_attributes.value();
        (*this).saved_harmony_temporal = (*V8_FLAGS.p()).harmony_temporal.value();
        (*this).saved_js_esm_ns_reexport = (*V8_FLAGS.p()).js_esm_ns_reexport.value();
        (*this).saved_js_iterator_join = (*V8_FLAGS.p()).js_iterator_join.value();
        (*this).saved_js_iterator_sequencing = (*V8_FLAGS.p()).js_iterator_sequencing.value();
        (*this).saved_js_joint_iteration = (*V8_FLAGS.p()).js_joint_iteration.value();
        (*this).saved_js_pr_3883 = (*V8_FLAGS.p()).js_pr_3883.value();
        (*this).saved_js_iterator_includes = (*V8_FLAGS.p()).js_iterator_includes.value();
        (*this).saved_js_import_text = (*V8_FLAGS.p()).js_import_text.value();
        (*this).saved_wasm_legacy_eh = (*V8_FLAGS.p()).wasm_legacy_eh.value();
        (*this).saved_sparkplug_plus = (*V8_FLAGS.p()).sparkplug_plus.value();
        (*this).saved_homomorphic_ic = (*V8_FLAGS.p()).homomorphic_ic.value();
        (*this).saved_code_cache_source_hash_sha256 = (*V8_FLAGS.p()).code_cache_source_hash_sha256.value();
        // Non-feature flags for WebAssembly.

        (*this).saved_wasm_generic_wrapper = (*V8_FLAGS.p()).wasm_generic_wrapper.value();
        (*this).saved_wasm_unsafe_fast_api_wrapper = (*V8_FLAGS.p()).wasm_unsafe_fast_api_wrapper.value();
        (*this).saved_wasm_num_compilation_tasks = (*V8_FLAGS.p()).wasm_num_compilation_tasks.value();
        (*this).saved_trace_wasm_offheap_memory = (*V8_FLAGS.p()).trace_wasm_offheap_memory.value();
        (*this).saved_print_wasm_offheap_memory_size = (*V8_FLAGS.p()).print_wasm_offheap_memory_size.value();
        (*this).saved_wasm_test_streaming = (*V8_FLAGS.p()).wasm_test_streaming.value();
        (*this).saved_wasm_native_module_cache = (*V8_FLAGS.p()).wasm_native_module_cache.value();
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        (*this).saved_wasm_max_mem_pages = (*V8_FLAGS.p()).wasm_max_mem_pages.value();
        (*this).saved_wasm_max_table_size = (*V8_FLAGS.p()).wasm_max_table_size.value();
        (*this).saved_wasm_max_committed_code_mb = (*V8_FLAGS.p()).wasm_max_committed_code_mb.value();
        (*this).saved_wasm_max_code_space_size_mb = (*V8_FLAGS.p()).wasm_max_code_space_size_mb.value();
        (*this).saved_wasm_tier_up = (*V8_FLAGS.p()).wasm_tier_up.value();
        (*this).saved_wasm_dynamic_tiering = (*V8_FLAGS.p()).wasm_dynamic_tiering.value();
        (*this).saved_wasm_sync_tier_up = (*V8_FLAGS.p()).wasm_sync_tier_up.value();
        (*this).saved_wasm_tiering_budget = (*V8_FLAGS.p()).wasm_tiering_budget.value();
        (*this).saved_wasm_wrapper_tiering_budget = (*V8_FLAGS.p()).wasm_wrapper_tiering_budget.value();
        (*this).saved_max_wasm_functions = (*V8_FLAGS.p()).max_wasm_functions.value();
        (*this).saved_wasm_caching_threshold = (*V8_FLAGS.p()).wasm_caching_threshold.value();
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        (*this).saved_wasm_caching_hard_threshold = (*V8_FLAGS.p()).wasm_caching_hard_threshold.value();
        (*this).saved_wasm_caching_timeout_ms = (*V8_FLAGS.p()).wasm_caching_timeout_ms.value();
        (*this).saved_trace_wasm_compilation_times = (*V8_FLAGS.p()).trace_wasm_compilation_times.value();
        (*this).saved_wasm_tier_up_filter = (*V8_FLAGS.p()).wasm_tier_up_filter.value();
        (*this).saved_wasm_eager_tier_up_function = (*V8_FLAGS.p()).wasm_eager_tier_up_function.value();
        (*this).saved_stress_wasm_stack_switching = (*V8_FLAGS.p()).stress_wasm_stack_switching.value();
        (*this).saved_wasm_stack_switching_stack_size = (*V8_FLAGS.p()).wasm_stack_switching_stack_size.value();
        (*this).saved_wasm_stack_pool_capacity_mb = (*V8_FLAGS.p()).wasm_stack_pool_capacity_mb.value();
        (*this).saved_liftoff = (*V8_FLAGS.p()).liftoff.value();
        (*this).saved_liftoff_only = (*V8_FLAGS.p()).liftoff_only.value();
        (*this).saved_trace_wasm_memory = (*V8_FLAGS.p()).trace_wasm_memory.value();
        (*this).saved_trace_wasm_globals = (*V8_FLAGS.p()).trace_wasm_globals.value();
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        (*this).saved_wasm_tier_mask_for_testing = (*V8_FLAGS.p()).wasm_tier_mask_for_testing.value();
        (*this).saved_wasm_debug_mask_for_testing = (*V8_FLAGS.p()).wasm_debug_mask_for_testing.value();
        (*this).saved_wasm_pgo_to_file = (*V8_FLAGS.p()).wasm_pgo_to_file.value();
        (*this).saved_wasm_pgo_from_file = (*V8_FLAGS.p()).wasm_pgo_from_file.value();
        (*this).saved_dump_wasm_module_path = (*V8_FLAGS.p()).dump_wasm_module_path.value();
        (*this).saved_wasm_fast_api = (*V8_FLAGS.p()).wasm_fast_api.value();
        (*this).saved_wasm_assert_types = (*V8_FLAGS.p()).wasm_assert_types.value();
        (*this).saved_wasm_deopt = (*V8_FLAGS.p()).wasm_deopt.value();
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        (*this).saved_wasm_deopts_per_function_limit = (*V8_FLAGS.p()).wasm_deopts_per_function_limit.value();
        // Unsafe additions to the GC proposal for performance experiments.
        (*this).saved_wasm_assume_ref_cast_succeeds = (*V8_FLAGS.p()).wasm_assume_ref_cast_succeeds.value();
        (*this).saved_wasm_ref_cast_nop = (*V8_FLAGS.p()).wasm_ref_cast_nop.value();
        (*this).saved_wasm_skip_null_checks = (*V8_FLAGS.p()).wasm_skip_null_checks.value();
        (*this).saved_wasm_skip_bounds_checks = (*V8_FLAGS.p()).wasm_skip_bounds_checks.value();
        // Experimental variants of the Custom Descriptors prototype implementation.
        (*this).saved_wasm_js_interop = (*V8_FLAGS.p()).wasm_js_interop.value();
        (*this).saved_wasm_custom_descriptors_permitted = (*V8_FLAGS.p()).wasm_custom_descriptors_permitted.value();
        (*this).saved_wasm_merged_descriptors = (*V8_FLAGS.p()).wasm_merged_descriptors.value();
        (*this).saved_wasm_bounds_checks = (*V8_FLAGS.p()).wasm_bounds_checks.value();
        (*this).saved_wasm_stack_checks = (*V8_FLAGS.p()).wasm_stack_checks.value();
        (*this).saved_wasm_enforce_bounds_checks = (*V8_FLAGS.p()).wasm_enforce_bounds_checks.value();
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        (*this).saved_wasm_partial_oob_writes_are_noops = (*V8_FLAGS.p()).wasm_partial_oob_writes_are_noops.value();
        (*this).saved_wasm_math_intrinsics = (*V8_FLAGS.p()).wasm_math_intrinsics.value();
        (*this).saved_wasm_inlining = (*V8_FLAGS.p()).wasm_inlining.value();
        (*this).saved_wasm_inlining_budget = (*V8_FLAGS.p()).wasm_inlining_budget.value();
        (*this).saved_wasm_inlining_max_size = (*V8_FLAGS.p()).wasm_inlining_max_size.value();
        (*this).saved_wasm_inlining_factor = (*V8_FLAGS.p()).wasm_inlining_factor.value();
        (*this).saved_wasm_inlining_min_budget = (*V8_FLAGS.p()).wasm_inlining_min_budget.value();
        (*this).saved_wasm_inlining_ignore_call_counts = (*V8_FLAGS.p()).wasm_inlining_ignore_call_counts.value();
        (*this).saved_trace_wasm_inlining = (*V8_FLAGS.p()).trace_wasm_inlining.value();
        (*this).saved_trace_wasm_typer = (*V8_FLAGS.p()).trace_wasm_typer.value();
        (*this).saved_trace_wasm_simd_shuffle = (*V8_FLAGS.p()).trace_wasm_simd_shuffle.value();
        (*this).saved_wasm_inlining_call_indirect = (*V8_FLAGS.p()).wasm_inlining_call_indirect.value();
        (*this).saved_wasm_bulkmem_inlining = (*V8_FLAGS.p()).wasm_bulkmem_inlining.value();
        (*this).saved_wasm_loop_unrolling = (*V8_FLAGS.p()).wasm_loop_unrolling.value();
        (*this).saved_wasm_random_rescheduling = (*V8_FLAGS.p()).wasm_random_rescheduling.value();
        (*this).saved_wasm_loop_peeling = (*V8_FLAGS.p()).wasm_loop_peeling.value();
        (*this).saved_wasm_loop_peeling_max_size = (*V8_FLAGS.p()).wasm_loop_peeling_max_size.value();
        (*this).saved_trace_wasm_loop_peeling = (*V8_FLAGS.p()).trace_wasm_loop_peeling.value();
        (*this).saved_wasm_fuzzer_gen_test = (*V8_FLAGS.p()).wasm_fuzzer_gen_test.value();
        (*this).saved_print_wasm_code = (*V8_FLAGS.p()).print_wasm_code.value();
        (*this).saved_print_wasm_code_function_index = (*V8_FLAGS.p()).print_wasm_code_function_index.value();
        (*this).saved_print_wasm_stub_code = (*V8_FLAGS.p()).print_wasm_stub_code.value();
        (*this).saved_wasm_lazy_compilation = (*V8_FLAGS.p()).wasm_lazy_compilation.value();
        (*this).saved_wasm_code_gc = (*V8_FLAGS.p()).wasm_code_gc.value();
        (*this).saved_trace_wasm_code_gc = (*V8_FLAGS.p()).trace_wasm_code_gc.value();
        (*this).saved_stress_wasm_code_gc = (*V8_FLAGS.p()).stress_wasm_code_gc.value();
        (*this).saved_wasm_max_initial_code_space_reservation =
            (*V8_FLAGS.p()).wasm_max_initial_code_space_reservation.value();
        (*this).saved_stress_wasm_memory_moving = (*V8_FLAGS.p()).stress_wasm_memory_moving.value();
        (*this).saved_flush_liftoff_code = (*V8_FLAGS.p()).flush_liftoff_code.value();
        (*this).saved_stress_branch_hinting = (*V8_FLAGS.p()).stress_branch_hinting.value();
        (*this).saved_wasm_max_module_size = (*V8_FLAGS.p()).wasm_max_module_size.value();
        (*this).saved_wasm_disassembly_max_mb = (*V8_FLAGS.p()).wasm_disassembly_max_mb.value();
        (*this).saved_wasm_capi_thread_pool_size = (*V8_FLAGS.p()).wasm_capi_thread_pool_size.value();
        (*this).saved_trace_wasm = (*V8_FLAGS.p()).trace_wasm.value();
        // Flags for WASM SIMD256 revectorize

        (*this).saved_trace_wasm_revectorize = (*V8_FLAGS.p()).trace_wasm_revectorize.value();
        (*this).saved_wasm_memory64_trap_handling = (*V8_FLAGS.p()).wasm_memory64_trap_handling.value();
        (*this).saved_wasm_jitless_if_available_for_testing =
            (*V8_FLAGS.p()).wasm_jitless_if_available_for_testing.value();
        (*this).saved_wasm_allow_mixed_eh_for_testing = (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing.value();
        (*this).saved_wasm_code_coverage = (*V8_FLAGS.p()).wasm_code_coverage.value();
        (*this).saved_trace_wasm_compilation_hints = (*V8_FLAGS.p()).trace_wasm_compilation_hints.value();
        (*this).saved_wasm_generate_compilation_hints = (*V8_FLAGS.p()).wasm_generate_compilation_hints.value();
        (*this).saved_trace_wasm_generate_compilation_hints =
            (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.value();
        (*this).saved_stress_sampling_allocation_profiler = (*V8_FLAGS.p()).stress_sampling_allocation_profiler.value();
        // Garbage collections flags.
        (*this).saved_lazy_new_space_shrinking = (*V8_FLAGS.p()).lazy_new_space_shrinking.value();
        (*this).saved_min_semi_space_size = (*V8_FLAGS.p()).min_semi_space_size.value();
        (*this).saved_max_semi_space_size = (*V8_FLAGS.p()).max_semi_space_size.value();
        (*this).saved_semi_space_growth_factor = (*V8_FLAGS.p()).semi_space_growth_factor.value();
        (*this).saved_max_old_space_size = (*V8_FLAGS.p()).max_old_space_size.value();
        (*this).saved_max_heap_size = (*V8_FLAGS.p()).max_heap_size.value();
        (*this).saved_initial_heap_size = (*V8_FLAGS.p()).initial_heap_size.value();
        (*this).saved_initial_old_space_size = (*V8_FLAGS.p()).initial_old_space_size.value();
        (*this).saved_preconfigured_old_space_size = (*V8_FLAGS.p()).preconfigured_old_space_size.value();
        (*this).saved_gc_global = (*V8_FLAGS.p()).gc_global.value();
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        (*this).saved_random_gc_interval = (*V8_FLAGS.p()).random_gc_interval.value();
        (*this).saved_gc_interval = (*V8_FLAGS.p()).gc_interval.value();
        (*this).saved_cppgc_random_gc_interval = (*V8_FLAGS.p()).cppgc_random_gc_interval.value();
        (*this).saved_dispatch_table_gc_interval = (*V8_FLAGS.p()).dispatch_table_gc_interval.value();
        (*this).saved_retain_maps_for_n_gc = (*V8_FLAGS.p()).retain_maps_for_n_gc.value();
        (*this).saved_trace_gc = (*V8_FLAGS.p()).trace_gc.value();
        (*this).saved_trace_gc_nvp = (*V8_FLAGS.p()).trace_gc_nvp.value();
        (*this).saved_trace_gc_ignore_scavenger = (*V8_FLAGS.p()).trace_gc_ignore_scavenger.value();
        (*this).saved_trace_memory_reducer = (*V8_FLAGS.p()).trace_memory_reducer.value();
        (*this).saved_trace_gc_verbose = (*V8_FLAGS.p()).trace_gc_verbose.value();
        (*this).saved_trace_gc_freelists = (*V8_FLAGS.p()).trace_gc_freelists.value();
        (*this).saved_trace_gc_freelists_verbose = (*V8_FLAGS.p()).trace_gc_freelists_verbose.value();
        (*this).saved_trace_gc_heap_layout = (*V8_FLAGS.p()).trace_gc_heap_layout.value();
        (*this).saved_trace_gc_heap_layout_ignore_minor_gc =
            (*V8_FLAGS.p()).trace_gc_heap_layout_ignore_minor_gc.value();
        (*this).saved_trace_evacuation_candidates = (*V8_FLAGS.p()).trace_evacuation_candidates.value();
        (*this).saved_trace_pending_allocations = (*V8_FLAGS.p()).trace_pending_allocations.value();
        (*this).saved_trace_allocation_stack_interval = (*V8_FLAGS.p()).trace_allocation_stack_interval.value();
        (*this).saved_trace_duplicate_threshold_kb = (*V8_FLAGS.p()).trace_duplicate_threshold_kb.value();
        (*this).saved_trace_fragmentation = (*V8_FLAGS.p()).trace_fragmentation.value();
        (*this).saved_trace_fragmentation_verbose = (*V8_FLAGS.p()).trace_fragmentation_verbose.value();
        (*this).saved_minor_ms_trace_fragmentation = (*V8_FLAGS.p()).minor_ms_trace_fragmentation.value();
        (*this).saved_trace_evacuation = (*V8_FLAGS.p()).trace_evacuation.value();
        (*this).saved_trace_mutator_utilization = (*V8_FLAGS.p()).trace_mutator_utilization.value();
        (*this).saved_incremental_marking = (*V8_FLAGS.p()).incremental_marking.value();
        (*this).saved_incremental_marking_task = (*V8_FLAGS.p()).incremental_marking_task.value();
        (*this).saved_incremental_marking_soft_trigger = (*V8_FLAGS.p()).incremental_marking_soft_trigger.value();
        (*this).saved_incremental_marking_hard_trigger = (*V8_FLAGS.p()).incremental_marking_hard_trigger.value();
        (*this).saved_incremental_marking_unified_schedule =
            (*V8_FLAGS.p()).incremental_marking_unified_schedule.value();
        (*this).saved_trace_unmapper = (*V8_FLAGS.p()).trace_unmapper.value();
        (*this).saved_parallel_scavenge = (*V8_FLAGS.p()).parallel_scavenge.value();
        (*this).saved_minor_gc_task = (*V8_FLAGS.p()).minor_gc_task.value();
        (*this).saved_minor_gc_task_trigger = (*V8_FLAGS.p()).minor_gc_task_trigger.value();
        (*this).saved_minor_gc_task_with_lower_priority = (*V8_FLAGS.p()).minor_gc_task_with_lower_priority.value();
        (*this).saved_trace_parallel_scavenge = (*V8_FLAGS.p()).trace_parallel_scavenge.value();
        (*this).saved_cppgc_young_generation = (*V8_FLAGS.p()).cppgc_young_generation.value();
        (*this).saved_optimize_gc_for_battery = (*V8_FLAGS.p()).optimize_gc_for_battery.value();
        (*this).saved_concurrent_marking = (*V8_FLAGS.p()).concurrent_marking.value();
        (*this).saved_concurrent_marking_max_worker_num = (*V8_FLAGS.p()).concurrent_marking_max_worker_num.value();
        (*this).saved_concurrent_array_buffer_sweeping = (*V8_FLAGS.p()).concurrent_array_buffer_sweeping.value();
        (*this).saved_stress_concurrent_allocation = (*V8_FLAGS.p()).stress_concurrent_allocation.value();
        (*this).saved_parallel_marking = (*V8_FLAGS.p()).parallel_marking.value();
        (*this).saved_ephemeron_fixpoint_iterations = (*V8_FLAGS.p()).ephemeron_fixpoint_iterations.value();
        (*this).saved_trace_concurrent_marking = (*V8_FLAGS.p()).trace_concurrent_marking.value();
        (*this).saved_concurrent_sweeping = (*V8_FLAGS.p()).concurrent_sweeping.value();
        (*this).saved_parallel_compaction = (*V8_FLAGS.p()).parallel_compaction.value();
        (*this).saved_parallel_pointer_update = (*V8_FLAGS.p()).parallel_pointer_update.value();
        (*this).saved_parallel_gc_clearing = (*V8_FLAGS.p()).parallel_gc_clearing.value();
        (*this).saved_detect_ineffective_gcs_near_heap_limit =
            (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit.value();
        (*this).saved_enforce_global_heap_limit = (*V8_FLAGS.p()).enforce_global_heap_limit.value();
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::MAX_BYTE_LENGTH.
        (*this).saved_maximum_global_heap_limit_factor = (*V8_FLAGS.p()).maximum_global_heap_limit_factor.value();
        (*this).saved_ineffective_gc_size_threshold = (*V8_FLAGS.p()).ineffective_gc_size_threshold.value();
        (*this).saved_ineffective_gc_mutator_utilization_threshold =
            (*V8_FLAGS.p()).ineffective_gc_mutator_utilization_threshold.value();
        (*this).saved_trace_incremental_marking = (*V8_FLAGS.p()).trace_incremental_marking.value();
        (*this).saved_print_gc_clearing_dependency_graph = (*V8_FLAGS.p()).print_gc_clearing_dependency_graph.value();
        (*this).saved_trace_stress_marking = (*V8_FLAGS.p()).trace_stress_marking.value();
        (*this).saved_trace_stress_scavenge = (*V8_FLAGS.p()).trace_stress_scavenge.value();
        (*this).saved_track_gc_object_stats = (*V8_FLAGS.p()).track_gc_object_stats.value();
        (*this).saved_trace_gc_object_stats = (*V8_FLAGS.p()).trace_gc_object_stats.value();
        (*this).saved_trace_zone_stats = (*V8_FLAGS.p()).trace_zone_stats.value();
        (*this).saved_zone_stats_tolerance = (*V8_FLAGS.p()).zone_stats_tolerance.value();
        (*this).saved_trace_zone_type_stats = (*V8_FLAGS.p()).trace_zone_type_stats.value();
        (*this).saved_gc_stats = (*V8_FLAGS.p()).gc_stats.value();
        (*this).saved_trace_gc_object_stats_all_objects = (*V8_FLAGS.p()).trace_gc_object_stats_all_objects.value();
        (*this).saved_track_detached_contexts = (*V8_FLAGS.p()).track_detached_contexts.value();
        (*this).saved_trace_detached_contexts = (*V8_FLAGS.p()).trace_detached_contexts.value();
        (*this).saved_safepoint_bump_qos_class = (*V8_FLAGS.p()).safepoint_bump_qos_class.value();
        (*this).saved_freeze_forces_marking_finalization = (*V8_FLAGS.p()).freeze_forces_marking_finalization.value();
        (*this).saved_move_object_start = (*V8_FLAGS.p()).move_object_start.value();
        (*this).saved_memory_reducer = (*V8_FLAGS.p()).memory_reducer.value();
        (*this).saved_memory_reducer_for_small_heaps = (*V8_FLAGS.p()).memory_reducer_for_small_heaps.value();
        (*this).saved_memory_reducer_gc_count = (*V8_FLAGS.p()).memory_reducer_gc_count.value();
        (*this).saved_memory_reducer_delay_ms = (*V8_FLAGS.p()).memory_reducer_delay_ms.value();
        (*this).saved_gc_memory_reducer_start_delay_ms = (*V8_FLAGS.p()).gc_memory_reducer_start_delay_ms.value();
        (*this).saved_memory_reducer_limit_based = (*V8_FLAGS.p()).memory_reducer_limit_based.value();
        (*this).saved_external_memory_max_growing_factor = (*V8_FLAGS.p()).external_memory_max_growing_factor.value();
        (*this).saved_external_memory_max_reasonable_size = (*V8_FLAGS.p()).external_memory_max_reasonable_size.value();
        (*this).saved_sqrt_allocation_limits = (*V8_FLAGS.p()).sqrt_allocation_limits.value();
        (*this).saved_sqrt_allocation_limits_factor = (*V8_FLAGS.p()).sqrt_allocation_limits_factor.value();
        (*this).saved_sqrt_allocation_limits_slow_factor = (*V8_FLAGS.p()).sqrt_allocation_limits_slow_factor.value();
        (*this).saved_sqrt_allocation_limits_minimal_factor =
            (*V8_FLAGS.p()).sqrt_allocation_limits_minimal_factor.value();
        (*this).saved_sqrt_allocation_limits_min_growing_factor =
            (*V8_FLAGS.p()).sqrt_allocation_limits_min_growing_factor.value();
        (*this).saved_sqrt_allocation_limits_max_growing_factor =
            (*V8_FLAGS.p()).sqrt_allocation_limits_max_growing_factor.value();
        (*this).saved_gc_speed_uses_counters = (*V8_FLAGS.p()).gc_speed_uses_counters.value();
        (*this).saved_heap_growing_percent = (*V8_FLAGS.p()).heap_growing_percent.value();
        (*this).saved_v8_os_page_size = (*V8_FLAGS.p()).v8_os_page_size.value();
        (*this).saved_allocation_buffer_parking = (*V8_FLAGS.p()).allocation_buffer_parking.value();
        (*this).saved_compact = (*V8_FLAGS.p()).compact.value();
        (*this).saved_compact_code_space = (*V8_FLAGS.p()).compact_code_space.value();
        (*this).saved_compact_on_every_full_gc = (*V8_FLAGS.p()).compact_on_every_full_gc.value();
        (*this).saved_compaction_on_regular_gcs = (*V8_FLAGS.p()).compaction_on_regular_gcs.value();
        (*this).saved_compact_with_stack = (*V8_FLAGS.p()).compact_with_stack.value();
        (*this).saved_compaction_max_evacuated_bytes_mb = (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb.value();
        (*this).saved_compaction_max_evacuated_bytes_mb_for_reduce_memory =
            (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.value();
        (*this).saved_compaction_max_evacuated_bytes_mb_for_optimize_memory =
            (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory.value();
        (*this).saved_compaction_target_fragmentation_percent_for_reduce_memory =
            (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_reduce_memory.value();
        (*this).saved_compaction_target_fragmentation_percent_for_optimize_memory =
            (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_optimize_memory.value();
        (*this).saved_shortcut_strings_with_stack = (*V8_FLAGS.p()).shortcut_strings_with_stack.value();
        (*this).saved_stress_compaction = (*V8_FLAGS.p()).stress_compaction.value();
        (*this).saved_resize_large_object = (*V8_FLAGS.p()).resize_large_object.value();
        (*this).saved_stress_compaction_random = (*V8_FLAGS.p()).stress_compaction_random.value();
        (*this).saved_stress_descriptor_array_trimming = (*V8_FLAGS.p()).stress_descriptor_array_trimming.value();
        (*this).saved_flush_baseline_code = (*V8_FLAGS.p()).flush_baseline_code.value();
        (*this).saved_flush_bytecode = (*V8_FLAGS.p()).flush_bytecode.value();
        (*this).saved_bytecode_old_time = (*V8_FLAGS.p()).bytecode_old_time.value();
        (*this).saved_stress_flush_code = (*V8_FLAGS.p()).stress_flush_code.value();
        (*this).saved_trace_flush_code = (*V8_FLAGS.p()).trace_flush_code.value();
        (*this).saved_use_marking_progress_bar = (*V8_FLAGS.p()).use_marking_progress_bar.value();
        (*this).saved_fixed_margin_for_input_handling = (*V8_FLAGS.p()).fixed_margin_for_input_handling.value();
        (*this).saved_optimize_for_input_handling = (*V8_FLAGS.p()).optimize_for_input_handling.value();
        (*this).saved_stress_per_context_marking_worklist = (*V8_FLAGS.p()).stress_per_context_marking_worklist.value();
        (*this).saved_stress_incremental_marking = (*V8_FLAGS.p()).stress_incremental_marking.value();
        (*this).saved_memory_pool = (*V8_FLAGS.p()).memory_pool.value();
        (*this).saved_memory_pool_share_memory_on_teardown =
            (*V8_FLAGS.p()).memory_pool_share_memory_on_teardown.value();
        (*this).saved_memory_pool_release_on_malloc_failures =
            (*V8_FLAGS.p()).memory_pool_release_on_malloc_failures.value();
        (*this).saved_memory_pool_timeout = (*V8_FLAGS.p()).memory_pool_timeout.value();
        (*this).saved_large_page_pool = (*V8_FLAGS.p()).large_page_pool.value();
        (*this).saved_max_large_page_pool_size = (*V8_FLAGS.p()).max_large_page_pool_size.value();
        (*this).saved_managed_zone_memory = (*V8_FLAGS.p()).managed_zone_memory.value();
        (*this).saved_managed_zone_memory_for_isolate_independent_memory =
            (*V8_FLAGS.p()).managed_zone_memory_for_isolate_independent_memory.value();
        (*this).saved_fuzzer_gc_analysis = (*V8_FLAGS.p()).fuzzer_gc_analysis.value();
        (*this).saved_stress_marking = (*V8_FLAGS.p()).stress_marking.value();
        (*this).saved_stress_scavenge = (*V8_FLAGS.p()).stress_scavenge.value();
        (*this).saved_reclaim_unmodified_wrappers = (*V8_FLAGS.p()).reclaim_unmodified_wrappers.value();
        (*this).saved_parallel_reclaim_unmodified_wrappers =
            (*V8_FLAGS.p()).parallel_reclaim_unmodified_wrappers.value();
        (*this).saved_concurrent_marking_high_priority_threads =
            (*V8_FLAGS.p()).concurrent_marking_high_priority_threads.value();
        (*this).saved_disable_abortjs = (*V8_FLAGS.p()).disable_abortjs.value();
        (*this).saved_randomize_all_allocations = (*V8_FLAGS.p()).randomize_all_allocations.value();
        (*this).saved_manual_evacuation_candidates_selection =
            (*V8_FLAGS.p()).manual_evacuation_candidates_selection.value();
        (*this).saved_clear_free_memory = (*V8_FLAGS.p()).clear_free_memory.value();
        (*this).saved_idle_gc_on_context_disposal = (*V8_FLAGS.p()).idle_gc_on_context_disposal.value();
        (*this).saved_trace_context_disposal = (*V8_FLAGS.p()).trace_context_disposal.value();
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        (*this).saved_cppheap_incremental_marking = (*V8_FLAGS.p()).cppheap_incremental_marking.value();
        (*this).saved_cppheap_concurrent_marking = (*V8_FLAGS.p()).cppheap_concurrent_marking.value();
        (*this).saved_memory_balancer = (*V8_FLAGS.p()).memory_balancer.value();
        (*this).saved_memory_balancer_c_value = (*V8_FLAGS.p()).memory_balancer_c_value.value();
        (*this).saved_trace_memory_balancer = (*V8_FLAGS.p()).trace_memory_balancer.value();
        (*this).saved_enable_sse3 = (*V8_FLAGS.p()).enable_sse3.value();
        (*this).saved_enable_ssse3 = (*V8_FLAGS.p()).enable_ssse3.value();
        (*this).saved_enable_sse4_1 = (*V8_FLAGS.p()).enable_sse4_1.value();
        (*this).saved_enable_sse4_2 = (*V8_FLAGS.p()).enable_sse4_2.value();
        (*this).saved_enable_sahf = (*V8_FLAGS.p()).enable_sahf.value();
        (*this).saved_enable_avx = (*V8_FLAGS.p()).enable_avx.value();
        (*this).saved_enable_avx2 = (*V8_FLAGS.p()).enable_avx2.value();
        (*this).saved_enable_avx_vnni = (*V8_FLAGS.p()).enable_avx_vnni.value();
        (*this).saved_enable_avx_vnni_int8 = (*V8_FLAGS.p()).enable_avx_vnni_int8.value();
        (*this).saved_enable_fma3 = (*V8_FLAGS.p()).enable_fma3.value();
        (*this).saved_enable_f16c = (*V8_FLAGS.p()).enable_f16c.value();
        (*this).saved_enable_bmi1 = (*V8_FLAGS.p()).enable_bmi1.value();
        (*this).saved_enable_bmi2 = (*V8_FLAGS.p()).enable_bmi2.value();
        (*this).saved_enable_lzcnt = (*V8_FLAGS.p()).enable_lzcnt.value();
        (*this).saved_enable_popcnt = (*V8_FLAGS.p()).enable_popcnt.value();
        (*this).saved_arm_arch = (*V8_FLAGS.p()).arm_arch.value();
        (*this).saved_force_long_branches = (*V8_FLAGS.p()).force_long_branches.value();
        (*this).saved_mcpu = (*V8_FLAGS.p()).mcpu.value();
        (*this).saved_partial_constant_pool = (*V8_FLAGS.p()).partial_constant_pool.value();
        (*this).saved_sim_arm64_optional_features = (*V8_FLAGS.p()).sim_arm64_optional_features.value();
        (*this).saved_sim_arm64_tbi = (*V8_FLAGS.p()).sim_arm64_tbi.value();
        (*this).saved_intel_jcc_erratum_mitigation = (*V8_FLAGS.p()).intel_jcc_erratum_mitigation.value();
        // Controlling source positions for Torque/CSA code.
        (*this).saved_enable_source_at_csa_bind = (*V8_FLAGS.p()).enable_source_at_csa_bind.value();
        // Deprecated ARM flags (replaced by arm_arch).
        (*this).saved_enable_armv7 = (*V8_FLAGS.p()).enable_armv7.value();
        (*this).saved_enable_vfp3 = (*V8_FLAGS.p()).enable_vfp3.value();
        (*this).saved_enable_32dregs = (*V8_FLAGS.p()).enable_32dregs.value();
        (*this).saved_enable_neon = (*V8_FLAGS.p()).enable_neon.value();
        (*this).saved_enable_sudiv = (*V8_FLAGS.p()).enable_sudiv.value();
        (*this).saved_enable_armv8 = (*V8_FLAGS.p()).enable_armv8.value();
        // regexp-macro-assembler-*.cc
        (*this).saved_enable_regexp_unaligned_accesses = (*V8_FLAGS.p()).enable_regexp_unaligned_accesses.value();
        // api.cc
        (*this).saved_script_streaming = (*V8_FLAGS.p()).script_streaming.value();
        (*this).saved_stress_background_compile = (*V8_FLAGS.p()).stress_background_compile.value();
        (*this).saved_concurrent_cache_deserialization = (*V8_FLAGS.p()).concurrent_cache_deserialization.value();
        (*this).saved_merge_background_deserialized_script_with_compilation_cache =
            (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache.value();
        (*this).saved_verify_code_merge = (*V8_FLAGS.p()).verify_code_merge.value();
        // bootstrapper.cc
        (*this).saved_expose_gc = (*V8_FLAGS.p()).expose_gc.value();
        (*this).saved_expose_gc_as = (*V8_FLAGS.p()).expose_gc_as.value();
        (*this).saved_expose_externalize_string = (*V8_FLAGS.p()).expose_externalize_string.value();
        (*this).saved_expose_statistics = (*V8_FLAGS.p()).expose_statistics.value();
        (*this).saved_expose_trigger_failure = (*V8_FLAGS.p()).expose_trigger_failure.value();
        (*this).saved_stack_trace_limit = (*V8_FLAGS.p()).stack_trace_limit.value();
        (*this).saved_builtins_in_stack_traces = (*V8_FLAGS.p()).builtins_in_stack_traces.value();
        (*this).saved_experimental_stack_trace_frames = (*V8_FLAGS.p()).experimental_stack_trace_frames.value();
        (*this).saved_disallow_code_generation_from_strings =
            (*V8_FLAGS.p()).disallow_code_generation_from_strings.value();
        (*this).saved_expose_async_hooks = (*V8_FLAGS.p()).expose_async_hooks.value();
        (*this).saved_expose_cputracemark_as = (*V8_FLAGS.p()).expose_cputracemark_as.value();
        (*this).saved_experimental_report_exceptions_from_callbacks =
            (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks.value();
        // builtins.cc
        (*this).saved_allow_unsafe_function_constructor = (*V8_FLAGS.p()).allow_unsafe_function_constructor.value();
        (*this).saved_force_slow_path = (*V8_FLAGS.p()).force_slow_path.value();
        (*this).saved_test_small_max_function_context_stub_size =
            (*V8_FLAGS.p()).test_small_max_function_context_stub_size.value();
        (*this).saved_fast_api_indexof = (*V8_FLAGS.p()).fast_api_indexof.value();
        (*this).saved_fast_api_iterable_to_list = (*V8_FLAGS.p()).fast_api_iterable_to_list.value();
        (*this).saved_inline_new = (*V8_FLAGS.p()).inline_new.value();
        // bytecode-generator.cc
        (*this).saved_switch_table_spread_threshold = (*V8_FLAGS.p()).switch_table_spread_threshold.value();
        (*this).saved_switch_table_min_cases = (*V8_FLAGS.p()).switch_table_min_cases.value();
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        (*this).saved_stress_lazy_compilation = (*V8_FLAGS.p()).stress_lazy_compilation.value();
        // codegen-ia32.cc / codegen-arm.cc
        (*this).saved_trace = (*V8_FLAGS.p()).trace.value();
        // codegen.cc
        (*this).saved_lazy = (*V8_FLAGS.p()).lazy.value();
        (*this).saved_lazy_eval = (*V8_FLAGS.p()).lazy_eval.value();
        (*this).saved_lazy_streaming = (*V8_FLAGS.p()).lazy_streaming.value();
        (*this).saved_max_lazy = (*V8_FLAGS.p()).max_lazy.value();
        (*this).saved_compile_hints_magic = (*V8_FLAGS.p()).compile_hints_magic.value();
        (*this).saved_trace_opt = (*V8_FLAGS.p()).trace_opt.value();
        (*this).saved_trace_opt_status = (*V8_FLAGS.p()).trace_opt_status.value();
        (*this).saved_trace_opt_verbose = (*V8_FLAGS.p()).trace_opt_verbose.value();
        (*this).saved_trace_opt_stats = (*V8_FLAGS.p()).trace_opt_stats.value();
        (*this).saved_trace_deopt = (*V8_FLAGS.p()).trace_deopt.value();
        (*this).saved_log_deopt = (*V8_FLAGS.p()).log_deopt.value();
        (*this).saved_trace_deopt_verbose = (*V8_FLAGS.p()).trace_deopt_verbose.value();
        (*this).saved_trace_file_names = (*V8_FLAGS.p()).trace_file_names.value();
        (*this).saved_always_osr = (*V8_FLAGS.p()).always_osr.value();
        (*this).saved_trace_serializer = (*V8_FLAGS.p()).trace_serializer.value();
        // Dumpling flags end.
        // compilation-cache.cc
        (*this).saved_compilation_cache = (*V8_FLAGS.p()).compilation_cache.value();
        (*this).saved_cache_prototype_transitions = (*V8_FLAGS.p()).cache_prototype_transitions.value();
        // lazy-compile-dispatcher.cc
        (*this).saved_lazy_compile_dispatcher = (*V8_FLAGS.p()).lazy_compile_dispatcher.value();
        (*this).saved_lazy_compile_dispatcher_max_threads = (*V8_FLAGS.p()).lazy_compile_dispatcher_max_threads.value();
        (*this).saved_trace_compiler_dispatcher = (*V8_FLAGS.p()).trace_compiler_dispatcher.value();
        (*this).saved_parallel_compile_tasks_for_eager_toplevel =
            (*V8_FLAGS.p()).parallel_compile_tasks_for_eager_toplevel.value();
        (*this).saved_parallel_compile_tasks_for_lazy = (*V8_FLAGS.p()).parallel_compile_tasks_for_lazy.value();
        // cpu-profiler.cc
        (*this).saved_cpu_profiler_sampling_interval = (*V8_FLAGS.p()).cpu_profiler_sampling_interval.value();
        // debugger
        (*this).saved_simulator_debugger = (*V8_FLAGS.p()).simulator_debugger.value();
        (*this).saved_trace_side_effect_free_debug_evaluate =
            (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.value();
        (*this).saved_hard_abort = (*V8_FLAGS.p()).hard_abort.value();
        // disassembler
        (*this).saved_log_colour = (*V8_FLAGS.p()).log_colour.value();
        // inspector
        (*this).saved_expose_inspector_scripts = (*V8_FLAGS.p()).expose_inspector_scripts.value();
        // execution.cc
        //
        // Note: the value of this flag may not match what is actually available. In
        // particular, on MacOS, so-called "secondary threads" only get 512kB by
        // default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
        // Blink's V8Initializer::InitializeWorker function for a place where custom
        // thread stack sizes are configured.
        //
        // In other words, be careful about using this process-wide flag.
        (*this).saved_stack_size = (*V8_FLAGS.p()).stack_size.value();
        // frames.cc
        (*this).saved_max_stack_trace_source_length = (*V8_FLAGS.p()).max_stack_trace_source_length.value();
        // execution.cc, messages.cc
        (*this).saved_clear_exceptions_on_js_entry = (*V8_FLAGS.p()).clear_exceptions_on_js_entry.value();
        (*this).saved_use_original_message_for_stack_trace =
            (*V8_FLAGS.p()).use_original_message_for_stack_trace.value();
        // counters.cc
        (*this).saved_histogram_interval = (*V8_FLAGS.p()).histogram_interval.value();
        // heap-snapshot-generator.cc
        (*this).saved_heap_profiler_trace_objects = (*V8_FLAGS.p()).heap_profiler_trace_objects.value();
        (*this).saved_heap_profiler_use_embedder_graph = (*V8_FLAGS.p()).heap_profiler_use_embedder_graph.value();
        (*this).saved_heap_snapshot_on_oom = (*V8_FLAGS.p()).heap_snapshot_on_oom.value();
        (*this).saved_heap_snapshot_path = (*V8_FLAGS.p()).heap_snapshot_path.value();
        (*this).saved_heap_snapshot_on_gc = (*V8_FLAGS.p()).heap_snapshot_on_gc.value();
        (*this).saved_heap_snapshot_string_limit = (*V8_FLAGS.p()).heap_snapshot_string_limit.value();
        (*this).saved_profile_heap_snapshot = (*V8_FLAGS.p()).profile_heap_snapshot.value();
        // sampling-heap-profiler.cc
        (*this).saved_sampling_heap_profiler_suppress_randomness =
            (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness.value();
        // ic.cc
        (*this).saved_log_ic = (*V8_FLAGS.p()).log_ic.value();
        (*this).saved_max_valid_polymorphic_map_count = (*V8_FLAGS.p()).max_valid_polymorphic_map_count.value();
        (*this).saved_clone_object_sidestep_transitions = (*V8_FLAGS.p()).clone_object_sidestep_transitions.value();
        // map-inl.h
        (*this).saved_fast_properties_soft_limit = (*V8_FLAGS.p()).fast_properties_soft_limit.value();
        (*this).saved_native_code_counters = (*V8_FLAGS.p()).native_code_counters.value();
        (*this).saved_super_ic = (*V8_FLAGS.p()).super_ic.value();
        (*this).saved_mega_dom_ic = (*V8_FLAGS.p()).mega_dom_ic.value();
        (*this).saved_homomorphic_ic_count = (*V8_FLAGS.p()).homomorphic_ic_count.value();
        // objects.cc
        (*this).saved_trace_prototype_users = (*V8_FLAGS.p()).trace_prototype_users.value();
        (*this).saved_trace_for_in_enumerate = (*V8_FLAGS.p()).trace_for_in_enumerate.value();
        (*this).saved_log_maps = (*V8_FLAGS.p()).log_maps.value();
        (*this).saved_log_maps_details = (*V8_FLAGS.p()).log_maps_details.value();
        // parser.cc
        (*this).saved_allow_natives_syntax = (*V8_FLAGS.p()).allow_natives_syntax.value();
        (*this).saved_allow_natives_for_differential_fuzzing =
            (*V8_FLAGS.p()).allow_natives_for_differential_fuzzing.value();
        (*this).saved_parse_only = (*V8_FLAGS.p()).parse_only.value();
        // isolate.cc
        (*this).saved_async_stack_traces = (*V8_FLAGS.p()).async_stack_traces.value();
        (*this).saved_stack_trace_on_illegal = (*V8_FLAGS.p()).stack_trace_on_illegal.value();
        (*this).saved_abort_on_uncaught_exception = (*V8_FLAGS.p()).abort_on_uncaught_exception.value();
        (*this).saved_correctness_fuzzer_suppressions = (*V8_FLAGS.p()).correctness_fuzzer_suppressions.value();
        (*this).saved_correctness_fuzzer_cross_arch_suppressions =
            (*V8_FLAGS.p()).correctness_fuzzer_cross_arch_suppressions.value();
        (*this).saved_rehash_snapshot = (*V8_FLAGS.p()).rehash_snapshot.value();
        (*this).saved_hash_seed = (*V8_FLAGS.p()).hash_seed.value();
        (*this).saved_random_seed = (*V8_FLAGS.p()).random_seed.value();
        (*this).saved_fuzzer_random_seed = (*V8_FLAGS.p()).fuzzer_random_seed.value();
        (*this).saved_hashes_collide = (*V8_FLAGS.p()).hashes_collide.value();
        (*this).saved_trace_rail = (*V8_FLAGS.p()).trace_rail.value();
        (*this).saved_print_all_exceptions = (*V8_FLAGS.p()).print_all_exceptions.value();
        (*this).saved_adjust_os_scheduling_parameters = (*V8_FLAGS.p()).adjust_os_scheduling_parameters.value();
        (*this).saved_experimental_flush_embedded_blob_icache =
            (*V8_FLAGS.p()).experimental_flush_embedded_blob_icache.value();
        // Flags for short builtin calls feature

        (*this).saved_short_builtin_calls = (*V8_FLAGS.p()).short_builtin_calls.value();
        (*this).saved_trace_code_range_allocation = (*V8_FLAGS.p()).trace_code_range_allocation.value();
        (*this).saved_better_code_range_allocation = (*V8_FLAGS.p()).better_code_range_allocation.value();
        (*this).saved_abort_on_far_code_range = (*V8_FLAGS.p()).abort_on_far_code_range.value();
        // runtime.cc
        (*this).saved_runtime_call_stats = (*V8_FLAGS.p()).runtime_call_stats.value();
        (*this).saved_rcs = (*V8_FLAGS.p()).rcs.value();
        (*this).saved_rcs_cpu_time = (*V8_FLAGS.p()).rcs_cpu_time.value();
        // snapshot-common.cc
        (*this).saved_verify_snapshot_checksum = (*V8_FLAGS.p()).verify_snapshot_checksum.value();
        (*this).saved_profile_deserialization = (*V8_FLAGS.p()).profile_deserialization.value();
        (*this).saved_trace_deserialization = (*V8_FLAGS.p()).trace_deserialization.value();
        (*this).saved_serialization_statistics = (*V8_FLAGS.p()).serialization_statistics.value();
        // Regexp
        (*this).saved_regexp_optimization = (*V8_FLAGS.p()).regexp_optimization.value();
        (*this).saved_regexp_atomic_loop = (*V8_FLAGS.p()).regexp_atomic_loop.value();
        (*this).saved_regexp_unroll = (*V8_FLAGS.p()).regexp_unroll.value();
        (*this).saved_regexp_masked_dispatch = (*V8_FLAGS.p()).regexp_masked_dispatch.value();
        (*this).saved_regexp_quick_check = (*V8_FLAGS.p()).regexp_quick_check.value();
        (*this).saved_regexp_interpret_all = (*V8_FLAGS.p()).regexp_interpret_all.value();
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
        (*this).saved_regexp_tier_up = (*V8_FLAGS.p()).regexp_tier_up.value();
        (*this).saved_regexp_tier_up_ticks = (*V8_FLAGS.p()).regexp_tier_up_ticks.value();
        (*this).saved_regexp_jit_all = (*V8_FLAGS.p()).regexp_jit_all.value();
        // clang-format on
        (*this).saved_regexp_peephole_optimization = (*V8_FLAGS.p()).regexp_peephole_optimization.value();
        (*this).saved_regexp_results_cache = (*V8_FLAGS.p()).regexp_results_cache.value();
        (*this).saved_regexp_assemble_from_bytecode = (*V8_FLAGS.p()).regexp_assemble_from_bytecode.value();
        (*this).saved_regexp_simd_in_rc = (*V8_FLAGS.p()).regexp_simd_in_rc.value();
        (*this).saved_enable_experimental_regexp_engine = (*V8_FLAGS.p()).enable_experimental_regexp_engine.value();
        (*this).saved_default_to_experimental_regexp_engine =
            (*V8_FLAGS.p()).default_to_experimental_regexp_engine.value();
        (*this).saved_experimental_regexp_engine_capture_group_opt =
            (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.value();
        (*this).saved_experimental_regexp_engine_capture_group_opt_max_memory_usage =
            (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage.value();
        (*this).saved_trace_experimental_regexp_engine = (*V8_FLAGS.p()).trace_experimental_regexp_engine.value();
        (*this).saved_enable_experimental_regexp_engine_on_excessive_backtracks =
            (*V8_FLAGS.p()).enable_experimental_regexp_engine_on_excessive_backtracks.value();
        (*this).saved_regexp_backtracks_before_fallback = (*V8_FLAGS.p()).regexp_backtracks_before_fallback.value();
        (*this).saved_regexp_simd = (*V8_FLAGS.p()).regexp_simd.value();
        (*this).saved_trace_read_only_promotion = (*V8_FLAGS.p()).trace_read_only_promotion.value();
        (*this).saved_trace_read_only_promotion_verbose = (*V8_FLAGS.p()).trace_read_only_promotion_verbose.value();
        // Testing flags for flag-definitions-unittest.cc
        (*this).saved_testing_bool_flag = (*V8_FLAGS.p()).testing_bool_flag.value();
        (*this).saved_testing_maybe_bool_flag = (*V8_FLAGS.p()).testing_maybe_bool_flag.value();
        (*this).saved_testing_int_flag = (*V8_FLAGS.p()).testing_int_flag.value();
        (*this).saved_testing_float_flag = (*V8_FLAGS.p()).testing_float_flag.value();
        (*this).saved_testing_string_flag = (*V8_FLAGS.p()).testing_string_flag.value();
        (*this).saved_testing_prng_seed = (*V8_FLAGS.p()).testing_prng_seed.value();
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        (*this).saved_testing_bool_flag_a = (*V8_FLAGS.p()).testing_bool_flag_a.value();
        (*this).saved_testing_bool_flag_b = (*V8_FLAGS.p()).testing_bool_flag_b.value();
        (*this).saved_testing_bool_flag_c = (*V8_FLAGS.p()).testing_bool_flag_c.value();
        (*this).saved_strict_termination_checks = (*V8_FLAGS.p()).strict_termination_checks.value();
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        (*this).saved_fuzzing = (*V8_FLAGS.p()).fuzzing.value();
        (*this).saved_hole_fuzzing = (*V8_FLAGS.p()).hole_fuzzing.value();
        (*this).saved_sandbox_testing = (*V8_FLAGS.p()).sandbox_testing.value();
        (*this).saved_validate_generated_code_include_code =
            (*V8_FLAGS.p()).validate_generated_code_include_code.value();
        (*this).saved_validate_generated_code_non_fatal = (*V8_FLAGS.p()).validate_generated_code_non_fatal.value();
        (*this).saved_sandbox_trap_fuzzing = (*V8_FLAGS.p()).sandbox_trap_fuzzing.value();
        (*this).saved_verify_bytecode_light = (*V8_FLAGS.p()).verify_bytecode_light.value();
        (*this).saved_verify_bytecode_full = (*V8_FLAGS.p()).verify_bytecode_full.value();
        (*this).saved_sandbox_prohibit_insecure_mode = (*V8_FLAGS.p()).sandbox_prohibit_insecure_mode.value();
        (*this).saved_freeze_flags_after_init = (*V8_FLAGS.p()).freeze_flags_after_init.value();
        // mksnapshot.cc
        (*this).saved_embedded_src = (*V8_FLAGS.p()).embedded_src.value();
        (*this).saved_embedded_variant = (*V8_FLAGS.p()).embedded_variant.value();
        (*this).saved_startup_src = (*V8_FLAGS.p()).startup_src.value();
        (*this).saved_startup_blob = (*V8_FLAGS.p()).startup_blob.value();
        (*this).saved_target_arch = (*V8_FLAGS.p()).target_arch.value();
        (*this).saved_target_os = (*V8_FLAGS.p()).target_os.value();
        (*this).saved_target_is_simulator = (*V8_FLAGS.p()).target_is_simulator.value();
        (*this).saved_turbo_profiling_input = (*V8_FLAGS.p()).turbo_profiling_input.value();
        (*this).saved_turbo_log_builtins_count_input = (*V8_FLAGS.p()).turbo_log_builtins_count_input.value();
        // On some platforms, the .text section only has execute permissions.
        (*this).saved_text_is_readable = (*V8_FLAGS.p()).text_is_readable.value();
        //
        // Minor mark sweep collector flags.
        //
        (*this).saved_trace_minor_ms_parallel_marking = (*V8_FLAGS.p()).trace_minor_ms_parallel_marking.value();
        (*this).saved_minor_ms = (*V8_FLAGS.p()).minor_ms.value();
        (*this).saved_concurrent_minor_ms_marking = (*V8_FLAGS.p()).concurrent_minor_ms_marking.value();
        (*this).saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb =
            (*V8_FLAGS.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value();
        (*this).saved_minor_ms_concurrent_marking_trigger = (*V8_FLAGS.p()).minor_ms_concurrent_marking_trigger.value();
        (*this).saved_minor_ms_min_lab_size_kb = (*V8_FLAGS.p()).minor_ms_min_lab_size_kb.value();
        (*this).saved_handle_weak_ref_weakly_in_minor_gc = (*V8_FLAGS.p()).handle_weak_ref_weakly_in_minor_gc.value();
        //
        // Dev shell flags
        //

        (*this).saved_help = (*V8_FLAGS.p()).help.value();
        (*this).saved_print_flag_values = (*V8_FLAGS.p()).print_flag_values.value();
        (*this).saved_print_feature_flags_json = (*V8_FLAGS.p()).print_feature_flags_json.value();
        // Slow histograms are also enabled via --dump-counters in d8.
        (*this).saved_slow_histograms = (*V8_FLAGS.p()).slow_histograms.value();
        (*this).saved_use_external_strings = (*V8_FLAGS.p()).use_external_strings.value();
        (*this).saved_map_counters = (*V8_FLAGS.p()).map_counters.value();
        (*this).saved_mock_arraybuffer_allocator = (*V8_FLAGS.p()).mock_arraybuffer_allocator.value();
        (*this).saved_mock_arraybuffer_allocator_limit = (*V8_FLAGS.p()).mock_arraybuffer_allocator_limit.value();
        (*this).saved_multi_mapped_mock_allocator = (*V8_FLAGS.p()).multi_mapped_mock_allocator.value();
        //
        // Logging and profiling flags
        //
        // Logging flag dependencies are also set separately in
        // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
        // list in v8.cc to properly set v8_flags.log and automatically enable it with
        // --log-all.

        // log.cc
        (*this).saved_logfile = (*V8_FLAGS.p()).logfile.value();
        (*this).saved_logfile_per_isolate = (*V8_FLAGS.p()).logfile_per_isolate.value();
        (*this).saved_log = (*V8_FLAGS.p()).log.value();
        (*this).saved_log_all = (*V8_FLAGS.p()).log_all.value();
        (*this).saved_log_internal_timer_events = (*V8_FLAGS.p()).log_internal_timer_events.value();
        (*this).saved_log_timer_events = (*V8_FLAGS.p()).log_timer_events.value();
        (*this).saved_log_source_code = (*V8_FLAGS.p()).log_source_code.value();
        (*this).saved_log_source_position = (*V8_FLAGS.p()).log_source_position.value();
        (*this).saved_log_code = (*V8_FLAGS.p()).log_code.value();
        (*this).saved_log_feedback_vector = (*V8_FLAGS.p()).log_feedback_vector.value();
        (*this).saved_log_code_disassemble = (*V8_FLAGS.p()).log_code_disassemble.value();
        (*this).saved_log_function_events = (*V8_FLAGS.p()).log_function_events.value();
        (*this).saved_detailed_line_info = (*V8_FLAGS.p()).detailed_line_info.value();
        (*this).saved_prof_include_idle = (*V8_FLAGS.p()).prof_include_idle.value();
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        (*this).saved_prof_sampling_interval = (*V8_FLAGS.p()).prof_sampling_interval.value();
        (*this).saved_prof_cpp = (*V8_FLAGS.p()).prof_cpp.value();
        (*this).saved_prof_browser_mode = (*V8_FLAGS.p()).prof_browser_mode.value();
        (*this).saved_prof = (*V8_FLAGS.p()).prof.value();
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        (*this).saved_ll_prof = (*V8_FLAGS.p()).ll_prof.value();
        (*this).saved_perf_basic_prof = (*V8_FLAGS.p()).perf_basic_prof.value();
        (*this).saved_perf_basic_prof_path = (*V8_FLAGS.p()).perf_basic_prof_path.value();
        (*this).saved_perf_basic_prof_only_functions = (*V8_FLAGS.p()).perf_basic_prof_only_functions.value();
        (*this).saved_perf_prof = (*V8_FLAGS.p()).perf_prof.value();
        (*this).saved_perf_prof_path = (*V8_FLAGS.p()).perf_prof_path.value();
        (*this).saved_perf_prof_annotate_wasm = (*V8_FLAGS.p()).perf_prof_annotate_wasm.value();
        (*this).saved_perf_prof_delete_file = (*V8_FLAGS.p()).perf_prof_delete_file.value();
        (*this).saved_perf_prof_unwinding_info = (*V8_FLAGS.p()).perf_prof_unwinding_info.value();
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        (*this).saved_gc_fake_mmap = (*V8_FLAGS.p()).gc_fake_mmap.value();
        (*this).saved_redirect_code_traces = (*V8_FLAGS.p()).redirect_code_traces.value();
        (*this).saved_redirect_code_traces_to = (*V8_FLAGS.p()).redirect_code_traces_to.value();
        (*this).saved_print_opt_source = (*V8_FLAGS.p()).print_opt_source.value();
        (*this).saved_vtune_prof_annotate_wasm = (*V8_FLAGS.p()).vtune_prof_annotate_wasm.value();
        (*this).saved_win64_unwinding_info = (*V8_FLAGS.p()).win64_unwinding_info.value();
        (*this).saved_interpreted_frames_native_stack = (*V8_FLAGS.p()).interpreted_frames_native_stack.value();
        (*this).saved_print_builtin_size = (*V8_FLAGS.p()).print_builtin_size.value();
        //
        // Predictable mode related flags.
        //

        (*this).saved_predictable = (*V8_FLAGS.p()).predictable.value();
        (*this).saved_predictable_gc_schedule = (*V8_FLAGS.p()).predictable_gc_schedule.value();
        //
        // Threading related flags.
        //

        (*this).saved_single_threaded = (*V8_FLAGS.p()).single_threaded.value();
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        (*this).saved_single_threaded_gc = (*V8_FLAGS.p()).single_threaded_gc.value();
        (*this).saved_single_threaded_gc_in_background = (*V8_FLAGS.p()).single_threaded_gc_in_background.value();
        (*this).saved_parallel_pause_for_gc_in_background = (*V8_FLAGS.p()).parallel_pause_for_gc_in_background.value();
        (*this).saved_incremental_marking_for_gc_in_background =
            (*V8_FLAGS.p()).incremental_marking_for_gc_in_background.value();
        (*this).saved_shared_heap = (*V8_FLAGS.p()).shared_heap.value();
        (*this).saved_empty_shared_heap = (*V8_FLAGS.p()).empty_shared_heap.value();
        (*this).saved_proto_assign_seq_opt = (*V8_FLAGS.p()).proto_assign_seq_opt.value();
        (*this).saved_proto_assign_seq_opt_count = (*V8_FLAGS.p()).proto_assign_seq_opt_count.value();
        (*this).saved_proto_assign_seq_lazy_func_opt = (*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.value();
        (*this).saved_private_field_bytecodes = (*V8_FLAGS.p()).private_field_bytecodes.value();
        (*this).saved_track_array_buffer_views = (*V8_FLAGS.p()).track_array_buffer_views.value();
        (*this).saved_superspreading = (*V8_FLAGS.p()).superspreading.value();
        (*this).saved_fast_proxy_ic = (*V8_FLAGS.p()).fast_proxy_ic.value();
        (*this).saved_is_standalone_d8_shell = (*V8_FLAGS.p()).is_standalone_d8_shell.value();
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
        (*this).saved_run_as_security_poc = (*V8_FLAGS.p()).run_as_security_poc.value();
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
        (*this).saved_run_as_sandbox_security_poc = (*V8_FLAGS.p()).run_as_sandbox_security_poc.value();
    }

    pub unsafe fn destroy(this: *mut Self) {
        let all_flags = flags();
        for i in 0..all_flags.size() {
            Flag::release_dynamic_allocations(all_flags.index(i));
            *all_flags.index(i) = *VectorFlagAllocator::index(&raw mut (*this).saved_flags, i);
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
        if (*this).saved_experimental != (*V8_FLAGS.p()).experimental.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).experimental, (*this).saved_experimental);
        }
        if (*this).saved_array_destructure_bytecode != (*V8_FLAGS.p()).array_destructure_bytecode.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).array_destructure_bytecode,
                (*this).saved_array_destructure_bytecode,
            );
        }
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        if (*this).saved_test_only_unsafe != (*V8_FLAGS.p()).test_only_unsafe.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).test_only_unsafe, (*this).saved_test_only_unsafe);
        }
        if (*this).saved_disallow_unsafe_flags != (*V8_FLAGS.p()).disallow_unsafe_flags.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).disallow_unsafe_flags,
                (*this).saved_disallow_unsafe_flags,
            );
        }
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        if (*this).saved_developer_only_features != (*V8_FLAGS.p()).developer_only_features.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).developer_only_features,
                (*this).saved_developer_only_features,
            );
        }
        if (*this).saved_disallow_developer_only_features != (*V8_FLAGS.p()).disallow_developer_only_features.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).disallow_developer_only_features,
                (*this).saved_disallow_developer_only_features,
            );
        }
        if (*this).saved_flag_processing_mode != (*V8_FLAGS.p()).flag_processing_mode.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).flag_processing_mode,
                (*this).saved_flag_processing_mode,
            );
        }
        // Flags for language modes and experimental language features.
        if (*this).saved_use_strict != (*V8_FLAGS.p()).use_strict.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).use_strict, (*this).saved_use_strict);
        }
        if (*this).saved_trace_temporal != (*V8_FLAGS.p()).trace_temporal.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_temporal, (*this).saved_trace_temporal);
        }
        if (*this).saved_js_postmessage_share_immutable_arraybuffer
            != (*V8_FLAGS.p()).js_postmessage_share_immutable_arraybuffer.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_postmessage_share_immutable_arraybuffer,
                (*this).saved_js_postmessage_share_immutable_arraybuffer,
            );
        }
        if (*this).saved_builtin_subclassing != (*V8_FLAGS.p()).builtin_subclassing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).builtin_subclassing,
                (*this).saved_builtin_subclassing,
            );
        }
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `set_shared_array_buffer_constructor_enabled_callback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        if (*this).saved_enable_sharedarraybuffer_per_context
            != (*V8_FLAGS.p()).enable_sharedarraybuffer_per_context.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_sharedarraybuffer_per_context,
                (*this).saved_enable_sharedarraybuffer_per_context,
            );
        }
        if (*this).saved_js_nonextensible_applies_to_private
            != (*V8_FLAGS.p()).js_nonextensible_applies_to_private.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_nonextensible_applies_to_private,
                (*this).saved_js_nonextensible_applies_to_private,
            );
        }
        if (*this).saved_for_of_optimization != (*V8_FLAGS.p()).for_of_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).for_of_optimization,
                (*this).saved_for_of_optimization,
            );
        }
        if (*this).saved_enable_queue_microtask != (*V8_FLAGS.p()).enable_queue_microtask.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_queue_microtask,
                (*this).saved_enable_queue_microtask,
            );
        }
        if (*this).saved_icu_timezone_data != (*V8_FLAGS.p()).icu_timezone_data.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).icu_timezone_data, (*this).saved_icu_timezone_data);
        }
        if (*this).saved_icu_datetime_compat_lang != (*V8_FLAGS.p()).icu_datetime_compat_lang.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).icu_datetime_compat_lang,
                (*this).saved_icu_datetime_compat_lang,
            );
        }
        if (*this).saved_intl_date_time_pattern_generator_cache_eviction
            != (*V8_FLAGS.p()).intl_date_time_pattern_generator_cache_eviction.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).intl_date_time_pattern_generator_cache_eviction,
                (*this).saved_intl_date_time_pattern_generator_cache_eviction,
            );
        }
        if (*this).saved_use_icu4x_normalizer != (*V8_FLAGS.p()).use_icu4x_normalizer.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).use_icu4x_normalizer,
                (*this).saved_use_icu4x_normalizer,
            );
        }
        if (*this).saved_ecma402_icu4x_plural_rules != (*V8_FLAGS.p()).ecma402_icu4x_plural_rules.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).ecma402_icu4x_plural_rules,
                (*this).saved_ecma402_icu4x_plural_rules,
            );
        }
        if (*this).saved_stress_snapshot != (*V8_FLAGS.p()).stress_snapshot.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_snapshot, (*this).saved_stress_snapshot);
        }
        if (*this).saved_lite_mode != (*V8_FLAGS.p()).lite_mode.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).lite_mode, (*this).saved_lite_mode);
        }
        if (*this).saved_conservative_stack_scanning != (*V8_FLAGS.p()).conservative_stack_scanning.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).conservative_stack_scanning,
                (*this).saved_conservative_stack_scanning,
            );
        }
        if (*this).saved_scavenger_conservative_object_pinning
            != (*V8_FLAGS.p()).scavenger_conservative_object_pinning.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_conservative_object_pinning,
                (*this).saved_scavenger_conservative_object_pinning,
            );
        }
        if (*this).saved_stress_scavenger_conservative_object_pinning
            != (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning,
                (*this).saved_stress_scavenger_conservative_object_pinning,
            );
        }
        if (*this).saved_stress_scavenger_conservative_object_pinning_random
            != (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning_random.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning_random,
                (*this).saved_stress_scavenger_conservative_object_pinning_random,
            );
        }
        if (*this).saved_scavenger_precise_object_pinning != (*V8_FLAGS.p()).scavenger_precise_object_pinning.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_precise_object_pinning,
                (*this).saved_scavenger_precise_object_pinning,
            );
        }
        if (*this).saved_scavenger_updates_allocation_limit
            != (*V8_FLAGS.p()).scavenger_updates_allocation_limit.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_updates_allocation_limit,
                (*this).saved_scavenger_updates_allocation_limit,
            );
        }
        if (*this).saved_precise_object_pinning != (*V8_FLAGS.p()).precise_object_pinning.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).precise_object_pinning,
                (*this).saved_precise_object_pinning,
            );
        }
        if (*this).saved_scavenger_promote_quarantined_pages
            != (*V8_FLAGS.p()).scavenger_promote_quarantined_pages.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_promote_quarantined_pages,
                (*this).saved_scavenger_promote_quarantined_pages,
            );
        }
        if (*this).saved_scavenger_chaos_mode != (*V8_FLAGS.p()).scavenger_chaos_mode.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_chaos_mode,
                (*this).saved_scavenger_chaos_mode,
            );
        }
        if (*this).saved_scavenger_chaos_mode_threshold != (*V8_FLAGS.p()).scavenger_chaos_mode_threshold.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_chaos_mode_threshold,
                (*this).saved_scavenger_chaos_mode_threshold,
            );
        }
        if (*this).saved_scavenger_high_survival_threshold != (*V8_FLAGS.p()).scavenger_high_survival_threshold.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_high_survival_threshold,
                (*this).saved_scavenger_high_survival_threshold,
            );
        }
        if (*this).saved_scavenger_high_survival_promotion != (*V8_FLAGS.p()).scavenger_high_survival_promotion.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_high_survival_promotion,
                (*this).saved_scavenger_high_survival_promotion,
            );
        }
        if (*this).saved_scavenger_fast_growth != (*V8_FLAGS.p()).scavenger_fast_growth.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).scavenger_fast_growth,
                (*this).saved_scavenger_fast_growth,
            );
        }
        if (*this).saved_force_emit_interrupt_budget_checks
            != (*V8_FLAGS.p()).force_emit_interrupt_budget_checks.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).force_emit_interrupt_budget_checks,
                (*this).saved_force_emit_interrupt_budget_checks,
            );
        }
        if (*this).saved_maglev != (*V8_FLAGS.p()).maglev.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev, (*this).saved_maglev);
        }
        if (*this).saved_maglev_future != (*V8_FLAGS.p()).maglev_future.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_future, (*this).saved_maglev_future);
        }
        if (*this).saved_optimize_on_next_call_optimizes_to_maglev
            != (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev,
                (*this).saved_optimize_on_next_call_optimizes_to_maglev,
            );
        }
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        if (*this).saved_stress_maglev != (*V8_FLAGS.p()).stress_maglev.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_maglev, (*this).saved_stress_maglev);
        }
        if (*this).saved_maglev_max_small_graph_size != (*V8_FLAGS.p()).maglev_max_small_graph_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_max_small_graph_size,
                (*this).saved_maglev_max_small_graph_size,
            );
        }
        if (*this).saved_maglev_as_top_tier != (*V8_FLAGS.p()).maglev_as_top_tier.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_as_top_tier, (*this).saved_maglev_as_top_tier);
        }
        if (*this).saved_maglev_inlining != (*V8_FLAGS.p()).maglev_inlining.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_inlining, (*this).saved_maglev_inlining);
        }
        if (*this).saved_maglev_disable_builtin_reducers != (*V8_FLAGS.p()).maglev_disable_builtin_reducers.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_disable_builtin_reducers,
                (*this).saved_maglev_disable_builtin_reducers,
            );
        }
        if (*this).saved_maglev_loop_peeling != (*V8_FLAGS.p()).maglev_loop_peeling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_loop_peeling,
                (*this).saved_maglev_loop_peeling,
            );
        }
        if (*this).saved_maglev_optimistic_peeled_loops != (*V8_FLAGS.p()).maglev_optimistic_peeled_loops.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_optimistic_peeled_loops,
                (*this).saved_maglev_optimistic_peeled_loops,
            );
        }
        if (*this).saved_maglev_loop_peeling_max_size != (*V8_FLAGS.p()).maglev_loop_peeling_max_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_loop_peeling_max_size,
                (*this).saved_maglev_loop_peeling_max_size,
            );
        }
        if (*this).saved_maglev_loop_peeling_max_size_cumulative
            != (*V8_FLAGS.p()).maglev_loop_peeling_max_size_cumulative.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_loop_peeling_max_size_cumulative,
                (*this).saved_maglev_loop_peeling_max_size_cumulative,
            );
        }
        if (*this).saved_maglev_deopt_data_on_background != (*V8_FLAGS.p()).maglev_deopt_data_on_background.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_deopt_data_on_background,
                (*this).saved_maglev_deopt_data_on_background,
            );
        }
        if (*this).saved_maglev_build_code_on_background != (*V8_FLAGS.p()).maglev_build_code_on_background.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_build_code_on_background,
                (*this).saved_maglev_build_code_on_background,
            );
        }
        if (*this).saved_maglev_destroy_on_background != (*V8_FLAGS.p()).maglev_destroy_on_background.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_destroy_on_background,
                (*this).saved_maglev_destroy_on_background,
            );
        }
        if (*this).saved_maglev_inline_api_calls != (*V8_FLAGS.p()).maglev_inline_api_calls.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_inline_api_calls,
                (*this).saved_maglev_inline_api_calls,
            );
        }
        if (*this).saved_maglev_cons_string_elision != (*V8_FLAGS.p()).maglev_cons_string_elision.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_cons_string_elision,
                (*this).saved_maglev_cons_string_elision,
            );
        }
        if (*this).saved_maglev_poly_calls != (*V8_FLAGS.p()).maglev_poly_calls.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_poly_calls, (*this).saved_maglev_poly_calls);
        }
        if (*this).saved_maglev_truncation != (*V8_FLAGS.p()).maglev_truncation.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_truncation, (*this).saved_maglev_truncation);
        }
        if (*this).saved_trace_maglev_truncation != (*V8_FLAGS.p()).trace_maglev_truncation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_truncation,
                (*this).saved_trace_maglev_truncation,
            );
        }
        if (*this).saved_turbolev_truncated_int32_phis != (*V8_FLAGS.p()).turbolev_truncated_int32_phis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_truncated_int32_phis,
                (*this).saved_turbolev_truncated_int32_phis,
            );
        }
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        if (*this).saved_maglev_range_analysis != (*V8_FLAGS.p()).maglev_range_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_range_analysis,
                (*this).saved_maglev_range_analysis,
            );
        }
        if (*this).saved_trace_maglev_range_analysis != (*V8_FLAGS.p()).trace_maglev_range_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_range_analysis,
                (*this).saved_trace_maglev_range_analysis,
            );
        }
        if (*this).saved_trace_maglev_kna != (*V8_FLAGS.p()).trace_maglev_kna.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_maglev_kna, (*this).saved_trace_maglev_kna);
        }
        if (*this).saved_maglev_use_unreliable_maps != (*V8_FLAGS.p()).maglev_use_unreliable_maps.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_use_unreliable_maps,
                (*this).saved_maglev_use_unreliable_maps,
            );
        }
        if (*this).saved_maglev_range_verification != (*V8_FLAGS.p()).maglev_range_verification.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_range_verification,
                (*this).saved_maglev_range_verification,
            );
        }
        if (*this).saved_maglev_verify_dominance != (*V8_FLAGS.p()).maglev_verify_dominance.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_verify_dominance,
                (*this).saved_maglev_verify_dominance,
            );
        }
        if (*this).saved_concurrent_maglev_max_threads != (*V8_FLAGS.p()).concurrent_maglev_max_threads.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_maglev_max_threads,
                (*this).saved_concurrent_maglev_max_threads,
            );
        }
        if (*this).saved_concurrent_maglev_high_priority_threads
            != (*V8_FLAGS.p()).concurrent_maglev_high_priority_threads.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_maglev_high_priority_threads,
                (*this).saved_concurrent_maglev_high_priority_threads,
            );
        }
        if (*this).saved_max_maglev_inline_depth != (*V8_FLAGS.p()).max_maglev_inline_depth.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inline_depth,
                (*this).saved_max_maglev_inline_depth,
            );
        }
        if (*this).saved_max_maglev_hard_inline_depth != (*V8_FLAGS.p()).max_maglev_hard_inline_depth.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_hard_inline_depth,
                (*this).saved_max_maglev_hard_inline_depth,
            );
        }
        if (*this).saved_max_maglev_inlined_bytecode_size != (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size,
                (*this).saved_max_maglev_inlined_bytecode_size,
            );
        }
        if (*this).saved_max_maglev_inlined_bytecode_size_cumulative
            != (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_cumulative.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_cumulative,
                (*this).saved_max_maglev_inlined_bytecode_size_cumulative,
            );
        }
        if (*this).saved_max_maglev_inlined_bytecode_size_small_total
            != (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_total.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_total,
                (*this).saved_max_maglev_inlined_bytecode_size_small_total,
            );
        }
        if (*this).saved_max_maglev_inlined_bytecode_size_small
            != (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small,
                (*this).saved_max_maglev_inlined_bytecode_size_small,
            );
        }
        if (*this).saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
            != (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_inlined_bytecode_size_small_with_heapnum_in_out,
                (*this).saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out,
            );
        }
        if (*this).saved_min_maglev_inlining_frequency != (*V8_FLAGS.p()).min_maglev_inlining_frequency.value() {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).min_maglev_inlining_frequency,
                (*this).saved_min_maglev_inlining_frequency,
            );
        }
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        if (*this).saved_max_turbolev_inline_depth != (*V8_FLAGS.p()).max_turbolev_inline_depth.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_turbolev_inline_depth,
                (*this).saved_max_turbolev_inline_depth,
            );
        }
        if (*this).saved_maglev_reuse_stack_slots != (*V8_FLAGS.p()).maglev_reuse_stack_slots.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_reuse_stack_slots,
                (*this).saved_maglev_reuse_stack_slots,
            );
        }
        if (*this).saved_maglev_untagged_phis != (*V8_FLAGS.p()).maglev_untagged_phis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_untagged_phis,
                (*this).saved_maglev_untagged_phis,
            );
        }
        if (*this).saved_maglev_untagged_phis_bisect_limit != (*V8_FLAGS.p()).maglev_untagged_phis_bisect_limit.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_untagged_phis_bisect_limit,
                (*this).saved_maglev_untagged_phis_bisect_limit,
            );
        }
        if (*this).saved_turbolev_untagged_phis != (*V8_FLAGS.p()).turbolev_untagged_phis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_untagged_phis,
                (*this).saved_turbolev_untagged_phis,
            );
        }
        if (*this).saved_maglev_hoist_osr_value_phi_untagging
            != (*V8_FLAGS.p()).maglev_hoist_osr_value_phi_untagging.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_hoist_osr_value_phi_untagging,
                (*this).saved_maglev_hoist_osr_value_phi_untagging,
            );
        }
        if (*this).saved_maglev_speculative_hoist_phi_untagging
            != (*V8_FLAGS.p()).maglev_speculative_hoist_phi_untagging.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_speculative_hoist_phi_untagging,
                (*this).saved_maglev_speculative_hoist_phi_untagging,
            );
        }
        if (*this).saved_maglev_cse != (*V8_FLAGS.p()).maglev_cse.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_cse, (*this).saved_maglev_cse);
        }
        if (*this).saved_maglev_non_eager_inlining != (*V8_FLAGS.p()).maglev_non_eager_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_non_eager_inlining,
                (*this).saved_maglev_non_eager_inlining,
            );
        }
        if (*this).saved_turbolev_non_eager_inlining != (*V8_FLAGS.p()).turbolev_non_eager_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_non_eager_inlining,
                (*this).saved_turbolev_non_eager_inlining,
            );
        }
        if (*this).saved_turbolev_non_eager_loop_peeling != (*V8_FLAGS.p()).turbolev_non_eager_loop_peeling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_non_eager_loop_peeling,
                (*this).saved_turbolev_non_eager_loop_peeling,
            );
        }
        if (*this).saved_turbolev_eager_loop_peeling_osr != (*V8_FLAGS.p()).turbolev_eager_loop_peeling_osr.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_eager_loop_peeling_osr,
                (*this).saved_turbolev_eager_loop_peeling_osr,
            );
        }
        if (*this).saved_turbolev_trace_loop_peeling != (*V8_FLAGS.p()).turbolev_trace_loop_peeling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_trace_loop_peeling,
                (*this).saved_turbolev_trace_loop_peeling,
            );
        }
        if (*this).saved_maglev_filter != (*V8_FLAGS.p()).maglev_filter.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_filter, (*this).saved_maglev_filter);
        }
        if (*this).saved_maglev_print_filter != (*V8_FLAGS.p()).maglev_print_filter.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_print_filter,
                (*this).saved_maglev_print_filter,
            );
        }
        if (*this).saved_maglev_assert != (*V8_FLAGS.p()).maglev_assert.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_assert, (*this).saved_maglev_assert);
        }
        if (*this).saved_maglev_assert_types != (*V8_FLAGS.p()).maglev_assert_types.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_assert_types,
                (*this).saved_maglev_assert_types,
            );
        }
        if (*this).saved_maglev_break_on_entry != (*V8_FLAGS.p()).maglev_break_on_entry.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_break_on_entry,
                (*this).saved_maglev_break_on_entry,
            );
        }
        if (*this).saved_maglev_print_bytecode != (*V8_FLAGS.p()).maglev_print_bytecode.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_print_bytecode,
                (*this).saved_maglev_print_bytecode,
            );
        }
        if (*this).saved_maglev_print_feedback != (*V8_FLAGS.p()).maglev_print_feedback.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_print_feedback,
                (*this).saved_maglev_print_feedback,
            );
        }
        if (*this).saved_maglev_print_inlined != (*V8_FLAGS.p()).maglev_print_inlined.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_print_inlined,
                (*this).saved_maglev_print_inlined,
            );
        }
        if (*this).saved_maglev_print_provenance != (*V8_FLAGS.p()).maglev_print_provenance.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_print_provenance,
                (*this).saved_maglev_print_provenance,
            );
        }
        if (*this).saved_print_maglev_code != (*V8_FLAGS.p()).print_maglev_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_maglev_code, (*this).saved_print_maglev_code);
        }
        if (*this).saved_trace_with_compilation_id != (*V8_FLAGS.p()).trace_with_compilation_id.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_with_compilation_id,
                (*this).saved_trace_with_compilation_id,
            );
        }
        if (*this).saved_trace_maglev_graph_building != (*V8_FLAGS.p()).trace_maglev_graph_building.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_graph_building,
                (*this).saved_trace_maglev_graph_building,
            );
        }
        if (*this).saved_trace_maglev_graph_optimizer != (*V8_FLAGS.p()).trace_maglev_graph_optimizer.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_graph_optimizer,
                (*this).saved_trace_maglev_graph_optimizer,
            );
        }
        if (*this).saved_trace_maglev_loop_speeling != (*V8_FLAGS.p()).trace_maglev_loop_speeling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_loop_speeling,
                (*this).saved_trace_maglev_loop_speeling,
            );
        }
        if (*this).saved_trace_maglev_inlining != (*V8_FLAGS.p()).trace_maglev_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_inlining,
                (*this).saved_trace_maglev_inlining,
            );
        }
        if (*this).saved_trace_maglev_kna_processor != (*V8_FLAGS.p()).trace_maglev_kna_processor.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_kna_processor,
                (*this).saved_trace_maglev_kna_processor,
            );
        }
        if (*this).saved_trace_maglev_scope_info != (*V8_FLAGS.p()).trace_maglev_scope_info.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_scope_info,
                (*this).saved_trace_maglev_scope_info,
            );
        }
        if (*this).saved_trace_maglev != (*V8_FLAGS.p()).trace_maglev.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_maglev, (*this).saved_trace_maglev);
        }
        if (*this).saved_trace_maglev_file_prefix != (*V8_FLAGS.p()).trace_maglev_file_prefix.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_file_prefix,
                (*this).saved_trace_maglev_file_prefix,
            );
        }
        if (*this).saved_print_maglev_deopt_verbose != (*V8_FLAGS.p()).print_maglev_deopt_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_maglev_deopt_verbose,
                (*this).saved_print_maglev_deopt_verbose,
            );
        }
        if (*this).saved_print_maglev_graph != (*V8_FLAGS.p()).print_maglev_graph.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_maglev_graph, (*this).saved_print_maglev_graph);
        }
        if (*this).saved_print_maglev_graphs != (*V8_FLAGS.p()).print_maglev_graphs.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_maglev_graphs,
                (*this).saved_print_maglev_graphs,
            );
        }
        if (*this).saved_trace_maglev_phi_untagging != (*V8_FLAGS.p()).trace_maglev_phi_untagging.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_phi_untagging,
                (*this).saved_trace_maglev_phi_untagging,
            );
        }
        if (*this).saved_trace_maglev_regalloc != (*V8_FLAGS.p()).trace_maglev_regalloc.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_regalloc,
                (*this).saved_trace_maglev_regalloc,
            );
        }
        if (*this).saved_maglev_stats != (*V8_FLAGS.p()).maglev_stats.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_stats, (*this).saved_maglev_stats);
        }
        if (*this).saved_maglev_stats_nvp != (*V8_FLAGS.p()).maglev_stats_nvp.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_stats_nvp, (*this).saved_maglev_stats_nvp);
        }
        // TODO(v8:7700): Remove once stable.
        if (*this).saved_maglev_function_context_specialization
            != (*V8_FLAGS.p()).maglev_function_context_specialization.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_function_context_specialization,
                (*this).saved_maglev_function_context_specialization,
            );
        }
        if (*this).saved_additive_safe_int_feedback != (*V8_FLAGS.p()).additive_safe_int_feedback.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).additive_safe_int_feedback,
                (*this).saved_additive_safe_int_feedback,
            );
        }
        if (*this).saved_turbolev_additive_safe_int_feedback
            != (*V8_FLAGS.p()).turbolev_additive_safe_int_feedback.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_additive_safe_int_feedback,
                (*this).saved_turbolev_additive_safe_int_feedback,
            );
        }
        if (*this).saved_enable_enumerated_keyed_access_bytecode
            != (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode,
                (*this).saved_enable_enumerated_keyed_access_bytecode,
            );
        }
        if (*this).saved_script_context_cells != (*V8_FLAGS.p()).script_context_cells.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).script_context_cells,
                (*this).saved_script_context_cells,
            );
        }
        if (*this).saved_function_context_cells != (*V8_FLAGS.p()).function_context_cells.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).function_context_cells,
                (*this).saved_function_context_cells,
            );
        }
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        if (*this).saved_function_context_cells_max_size != (*V8_FLAGS.p()).function_context_cells_max_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).function_context_cells_max_size,
                (*this).saved_function_context_cells_max_size,
            );
        }
        if (*this).saved_empty_context_extension_dep != (*V8_FLAGS.p()).empty_context_extension_dep.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).empty_context_extension_dep,
                (*this).saved_empty_context_extension_dep,
            );
        }
        if (*this).saved_json_stringify_fast_path != (*V8_FLAGS.p()).json_stringify_fast_path.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).json_stringify_fast_path,
                (*this).saved_json_stringify_fast_path,
            );
        }
        if (*this).saved_json_parse_max_heuristically_internalized_strings
            != (*V8_FLAGS.p()).json_parse_max_heuristically_internalized_strings.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).json_parse_max_heuristically_internalized_strings,
                (*this).saved_json_parse_max_heuristically_internalized_strings,
            );
        }
        if (*this).saved_trace_json_parse_internalization != (*V8_FLAGS.p()).trace_json_parse_internalization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_json_parse_internalization,
                (*this).saved_trace_json_parse_internalization,
            );
        }
        // TODO(jgruber): Remove this flag.
        if (*this).saved_cache_property_key_string_adds != (*V8_FLAGS.p()).cache_property_key_string_adds.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).cache_property_key_string_adds,
                (*this).saved_cache_property_key_string_adds,
            );
        }
        if (*this).saved_smi_string_cache_size != (*V8_FLAGS.p()).smi_string_cache_size.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).smi_string_cache_size,
                (*this).saved_smi_string_cache_size,
            );
        }
        if (*this).saved_double_string_cache_size != (*V8_FLAGS.p()).double_string_cache_size.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).double_string_cache_size,
                (*this).saved_double_string_cache_size,
            );
        }
        if (*this).saved_trace_number_string_cache != (*V8_FLAGS.p()).trace_number_string_cache.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_number_string_cache,
                (*this).saved_trace_number_string_cache,
            );
        }
        if (*this).saved_maglev_inline_date_accessors != (*V8_FLAGS.p()).maglev_inline_date_accessors.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_inline_date_accessors,
                (*this).saved_maglev_inline_date_accessors,
            );
        }
        if (*this).saved_turbofan_inline_date_accessors != (*V8_FLAGS.p()).turbofan_inline_date_accessors.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbofan_inline_date_accessors,
                (*this).saved_turbofan_inline_date_accessors,
            );
        }
        if (*this).saved_inline_date_accessors != (*V8_FLAGS.p()).inline_date_accessors.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).inline_date_accessors,
                (*this).saved_inline_date_accessors,
            );
        }
        if (*this).saved_extensible_ro_snapshot != (*V8_FLAGS.p()).extensible_ro_snapshot.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).extensible_ro_snapshot,
                (*this).saved_extensible_ro_snapshot,
            );
        }
        if (*this).saved_max_opt != (*V8_FLAGS.p()).max_opt.value() {
            FlagValue::<u32>::overwrite(&raw mut (*V8_FLAGS.p()).max_opt, (*this).saved_max_opt);
        }
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        if ne_bool(&raw const (*this).saved_efficiency_mode, &(*V8_FLAGS.p()).efficiency_mode.value()) {
            FlagValue::<optional<bool>>::overwrite(
                &raw mut (*V8_FLAGS.p()).efficiency_mode,
                (*this).saved_efficiency_mode,
            );
        }
        if ne_bool(&raw const (*this).saved_battery_saver_mode, &(*V8_FLAGS.p()).battery_saver_mode.value()) {
            FlagValue::<optional<bool>>::overwrite(
                &raw mut (*V8_FLAGS.p()).battery_saver_mode,
                (*this).saved_battery_saver_mode,
            );
        }
        if ne_bool(&raw const (*this).saved_memory_saver_mode, &(*V8_FLAGS.p()).memory_saver_mode.value()) {
            FlagValue::<optional<bool>>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_saver_mode,
                (*this).saved_memory_saver_mode,
            );
        }
        if (*this).saved_efficiency_mode_disable_turbofan != (*V8_FLAGS.p()).efficiency_mode_disable_turbofan.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).efficiency_mode_disable_turbofan,
                (*this).saved_efficiency_mode_disable_turbofan,
            );
        }
        if (*this).saved_efficiency_mode_delay_turbofan_multiply
            != (*V8_FLAGS.p()).efficiency_mode_delay_turbofan_multiply.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).efficiency_mode_delay_turbofan_multiply,
                (*this).saved_efficiency_mode_delay_turbofan_multiply,
            );
        }
        // Flag to select wasm trace mark type
        if (*this).saved_wasm_trace_native != (*V8_FLAGS.p()).wasm_trace_native.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_trace_native,
                (*this).saved_wasm_trace_native,
            );
        }
        if (*this).saved_jitless != (*V8_FLAGS.p()).jitless.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).jitless, (*this).saved_jitless);
        }
        if (*this).saved_disable_optimizing_compilers != (*V8_FLAGS.p()).disable_optimizing_compilers.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).disable_optimizing_compilers,
                (*this).saved_disable_optimizing_compilers,
            );
        }
        if (*this).saved_memory_protection_keys != (*V8_FLAGS.p()).memory_protection_keys.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_protection_keys,
                (*this).saved_memory_protection_keys,
            );
        }
        if (*this).saved_force_memory_protection_keys != (*V8_FLAGS.p()).force_memory_protection_keys.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).force_memory_protection_keys,
                (*this).saved_force_memory_protection_keys,
            );
        }
        if (*this).saved_assert_types != (*V8_FLAGS.p()).assert_types.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).assert_types, (*this).saved_assert_types);
        }
        if (*this).saved_turboshaft_assert_types != (*V8_FLAGS.p()).turboshaft_assert_types.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_assert_types,
                (*this).saved_turboshaft_assert_types,
            );
        }
        // Enable verification of SimplifiedLowering in debug builds.
        if (*this).saved_verify_simplified_lowering != (*V8_FLAGS.p()).verify_simplified_lowering.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).verify_simplified_lowering,
                (*this).saved_verify_simplified_lowering,
            );
        }
        if (*this).saved_trace_compilation_dependencies != (*V8_FLAGS.p()).trace_compilation_dependencies.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_compilation_dependencies,
                (*this).saved_trace_compilation_dependencies,
            );
        }
        if (*this).saved_unmap_holes != (*V8_FLAGS.p()).unmap_holes.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).unmap_holes, (*this).saved_unmap_holes);
        }
        // Flags for experimental implementation features.
        if (*this).saved_page_promotion != (*V8_FLAGS.p()).page_promotion.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).page_promotion, (*this).saved_page_promotion);
        }
        if (*this).saved_page_promotion_on_evacuation_failure
            != (*V8_FLAGS.p()).page_promotion_on_evacuation_failure.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).page_promotion_on_evacuation_failure,
                (*this).saved_page_promotion_on_evacuation_failure,
            );
        }
        if (*this).saved_page_promotion_threshold != (*V8_FLAGS.p()).page_promotion_threshold.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).page_promotion_threshold,
                (*this).saved_page_promotion_threshold,
            );
        }
        if (*this).saved_minor_ms_page_promotion_threshold != (*V8_FLAGS.p()).minor_ms_page_promotion_threshold.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_page_promotion_threshold,
                (*this).saved_minor_ms_page_promotion_threshold,
            );
        }
        if (*this).saved_minor_ms_page_promotion_max_lab_threshold
            != (*V8_FLAGS.p()).minor_ms_page_promotion_max_lab_threshold.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_page_promotion_max_lab_threshold,
                (*this).saved_minor_ms_page_promotion_max_lab_threshold,
            );
        }
        if (*this).saved_minor_ms_max_page_age != (*V8_FLAGS.p()).minor_ms_max_page_age.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_max_page_age,
                (*this).saved_minor_ms_max_page_age,
            );
        }
        if (*this).saved_trace_page_promotions != (*V8_FLAGS.p()).trace_page_promotions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_page_promotions,
                (*this).saved_trace_page_promotions,
            );
        }
        if (*this).saved_trace_resize_large_object != (*V8_FLAGS.p()).trace_resize_large_object.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_resize_large_object,
                (*this).saved_trace_resize_large_object,
            );
        }
        if (*this).saved_track_field_types != (*V8_FLAGS.p()).track_field_types.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).track_field_types, (*this).saved_track_field_types);
        }
        if (*this).saved_trace_block_coverage != (*V8_FLAGS.p()).trace_block_coverage.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_block_coverage,
                (*this).saved_trace_block_coverage,
            );
        }
        if (*this).saved_trace_protector_invalidation != (*V8_FLAGS.p()).trace_protector_invalidation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_protector_invalidation,
                (*this).saved_trace_protector_invalidation,
            );
        }
        if (*this).saved_zero_unused_memory != (*V8_FLAGS.p()).zero_unused_memory.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).zero_unused_memory, (*this).saved_zero_unused_memory);
        }
        if (*this).saved_high_end_android != (*V8_FLAGS.p()).high_end_android.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).high_end_android, (*this).saved_high_end_android);
        }
        if (*this).saved_high_end_android_physical_memory_threshold
            != (*V8_FLAGS.p()).high_end_android_physical_memory_threshold.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).high_end_android_physical_memory_threshold,
                (*this).saved_high_end_android_physical_memory_threshold,
            );
        }
        // Flags for data representation optimizations
        if (*this).saved_unbox_double_arrays != (*V8_FLAGS.p()).unbox_double_arrays.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).unbox_double_arrays,
                (*this).saved_unbox_double_arrays,
            );
        }
        // Tiering: Sparkplug / feedback vector allocation.
        if (*this).saved_invocation_count_for_feedback_allocation
            != (*V8_FLAGS.p()).invocation_count_for_feedback_allocation.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_feedback_allocation,
                (*this).saved_invocation_count_for_feedback_allocation,
            );
        }
        if (*this).saved_invocation_count_for_maglev != (*V8_FLAGS.p()).invocation_count_for_maglev.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_maglev,
                (*this).saved_invocation_count_for_maglev,
            );
        }
        if (*this).saved_invocation_count_for_maglev_osr != (*V8_FLAGS.p()).invocation_count_for_maglev_osr.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_maglev_osr,
                (*this).saved_invocation_count_for_maglev_osr,
            );
        }
        if (*this).saved_osr_from_maglev != (*V8_FLAGS.p()).osr_from_maglev.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).osr_from_maglev, (*this).saved_osr_from_maglev);
        }
        if (*this).saved_osr_from_maglev_interrupt_scale_factor
            != (*V8_FLAGS.p()).osr_from_maglev_interrupt_scale_factor.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).osr_from_maglev_interrupt_scale_factor,
                (*this).saved_osr_from_maglev_interrupt_scale_factor,
            );
        }
        if (*this).saved_always_osr_from_maglev != (*V8_FLAGS.p()).always_osr_from_maglev.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).always_osr_from_maglev,
                (*this).saved_always_osr_from_maglev,
            );
        }
        // Tiering: Turbofan.
        if (*this).saved_invocation_count_for_turbofan != (*V8_FLAGS.p()).invocation_count_for_turbofan.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_turbofan,
                (*this).saved_invocation_count_for_turbofan,
            );
        }
        if (*this).saved_invocation_count_for_osr != (*V8_FLAGS.p()).invocation_count_for_osr.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_osr,
                (*this).saved_invocation_count_for_osr,
            );
        }
        if (*this).saved_invocation_count_for_osr_factor_while_tiering_in_progress
            != (*V8_FLAGS.p()).invocation_count_for_osr_factor_while_tiering_in_progress.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_osr_factor_while_tiering_in_progress,
                (*this).saved_invocation_count_for_osr_factor_while_tiering_in_progress,
            );
        }
        if (*this).saved_osr_to_tierup != (*V8_FLAGS.p()).osr_to_tierup.value() {
            FlagValue::<u32>::overwrite(&raw mut (*V8_FLAGS.p()).osr_to_tierup, (*this).saved_osr_to_tierup);
        }
        if (*this).saved_minimum_invocations_after_ic_update
            != (*V8_FLAGS.p()).minimum_invocations_after_ic_update.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minimum_invocations_after_ic_update,
                (*this).saved_minimum_invocations_after_ic_update,
            );
        }
        if (*this).saved_minimum_invocations_before_optimization
            != (*V8_FLAGS.p()).minimum_invocations_before_optimization.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minimum_invocations_before_optimization,
                (*this).saved_minimum_invocations_before_optimization,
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
        if (*this).saved_jit_fuzzing != (*V8_FLAGS.p()).jit_fuzzing.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).jit_fuzzing, (*this).saved_jit_fuzzing);
        }
        if (*this).saved_use_std_math_pow != (*V8_FLAGS.p()).use_std_math_pow.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).use_std_math_pow, (*this).saved_use_std_math_pow);
        }
        // Flags for inline caching and feedback vectors.
        if (*this).saved_use_ic != (*V8_FLAGS.p()).use_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).use_ic, (*this).saved_use_ic);
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if (*this).saved_lazy_feedback_allocation != (*V8_FLAGS.p()).lazy_feedback_allocation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).lazy_feedback_allocation,
                (*this).saved_lazy_feedback_allocation,
            );
        }
        if (*this).saved_stress_ic != (*V8_FLAGS.p()).stress_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_ic, (*this).saved_stress_ic);
        }
        // Flags for Ignition.
        if (*this).saved_ignition_elide_noneffectful_bytecodes
            != (*V8_FLAGS.p()).ignition_elide_noneffectful_bytecodes.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).ignition_elide_noneffectful_bytecodes,
                (*this).saved_ignition_elide_noneffectful_bytecodes,
            );
        }
        if (*this).saved_ignition_reo != (*V8_FLAGS.p()).ignition_reo.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).ignition_reo, (*this).saved_ignition_reo);
        }
        if (*this).saved_ignition_filter_expression_positions
            != (*V8_FLAGS.p()).ignition_filter_expression_positions.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).ignition_filter_expression_positions,
                (*this).saved_ignition_filter_expression_positions,
            );
        }
        if (*this).saved_ignition_share_named_property_feedback
            != (*V8_FLAGS.p()).ignition_share_named_property_feedback.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).ignition_share_named_property_feedback,
                (*this).saved_ignition_share_named_property_feedback,
            );
        }
        if (*this).saved_ignition_elide_redundant_tdz_checks
            != (*V8_FLAGS.p()).ignition_elide_redundant_tdz_checks.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).ignition_elide_redundant_tdz_checks,
                (*this).saved_ignition_elide_redundant_tdz_checks,
            );
        }
        if (*this).saved_print_bytecode != (*V8_FLAGS.p()).print_bytecode.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_bytecode, (*this).saved_print_bytecode);
        }
        if (*this).saved_enable_lazy_source_positions != (*V8_FLAGS.p()).enable_lazy_source_positions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_lazy_source_positions,
                (*this).saved_enable_lazy_source_positions,
            );
        }
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if (*this).saved_stress_lazy_source_positions != (*V8_FLAGS.p()).stress_lazy_source_positions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_lazy_source_positions,
                (*this).saved_stress_lazy_source_positions,
            );
        }
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if (*this).saved_stress_lazy != (*V8_FLAGS.p()).stress_lazy.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_lazy, (*this).saved_stress_lazy);
        }
        if (*this).saved_print_bytecode_filter != (*V8_FLAGS.p()).print_bytecode_filter.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_bytecode_filter,
                (*this).saved_print_bytecode_filter,
            );
        }
        if (*this).saved_omit_default_ctors != (*V8_FLAGS.p()).omit_default_ctors.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).omit_default_ctors, (*this).saved_omit_default_ctors);
        }
        if (*this).saved_trace_ignition_codegen != (*V8_FLAGS.p()).trace_ignition_codegen.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_ignition_codegen,
                (*this).saved_trace_ignition_codegen,
            );
        }
        if (*this).saved_trace_track_allocation_sites != (*V8_FLAGS.p()).trace_track_allocation_sites.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_track_allocation_sites,
                (*this).saved_trace_track_allocation_sites,
            );
        }
        if (*this).saved_trace_migration != (*V8_FLAGS.p()).trace_migration.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_migration, (*this).saved_trace_migration);
        }
        if (*this).saved_trace_generalization != (*V8_FLAGS.p()).trace_generalization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_generalization,
                (*this).saved_trace_generalization,
            );
        }
        // Flags for Sparkplug

        if (*this).saved_sparkplug != (*V8_FLAGS.p()).sparkplug.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).sparkplug, (*this).saved_sparkplug);
        }
        if (*this).saved_always_sparkplug != (*V8_FLAGS.p()).always_sparkplug.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).always_sparkplug, (*this).saved_always_sparkplug);
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if (*this).saved_baseline_batch_compilation != (*V8_FLAGS.p()).baseline_batch_compilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).baseline_batch_compilation,
                (*this).saved_baseline_batch_compilation,
            );
        }
        if (*this).saved_concurrent_sparkplug != (*V8_FLAGS.p()).concurrent_sparkplug.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_sparkplug,
                (*this).saved_concurrent_sparkplug,
            );
        }
        if (*this).saved_concurrent_sparkplug_max_threads != (*V8_FLAGS.p()).concurrent_sparkplug_max_threads.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_sparkplug_max_threads,
                (*this).saved_concurrent_sparkplug_max_threads,
            );
        }
        if (*this).saved_concurrent_sparkplug_high_priority_threads
            != (*V8_FLAGS.p()).concurrent_sparkplug_high_priority_threads.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_sparkplug_high_priority_threads,
                (*this).saved_concurrent_sparkplug_high_priority_threads,
            );
        }
        if (*this).saved_sparkplug_filter != (*V8_FLAGS.p()).sparkplug_filter.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).sparkplug_filter,
                (*this).saved_sparkplug_filter,
            );
        }
        if (*this).saved_sparkplug_needs_short_builtins != (*V8_FLAGS.p()).sparkplug_needs_short_builtins.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sparkplug_needs_short_builtins,
                (*this).saved_sparkplug_needs_short_builtins,
            );
        }
        if (*this).saved_baseline_batch_compilation_threshold
            != (*V8_FLAGS.p()).baseline_batch_compilation_threshold.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).baseline_batch_compilation_threshold,
                (*this).saved_baseline_batch_compilation_threshold,
            );
        }
        if (*this).saved_trace_baseline != (*V8_FLAGS.p()).trace_baseline.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_baseline, (*this).saved_trace_baseline);
        }
        if (*this).saved_trace_baseline_batch_compilation != (*V8_FLAGS.p()).trace_baseline_batch_compilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_baseline_batch_compilation,
                (*this).saved_trace_baseline_batch_compilation,
            );
        }
        // Internalize into a shared string table in the shared isolate
        if (*this).saved_shared_strings != (*V8_FLAGS.p()).shared_strings.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).shared_strings, (*this).saved_shared_strings);
        }
        if (*this).saved_initial_shared_heap_size != (*V8_FLAGS.p()).initial_shared_heap_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).initial_shared_heap_size,
                (*this).saved_initial_shared_heap_size,
            );
        }
        if (*this).saved_max_shared_heap_size != (*V8_FLAGS.p()).max_shared_heap_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_shared_heap_size,
                (*this).saved_max_shared_heap_size,
            );
        }
        if (*this).saved_concurrent_builtin_generation != (*V8_FLAGS.p()).concurrent_builtin_generation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_builtin_generation,
                (*this).saved_concurrent_builtin_generation,
            );
        }
        // Flags for concurrent recompilation.
        if (*this).saved_concurrent_recompilation != (*V8_FLAGS.p()).concurrent_recompilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_recompilation,
                (*this).saved_concurrent_recompilation,
            );
        }
        if (*this).saved_trace_concurrent_recompilation != (*V8_FLAGS.p()).trace_concurrent_recompilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_concurrent_recompilation,
                (*this).saved_trace_concurrent_recompilation,
            );
        }
        if (*this).saved_concurrent_recompilation_queue_length
            != (*V8_FLAGS.p()).concurrent_recompilation_queue_length.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_recompilation_queue_length,
                (*this).saved_concurrent_recompilation_queue_length,
            );
        }
        if (*this).saved_concurrent_recompilation_delay != (*V8_FLAGS.p()).concurrent_recompilation_delay.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_recompilation_delay,
                (*this).saved_concurrent_recompilation_delay,
            );
        }
        if (*this).saved_concurrent_recompilation_front_running
            != (*V8_FLAGS.p()).concurrent_recompilation_front_running.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_recompilation_front_running,
                (*this).saved_concurrent_recompilation_front_running,
            );
        }
        if (*this).saved_concurrent_turbofan_max_threads != (*V8_FLAGS.p()).concurrent_turbofan_max_threads.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_turbofan_max_threads,
                (*this).saved_concurrent_turbofan_max_threads,
            );
        }
        if (*this).saved_stress_concurrent_inlining != (*V8_FLAGS.p()).stress_concurrent_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_concurrent_inlining,
                (*this).saved_stress_concurrent_inlining,
            );
        }
        if (*this).saved_maglev_overwrite_budget != (*V8_FLAGS.p()).maglev_overwrite_budget.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_overwrite_budget,
                (*this).saved_maglev_overwrite_budget,
            );
        }
        if (*this).saved_maglev_overwrite_osr_budget != (*V8_FLAGS.p()).maglev_overwrite_osr_budget.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_overwrite_osr_budget,
                (*this).saved_maglev_overwrite_osr_budget,
            );
        }
        if (*this).saved_stress_concurrent_inlining_attach_code
            != (*V8_FLAGS.p()).stress_concurrent_inlining_attach_code.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_concurrent_inlining_attach_code,
                (*this).saved_stress_concurrent_inlining_attach_code,
            );
        }
        if (*this).saved_max_serializer_nesting != (*V8_FLAGS.p()).max_serializer_nesting.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_serializer_nesting,
                (*this).saved_max_serializer_nesting,
            );
        }
        if (*this).saved_trace_heap_broker_verbose != (*V8_FLAGS.p()).trace_heap_broker_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_heap_broker_verbose,
                (*this).saved_trace_heap_broker_verbose,
            );
        }
        if (*this).saved_trace_heap_broker != (*V8_FLAGS.p()).trace_heap_broker.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_heap_broker, (*this).saved_trace_heap_broker);
        }
        // Flags for stress-testing the compiler.
        if (*this).saved_stress_runs != (*V8_FLAGS.p()).stress_runs.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).stress_runs, (*this).saved_stress_runs);
        }
        if (*this).saved_deopt_every_n_times != (*V8_FLAGS.p()).deopt_every_n_times.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).deopt_every_n_times,
                (*this).saved_deopt_every_n_times,
            );
        }
        if (*this).saved_print_deopt_stress != (*V8_FLAGS.p()).print_deopt_stress.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_deopt_stress, (*this).saved_print_deopt_stress);
        }
        if (*this).saved_disable_loop_stack_checks != (*V8_FLAGS.p()).disable_loop_stack_checks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).disable_loop_stack_checks,
                (*this).saved_disable_loop_stack_checks,
            );
        }
        // Flags for TurboFan.

        if (*this).saved_turbofan != (*V8_FLAGS.p()).turbofan.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbofan, (*this).saved_turbofan);
        }
        if (*this).saved_turbo_wasm_address_reassociation != (*V8_FLAGS.p()).turbo_wasm_address_reassociation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_wasm_address_reassociation,
                (*this).saved_turbo_wasm_address_reassociation,
            );
        }
        if (*this).saved_concurrent_turbo_tracing != (*V8_FLAGS.p()).concurrent_turbo_tracing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_turbo_tracing,
                (*this).saved_concurrent_turbo_tracing,
            );
        }
        if (*this).saved_optimize_maglev_optimizes_to_turbofan
            != (*V8_FLAGS.p()).optimize_maglev_optimizes_to_turbofan.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).optimize_maglev_optimizes_to_turbofan,
                (*this).saved_optimize_maglev_optimizes_to_turbofan,
            );
        }
        if (*this).saved_turbo_filter != (*V8_FLAGS.p()).turbo_filter.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_filter, (*this).saved_turbo_filter);
        }
        if (*this).saved_trace_turbo != (*V8_FLAGS.p()).trace_turbo.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_turbo, (*this).saved_trace_turbo);
        }
        if (*this).saved_trace_turbo_path != (*V8_FLAGS.p()).trace_turbo_path.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_path,
                (*this).saved_trace_turbo_path,
            );
        }
        if (*this).saved_trace_turbo_filter != (*V8_FLAGS.p()).trace_turbo_filter.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_filter,
                (*this).saved_trace_turbo_filter,
            );
        }
        if (*this).saved_trace_turbo_graph != (*V8_FLAGS.p()).trace_turbo_graph.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_turbo_graph, (*this).saved_trace_turbo_graph);
        }
        if (*this).saved_trace_turbo_scheduled != (*V8_FLAGS.p()).trace_turbo_scheduled.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_scheduled,
                (*this).saved_trace_turbo_scheduled,
            );
        }
        if (*this).saved_trace_turbo_file_prefix != (*V8_FLAGS.p()).trace_turbo_file_prefix.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_file_prefix,
                (*this).saved_trace_turbo_file_prefix,
            );
        }
        if (*this).saved_trace_turbo_cfg_file != (*V8_FLAGS.p()).trace_turbo_cfg_file.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_cfg_file,
                (*this).saved_trace_turbo_cfg_file,
            );
        }
        if (*this).saved_trace_turbo_types != (*V8_FLAGS.p()).trace_turbo_types.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_turbo_types, (*this).saved_trace_turbo_types);
        }
        if (*this).saved_trace_turbo_scheduler != (*V8_FLAGS.p()).trace_turbo_scheduler.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_scheduler,
                (*this).saved_trace_turbo_scheduler,
            );
        }
        if (*this).saved_trace_turbo_reduction != (*V8_FLAGS.p()).trace_turbo_reduction.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_reduction,
                (*this).saved_trace_turbo_reduction,
            );
        }
        if (*this).saved_trace_turbo_bailouts != (*V8_FLAGS.p()).trace_turbo_bailouts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_bailouts,
                (*this).saved_trace_turbo_bailouts,
            );
        }
        if (*this).saved_trace_turbo_stack_accesses != (*V8_FLAGS.p()).trace_turbo_stack_accesses.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_stack_accesses,
                (*this).saved_trace_turbo_stack_accesses,
            );
        }
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        if (*this).saved_fuzzing_and_concurrent_recompilation
            != (*V8_FLAGS.p()).fuzzing_and_concurrent_recompilation.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).fuzzing_and_concurrent_recompilation,
                (*this).saved_fuzzing_and_concurrent_recompilation,
            );
        }
        if (*this).saved_turbo_verify != (*V8_FLAGS.p()).turbo_verify.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_verify, (*this).saved_turbo_verify);
        }
        if (*this).saved_turbo_verify_machine_graph != (*V8_FLAGS.p()).turbo_verify_machine_graph.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_verify_machine_graph,
                (*this).saved_turbo_verify_machine_graph,
            );
        }
        if (*this).saved_trace_verify_csa != (*V8_FLAGS.p()).trace_verify_csa.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_verify_csa, (*this).saved_trace_verify_csa);
        }
        if (*this).saved_csa_trap_on_node != (*V8_FLAGS.p()).csa_trap_on_node.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).csa_trap_on_node,
                (*this).saved_csa_trap_on_node,
            );
        }
        if (*this).saved_builtins_effects_src != (*V8_FLAGS.p()).builtins_effects_src.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).builtins_effects_src,
                (*this).saved_builtins_effects_src,
            );
        }
        if (*this).saved_turbo_stats != (*V8_FLAGS.p()).turbo_stats.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_stats, (*this).saved_turbo_stats);
        }
        if (*this).saved_turbo_stats_nvp != (*V8_FLAGS.p()).turbo_stats_nvp.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_stats_nvp, (*this).saved_turbo_stats_nvp);
        }
        if (*this).saved_turbo_stats_wasm != (*V8_FLAGS.p()).turbo_stats_wasm.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_stats_wasm, (*this).saved_turbo_stats_wasm);
        }
        if (*this).saved_turbo_inlining != (*V8_FLAGS.p()).turbo_inlining.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_inlining, (*this).saved_turbo_inlining);
        }
        if (*this).saved_forin_enumerator_holder != (*V8_FLAGS.p()).forin_enumerator_holder.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).forin_enumerator_holder,
                (*this).saved_forin_enumerator_holder,
            );
        }
        if (*this).saved_turbo_elide_frames != (*V8_FLAGS.p()).turbo_elide_frames.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_elide_frames, (*this).saved_turbo_elide_frames);
        }
        if (*this).saved_max_inlined_bytecode_size != (*V8_FLAGS.p()).max_inlined_bytecode_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size,
                (*this).saved_max_inlined_bytecode_size,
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
        if (*this).saved_max_inlined_bytecode_size_cumulative
            != (*V8_FLAGS.p()).max_inlined_bytecode_size_cumulative.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_cumulative,
                (*this).saved_max_inlined_bytecode_size_cumulative,
            );
        }
        if (*this).saved_max_inlined_bytecode_size_absolute
            != (*V8_FLAGS.p()).max_inlined_bytecode_size_absolute.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_absolute,
                (*this).saved_max_inlined_bytecode_size_absolute,
            );
        }
        if (*this).saved_max_inlined_bytecode_size_small_total
            != (*V8_FLAGS.p()).max_inlined_bytecode_size_small_total.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_small_total,
                (*this).saved_max_inlined_bytecode_size_small_total,
            );
        }
        if (*this).saved_reserve_inline_budget_scale_factor
            != (*V8_FLAGS.p()).reserve_inline_budget_scale_factor.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).reserve_inline_budget_scale_factor,
                (*this).saved_reserve_inline_budget_scale_factor,
            );
        }
        if (*this).saved_max_inlined_bytecode_size_small != (*V8_FLAGS.p()).max_inlined_bytecode_size_small.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_small,
                (*this).saved_max_inlined_bytecode_size_small,
            );
        }
        if (*this).saved_max_inlined_bytecode_size_small_with_heapnum_in_out
            != (*V8_FLAGS.p()).max_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_small_with_heapnum_in_out,
                (*this).saved_max_inlined_bytecode_size_small_with_heapnum_in_out,
            );
        }
        if (*this).saved_max_optimized_bytecode_size != (*V8_FLAGS.p()).max_optimized_bytecode_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_optimized_bytecode_size,
                (*this).saved_max_optimized_bytecode_size,
            );
        }
        if (*this).saved_max_maglev_optimized_bytecode_size
            != (*V8_FLAGS.p()).max_maglev_optimized_bytecode_size.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_optimized_bytecode_size,
                (*this).saved_max_maglev_optimized_bytecode_size,
            );
        }
        if (*this).saved_min_inlining_frequency != (*V8_FLAGS.p()).min_inlining_frequency.value() {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).min_inlining_frequency,
                (*this).saved_min_inlining_frequency,
            );
        }
        if (*this).saved_stress_inline != (*V8_FLAGS.p()).stress_inline.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_inline, (*this).saved_stress_inline);
        }
        if (*this).saved_trace_turbo_inlining != (*V8_FLAGS.p()).trace_turbo_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_inlining,
                (*this).saved_trace_turbo_inlining,
            );
        }
        if (*this).saved_turbo_inline_array_builtins != (*V8_FLAGS.p()).turbo_inline_array_builtins.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_inline_array_builtins,
                (*this).saved_turbo_inline_array_builtins,
            );
        }
        if (*this).saved_use_osr != (*V8_FLAGS.p()).use_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).use_osr, (*this).saved_use_osr);
        }
        if (*this).saved_maglev_osr != (*V8_FLAGS.p()).maglev_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).maglev_osr, (*this).saved_maglev_osr);
        }
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        if (*this).saved_max_maglev_eager_inlined_bytecode_size
            != (*V8_FLAGS.p()).max_maglev_eager_inlined_bytecode_size.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_maglev_eager_inlined_bytecode_size,
                (*this).saved_max_maglev_eager_inlined_bytecode_size,
            );
        }
        if (*this).saved_max_turbolev_eager_inlined_bytecode_size
            != (*V8_FLAGS.p()).max_turbolev_eager_inlined_bytecode_size.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_turbolev_eager_inlined_bytecode_size,
                (*this).saved_max_turbolev_eager_inlined_bytecode_size,
            );
        }
        if (*this).saved_concurrent_osr != (*V8_FLAGS.p()).concurrent_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).concurrent_osr, (*this).saved_concurrent_osr);
        }
        if (*this).saved_maglev_allocation_folding != (*V8_FLAGS.p()).maglev_allocation_folding.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_allocation_folding,
                (*this).saved_maglev_allocation_folding,
            );
        }
        if (*this).saved_maglev_escape_analysis != (*V8_FLAGS.p()).maglev_escape_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).maglev_escape_analysis,
                (*this).saved_maglev_escape_analysis,
            );
        }
        if (*this).saved_trace_maglev_escape_analysis != (*V8_FLAGS.p()).trace_maglev_escape_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_maglev_escape_analysis,
                (*this).saved_trace_maglev_escape_analysis,
            );
        }
        if (*this).saved_trace_osr != (*V8_FLAGS.p()).trace_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_osr, (*this).saved_trace_osr);
        }
        if (*this).saved_log_or_trace_osr != (*V8_FLAGS.p()).log_or_trace_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_or_trace_osr, (*this).saved_log_or_trace_osr);
        }
        if (*this).saved_analyze_environment_liveness != (*V8_FLAGS.p()).analyze_environment_liveness.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).analyze_environment_liveness,
                (*this).saved_analyze_environment_liveness,
            );
        }
        if (*this).saved_trace_environment_liveness != (*V8_FLAGS.p()).trace_environment_liveness.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_environment_liveness,
                (*this).saved_trace_environment_liveness,
            );
        }
        if (*this).saved_turbo_load_elimination != (*V8_FLAGS.p()).turbo_load_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_load_elimination,
                (*this).saved_turbo_load_elimination,
            );
        }
        if (*this).saved_trace_turbo_load_elimination != (*V8_FLAGS.p()).trace_turbo_load_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_load_elimination,
                (*this).saved_trace_turbo_load_elimination,
            );
        }
        if (*this).saved_turbo_profiling != (*V8_FLAGS.p()).turbo_profiling.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_profiling, (*this).saved_turbo_profiling);
        }
        if (*this).saved_turbo_profiling_verbose != (*V8_FLAGS.p()).turbo_profiling_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_profiling_verbose,
                (*this).saved_turbo_profiling_verbose,
            );
        }
        if (*this).saved_turbo_profiling_output != (*V8_FLAGS.p()).turbo_profiling_output.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_profiling_output,
                (*this).saved_turbo_profiling_output,
            );
        }
        if (*this).saved_reorder_builtins != (*V8_FLAGS.p()).reorder_builtins.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).reorder_builtins, (*this).saved_reorder_builtins);
        }
        if (*this).saved_abort_on_bad_builtin_profile_data != (*V8_FLAGS.p()).abort_on_bad_builtin_profile_data.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).abort_on_bad_builtin_profile_data,
                (*this).saved_abort_on_bad_builtin_profile_data,
            );
        }
        if (*this).saved_warn_about_builtin_profile_data != (*V8_FLAGS.p()).warn_about_builtin_profile_data.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).warn_about_builtin_profile_data,
                (*this).saved_warn_about_builtin_profile_data,
            );
        }
        if (*this).saved_dump_builtins_hashes_to_file != (*V8_FLAGS.p()).dump_builtins_hashes_to_file.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).dump_builtins_hashes_to_file,
                (*this).saved_dump_builtins_hashes_to_file,
            );
        }
        if (*this).saved_turbo_verify_allocation != (*V8_FLAGS.p()).turbo_verify_allocation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_verify_allocation,
                (*this).saved_turbo_verify_allocation,
            );
        }
        if (*this).saved_turbo_move_optimization != (*V8_FLAGS.p()).turbo_move_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_move_optimization,
                (*this).saved_turbo_move_optimization,
            );
        }
        if (*this).saved_turbo_jt != (*V8_FLAGS.p()).turbo_jt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_jt, (*this).saved_turbo_jt);
        }
        if (*this).saved_turbo_loop_peeling != (*V8_FLAGS.p()).turbo_loop_peeling.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_loop_peeling, (*this).saved_turbo_loop_peeling);
        }
        if (*this).saved_turbo_loop_variable != (*V8_FLAGS.p()).turbo_loop_variable.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_loop_variable,
                (*this).saved_turbo_loop_variable,
            );
        }
        if (*this).saved_turbo_loop_rotation != (*V8_FLAGS.p()).turbo_loop_rotation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_loop_rotation,
                (*this).saved_turbo_loop_rotation,
            );
        }
        if (*this).saved_turbo_cf_optimization != (*V8_FLAGS.p()).turbo_cf_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_cf_optimization,
                (*this).saved_turbo_cf_optimization,
            );
        }
        if (*this).saved_turbo_escape != (*V8_FLAGS.p()).turbo_escape.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbo_escape, (*this).saved_turbo_escape);
        }
        if (*this).saved_turbo_allocation_folding != (*V8_FLAGS.p()).turbo_allocation_folding.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_allocation_folding,
                (*this).saved_turbo_allocation_folding,
            );
        }
        if (*this).saved_turbo_instruction_scheduling != (*V8_FLAGS.p()).turbo_instruction_scheduling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_instruction_scheduling,
                (*this).saved_turbo_instruction_scheduling,
            );
        }
        if (*this).saved_experimental_turbo_instruction_scheduling
            != (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling,
                (*this).saved_experimental_turbo_instruction_scheduling,
            );
        }
        if (*this).saved_turbo_stress_instruction_scheduling
            != (*V8_FLAGS.p()).turbo_stress_instruction_scheduling.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_stress_instruction_scheduling,
                (*this).saved_turbo_stress_instruction_scheduling,
            );
        }
        if (*this).saved_trace_turbo_instruction_scheduling
            != (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbo_instruction_scheduling,
                (*this).saved_trace_turbo_instruction_scheduling,
            );
        }
        if (*this).saved_turbo_store_elimination != (*V8_FLAGS.p()).turbo_store_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_store_elimination,
                (*this).saved_turbo_store_elimination,
            );
        }
        if (*this).saved_trace_store_elimination != (*V8_FLAGS.p()).trace_store_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_store_elimination,
                (*this).saved_trace_store_elimination,
            );
        }
        if (*this).saved_turbo_rewrite_far_jumps != (*V8_FLAGS.p()).turbo_rewrite_far_jumps.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_rewrite_far_jumps,
                (*this).saved_turbo_rewrite_far_jumps,
            );
        }
        if (*this).saved_stress_gc_during_compilation != (*V8_FLAGS.p()).stress_gc_during_compilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_gc_during_compilation,
                (*this).saved_stress_gc_during_compilation,
            );
        }
        if (*this).saved_turbo_fast_api_calls != (*V8_FLAGS.p()).turbo_fast_api_calls.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_fast_api_calls,
                (*this).saved_turbo_fast_api_calls,
            );
        }
        if (*this).saved_fast_api_allow_float_in_sim != (*V8_FLAGS.p()).fast_api_allow_float_in_sim.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).fast_api_allow_float_in_sim,
                (*this).saved_fast_api_allow_float_in_sim,
            );
        }
        if (*this).saved_turbo_inline_js_wasm_calls != (*V8_FLAGS.p()).turbo_inline_js_wasm_calls.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_inline_js_wasm_calls,
                (*this).saved_turbo_inline_js_wasm_calls,
            );
        }
        if (*this).saved_turbo_optimize_inlined_js_wasm_wrappers
            != (*V8_FLAGS.p()).turbo_optimize_inlined_js_wasm_wrappers.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_optimize_inlined_js_wasm_wrappers,
                (*this).saved_turbo_optimize_inlined_js_wasm_wrappers,
            );
        }
        if (*this).saved_turbo_optimize_apply != (*V8_FLAGS.p()).turbo_optimize_apply.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_optimize_apply,
                (*this).saved_turbo_optimize_apply,
            );
        }
        if (*this).saved_turbo_optimize_math_minmax != (*V8_FLAGS.p()).turbo_optimize_math_minmax.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_optimize_math_minmax,
                (*this).saved_turbo_optimize_math_minmax,
            );
        }
        if (*this).saved_turboshaft != (*V8_FLAGS.p()).turboshaft.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turboshaft, (*this).saved_turboshaft);
        }
        if (*this).saved_turboshaft_enable_debug_features != (*V8_FLAGS.p()).turboshaft_enable_debug_features.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_enable_debug_features,
                (*this).saved_turboshaft_enable_debug_features,
            );
        }
        if (*this).saved_turboshaft_wasm_load_elimination != (*V8_FLAGS.p()).turboshaft_wasm_load_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_wasm_load_elimination,
                (*this).saved_turboshaft_wasm_load_elimination,
            );
        }
        if (*this).saved_wasm_in_js_inlining_body != (*V8_FLAGS.p()).wasm_in_js_inlining_body.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_in_js_inlining_body,
                (*this).saved_wasm_in_js_inlining_body,
            );
        }
        if (*this).saved_wasm_in_js_inlining_wrapper != (*V8_FLAGS.p()).wasm_in_js_inlining_wrapper.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_in_js_inlining_wrapper,
                (*this).saved_wasm_in_js_inlining_wrapper,
            );
        }
        if (*this).saved_wasm_in_js_inlining_opt != (*V8_FLAGS.p()).wasm_in_js_inlining_opt.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_in_js_inlining_opt,
                (*this).saved_wasm_in_js_inlining_opt,
            );
        }
        if (*this).saved_turboshaft_load_elimination != (*V8_FLAGS.p()).turboshaft_load_elimination.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_load_elimination,
                (*this).saved_turboshaft_load_elimination,
            );
        }
        if (*this).saved_turboshaft_loop_unrolling != (*V8_FLAGS.p()).turboshaft_loop_unrolling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_loop_unrolling,
                (*this).saved_turboshaft_loop_unrolling,
            );
        }
        if (*this).saved_turboshaft_loop_optimization != (*V8_FLAGS.p()).turboshaft_loop_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_loop_optimization,
                (*this).saved_turboshaft_loop_optimization,
            );
        }
        if (*this).saved_turboshaft_random_rescheduling != (*V8_FLAGS.p()).turboshaft_random_rescheduling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_random_rescheduling,
                (*this).saved_turboshaft_random_rescheduling,
            );
        }
        if (*this).saved_turboshaft_string_concat_escape_analysis
            != (*V8_FLAGS.p()).turboshaft_string_concat_escape_analysis.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_string_concat_escape_analysis,
                (*this).saved_turboshaft_string_concat_escape_analysis,
            );
        }
        if (*this).saved_turboshaft_max_inline_string_equal_length
            != (*V8_FLAGS.p()).turboshaft_max_inline_string_equal_length.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_max_inline_string_equal_length,
                (*this).saved_turboshaft_max_inline_string_equal_length,
            );
        }
        if (*this).saved_turboshaft_trusted_load_elimination
            != (*V8_FLAGS.p()).turboshaft_trusted_load_elimination.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_trusted_load_elimination,
                (*this).saved_turboshaft_trusted_load_elimination,
            );
        }
        if (*this).saved_turboshaft_typed_optimizations != (*V8_FLAGS.p()).turboshaft_typed_optimizations.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turboshaft_typed_optimizations,
                (*this).saved_turboshaft_typed_optimizations,
            );
        }
        if (*this).saved_turbolev != (*V8_FLAGS.p()).turbolev.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbolev, (*this).saved_turbolev);
        }
        if (*this).saved_print_turbolev_frontend != (*V8_FLAGS.p()).print_turbolev_frontend.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_turbolev_frontend,
                (*this).saved_print_turbolev_frontend,
            );
        }
        if (*this).saved_turbolev_phase_filter != (*V8_FLAGS.p()).turbolev_phase_filter.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_phase_filter,
                (*this).saved_turbolev_phase_filter,
            );
        }
        if (*this).saved_print_turbolev_inline_functions != (*V8_FLAGS.p()).print_turbolev_inline_functions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_turbolev_inline_functions,
                (*this).saved_print_turbolev_inline_functions,
            );
        }
        if (*this).saved_turbolev_future != (*V8_FLAGS.p()).turbolev_future.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).turbolev_future, (*this).saved_turbolev_future);
        }
        if (*this).saved_turbolev_escape_analysis != (*V8_FLAGS.p()).turbolev_escape_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbolev_escape_analysis,
                (*this).saved_turbolev_escape_analysis,
            );
        }
        if (*this).saved_trace_turbolev_escape_analysis != (*V8_FLAGS.p()).trace_turbolev_escape_analysis.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_turbolev_escape_analysis,
                (*this).saved_trace_turbolev_escape_analysis,
            );
        }
        if (*this).saved_typed_array_length_loading != (*V8_FLAGS.p()).typed_array_length_loading.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).typed_array_length_loading,
                (*this).saved_typed_array_length_loading,
            );
        }
        if (*this).saved_deduplicate_heap_number_requests != (*V8_FLAGS.p()).deduplicate_heap_number_requests.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).deduplicate_heap_number_requests,
                (*this).saved_deduplicate_heap_number_requests,
            );
        }
        if (*this).saved_profile_guided_optimization != (*V8_FLAGS.p()).profile_guided_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).profile_guided_optimization,
                (*this).saved_profile_guided_optimization,
            );
        }
        if (*this).saved_profile_guided_optimization_for_empty_feedback_vector
            != (*V8_FLAGS.p()).profile_guided_optimization_for_empty_feedback_vector.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).profile_guided_optimization_for_empty_feedback_vector,
                (*this).saved_profile_guided_optimization_for_empty_feedback_vector,
            );
        }
        if (*this).saved_invocation_count_for_early_optimization
            != (*V8_FLAGS.p()).invocation_count_for_early_optimization.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_early_optimization,
                (*this).saved_invocation_count_for_early_optimization,
            );
        }
        if (*this).saved_invocation_count_for_maglev_with_delay
            != (*V8_FLAGS.p()).invocation_count_for_maglev_with_delay.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).invocation_count_for_maglev_with_delay,
                (*this).saved_invocation_count_for_maglev_with_delay,
            );
        }
        // Favor memory over execution speed.
        if (*this).saved_optimize_for_size != (*V8_FLAGS.p()).optimize_for_size.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).optimize_for_size, (*this).saved_optimize_for_size);
        }
        if (*this).saved_reopt_after_lazy_deopts != (*V8_FLAGS.p()).reopt_after_lazy_deopts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).reopt_after_lazy_deopts,
                (*this).saved_reopt_after_lazy_deopts,
            );
        }
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        if (*this).saved_verify_get_js_builtin_state != (*V8_FLAGS.p()).verify_get_js_builtin_state.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).verify_get_js_builtin_state,
                (*this).saved_verify_get_js_builtin_state,
            );
        }
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        if (*this).saved_experimental_fuzzing != (*V8_FLAGS.p()).experimental_fuzzing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_fuzzing,
                (*this).saved_experimental_fuzzing,
            );
        }
        if (*this).saved_future != (*V8_FLAGS.p()).future.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).future, (*this).saved_future);
        }
        if (*this).saved_harmony != (*V8_FLAGS.p()).harmony.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).harmony, (*this).saved_harmony);
        }
        if (*this).saved_js_staging != (*V8_FLAGS.p()).js_staging.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_staging, (*this).saved_js_staging);
        }
        if (*this).saved_wasm_staging != (*V8_FLAGS.p()).wasm_staging.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_staging, (*this).saved_wasm_staging);
        }
        if (*this).saved_js_shipping != (*V8_FLAGS.p()).js_shipping.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_shipping, (*this).saved_js_shipping);
        }
        if (*this).saved_harmony_shipping != (*V8_FLAGS.p()).harmony_shipping.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).harmony_shipping, (*this).saved_harmony_shipping);
        }
        if (*this).saved_harmony_shadow_realm != (*V8_FLAGS.p()).harmony_shadow_realm.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).harmony_shadow_realm,
                (*this).saved_harmony_shadow_realm,
            );
        }
        if (*this).saved_harmony_intl_best_fit_matcher != (*V8_FLAGS.p()).harmony_intl_best_fit_matcher.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).harmony_intl_best_fit_matcher,
                (*this).saved_harmony_intl_best_fit_matcher,
            );
        }
        if (*this).saved_js_decorators != (*V8_FLAGS.p()).js_decorators.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_decorators, (*this).saved_js_decorators);
        }
        if (*this).saved_js_source_phase_imports != (*V8_FLAGS.p()).js_source_phase_imports.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_source_phase_imports,
                (*this).saved_js_source_phase_imports,
            );
        }
        if (*this).saved_sparkplug_inline_smi != (*V8_FLAGS.p()).sparkplug_inline_smi.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sparkplug_inline_smi,
                (*this).saved_sparkplug_inline_smi,
            );
        }
        if (*this).saved_wasm_instruction_tracing != (*V8_FLAGS.p()).wasm_instruction_tracing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_instruction_tracing,
                (*this).saved_wasm_instruction_tracing,
            );
        }
        if (*this).saved_wasm_shared != (*V8_FLAGS.p()).wasm_shared.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_shared, (*this).saved_wasm_shared);
        }
        if (*this).saved_wasm_fp16 != (*V8_FLAGS.p()).wasm_fp16.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_fp16, (*this).saved_wasm_fp16);
        }
        if (*this).saved_wasm_memory_control != (*V8_FLAGS.p()).wasm_memory_control.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_memory_control,
                (*this).saved_wasm_memory_control,
            );
        }
        if (*this).saved_wasm_wasmfx != (*V8_FLAGS.p()).wasm_wasmfx.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_wasmfx, (*this).saved_wasm_wasmfx);
        }
        if (*this).saved_wasm_compilation_hints != (*V8_FLAGS.p()).wasm_compilation_hints.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_compilation_hints,
                (*this).saved_wasm_compilation_hints,
            );
        }
        if (*this).saved_wasm_growable_stacks != (*V8_FLAGS.p()).wasm_growable_stacks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_growable_stacks,
                (*this).saved_wasm_growable_stacks,
            );
        }
        if (*this).saved_wasm_stringref != (*V8_FLAGS.p()).wasm_stringref.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_stringref, (*this).saved_wasm_stringref);
        }
        if (*this).saved_wasm_imported_strings_utf8 != (*V8_FLAGS.p()).wasm_imported_strings_utf8.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_imported_strings_utf8,
                (*this).saved_wasm_imported_strings_utf8,
            );
        }
        if (*this).saved_wasm_acquire_release != (*V8_FLAGS.p()).wasm_acquire_release.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_acquire_release,
                (*this).saved_wasm_acquire_release,
            );
        }
        if (*this).saved_wasm_compact_imports != (*V8_FLAGS.p()).wasm_compact_imports.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_compact_imports,
                (*this).saved_wasm_compact_imports,
            );
        }
        if (*this).saved_js_immutable_arraybuffer != (*V8_FLAGS.p()).js_immutable_arraybuffer.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_immutable_arraybuffer,
                (*this).saved_js_immutable_arraybuffer,
            );
        }
        if (*this).saved_js_import_bytes != (*V8_FLAGS.p()).js_import_bytes.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_import_bytes, (*this).saved_js_import_bytes);
        }
        if (*this).saved_js_defer_import_eval != (*V8_FLAGS.p()).js_defer_import_eval.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_defer_import_eval,
                (*this).saved_js_defer_import_eval,
            );
        }
        if (*this).saved_js_regexp_buffer_boundaries != (*V8_FLAGS.p()).js_regexp_buffer_boundaries.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_regexp_buffer_boundaries,
                (*this).saved_js_regexp_buffer_boundaries,
            );
        }
        if (*this).saved_always_specialize_for_script_context
            != (*V8_FLAGS.p()).always_specialize_for_script_context.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).always_specialize_for_script_context,
                (*this).saved_always_specialize_for_script_context,
            );
        }
        if (*this).saved_wasm_custom_descriptors != (*V8_FLAGS.p()).wasm_custom_descriptors.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_custom_descriptors,
                (*this).saved_wasm_custom_descriptors,
            );
        }
        if (*this).saved_wasm_revectorize != (*V8_FLAGS.p()).wasm_revectorize.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_revectorize, (*this).saved_wasm_revectorize);
        }
        if (*this).saved_wasm_wide_arithmetic != (*V8_FLAGS.p()).wasm_wide_arithmetic.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_wide_arithmetic,
                (*this).saved_wasm_wide_arithmetic,
            );
        }
        if (*this).saved_harmony_import_attributes != (*V8_FLAGS.p()).harmony_import_attributes.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).harmony_import_attributes,
                (*this).saved_harmony_import_attributes,
            );
        }
        if (*this).saved_harmony_temporal != (*V8_FLAGS.p()).harmony_temporal.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).harmony_temporal, (*this).saved_harmony_temporal);
        }
        if (*this).saved_js_esm_ns_reexport != (*V8_FLAGS.p()).js_esm_ns_reexport.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_esm_ns_reexport, (*this).saved_js_esm_ns_reexport);
        }
        if (*this).saved_js_iterator_join != (*V8_FLAGS.p()).js_iterator_join.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_iterator_join, (*this).saved_js_iterator_join);
        }
        if (*this).saved_js_iterator_sequencing != (*V8_FLAGS.p()).js_iterator_sequencing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_iterator_sequencing,
                (*this).saved_js_iterator_sequencing,
            );
        }
        if (*this).saved_js_joint_iteration != (*V8_FLAGS.p()).js_joint_iteration.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_joint_iteration, (*this).saved_js_joint_iteration);
        }
        if (*this).saved_js_pr_3883 != (*V8_FLAGS.p()).js_pr_3883.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_pr_3883, (*this).saved_js_pr_3883);
        }
        if (*this).saved_js_iterator_includes != (*V8_FLAGS.p()).js_iterator_includes.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).js_iterator_includes,
                (*this).saved_js_iterator_includes,
            );
        }
        if (*this).saved_js_import_text != (*V8_FLAGS.p()).js_import_text.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).js_import_text, (*this).saved_js_import_text);
        }
        if (*this).saved_wasm_legacy_eh != (*V8_FLAGS.p()).wasm_legacy_eh.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_legacy_eh, (*this).saved_wasm_legacy_eh);
        }
        if (*this).saved_sparkplug_plus != (*V8_FLAGS.p()).sparkplug_plus.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).sparkplug_plus, (*this).saved_sparkplug_plus);
        }
        if (*this).saved_homomorphic_ic != (*V8_FLAGS.p()).homomorphic_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).homomorphic_ic, (*this).saved_homomorphic_ic);
        }
        if (*this).saved_code_cache_source_hash_sha256 != (*V8_FLAGS.p()).code_cache_source_hash_sha256.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).code_cache_source_hash_sha256,
                (*this).saved_code_cache_source_hash_sha256,
            );
        }
        // Non-feature flags for WebAssembly.

        if (*this).saved_wasm_generic_wrapper != (*V8_FLAGS.p()).wasm_generic_wrapper.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_generic_wrapper,
                (*this).saved_wasm_generic_wrapper,
            );
        }
        if (*this).saved_wasm_unsafe_fast_api_wrapper != (*V8_FLAGS.p()).wasm_unsafe_fast_api_wrapper.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_unsafe_fast_api_wrapper,
                (*this).saved_wasm_unsafe_fast_api_wrapper,
            );
        }
        if (*this).saved_wasm_num_compilation_tasks != (*V8_FLAGS.p()).wasm_num_compilation_tasks.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_num_compilation_tasks,
                (*this).saved_wasm_num_compilation_tasks,
            );
        }
        if (*this).saved_trace_wasm_offheap_memory != (*V8_FLAGS.p()).trace_wasm_offheap_memory.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_offheap_memory,
                (*this).saved_trace_wasm_offheap_memory,
            );
        }
        if (*this).saved_print_wasm_offheap_memory_size != (*V8_FLAGS.p()).print_wasm_offheap_memory_size.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_wasm_offheap_memory_size,
                (*this).saved_print_wasm_offheap_memory_size,
            );
        }
        if (*this).saved_wasm_test_streaming != (*V8_FLAGS.p()).wasm_test_streaming.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_test_streaming,
                (*this).saved_wasm_test_streaming,
            );
        }
        if (*this).saved_wasm_native_module_cache != (*V8_FLAGS.p()).wasm_native_module_cache.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_native_module_cache,
                (*this).saved_wasm_native_module_cache,
            );
        }
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        if (*this).saved_wasm_max_mem_pages != (*V8_FLAGS.p()).wasm_max_mem_pages.value() {
            FlagValue::<u32>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_max_mem_pages, (*this).saved_wasm_max_mem_pages);
        }
        if (*this).saved_wasm_max_table_size != (*V8_FLAGS.p()).wasm_max_table_size.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_max_table_size,
                (*this).saved_wasm_max_table_size,
            );
        }
        if (*this).saved_wasm_max_committed_code_mb != (*V8_FLAGS.p()).wasm_max_committed_code_mb.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_max_committed_code_mb,
                (*this).saved_wasm_max_committed_code_mb,
            );
        }
        if (*this).saved_wasm_max_code_space_size_mb != (*V8_FLAGS.p()).wasm_max_code_space_size_mb.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_max_code_space_size_mb,
                (*this).saved_wasm_max_code_space_size_mb,
            );
        }
        if (*this).saved_wasm_tier_up != (*V8_FLAGS.p()).wasm_tier_up.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_tier_up, (*this).saved_wasm_tier_up);
        }
        if (*this).saved_wasm_dynamic_tiering != (*V8_FLAGS.p()).wasm_dynamic_tiering.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_dynamic_tiering,
                (*this).saved_wasm_dynamic_tiering,
            );
        }
        if (*this).saved_wasm_sync_tier_up != (*V8_FLAGS.p()).wasm_sync_tier_up.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_sync_tier_up, (*this).saved_wasm_sync_tier_up);
        }
        if (*this).saved_wasm_tiering_budget != (*V8_FLAGS.p()).wasm_tiering_budget.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_tiering_budget,
                (*this).saved_wasm_tiering_budget,
            );
        }
        if (*this).saved_wasm_wrapper_tiering_budget != (*V8_FLAGS.p()).wasm_wrapper_tiering_budget.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_wrapper_tiering_budget,
                (*this).saved_wasm_wrapper_tiering_budget,
            );
        }
        if (*this).saved_max_wasm_functions != (*V8_FLAGS.p()).max_wasm_functions.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).max_wasm_functions, (*this).saved_max_wasm_functions);
        }
        if (*this).saved_wasm_caching_threshold != (*V8_FLAGS.p()).wasm_caching_threshold.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_caching_threshold,
                (*this).saved_wasm_caching_threshold,
            );
        }
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        if (*this).saved_wasm_caching_hard_threshold != (*V8_FLAGS.p()).wasm_caching_hard_threshold.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_caching_hard_threshold,
                (*this).saved_wasm_caching_hard_threshold,
            );
        }
        if (*this).saved_wasm_caching_timeout_ms != (*V8_FLAGS.p()).wasm_caching_timeout_ms.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_caching_timeout_ms,
                (*this).saved_wasm_caching_timeout_ms,
            );
        }
        if (*this).saved_trace_wasm_compilation_times != (*V8_FLAGS.p()).trace_wasm_compilation_times.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_compilation_times,
                (*this).saved_trace_wasm_compilation_times,
            );
        }
        if (*this).saved_wasm_tier_up_filter != (*V8_FLAGS.p()).wasm_tier_up_filter.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_tier_up_filter,
                (*this).saved_wasm_tier_up_filter,
            );
        }
        if (*this).saved_wasm_eager_tier_up_function != (*V8_FLAGS.p()).wasm_eager_tier_up_function.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_eager_tier_up_function,
                (*this).saved_wasm_eager_tier_up_function,
            );
        }
        if (*this).saved_stress_wasm_stack_switching != (*V8_FLAGS.p()).stress_wasm_stack_switching.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_wasm_stack_switching,
                (*this).saved_stress_wasm_stack_switching,
            );
        }
        if (*this).saved_wasm_stack_switching_stack_size != (*V8_FLAGS.p()).wasm_stack_switching_stack_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_stack_switching_stack_size,
                (*this).saved_wasm_stack_switching_stack_size,
            );
        }
        if (*this).saved_wasm_stack_pool_capacity_mb != (*V8_FLAGS.p()).wasm_stack_pool_capacity_mb.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_stack_pool_capacity_mb,
                (*this).saved_wasm_stack_pool_capacity_mb,
            );
        }
        if (*this).saved_liftoff != (*V8_FLAGS.p()).liftoff.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).liftoff, (*this).saved_liftoff);
        }
        if (*this).saved_liftoff_only != (*V8_FLAGS.p()).liftoff_only.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).liftoff_only, (*this).saved_liftoff_only);
        }
        if (*this).saved_trace_wasm_memory != (*V8_FLAGS.p()).trace_wasm_memory.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_wasm_memory, (*this).saved_trace_wasm_memory);
        }
        if (*this).saved_trace_wasm_globals != (*V8_FLAGS.p()).trace_wasm_globals.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_wasm_globals, (*this).saved_trace_wasm_globals);
        }
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        if (*this).saved_wasm_tier_mask_for_testing != (*V8_FLAGS.p()).wasm_tier_mask_for_testing.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing,
                (*this).saved_wasm_tier_mask_for_testing,
            );
        }
        if (*this).saved_wasm_debug_mask_for_testing != (*V8_FLAGS.p()).wasm_debug_mask_for_testing.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing,
                (*this).saved_wasm_debug_mask_for_testing,
            );
        }
        if (*this).saved_wasm_pgo_to_file != (*V8_FLAGS.p()).wasm_pgo_to_file.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_pgo_to_file, (*this).saved_wasm_pgo_to_file);
        }
        if (*this).saved_wasm_pgo_from_file != (*V8_FLAGS.p()).wasm_pgo_from_file.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_pgo_from_file, (*this).saved_wasm_pgo_from_file);
        }
        if (*this).saved_dump_wasm_module_path != (*V8_FLAGS.p()).dump_wasm_module_path.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).dump_wasm_module_path,
                (*this).saved_dump_wasm_module_path,
            );
        }
        if (*this).saved_wasm_fast_api != (*V8_FLAGS.p()).wasm_fast_api.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_fast_api, (*this).saved_wasm_fast_api);
        }
        if (*this).saved_wasm_assert_types != (*V8_FLAGS.p()).wasm_assert_types.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_assert_types, (*this).saved_wasm_assert_types);
        }
        if (*this).saved_wasm_deopt != (*V8_FLAGS.p()).wasm_deopt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_deopt, (*this).saved_wasm_deopt);
        }
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        if (*this).saved_wasm_deopts_per_function_limit != (*V8_FLAGS.p()).wasm_deopts_per_function_limit.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_deopts_per_function_limit,
                (*this).saved_wasm_deopts_per_function_limit,
            );
        }
        // Unsafe additions to the GC proposal for performance experiments.
        if (*this).saved_wasm_assume_ref_cast_succeeds != (*V8_FLAGS.p()).wasm_assume_ref_cast_succeeds.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_assume_ref_cast_succeeds,
                (*this).saved_wasm_assume_ref_cast_succeeds,
            );
        }
        if (*this).saved_wasm_ref_cast_nop != (*V8_FLAGS.p()).wasm_ref_cast_nop.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_ref_cast_nop, (*this).saved_wasm_ref_cast_nop);
        }
        if (*this).saved_wasm_skip_null_checks != (*V8_FLAGS.p()).wasm_skip_null_checks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_skip_null_checks,
                (*this).saved_wasm_skip_null_checks,
            );
        }
        if (*this).saved_wasm_skip_bounds_checks != (*V8_FLAGS.p()).wasm_skip_bounds_checks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_skip_bounds_checks,
                (*this).saved_wasm_skip_bounds_checks,
            );
        }
        // Experimental variants of the Custom Descriptors prototype implementation.
        if (*this).saved_wasm_js_interop != (*V8_FLAGS.p()).wasm_js_interop.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_js_interop, (*this).saved_wasm_js_interop);
        }
        if (*this).saved_wasm_custom_descriptors_permitted != (*V8_FLAGS.p()).wasm_custom_descriptors_permitted.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_custom_descriptors_permitted,
                (*this).saved_wasm_custom_descriptors_permitted,
            );
        }
        if (*this).saved_wasm_merged_descriptors != (*V8_FLAGS.p()).wasm_merged_descriptors.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_merged_descriptors,
                (*this).saved_wasm_merged_descriptors,
            );
        }
        if (*this).saved_wasm_bounds_checks != (*V8_FLAGS.p()).wasm_bounds_checks.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_bounds_checks, (*this).saved_wasm_bounds_checks);
        }
        if (*this).saved_wasm_stack_checks != (*V8_FLAGS.p()).wasm_stack_checks.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_stack_checks, (*this).saved_wasm_stack_checks);
        }
        if (*this).saved_wasm_enforce_bounds_checks != (*V8_FLAGS.p()).wasm_enforce_bounds_checks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks,
                (*this).saved_wasm_enforce_bounds_checks,
            );
        }
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        if (*this).saved_wasm_partial_oob_writes_are_noops != (*V8_FLAGS.p()).wasm_partial_oob_writes_are_noops.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_partial_oob_writes_are_noops,
                (*this).saved_wasm_partial_oob_writes_are_noops,
            );
        }
        if (*this).saved_wasm_math_intrinsics != (*V8_FLAGS.p()).wasm_math_intrinsics.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_math_intrinsics,
                (*this).saved_wasm_math_intrinsics,
            );
        }
        if (*this).saved_wasm_inlining != (*V8_FLAGS.p()).wasm_inlining.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_inlining, (*this).saved_wasm_inlining);
        }
        if (*this).saved_wasm_inlining_budget != (*V8_FLAGS.p()).wasm_inlining_budget.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_budget,
                (*this).saved_wasm_inlining_budget,
            );
        }
        if (*this).saved_wasm_inlining_max_size != (*V8_FLAGS.p()).wasm_inlining_max_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_max_size,
                (*this).saved_wasm_inlining_max_size,
            );
        }
        if (*this).saved_wasm_inlining_factor != (*V8_FLAGS.p()).wasm_inlining_factor.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_factor,
                (*this).saved_wasm_inlining_factor,
            );
        }
        if (*this).saved_wasm_inlining_min_budget != (*V8_FLAGS.p()).wasm_inlining_min_budget.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_min_budget,
                (*this).saved_wasm_inlining_min_budget,
            );
        }
        if (*this).saved_wasm_inlining_ignore_call_counts != (*V8_FLAGS.p()).wasm_inlining_ignore_call_counts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_ignore_call_counts,
                (*this).saved_wasm_inlining_ignore_call_counts,
            );
        }
        if (*this).saved_trace_wasm_inlining != (*V8_FLAGS.p()).trace_wasm_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_inlining,
                (*this).saved_trace_wasm_inlining,
            );
        }
        if (*this).saved_trace_wasm_typer != (*V8_FLAGS.p()).trace_wasm_typer.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_wasm_typer, (*this).saved_trace_wasm_typer);
        }
        if (*this).saved_trace_wasm_simd_shuffle != (*V8_FLAGS.p()).trace_wasm_simd_shuffle.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_simd_shuffle,
                (*this).saved_trace_wasm_simd_shuffle,
            );
        }
        if (*this).saved_wasm_inlining_call_indirect != (*V8_FLAGS.p()).wasm_inlining_call_indirect.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_inlining_call_indirect,
                (*this).saved_wasm_inlining_call_indirect,
            );
        }
        if (*this).saved_wasm_bulkmem_inlining != (*V8_FLAGS.p()).wasm_bulkmem_inlining.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_bulkmem_inlining,
                (*this).saved_wasm_bulkmem_inlining,
            );
        }
        if (*this).saved_wasm_loop_unrolling != (*V8_FLAGS.p()).wasm_loop_unrolling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_loop_unrolling,
                (*this).saved_wasm_loop_unrolling,
            );
        }
        if (*this).saved_wasm_random_rescheduling != (*V8_FLAGS.p()).wasm_random_rescheduling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_random_rescheduling,
                (*this).saved_wasm_random_rescheduling,
            );
        }
        if (*this).saved_wasm_loop_peeling != (*V8_FLAGS.p()).wasm_loop_peeling.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_loop_peeling, (*this).saved_wasm_loop_peeling);
        }
        if (*this).saved_wasm_loop_peeling_max_size != (*V8_FLAGS.p()).wasm_loop_peeling_max_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_loop_peeling_max_size,
                (*this).saved_wasm_loop_peeling_max_size,
            );
        }
        if (*this).saved_trace_wasm_loop_peeling != (*V8_FLAGS.p()).trace_wasm_loop_peeling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_loop_peeling,
                (*this).saved_trace_wasm_loop_peeling,
            );
        }
        if (*this).saved_wasm_fuzzer_gen_test != (*V8_FLAGS.p()).wasm_fuzzer_gen_test.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_fuzzer_gen_test,
                (*this).saved_wasm_fuzzer_gen_test,
            );
        }
        if (*this).saved_print_wasm_code != (*V8_FLAGS.p()).print_wasm_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_wasm_code, (*this).saved_print_wasm_code);
        }
        if (*this).saved_print_wasm_code_function_index != (*V8_FLAGS.p()).print_wasm_code_function_index.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_wasm_code_function_index,
                (*this).saved_print_wasm_code_function_index,
            );
        }
        if (*this).saved_print_wasm_stub_code != (*V8_FLAGS.p()).print_wasm_stub_code.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_wasm_stub_code,
                (*this).saved_print_wasm_stub_code,
            );
        }
        if (*this).saved_wasm_lazy_compilation != (*V8_FLAGS.p()).wasm_lazy_compilation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_lazy_compilation,
                (*this).saved_wasm_lazy_compilation,
            );
        }
        if (*this).saved_wasm_code_gc != (*V8_FLAGS.p()).wasm_code_gc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_code_gc, (*this).saved_wasm_code_gc);
        }
        if (*this).saved_trace_wasm_code_gc != (*V8_FLAGS.p()).trace_wasm_code_gc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_wasm_code_gc, (*this).saved_trace_wasm_code_gc);
        }
        if (*this).saved_stress_wasm_code_gc != (*V8_FLAGS.p()).stress_wasm_code_gc.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_wasm_code_gc,
                (*this).saved_stress_wasm_code_gc,
            );
        }
        if (*this).saved_wasm_max_initial_code_space_reservation
            != (*V8_FLAGS.p()).wasm_max_initial_code_space_reservation.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_max_initial_code_space_reservation,
                (*this).saved_wasm_max_initial_code_space_reservation,
            );
        }
        if (*this).saved_stress_wasm_memory_moving != (*V8_FLAGS.p()).stress_wasm_memory_moving.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_wasm_memory_moving,
                (*this).saved_stress_wasm_memory_moving,
            );
        }
        if (*this).saved_flush_liftoff_code != (*V8_FLAGS.p()).flush_liftoff_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).flush_liftoff_code, (*this).saved_flush_liftoff_code);
        }
        if (*this).saved_stress_branch_hinting != (*V8_FLAGS.p()).stress_branch_hinting.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_branch_hinting,
                (*this).saved_stress_branch_hinting,
            );
        }
        if (*this).saved_wasm_max_module_size != (*V8_FLAGS.p()).wasm_max_module_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_max_module_size,
                (*this).saved_wasm_max_module_size,
            );
        }
        if (*this).saved_wasm_disassembly_max_mb != (*V8_FLAGS.p()).wasm_disassembly_max_mb.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_disassembly_max_mb,
                (*this).saved_wasm_disassembly_max_mb,
            );
        }
        if (*this).saved_wasm_capi_thread_pool_size != (*V8_FLAGS.p()).wasm_capi_thread_pool_size.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_capi_thread_pool_size,
                (*this).saved_wasm_capi_thread_pool_size,
            );
        }
        if (*this).saved_trace_wasm != (*V8_FLAGS.p()).trace_wasm.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_wasm, (*this).saved_trace_wasm);
        }
        // Flags for WASM SIMD256 revectorize

        if (*this).saved_trace_wasm_revectorize != (*V8_FLAGS.p()).trace_wasm_revectorize.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_revectorize,
                (*this).saved_trace_wasm_revectorize,
            );
        }
        if (*this).saved_wasm_memory64_trap_handling != (*V8_FLAGS.p()).wasm_memory64_trap_handling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_memory64_trap_handling,
                (*this).saved_wasm_memory64_trap_handling,
            );
        }
        if (*this).saved_wasm_jitless_if_available_for_testing
            != (*V8_FLAGS.p()).wasm_jitless_if_available_for_testing.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_jitless_if_available_for_testing,
                (*this).saved_wasm_jitless_if_available_for_testing,
            );
        }
        if (*this).saved_wasm_allow_mixed_eh_for_testing != (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing,
                (*this).saved_wasm_allow_mixed_eh_for_testing,
            );
        }
        if (*this).saved_wasm_code_coverage != (*V8_FLAGS.p()).wasm_code_coverage.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).wasm_code_coverage, (*this).saved_wasm_code_coverage);
        }
        if (*this).saved_trace_wasm_compilation_hints != (*V8_FLAGS.p()).trace_wasm_compilation_hints.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_compilation_hints,
                (*this).saved_trace_wasm_compilation_hints,
            );
        }
        if (*this).saved_wasm_generate_compilation_hints != (*V8_FLAGS.p()).wasm_generate_compilation_hints.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).wasm_generate_compilation_hints,
                (*this).saved_wasm_generate_compilation_hints,
            );
        }
        if (*this).saved_trace_wasm_generate_compilation_hints
            != (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints,
                (*this).saved_trace_wasm_generate_compilation_hints,
            );
        }
        if (*this).saved_stress_sampling_allocation_profiler
            != (*V8_FLAGS.p()).stress_sampling_allocation_profiler.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_sampling_allocation_profiler,
                (*this).saved_stress_sampling_allocation_profiler,
            );
        }
        // Garbage collections flags.
        if (*this).saved_lazy_new_space_shrinking != (*V8_FLAGS.p()).lazy_new_space_shrinking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).lazy_new_space_shrinking,
                (*this).saved_lazy_new_space_shrinking,
            );
        }
        if (*this).saved_min_semi_space_size != (*V8_FLAGS.p()).min_semi_space_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).min_semi_space_size,
                (*this).saved_min_semi_space_size,
            );
        }
        if (*this).saved_max_semi_space_size != (*V8_FLAGS.p()).max_semi_space_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_semi_space_size,
                (*this).saved_max_semi_space_size,
            );
        }
        if (*this).saved_semi_space_growth_factor != (*V8_FLAGS.p()).semi_space_growth_factor.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).semi_space_growth_factor,
                (*this).saved_semi_space_growth_factor,
            );
        }
        if (*this).saved_max_old_space_size != (*V8_FLAGS.p()).max_old_space_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_old_space_size,
                (*this).saved_max_old_space_size,
            );
        }
        if (*this).saved_max_heap_size != (*V8_FLAGS.p()).max_heap_size.value() {
            FlagValue::<usize>::overwrite(&raw mut (*V8_FLAGS.p()).max_heap_size, (*this).saved_max_heap_size);
        }
        if (*this).saved_initial_heap_size != (*V8_FLAGS.p()).initial_heap_size.value() {
            FlagValue::<usize>::overwrite(&raw mut (*V8_FLAGS.p()).initial_heap_size, (*this).saved_initial_heap_size);
        }
        if (*this).saved_initial_old_space_size != (*V8_FLAGS.p()).initial_old_space_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).initial_old_space_size,
                (*this).saved_initial_old_space_size,
            );
        }
        if (*this).saved_preconfigured_old_space_size != (*V8_FLAGS.p()).preconfigured_old_space_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).preconfigured_old_space_size,
                (*this).saved_preconfigured_old_space_size,
            );
        }
        if (*this).saved_gc_global != (*V8_FLAGS.p()).gc_global.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).gc_global, (*this).saved_gc_global);
        }
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        if (*this).saved_random_gc_interval != (*V8_FLAGS.p()).random_gc_interval.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).random_gc_interval, (*this).saved_random_gc_interval);
        }
        if (*this).saved_gc_interval != (*V8_FLAGS.p()).gc_interval.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).gc_interval, (*this).saved_gc_interval);
        }
        if (*this).saved_cppgc_random_gc_interval != (*V8_FLAGS.p()).cppgc_random_gc_interval.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).cppgc_random_gc_interval,
                (*this).saved_cppgc_random_gc_interval,
            );
        }
        if (*this).saved_dispatch_table_gc_interval != (*V8_FLAGS.p()).dispatch_table_gc_interval.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).dispatch_table_gc_interval,
                (*this).saved_dispatch_table_gc_interval,
            );
        }
        if (*this).saved_retain_maps_for_n_gc != (*V8_FLAGS.p()).retain_maps_for_n_gc.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).retain_maps_for_n_gc,
                (*this).saved_retain_maps_for_n_gc,
            );
        }
        if (*this).saved_trace_gc != (*V8_FLAGS.p()).trace_gc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_gc, (*this).saved_trace_gc);
        }
        if (*this).saved_trace_gc_nvp != (*V8_FLAGS.p()).trace_gc_nvp.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_gc_nvp, (*this).saved_trace_gc_nvp);
        }
        if (*this).saved_trace_gc_ignore_scavenger != (*V8_FLAGS.p()).trace_gc_ignore_scavenger.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_ignore_scavenger,
                (*this).saved_trace_gc_ignore_scavenger,
            );
        }
        if (*this).saved_trace_memory_reducer != (*V8_FLAGS.p()).trace_memory_reducer.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_memory_reducer,
                (*this).saved_trace_memory_reducer,
            );
        }
        if (*this).saved_trace_gc_verbose != (*V8_FLAGS.p()).trace_gc_verbose.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_gc_verbose, (*this).saved_trace_gc_verbose);
        }
        if (*this).saved_trace_gc_freelists != (*V8_FLAGS.p()).trace_gc_freelists.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_gc_freelists, (*this).saved_trace_gc_freelists);
        }
        if (*this).saved_trace_gc_freelists_verbose != (*V8_FLAGS.p()).trace_gc_freelists_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_freelists_verbose,
                (*this).saved_trace_gc_freelists_verbose,
            );
        }
        if (*this).saved_trace_gc_heap_layout != (*V8_FLAGS.p()).trace_gc_heap_layout.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_heap_layout,
                (*this).saved_trace_gc_heap_layout,
            );
        }
        if (*this).saved_trace_gc_heap_layout_ignore_minor_gc
            != (*V8_FLAGS.p()).trace_gc_heap_layout_ignore_minor_gc.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_heap_layout_ignore_minor_gc,
                (*this).saved_trace_gc_heap_layout_ignore_minor_gc,
            );
        }
        if (*this).saved_trace_evacuation_candidates != (*V8_FLAGS.p()).trace_evacuation_candidates.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_evacuation_candidates,
                (*this).saved_trace_evacuation_candidates,
            );
        }
        if (*this).saved_trace_pending_allocations != (*V8_FLAGS.p()).trace_pending_allocations.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_pending_allocations,
                (*this).saved_trace_pending_allocations,
            );
        }
        if (*this).saved_trace_allocation_stack_interval != (*V8_FLAGS.p()).trace_allocation_stack_interval.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_allocation_stack_interval,
                (*this).saved_trace_allocation_stack_interval,
            );
        }
        if (*this).saved_trace_duplicate_threshold_kb != (*V8_FLAGS.p()).trace_duplicate_threshold_kb.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_duplicate_threshold_kb,
                (*this).saved_trace_duplicate_threshold_kb,
            );
        }
        if (*this).saved_trace_fragmentation != (*V8_FLAGS.p()).trace_fragmentation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_fragmentation,
                (*this).saved_trace_fragmentation,
            );
        }
        if (*this).saved_trace_fragmentation_verbose != (*V8_FLAGS.p()).trace_fragmentation_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_fragmentation_verbose,
                (*this).saved_trace_fragmentation_verbose,
            );
        }
        if (*this).saved_minor_ms_trace_fragmentation != (*V8_FLAGS.p()).minor_ms_trace_fragmentation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_trace_fragmentation,
                (*this).saved_minor_ms_trace_fragmentation,
            );
        }
        if (*this).saved_trace_evacuation != (*V8_FLAGS.p()).trace_evacuation.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_evacuation, (*this).saved_trace_evacuation);
        }
        if (*this).saved_trace_mutator_utilization != (*V8_FLAGS.p()).trace_mutator_utilization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_mutator_utilization,
                (*this).saved_trace_mutator_utilization,
            );
        }
        if (*this).saved_incremental_marking != (*V8_FLAGS.p()).incremental_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking,
                (*this).saved_incremental_marking,
            );
        }
        if (*this).saved_incremental_marking_task != (*V8_FLAGS.p()).incremental_marking_task.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking_task,
                (*this).saved_incremental_marking_task,
            );
        }
        if (*this).saved_incremental_marking_soft_trigger != (*V8_FLAGS.p()).incremental_marking_soft_trigger.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking_soft_trigger,
                (*this).saved_incremental_marking_soft_trigger,
            );
        }
        if (*this).saved_incremental_marking_hard_trigger != (*V8_FLAGS.p()).incremental_marking_hard_trigger.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking_hard_trigger,
                (*this).saved_incremental_marking_hard_trigger,
            );
        }
        if (*this).saved_incremental_marking_unified_schedule
            != (*V8_FLAGS.p()).incremental_marking_unified_schedule.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking_unified_schedule,
                (*this).saved_incremental_marking_unified_schedule,
            );
        }
        if (*this).saved_trace_unmapper != (*V8_FLAGS.p()).trace_unmapper.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_unmapper, (*this).saved_trace_unmapper);
        }
        if (*this).saved_parallel_scavenge != (*V8_FLAGS.p()).parallel_scavenge.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).parallel_scavenge, (*this).saved_parallel_scavenge);
        }
        if (*this).saved_minor_gc_task != (*V8_FLAGS.p()).minor_gc_task.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).minor_gc_task, (*this).saved_minor_gc_task);
        }
        if (*this).saved_minor_gc_task_trigger != (*V8_FLAGS.p()).minor_gc_task_trigger.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_gc_task_trigger,
                (*this).saved_minor_gc_task_trigger,
            );
        }
        if (*this).saved_minor_gc_task_with_lower_priority != (*V8_FLAGS.p()).minor_gc_task_with_lower_priority.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_gc_task_with_lower_priority,
                (*this).saved_minor_gc_task_with_lower_priority,
            );
        }
        if (*this).saved_trace_parallel_scavenge != (*V8_FLAGS.p()).trace_parallel_scavenge.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_parallel_scavenge,
                (*this).saved_trace_parallel_scavenge,
            );
        }
        if (*this).saved_cppgc_young_generation != (*V8_FLAGS.p()).cppgc_young_generation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).cppgc_young_generation,
                (*this).saved_cppgc_young_generation,
            );
        }
        if (*this).saved_optimize_gc_for_battery != (*V8_FLAGS.p()).optimize_gc_for_battery.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).optimize_gc_for_battery,
                (*this).saved_optimize_gc_for_battery,
            );
        }
        if (*this).saved_concurrent_marking != (*V8_FLAGS.p()).concurrent_marking.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).concurrent_marking, (*this).saved_concurrent_marking);
        }
        if (*this).saved_concurrent_marking_max_worker_num != (*V8_FLAGS.p()).concurrent_marking_max_worker_num.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_marking_max_worker_num,
                (*this).saved_concurrent_marking_max_worker_num,
            );
        }
        if (*this).saved_concurrent_array_buffer_sweeping != (*V8_FLAGS.p()).concurrent_array_buffer_sweeping.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping,
                (*this).saved_concurrent_array_buffer_sweeping,
            );
        }
        if (*this).saved_stress_concurrent_allocation != (*V8_FLAGS.p()).stress_concurrent_allocation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_concurrent_allocation,
                (*this).saved_stress_concurrent_allocation,
            );
        }
        if (*this).saved_parallel_marking != (*V8_FLAGS.p()).parallel_marking.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).parallel_marking, (*this).saved_parallel_marking);
        }
        if (*this).saved_ephemeron_fixpoint_iterations != (*V8_FLAGS.p()).ephemeron_fixpoint_iterations.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).ephemeron_fixpoint_iterations,
                (*this).saved_ephemeron_fixpoint_iterations,
            );
        }
        if (*this).saved_trace_concurrent_marking != (*V8_FLAGS.p()).trace_concurrent_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_concurrent_marking,
                (*this).saved_trace_concurrent_marking,
            );
        }
        if (*this).saved_concurrent_sweeping != (*V8_FLAGS.p()).concurrent_sweeping.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_sweeping,
                (*this).saved_concurrent_sweeping,
            );
        }
        if (*this).saved_parallel_compaction != (*V8_FLAGS.p()).parallel_compaction.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_compaction,
                (*this).saved_parallel_compaction,
            );
        }
        if (*this).saved_parallel_pointer_update != (*V8_FLAGS.p()).parallel_pointer_update.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_pointer_update,
                (*this).saved_parallel_pointer_update,
            );
        }
        if (*this).saved_parallel_gc_clearing != (*V8_FLAGS.p()).parallel_gc_clearing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_gc_clearing,
                (*this).saved_parallel_gc_clearing,
            );
        }
        if (*this).saved_detect_ineffective_gcs_near_heap_limit
            != (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit,
                (*this).saved_detect_ineffective_gcs_near_heap_limit,
            );
        }
        if (*this).saved_enforce_global_heap_limit != (*V8_FLAGS.p()).enforce_global_heap_limit.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enforce_global_heap_limit,
                (*this).saved_enforce_global_heap_limit,
            );
        }
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::MAX_BYTE_LENGTH.
        if (*this).saved_maximum_global_heap_limit_factor != (*V8_FLAGS.p()).maximum_global_heap_limit_factor.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).maximum_global_heap_limit_factor,
                (*this).saved_maximum_global_heap_limit_factor,
            );
        }
        if (*this).saved_ineffective_gc_size_threshold != (*V8_FLAGS.p()).ineffective_gc_size_threshold.value() {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).ineffective_gc_size_threshold,
                (*this).saved_ineffective_gc_size_threshold,
            );
        }
        if (*this).saved_ineffective_gc_mutator_utilization_threshold
            != (*V8_FLAGS.p()).ineffective_gc_mutator_utilization_threshold.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).ineffective_gc_mutator_utilization_threshold,
                (*this).saved_ineffective_gc_mutator_utilization_threshold,
            );
        }
        if (*this).saved_trace_incremental_marking != (*V8_FLAGS.p()).trace_incremental_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_incremental_marking,
                (*this).saved_trace_incremental_marking,
            );
        }
        if (*this).saved_print_gc_clearing_dependency_graph
            != (*V8_FLAGS.p()).print_gc_clearing_dependency_graph.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_gc_clearing_dependency_graph,
                (*this).saved_print_gc_clearing_dependency_graph,
            );
        }
        if (*this).saved_trace_stress_marking != (*V8_FLAGS.p()).trace_stress_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_stress_marking,
                (*this).saved_trace_stress_marking,
            );
        }
        if (*this).saved_trace_stress_scavenge != (*V8_FLAGS.p()).trace_stress_scavenge.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_stress_scavenge,
                (*this).saved_trace_stress_scavenge,
            );
        }
        if (*this).saved_track_gc_object_stats != (*V8_FLAGS.p()).track_gc_object_stats.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).track_gc_object_stats,
                (*this).saved_track_gc_object_stats,
            );
        }
        if (*this).saved_trace_gc_object_stats != (*V8_FLAGS.p()).trace_gc_object_stats.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_object_stats,
                (*this).saved_trace_gc_object_stats,
            );
        }
        if (*this).saved_trace_zone_stats != (*V8_FLAGS.p()).trace_zone_stats.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_zone_stats, (*this).saved_trace_zone_stats);
        }
        if (*this).saved_zone_stats_tolerance != (*V8_FLAGS.p()).zone_stats_tolerance.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).zone_stats_tolerance,
                (*this).saved_zone_stats_tolerance,
            );
        }
        if (*this).saved_trace_zone_type_stats != (*V8_FLAGS.p()).trace_zone_type_stats.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_zone_type_stats,
                (*this).saved_trace_zone_type_stats,
            );
        }
        if (*this).saved_gc_stats != (*V8_FLAGS.p()).gc_stats.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).gc_stats, (*this).saved_gc_stats);
        }
        if (*this).saved_trace_gc_object_stats_all_objects != (*V8_FLAGS.p()).trace_gc_object_stats_all_objects.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_gc_object_stats_all_objects,
                (*this).saved_trace_gc_object_stats_all_objects,
            );
        }
        if (*this).saved_track_detached_contexts != (*V8_FLAGS.p()).track_detached_contexts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).track_detached_contexts,
                (*this).saved_track_detached_contexts,
            );
        }
        if (*this).saved_trace_detached_contexts != (*V8_FLAGS.p()).trace_detached_contexts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_detached_contexts,
                (*this).saved_trace_detached_contexts,
            );
        }
        if (*this).saved_safepoint_bump_qos_class != (*V8_FLAGS.p()).safepoint_bump_qos_class.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).safepoint_bump_qos_class,
                (*this).saved_safepoint_bump_qos_class,
            );
        }
        if (*this).saved_freeze_forces_marking_finalization
            != (*V8_FLAGS.p()).freeze_forces_marking_finalization.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).freeze_forces_marking_finalization,
                (*this).saved_freeze_forces_marking_finalization,
            );
        }
        if (*this).saved_move_object_start != (*V8_FLAGS.p()).move_object_start.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).move_object_start, (*this).saved_move_object_start);
        }
        if (*this).saved_memory_reducer != (*V8_FLAGS.p()).memory_reducer.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).memory_reducer, (*this).saved_memory_reducer);
        }
        if (*this).saved_memory_reducer_for_small_heaps != (*V8_FLAGS.p()).memory_reducer_for_small_heaps.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_reducer_for_small_heaps,
                (*this).saved_memory_reducer_for_small_heaps,
            );
        }
        if (*this).saved_memory_reducer_gc_count != (*V8_FLAGS.p()).memory_reducer_gc_count.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_reducer_gc_count,
                (*this).saved_memory_reducer_gc_count,
            );
        }
        if (*this).saved_memory_reducer_delay_ms != (*V8_FLAGS.p()).memory_reducer_delay_ms.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_reducer_delay_ms,
                (*this).saved_memory_reducer_delay_ms,
            );
        }
        if (*this).saved_gc_memory_reducer_start_delay_ms != (*V8_FLAGS.p()).gc_memory_reducer_start_delay_ms.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).gc_memory_reducer_start_delay_ms,
                (*this).saved_gc_memory_reducer_start_delay_ms,
            );
        }
        if (*this).saved_memory_reducer_limit_based != (*V8_FLAGS.p()).memory_reducer_limit_based.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_reducer_limit_based,
                (*this).saved_memory_reducer_limit_based,
            );
        }
        if (*this).saved_external_memory_max_growing_factor
            != (*V8_FLAGS.p()).external_memory_max_growing_factor.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).external_memory_max_growing_factor,
                (*this).saved_external_memory_max_growing_factor,
            );
        }
        if (*this).saved_external_memory_max_reasonable_size
            != (*V8_FLAGS.p()).external_memory_max_reasonable_size.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).external_memory_max_reasonable_size,
                (*this).saved_external_memory_max_reasonable_size,
            );
        }
        if (*this).saved_sqrt_allocation_limits != (*V8_FLAGS.p()).sqrt_allocation_limits.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits,
                (*this).saved_sqrt_allocation_limits,
            );
        }
        if (*this).saved_sqrt_allocation_limits_factor != (*V8_FLAGS.p()).sqrt_allocation_limits_factor.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits_factor,
                (*this).saved_sqrt_allocation_limits_factor,
            );
        }
        if (*this).saved_sqrt_allocation_limits_slow_factor
            != (*V8_FLAGS.p()).sqrt_allocation_limits_slow_factor.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits_slow_factor,
                (*this).saved_sqrt_allocation_limits_slow_factor,
            );
        }
        if (*this).saved_sqrt_allocation_limits_minimal_factor
            != (*V8_FLAGS.p()).sqrt_allocation_limits_minimal_factor.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits_minimal_factor,
                (*this).saved_sqrt_allocation_limits_minimal_factor,
            );
        }
        if (*this).saved_sqrt_allocation_limits_min_growing_factor
            != (*V8_FLAGS.p()).sqrt_allocation_limits_min_growing_factor.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits_min_growing_factor,
                (*this).saved_sqrt_allocation_limits_min_growing_factor,
            );
        }
        if (*this).saved_sqrt_allocation_limits_max_growing_factor
            != (*V8_FLAGS.p()).sqrt_allocation_limits_max_growing_factor.value()
        {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).sqrt_allocation_limits_max_growing_factor,
                (*this).saved_sqrt_allocation_limits_max_growing_factor,
            );
        }
        if (*this).saved_gc_speed_uses_counters != (*V8_FLAGS.p()).gc_speed_uses_counters.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).gc_speed_uses_counters,
                (*this).saved_gc_speed_uses_counters,
            );
        }
        if (*this).saved_heap_growing_percent != (*V8_FLAGS.p()).heap_growing_percent.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_growing_percent,
                (*this).saved_heap_growing_percent,
            );
        }
        if (*this).saved_v8_os_page_size != (*V8_FLAGS.p()).v8_os_page_size.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).v8_os_page_size, (*this).saved_v8_os_page_size);
        }
        if (*this).saved_allocation_buffer_parking != (*V8_FLAGS.p()).allocation_buffer_parking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).allocation_buffer_parking,
                (*this).saved_allocation_buffer_parking,
            );
        }
        if (*this).saved_compact != (*V8_FLAGS.p()).compact.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).compact, (*this).saved_compact);
        }
        if (*this).saved_compact_code_space != (*V8_FLAGS.p()).compact_code_space.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).compact_code_space, (*this).saved_compact_code_space);
        }
        if (*this).saved_compact_on_every_full_gc != (*V8_FLAGS.p()).compact_on_every_full_gc.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).compact_on_every_full_gc,
                (*this).saved_compact_on_every_full_gc,
            );
        }
        if (*this).saved_compaction_on_regular_gcs != (*V8_FLAGS.p()).compaction_on_regular_gcs.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_on_regular_gcs,
                (*this).saved_compaction_on_regular_gcs,
            );
        }
        if (*this).saved_compact_with_stack != (*V8_FLAGS.p()).compact_with_stack.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).compact_with_stack, (*this).saved_compact_with_stack);
        }
        if (*this).saved_compaction_max_evacuated_bytes_mb != (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb,
                (*this).saved_compaction_max_evacuated_bytes_mb,
            );
        }
        if (*this).saved_compaction_max_evacuated_bytes_mb_for_reduce_memory
            != (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory,
                (*this).saved_compaction_max_evacuated_bytes_mb_for_reduce_memory,
            );
        }
        if (*this).saved_compaction_max_evacuated_bytes_mb_for_optimize_memory
            != (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory,
                (*this).saved_compaction_max_evacuated_bytes_mb_for_optimize_memory,
            );
        }
        if (*this).saved_compaction_target_fragmentation_percent_for_reduce_memory
            != (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_reduce_memory.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_reduce_memory,
                (*this).saved_compaction_target_fragmentation_percent_for_reduce_memory,
            );
        }
        if (*this).saved_compaction_target_fragmentation_percent_for_optimize_memory
            != (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_optimize_memory.value()
        {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).compaction_target_fragmentation_percent_for_optimize_memory,
                (*this).saved_compaction_target_fragmentation_percent_for_optimize_memory,
            );
        }
        if (*this).saved_shortcut_strings_with_stack != (*V8_FLAGS.p()).shortcut_strings_with_stack.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).shortcut_strings_with_stack,
                (*this).saved_shortcut_strings_with_stack,
            );
        }
        if (*this).saved_stress_compaction != (*V8_FLAGS.p()).stress_compaction.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_compaction, (*this).saved_stress_compaction);
        }
        if (*this).saved_resize_large_object != (*V8_FLAGS.p()).resize_large_object.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).resize_large_object,
                (*this).saved_resize_large_object,
            );
        }
        if (*this).saved_stress_compaction_random != (*V8_FLAGS.p()).stress_compaction_random.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_compaction_random,
                (*this).saved_stress_compaction_random,
            );
        }
        if (*this).saved_stress_descriptor_array_trimming != (*V8_FLAGS.p()).stress_descriptor_array_trimming.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_descriptor_array_trimming,
                (*this).saved_stress_descriptor_array_trimming,
            );
        }
        if (*this).saved_flush_baseline_code != (*V8_FLAGS.p()).flush_baseline_code.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).flush_baseline_code,
                (*this).saved_flush_baseline_code,
            );
        }
        if (*this).saved_flush_bytecode != (*V8_FLAGS.p()).flush_bytecode.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).flush_bytecode, (*this).saved_flush_bytecode);
        }
        if (*this).saved_bytecode_old_time != (*V8_FLAGS.p()).bytecode_old_time.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).bytecode_old_time, (*this).saved_bytecode_old_time);
        }
        if (*this).saved_stress_flush_code != (*V8_FLAGS.p()).stress_flush_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).stress_flush_code, (*this).saved_stress_flush_code);
        }
        if (*this).saved_trace_flush_code != (*V8_FLAGS.p()).trace_flush_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_flush_code, (*this).saved_trace_flush_code);
        }
        if (*this).saved_use_marking_progress_bar != (*V8_FLAGS.p()).use_marking_progress_bar.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).use_marking_progress_bar,
                (*this).saved_use_marking_progress_bar,
            );
        }
        if (*this).saved_fixed_margin_for_input_handling != (*V8_FLAGS.p()).fixed_margin_for_input_handling.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).fixed_margin_for_input_handling,
                (*this).saved_fixed_margin_for_input_handling,
            );
        }
        if (*this).saved_optimize_for_input_handling != (*V8_FLAGS.p()).optimize_for_input_handling.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).optimize_for_input_handling,
                (*this).saved_optimize_for_input_handling,
            );
        }
        if (*this).saved_stress_per_context_marking_worklist
            != (*V8_FLAGS.p()).stress_per_context_marking_worklist.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_per_context_marking_worklist,
                (*this).saved_stress_per_context_marking_worklist,
            );
        }
        if (*this).saved_stress_incremental_marking != (*V8_FLAGS.p()).stress_incremental_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_incremental_marking,
                (*this).saved_stress_incremental_marking,
            );
        }
        if (*this).saved_memory_pool != (*V8_FLAGS.p()).memory_pool.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).memory_pool, (*this).saved_memory_pool);
        }
        if (*this).saved_memory_pool_share_memory_on_teardown
            != (*V8_FLAGS.p()).memory_pool_share_memory_on_teardown.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_pool_share_memory_on_teardown,
                (*this).saved_memory_pool_share_memory_on_teardown,
            );
        }
        if (*this).saved_memory_pool_release_on_malloc_failures
            != (*V8_FLAGS.p()).memory_pool_release_on_malloc_failures.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_pool_release_on_malloc_failures,
                (*this).saved_memory_pool_release_on_malloc_failures,
            );
        }
        if (*this).saved_memory_pool_timeout != (*V8_FLAGS.p()).memory_pool_timeout.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_pool_timeout,
                (*this).saved_memory_pool_timeout,
            );
        }
        if (*this).saved_large_page_pool != (*V8_FLAGS.p()).large_page_pool.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).large_page_pool, (*this).saved_large_page_pool);
        }
        if (*this).saved_max_large_page_pool_size != (*V8_FLAGS.p()).max_large_page_pool_size.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_large_page_pool_size,
                (*this).saved_max_large_page_pool_size,
            );
        }
        if (*this).saved_managed_zone_memory != (*V8_FLAGS.p()).managed_zone_memory.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).managed_zone_memory,
                (*this).saved_managed_zone_memory,
            );
        }
        if (*this).saved_managed_zone_memory_for_isolate_independent_memory
            != (*V8_FLAGS.p()).managed_zone_memory_for_isolate_independent_memory.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).managed_zone_memory_for_isolate_independent_memory,
                (*this).saved_managed_zone_memory_for_isolate_independent_memory,
            );
        }
        if (*this).saved_fuzzer_gc_analysis != (*V8_FLAGS.p()).fuzzer_gc_analysis.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).fuzzer_gc_analysis, (*this).saved_fuzzer_gc_analysis);
        }
        if (*this).saved_stress_marking != (*V8_FLAGS.p()).stress_marking.value() {
            FlagValue::<u32>::overwrite(&raw mut (*V8_FLAGS.p()).stress_marking, (*this).saved_stress_marking);
        }
        if (*this).saved_stress_scavenge != (*V8_FLAGS.p()).stress_scavenge.value() {
            FlagValue::<u32>::overwrite(&raw mut (*V8_FLAGS.p()).stress_scavenge, (*this).saved_stress_scavenge);
        }
        if (*this).saved_reclaim_unmodified_wrappers != (*V8_FLAGS.p()).reclaim_unmodified_wrappers.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).reclaim_unmodified_wrappers,
                (*this).saved_reclaim_unmodified_wrappers,
            );
        }
        if (*this).saved_parallel_reclaim_unmodified_wrappers
            != (*V8_FLAGS.p()).parallel_reclaim_unmodified_wrappers.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_reclaim_unmodified_wrappers,
                (*this).saved_parallel_reclaim_unmodified_wrappers,
            );
        }
        if (*this).saved_concurrent_marking_high_priority_threads
            != (*V8_FLAGS.p()).concurrent_marking_high_priority_threads.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_marking_high_priority_threads,
                (*this).saved_concurrent_marking_high_priority_threads,
            );
        }
        if (*this).saved_disable_abortjs != (*V8_FLAGS.p()).disable_abortjs.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).disable_abortjs, (*this).saved_disable_abortjs);
        }
        if (*this).saved_randomize_all_allocations != (*V8_FLAGS.p()).randomize_all_allocations.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).randomize_all_allocations,
                (*this).saved_randomize_all_allocations,
            );
        }
        if (*this).saved_manual_evacuation_candidates_selection
            != (*V8_FLAGS.p()).manual_evacuation_candidates_selection.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection,
                (*this).saved_manual_evacuation_candidates_selection,
            );
        }
        if (*this).saved_clear_free_memory != (*V8_FLAGS.p()).clear_free_memory.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).clear_free_memory, (*this).saved_clear_free_memory);
        }
        if (*this).saved_idle_gc_on_context_disposal != (*V8_FLAGS.p()).idle_gc_on_context_disposal.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).idle_gc_on_context_disposal,
                (*this).saved_idle_gc_on_context_disposal,
            );
        }
        if (*this).saved_trace_context_disposal != (*V8_FLAGS.p()).trace_context_disposal.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_context_disposal,
                (*this).saved_trace_context_disposal,
            );
        }
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        if (*this).saved_cppheap_incremental_marking != (*V8_FLAGS.p()).cppheap_incremental_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).cppheap_incremental_marking,
                (*this).saved_cppheap_incremental_marking,
            );
        }
        if (*this).saved_cppheap_concurrent_marking != (*V8_FLAGS.p()).cppheap_concurrent_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).cppheap_concurrent_marking,
                (*this).saved_cppheap_concurrent_marking,
            );
        }
        if (*this).saved_memory_balancer != (*V8_FLAGS.p()).memory_balancer.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).memory_balancer, (*this).saved_memory_balancer);
        }
        if (*this).saved_memory_balancer_c_value != (*V8_FLAGS.p()).memory_balancer_c_value.value() {
            FlagValue::<f64>::overwrite(
                &raw mut (*V8_FLAGS.p()).memory_balancer_c_value,
                (*this).saved_memory_balancer_c_value,
            );
        }
        if (*this).saved_trace_memory_balancer != (*V8_FLAGS.p()).trace_memory_balancer.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_memory_balancer,
                (*this).saved_trace_memory_balancer,
            );
        }
        if (*this).saved_enable_sse3 != (*V8_FLAGS.p()).enable_sse3.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_sse3, (*this).saved_enable_sse3);
        }
        if (*this).saved_enable_ssse3 != (*V8_FLAGS.p()).enable_ssse3.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_ssse3, (*this).saved_enable_ssse3);
        }
        if (*this).saved_enable_sse4_1 != (*V8_FLAGS.p()).enable_sse4_1.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_sse4_1, (*this).saved_enable_sse4_1);
        }
        if (*this).saved_enable_sse4_2 != (*V8_FLAGS.p()).enable_sse4_2.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_sse4_2, (*this).saved_enable_sse4_2);
        }
        if (*this).saved_enable_sahf != (*V8_FLAGS.p()).enable_sahf.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_sahf, (*this).saved_enable_sahf);
        }
        if (*this).saved_enable_avx != (*V8_FLAGS.p()).enable_avx.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_avx, (*this).saved_enable_avx);
        }
        if (*this).saved_enable_avx2 != (*V8_FLAGS.p()).enable_avx2.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_avx2, (*this).saved_enable_avx2);
        }
        if (*this).saved_enable_avx_vnni != (*V8_FLAGS.p()).enable_avx_vnni.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_avx_vnni, (*this).saved_enable_avx_vnni);
        }
        if (*this).saved_enable_avx_vnni_int8 != (*V8_FLAGS.p()).enable_avx_vnni_int8.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_avx_vnni_int8,
                (*this).saved_enable_avx_vnni_int8,
            );
        }
        if (*this).saved_enable_fma3 != (*V8_FLAGS.p()).enable_fma3.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_fma3, (*this).saved_enable_fma3);
        }
        if (*this).saved_enable_f16c != (*V8_FLAGS.p()).enable_f16c.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_f16c, (*this).saved_enable_f16c);
        }
        if (*this).saved_enable_bmi1 != (*V8_FLAGS.p()).enable_bmi1.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_bmi1, (*this).saved_enable_bmi1);
        }
        if (*this).saved_enable_bmi2 != (*V8_FLAGS.p()).enable_bmi2.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_bmi2, (*this).saved_enable_bmi2);
        }
        if (*this).saved_enable_lzcnt != (*V8_FLAGS.p()).enable_lzcnt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_lzcnt, (*this).saved_enable_lzcnt);
        }
        if (*this).saved_enable_popcnt != (*V8_FLAGS.p()).enable_popcnt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).enable_popcnt, (*this).saved_enable_popcnt);
        }
        if (*this).saved_arm_arch != (*V8_FLAGS.p()).arm_arch.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).arm_arch, (*this).saved_arm_arch);
        }
        if (*this).saved_force_long_branches != (*V8_FLAGS.p()).force_long_branches.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).force_long_branches,
                (*this).saved_force_long_branches,
            );
        }
        if (*this).saved_mcpu != (*V8_FLAGS.p()).mcpu.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).mcpu, (*this).saved_mcpu);
        }
        if (*this).saved_partial_constant_pool != (*V8_FLAGS.p()).partial_constant_pool.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).partial_constant_pool,
                (*this).saved_partial_constant_pool,
            );
        }
        if (*this).saved_sim_arm64_optional_features != (*V8_FLAGS.p()).sim_arm64_optional_features.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).sim_arm64_optional_features,
                (*this).saved_sim_arm64_optional_features,
            );
        }
        if (*this).saved_sim_arm64_tbi != (*V8_FLAGS.p()).sim_arm64_tbi.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).sim_arm64_tbi, (*this).saved_sim_arm64_tbi);
        }
        if (*this).saved_intel_jcc_erratum_mitigation != (*V8_FLAGS.p()).intel_jcc_erratum_mitigation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).intel_jcc_erratum_mitigation,
                (*this).saved_intel_jcc_erratum_mitigation,
            );
        }
        // Controlling source positions for Torque/CSA code.
        if (*this).saved_enable_source_at_csa_bind != (*V8_FLAGS.p()).enable_source_at_csa_bind.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_source_at_csa_bind,
                (*this).saved_enable_source_at_csa_bind,
            );
        }
        // Deprecated ARM flags (replaced by arm_arch).
        if ne_bool(&raw const (*this).saved_enable_armv7, &(*V8_FLAGS.p()).enable_armv7.value()) {
            FlagValue::<optional<bool>>::overwrite(&raw mut (*V8_FLAGS.p()).enable_armv7, (*this).saved_enable_armv7);
        }
        if ne_bool(&raw const (*this).saved_enable_vfp3, &(*V8_FLAGS.p()).enable_vfp3.value()) {
            FlagValue::<optional<bool>>::overwrite(&raw mut (*V8_FLAGS.p()).enable_vfp3, (*this).saved_enable_vfp3);
        }
        if ne_bool(&raw const (*this).saved_enable_32dregs, &(*V8_FLAGS.p()).enable_32dregs.value()) {
            FlagValue::<optional<bool>>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_32dregs,
                (*this).saved_enable_32dregs,
            );
        }
        if ne_bool(&raw const (*this).saved_enable_neon, &(*V8_FLAGS.p()).enable_neon.value()) {
            FlagValue::<optional<bool>>::overwrite(&raw mut (*V8_FLAGS.p()).enable_neon, (*this).saved_enable_neon);
        }
        if ne_bool(&raw const (*this).saved_enable_sudiv, &(*V8_FLAGS.p()).enable_sudiv.value()) {
            FlagValue::<optional<bool>>::overwrite(&raw mut (*V8_FLAGS.p()).enable_sudiv, (*this).saved_enable_sudiv);
        }
        if ne_bool(&raw const (*this).saved_enable_armv8, &(*V8_FLAGS.p()).enable_armv8.value()) {
            FlagValue::<optional<bool>>::overwrite(&raw mut (*V8_FLAGS.p()).enable_armv8, (*this).saved_enable_armv8);
        }
        // regexp-macro-assembler-*.cc
        if (*this).saved_enable_regexp_unaligned_accesses != (*V8_FLAGS.p()).enable_regexp_unaligned_accesses.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_regexp_unaligned_accesses,
                (*this).saved_enable_regexp_unaligned_accesses,
            );
        }
        // api.cc
        if (*this).saved_script_streaming != (*V8_FLAGS.p()).script_streaming.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).script_streaming, (*this).saved_script_streaming);
        }
        if (*this).saved_stress_background_compile != (*V8_FLAGS.p()).stress_background_compile.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_background_compile,
                (*this).saved_stress_background_compile,
            );
        }
        if (*this).saved_concurrent_cache_deserialization != (*V8_FLAGS.p()).concurrent_cache_deserialization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_cache_deserialization,
                (*this).saved_concurrent_cache_deserialization,
            );
        }
        if (*this).saved_merge_background_deserialized_script_with_compilation_cache
            != (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
                (*this).saved_merge_background_deserialized_script_with_compilation_cache,
            );
        }
        if (*this).saved_verify_code_merge != (*V8_FLAGS.p()).verify_code_merge.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).verify_code_merge, (*this).saved_verify_code_merge);
        }
        // bootstrapper.cc
        if (*this).saved_expose_gc != (*V8_FLAGS.p()).expose_gc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).expose_gc, (*this).saved_expose_gc);
        }
        if (*this).saved_expose_gc_as != (*V8_FLAGS.p()).expose_gc_as.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).expose_gc_as, (*this).saved_expose_gc_as);
        }
        if (*this).saved_expose_externalize_string != (*V8_FLAGS.p()).expose_externalize_string.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).expose_externalize_string,
                (*this).saved_expose_externalize_string,
            );
        }
        if (*this).saved_expose_statistics != (*V8_FLAGS.p()).expose_statistics.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).expose_statistics, (*this).saved_expose_statistics);
        }
        if (*this).saved_expose_trigger_failure != (*V8_FLAGS.p()).expose_trigger_failure.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).expose_trigger_failure,
                (*this).saved_expose_trigger_failure,
            );
        }
        if (*this).saved_stack_trace_limit != (*V8_FLAGS.p()).stack_trace_limit.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).stack_trace_limit, (*this).saved_stack_trace_limit);
        }
        if (*this).saved_builtins_in_stack_traces != (*V8_FLAGS.p()).builtins_in_stack_traces.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).builtins_in_stack_traces,
                (*this).saved_builtins_in_stack_traces,
            );
        }
        if (*this).saved_experimental_stack_trace_frames != (*V8_FLAGS.p()).experimental_stack_trace_frames.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_stack_trace_frames,
                (*this).saved_experimental_stack_trace_frames,
            );
        }
        if (*this).saved_disallow_code_generation_from_strings
            != (*V8_FLAGS.p()).disallow_code_generation_from_strings.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).disallow_code_generation_from_strings,
                (*this).saved_disallow_code_generation_from_strings,
            );
        }
        if (*this).saved_expose_async_hooks != (*V8_FLAGS.p()).expose_async_hooks.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).expose_async_hooks, (*this).saved_expose_async_hooks);
        }
        if (*this).saved_expose_cputracemark_as != (*V8_FLAGS.p()).expose_cputracemark_as.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).expose_cputracemark_as,
                (*this).saved_expose_cputracemark_as,
            );
        }
        if (*this).saved_experimental_report_exceptions_from_callbacks
            != (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks,
                (*this).saved_experimental_report_exceptions_from_callbacks,
            );
        }
        // builtins.cc
        if (*this).saved_allow_unsafe_function_constructor != (*V8_FLAGS.p()).allow_unsafe_function_constructor.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).allow_unsafe_function_constructor,
                (*this).saved_allow_unsafe_function_constructor,
            );
        }
        if (*this).saved_force_slow_path != (*V8_FLAGS.p()).force_slow_path.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).force_slow_path, (*this).saved_force_slow_path);
        }
        if (*this).saved_test_small_max_function_context_stub_size
            != (*V8_FLAGS.p()).test_small_max_function_context_stub_size.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).test_small_max_function_context_stub_size,
                (*this).saved_test_small_max_function_context_stub_size,
            );
        }
        if (*this).saved_fast_api_indexof != (*V8_FLAGS.p()).fast_api_indexof.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).fast_api_indexof, (*this).saved_fast_api_indexof);
        }
        if (*this).saved_fast_api_iterable_to_list != (*V8_FLAGS.p()).fast_api_iterable_to_list.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list,
                (*this).saved_fast_api_iterable_to_list,
            );
        }
        if (*this).saved_inline_new != (*V8_FLAGS.p()).inline_new.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).inline_new, (*this).saved_inline_new);
        }
        // bytecode-generator.cc
        if (*this).saved_switch_table_spread_threshold != (*V8_FLAGS.p()).switch_table_spread_threshold.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).switch_table_spread_threshold,
                (*this).saved_switch_table_spread_threshold,
            );
        }
        if (*this).saved_switch_table_min_cases != (*V8_FLAGS.p()).switch_table_min_cases.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).switch_table_min_cases,
                (*this).saved_switch_table_min_cases,
            );
        }
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        if (*this).saved_stress_lazy_compilation != (*V8_FLAGS.p()).stress_lazy_compilation.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).stress_lazy_compilation,
                (*this).saved_stress_lazy_compilation,
            );
        }
        // codegen-ia32.cc / codegen-arm.cc
        if (*this).saved_trace != (*V8_FLAGS.p()).trace.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace, (*this).saved_trace);
        }
        // codegen.cc
        if (*this).saved_lazy != (*V8_FLAGS.p()).lazy.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).lazy, (*this).saved_lazy);
        }
        if (*this).saved_lazy_eval != (*V8_FLAGS.p()).lazy_eval.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).lazy_eval, (*this).saved_lazy_eval);
        }
        if (*this).saved_lazy_streaming != (*V8_FLAGS.p()).lazy_streaming.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).lazy_streaming, (*this).saved_lazy_streaming);
        }
        if (*this).saved_max_lazy != (*V8_FLAGS.p()).max_lazy.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).max_lazy, (*this).saved_max_lazy);
        }
        if (*this).saved_compile_hints_magic != (*V8_FLAGS.p()).compile_hints_magic.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).compile_hints_magic,
                (*this).saved_compile_hints_magic,
            );
        }
        if (*this).saved_trace_opt != (*V8_FLAGS.p()).trace_opt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_opt, (*this).saved_trace_opt);
        }
        if (*this).saved_trace_opt_status != (*V8_FLAGS.p()).trace_opt_status.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_opt_status, (*this).saved_trace_opt_status);
        }
        if (*this).saved_trace_opt_verbose != (*V8_FLAGS.p()).trace_opt_verbose.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_opt_verbose, (*this).saved_trace_opt_verbose);
        }
        if (*this).saved_trace_opt_stats != (*V8_FLAGS.p()).trace_opt_stats.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_opt_stats, (*this).saved_trace_opt_stats);
        }
        if (*this).saved_trace_deopt != (*V8_FLAGS.p()).trace_deopt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_deopt, (*this).saved_trace_deopt);
        }
        if (*this).saved_log_deopt != (*V8_FLAGS.p()).log_deopt.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_deopt, (*this).saved_log_deopt);
        }
        if (*this).saved_trace_deopt_verbose != (*V8_FLAGS.p()).trace_deopt_verbose.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_deopt_verbose,
                (*this).saved_trace_deopt_verbose,
            );
        }
        if (*this).saved_trace_file_names != (*V8_FLAGS.p()).trace_file_names.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_file_names, (*this).saved_trace_file_names);
        }
        if (*this).saved_always_osr != (*V8_FLAGS.p()).always_osr.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).always_osr, (*this).saved_always_osr);
        }
        if (*this).saved_trace_serializer != (*V8_FLAGS.p()).trace_serializer.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_serializer, (*this).saved_trace_serializer);
        }
        // Dumpling flags end.
        // compilation-cache.cc
        if (*this).saved_compilation_cache != (*V8_FLAGS.p()).compilation_cache.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).compilation_cache, (*this).saved_compilation_cache);
        }
        if (*this).saved_cache_prototype_transitions != (*V8_FLAGS.p()).cache_prototype_transitions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).cache_prototype_transitions,
                (*this).saved_cache_prototype_transitions,
            );
        }
        // lazy-compile-dispatcher.cc
        if (*this).saved_lazy_compile_dispatcher != (*V8_FLAGS.p()).lazy_compile_dispatcher.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).lazy_compile_dispatcher,
                (*this).saved_lazy_compile_dispatcher,
            );
        }
        if (*this).saved_lazy_compile_dispatcher_max_threads
            != (*V8_FLAGS.p()).lazy_compile_dispatcher_max_threads.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).lazy_compile_dispatcher_max_threads,
                (*this).saved_lazy_compile_dispatcher_max_threads,
            );
        }
        if (*this).saved_trace_compiler_dispatcher != (*V8_FLAGS.p()).trace_compiler_dispatcher.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_compiler_dispatcher,
                (*this).saved_trace_compiler_dispatcher,
            );
        }
        if (*this).saved_parallel_compile_tasks_for_eager_toplevel
            != (*V8_FLAGS.p()).parallel_compile_tasks_for_eager_toplevel.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_compile_tasks_for_eager_toplevel,
                (*this).saved_parallel_compile_tasks_for_eager_toplevel,
            );
        }
        if (*this).saved_parallel_compile_tasks_for_lazy != (*V8_FLAGS.p()).parallel_compile_tasks_for_lazy.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_compile_tasks_for_lazy,
                (*this).saved_parallel_compile_tasks_for_lazy,
            );
        }
        // cpu-profiler.cc
        if (*this).saved_cpu_profiler_sampling_interval != (*V8_FLAGS.p()).cpu_profiler_sampling_interval.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).cpu_profiler_sampling_interval,
                (*this).saved_cpu_profiler_sampling_interval,
            );
        }
        // debugger
        if (*this).saved_simulator_debugger != (*V8_FLAGS.p()).simulator_debugger.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).simulator_debugger, (*this).saved_simulator_debugger);
        }
        if (*this).saved_trace_side_effect_free_debug_evaluate
            != (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate,
                (*this).saved_trace_side_effect_free_debug_evaluate,
            );
        }
        if (*this).saved_hard_abort != (*V8_FLAGS.p()).hard_abort.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).hard_abort, (*this).saved_hard_abort);
        }
        // disassembler
        if (*this).saved_log_colour != (*V8_FLAGS.p()).log_colour.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_colour, (*this).saved_log_colour);
        }
        // inspector
        if (*this).saved_expose_inspector_scripts != (*V8_FLAGS.p()).expose_inspector_scripts.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).expose_inspector_scripts,
                (*this).saved_expose_inspector_scripts,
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
        if (*this).saved_stack_size != (*V8_FLAGS.p()).stack_size.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).stack_size, (*this).saved_stack_size);
        }
        // frames.cc
        if (*this).saved_max_stack_trace_source_length != (*V8_FLAGS.p()).max_stack_trace_source_length.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_stack_trace_source_length,
                (*this).saved_max_stack_trace_source_length,
            );
        }
        // execution.cc, messages.cc
        if (*this).saved_clear_exceptions_on_js_entry != (*V8_FLAGS.p()).clear_exceptions_on_js_entry.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).clear_exceptions_on_js_entry,
                (*this).saved_clear_exceptions_on_js_entry,
            );
        }
        if (*this).saved_use_original_message_for_stack_trace
            != (*V8_FLAGS.p()).use_original_message_for_stack_trace.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).use_original_message_for_stack_trace,
                (*this).saved_use_original_message_for_stack_trace,
            );
        }
        // counters.cc
        if (*this).saved_histogram_interval != (*V8_FLAGS.p()).histogram_interval.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).histogram_interval, (*this).saved_histogram_interval);
        }
        // heap-snapshot-generator.cc
        if (*this).saved_heap_profiler_trace_objects != (*V8_FLAGS.p()).heap_profiler_trace_objects.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_profiler_trace_objects,
                (*this).saved_heap_profiler_trace_objects,
            );
        }
        if (*this).saved_heap_profiler_use_embedder_graph != (*V8_FLAGS.p()).heap_profiler_use_embedder_graph.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph,
                (*this).saved_heap_profiler_use_embedder_graph,
            );
        }
        if (*this).saved_heap_snapshot_on_oom != (*V8_FLAGS.p()).heap_snapshot_on_oom.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_snapshot_on_oom,
                (*this).saved_heap_snapshot_on_oom,
            );
        }
        if (*this).saved_heap_snapshot_path != (*V8_FLAGS.p()).heap_snapshot_path.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_snapshot_path,
                (*this).saved_heap_snapshot_path,
            );
        }
        if (*this).saved_heap_snapshot_on_gc != (*V8_FLAGS.p()).heap_snapshot_on_gc.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_snapshot_on_gc,
                (*this).saved_heap_snapshot_on_gc,
            );
        }
        if (*this).saved_heap_snapshot_string_limit != (*V8_FLAGS.p()).heap_snapshot_string_limit.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).heap_snapshot_string_limit,
                (*this).saved_heap_snapshot_string_limit,
            );
        }
        if (*this).saved_profile_heap_snapshot != (*V8_FLAGS.p()).profile_heap_snapshot.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).profile_heap_snapshot,
                (*this).saved_profile_heap_snapshot,
            );
        }
        // sampling-heap-profiler.cc
        if (*this).saved_sampling_heap_profiler_suppress_randomness
            != (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness,
                (*this).saved_sampling_heap_profiler_suppress_randomness,
            );
        }
        // ic.cc
        if (*this).saved_log_ic != (*V8_FLAGS.p()).log_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_ic, (*this).saved_log_ic);
        }
        if (*this).saved_max_valid_polymorphic_map_count != (*V8_FLAGS.p()).max_valid_polymorphic_map_count.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).max_valid_polymorphic_map_count,
                (*this).saved_max_valid_polymorphic_map_count,
            );
        }
        if (*this).saved_clone_object_sidestep_transitions != (*V8_FLAGS.p()).clone_object_sidestep_transitions.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).clone_object_sidestep_transitions,
                (*this).saved_clone_object_sidestep_transitions,
            );
        }
        // map-inl.h
        if (*this).saved_fast_properties_soft_limit != (*V8_FLAGS.p()).fast_properties_soft_limit.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).fast_properties_soft_limit,
                (*this).saved_fast_properties_soft_limit,
            );
        }
        if (*this).saved_native_code_counters != (*V8_FLAGS.p()).native_code_counters.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).native_code_counters,
                (*this).saved_native_code_counters,
            );
        }
        if (*this).saved_super_ic != (*V8_FLAGS.p()).super_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).super_ic, (*this).saved_super_ic);
        }
        if (*this).saved_mega_dom_ic != (*V8_FLAGS.p()).mega_dom_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).mega_dom_ic, (*this).saved_mega_dom_ic);
        }
        if (*this).saved_homomorphic_ic_count != (*V8_FLAGS.p()).homomorphic_ic_count.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).homomorphic_ic_count,
                (*this).saved_homomorphic_ic_count,
            );
        }
        // objects.cc
        if (*this).saved_trace_prototype_users != (*V8_FLAGS.p()).trace_prototype_users.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_prototype_users,
                (*this).saved_trace_prototype_users,
            );
        }
        if (*this).saved_trace_for_in_enumerate != (*V8_FLAGS.p()).trace_for_in_enumerate.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_for_in_enumerate,
                (*this).saved_trace_for_in_enumerate,
            );
        }
        if (*this).saved_log_maps != (*V8_FLAGS.p()).log_maps.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_maps, (*this).saved_log_maps);
        }
        if (*this).saved_log_maps_details != (*V8_FLAGS.p()).log_maps_details.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_maps_details, (*this).saved_log_maps_details);
        }
        // parser.cc
        if (*this).saved_allow_natives_syntax != (*V8_FLAGS.p()).allow_natives_syntax.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).allow_natives_syntax,
                (*this).saved_allow_natives_syntax,
            );
        }
        if (*this).saved_allow_natives_for_differential_fuzzing
            != (*V8_FLAGS.p()).allow_natives_for_differential_fuzzing.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).allow_natives_for_differential_fuzzing,
                (*this).saved_allow_natives_for_differential_fuzzing,
            );
        }
        if (*this).saved_parse_only != (*V8_FLAGS.p()).parse_only.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).parse_only, (*this).saved_parse_only);
        }
        // isolate.cc
        if (*this).saved_async_stack_traces != (*V8_FLAGS.p()).async_stack_traces.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).async_stack_traces, (*this).saved_async_stack_traces);
        }
        if (*this).saved_stack_trace_on_illegal != (*V8_FLAGS.p()).stack_trace_on_illegal.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).stack_trace_on_illegal,
                (*this).saved_stack_trace_on_illegal,
            );
        }
        if (*this).saved_abort_on_uncaught_exception != (*V8_FLAGS.p()).abort_on_uncaught_exception.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).abort_on_uncaught_exception,
                (*this).saved_abort_on_uncaught_exception,
            );
        }
        if (*this).saved_correctness_fuzzer_suppressions != (*V8_FLAGS.p()).correctness_fuzzer_suppressions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).correctness_fuzzer_suppressions,
                (*this).saved_correctness_fuzzer_suppressions,
            );
        }
        if (*this).saved_correctness_fuzzer_cross_arch_suppressions
            != (*V8_FLAGS.p()).correctness_fuzzer_cross_arch_suppressions.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).correctness_fuzzer_cross_arch_suppressions,
                (*this).saved_correctness_fuzzer_cross_arch_suppressions,
            );
        }
        if (*this).saved_rehash_snapshot != (*V8_FLAGS.p()).rehash_snapshot.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).rehash_snapshot, (*this).saved_rehash_snapshot);
        }
        if (*this).saved_hash_seed != (*V8_FLAGS.p()).hash_seed.value() {
            FlagValue::<usize>::overwrite(&raw mut (*V8_FLAGS.p()).hash_seed, (*this).saved_hash_seed);
        }
        if (*this).saved_random_seed != (*V8_FLAGS.p()).random_seed.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).random_seed, (*this).saved_random_seed);
        }
        if (*this).saved_fuzzer_random_seed != (*V8_FLAGS.p()).fuzzer_random_seed.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).fuzzer_random_seed, (*this).saved_fuzzer_random_seed);
        }
        if (*this).saved_hashes_collide != (*V8_FLAGS.p()).hashes_collide.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).hashes_collide, (*this).saved_hashes_collide);
        }
        if (*this).saved_trace_rail != (*V8_FLAGS.p()).trace_rail.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).trace_rail, (*this).saved_trace_rail);
        }
        if (*this).saved_print_all_exceptions != (*V8_FLAGS.p()).print_all_exceptions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_all_exceptions,
                (*this).saved_print_all_exceptions,
            );
        }
        if (*this).saved_adjust_os_scheduling_parameters != (*V8_FLAGS.p()).adjust_os_scheduling_parameters.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).adjust_os_scheduling_parameters,
                (*this).saved_adjust_os_scheduling_parameters,
            );
        }
        if (*this).saved_experimental_flush_embedded_blob_icache
            != (*V8_FLAGS.p()).experimental_flush_embedded_blob_icache.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_flush_embedded_blob_icache,
                (*this).saved_experimental_flush_embedded_blob_icache,
            );
        }
        // Flags for short builtin calls feature

        if (*this).saved_short_builtin_calls != (*V8_FLAGS.p()).short_builtin_calls.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).short_builtin_calls,
                (*this).saved_short_builtin_calls,
            );
        }
        if (*this).saved_trace_code_range_allocation != (*V8_FLAGS.p()).trace_code_range_allocation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_code_range_allocation,
                (*this).saved_trace_code_range_allocation,
            );
        }
        if (*this).saved_better_code_range_allocation != (*V8_FLAGS.p()).better_code_range_allocation.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).better_code_range_allocation,
                (*this).saved_better_code_range_allocation,
            );
        }
        if (*this).saved_abort_on_far_code_range != (*V8_FLAGS.p()).abort_on_far_code_range.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).abort_on_far_code_range,
                (*this).saved_abort_on_far_code_range,
            );
        }
        // runtime.cc
        if (*this).saved_runtime_call_stats != (*V8_FLAGS.p()).runtime_call_stats.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).runtime_call_stats, (*this).saved_runtime_call_stats);
        }
        if (*this).saved_rcs != (*V8_FLAGS.p()).rcs.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).rcs, (*this).saved_rcs);
        }
        if (*this).saved_rcs_cpu_time != (*V8_FLAGS.p()).rcs_cpu_time.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).rcs_cpu_time, (*this).saved_rcs_cpu_time);
        }
        // snapshot-common.cc
        if (*this).saved_verify_snapshot_checksum != (*V8_FLAGS.p()).verify_snapshot_checksum.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).verify_snapshot_checksum,
                (*this).saved_verify_snapshot_checksum,
            );
        }
        if (*this).saved_profile_deserialization != (*V8_FLAGS.p()).profile_deserialization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).profile_deserialization,
                (*this).saved_profile_deserialization,
            );
        }
        if (*this).saved_trace_deserialization != (*V8_FLAGS.p()).trace_deserialization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_deserialization,
                (*this).saved_trace_deserialization,
            );
        }
        if (*this).saved_serialization_statistics != (*V8_FLAGS.p()).serialization_statistics.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).serialization_statistics,
                (*this).saved_serialization_statistics,
            );
        }
        // Regexp
        if (*this).saved_regexp_optimization != (*V8_FLAGS.p()).regexp_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_optimization,
                (*this).saved_regexp_optimization,
            );
        }
        if (*this).saved_regexp_atomic_loop != (*V8_FLAGS.p()).regexp_atomic_loop.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_atomic_loop, (*this).saved_regexp_atomic_loop);
        }
        if (*this).saved_regexp_unroll != (*V8_FLAGS.p()).regexp_unroll.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_unroll, (*this).saved_regexp_unroll);
        }
        if (*this).saved_regexp_masked_dispatch != (*V8_FLAGS.p()).regexp_masked_dispatch.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_masked_dispatch,
                (*this).saved_regexp_masked_dispatch,
            );
        }
        if (*this).saved_regexp_quick_check != (*V8_FLAGS.p()).regexp_quick_check.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_quick_check, (*this).saved_regexp_quick_check);
        }
        if (*this).saved_regexp_interpret_all != (*V8_FLAGS.p()).regexp_interpret_all.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_interpret_all,
                (*this).saved_regexp_interpret_all,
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
        if (*this).saved_regexp_tier_up != (*V8_FLAGS.p()).regexp_tier_up.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_tier_up, (*this).saved_regexp_tier_up);
        }
        if (*this).saved_regexp_tier_up_ticks != (*V8_FLAGS.p()).regexp_tier_up_ticks.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_tier_up_ticks,
                (*this).saved_regexp_tier_up_ticks,
            );
        }
        if (*this).saved_regexp_jit_all != (*V8_FLAGS.p()).regexp_jit_all.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_jit_all, (*this).saved_regexp_jit_all);
        }
        // clang-format on
        if (*this).saved_regexp_peephole_optimization != (*V8_FLAGS.p()).regexp_peephole_optimization.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_peephole_optimization,
                (*this).saved_regexp_peephole_optimization,
            );
        }
        if (*this).saved_regexp_results_cache != (*V8_FLAGS.p()).regexp_results_cache.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_results_cache,
                (*this).saved_regexp_results_cache,
            );
        }
        if (*this).saved_regexp_assemble_from_bytecode != (*V8_FLAGS.p()).regexp_assemble_from_bytecode.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_assemble_from_bytecode,
                (*this).saved_regexp_assemble_from_bytecode,
            );
        }
        if (*this).saved_regexp_simd_in_rc != (*V8_FLAGS.p()).regexp_simd_in_rc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_simd_in_rc, (*this).saved_regexp_simd_in_rc);
        }
        if (*this).saved_enable_experimental_regexp_engine != (*V8_FLAGS.p()).enable_experimental_regexp_engine.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_experimental_regexp_engine,
                (*this).saved_enable_experimental_regexp_engine,
            );
        }
        if (*this).saved_default_to_experimental_regexp_engine
            != (*V8_FLAGS.p()).default_to_experimental_regexp_engine.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).default_to_experimental_regexp_engine,
                (*this).saved_default_to_experimental_regexp_engine,
            );
        }
        if (*this).saved_experimental_regexp_engine_capture_group_opt
            != (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt,
                (*this).saved_experimental_regexp_engine_capture_group_opt,
            );
        }
        if (*this).saved_experimental_regexp_engine_capture_group_opt_max_memory_usage
            != (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage.value()
        {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt_max_memory_usage,
                (*this).saved_experimental_regexp_engine_capture_group_opt_max_memory_usage,
            );
        }
        if (*this).saved_trace_experimental_regexp_engine != (*V8_FLAGS.p()).trace_experimental_regexp_engine.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_experimental_regexp_engine,
                (*this).saved_trace_experimental_regexp_engine,
            );
        }
        if (*this).saved_enable_experimental_regexp_engine_on_excessive_backtracks
            != (*V8_FLAGS.p()).enable_experimental_regexp_engine_on_excessive_backtracks.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
                (*this).saved_enable_experimental_regexp_engine_on_excessive_backtracks,
            );
        }
        if (*this).saved_regexp_backtracks_before_fallback != (*V8_FLAGS.p()).regexp_backtracks_before_fallback.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).regexp_backtracks_before_fallback,
                (*this).saved_regexp_backtracks_before_fallback,
            );
        }
        if (*this).saved_regexp_simd != (*V8_FLAGS.p()).regexp_simd.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).regexp_simd, (*this).saved_regexp_simd);
        }
        if (*this).saved_trace_read_only_promotion != (*V8_FLAGS.p()).trace_read_only_promotion.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_read_only_promotion,
                (*this).saved_trace_read_only_promotion,
            );
        }
        if (*this).saved_trace_read_only_promotion_verbose != (*V8_FLAGS.p()).trace_read_only_promotion_verbose.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_read_only_promotion_verbose,
                (*this).saved_trace_read_only_promotion_verbose,
            );
        }
        // Testing flags for flag-definitions-unittest.cc
        if (*this).saved_testing_bool_flag != (*V8_FLAGS.p()).testing_bool_flag.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).testing_bool_flag, (*this).saved_testing_bool_flag);
        }
        if ne_bool(&raw const (*this).saved_testing_maybe_bool_flag, &(*V8_FLAGS.p()).testing_maybe_bool_flag.value()) {
            FlagValue::<optional<bool>>::overwrite(
                &raw mut (*V8_FLAGS.p()).testing_maybe_bool_flag,
                (*this).saved_testing_maybe_bool_flag,
            );
        }
        if (*this).saved_testing_int_flag != (*V8_FLAGS.p()).testing_int_flag.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).testing_int_flag, (*this).saved_testing_int_flag);
        }
        if (*this).saved_testing_float_flag != (*V8_FLAGS.p()).testing_float_flag.value() {
            FlagValue::<f64>::overwrite(&raw mut (*V8_FLAGS.p()).testing_float_flag, (*this).saved_testing_float_flag);
        }
        if (*this).saved_testing_string_flag != (*V8_FLAGS.p()).testing_string_flag.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).testing_string_flag,
                (*this).saved_testing_string_flag,
            );
        }
        if (*this).saved_testing_prng_seed != (*V8_FLAGS.p()).testing_prng_seed.value() {
            FlagValue::<i32>::overwrite(&raw mut (*V8_FLAGS.p()).testing_prng_seed, (*this).saved_testing_prng_seed);
        }
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        if (*this).saved_testing_bool_flag_a != (*V8_FLAGS.p()).testing_bool_flag_a.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).testing_bool_flag_a,
                (*this).saved_testing_bool_flag_a,
            );
        }
        if (*this).saved_testing_bool_flag_b != (*V8_FLAGS.p()).testing_bool_flag_b.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).testing_bool_flag_b,
                (*this).saved_testing_bool_flag_b,
            );
        }
        if (*this).saved_testing_bool_flag_c != (*V8_FLAGS.p()).testing_bool_flag_c.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).testing_bool_flag_c,
                (*this).saved_testing_bool_flag_c,
            );
        }
        if (*this).saved_strict_termination_checks != (*V8_FLAGS.p()).strict_termination_checks.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).strict_termination_checks,
                (*this).saved_strict_termination_checks,
            );
        }
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        if (*this).saved_fuzzing != (*V8_FLAGS.p()).fuzzing.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).fuzzing, (*this).saved_fuzzing);
        }
        if (*this).saved_hole_fuzzing != (*V8_FLAGS.p()).hole_fuzzing.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).hole_fuzzing, (*this).saved_hole_fuzzing);
        }
        if (*this).saved_sandbox_testing != (*V8_FLAGS.p()).sandbox_testing.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).sandbox_testing, (*this).saved_sandbox_testing);
        }
        if (*this).saved_validate_generated_code_include_code
            != (*V8_FLAGS.p()).validate_generated_code_include_code.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).validate_generated_code_include_code,
                (*this).saved_validate_generated_code_include_code,
            );
        }
        if (*this).saved_validate_generated_code_non_fatal != (*V8_FLAGS.p()).validate_generated_code_non_fatal.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).validate_generated_code_non_fatal,
                (*this).saved_validate_generated_code_non_fatal,
            );
        }
        if (*this).saved_sandbox_trap_fuzzing != (*V8_FLAGS.p()).sandbox_trap_fuzzing.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sandbox_trap_fuzzing,
                (*this).saved_sandbox_trap_fuzzing,
            );
        }
        if (*this).saved_verify_bytecode_light != (*V8_FLAGS.p()).verify_bytecode_light.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).verify_bytecode_light,
                (*this).saved_verify_bytecode_light,
            );
        }
        if (*this).saved_verify_bytecode_full != (*V8_FLAGS.p()).verify_bytecode_full.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).verify_bytecode_full,
                (*this).saved_verify_bytecode_full,
            );
        }
        if (*this).saved_sandbox_prohibit_insecure_mode != (*V8_FLAGS.p()).sandbox_prohibit_insecure_mode.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).sandbox_prohibit_insecure_mode,
                (*this).saved_sandbox_prohibit_insecure_mode,
            );
        }
        if (*this).saved_freeze_flags_after_init != (*V8_FLAGS.p()).freeze_flags_after_init.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).freeze_flags_after_init,
                (*this).saved_freeze_flags_after_init,
            );
        }
        // mksnapshot.cc
        if (*this).saved_embedded_src != (*V8_FLAGS.p()).embedded_src.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).embedded_src, (*this).saved_embedded_src);
        }
        if (*this).saved_embedded_variant != (*V8_FLAGS.p()).embedded_variant.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).embedded_variant,
                (*this).saved_embedded_variant,
            );
        }
        if (*this).saved_startup_src != (*V8_FLAGS.p()).startup_src.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).startup_src, (*this).saved_startup_src);
        }
        if (*this).saved_startup_blob != (*V8_FLAGS.p()).startup_blob.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).startup_blob, (*this).saved_startup_blob);
        }
        if (*this).saved_target_arch != (*V8_FLAGS.p()).target_arch.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).target_arch, (*this).saved_target_arch);
        }
        if (*this).saved_target_os != (*V8_FLAGS.p()).target_os.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).target_os, (*this).saved_target_os);
        }
        if (*this).saved_target_is_simulator != (*V8_FLAGS.p()).target_is_simulator.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).target_is_simulator,
                (*this).saved_target_is_simulator,
            );
        }
        if (*this).saved_turbo_profiling_input != (*V8_FLAGS.p()).turbo_profiling_input.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_profiling_input,
                (*this).saved_turbo_profiling_input,
            );
        }
        if (*this).saved_turbo_log_builtins_count_input != (*V8_FLAGS.p()).turbo_log_builtins_count_input.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).turbo_log_builtins_count_input,
                (*this).saved_turbo_log_builtins_count_input,
            );
        }
        // On some platforms, the .text section only has execute permissions.
        if (*this).saved_text_is_readable != (*V8_FLAGS.p()).text_is_readable.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).text_is_readable, (*this).saved_text_is_readable);
        }
        //
        // Minor mark sweep collector flags.
        //
        if (*this).saved_trace_minor_ms_parallel_marking != (*V8_FLAGS.p()).trace_minor_ms_parallel_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).trace_minor_ms_parallel_marking,
                (*this).saved_trace_minor_ms_parallel_marking,
            );
        }
        if (*this).saved_minor_ms != (*V8_FLAGS.p()).minor_ms.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).minor_ms, (*this).saved_minor_ms);
        }
        if (*this).saved_concurrent_minor_ms_marking != (*V8_FLAGS.p()).concurrent_minor_ms_marking.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).concurrent_minor_ms_marking,
                (*this).saved_concurrent_minor_ms_marking,
            );
        }
        if (*this).saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb
            != (*V8_FLAGS.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_min_new_space_capacity_for_concurrent_marking_mb,
                (*this).saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb,
            );
        }
        if (*this).saved_minor_ms_concurrent_marking_trigger
            != (*V8_FLAGS.p()).minor_ms_concurrent_marking_trigger.value()
        {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_concurrent_marking_trigger,
                (*this).saved_minor_ms_concurrent_marking_trigger,
            );
        }
        if (*this).saved_minor_ms_min_lab_size_kb != (*V8_FLAGS.p()).minor_ms_min_lab_size_kb.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).minor_ms_min_lab_size_kb,
                (*this).saved_minor_ms_min_lab_size_kb,
            );
        }
        if (*this).saved_handle_weak_ref_weakly_in_minor_gc
            != (*V8_FLAGS.p()).handle_weak_ref_weakly_in_minor_gc.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).handle_weak_ref_weakly_in_minor_gc,
                (*this).saved_handle_weak_ref_weakly_in_minor_gc,
            );
        }
        //
        // Dev shell flags
        //

        if (*this).saved_help != (*V8_FLAGS.p()).help.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).help, (*this).saved_help);
        }
        if (*this).saved_print_flag_values != (*V8_FLAGS.p()).print_flag_values.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_flag_values, (*this).saved_print_flag_values);
        }
        if (*this).saved_print_feature_flags_json != (*V8_FLAGS.p()).print_feature_flags_json.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).print_feature_flags_json,
                (*this).saved_print_feature_flags_json,
            );
        }
        // Slow histograms are also enabled via --dump-counters in d8.
        if (*this).saved_slow_histograms != (*V8_FLAGS.p()).slow_histograms.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).slow_histograms, (*this).saved_slow_histograms);
        }
        if (*this).saved_use_external_strings != (*V8_FLAGS.p()).use_external_strings.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).use_external_strings,
                (*this).saved_use_external_strings,
            );
        }
        if (*this).saved_map_counters != (*V8_FLAGS.p()).map_counters.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).map_counters, (*this).saved_map_counters);
        }
        if (*this).saved_mock_arraybuffer_allocator != (*V8_FLAGS.p()).mock_arraybuffer_allocator.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).mock_arraybuffer_allocator,
                (*this).saved_mock_arraybuffer_allocator,
            );
        }
        if (*this).saved_mock_arraybuffer_allocator_limit != (*V8_FLAGS.p()).mock_arraybuffer_allocator_limit.value() {
            FlagValue::<usize>::overwrite(
                &raw mut (*V8_FLAGS.p()).mock_arraybuffer_allocator_limit,
                (*this).saved_mock_arraybuffer_allocator_limit,
            );
        }
        if (*this).saved_multi_mapped_mock_allocator != (*V8_FLAGS.p()).multi_mapped_mock_allocator.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).multi_mapped_mock_allocator,
                (*this).saved_multi_mapped_mock_allocator,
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
        if (*this).saved_logfile != (*V8_FLAGS.p()).logfile.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).logfile, (*this).saved_logfile);
        }
        if (*this).saved_logfile_per_isolate != (*V8_FLAGS.p()).logfile_per_isolate.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).logfile_per_isolate,
                (*this).saved_logfile_per_isolate,
            );
        }
        if (*this).saved_log != (*V8_FLAGS.p()).log.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log, (*this).saved_log);
        }
        if (*this).saved_log_all != (*V8_FLAGS.p()).log_all.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_all, (*this).saved_log_all);
        }
        if (*this).saved_log_internal_timer_events != (*V8_FLAGS.p()).log_internal_timer_events.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).log_internal_timer_events,
                (*this).saved_log_internal_timer_events,
            );
        }
        if (*this).saved_log_timer_events != (*V8_FLAGS.p()).log_timer_events.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_timer_events, (*this).saved_log_timer_events);
        }
        if (*this).saved_log_source_code != (*V8_FLAGS.p()).log_source_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_source_code, (*this).saved_log_source_code);
        }
        if (*this).saved_log_source_position != (*V8_FLAGS.p()).log_source_position.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).log_source_position,
                (*this).saved_log_source_position,
            );
        }
        if (*this).saved_log_code != (*V8_FLAGS.p()).log_code.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).log_code, (*this).saved_log_code);
        }
        if (*this).saved_log_feedback_vector != (*V8_FLAGS.p()).log_feedback_vector.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).log_feedback_vector,
                (*this).saved_log_feedback_vector,
            );
        }
        if (*this).saved_log_code_disassemble != (*V8_FLAGS.p()).log_code_disassemble.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).log_code_disassemble,
                (*this).saved_log_code_disassemble,
            );
        }
        if (*this).saved_log_function_events != (*V8_FLAGS.p()).log_function_events.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).log_function_events,
                (*this).saved_log_function_events,
            );
        }
        if (*this).saved_detailed_line_info != (*V8_FLAGS.p()).detailed_line_info.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).detailed_line_info, (*this).saved_detailed_line_info);
        }
        if (*this).saved_prof_include_idle != (*V8_FLAGS.p()).prof_include_idle.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).prof_include_idle, (*this).saved_prof_include_idle);
        }
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        if (*this).saved_prof_sampling_interval != (*V8_FLAGS.p()).prof_sampling_interval.value() {
            FlagValue::<i32>::overwrite(
                &raw mut (*V8_FLAGS.p()).prof_sampling_interval,
                (*this).saved_prof_sampling_interval,
            );
        }
        if (*this).saved_prof_cpp != (*V8_FLAGS.p()).prof_cpp.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).prof_cpp, (*this).saved_prof_cpp);
        }
        if (*this).saved_prof_browser_mode != (*V8_FLAGS.p()).prof_browser_mode.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).prof_browser_mode, (*this).saved_prof_browser_mode);
        }
        if (*this).saved_prof != (*V8_FLAGS.p()).prof.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).prof, (*this).saved_prof);
        }
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        if (*this).saved_ll_prof != (*V8_FLAGS.p()).ll_prof.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).ll_prof, (*this).saved_ll_prof);
        }
        if (*this).saved_perf_basic_prof != (*V8_FLAGS.p()).perf_basic_prof.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).perf_basic_prof, (*this).saved_perf_basic_prof);
        }
        if (*this).saved_perf_basic_prof_path != (*V8_FLAGS.p()).perf_basic_prof_path.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).perf_basic_prof_path,
                (*this).saved_perf_basic_prof_path,
            );
        }
        if (*this).saved_perf_basic_prof_only_functions != (*V8_FLAGS.p()).perf_basic_prof_only_functions.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).perf_basic_prof_only_functions,
                (*this).saved_perf_basic_prof_only_functions,
            );
        }
        if (*this).saved_perf_prof != (*V8_FLAGS.p()).perf_prof.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).perf_prof, (*this).saved_perf_prof);
        }
        if (*this).saved_perf_prof_path != (*V8_FLAGS.p()).perf_prof_path.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).perf_prof_path, (*this).saved_perf_prof_path);
        }
        if (*this).saved_perf_prof_annotate_wasm != (*V8_FLAGS.p()).perf_prof_annotate_wasm.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).perf_prof_annotate_wasm,
                (*this).saved_perf_prof_annotate_wasm,
            );
        }
        if (*this).saved_perf_prof_delete_file != (*V8_FLAGS.p()).perf_prof_delete_file.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).perf_prof_delete_file,
                (*this).saved_perf_prof_delete_file,
            );
        }
        if (*this).saved_perf_prof_unwinding_info != (*V8_FLAGS.p()).perf_prof_unwinding_info.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).perf_prof_unwinding_info,
                (*this).saved_perf_prof_unwinding_info,
            );
        }
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        if (*this).saved_gc_fake_mmap != (*V8_FLAGS.p()).gc_fake_mmap.value() {
            FlagValue::<*const i8>::overwrite(&raw mut (*V8_FLAGS.p()).gc_fake_mmap, (*this).saved_gc_fake_mmap);
        }
        if (*this).saved_redirect_code_traces != (*V8_FLAGS.p()).redirect_code_traces.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).redirect_code_traces,
                (*this).saved_redirect_code_traces,
            );
        }
        if (*this).saved_redirect_code_traces_to != (*V8_FLAGS.p()).redirect_code_traces_to.value() {
            FlagValue::<*const i8>::overwrite(
                &raw mut (*V8_FLAGS.p()).redirect_code_traces_to,
                (*this).saved_redirect_code_traces_to,
            );
        }
        if (*this).saved_print_opt_source != (*V8_FLAGS.p()).print_opt_source.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_opt_source, (*this).saved_print_opt_source);
        }
        if (*this).saved_vtune_prof_annotate_wasm != (*V8_FLAGS.p()).vtune_prof_annotate_wasm.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).vtune_prof_annotate_wasm,
                (*this).saved_vtune_prof_annotate_wasm,
            );
        }
        if (*this).saved_win64_unwinding_info != (*V8_FLAGS.p()).win64_unwinding_info.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).win64_unwinding_info,
                (*this).saved_win64_unwinding_info,
            );
        }
        if (*this).saved_interpreted_frames_native_stack != (*V8_FLAGS.p()).interpreted_frames_native_stack.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack,
                (*this).saved_interpreted_frames_native_stack,
            );
        }
        if (*this).saved_print_builtin_size != (*V8_FLAGS.p()).print_builtin_size.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).print_builtin_size, (*this).saved_print_builtin_size);
        }
        //
        // Predictable mode related flags.
        //

        if (*this).saved_predictable != (*V8_FLAGS.p()).predictable.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).predictable, (*this).saved_predictable);
        }
        if (*this).saved_predictable_gc_schedule != (*V8_FLAGS.p()).predictable_gc_schedule.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).predictable_gc_schedule,
                (*this).saved_predictable_gc_schedule,
            );
        }
        //
        // Threading related flags.
        //

        if (*this).saved_single_threaded != (*V8_FLAGS.p()).single_threaded.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).single_threaded, (*this).saved_single_threaded);
        }
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        if (*this).saved_single_threaded_gc != (*V8_FLAGS.p()).single_threaded_gc.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).single_threaded_gc, (*this).saved_single_threaded_gc);
        }
        if (*this).saved_single_threaded_gc_in_background != (*V8_FLAGS.p()).single_threaded_gc_in_background.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).single_threaded_gc_in_background,
                (*this).saved_single_threaded_gc_in_background,
            );
        }
        if (*this).saved_parallel_pause_for_gc_in_background
            != (*V8_FLAGS.p()).parallel_pause_for_gc_in_background.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).parallel_pause_for_gc_in_background,
                (*this).saved_parallel_pause_for_gc_in_background,
            );
        }
        if (*this).saved_incremental_marking_for_gc_in_background
            != (*V8_FLAGS.p()).incremental_marking_for_gc_in_background.value()
        {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).incremental_marking_for_gc_in_background,
                (*this).saved_incremental_marking_for_gc_in_background,
            );
        }
        if (*this).saved_shared_heap != (*V8_FLAGS.p()).shared_heap.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).shared_heap, (*this).saved_shared_heap);
        }
        if (*this).saved_empty_shared_heap != (*V8_FLAGS.p()).empty_shared_heap.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).empty_shared_heap, (*this).saved_empty_shared_heap);
        }
        if (*this).saved_proto_assign_seq_opt != (*V8_FLAGS.p()).proto_assign_seq_opt.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).proto_assign_seq_opt,
                (*this).saved_proto_assign_seq_opt,
            );
        }
        if (*this).saved_proto_assign_seq_opt_count != (*V8_FLAGS.p()).proto_assign_seq_opt_count.value() {
            FlagValue::<u32>::overwrite(
                &raw mut (*V8_FLAGS.p()).proto_assign_seq_opt_count,
                (*this).saved_proto_assign_seq_opt_count,
            );
        }
        if (*this).saved_proto_assign_seq_lazy_func_opt != (*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt,
                (*this).saved_proto_assign_seq_lazy_func_opt,
            );
        }
        if (*this).saved_private_field_bytecodes != (*V8_FLAGS.p()).private_field_bytecodes.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).private_field_bytecodes,
                (*this).saved_private_field_bytecodes,
            );
        }
        if (*this).saved_track_array_buffer_views != (*V8_FLAGS.p()).track_array_buffer_views.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).track_array_buffer_views,
                (*this).saved_track_array_buffer_views,
            );
        }
        if (*this).saved_superspreading != (*V8_FLAGS.p()).superspreading.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).superspreading, (*this).saved_superspreading);
        }
        if (*this).saved_fast_proxy_ic != (*V8_FLAGS.p()).fast_proxy_ic.value() {
            FlagValue::<bool>::overwrite(&raw mut (*V8_FLAGS.p()).fast_proxy_ic, (*this).saved_fast_proxy_ic);
        }
        if (*this).saved_is_standalone_d8_shell != (*V8_FLAGS.p()).is_standalone_d8_shell.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).is_standalone_d8_shell,
                (*this).saved_is_standalone_d8_shell,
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
        if (*this).saved_run_as_security_poc != (*V8_FLAGS.p()).run_as_security_poc.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).run_as_security_poc,
                (*this).saved_run_as_security_poc,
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
        if (*this).saved_run_as_sandbox_security_poc != (*V8_FLAGS.p()).run_as_sandbox_security_poc.value() {
            FlagValue::<bool>::overwrite(
                &raw mut (*V8_FLAGS.p()).run_as_sandbox_security_poc,
                (*this).saved_run_as_sandbox_security_poc,
            );
        }
        VectorFlagAllocator::destroy(&raw mut (*this).saved_flags);
    }
}
