// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/save-flags.cc, src/flags/save-flags.h

use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::vector::vector;
use crate::src::copies::lib::optional::ne_bool;
use crate::src::flags::flags::{V8_FLAGS, flags};
use crate::src::flags::flags_impl::Flag;
use rt::{Place as _, Ptr, Text as _};

/// TODO(clemensb): Clean up usages of {SaveFlags} that only set flags for an
/// entire test (since tests run in isolated processes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveFlags {
    pub saved_flags: vector<Flag, allocator<Flag>>,
    //
    // Flags in all modes.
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
    pub saved_flag_processing_mode: Ptr<i8>,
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
    pub saved_icu_datetime_compat_lang: Ptr<i8>,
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
    pub saved_turbolev_speculative_int32_loop_phis: bool,
    pub saved_maglev_hoist_osr_value_phi_untagging: bool,
    pub saved_maglev_speculative_hoist_phi_untagging: bool,
    pub saved_maglev_cse: bool,
    pub saved_maglev_non_eager_inlining: bool,
    pub saved_turbolev_non_eager_inlining: bool,
    pub saved_turbolev_non_eager_loop_peeling: bool,
    pub saved_turbolev_eager_loop_peeling_osr: bool,
    pub saved_turbolev_loop_peeling_max_size: i32,
    pub saved_turbolev_loop_peeling_max_size_cumulative: i32,
    pub saved_turbolev_trace_loop_peeling: bool,
    pub saved_maglev_filter: Ptr<i8>,
    pub saved_maglev_print_filter: Ptr<i8>,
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
    pub saved_trace_maglev_file_prefix: Ptr<i8>,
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
    pub saved_efficiency_mode: optional_2<bool>,
    pub saved_battery_saver_mode: optional_2<bool>,
    pub saved_memory_saver_mode: optional_2<bool>,
    pub saved_efficiency_mode_disable_turbofan: bool,
    pub saved_efficiency_mode_delay_turbofan_multiply: i32,
    /// Flag to select wasm trace mark type
    pub saved_wasm_trace_native: Ptr<i8>,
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
    pub saved_print_bytecode_filter: Ptr<i8>,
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
    pub saved_sparkplug_filter: Ptr<i8>,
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
    pub saved_turbo_filter: Ptr<i8>,
    pub saved_trace_turbo: bool,
    pub saved_trace_turbo_path: Ptr<i8>,
    pub saved_trace_turbo_filter: Ptr<i8>,
    pub saved_trace_turbo_graph: bool,
    pub saved_trace_turbo_scheduled: bool,
    pub saved_trace_turbo_file_prefix: Ptr<i8>,
    pub saved_trace_turbo_cfg_file: Ptr<i8>,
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
    pub saved_turbo_verify_machine_graph: Ptr<i8>,
    pub saved_trace_verify_csa: bool,
    pub saved_csa_trap_on_node: Ptr<i8>,
    pub saved_builtins_effects_src: Ptr<i8>,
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
    pub saved_max_inlined_recursion_depth: i32,
    pub saved_max_optimized_bytecode_size: i32,
    pub saved_max_maglev_optimized_bytecode_size: i32,
    pub saved_min_inlining_frequency: f64,
    /// Inlining saves about the same for each call, however large the function is,
    /// but each byte of its bytecode costs compile time and code size. So a function
    /// of 100 bytes has to be called at least once for every ten times that its
    /// caller runs, and one of 400 bytes four times as often.
    pub saved_min_inlining_frequency_per_byte: f64,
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
    pub saved_turbo_profiling_output: Ptr<i8>,
    pub saved_reorder_builtins: bool,
    pub saved_abort_on_bad_builtin_profile_data: bool,
    pub saved_warn_about_builtin_profile_data: bool,
    pub saved_dump_builtins_hashes_to_file: Ptr<i8>,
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
    pub saved_turbolev_phase_filter: Ptr<i8>,
    pub saved_print_turbolev_inline_functions: bool,
    pub saved_turbolev_future: bool,
    pub saved_turbolev_escape_analysis: bool,
    pub saved_trace_turbolev_escape_analysis: bool,
    pub saved_turbolev_branch_threading: bool,
    pub saved_trace_turbolev_branch_threading: bool,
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
    pub saved_wasm_revectorize: bool,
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
    pub saved_wasm_tiering_runs: i32,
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
    pub saved_dump_wasm_module_path: Ptr<i8>,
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
    pub saved_max_zone_pool_size: usize,
    pub saved_managed_zone_memory: bool,
    pub saved_managed_zone_memory_for_isolate_independent_memory: bool,
    pub saved_prepare_pages: bool,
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
    pub saved_arm_arch: Ptr<i8>,
    pub saved_force_long_branches: bool,
    pub saved_mcpu: Ptr<i8>,
    pub saved_partial_constant_pool: bool,
    pub saved_sim_arm64_optional_features: Ptr<i8>,
    pub saved_sim_arm64_tbi: bool,
    pub saved_intel_jcc_erratum_mitigation: bool,
    /// Controlling source positions for Torque/CSA code.
    pub saved_enable_source_at_csa_bind: bool,
    /// Deprecated ARM flags (replaced by arm_arch).
    pub saved_enable_armv7: optional_2<bool>,
    pub saved_enable_vfp3: optional_2<bool>,
    pub saved_enable_32dregs: optional_2<bool>,
    pub saved_enable_neon: optional_2<bool>,
    pub saved_enable_sudiv: optional_2<bool>,
    pub saved_enable_armv8: optional_2<bool>,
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
    pub saved_expose_gc_as: Ptr<i8>,
    pub saved_expose_externalize_string: bool,
    pub saved_expose_statistics: bool,
    pub saved_expose_trigger_failure: bool,
    pub saved_stack_trace_limit: i32,
    pub saved_builtins_in_stack_traces: bool,
    pub saved_experimental_stack_trace_frames: bool,
    pub saved_disallow_code_generation_from_strings: bool,
    pub saved_expose_async_hooks: bool,
    pub saved_expose_cputracemark_as: Ptr<i8>,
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
    pub saved_heap_snapshot_path: Ptr<i8>,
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
    pub saved_parallel_preparse: bool,
    pub saved_parallel_preparse_min_size: u32,
    pub saved_stress_parallel_preparse: bool,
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
    /// Plain patterns begin with a search in the runtime, and get native code once
    /// that has taken about as long as compiling them, which is 3 to 10 us. This
    /// needs a processor with vectors that irregexp's search can use.
    pub saved_regexp_tier_up_atoms: bool,
    pub saved_regexp_tier_up_atoms_ticks: i32,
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
    pub saved_testing_maybe_bool_flag: optional_2<bool>,
    pub saved_testing_int_flag: i32,
    pub saved_testing_float_flag: f64,
    pub saved_testing_string_flag: Ptr<i8>,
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
    pub saved_embedded_src: Ptr<i8>,
    pub saved_embedded_variant: Ptr<i8>,
    pub saved_startup_src: Ptr<i8>,
    pub saved_startup_blob: Ptr<i8>,
    pub saved_target_arch: Ptr<i8>,
    pub saved_target_os: Ptr<i8>,
    pub saved_target_is_simulator: bool,
    pub saved_turbo_profiling_input: Ptr<i8>,
    pub saved_turbo_log_builtins_count_input: Ptr<i8>,
    /// On some platforms, the .text section only has execute permissions.
    pub saved_text_is_readable: bool,
    ///
    /// Minor mark sweep collector flags.
    pub saved_trace_minor_ms_parallel_marking: bool,
    pub saved_minor_ms: bool,
    pub saved_concurrent_minor_ms_marking: bool,
    pub saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb: u32,
    pub saved_minor_ms_concurrent_marking_trigger: u32,
    pub saved_minor_ms_min_lab_size_kb: usize,
    pub saved_handle_weak_ref_weakly_in_minor_gc: bool,
    //
    // Dev shell flags
    pub saved_help: bool,
    pub saved_print_flag_values: bool,
    pub saved_print_feature_flags_json: bool,
    /// Slow histograms are also enabled via --dump-counters in d8.
    pub saved_slow_histograms: bool,
    pub saved_use_external_strings: bool,
    pub saved_map_counters: Ptr<i8>,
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
    pub saved_logfile: Ptr<i8>,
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
    pub saved_perf_basic_prof_path: Ptr<i8>,
    pub saved_perf_basic_prof_only_functions: bool,
    pub saved_perf_prof: bool,
    pub saved_perf_prof_path: Ptr<i8>,
    pub saved_perf_prof_annotate_wasm: bool,
    pub saved_perf_prof_delete_file: bool,
    pub saved_perf_prof_unwinding_info: bool,
    /// Specify the name of the file for fake gc mmap used in ll_prof.
    /// V8 will perform a temporary mmap/munmap on this file during a code-moving GC
    /// event, which injects a marker into the system-level profiler (e.g. perf)
    /// stream to align/synchronize V8 code log timestamps with the system trace.
    pub saved_gc_fake_mmap: Ptr<i8>,
    pub saved_redirect_code_traces: bool,
    pub saved_redirect_code_traces_to: Ptr<i8>,
    pub saved_print_opt_source: bool,
    pub saved_vtune_prof_annotate_wasm: bool,
    pub saved_win64_unwinding_info: bool,
    pub saved_interpreted_frames_native_stack: bool,
    pub saved_print_builtin_size: bool,
    //
    // Predictable mode related flags.
    pub saved_predictable: bool,
    pub saved_predictable_gc_schedule: bool,
    //
    // Threading related flags.
    pub saved_single_threaded: bool,
    ///
    /// Parallel and concurrent GC (Orinoco) related flags.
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
    unsafe fn destroy(this: *mut SaveFlags) { SaveFlags::destroy(&*this) }
}

impl SaveFlags {
    pub unsafe fn construct(&self) {
        self.m().saved_flags = vector::<Flag, allocator<Flag>>::new();
        self.m().saved_efficiency_mode = optional_2::<bool>::new();
        self.m().saved_battery_saver_mode = optional_2::<bool>::new();
        self.m().saved_memory_saver_mode = optional_2::<bool>::new();
        self.m().saved_enable_armv7 = optional_2::<bool>::new();
        self.m().saved_enable_vfp3 = optional_2::<bool>::new();
        self.m().saved_enable_32dregs = optional_2::<bool>::new();
        self.m().saved_enable_neon = optional_2::<bool>::new();
        self.m().saved_enable_sudiv = optional_2::<bool>::new();
        self.m().saved_enable_armv8 = optional_2::<bool>::new();
        self.m().saved_testing_maybe_bool_flag = optional_2::<bool>::new();
        let all_flags = flags();
        self.saved_flags.assign_first::<_, ()>(all_flags.begin(), all_flags.end());
        for flag in rt::each(all_flags.begin(), all_flags.end()) {
            // Prevent {Flag} from freeing pre-existing owned strings during the scope;
            // ownership is restored in {~SaveFlags}.
            flag.m().owns_ptr = false;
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
        self.m().saved_experimental = V8_FLAGS.experimental.value();
        self.m().saved_array_destructure_bytecode = V8_FLAGS.array_destructure_bytecode.value();
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        self.m().saved_test_only_unsafe = V8_FLAGS.test_only_unsafe.value();
        self.m().saved_disallow_unsafe_flags = V8_FLAGS.disallow_unsafe_flags.value();
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        self.m().saved_developer_only_features = V8_FLAGS.developer_only_features.value();
        self.m().saved_disallow_developer_only_features = V8_FLAGS.disallow_developer_only_features.value();
        self.m().saved_flag_processing_mode = V8_FLAGS.flag_processing_mode.value();
        // Flags for language modes and experimental language features.
        self.m().saved_use_strict = V8_FLAGS.use_strict.value();
        self.m().saved_trace_temporal = V8_FLAGS.trace_temporal.value();
        self.m().saved_js_postmessage_share_immutable_arraybuffer =
            V8_FLAGS.js_postmessage_share_immutable_arraybuffer.value();
        self.m().saved_builtin_subclassing = V8_FLAGS.builtin_subclassing.value();
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `set_shared_array_buffer_constructor_enabled_callback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        self.m().saved_enable_sharedarraybuffer_per_context = V8_FLAGS.enable_sharedarraybuffer_per_context.value();
        self.m().saved_js_nonextensible_applies_to_private = V8_FLAGS.js_nonextensible_applies_to_private.value();
        self.m().saved_for_of_optimization = V8_FLAGS.for_of_optimization.value();
        self.m().saved_enable_queue_microtask = V8_FLAGS.enable_queue_microtask.value();
        self.m().saved_icu_timezone_data = V8_FLAGS.icu_timezone_data.value();
        self.m().saved_icu_datetime_compat_lang = V8_FLAGS.icu_datetime_compat_lang.value();
        self.m().saved_intl_date_time_pattern_generator_cache_eviction =
            V8_FLAGS.intl_date_time_pattern_generator_cache_eviction.value();
        self.m().saved_use_icu4x_normalizer = V8_FLAGS.use_icu4x_normalizer.value();
        self.m().saved_ecma402_icu4x_plural_rules = V8_FLAGS.ecma402_icu4x_plural_rules.value();
        self.m().saved_stress_snapshot = V8_FLAGS.stress_snapshot.value();
        self.m().saved_lite_mode = V8_FLAGS.lite_mode.value();
        self.m().saved_conservative_stack_scanning = V8_FLAGS.conservative_stack_scanning.value();
        self.m().saved_scavenger_conservative_object_pinning = V8_FLAGS.scavenger_conservative_object_pinning.value();
        self.m().saved_stress_scavenger_conservative_object_pinning =
            V8_FLAGS.stress_scavenger_conservative_object_pinning.value();
        self.m().saved_stress_scavenger_conservative_object_pinning_random =
            V8_FLAGS.stress_scavenger_conservative_object_pinning_random.value();
        self.m().saved_scavenger_precise_object_pinning = V8_FLAGS.scavenger_precise_object_pinning.value();
        self.m().saved_scavenger_updates_allocation_limit = V8_FLAGS.scavenger_updates_allocation_limit.value();
        self.m().saved_precise_object_pinning = V8_FLAGS.precise_object_pinning.value();
        self.m().saved_scavenger_promote_quarantined_pages = V8_FLAGS.scavenger_promote_quarantined_pages.value();
        self.m().saved_scavenger_chaos_mode = V8_FLAGS.scavenger_chaos_mode.value();
        self.m().saved_scavenger_chaos_mode_threshold = V8_FLAGS.scavenger_chaos_mode_threshold.value();
        self.m().saved_scavenger_high_survival_threshold = V8_FLAGS.scavenger_high_survival_threshold.value();
        self.m().saved_scavenger_high_survival_promotion = V8_FLAGS.scavenger_high_survival_promotion.value();
        self.m().saved_scavenger_fast_growth = V8_FLAGS.scavenger_fast_growth.value();
        self.m().saved_force_emit_interrupt_budget_checks = V8_FLAGS.force_emit_interrupt_budget_checks.value();
        self.m().saved_maglev = V8_FLAGS.maglev.value();
        self.m().saved_maglev_future = V8_FLAGS.maglev_future.value();
        self.m().saved_optimize_on_next_call_optimizes_to_maglev =
            V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.value();
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        self.m().saved_stress_maglev = V8_FLAGS.stress_maglev.value();
        self.m().saved_maglev_max_small_graph_size = V8_FLAGS.maglev_max_small_graph_size.value();
        self.m().saved_maglev_as_top_tier = V8_FLAGS.maglev_as_top_tier.value();
        self.m().saved_maglev_inlining = V8_FLAGS.maglev_inlining.value();
        self.m().saved_maglev_disable_builtin_reducers = V8_FLAGS.maglev_disable_builtin_reducers.value();
        self.m().saved_maglev_loop_peeling = V8_FLAGS.maglev_loop_peeling.value();
        self.m().saved_maglev_optimistic_peeled_loops = V8_FLAGS.maglev_optimistic_peeled_loops.value();
        self.m().saved_maglev_loop_peeling_max_size = V8_FLAGS.maglev_loop_peeling_max_size.value();
        self.m().saved_maglev_loop_peeling_max_size_cumulative =
            V8_FLAGS.maglev_loop_peeling_max_size_cumulative.value();
        self.m().saved_maglev_deopt_data_on_background = V8_FLAGS.maglev_deopt_data_on_background.value();
        self.m().saved_maglev_build_code_on_background = V8_FLAGS.maglev_build_code_on_background.value();
        self.m().saved_maglev_destroy_on_background = V8_FLAGS.maglev_destroy_on_background.value();
        self.m().saved_maglev_inline_api_calls = V8_FLAGS.maglev_inline_api_calls.value();
        self.m().saved_maglev_cons_string_elision = V8_FLAGS.maglev_cons_string_elision.value();
        self.m().saved_maglev_poly_calls = V8_FLAGS.maglev_poly_calls.value();
        self.m().saved_maglev_truncation = V8_FLAGS.maglev_truncation.value();
        self.m().saved_trace_maglev_truncation = V8_FLAGS.trace_maglev_truncation.value();
        self.m().saved_turbolev_truncated_int32_phis = V8_FLAGS.turbolev_truncated_int32_phis.value();
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        self.m().saved_maglev_range_analysis = V8_FLAGS.maglev_range_analysis.value();
        self.m().saved_trace_maglev_range_analysis = V8_FLAGS.trace_maglev_range_analysis.value();
        self.m().saved_trace_maglev_kna = V8_FLAGS.trace_maglev_kna.value();
        self.m().saved_maglev_use_unreliable_maps = V8_FLAGS.maglev_use_unreliable_maps.value();
        self.m().saved_maglev_range_verification = V8_FLAGS.maglev_range_verification.value();
        self.m().saved_maglev_verify_dominance = V8_FLAGS.maglev_verify_dominance.value();
        self.m().saved_concurrent_maglev_max_threads = V8_FLAGS.concurrent_maglev_max_threads.value();
        self.m().saved_concurrent_maglev_high_priority_threads =
            V8_FLAGS.concurrent_maglev_high_priority_threads.value();
        self.m().saved_max_maglev_inline_depth = V8_FLAGS.max_maglev_inline_depth.value();
        self.m().saved_max_maglev_hard_inline_depth = V8_FLAGS.max_maglev_hard_inline_depth.value();
        self.m().saved_max_maglev_inlined_bytecode_size = V8_FLAGS.max_maglev_inlined_bytecode_size.value();
        self.m().saved_max_maglev_inlined_bytecode_size_cumulative =
            V8_FLAGS.max_maglev_inlined_bytecode_size_cumulative.value();
        self.m().saved_max_maglev_inlined_bytecode_size_small_total =
            V8_FLAGS.max_maglev_inlined_bytecode_size_small_total.value();
        self.m().saved_max_maglev_inlined_bytecode_size_small = V8_FLAGS.max_maglev_inlined_bytecode_size_small.value();
        self.m().saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out =
            V8_FLAGS.max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value();
        self.m().saved_min_maglev_inlining_frequency = V8_FLAGS.min_maglev_inlining_frequency.value();
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        self.m().saved_max_turbolev_inline_depth = V8_FLAGS.max_turbolev_inline_depth.value();
        self.m().saved_maglev_reuse_stack_slots = V8_FLAGS.maglev_reuse_stack_slots.value();
        self.m().saved_maglev_untagged_phis = V8_FLAGS.maglev_untagged_phis.value();
        self.m().saved_maglev_untagged_phis_bisect_limit = V8_FLAGS.maglev_untagged_phis_bisect_limit.value();
        self.m().saved_turbolev_untagged_phis = V8_FLAGS.turbolev_untagged_phis.value();
        self.m().saved_turbolev_speculative_int32_loop_phis = V8_FLAGS.turbolev_speculative_int32_loop_phis.value();
        self.m().saved_maglev_hoist_osr_value_phi_untagging = V8_FLAGS.maglev_hoist_osr_value_phi_untagging.value();
        self.m().saved_maglev_speculative_hoist_phi_untagging = V8_FLAGS.maglev_speculative_hoist_phi_untagging.value();
        self.m().saved_maglev_cse = V8_FLAGS.maglev_cse.value();
        self.m().saved_maglev_non_eager_inlining = V8_FLAGS.maglev_non_eager_inlining.value();
        self.m().saved_turbolev_non_eager_inlining = V8_FLAGS.turbolev_non_eager_inlining.value();
        self.m().saved_turbolev_non_eager_loop_peeling = V8_FLAGS.turbolev_non_eager_loop_peeling.value();
        self.m().saved_turbolev_eager_loop_peeling_osr = V8_FLAGS.turbolev_eager_loop_peeling_osr.value();
        self.m().saved_turbolev_loop_peeling_max_size = V8_FLAGS.turbolev_loop_peeling_max_size.value();
        self.m().saved_turbolev_loop_peeling_max_size_cumulative =
            V8_FLAGS.turbolev_loop_peeling_max_size_cumulative.value();
        self.m().saved_turbolev_trace_loop_peeling = V8_FLAGS.turbolev_trace_loop_peeling.value();
        self.m().saved_maglev_filter = V8_FLAGS.maglev_filter.value();
        self.m().saved_maglev_print_filter = V8_FLAGS.maglev_print_filter.value();
        self.m().saved_maglev_assert = V8_FLAGS.maglev_assert.value();
        self.m().saved_maglev_assert_types = V8_FLAGS.maglev_assert_types.value();
        self.m().saved_maglev_break_on_entry = V8_FLAGS.maglev_break_on_entry.value();
        self.m().saved_maglev_print_bytecode = V8_FLAGS.maglev_print_bytecode.value();
        self.m().saved_maglev_print_feedback = V8_FLAGS.maglev_print_feedback.value();
        self.m().saved_maglev_print_inlined = V8_FLAGS.maglev_print_inlined.value();
        self.m().saved_maglev_print_provenance = V8_FLAGS.maglev_print_provenance.value();
        self.m().saved_print_maglev_code = V8_FLAGS.print_maglev_code.value();
        self.m().saved_trace_with_compilation_id = V8_FLAGS.trace_with_compilation_id.value();
        self.m().saved_trace_maglev_graph_building = V8_FLAGS.trace_maglev_graph_building.value();
        self.m().saved_trace_maglev_graph_optimizer = V8_FLAGS.trace_maglev_graph_optimizer.value();
        self.m().saved_trace_maglev_loop_speeling = V8_FLAGS.trace_maglev_loop_speeling.value();
        self.m().saved_trace_maglev_inlining = V8_FLAGS.trace_maglev_inlining.value();
        self.m().saved_trace_maglev_kna_processor = V8_FLAGS.trace_maglev_kna_processor.value();
        self.m().saved_trace_maglev_scope_info = V8_FLAGS.trace_maglev_scope_info.value();
        self.m().saved_trace_maglev = V8_FLAGS.trace_maglev.value();
        self.m().saved_trace_maglev_file_prefix = V8_FLAGS.trace_maglev_file_prefix.value();
        self.m().saved_print_maglev_deopt_verbose = V8_FLAGS.print_maglev_deopt_verbose.value();
        self.m().saved_print_maglev_graph = V8_FLAGS.print_maglev_graph.value();
        self.m().saved_print_maglev_graphs = V8_FLAGS.print_maglev_graphs.value();
        self.m().saved_trace_maglev_phi_untagging = V8_FLAGS.trace_maglev_phi_untagging.value();
        self.m().saved_trace_maglev_regalloc = V8_FLAGS.trace_maglev_regalloc.value();
        self.m().saved_maglev_stats = V8_FLAGS.maglev_stats.value();
        self.m().saved_maglev_stats_nvp = V8_FLAGS.maglev_stats_nvp.value();
        // TODO(v8:7700): Remove once stable.
        self.m().saved_maglev_function_context_specialization = V8_FLAGS.maglev_function_context_specialization.value();
        self.m().saved_additive_safe_int_feedback = V8_FLAGS.additive_safe_int_feedback.value();
        self.m().saved_turbolev_additive_safe_int_feedback = V8_FLAGS.turbolev_additive_safe_int_feedback.value();
        self.m().saved_enable_enumerated_keyed_access_bytecode =
            V8_FLAGS.enable_enumerated_keyed_access_bytecode.value();
        self.m().saved_script_context_cells = V8_FLAGS.script_context_cells.value();
        self.m().saved_function_context_cells = V8_FLAGS.function_context_cells.value();
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        self.m().saved_function_context_cells_max_size = V8_FLAGS.function_context_cells_max_size.value();
        self.m().saved_empty_context_extension_dep = V8_FLAGS.empty_context_extension_dep.value();
        self.m().saved_json_stringify_fast_path = V8_FLAGS.json_stringify_fast_path.value();
        self.m().saved_json_parse_max_heuristically_internalized_strings =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.value();
        self.m().saved_trace_json_parse_internalization = V8_FLAGS.trace_json_parse_internalization.value();
        // TODO(jgruber): Remove this flag.
        self.m().saved_cache_property_key_string_adds = V8_FLAGS.cache_property_key_string_adds.value();
        self.m().saved_smi_string_cache_size = V8_FLAGS.smi_string_cache_size.value();
        self.m().saved_double_string_cache_size = V8_FLAGS.double_string_cache_size.value();
        self.m().saved_trace_number_string_cache = V8_FLAGS.trace_number_string_cache.value();
        self.m().saved_maglev_inline_date_accessors = V8_FLAGS.maglev_inline_date_accessors.value();
        self.m().saved_turbofan_inline_date_accessors = V8_FLAGS.turbofan_inline_date_accessors.value();
        self.m().saved_inline_date_accessors = V8_FLAGS.inline_date_accessors.value();
        self.m().saved_extensible_ro_snapshot = V8_FLAGS.extensible_ro_snapshot.value();
        self.m().saved_max_opt = V8_FLAGS.max_opt.value();
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        self.m().saved_efficiency_mode = V8_FLAGS.efficiency_mode.value();
        self.m().saved_battery_saver_mode = V8_FLAGS.battery_saver_mode.value();
        self.m().saved_memory_saver_mode = V8_FLAGS.memory_saver_mode.value();
        self.m().saved_efficiency_mode_disable_turbofan = V8_FLAGS.efficiency_mode_disable_turbofan.value();
        self.m().saved_efficiency_mode_delay_turbofan_multiply =
            V8_FLAGS.efficiency_mode_delay_turbofan_multiply.value();
        // Flag to select wasm trace mark type
        self.m().saved_wasm_trace_native = V8_FLAGS.wasm_trace_native.value();
        self.m().saved_jitless = V8_FLAGS.jitless.value();
        self.m().saved_disable_optimizing_compilers = V8_FLAGS.disable_optimizing_compilers.value();
        self.m().saved_memory_protection_keys = V8_FLAGS.memory_protection_keys.value();
        self.m().saved_force_memory_protection_keys = V8_FLAGS.force_memory_protection_keys.value();
        self.m().saved_assert_types = V8_FLAGS.assert_types.value();
        self.m().saved_turboshaft_assert_types = V8_FLAGS.turboshaft_assert_types.value();
        // Enable verification of SimplifiedLowering in debug builds.
        self.m().saved_verify_simplified_lowering = V8_FLAGS.verify_simplified_lowering.value();
        self.m().saved_trace_compilation_dependencies = V8_FLAGS.trace_compilation_dependencies.value();
        self.m().saved_unmap_holes = V8_FLAGS.unmap_holes.value();
        // Flags for experimental implementation features.
        self.m().saved_page_promotion = V8_FLAGS.page_promotion.value();
        self.m().saved_page_promotion_on_evacuation_failure = V8_FLAGS.page_promotion_on_evacuation_failure.value();
        self.m().saved_page_promotion_threshold = V8_FLAGS.page_promotion_threshold.value();
        self.m().saved_minor_ms_page_promotion_threshold = V8_FLAGS.minor_ms_page_promotion_threshold.value();
        self.m().saved_minor_ms_page_promotion_max_lab_threshold =
            V8_FLAGS.minor_ms_page_promotion_max_lab_threshold.value();
        self.m().saved_minor_ms_max_page_age = V8_FLAGS.minor_ms_max_page_age.value();
        self.m().saved_trace_page_promotions = V8_FLAGS.trace_page_promotions.value();
        self.m().saved_trace_resize_large_object = V8_FLAGS.trace_resize_large_object.value();
        self.m().saved_track_field_types = V8_FLAGS.track_field_types.value();
        self.m().saved_trace_block_coverage = V8_FLAGS.trace_block_coverage.value();
        self.m().saved_trace_protector_invalidation = V8_FLAGS.trace_protector_invalidation.value();
        self.m().saved_zero_unused_memory = V8_FLAGS.zero_unused_memory.value();
        self.m().saved_high_end_android = V8_FLAGS.high_end_android.value();
        self.m().saved_high_end_android_physical_memory_threshold =
            V8_FLAGS.high_end_android_physical_memory_threshold.value();
        // Flags for data representation optimizations
        self.m().saved_unbox_double_arrays = V8_FLAGS.unbox_double_arrays.value();
        // Tiering: Sparkplug / feedback vector allocation.
        self.m().saved_invocation_count_for_feedback_allocation =
            V8_FLAGS.invocation_count_for_feedback_allocation.value();
        self.m().saved_invocation_count_for_maglev = V8_FLAGS.invocation_count_for_maglev.value();
        self.m().saved_invocation_count_for_maglev_osr = V8_FLAGS.invocation_count_for_maglev_osr.value();
        self.m().saved_osr_from_maglev = V8_FLAGS.osr_from_maglev.value();
        self.m().saved_osr_from_maglev_interrupt_scale_factor = V8_FLAGS.osr_from_maglev_interrupt_scale_factor.value();
        self.m().saved_always_osr_from_maglev = V8_FLAGS.always_osr_from_maglev.value();
        // Tiering: Turbofan.
        self.m().saved_invocation_count_for_turbofan = V8_FLAGS.invocation_count_for_turbofan.value();
        self.m().saved_invocation_count_for_osr = V8_FLAGS.invocation_count_for_osr.value();
        self.m().saved_invocation_count_for_osr_factor_while_tiering_in_progress =
            V8_FLAGS.invocation_count_for_osr_factor_while_tiering_in_progress.value();
        self.m().saved_osr_to_tierup = V8_FLAGS.osr_to_tierup.value();
        self.m().saved_minimum_invocations_after_ic_update = V8_FLAGS.minimum_invocations_after_ic_update.value();
        self.m().saved_minimum_invocations_before_optimization =
            V8_FLAGS.minimum_invocations_before_optimization.value();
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
        self.m().saved_jit_fuzzing = V8_FLAGS.jit_fuzzing.value();
        self.m().saved_use_std_math_pow = V8_FLAGS.use_std_math_pow.value();
        // Flags for inline caching and feedback vectors.
        self.m().saved_use_ic = V8_FLAGS.use_ic.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        self.m().saved_lazy_feedback_allocation = V8_FLAGS.lazy_feedback_allocation.value();
        self.m().saved_stress_ic = V8_FLAGS.stress_ic.value();
        // Flags for Ignition.
        self.m().saved_ignition_elide_noneffectful_bytecodes = V8_FLAGS.ignition_elide_noneffectful_bytecodes.value();
        self.m().saved_ignition_reo = V8_FLAGS.ignition_reo.value();
        self.m().saved_ignition_filter_expression_positions = V8_FLAGS.ignition_filter_expression_positions.value();
        self.m().saved_ignition_share_named_property_feedback = V8_FLAGS.ignition_share_named_property_feedback.value();
        self.m().saved_ignition_elide_redundant_tdz_checks = V8_FLAGS.ignition_elide_redundant_tdz_checks.value();
        self.m().saved_print_bytecode = V8_FLAGS.print_bytecode.value();
        self.m().saved_enable_lazy_source_positions = V8_FLAGS.enable_lazy_source_positions.value();
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        self.m().saved_stress_lazy_source_positions = V8_FLAGS.stress_lazy_source_positions.value();
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        self.m().saved_stress_lazy = V8_FLAGS.stress_lazy.value();
        self.m().saved_print_bytecode_filter = V8_FLAGS.print_bytecode_filter.value();
        self.m().saved_omit_default_ctors = V8_FLAGS.omit_default_ctors.value();
        self.m().saved_trace_ignition_codegen = V8_FLAGS.trace_ignition_codegen.value();
        self.m().saved_trace_track_allocation_sites = V8_FLAGS.trace_track_allocation_sites.value();
        self.m().saved_trace_migration = V8_FLAGS.trace_migration.value();
        self.m().saved_trace_generalization = V8_FLAGS.trace_generalization.value();
        // Flags for Sparkplug

        self.m().saved_sparkplug = V8_FLAGS.sparkplug.value();
        self.m().saved_always_sparkplug = V8_FLAGS.always_sparkplug.value();
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        self.m().saved_baseline_batch_compilation = V8_FLAGS.baseline_batch_compilation.value();
        self.m().saved_concurrent_sparkplug = V8_FLAGS.concurrent_sparkplug.value();
        self.m().saved_concurrent_sparkplug_max_threads = V8_FLAGS.concurrent_sparkplug_max_threads.value();
        self.m().saved_concurrent_sparkplug_high_priority_threads =
            V8_FLAGS.concurrent_sparkplug_high_priority_threads.value();
        self.m().saved_sparkplug_filter = V8_FLAGS.sparkplug_filter.value();
        self.m().saved_sparkplug_needs_short_builtins = V8_FLAGS.sparkplug_needs_short_builtins.value();
        self.m().saved_baseline_batch_compilation_threshold = V8_FLAGS.baseline_batch_compilation_threshold.value();
        self.m().saved_trace_baseline = V8_FLAGS.trace_baseline.value();
        self.m().saved_trace_baseline_batch_compilation = V8_FLAGS.trace_baseline_batch_compilation.value();
        // Internalize into a shared string table in the shared isolate
        self.m().saved_shared_strings = V8_FLAGS.shared_strings.value();
        self.m().saved_initial_shared_heap_size = V8_FLAGS.initial_shared_heap_size.value();
        self.m().saved_max_shared_heap_size = V8_FLAGS.max_shared_heap_size.value();
        self.m().saved_concurrent_builtin_generation = V8_FLAGS.concurrent_builtin_generation.value();
        // Flags for concurrent recompilation.
        self.m().saved_concurrent_recompilation = V8_FLAGS.concurrent_recompilation.value();
        self.m().saved_trace_concurrent_recompilation = V8_FLAGS.trace_concurrent_recompilation.value();
        self.m().saved_concurrent_recompilation_queue_length = V8_FLAGS.concurrent_recompilation_queue_length.value();
        self.m().saved_concurrent_recompilation_delay = V8_FLAGS.concurrent_recompilation_delay.value();
        self.m().saved_concurrent_recompilation_front_running = V8_FLAGS.concurrent_recompilation_front_running.value();
        self.m().saved_concurrent_turbofan_max_threads = V8_FLAGS.concurrent_turbofan_max_threads.value();
        self.m().saved_stress_concurrent_inlining = V8_FLAGS.stress_concurrent_inlining.value();
        self.m().saved_maglev_overwrite_budget = V8_FLAGS.maglev_overwrite_budget.value();
        self.m().saved_maglev_overwrite_osr_budget = V8_FLAGS.maglev_overwrite_osr_budget.value();
        self.m().saved_stress_concurrent_inlining_attach_code = V8_FLAGS.stress_concurrent_inlining_attach_code.value();
        self.m().saved_max_serializer_nesting = V8_FLAGS.max_serializer_nesting.value();
        self.m().saved_trace_heap_broker_verbose = V8_FLAGS.trace_heap_broker_verbose.value();
        self.m().saved_trace_heap_broker = V8_FLAGS.trace_heap_broker.value();
        // Flags for stress-testing the compiler.
        self.m().saved_stress_runs = V8_FLAGS.stress_runs.value();
        self.m().saved_deopt_every_n_times = V8_FLAGS.deopt_every_n_times.value();
        self.m().saved_print_deopt_stress = V8_FLAGS.print_deopt_stress.value();
        self.m().saved_disable_loop_stack_checks = V8_FLAGS.disable_loop_stack_checks.value();
        // Flags for TurboFan.

        self.m().saved_turbofan = V8_FLAGS.turbofan.value();
        self.m().saved_turbo_wasm_address_reassociation = V8_FLAGS.turbo_wasm_address_reassociation.value();
        self.m().saved_concurrent_turbo_tracing = V8_FLAGS.concurrent_turbo_tracing.value();
        self.m().saved_optimize_maglev_optimizes_to_turbofan = V8_FLAGS.optimize_maglev_optimizes_to_turbofan.value();
        self.m().saved_turbo_filter = V8_FLAGS.turbo_filter.value();
        self.m().saved_trace_turbo = V8_FLAGS.trace_turbo.value();
        self.m().saved_trace_turbo_path = V8_FLAGS.trace_turbo_path.value();
        self.m().saved_trace_turbo_filter = V8_FLAGS.trace_turbo_filter.value();
        self.m().saved_trace_turbo_graph = V8_FLAGS.trace_turbo_graph.value();
        self.m().saved_trace_turbo_scheduled = V8_FLAGS.trace_turbo_scheduled.value();
        self.m().saved_trace_turbo_file_prefix = V8_FLAGS.trace_turbo_file_prefix.value();
        self.m().saved_trace_turbo_cfg_file = V8_FLAGS.trace_turbo_cfg_file.value();
        self.m().saved_trace_turbo_types = V8_FLAGS.trace_turbo_types.value();
        self.m().saved_trace_turbo_scheduler = V8_FLAGS.trace_turbo_scheduler.value();
        self.m().saved_trace_turbo_reduction = V8_FLAGS.trace_turbo_reduction.value();
        self.m().saved_trace_turbo_bailouts = V8_FLAGS.trace_turbo_bailouts.value();
        self.m().saved_trace_turbo_stack_accesses = V8_FLAGS.trace_turbo_stack_accesses.value();
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        self.m().saved_fuzzing_and_concurrent_recompilation = V8_FLAGS.fuzzing_and_concurrent_recompilation.value();
        self.m().saved_turbo_verify = V8_FLAGS.turbo_verify.value();
        self.m().saved_turbo_verify_machine_graph = V8_FLAGS.turbo_verify_machine_graph.value();
        self.m().saved_trace_verify_csa = V8_FLAGS.trace_verify_csa.value();
        self.m().saved_csa_trap_on_node = V8_FLAGS.csa_trap_on_node.value();
        self.m().saved_builtins_effects_src = V8_FLAGS.builtins_effects_src.value();
        self.m().saved_turbo_stats = V8_FLAGS.turbo_stats.value();
        self.m().saved_turbo_stats_nvp = V8_FLAGS.turbo_stats_nvp.value();
        self.m().saved_turbo_stats_wasm = V8_FLAGS.turbo_stats_wasm.value();
        self.m().saved_turbo_inlining = V8_FLAGS.turbo_inlining.value();
        self.m().saved_forin_enumerator_holder = V8_FLAGS.forin_enumerator_holder.value();
        self.m().saved_turbo_elide_frames = V8_FLAGS.turbo_elide_frames.value();
        self.m().saved_max_inlined_bytecode_size = V8_FLAGS.max_inlined_bytecode_size.value();
        // {max_inlined_bytecode_size_cumulative} and
        // {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
        // case. By being not too high, we ensure that Turbofan compilation doesn't take
        // too long.
        // Still, inlining very small functions is usually very beneficial (removes call
        // overhead, enable better load elimination and escape analysis, removes heap
        // number allocations...), so small functions usually ignore the limits above
        // and use {max_inlined_bytecode_size_small_total} instead.
        self.m().saved_max_inlined_bytecode_size_cumulative = V8_FLAGS.max_inlined_bytecode_size_cumulative.value();
        self.m().saved_max_inlined_bytecode_size_absolute = V8_FLAGS.max_inlined_bytecode_size_absolute.value();
        self.m().saved_max_inlined_bytecode_size_small_total = V8_FLAGS.max_inlined_bytecode_size_small_total.value();
        self.m().saved_reserve_inline_budget_scale_factor = V8_FLAGS.reserve_inline_budget_scale_factor.value();
        self.m().saved_max_inlined_bytecode_size_small = V8_FLAGS.max_inlined_bytecode_size_small.value();
        self.m().saved_max_inlined_bytecode_size_small_with_heapnum_in_out =
            V8_FLAGS.max_inlined_bytecode_size_small_with_heapnum_in_out.value();
        self.m().saved_max_inlined_recursion_depth = V8_FLAGS.max_inlined_recursion_depth.value();
        self.m().saved_max_optimized_bytecode_size = V8_FLAGS.max_optimized_bytecode_size.value();
        self.m().saved_max_maglev_optimized_bytecode_size = V8_FLAGS.max_maglev_optimized_bytecode_size.value();
        self.m().saved_min_inlining_frequency = V8_FLAGS.min_inlining_frequency.value();
        // Inlining saves about the same for each call, however large the function is,
        // but each byte of its bytecode costs compile time and code size. So a function
        // of 100 bytes has to be called at least once for every ten times that its
        // caller runs, and one of 400 bytes four times as often.
        self.m().saved_min_inlining_frequency_per_byte = V8_FLAGS.min_inlining_frequency_per_byte.value();
        self.m().saved_stress_inline = V8_FLAGS.stress_inline.value();
        self.m().saved_trace_turbo_inlining = V8_FLAGS.trace_turbo_inlining.value();
        self.m().saved_turbo_inline_array_builtins = V8_FLAGS.turbo_inline_array_builtins.value();
        self.m().saved_use_osr = V8_FLAGS.use_osr.value();
        self.m().saved_maglev_osr = V8_FLAGS.maglev_osr.value();
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        self.m().saved_max_maglev_eager_inlined_bytecode_size = V8_FLAGS.max_maglev_eager_inlined_bytecode_size.value();
        self.m().saved_max_turbolev_eager_inlined_bytecode_size =
            V8_FLAGS.max_turbolev_eager_inlined_bytecode_size.value();
        self.m().saved_concurrent_osr = V8_FLAGS.concurrent_osr.value();
        self.m().saved_maglev_allocation_folding = V8_FLAGS.maglev_allocation_folding.value();
        self.m().saved_maglev_escape_analysis = V8_FLAGS.maglev_escape_analysis.value();
        self.m().saved_trace_maglev_escape_analysis = V8_FLAGS.trace_maglev_escape_analysis.value();
        self.m().saved_trace_osr = V8_FLAGS.trace_osr.value();
        self.m().saved_log_or_trace_osr = V8_FLAGS.log_or_trace_osr.value();
        self.m().saved_analyze_environment_liveness = V8_FLAGS.analyze_environment_liveness.value();
        self.m().saved_trace_environment_liveness = V8_FLAGS.trace_environment_liveness.value();
        self.m().saved_turbo_load_elimination = V8_FLAGS.turbo_load_elimination.value();
        self.m().saved_trace_turbo_load_elimination = V8_FLAGS.trace_turbo_load_elimination.value();
        self.m().saved_turbo_profiling = V8_FLAGS.turbo_profiling.value();
        self.m().saved_turbo_profiling_verbose = V8_FLAGS.turbo_profiling_verbose.value();
        self.m().saved_turbo_profiling_output = V8_FLAGS.turbo_profiling_output.value();
        self.m().saved_reorder_builtins = V8_FLAGS.reorder_builtins.value();
        self.m().saved_abort_on_bad_builtin_profile_data = V8_FLAGS.abort_on_bad_builtin_profile_data.value();
        self.m().saved_warn_about_builtin_profile_data = V8_FLAGS.warn_about_builtin_profile_data.value();
        self.m().saved_dump_builtins_hashes_to_file = V8_FLAGS.dump_builtins_hashes_to_file.value();
        self.m().saved_turbo_verify_allocation = V8_FLAGS.turbo_verify_allocation.value();
        self.m().saved_turbo_move_optimization = V8_FLAGS.turbo_move_optimization.value();
        self.m().saved_turbo_jt = V8_FLAGS.turbo_jt.value();
        self.m().saved_turbo_loop_peeling = V8_FLAGS.turbo_loop_peeling.value();
        self.m().saved_turbo_loop_variable = V8_FLAGS.turbo_loop_variable.value();
        self.m().saved_turbo_loop_rotation = V8_FLAGS.turbo_loop_rotation.value();
        self.m().saved_turbo_cf_optimization = V8_FLAGS.turbo_cf_optimization.value();
        self.m().saved_turbo_escape = V8_FLAGS.turbo_escape.value();
        self.m().saved_turbo_allocation_folding = V8_FLAGS.turbo_allocation_folding.value();
        self.m().saved_turbo_instruction_scheduling = V8_FLAGS.turbo_instruction_scheduling.value();
        self.m().saved_experimental_turbo_instruction_scheduling =
            V8_FLAGS.experimental_turbo_instruction_scheduling.value();
        self.m().saved_turbo_stress_instruction_scheduling = V8_FLAGS.turbo_stress_instruction_scheduling.value();
        self.m().saved_trace_turbo_instruction_scheduling = V8_FLAGS.trace_turbo_instruction_scheduling.value();
        self.m().saved_turbo_store_elimination = V8_FLAGS.turbo_store_elimination.value();
        self.m().saved_trace_store_elimination = V8_FLAGS.trace_store_elimination.value();
        self.m().saved_turbo_rewrite_far_jumps = V8_FLAGS.turbo_rewrite_far_jumps.value();
        self.m().saved_stress_gc_during_compilation = V8_FLAGS.stress_gc_during_compilation.value();
        self.m().saved_turbo_fast_api_calls = V8_FLAGS.turbo_fast_api_calls.value();
        self.m().saved_fast_api_allow_float_in_sim = V8_FLAGS.fast_api_allow_float_in_sim.value();
        self.m().saved_turbo_inline_js_wasm_calls = V8_FLAGS.turbo_inline_js_wasm_calls.value();
        self.m().saved_turbo_optimize_inlined_js_wasm_wrappers =
            V8_FLAGS.turbo_optimize_inlined_js_wasm_wrappers.value();
        self.m().saved_turbo_optimize_apply = V8_FLAGS.turbo_optimize_apply.value();
        self.m().saved_turbo_optimize_math_minmax = V8_FLAGS.turbo_optimize_math_minmax.value();
        self.m().saved_turboshaft = V8_FLAGS.turboshaft.value();
        self.m().saved_turboshaft_enable_debug_features = V8_FLAGS.turboshaft_enable_debug_features.value();
        self.m().saved_turboshaft_wasm_load_elimination = V8_FLAGS.turboshaft_wasm_load_elimination.value();
        self.m().saved_wasm_in_js_inlining_body = V8_FLAGS.wasm_in_js_inlining_body.value();
        self.m().saved_wasm_in_js_inlining_wrapper = V8_FLAGS.wasm_in_js_inlining_wrapper.value();
        self.m().saved_wasm_in_js_inlining_opt = V8_FLAGS.wasm_in_js_inlining_opt.value();
        self.m().saved_turboshaft_load_elimination = V8_FLAGS.turboshaft_load_elimination.value();
        self.m().saved_turboshaft_loop_unrolling = V8_FLAGS.turboshaft_loop_unrolling.value();
        self.m().saved_turboshaft_loop_optimization = V8_FLAGS.turboshaft_loop_optimization.value();
        self.m().saved_turboshaft_random_rescheduling = V8_FLAGS.turboshaft_random_rescheduling.value();
        self.m().saved_turboshaft_string_concat_escape_analysis =
            V8_FLAGS.turboshaft_string_concat_escape_analysis.value();
        self.m().saved_turboshaft_max_inline_string_equal_length =
            V8_FLAGS.turboshaft_max_inline_string_equal_length.value();
        self.m().saved_turboshaft_trusted_load_elimination = V8_FLAGS.turboshaft_trusted_load_elimination.value();
        self.m().saved_turboshaft_typed_optimizations = V8_FLAGS.turboshaft_typed_optimizations.value();
        self.m().saved_turbolev = V8_FLAGS.turbolev.value();
        self.m().saved_print_turbolev_frontend = V8_FLAGS.print_turbolev_frontend.value();
        self.m().saved_turbolev_phase_filter = V8_FLAGS.turbolev_phase_filter.value();
        self.m().saved_print_turbolev_inline_functions = V8_FLAGS.print_turbolev_inline_functions.value();
        self.m().saved_turbolev_future = V8_FLAGS.turbolev_future.value();
        self.m().saved_turbolev_escape_analysis = V8_FLAGS.turbolev_escape_analysis.value();
        self.m().saved_trace_turbolev_escape_analysis = V8_FLAGS.trace_turbolev_escape_analysis.value();
        self.m().saved_turbolev_branch_threading = V8_FLAGS.turbolev_branch_threading.value();
        self.m().saved_trace_turbolev_branch_threading = V8_FLAGS.trace_turbolev_branch_threading.value();
        self.m().saved_typed_array_length_loading = V8_FLAGS.typed_array_length_loading.value();
        self.m().saved_deduplicate_heap_number_requests = V8_FLAGS.deduplicate_heap_number_requests.value();
        self.m().saved_profile_guided_optimization = V8_FLAGS.profile_guided_optimization.value();
        self.m().saved_profile_guided_optimization_for_empty_feedback_vector =
            V8_FLAGS.profile_guided_optimization_for_empty_feedback_vector.value();
        self.m().saved_invocation_count_for_early_optimization =
            V8_FLAGS.invocation_count_for_early_optimization.value();
        self.m().saved_invocation_count_for_maglev_with_delay = V8_FLAGS.invocation_count_for_maglev_with_delay.value();
        // Favor memory over execution speed.
        self.m().saved_optimize_for_size = V8_FLAGS.optimize_for_size.value();
        self.m().saved_reopt_after_lazy_deopts = V8_FLAGS.reopt_after_lazy_deopts.value();
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        self.m().saved_verify_get_js_builtin_state = V8_FLAGS.verify_get_js_builtin_state.value();
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        self.m().saved_experimental_fuzzing = V8_FLAGS.experimental_fuzzing.value();
        self.m().saved_future = V8_FLAGS.future.value();
        self.m().saved_harmony = V8_FLAGS.harmony.value();
        self.m().saved_js_staging = V8_FLAGS.js_staging.value();
        self.m().saved_wasm_staging = V8_FLAGS.wasm_staging.value();
        self.m().saved_js_shipping = V8_FLAGS.js_shipping.value();
        self.m().saved_harmony_shipping = V8_FLAGS.harmony_shipping.value();
        self.m().saved_harmony_shadow_realm = V8_FLAGS.harmony_shadow_realm.value();
        self.m().saved_harmony_intl_best_fit_matcher = V8_FLAGS.harmony_intl_best_fit_matcher.value();
        self.m().saved_js_decorators = V8_FLAGS.js_decorators.value();
        self.m().saved_js_source_phase_imports = V8_FLAGS.js_source_phase_imports.value();
        self.m().saved_sparkplug_inline_smi = V8_FLAGS.sparkplug_inline_smi.value();
        self.m().saved_wasm_instruction_tracing = V8_FLAGS.wasm_instruction_tracing.value();
        self.m().saved_wasm_shared = V8_FLAGS.wasm_shared.value();
        self.m().saved_wasm_fp16 = V8_FLAGS.wasm_fp16.value();
        self.m().saved_wasm_memory_control = V8_FLAGS.wasm_memory_control.value();
        self.m().saved_wasm_wasmfx = V8_FLAGS.wasm_wasmfx.value();
        self.m().saved_wasm_compilation_hints = V8_FLAGS.wasm_compilation_hints.value();
        self.m().saved_wasm_growable_stacks = V8_FLAGS.wasm_growable_stacks.value();
        self.m().saved_wasm_stringref = V8_FLAGS.wasm_stringref.value();
        self.m().saved_wasm_imported_strings_utf8 = V8_FLAGS.wasm_imported_strings_utf8.value();
        self.m().saved_wasm_acquire_release = V8_FLAGS.wasm_acquire_release.value();
        self.m().saved_wasm_compact_imports = V8_FLAGS.wasm_compact_imports.value();
        self.m().saved_js_immutable_arraybuffer = V8_FLAGS.js_immutable_arraybuffer.value();
        self.m().saved_js_import_bytes = V8_FLAGS.js_import_bytes.value();
        self.m().saved_js_defer_import_eval = V8_FLAGS.js_defer_import_eval.value();
        self.m().saved_js_regexp_buffer_boundaries = V8_FLAGS.js_regexp_buffer_boundaries.value();
        self.m().saved_always_specialize_for_script_context = V8_FLAGS.always_specialize_for_script_context.value();
        self.m().saved_wasm_custom_descriptors = V8_FLAGS.wasm_custom_descriptors.value();
        self.m().saved_wasm_wide_arithmetic = V8_FLAGS.wasm_wide_arithmetic.value();
        self.m().saved_harmony_import_attributes = V8_FLAGS.harmony_import_attributes.value();
        self.m().saved_harmony_temporal = V8_FLAGS.harmony_temporal.value();
        self.m().saved_js_esm_ns_reexport = V8_FLAGS.js_esm_ns_reexport.value();
        self.m().saved_js_iterator_join = V8_FLAGS.js_iterator_join.value();
        self.m().saved_js_iterator_sequencing = V8_FLAGS.js_iterator_sequencing.value();
        self.m().saved_js_joint_iteration = V8_FLAGS.js_joint_iteration.value();
        self.m().saved_js_pr_3883 = V8_FLAGS.js_pr_3883.value();
        self.m().saved_js_iterator_includes = V8_FLAGS.js_iterator_includes.value();
        self.m().saved_js_import_text = V8_FLAGS.js_import_text.value();
        self.m().saved_wasm_legacy_eh = V8_FLAGS.wasm_legacy_eh.value();
        self.m().saved_wasm_revectorize = V8_FLAGS.wasm_revectorize.value();
        self.m().saved_sparkplug_plus = V8_FLAGS.sparkplug_plus.value();
        self.m().saved_homomorphic_ic = V8_FLAGS.homomorphic_ic.value();
        self.m().saved_code_cache_source_hash_sha256 = V8_FLAGS.code_cache_source_hash_sha256.value();
        // Non-feature flags for WebAssembly.

        self.m().saved_wasm_generic_wrapper = V8_FLAGS.wasm_generic_wrapper.value();
        self.m().saved_wasm_unsafe_fast_api_wrapper = V8_FLAGS.wasm_unsafe_fast_api_wrapper.value();
        self.m().saved_wasm_num_compilation_tasks = V8_FLAGS.wasm_num_compilation_tasks.value();
        self.m().saved_trace_wasm_offheap_memory = V8_FLAGS.trace_wasm_offheap_memory.value();
        self.m().saved_print_wasm_offheap_memory_size = V8_FLAGS.print_wasm_offheap_memory_size.value();
        self.m().saved_wasm_test_streaming = V8_FLAGS.wasm_test_streaming.value();
        self.m().saved_wasm_native_module_cache = V8_FLAGS.wasm_native_module_cache.value();
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        self.m().saved_wasm_max_mem_pages = V8_FLAGS.wasm_max_mem_pages.value();
        self.m().saved_wasm_max_table_size = V8_FLAGS.wasm_max_table_size.value();
        self.m().saved_wasm_max_committed_code_mb = V8_FLAGS.wasm_max_committed_code_mb.value();
        self.m().saved_wasm_max_code_space_size_mb = V8_FLAGS.wasm_max_code_space_size_mb.value();
        self.m().saved_wasm_tier_up = V8_FLAGS.wasm_tier_up.value();
        self.m().saved_wasm_dynamic_tiering = V8_FLAGS.wasm_dynamic_tiering.value();
        self.m().saved_wasm_sync_tier_up = V8_FLAGS.wasm_sync_tier_up.value();
        self.m().saved_wasm_tiering_budget = V8_FLAGS.wasm_tiering_budget.value();
        self.m().saved_wasm_tiering_runs = V8_FLAGS.wasm_tiering_runs.value();
        self.m().saved_wasm_wrapper_tiering_budget = V8_FLAGS.wasm_wrapper_tiering_budget.value();
        self.m().saved_max_wasm_functions = V8_FLAGS.max_wasm_functions.value();
        self.m().saved_wasm_caching_threshold = V8_FLAGS.wasm_caching_threshold.value();
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        self.m().saved_wasm_caching_hard_threshold = V8_FLAGS.wasm_caching_hard_threshold.value();
        self.m().saved_wasm_caching_timeout_ms = V8_FLAGS.wasm_caching_timeout_ms.value();
        self.m().saved_trace_wasm_compilation_times = V8_FLAGS.trace_wasm_compilation_times.value();
        self.m().saved_wasm_tier_up_filter = V8_FLAGS.wasm_tier_up_filter.value();
        self.m().saved_wasm_eager_tier_up_function = V8_FLAGS.wasm_eager_tier_up_function.value();
        self.m().saved_stress_wasm_stack_switching = V8_FLAGS.stress_wasm_stack_switching.value();
        self.m().saved_wasm_stack_switching_stack_size = V8_FLAGS.wasm_stack_switching_stack_size.value();
        self.m().saved_wasm_stack_pool_capacity_mb = V8_FLAGS.wasm_stack_pool_capacity_mb.value();
        self.m().saved_liftoff = V8_FLAGS.liftoff.value();
        self.m().saved_liftoff_only = V8_FLAGS.liftoff_only.value();
        self.m().saved_trace_wasm_memory = V8_FLAGS.trace_wasm_memory.value();
        self.m().saved_trace_wasm_globals = V8_FLAGS.trace_wasm_globals.value();
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        self.m().saved_wasm_tier_mask_for_testing = V8_FLAGS.wasm_tier_mask_for_testing.value();
        self.m().saved_wasm_debug_mask_for_testing = V8_FLAGS.wasm_debug_mask_for_testing.value();
        self.m().saved_wasm_pgo_to_file = V8_FLAGS.wasm_pgo_to_file.value();
        self.m().saved_wasm_pgo_from_file = V8_FLAGS.wasm_pgo_from_file.value();
        self.m().saved_dump_wasm_module_path = V8_FLAGS.dump_wasm_module_path.value();
        self.m().saved_wasm_fast_api = V8_FLAGS.wasm_fast_api.value();
        self.m().saved_wasm_assert_types = V8_FLAGS.wasm_assert_types.value();
        self.m().saved_wasm_deopt = V8_FLAGS.wasm_deopt.value();
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        self.m().saved_wasm_deopts_per_function_limit = V8_FLAGS.wasm_deopts_per_function_limit.value();
        // Unsafe additions to the GC proposal for performance experiments.
        self.m().saved_wasm_assume_ref_cast_succeeds = V8_FLAGS.wasm_assume_ref_cast_succeeds.value();
        self.m().saved_wasm_ref_cast_nop = V8_FLAGS.wasm_ref_cast_nop.value();
        self.m().saved_wasm_skip_null_checks = V8_FLAGS.wasm_skip_null_checks.value();
        self.m().saved_wasm_skip_bounds_checks = V8_FLAGS.wasm_skip_bounds_checks.value();
        // Experimental variants of the Custom Descriptors prototype implementation.
        self.m().saved_wasm_js_interop = V8_FLAGS.wasm_js_interop.value();
        self.m().saved_wasm_custom_descriptors_permitted = V8_FLAGS.wasm_custom_descriptors_permitted.value();
        self.m().saved_wasm_merged_descriptors = V8_FLAGS.wasm_merged_descriptors.value();
        self.m().saved_wasm_bounds_checks = V8_FLAGS.wasm_bounds_checks.value();
        self.m().saved_wasm_stack_checks = V8_FLAGS.wasm_stack_checks.value();
        self.m().saved_wasm_enforce_bounds_checks = V8_FLAGS.wasm_enforce_bounds_checks.value();
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        self.m().saved_wasm_partial_oob_writes_are_noops = V8_FLAGS.wasm_partial_oob_writes_are_noops.value();
        self.m().saved_wasm_math_intrinsics = V8_FLAGS.wasm_math_intrinsics.value();
        self.m().saved_wasm_inlining = V8_FLAGS.wasm_inlining.value();
        self.m().saved_wasm_inlining_budget = V8_FLAGS.wasm_inlining_budget.value();
        self.m().saved_wasm_inlining_max_size = V8_FLAGS.wasm_inlining_max_size.value();
        self.m().saved_wasm_inlining_factor = V8_FLAGS.wasm_inlining_factor.value();
        self.m().saved_wasm_inlining_min_budget = V8_FLAGS.wasm_inlining_min_budget.value();
        self.m().saved_wasm_inlining_ignore_call_counts = V8_FLAGS.wasm_inlining_ignore_call_counts.value();
        self.m().saved_trace_wasm_inlining = V8_FLAGS.trace_wasm_inlining.value();
        self.m().saved_trace_wasm_typer = V8_FLAGS.trace_wasm_typer.value();
        self.m().saved_trace_wasm_simd_shuffle = V8_FLAGS.trace_wasm_simd_shuffle.value();
        self.m().saved_wasm_inlining_call_indirect = V8_FLAGS.wasm_inlining_call_indirect.value();
        self.m().saved_wasm_bulkmem_inlining = V8_FLAGS.wasm_bulkmem_inlining.value();
        self.m().saved_wasm_loop_unrolling = V8_FLAGS.wasm_loop_unrolling.value();
        self.m().saved_wasm_random_rescheduling = V8_FLAGS.wasm_random_rescheduling.value();
        self.m().saved_wasm_loop_peeling = V8_FLAGS.wasm_loop_peeling.value();
        self.m().saved_wasm_loop_peeling_max_size = V8_FLAGS.wasm_loop_peeling_max_size.value();
        self.m().saved_trace_wasm_loop_peeling = V8_FLAGS.trace_wasm_loop_peeling.value();
        self.m().saved_wasm_fuzzer_gen_test = V8_FLAGS.wasm_fuzzer_gen_test.value();
        self.m().saved_print_wasm_code = V8_FLAGS.print_wasm_code.value();
        self.m().saved_print_wasm_code_function_index = V8_FLAGS.print_wasm_code_function_index.value();
        self.m().saved_print_wasm_stub_code = V8_FLAGS.print_wasm_stub_code.value();
        self.m().saved_wasm_lazy_compilation = V8_FLAGS.wasm_lazy_compilation.value();
        self.m().saved_wasm_code_gc = V8_FLAGS.wasm_code_gc.value();
        self.m().saved_trace_wasm_code_gc = V8_FLAGS.trace_wasm_code_gc.value();
        self.m().saved_stress_wasm_code_gc = V8_FLAGS.stress_wasm_code_gc.value();
        self.m().saved_wasm_max_initial_code_space_reservation =
            V8_FLAGS.wasm_max_initial_code_space_reservation.value();
        self.m().saved_stress_wasm_memory_moving = V8_FLAGS.stress_wasm_memory_moving.value();
        self.m().saved_flush_liftoff_code = V8_FLAGS.flush_liftoff_code.value();
        self.m().saved_stress_branch_hinting = V8_FLAGS.stress_branch_hinting.value();
        self.m().saved_wasm_max_module_size = V8_FLAGS.wasm_max_module_size.value();
        self.m().saved_wasm_disassembly_max_mb = V8_FLAGS.wasm_disassembly_max_mb.value();
        self.m().saved_wasm_capi_thread_pool_size = V8_FLAGS.wasm_capi_thread_pool_size.value();
        self.m().saved_trace_wasm = V8_FLAGS.trace_wasm.value();
        // Flags for WASM SIMD256 revectorize

        self.m().saved_trace_wasm_revectorize = V8_FLAGS.trace_wasm_revectorize.value();
        self.m().saved_wasm_memory64_trap_handling = V8_FLAGS.wasm_memory64_trap_handling.value();
        self.m().saved_wasm_jitless_if_available_for_testing = V8_FLAGS.wasm_jitless_if_available_for_testing.value();
        self.m().saved_wasm_allow_mixed_eh_for_testing = V8_FLAGS.wasm_allow_mixed_eh_for_testing.value();
        self.m().saved_wasm_code_coverage = V8_FLAGS.wasm_code_coverage.value();
        self.m().saved_trace_wasm_compilation_hints = V8_FLAGS.trace_wasm_compilation_hints.value();
        self.m().saved_wasm_generate_compilation_hints = V8_FLAGS.wasm_generate_compilation_hints.value();
        self.m().saved_trace_wasm_generate_compilation_hints = V8_FLAGS.trace_wasm_generate_compilation_hints.value();
        self.m().saved_stress_sampling_allocation_profiler = V8_FLAGS.stress_sampling_allocation_profiler.value();
        // Garbage collections flags.
        self.m().saved_lazy_new_space_shrinking = V8_FLAGS.lazy_new_space_shrinking.value();
        self.m().saved_min_semi_space_size = V8_FLAGS.min_semi_space_size.value();
        self.m().saved_max_semi_space_size = V8_FLAGS.max_semi_space_size.value();
        self.m().saved_semi_space_growth_factor = V8_FLAGS.semi_space_growth_factor.value();
        self.m().saved_max_old_space_size = V8_FLAGS.max_old_space_size.value();
        self.m().saved_max_heap_size = V8_FLAGS.max_heap_size.value();
        self.m().saved_initial_heap_size = V8_FLAGS.initial_heap_size.value();
        self.m().saved_initial_old_space_size = V8_FLAGS.initial_old_space_size.value();
        self.m().saved_preconfigured_old_space_size = V8_FLAGS.preconfigured_old_space_size.value();
        self.m().saved_gc_global = V8_FLAGS.gc_global.value();
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        self.m().saved_random_gc_interval = V8_FLAGS.random_gc_interval.value();
        self.m().saved_gc_interval = V8_FLAGS.gc_interval.value();
        self.m().saved_cppgc_random_gc_interval = V8_FLAGS.cppgc_random_gc_interval.value();
        self.m().saved_dispatch_table_gc_interval = V8_FLAGS.dispatch_table_gc_interval.value();
        self.m().saved_retain_maps_for_n_gc = V8_FLAGS.retain_maps_for_n_gc.value();
        self.m().saved_trace_gc = V8_FLAGS.trace_gc.value();
        self.m().saved_trace_gc_nvp = V8_FLAGS.trace_gc_nvp.value();
        self.m().saved_trace_gc_ignore_scavenger = V8_FLAGS.trace_gc_ignore_scavenger.value();
        self.m().saved_trace_memory_reducer = V8_FLAGS.trace_memory_reducer.value();
        self.m().saved_trace_gc_verbose = V8_FLAGS.trace_gc_verbose.value();
        self.m().saved_trace_gc_freelists = V8_FLAGS.trace_gc_freelists.value();
        self.m().saved_trace_gc_freelists_verbose = V8_FLAGS.trace_gc_freelists_verbose.value();
        self.m().saved_trace_gc_heap_layout = V8_FLAGS.trace_gc_heap_layout.value();
        self.m().saved_trace_gc_heap_layout_ignore_minor_gc = V8_FLAGS.trace_gc_heap_layout_ignore_minor_gc.value();
        self.m().saved_trace_evacuation_candidates = V8_FLAGS.trace_evacuation_candidates.value();
        self.m().saved_trace_pending_allocations = V8_FLAGS.trace_pending_allocations.value();
        self.m().saved_trace_allocation_stack_interval = V8_FLAGS.trace_allocation_stack_interval.value();
        self.m().saved_trace_duplicate_threshold_kb = V8_FLAGS.trace_duplicate_threshold_kb.value();
        self.m().saved_trace_fragmentation = V8_FLAGS.trace_fragmentation.value();
        self.m().saved_trace_fragmentation_verbose = V8_FLAGS.trace_fragmentation_verbose.value();
        self.m().saved_minor_ms_trace_fragmentation = V8_FLAGS.minor_ms_trace_fragmentation.value();
        self.m().saved_trace_evacuation = V8_FLAGS.trace_evacuation.value();
        self.m().saved_trace_mutator_utilization = V8_FLAGS.trace_mutator_utilization.value();
        self.m().saved_incremental_marking = V8_FLAGS.incremental_marking.value();
        self.m().saved_incremental_marking_task = V8_FLAGS.incremental_marking_task.value();
        self.m().saved_incremental_marking_soft_trigger = V8_FLAGS.incremental_marking_soft_trigger.value();
        self.m().saved_incremental_marking_hard_trigger = V8_FLAGS.incremental_marking_hard_trigger.value();
        self.m().saved_incremental_marking_unified_schedule = V8_FLAGS.incremental_marking_unified_schedule.value();
        self.m().saved_trace_unmapper = V8_FLAGS.trace_unmapper.value();
        self.m().saved_parallel_scavenge = V8_FLAGS.parallel_scavenge.value();
        self.m().saved_minor_gc_task = V8_FLAGS.minor_gc_task.value();
        self.m().saved_minor_gc_task_trigger = V8_FLAGS.minor_gc_task_trigger.value();
        self.m().saved_minor_gc_task_with_lower_priority = V8_FLAGS.minor_gc_task_with_lower_priority.value();
        self.m().saved_trace_parallel_scavenge = V8_FLAGS.trace_parallel_scavenge.value();
        self.m().saved_cppgc_young_generation = V8_FLAGS.cppgc_young_generation.value();
        self.m().saved_optimize_gc_for_battery = V8_FLAGS.optimize_gc_for_battery.value();
        self.m().saved_concurrent_marking = V8_FLAGS.concurrent_marking.value();
        self.m().saved_concurrent_marking_max_worker_num = V8_FLAGS.concurrent_marking_max_worker_num.value();
        self.m().saved_concurrent_array_buffer_sweeping = V8_FLAGS.concurrent_array_buffer_sweeping.value();
        self.m().saved_stress_concurrent_allocation = V8_FLAGS.stress_concurrent_allocation.value();
        self.m().saved_parallel_marking = V8_FLAGS.parallel_marking.value();
        self.m().saved_ephemeron_fixpoint_iterations = V8_FLAGS.ephemeron_fixpoint_iterations.value();
        self.m().saved_trace_concurrent_marking = V8_FLAGS.trace_concurrent_marking.value();
        self.m().saved_concurrent_sweeping = V8_FLAGS.concurrent_sweeping.value();
        self.m().saved_parallel_compaction = V8_FLAGS.parallel_compaction.value();
        self.m().saved_parallel_pointer_update = V8_FLAGS.parallel_pointer_update.value();
        self.m().saved_parallel_gc_clearing = V8_FLAGS.parallel_gc_clearing.value();
        self.m().saved_detect_ineffective_gcs_near_heap_limit = V8_FLAGS.detect_ineffective_gcs_near_heap_limit.value();
        self.m().saved_enforce_global_heap_limit = V8_FLAGS.enforce_global_heap_limit.value();
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::MAX_BYTE_LENGTH.
        self.m().saved_maximum_global_heap_limit_factor = V8_FLAGS.maximum_global_heap_limit_factor.value();
        self.m().saved_ineffective_gc_size_threshold = V8_FLAGS.ineffective_gc_size_threshold.value();
        self.m().saved_ineffective_gc_mutator_utilization_threshold =
            V8_FLAGS.ineffective_gc_mutator_utilization_threshold.value();
        self.m().saved_trace_incremental_marking = V8_FLAGS.trace_incremental_marking.value();
        self.m().saved_print_gc_clearing_dependency_graph = V8_FLAGS.print_gc_clearing_dependency_graph.value();
        self.m().saved_trace_stress_marking = V8_FLAGS.trace_stress_marking.value();
        self.m().saved_trace_stress_scavenge = V8_FLAGS.trace_stress_scavenge.value();
        self.m().saved_track_gc_object_stats = V8_FLAGS.track_gc_object_stats.value();
        self.m().saved_trace_gc_object_stats = V8_FLAGS.trace_gc_object_stats.value();
        self.m().saved_trace_zone_stats = V8_FLAGS.trace_zone_stats.value();
        self.m().saved_zone_stats_tolerance = V8_FLAGS.zone_stats_tolerance.value();
        self.m().saved_trace_zone_type_stats = V8_FLAGS.trace_zone_type_stats.value();
        self.m().saved_gc_stats = V8_FLAGS.gc_stats.value();
        self.m().saved_trace_gc_object_stats_all_objects = V8_FLAGS.trace_gc_object_stats_all_objects.value();
        self.m().saved_track_detached_contexts = V8_FLAGS.track_detached_contexts.value();
        self.m().saved_trace_detached_contexts = V8_FLAGS.trace_detached_contexts.value();
        self.m().saved_safepoint_bump_qos_class = V8_FLAGS.safepoint_bump_qos_class.value();
        self.m().saved_freeze_forces_marking_finalization = V8_FLAGS.freeze_forces_marking_finalization.value();
        self.m().saved_move_object_start = V8_FLAGS.move_object_start.value();
        self.m().saved_memory_reducer = V8_FLAGS.memory_reducer.value();
        self.m().saved_memory_reducer_for_small_heaps = V8_FLAGS.memory_reducer_for_small_heaps.value();
        self.m().saved_memory_reducer_gc_count = V8_FLAGS.memory_reducer_gc_count.value();
        self.m().saved_memory_reducer_delay_ms = V8_FLAGS.memory_reducer_delay_ms.value();
        self.m().saved_gc_memory_reducer_start_delay_ms = V8_FLAGS.gc_memory_reducer_start_delay_ms.value();
        self.m().saved_memory_reducer_limit_based = V8_FLAGS.memory_reducer_limit_based.value();
        self.m().saved_external_memory_max_growing_factor = V8_FLAGS.external_memory_max_growing_factor.value();
        self.m().saved_external_memory_max_reasonable_size = V8_FLAGS.external_memory_max_reasonable_size.value();
        self.m().saved_sqrt_allocation_limits = V8_FLAGS.sqrt_allocation_limits.value();
        self.m().saved_sqrt_allocation_limits_factor = V8_FLAGS.sqrt_allocation_limits_factor.value();
        self.m().saved_sqrt_allocation_limits_slow_factor = V8_FLAGS.sqrt_allocation_limits_slow_factor.value();
        self.m().saved_sqrt_allocation_limits_minimal_factor = V8_FLAGS.sqrt_allocation_limits_minimal_factor.value();
        self.m().saved_sqrt_allocation_limits_min_growing_factor =
            V8_FLAGS.sqrt_allocation_limits_min_growing_factor.value();
        self.m().saved_sqrt_allocation_limits_max_growing_factor =
            V8_FLAGS.sqrt_allocation_limits_max_growing_factor.value();
        self.m().saved_gc_speed_uses_counters = V8_FLAGS.gc_speed_uses_counters.value();
        self.m().saved_heap_growing_percent = V8_FLAGS.heap_growing_percent.value();
        self.m().saved_v8_os_page_size = V8_FLAGS.v8_os_page_size.value();
        self.m().saved_allocation_buffer_parking = V8_FLAGS.allocation_buffer_parking.value();
        self.m().saved_compact = V8_FLAGS.compact.value();
        self.m().saved_compact_code_space = V8_FLAGS.compact_code_space.value();
        self.m().saved_compact_on_every_full_gc = V8_FLAGS.compact_on_every_full_gc.value();
        self.m().saved_compaction_on_regular_gcs = V8_FLAGS.compaction_on_regular_gcs.value();
        self.m().saved_compact_with_stack = V8_FLAGS.compact_with_stack.value();
        self.m().saved_compaction_max_evacuated_bytes_mb = V8_FLAGS.compaction_max_evacuated_bytes_mb.value();
        self.m().saved_compaction_max_evacuated_bytes_mb_for_reduce_memory =
            V8_FLAGS.compaction_max_evacuated_bytes_mb_for_reduce_memory.value();
        self.m().saved_compaction_max_evacuated_bytes_mb_for_optimize_memory =
            V8_FLAGS.compaction_max_evacuated_bytes_mb_for_optimize_memory.value();
        self.m().saved_compaction_target_fragmentation_percent_for_reduce_memory =
            V8_FLAGS.compaction_target_fragmentation_percent_for_reduce_memory.value();
        self.m().saved_compaction_target_fragmentation_percent_for_optimize_memory =
            V8_FLAGS.compaction_target_fragmentation_percent_for_optimize_memory.value();
        self.m().saved_shortcut_strings_with_stack = V8_FLAGS.shortcut_strings_with_stack.value();
        self.m().saved_stress_compaction = V8_FLAGS.stress_compaction.value();
        self.m().saved_resize_large_object = V8_FLAGS.resize_large_object.value();
        self.m().saved_stress_compaction_random = V8_FLAGS.stress_compaction_random.value();
        self.m().saved_stress_descriptor_array_trimming = V8_FLAGS.stress_descriptor_array_trimming.value();
        self.m().saved_flush_baseline_code = V8_FLAGS.flush_baseline_code.value();
        self.m().saved_flush_bytecode = V8_FLAGS.flush_bytecode.value();
        self.m().saved_bytecode_old_time = V8_FLAGS.bytecode_old_time.value();
        self.m().saved_stress_flush_code = V8_FLAGS.stress_flush_code.value();
        self.m().saved_trace_flush_code = V8_FLAGS.trace_flush_code.value();
        self.m().saved_use_marking_progress_bar = V8_FLAGS.use_marking_progress_bar.value();
        self.m().saved_fixed_margin_for_input_handling = V8_FLAGS.fixed_margin_for_input_handling.value();
        self.m().saved_optimize_for_input_handling = V8_FLAGS.optimize_for_input_handling.value();
        self.m().saved_stress_per_context_marking_worklist = V8_FLAGS.stress_per_context_marking_worklist.value();
        self.m().saved_stress_incremental_marking = V8_FLAGS.stress_incremental_marking.value();
        self.m().saved_memory_pool = V8_FLAGS.memory_pool.value();
        self.m().saved_memory_pool_share_memory_on_teardown = V8_FLAGS.memory_pool_share_memory_on_teardown.value();
        self.m().saved_memory_pool_release_on_malloc_failures = V8_FLAGS.memory_pool_release_on_malloc_failures.value();
        self.m().saved_memory_pool_timeout = V8_FLAGS.memory_pool_timeout.value();
        self.m().saved_large_page_pool = V8_FLAGS.large_page_pool.value();
        self.m().saved_max_large_page_pool_size = V8_FLAGS.max_large_page_pool_size.value();
        self.m().saved_max_zone_pool_size = V8_FLAGS.max_zone_pool_size.value();
        self.m().saved_managed_zone_memory = V8_FLAGS.managed_zone_memory.value();
        self.m().saved_managed_zone_memory_for_isolate_independent_memory =
            V8_FLAGS.managed_zone_memory_for_isolate_independent_memory.value();
        self.m().saved_prepare_pages = V8_FLAGS.prepare_pages.value();
        self.m().saved_fuzzer_gc_analysis = V8_FLAGS.fuzzer_gc_analysis.value();
        self.m().saved_stress_marking = V8_FLAGS.stress_marking.value();
        self.m().saved_stress_scavenge = V8_FLAGS.stress_scavenge.value();
        self.m().saved_reclaim_unmodified_wrappers = V8_FLAGS.reclaim_unmodified_wrappers.value();
        self.m().saved_parallel_reclaim_unmodified_wrappers = V8_FLAGS.parallel_reclaim_unmodified_wrappers.value();
        self.m().saved_concurrent_marking_high_priority_threads =
            V8_FLAGS.concurrent_marking_high_priority_threads.value();
        self.m().saved_disable_abortjs = V8_FLAGS.disable_abortjs.value();
        self.m().saved_randomize_all_allocations = V8_FLAGS.randomize_all_allocations.value();
        self.m().saved_manual_evacuation_candidates_selection = V8_FLAGS.manual_evacuation_candidates_selection.value();
        self.m().saved_clear_free_memory = V8_FLAGS.clear_free_memory.value();
        self.m().saved_idle_gc_on_context_disposal = V8_FLAGS.idle_gc_on_context_disposal.value();
        self.m().saved_trace_context_disposal = V8_FLAGS.trace_context_disposal.value();
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        self.m().saved_cppheap_incremental_marking = V8_FLAGS.cppheap_incremental_marking.value();
        self.m().saved_cppheap_concurrent_marking = V8_FLAGS.cppheap_concurrent_marking.value();
        self.m().saved_memory_balancer = V8_FLAGS.memory_balancer.value();
        self.m().saved_memory_balancer_c_value = V8_FLAGS.memory_balancer_c_value.value();
        self.m().saved_trace_memory_balancer = V8_FLAGS.trace_memory_balancer.value();
        self.m().saved_enable_sse3 = V8_FLAGS.enable_sse3.value();
        self.m().saved_enable_ssse3 = V8_FLAGS.enable_ssse3.value();
        self.m().saved_enable_sse4_1 = V8_FLAGS.enable_sse4_1.value();
        self.m().saved_enable_sse4_2 = V8_FLAGS.enable_sse4_2.value();
        self.m().saved_enable_sahf = V8_FLAGS.enable_sahf.value();
        self.m().saved_enable_avx = V8_FLAGS.enable_avx.value();
        self.m().saved_enable_avx2 = V8_FLAGS.enable_avx2.value();
        self.m().saved_enable_avx_vnni = V8_FLAGS.enable_avx_vnni.value();
        self.m().saved_enable_avx_vnni_int8 = V8_FLAGS.enable_avx_vnni_int8.value();
        self.m().saved_enable_fma3 = V8_FLAGS.enable_fma3.value();
        self.m().saved_enable_f16c = V8_FLAGS.enable_f16c.value();
        self.m().saved_enable_bmi1 = V8_FLAGS.enable_bmi1.value();
        self.m().saved_enable_bmi2 = V8_FLAGS.enable_bmi2.value();
        self.m().saved_enable_lzcnt = V8_FLAGS.enable_lzcnt.value();
        self.m().saved_enable_popcnt = V8_FLAGS.enable_popcnt.value();
        self.m().saved_arm_arch = V8_FLAGS.arm_arch.value();
        self.m().saved_force_long_branches = V8_FLAGS.force_long_branches.value();
        self.m().saved_mcpu = V8_FLAGS.mcpu.value();
        self.m().saved_partial_constant_pool = V8_FLAGS.partial_constant_pool.value();
        self.m().saved_sim_arm64_optional_features = V8_FLAGS.sim_arm64_optional_features.value();
        self.m().saved_sim_arm64_tbi = V8_FLAGS.sim_arm64_tbi.value();
        self.m().saved_intel_jcc_erratum_mitigation = V8_FLAGS.intel_jcc_erratum_mitigation.value();
        // Controlling source positions for Torque/CSA code.
        self.m().saved_enable_source_at_csa_bind = V8_FLAGS.enable_source_at_csa_bind.value();
        // Deprecated ARM flags (replaced by arm_arch).
        self.m().saved_enable_armv7 = V8_FLAGS.enable_armv7.value();
        self.m().saved_enable_vfp3 = V8_FLAGS.enable_vfp3.value();
        self.m().saved_enable_32dregs = V8_FLAGS.enable_32dregs.value();
        self.m().saved_enable_neon = V8_FLAGS.enable_neon.value();
        self.m().saved_enable_sudiv = V8_FLAGS.enable_sudiv.value();
        self.m().saved_enable_armv8 = V8_FLAGS.enable_armv8.value();
        // regexp-macro-assembler-*.cc
        self.m().saved_enable_regexp_unaligned_accesses = V8_FLAGS.enable_regexp_unaligned_accesses.value();
        // api.cc
        self.m().saved_script_streaming = V8_FLAGS.script_streaming.value();
        self.m().saved_stress_background_compile = V8_FLAGS.stress_background_compile.value();
        self.m().saved_concurrent_cache_deserialization = V8_FLAGS.concurrent_cache_deserialization.value();
        self.m().saved_merge_background_deserialized_script_with_compilation_cache =
            V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.value();
        self.m().saved_verify_code_merge = V8_FLAGS.verify_code_merge.value();
        // bootstrapper.cc
        self.m().saved_expose_gc = V8_FLAGS.expose_gc.value();
        self.m().saved_expose_gc_as = V8_FLAGS.expose_gc_as.value();
        self.m().saved_expose_externalize_string = V8_FLAGS.expose_externalize_string.value();
        self.m().saved_expose_statistics = V8_FLAGS.expose_statistics.value();
        self.m().saved_expose_trigger_failure = V8_FLAGS.expose_trigger_failure.value();
        self.m().saved_stack_trace_limit = V8_FLAGS.stack_trace_limit.value();
        self.m().saved_builtins_in_stack_traces = V8_FLAGS.builtins_in_stack_traces.value();
        self.m().saved_experimental_stack_trace_frames = V8_FLAGS.experimental_stack_trace_frames.value();
        self.m().saved_disallow_code_generation_from_strings = V8_FLAGS.disallow_code_generation_from_strings.value();
        self.m().saved_expose_async_hooks = V8_FLAGS.expose_async_hooks.value();
        self.m().saved_expose_cputracemark_as = V8_FLAGS.expose_cputracemark_as.value();
        self.m().saved_experimental_report_exceptions_from_callbacks =
            V8_FLAGS.experimental_report_exceptions_from_callbacks.value();
        // builtins.cc
        self.m().saved_allow_unsafe_function_constructor = V8_FLAGS.allow_unsafe_function_constructor.value();
        self.m().saved_force_slow_path = V8_FLAGS.force_slow_path.value();
        self.m().saved_test_small_max_function_context_stub_size =
            V8_FLAGS.test_small_max_function_context_stub_size.value();
        self.m().saved_fast_api_indexof = V8_FLAGS.fast_api_indexof.value();
        self.m().saved_fast_api_iterable_to_list = V8_FLAGS.fast_api_iterable_to_list.value();
        self.m().saved_inline_new = V8_FLAGS.inline_new.value();
        // bytecode-generator.cc
        self.m().saved_switch_table_spread_threshold = V8_FLAGS.switch_table_spread_threshold.value();
        self.m().saved_switch_table_min_cases = V8_FLAGS.switch_table_min_cases.value();
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        self.m().saved_stress_lazy_compilation = V8_FLAGS.stress_lazy_compilation.value();
        // codegen-ia32.cc / codegen-arm.cc
        self.m().saved_trace = V8_FLAGS.trace.value();
        // codegen.cc
        self.m().saved_lazy = V8_FLAGS.lazy.value();
        self.m().saved_lazy_eval = V8_FLAGS.lazy_eval.value();
        self.m().saved_lazy_streaming = V8_FLAGS.lazy_streaming.value();
        self.m().saved_max_lazy = V8_FLAGS.max_lazy.value();
        self.m().saved_compile_hints_magic = V8_FLAGS.compile_hints_magic.value();
        self.m().saved_trace_opt = V8_FLAGS.trace_opt.value();
        self.m().saved_trace_opt_status = V8_FLAGS.trace_opt_status.value();
        self.m().saved_trace_opt_verbose = V8_FLAGS.trace_opt_verbose.value();
        self.m().saved_trace_opt_stats = V8_FLAGS.trace_opt_stats.value();
        self.m().saved_trace_deopt = V8_FLAGS.trace_deopt.value();
        self.m().saved_log_deopt = V8_FLAGS.log_deopt.value();
        self.m().saved_trace_deopt_verbose = V8_FLAGS.trace_deopt_verbose.value();
        self.m().saved_trace_file_names = V8_FLAGS.trace_file_names.value();
        self.m().saved_always_osr = V8_FLAGS.always_osr.value();
        self.m().saved_trace_serializer = V8_FLAGS.trace_serializer.value();
        // Dumpling flags end.
        // compilation-cache.cc
        self.m().saved_compilation_cache = V8_FLAGS.compilation_cache.value();
        self.m().saved_cache_prototype_transitions = V8_FLAGS.cache_prototype_transitions.value();
        // lazy-compile-dispatcher.cc
        self.m().saved_lazy_compile_dispatcher = V8_FLAGS.lazy_compile_dispatcher.value();
        self.m().saved_lazy_compile_dispatcher_max_threads = V8_FLAGS.lazy_compile_dispatcher_max_threads.value();
        self.m().saved_trace_compiler_dispatcher = V8_FLAGS.trace_compiler_dispatcher.value();
        self.m().saved_parallel_compile_tasks_for_eager_toplevel =
            V8_FLAGS.parallel_compile_tasks_for_eager_toplevel.value();
        self.m().saved_parallel_compile_tasks_for_lazy = V8_FLAGS.parallel_compile_tasks_for_lazy.value();
        // cpu-profiler.cc
        self.m().saved_cpu_profiler_sampling_interval = V8_FLAGS.cpu_profiler_sampling_interval.value();
        // debugger
        self.m().saved_simulator_debugger = V8_FLAGS.simulator_debugger.value();
        self.m().saved_trace_side_effect_free_debug_evaluate = V8_FLAGS.trace_side_effect_free_debug_evaluate.value();
        self.m().saved_hard_abort = V8_FLAGS.hard_abort.value();
        // disassembler
        self.m().saved_log_colour = V8_FLAGS.log_colour.value();
        // inspector
        self.m().saved_expose_inspector_scripts = V8_FLAGS.expose_inspector_scripts.value();
        // execution.cc
        //
        // Note: the value of this flag may not match what is actually available. In
        // particular, on MacOS, so-called "secondary threads" only get 512kB by
        // default - and this is smaller than V8_DEFAULT_STACK_SIZE_KB. See e.g.
        // Blink's V8Initializer::InitializeWorker function for a place where custom
        // thread stack sizes are configured.
        //
        // In other words, be careful about using this process-wide flag.
        self.m().saved_stack_size = V8_FLAGS.stack_size.value();
        // frames.cc
        self.m().saved_max_stack_trace_source_length = V8_FLAGS.max_stack_trace_source_length.value();
        // execution.cc, messages.cc
        self.m().saved_clear_exceptions_on_js_entry = V8_FLAGS.clear_exceptions_on_js_entry.value();
        self.m().saved_use_original_message_for_stack_trace = V8_FLAGS.use_original_message_for_stack_trace.value();
        // counters.cc
        self.m().saved_histogram_interval = V8_FLAGS.histogram_interval.value();
        // heap-snapshot-generator.cc
        self.m().saved_heap_profiler_trace_objects = V8_FLAGS.heap_profiler_trace_objects.value();
        self.m().saved_heap_profiler_use_embedder_graph = V8_FLAGS.heap_profiler_use_embedder_graph.value();
        self.m().saved_heap_snapshot_on_oom = V8_FLAGS.heap_snapshot_on_oom.value();
        self.m().saved_heap_snapshot_path = V8_FLAGS.heap_snapshot_path.value();
        self.m().saved_heap_snapshot_on_gc = V8_FLAGS.heap_snapshot_on_gc.value();
        self.m().saved_heap_snapshot_string_limit = V8_FLAGS.heap_snapshot_string_limit.value();
        self.m().saved_profile_heap_snapshot = V8_FLAGS.profile_heap_snapshot.value();
        // sampling-heap-profiler.cc
        self.m().saved_sampling_heap_profiler_suppress_randomness =
            V8_FLAGS.sampling_heap_profiler_suppress_randomness.value();
        // ic.cc
        self.m().saved_log_ic = V8_FLAGS.log_ic.value();
        self.m().saved_max_valid_polymorphic_map_count = V8_FLAGS.max_valid_polymorphic_map_count.value();
        self.m().saved_clone_object_sidestep_transitions = V8_FLAGS.clone_object_sidestep_transitions.value();
        // map-inl.h
        self.m().saved_fast_properties_soft_limit = V8_FLAGS.fast_properties_soft_limit.value();
        self.m().saved_native_code_counters = V8_FLAGS.native_code_counters.value();
        self.m().saved_super_ic = V8_FLAGS.super_ic.value();
        self.m().saved_mega_dom_ic = V8_FLAGS.mega_dom_ic.value();
        self.m().saved_homomorphic_ic_count = V8_FLAGS.homomorphic_ic_count.value();
        // objects.cc
        self.m().saved_trace_prototype_users = V8_FLAGS.trace_prototype_users.value();
        self.m().saved_trace_for_in_enumerate = V8_FLAGS.trace_for_in_enumerate.value();
        self.m().saved_log_maps = V8_FLAGS.log_maps.value();
        self.m().saved_log_maps_details = V8_FLAGS.log_maps_details.value();
        // parser.cc
        self.m().saved_allow_natives_syntax = V8_FLAGS.allow_natives_syntax.value();
        self.m().saved_allow_natives_for_differential_fuzzing = V8_FLAGS.allow_natives_for_differential_fuzzing.value();
        self.m().saved_parse_only = V8_FLAGS.parse_only.value();
        self.m().saved_parallel_preparse = V8_FLAGS.parallel_preparse.value();
        self.m().saved_parallel_preparse_min_size = V8_FLAGS.parallel_preparse_min_size.value();
        self.m().saved_stress_parallel_preparse = V8_FLAGS.stress_parallel_preparse.value();
        // isolate.cc
        self.m().saved_async_stack_traces = V8_FLAGS.async_stack_traces.value();
        self.m().saved_stack_trace_on_illegal = V8_FLAGS.stack_trace_on_illegal.value();
        self.m().saved_abort_on_uncaught_exception = V8_FLAGS.abort_on_uncaught_exception.value();
        self.m().saved_correctness_fuzzer_suppressions = V8_FLAGS.correctness_fuzzer_suppressions.value();
        self.m().saved_correctness_fuzzer_cross_arch_suppressions =
            V8_FLAGS.correctness_fuzzer_cross_arch_suppressions.value();
        self.m().saved_rehash_snapshot = V8_FLAGS.rehash_snapshot.value();
        self.m().saved_hash_seed = V8_FLAGS.hash_seed.value();
        self.m().saved_random_seed = V8_FLAGS.random_seed.value();
        self.m().saved_fuzzer_random_seed = V8_FLAGS.fuzzer_random_seed.value();
        self.m().saved_hashes_collide = V8_FLAGS.hashes_collide.value();
        self.m().saved_trace_rail = V8_FLAGS.trace_rail.value();
        self.m().saved_print_all_exceptions = V8_FLAGS.print_all_exceptions.value();
        self.m().saved_adjust_os_scheduling_parameters = V8_FLAGS.adjust_os_scheduling_parameters.value();
        self.m().saved_experimental_flush_embedded_blob_icache =
            V8_FLAGS.experimental_flush_embedded_blob_icache.value();
        // Flags for short builtin calls feature

        self.m().saved_short_builtin_calls = V8_FLAGS.short_builtin_calls.value();
        self.m().saved_trace_code_range_allocation = V8_FLAGS.trace_code_range_allocation.value();
        self.m().saved_better_code_range_allocation = V8_FLAGS.better_code_range_allocation.value();
        self.m().saved_abort_on_far_code_range = V8_FLAGS.abort_on_far_code_range.value();
        // runtime.cc
        self.m().saved_runtime_call_stats = V8_FLAGS.runtime_call_stats.value();
        self.m().saved_rcs = V8_FLAGS.rcs.value();
        self.m().saved_rcs_cpu_time = V8_FLAGS.rcs_cpu_time.value();
        // snapshot-common.cc
        self.m().saved_verify_snapshot_checksum = V8_FLAGS.verify_snapshot_checksum.value();
        self.m().saved_profile_deserialization = V8_FLAGS.profile_deserialization.value();
        self.m().saved_trace_deserialization = V8_FLAGS.trace_deserialization.value();
        self.m().saved_serialization_statistics = V8_FLAGS.serialization_statistics.value();
        // Regexp
        self.m().saved_regexp_optimization = V8_FLAGS.regexp_optimization.value();
        self.m().saved_regexp_atomic_loop = V8_FLAGS.regexp_atomic_loop.value();
        self.m().saved_regexp_unroll = V8_FLAGS.regexp_unroll.value();
        self.m().saved_regexp_masked_dispatch = V8_FLAGS.regexp_masked_dispatch.value();
        self.m().saved_regexp_quick_check = V8_FLAGS.regexp_quick_check.value();
        self.m().saved_regexp_interpret_all = V8_FLAGS.regexp_interpret_all.value();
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
        self.m().saved_regexp_tier_up = V8_FLAGS.regexp_tier_up.value();
        self.m().saved_regexp_tier_up_ticks = V8_FLAGS.regexp_tier_up_ticks.value();
        self.m().saved_regexp_jit_all = V8_FLAGS.regexp_jit_all.value();
        // clang-format on
        // Plain patterns begin with a search in the runtime, and get native code once
        // that has taken about as long as compiling them, which is 3 to 10 us. This
        // needs a processor with vectors that irregexp's search can use.
        self.m().saved_regexp_tier_up_atoms = V8_FLAGS.regexp_tier_up_atoms.value();
        self.m().saved_regexp_tier_up_atoms_ticks = V8_FLAGS.regexp_tier_up_atoms_ticks.value();
        self.m().saved_regexp_peephole_optimization = V8_FLAGS.regexp_peephole_optimization.value();
        self.m().saved_regexp_results_cache = V8_FLAGS.regexp_results_cache.value();
        self.m().saved_regexp_assemble_from_bytecode = V8_FLAGS.regexp_assemble_from_bytecode.value();
        self.m().saved_regexp_simd_in_rc = V8_FLAGS.regexp_simd_in_rc.value();
        self.m().saved_enable_experimental_regexp_engine = V8_FLAGS.enable_experimental_regexp_engine.value();
        self.m().saved_default_to_experimental_regexp_engine = V8_FLAGS.default_to_experimental_regexp_engine.value();
        self.m().saved_experimental_regexp_engine_capture_group_opt =
            V8_FLAGS.experimental_regexp_engine_capture_group_opt.value();
        self.m().saved_experimental_regexp_engine_capture_group_opt_max_memory_usage =
            V8_FLAGS.experimental_regexp_engine_capture_group_opt_max_memory_usage.value();
        self.m().saved_trace_experimental_regexp_engine = V8_FLAGS.trace_experimental_regexp_engine.value();
        self.m().saved_enable_experimental_regexp_engine_on_excessive_backtracks =
            V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.value();
        self.m().saved_regexp_backtracks_before_fallback = V8_FLAGS.regexp_backtracks_before_fallback.value();
        self.m().saved_regexp_simd = V8_FLAGS.regexp_simd.value();
        self.m().saved_trace_read_only_promotion = V8_FLAGS.trace_read_only_promotion.value();
        self.m().saved_trace_read_only_promotion_verbose = V8_FLAGS.trace_read_only_promotion_verbose.value();
        // Testing flags for flag-definitions-unittest.cc
        self.m().saved_testing_bool_flag = V8_FLAGS.testing_bool_flag.value();
        self.m().saved_testing_maybe_bool_flag = V8_FLAGS.testing_maybe_bool_flag.value();
        self.m().saved_testing_int_flag = V8_FLAGS.testing_int_flag.value();
        self.m().saved_testing_float_flag = V8_FLAGS.testing_float_flag.value();
        self.m().saved_testing_string_flag = V8_FLAGS.testing_string_flag.value();
        self.m().saved_testing_prng_seed = V8_FLAGS.testing_prng_seed.value();
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        self.m().saved_testing_bool_flag_a = V8_FLAGS.testing_bool_flag_a.value();
        self.m().saved_testing_bool_flag_b = V8_FLAGS.testing_bool_flag_b.value();
        self.m().saved_testing_bool_flag_c = V8_FLAGS.testing_bool_flag_c.value();
        self.m().saved_strict_termination_checks = V8_FLAGS.strict_termination_checks.value();
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        self.m().saved_fuzzing = V8_FLAGS.fuzzing.value();
        self.m().saved_hole_fuzzing = V8_FLAGS.hole_fuzzing.value();
        self.m().saved_sandbox_testing = V8_FLAGS.sandbox_testing.value();
        self.m().saved_validate_generated_code_include_code = V8_FLAGS.validate_generated_code_include_code.value();
        self.m().saved_validate_generated_code_non_fatal = V8_FLAGS.validate_generated_code_non_fatal.value();
        self.m().saved_sandbox_trap_fuzzing = V8_FLAGS.sandbox_trap_fuzzing.value();
        self.m().saved_verify_bytecode_light = V8_FLAGS.verify_bytecode_light.value();
        self.m().saved_verify_bytecode_full = V8_FLAGS.verify_bytecode_full.value();
        self.m().saved_sandbox_prohibit_insecure_mode = V8_FLAGS.sandbox_prohibit_insecure_mode.value();
        self.m().saved_freeze_flags_after_init = V8_FLAGS.freeze_flags_after_init.value();
        // mksnapshot.cc
        self.m().saved_embedded_src = V8_FLAGS.embedded_src.value();
        self.m().saved_embedded_variant = V8_FLAGS.embedded_variant.value();
        self.m().saved_startup_src = V8_FLAGS.startup_src.value();
        self.m().saved_startup_blob = V8_FLAGS.startup_blob.value();
        self.m().saved_target_arch = V8_FLAGS.target_arch.value();
        self.m().saved_target_os = V8_FLAGS.target_os.value();
        self.m().saved_target_is_simulator = V8_FLAGS.target_is_simulator.value();
        self.m().saved_turbo_profiling_input = V8_FLAGS.turbo_profiling_input.value();
        self.m().saved_turbo_log_builtins_count_input = V8_FLAGS.turbo_log_builtins_count_input.value();
        // On some platforms, the .text section only has execute permissions.
        self.m().saved_text_is_readable = V8_FLAGS.text_is_readable.value();
        //
        // Minor mark sweep collector flags.
        //
        self.m().saved_trace_minor_ms_parallel_marking = V8_FLAGS.trace_minor_ms_parallel_marking.value();
        self.m().saved_minor_ms = V8_FLAGS.minor_ms.value();
        self.m().saved_concurrent_minor_ms_marking = V8_FLAGS.concurrent_minor_ms_marking.value();
        self.m().saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb =
            V8_FLAGS.minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value();
        self.m().saved_minor_ms_concurrent_marking_trigger = V8_FLAGS.minor_ms_concurrent_marking_trigger.value();
        self.m().saved_minor_ms_min_lab_size_kb = V8_FLAGS.minor_ms_min_lab_size_kb.value();
        self.m().saved_handle_weak_ref_weakly_in_minor_gc = V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.value();
        //
        // Dev shell flags
        //

        self.m().saved_help = V8_FLAGS.help.value();
        self.m().saved_print_flag_values = V8_FLAGS.print_flag_values.value();
        self.m().saved_print_feature_flags_json = V8_FLAGS.print_feature_flags_json.value();
        // Slow histograms are also enabled via --dump-counters in d8.
        self.m().saved_slow_histograms = V8_FLAGS.slow_histograms.value();
        self.m().saved_use_external_strings = V8_FLAGS.use_external_strings.value();
        self.m().saved_map_counters = V8_FLAGS.map_counters.value();
        self.m().saved_mock_arraybuffer_allocator = V8_FLAGS.mock_arraybuffer_allocator.value();
        self.m().saved_mock_arraybuffer_allocator_limit = V8_FLAGS.mock_arraybuffer_allocator_limit.value();
        self.m().saved_multi_mapped_mock_allocator = V8_FLAGS.multi_mapped_mock_allocator.value();
        //
        // Logging and profiling flags
        //
        // Logging flag dependencies are also set separately in
        // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
        // list in v8.cc to properly set v8_flags.log and automatically enable it with
        // --log-all.

        // log.cc
        self.m().saved_logfile = V8_FLAGS.logfile.value();
        self.m().saved_logfile_per_isolate = V8_FLAGS.logfile_per_isolate.value();
        self.m().saved_log = V8_FLAGS.log.value();
        self.m().saved_log_all = V8_FLAGS.log_all.value();
        self.m().saved_log_internal_timer_events = V8_FLAGS.log_internal_timer_events.value();
        self.m().saved_log_timer_events = V8_FLAGS.log_timer_events.value();
        self.m().saved_log_source_code = V8_FLAGS.log_source_code.value();
        self.m().saved_log_source_position = V8_FLAGS.log_source_position.value();
        self.m().saved_log_code = V8_FLAGS.log_code.value();
        self.m().saved_log_feedback_vector = V8_FLAGS.log_feedback_vector.value();
        self.m().saved_log_code_disassemble = V8_FLAGS.log_code_disassemble.value();
        self.m().saved_log_function_events = V8_FLAGS.log_function_events.value();
        self.m().saved_detailed_line_info = V8_FLAGS.detailed_line_info.value();
        self.m().saved_prof_include_idle = V8_FLAGS.prof_include_idle.value();
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        self.m().saved_prof_sampling_interval = V8_FLAGS.prof_sampling_interval.value();
        self.m().saved_prof_cpp = V8_FLAGS.prof_cpp.value();
        self.m().saved_prof_browser_mode = V8_FLAGS.prof_browser_mode.value();
        self.m().saved_prof = V8_FLAGS.prof.value();
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        self.m().saved_ll_prof = V8_FLAGS.ll_prof.value();
        self.m().saved_perf_basic_prof = V8_FLAGS.perf_basic_prof.value();
        self.m().saved_perf_basic_prof_path = V8_FLAGS.perf_basic_prof_path.value();
        self.m().saved_perf_basic_prof_only_functions = V8_FLAGS.perf_basic_prof_only_functions.value();
        self.m().saved_perf_prof = V8_FLAGS.perf_prof.value();
        self.m().saved_perf_prof_path = V8_FLAGS.perf_prof_path.value();
        self.m().saved_perf_prof_annotate_wasm = V8_FLAGS.perf_prof_annotate_wasm.value();
        self.m().saved_perf_prof_delete_file = V8_FLAGS.perf_prof_delete_file.value();
        self.m().saved_perf_prof_unwinding_info = V8_FLAGS.perf_prof_unwinding_info.value();
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        self.m().saved_gc_fake_mmap = V8_FLAGS.gc_fake_mmap.value();
        self.m().saved_redirect_code_traces = V8_FLAGS.redirect_code_traces.value();
        self.m().saved_redirect_code_traces_to = V8_FLAGS.redirect_code_traces_to.value();
        self.m().saved_print_opt_source = V8_FLAGS.print_opt_source.value();
        self.m().saved_vtune_prof_annotate_wasm = V8_FLAGS.vtune_prof_annotate_wasm.value();
        self.m().saved_win64_unwinding_info = V8_FLAGS.win64_unwinding_info.value();
        self.m().saved_interpreted_frames_native_stack = V8_FLAGS.interpreted_frames_native_stack.value();
        self.m().saved_print_builtin_size = V8_FLAGS.print_builtin_size.value();
        //
        // Predictable mode related flags.
        //

        self.m().saved_predictable = V8_FLAGS.predictable.value();
        self.m().saved_predictable_gc_schedule = V8_FLAGS.predictable_gc_schedule.value();
        //
        // Threading related flags.
        //

        self.m().saved_single_threaded = V8_FLAGS.single_threaded.value();
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        self.m().saved_single_threaded_gc = V8_FLAGS.single_threaded_gc.value();
        self.m().saved_single_threaded_gc_in_background = V8_FLAGS.single_threaded_gc_in_background.value();
        self.m().saved_parallel_pause_for_gc_in_background = V8_FLAGS.parallel_pause_for_gc_in_background.value();
        self.m().saved_incremental_marking_for_gc_in_background =
            V8_FLAGS.incremental_marking_for_gc_in_background.value();
        self.m().saved_shared_heap = V8_FLAGS.shared_heap.value();
        self.m().saved_empty_shared_heap = V8_FLAGS.empty_shared_heap.value();
        self.m().saved_proto_assign_seq_opt = V8_FLAGS.proto_assign_seq_opt.value();
        self.m().saved_proto_assign_seq_opt_count = V8_FLAGS.proto_assign_seq_opt_count.value();
        self.m().saved_proto_assign_seq_lazy_func_opt = V8_FLAGS.proto_assign_seq_lazy_func_opt.value();
        self.m().saved_private_field_bytecodes = V8_FLAGS.private_field_bytecodes.value();
        self.m().saved_track_array_buffer_views = V8_FLAGS.track_array_buffer_views.value();
        self.m().saved_superspreading = V8_FLAGS.superspreading.value();
        self.m().saved_fast_proxy_ic = V8_FLAGS.fast_proxy_ic.value();
        self.m().saved_is_standalone_d8_shell = V8_FLAGS.is_standalone_d8_shell.value();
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
        self.m().saved_run_as_security_poc = V8_FLAGS.run_as_security_poc.value();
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
        self.m().saved_run_as_sandbox_security_poc = V8_FLAGS.run_as_sandbox_security_poc.value();
    }

    pub unsafe fn destroy(&self) {
        let all_flags = flags();
        // DCHECK_EQ(saved_flags.size(), all_flags.size());
        for i in 0..all_flags.size() {
            all_flags.index(i).release_dynamic_allocations();
            *all_flags.index(i).m() = *self.saved_flags.index_mut(i);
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
        if self.saved_experimental != V8_FLAGS.experimental.value() {
            V8_FLAGS.experimental.overwrite(self.saved_experimental);
        }
        if self.saved_array_destructure_bytecode != V8_FLAGS.array_destructure_bytecode.value() {
            V8_FLAGS.array_destructure_bytecode.overwrite(self.saved_array_destructure_bytecode);
        }
        // Test-only and unsafe flags: Flags that expose unsafe and/or unsupported
        // configurations. Defining a flag with DEFINE_UNSAFE_FLAG or marking an
        // existing flag with DISALLOW_UNSAFE_FLAG / DISALLOW_UNSAFE_FLAG_IF will:
        // 1. Imply --test-only-unsafe when the flag is set to an unsafe value (which
        //    causes d8 to print a warning).
        // 2. Prohibit/reset the flag when --disallow-unsafe-flags is set.
        if self.saved_test_only_unsafe != V8_FLAGS.test_only_unsafe.value() {
            V8_FLAGS.test_only_unsafe.overwrite(self.saved_test_only_unsafe);
        }
        if self.saved_disallow_unsafe_flags != V8_FLAGS.disallow_unsafe_flags.value() {
            V8_FLAGS.disallow_unsafe_flags.overwrite(self.saved_disallow_unsafe_flags);
        }
        // Developer features: These flags expose features that are only meant to be
        // used by developers for diagnosing purposes. These features should be robust
        // but crashes will not be considered security problems as they do not affect
        // users in production.
        if self.saved_developer_only_features != V8_FLAGS.developer_only_features.value() {
            V8_FLAGS.developer_only_features.overwrite(self.saved_developer_only_features);
        }
        if self.saved_disallow_developer_only_features != V8_FLAGS.disallow_developer_only_features.value() {
            V8_FLAGS.disallow_developer_only_features.overwrite(self.saved_disallow_developer_only_features);
        }
        if self.saved_flag_processing_mode != V8_FLAGS.flag_processing_mode.value() {
            V8_FLAGS.flag_processing_mode.overwrite(self.saved_flag_processing_mode);
        }
        // Flags for language modes and experimental language features.
        if self.saved_use_strict != V8_FLAGS.use_strict.value() {
            V8_FLAGS.use_strict.overwrite(self.saved_use_strict);
        }
        if self.saved_trace_temporal != V8_FLAGS.trace_temporal.value() {
            V8_FLAGS.trace_temporal.overwrite(self.saved_trace_temporal);
        }
        if self.saved_js_postmessage_share_immutable_arraybuffer
            != V8_FLAGS.js_postmessage_share_immutable_arraybuffer.value()
        {
            V8_FLAGS
                .js_postmessage_share_immutable_arraybuffer
                .overwrite(self.saved_js_postmessage_share_immutable_arraybuffer);
        }
        if self.saved_builtin_subclassing != V8_FLAGS.builtin_subclassing.value() {
            V8_FLAGS.builtin_subclassing.overwrite(self.saved_builtin_subclassing);
        }
        // If the following flag is set to `true`, the SharedArrayBuffer constructor is
        // enabled per context depending on the callback set via
        // `set_shared_array_buffer_constructor_enabled_callback`. If no callback is set, the
        // SharedArrayBuffer constructor is disabled.
        if self.saved_enable_sharedarraybuffer_per_context != V8_FLAGS.enable_sharedarraybuffer_per_context.value() {
            V8_FLAGS.enable_sharedarraybuffer_per_context.overwrite(self.saved_enable_sharedarraybuffer_per_context);
        }
        if self.saved_js_nonextensible_applies_to_private != V8_FLAGS.js_nonextensible_applies_to_private.value() {
            V8_FLAGS.js_nonextensible_applies_to_private.overwrite(self.saved_js_nonextensible_applies_to_private);
        }
        if self.saved_for_of_optimization != V8_FLAGS.for_of_optimization.value() {
            V8_FLAGS.for_of_optimization.overwrite(self.saved_for_of_optimization);
        }
        if self.saved_enable_queue_microtask != V8_FLAGS.enable_queue_microtask.value() {
            V8_FLAGS.enable_queue_microtask.overwrite(self.saved_enable_queue_microtask);
        }
        if self.saved_icu_timezone_data != V8_FLAGS.icu_timezone_data.value() {
            V8_FLAGS.icu_timezone_data.overwrite(self.saved_icu_timezone_data);
        }
        if self.saved_icu_datetime_compat_lang != V8_FLAGS.icu_datetime_compat_lang.value() {
            V8_FLAGS.icu_datetime_compat_lang.overwrite(self.saved_icu_datetime_compat_lang);
        }
        if self.saved_intl_date_time_pattern_generator_cache_eviction
            != V8_FLAGS.intl_date_time_pattern_generator_cache_eviction.value()
        {
            V8_FLAGS
                .intl_date_time_pattern_generator_cache_eviction
                .overwrite(self.saved_intl_date_time_pattern_generator_cache_eviction);
        }
        if self.saved_use_icu4x_normalizer != V8_FLAGS.use_icu4x_normalizer.value() {
            V8_FLAGS.use_icu4x_normalizer.overwrite(self.saved_use_icu4x_normalizer);
        }
        if self.saved_ecma402_icu4x_plural_rules != V8_FLAGS.ecma402_icu4x_plural_rules.value() {
            V8_FLAGS.ecma402_icu4x_plural_rules.overwrite(self.saved_ecma402_icu4x_plural_rules);
        }
        if self.saved_stress_snapshot != V8_FLAGS.stress_snapshot.value() {
            V8_FLAGS.stress_snapshot.overwrite(self.saved_stress_snapshot);
        }
        if self.saved_lite_mode != V8_FLAGS.lite_mode.value() {
            V8_FLAGS.lite_mode.overwrite(self.saved_lite_mode);
        }
        if self.saved_conservative_stack_scanning != V8_FLAGS.conservative_stack_scanning.value() {
            V8_FLAGS.conservative_stack_scanning.overwrite(self.saved_conservative_stack_scanning);
        }
        if self.saved_scavenger_conservative_object_pinning != V8_FLAGS.scavenger_conservative_object_pinning.value() {
            V8_FLAGS.scavenger_conservative_object_pinning.overwrite(self.saved_scavenger_conservative_object_pinning);
        }
        if self.saved_stress_scavenger_conservative_object_pinning
            != V8_FLAGS.stress_scavenger_conservative_object_pinning.value()
        {
            V8_FLAGS
                .stress_scavenger_conservative_object_pinning
                .overwrite(self.saved_stress_scavenger_conservative_object_pinning);
        }
        if self.saved_stress_scavenger_conservative_object_pinning_random
            != V8_FLAGS.stress_scavenger_conservative_object_pinning_random.value()
        {
            V8_FLAGS
                .stress_scavenger_conservative_object_pinning_random
                .overwrite(self.saved_stress_scavenger_conservative_object_pinning_random);
        }
        if self.saved_scavenger_precise_object_pinning != V8_FLAGS.scavenger_precise_object_pinning.value() {
            V8_FLAGS.scavenger_precise_object_pinning.overwrite(self.saved_scavenger_precise_object_pinning);
        }
        if self.saved_scavenger_updates_allocation_limit != V8_FLAGS.scavenger_updates_allocation_limit.value() {
            V8_FLAGS.scavenger_updates_allocation_limit.overwrite(self.saved_scavenger_updates_allocation_limit);
        }
        if self.saved_precise_object_pinning != V8_FLAGS.precise_object_pinning.value() {
            V8_FLAGS.precise_object_pinning.overwrite(self.saved_precise_object_pinning);
        }
        if self.saved_scavenger_promote_quarantined_pages != V8_FLAGS.scavenger_promote_quarantined_pages.value() {
            V8_FLAGS.scavenger_promote_quarantined_pages.overwrite(self.saved_scavenger_promote_quarantined_pages);
        }
        if self.saved_scavenger_chaos_mode != V8_FLAGS.scavenger_chaos_mode.value() {
            V8_FLAGS.scavenger_chaos_mode.overwrite(self.saved_scavenger_chaos_mode);
        }
        if self.saved_scavenger_chaos_mode_threshold != V8_FLAGS.scavenger_chaos_mode_threshold.value() {
            V8_FLAGS.scavenger_chaos_mode_threshold.overwrite(self.saved_scavenger_chaos_mode_threshold);
        }
        if self.saved_scavenger_high_survival_threshold != V8_FLAGS.scavenger_high_survival_threshold.value() {
            V8_FLAGS.scavenger_high_survival_threshold.overwrite(self.saved_scavenger_high_survival_threshold);
        }
        if self.saved_scavenger_high_survival_promotion != V8_FLAGS.scavenger_high_survival_promotion.value() {
            V8_FLAGS.scavenger_high_survival_promotion.overwrite(self.saved_scavenger_high_survival_promotion);
        }
        if self.saved_scavenger_fast_growth != V8_FLAGS.scavenger_fast_growth.value() {
            V8_FLAGS.scavenger_fast_growth.overwrite(self.saved_scavenger_fast_growth);
        }
        if self.saved_force_emit_interrupt_budget_checks != V8_FLAGS.force_emit_interrupt_budget_checks.value() {
            V8_FLAGS.force_emit_interrupt_budget_checks.overwrite(self.saved_force_emit_interrupt_budget_checks);
        }
        if self.saved_maglev != V8_FLAGS.maglev.value() {
            V8_FLAGS.maglev.overwrite(self.saved_maglev);
        }
        if self.saved_maglev_future != V8_FLAGS.maglev_future.value() {
            V8_FLAGS.maglev_future.overwrite(self.saved_maglev_future);
        }
        if self.saved_optimize_on_next_call_optimizes_to_maglev
            != V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.value()
        {
            V8_FLAGS
                .optimize_on_next_call_optimizes_to_maglev
                .overwrite(self.saved_optimize_on_next_call_optimizes_to_maglev);
        }
        // We stress maglev by setting a very low interrupt budget for maglev. This
        // way, we still gather *some* feedback before compiling optimized code.
        if self.saved_stress_maglev != V8_FLAGS.stress_maglev.value() {
            V8_FLAGS.stress_maglev.overwrite(self.saved_stress_maglev);
        }
        if self.saved_maglev_max_small_graph_size != V8_FLAGS.maglev_max_small_graph_size.value() {
            V8_FLAGS.maglev_max_small_graph_size.overwrite(self.saved_maglev_max_small_graph_size);
        }
        if self.saved_maglev_as_top_tier != V8_FLAGS.maglev_as_top_tier.value() {
            V8_FLAGS.maglev_as_top_tier.overwrite(self.saved_maglev_as_top_tier);
        }
        if self.saved_maglev_inlining != V8_FLAGS.maglev_inlining.value() {
            V8_FLAGS.maglev_inlining.overwrite(self.saved_maglev_inlining);
        }
        if self.saved_maglev_disable_builtin_reducers != V8_FLAGS.maglev_disable_builtin_reducers.value() {
            V8_FLAGS.maglev_disable_builtin_reducers.overwrite(self.saved_maglev_disable_builtin_reducers);
        }
        if self.saved_maglev_loop_peeling != V8_FLAGS.maglev_loop_peeling.value() {
            V8_FLAGS.maglev_loop_peeling.overwrite(self.saved_maglev_loop_peeling);
        }
        if self.saved_maglev_optimistic_peeled_loops != V8_FLAGS.maglev_optimistic_peeled_loops.value() {
            V8_FLAGS.maglev_optimistic_peeled_loops.overwrite(self.saved_maglev_optimistic_peeled_loops);
        }
        if self.saved_maglev_loop_peeling_max_size != V8_FLAGS.maglev_loop_peeling_max_size.value() {
            V8_FLAGS.maglev_loop_peeling_max_size.overwrite(self.saved_maglev_loop_peeling_max_size);
        }
        if self.saved_maglev_loop_peeling_max_size_cumulative
            != V8_FLAGS.maglev_loop_peeling_max_size_cumulative.value()
        {
            V8_FLAGS
                .maglev_loop_peeling_max_size_cumulative
                .overwrite(self.saved_maglev_loop_peeling_max_size_cumulative);
        }
        if self.saved_maglev_deopt_data_on_background != V8_FLAGS.maglev_deopt_data_on_background.value() {
            V8_FLAGS.maglev_deopt_data_on_background.overwrite(self.saved_maglev_deopt_data_on_background);
        }
        if self.saved_maglev_build_code_on_background != V8_FLAGS.maglev_build_code_on_background.value() {
            V8_FLAGS.maglev_build_code_on_background.overwrite(self.saved_maglev_build_code_on_background);
        }
        if self.saved_maglev_destroy_on_background != V8_FLAGS.maglev_destroy_on_background.value() {
            V8_FLAGS.maglev_destroy_on_background.overwrite(self.saved_maglev_destroy_on_background);
        }
        if self.saved_maglev_inline_api_calls != V8_FLAGS.maglev_inline_api_calls.value() {
            V8_FLAGS.maglev_inline_api_calls.overwrite(self.saved_maglev_inline_api_calls);
        }
        if self.saved_maglev_cons_string_elision != V8_FLAGS.maglev_cons_string_elision.value() {
            V8_FLAGS.maglev_cons_string_elision.overwrite(self.saved_maglev_cons_string_elision);
        }
        if self.saved_maglev_poly_calls != V8_FLAGS.maglev_poly_calls.value() {
            V8_FLAGS.maglev_poly_calls.overwrite(self.saved_maglev_poly_calls);
        }
        if self.saved_maglev_truncation != V8_FLAGS.maglev_truncation.value() {
            V8_FLAGS.maglev_truncation.overwrite(self.saved_maglev_truncation);
        }
        if self.saved_trace_maglev_truncation != V8_FLAGS.trace_maglev_truncation.value() {
            V8_FLAGS.trace_maglev_truncation.overwrite(self.saved_trace_maglev_truncation);
        }
        if self.saved_turbolev_truncated_int32_phis != V8_FLAGS.turbolev_truncated_int32_phis.value() {
            V8_FLAGS.turbolev_truncated_int32_phis.overwrite(self.saved_turbolev_truncated_int32_phis);
        }
        // TODO(victorgomes): Consider renaming this to turbolev range analysis, since
        // it doesn't not enable this pass in the maglev pipeline?
        if self.saved_maglev_range_analysis != V8_FLAGS.maglev_range_analysis.value() {
            V8_FLAGS.maglev_range_analysis.overwrite(self.saved_maglev_range_analysis);
        }
        if self.saved_trace_maglev_range_analysis != V8_FLAGS.trace_maglev_range_analysis.value() {
            V8_FLAGS.trace_maglev_range_analysis.overwrite(self.saved_trace_maglev_range_analysis);
        }
        if self.saved_trace_maglev_kna != V8_FLAGS.trace_maglev_kna.value() {
            V8_FLAGS.trace_maglev_kna.overwrite(self.saved_trace_maglev_kna);
        }
        if self.saved_maglev_use_unreliable_maps != V8_FLAGS.maglev_use_unreliable_maps.value() {
            V8_FLAGS.maglev_use_unreliable_maps.overwrite(self.saved_maglev_use_unreliable_maps);
        }
        if self.saved_maglev_range_verification != V8_FLAGS.maglev_range_verification.value() {
            V8_FLAGS.maglev_range_verification.overwrite(self.saved_maglev_range_verification);
        }
        if self.saved_maglev_verify_dominance != V8_FLAGS.maglev_verify_dominance.value() {
            V8_FLAGS.maglev_verify_dominance.overwrite(self.saved_maglev_verify_dominance);
        }
        if self.saved_concurrent_maglev_max_threads != V8_FLAGS.concurrent_maglev_max_threads.value() {
            V8_FLAGS.concurrent_maglev_max_threads.overwrite(self.saved_concurrent_maglev_max_threads);
        }
        if self.saved_concurrent_maglev_high_priority_threads
            != V8_FLAGS.concurrent_maglev_high_priority_threads.value()
        {
            V8_FLAGS
                .concurrent_maglev_high_priority_threads
                .overwrite(self.saved_concurrent_maglev_high_priority_threads);
        }
        if self.saved_max_maglev_inline_depth != V8_FLAGS.max_maglev_inline_depth.value() {
            V8_FLAGS.max_maglev_inline_depth.overwrite(self.saved_max_maglev_inline_depth);
        }
        if self.saved_max_maglev_hard_inline_depth != V8_FLAGS.max_maglev_hard_inline_depth.value() {
            V8_FLAGS.max_maglev_hard_inline_depth.overwrite(self.saved_max_maglev_hard_inline_depth);
        }
        if self.saved_max_maglev_inlined_bytecode_size != V8_FLAGS.max_maglev_inlined_bytecode_size.value() {
            V8_FLAGS.max_maglev_inlined_bytecode_size.overwrite(self.saved_max_maglev_inlined_bytecode_size);
        }
        if self.saved_max_maglev_inlined_bytecode_size_cumulative
            != V8_FLAGS.max_maglev_inlined_bytecode_size_cumulative.value()
        {
            V8_FLAGS
                .max_maglev_inlined_bytecode_size_cumulative
                .overwrite(self.saved_max_maglev_inlined_bytecode_size_cumulative);
        }
        if self.saved_max_maglev_inlined_bytecode_size_small_total
            != V8_FLAGS.max_maglev_inlined_bytecode_size_small_total.value()
        {
            V8_FLAGS
                .max_maglev_inlined_bytecode_size_small_total
                .overwrite(self.saved_max_maglev_inlined_bytecode_size_small_total);
        }
        if self.saved_max_maglev_inlined_bytecode_size_small != V8_FLAGS.max_maglev_inlined_bytecode_size_small.value()
        {
            V8_FLAGS
                .max_maglev_inlined_bytecode_size_small
                .overwrite(self.saved_max_maglev_inlined_bytecode_size_small);
        }
        if self.saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
            != V8_FLAGS.max_maglev_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            V8_FLAGS
                .max_maglev_inlined_bytecode_size_small_with_heapnum_in_out
                .overwrite(self.saved_max_maglev_inlined_bytecode_size_small_with_heapnum_in_out);
        }
        if self.saved_min_maglev_inlining_frequency != V8_FLAGS.min_maglev_inlining_frequency.value() {
            V8_FLAGS.min_maglev_inlining_frequency.overwrite(self.saved_min_maglev_inlining_frequency);
        }
        // This is just to avoid some corner cases, especially since we allow
        // recursive inlining.
        if self.saved_max_turbolev_inline_depth != V8_FLAGS.max_turbolev_inline_depth.value() {
            V8_FLAGS.max_turbolev_inline_depth.overwrite(self.saved_max_turbolev_inline_depth);
        }
        if self.saved_maglev_reuse_stack_slots != V8_FLAGS.maglev_reuse_stack_slots.value() {
            V8_FLAGS.maglev_reuse_stack_slots.overwrite(self.saved_maglev_reuse_stack_slots);
        }
        if self.saved_maglev_untagged_phis != V8_FLAGS.maglev_untagged_phis.value() {
            V8_FLAGS.maglev_untagged_phis.overwrite(self.saved_maglev_untagged_phis);
        }
        if self.saved_maglev_untagged_phis_bisect_limit != V8_FLAGS.maglev_untagged_phis_bisect_limit.value() {
            V8_FLAGS.maglev_untagged_phis_bisect_limit.overwrite(self.saved_maglev_untagged_phis_bisect_limit);
        }
        if self.saved_turbolev_untagged_phis != V8_FLAGS.turbolev_untagged_phis.value() {
            V8_FLAGS.turbolev_untagged_phis.overwrite(self.saved_turbolev_untagged_phis);
        }
        if self.saved_turbolev_speculative_int32_loop_phis != V8_FLAGS.turbolev_speculative_int32_loop_phis.value() {
            V8_FLAGS.turbolev_speculative_int32_loop_phis.overwrite(self.saved_turbolev_speculative_int32_loop_phis);
        }
        if self.saved_maglev_hoist_osr_value_phi_untagging != V8_FLAGS.maglev_hoist_osr_value_phi_untagging.value() {
            V8_FLAGS.maglev_hoist_osr_value_phi_untagging.overwrite(self.saved_maglev_hoist_osr_value_phi_untagging);
        }
        if self.saved_maglev_speculative_hoist_phi_untagging != V8_FLAGS.maglev_speculative_hoist_phi_untagging.value()
        {
            V8_FLAGS
                .maglev_speculative_hoist_phi_untagging
                .overwrite(self.saved_maglev_speculative_hoist_phi_untagging);
        }
        if self.saved_maglev_cse != V8_FLAGS.maglev_cse.value() {
            V8_FLAGS.maglev_cse.overwrite(self.saved_maglev_cse);
        }
        if self.saved_maglev_non_eager_inlining != V8_FLAGS.maglev_non_eager_inlining.value() {
            V8_FLAGS.maglev_non_eager_inlining.overwrite(self.saved_maglev_non_eager_inlining);
        }
        if self.saved_turbolev_non_eager_inlining != V8_FLAGS.turbolev_non_eager_inlining.value() {
            V8_FLAGS.turbolev_non_eager_inlining.overwrite(self.saved_turbolev_non_eager_inlining);
        }
        if self.saved_turbolev_non_eager_loop_peeling != V8_FLAGS.turbolev_non_eager_loop_peeling.value() {
            V8_FLAGS.turbolev_non_eager_loop_peeling.overwrite(self.saved_turbolev_non_eager_loop_peeling);
        }
        if self.saved_turbolev_eager_loop_peeling_osr != V8_FLAGS.turbolev_eager_loop_peeling_osr.value() {
            V8_FLAGS.turbolev_eager_loop_peeling_osr.overwrite(self.saved_turbolev_eager_loop_peeling_osr);
        }
        if self.saved_turbolev_loop_peeling_max_size != V8_FLAGS.turbolev_loop_peeling_max_size.value() {
            V8_FLAGS.turbolev_loop_peeling_max_size.overwrite(self.saved_turbolev_loop_peeling_max_size);
        }
        if self.saved_turbolev_loop_peeling_max_size_cumulative
            != V8_FLAGS.turbolev_loop_peeling_max_size_cumulative.value()
        {
            V8_FLAGS
                .turbolev_loop_peeling_max_size_cumulative
                .overwrite(self.saved_turbolev_loop_peeling_max_size_cumulative);
        }
        if self.saved_turbolev_trace_loop_peeling != V8_FLAGS.turbolev_trace_loop_peeling.value() {
            V8_FLAGS.turbolev_trace_loop_peeling.overwrite(self.saved_turbolev_trace_loop_peeling);
        }
        if self.saved_maglev_filter != V8_FLAGS.maglev_filter.value() {
            V8_FLAGS.maglev_filter.overwrite(self.saved_maglev_filter);
        }
        if self.saved_maglev_print_filter != V8_FLAGS.maglev_print_filter.value() {
            V8_FLAGS.maglev_print_filter.overwrite(self.saved_maglev_print_filter);
        }
        if self.saved_maglev_assert != V8_FLAGS.maglev_assert.value() {
            V8_FLAGS.maglev_assert.overwrite(self.saved_maglev_assert);
        }
        if self.saved_maglev_assert_types != V8_FLAGS.maglev_assert_types.value() {
            V8_FLAGS.maglev_assert_types.overwrite(self.saved_maglev_assert_types);
        }
        if self.saved_maglev_break_on_entry != V8_FLAGS.maglev_break_on_entry.value() {
            V8_FLAGS.maglev_break_on_entry.overwrite(self.saved_maglev_break_on_entry);
        }
        if self.saved_maglev_print_bytecode != V8_FLAGS.maglev_print_bytecode.value() {
            V8_FLAGS.maglev_print_bytecode.overwrite(self.saved_maglev_print_bytecode);
        }
        if self.saved_maglev_print_feedback != V8_FLAGS.maglev_print_feedback.value() {
            V8_FLAGS.maglev_print_feedback.overwrite(self.saved_maglev_print_feedback);
        }
        if self.saved_maglev_print_inlined != V8_FLAGS.maglev_print_inlined.value() {
            V8_FLAGS.maglev_print_inlined.overwrite(self.saved_maglev_print_inlined);
        }
        if self.saved_maglev_print_provenance != V8_FLAGS.maglev_print_provenance.value() {
            V8_FLAGS.maglev_print_provenance.overwrite(self.saved_maglev_print_provenance);
        }
        if self.saved_print_maglev_code != V8_FLAGS.print_maglev_code.value() {
            V8_FLAGS.print_maglev_code.overwrite(self.saved_print_maglev_code);
        }
        if self.saved_trace_with_compilation_id != V8_FLAGS.trace_with_compilation_id.value() {
            V8_FLAGS.trace_with_compilation_id.overwrite(self.saved_trace_with_compilation_id);
        }
        if self.saved_trace_maglev_graph_building != V8_FLAGS.trace_maglev_graph_building.value() {
            V8_FLAGS.trace_maglev_graph_building.overwrite(self.saved_trace_maglev_graph_building);
        }
        if self.saved_trace_maglev_graph_optimizer != V8_FLAGS.trace_maglev_graph_optimizer.value() {
            V8_FLAGS.trace_maglev_graph_optimizer.overwrite(self.saved_trace_maglev_graph_optimizer);
        }
        if self.saved_trace_maglev_loop_speeling != V8_FLAGS.trace_maglev_loop_speeling.value() {
            V8_FLAGS.trace_maglev_loop_speeling.overwrite(self.saved_trace_maglev_loop_speeling);
        }
        if self.saved_trace_maglev_inlining != V8_FLAGS.trace_maglev_inlining.value() {
            V8_FLAGS.trace_maglev_inlining.overwrite(self.saved_trace_maglev_inlining);
        }
        if self.saved_trace_maglev_kna_processor != V8_FLAGS.trace_maglev_kna_processor.value() {
            V8_FLAGS.trace_maglev_kna_processor.overwrite(self.saved_trace_maglev_kna_processor);
        }
        if self.saved_trace_maglev_scope_info != V8_FLAGS.trace_maglev_scope_info.value() {
            V8_FLAGS.trace_maglev_scope_info.overwrite(self.saved_trace_maglev_scope_info);
        }
        if self.saved_trace_maglev != V8_FLAGS.trace_maglev.value() {
            V8_FLAGS.trace_maglev.overwrite(self.saved_trace_maglev);
        }
        if self.saved_trace_maglev_file_prefix != V8_FLAGS.trace_maglev_file_prefix.value() {
            V8_FLAGS.trace_maglev_file_prefix.overwrite(self.saved_trace_maglev_file_prefix);
        }
        if self.saved_print_maglev_deopt_verbose != V8_FLAGS.print_maglev_deopt_verbose.value() {
            V8_FLAGS.print_maglev_deopt_verbose.overwrite(self.saved_print_maglev_deopt_verbose);
        }
        if self.saved_print_maglev_graph != V8_FLAGS.print_maglev_graph.value() {
            V8_FLAGS.print_maglev_graph.overwrite(self.saved_print_maglev_graph);
        }
        if self.saved_print_maglev_graphs != V8_FLAGS.print_maglev_graphs.value() {
            V8_FLAGS.print_maglev_graphs.overwrite(self.saved_print_maglev_graphs);
        }
        if self.saved_trace_maglev_phi_untagging != V8_FLAGS.trace_maglev_phi_untagging.value() {
            V8_FLAGS.trace_maglev_phi_untagging.overwrite(self.saved_trace_maglev_phi_untagging);
        }
        if self.saved_trace_maglev_regalloc != V8_FLAGS.trace_maglev_regalloc.value() {
            V8_FLAGS.trace_maglev_regalloc.overwrite(self.saved_trace_maglev_regalloc);
        }
        if self.saved_maglev_stats != V8_FLAGS.maglev_stats.value() {
            V8_FLAGS.maglev_stats.overwrite(self.saved_maglev_stats);
        }
        if self.saved_maglev_stats_nvp != V8_FLAGS.maglev_stats_nvp.value() {
            V8_FLAGS.maglev_stats_nvp.overwrite(self.saved_maglev_stats_nvp);
        }
        // TODO(v8:7700): Remove once stable.
        if self.saved_maglev_function_context_specialization != V8_FLAGS.maglev_function_context_specialization.value()
        {
            V8_FLAGS
                .maglev_function_context_specialization
                .overwrite(self.saved_maglev_function_context_specialization);
        }
        if self.saved_additive_safe_int_feedback != V8_FLAGS.additive_safe_int_feedback.value() {
            V8_FLAGS.additive_safe_int_feedback.overwrite(self.saved_additive_safe_int_feedback);
        }
        if self.saved_turbolev_additive_safe_int_feedback != V8_FLAGS.turbolev_additive_safe_int_feedback.value() {
            V8_FLAGS.turbolev_additive_safe_int_feedback.overwrite(self.saved_turbolev_additive_safe_int_feedback);
        }
        if self.saved_enable_enumerated_keyed_access_bytecode
            != V8_FLAGS.enable_enumerated_keyed_access_bytecode.value()
        {
            V8_FLAGS
                .enable_enumerated_keyed_access_bytecode
                .overwrite(self.saved_enable_enumerated_keyed_access_bytecode);
        }
        if self.saved_script_context_cells != V8_FLAGS.script_context_cells.value() {
            V8_FLAGS.script_context_cells.overwrite(self.saved_script_context_cells);
        }
        if self.saved_function_context_cells != V8_FLAGS.function_context_cells.value() {
            V8_FLAGS.function_context_cells.overwrite(self.saved_function_context_cells);
        }
        // JS3/UniPoker improves with size >= 2 and SP3/Charts-observable-plot
        // regresses with size > 3. Be careful when changing this.
        if self.saved_function_context_cells_max_size != V8_FLAGS.function_context_cells_max_size.value() {
            V8_FLAGS.function_context_cells_max_size.overwrite(self.saved_function_context_cells_max_size);
        }
        if self.saved_empty_context_extension_dep != V8_FLAGS.empty_context_extension_dep.value() {
            V8_FLAGS.empty_context_extension_dep.overwrite(self.saved_empty_context_extension_dep);
        }
        if self.saved_json_stringify_fast_path != V8_FLAGS.json_stringify_fast_path.value() {
            V8_FLAGS.json_stringify_fast_path.overwrite(self.saved_json_stringify_fast_path);
        }
        if self.saved_json_parse_max_heuristically_internalized_strings
            != V8_FLAGS.json_parse_max_heuristically_internalized_strings.value()
        {
            V8_FLAGS
                .json_parse_max_heuristically_internalized_strings
                .overwrite(self.saved_json_parse_max_heuristically_internalized_strings);
        }
        if self.saved_trace_json_parse_internalization != V8_FLAGS.trace_json_parse_internalization.value() {
            V8_FLAGS.trace_json_parse_internalization.overwrite(self.saved_trace_json_parse_internalization);
        }
        // TODO(jgruber): Remove this flag.
        if self.saved_cache_property_key_string_adds != V8_FLAGS.cache_property_key_string_adds.value() {
            V8_FLAGS.cache_property_key_string_adds.overwrite(self.saved_cache_property_key_string_adds);
        }
        if self.saved_smi_string_cache_size != V8_FLAGS.smi_string_cache_size.value() {
            V8_FLAGS.smi_string_cache_size.overwrite(self.saved_smi_string_cache_size);
        }
        if self.saved_double_string_cache_size != V8_FLAGS.double_string_cache_size.value() {
            V8_FLAGS.double_string_cache_size.overwrite(self.saved_double_string_cache_size);
        }
        if self.saved_trace_number_string_cache != V8_FLAGS.trace_number_string_cache.value() {
            V8_FLAGS.trace_number_string_cache.overwrite(self.saved_trace_number_string_cache);
        }
        if self.saved_maglev_inline_date_accessors != V8_FLAGS.maglev_inline_date_accessors.value() {
            V8_FLAGS.maglev_inline_date_accessors.overwrite(self.saved_maglev_inline_date_accessors);
        }
        if self.saved_turbofan_inline_date_accessors != V8_FLAGS.turbofan_inline_date_accessors.value() {
            V8_FLAGS.turbofan_inline_date_accessors.overwrite(self.saved_turbofan_inline_date_accessors);
        }
        if self.saved_inline_date_accessors != V8_FLAGS.inline_date_accessors.value() {
            V8_FLAGS.inline_date_accessors.overwrite(self.saved_inline_date_accessors);
        }
        if self.saved_extensible_ro_snapshot != V8_FLAGS.extensible_ro_snapshot.value() {
            V8_FLAGS.extensible_ro_snapshot.overwrite(self.saved_extensible_ro_snapshot);
        }
        if self.saved_max_opt != V8_FLAGS.max_opt.value() {
            V8_FLAGS.max_opt.overwrite(self.saved_max_opt);
        }
        // Flags to override efficiency and battery saver mode settings for debugging
        // and testing.
        if ne_bool(self.saved_efficiency_mode.p(), Ptr::to(&mut V8_FLAGS.efficiency_mode.value())) {
            V8_FLAGS.efficiency_mode.overwrite(self.saved_efficiency_mode);
        }
        if ne_bool(self.saved_battery_saver_mode.p(), Ptr::to(&mut V8_FLAGS.battery_saver_mode.value())) {
            V8_FLAGS.battery_saver_mode.overwrite(self.saved_battery_saver_mode);
        }
        if ne_bool(self.saved_memory_saver_mode.p(), Ptr::to(&mut V8_FLAGS.memory_saver_mode.value())) {
            V8_FLAGS.memory_saver_mode.overwrite(self.saved_memory_saver_mode);
        }
        if self.saved_efficiency_mode_disable_turbofan != V8_FLAGS.efficiency_mode_disable_turbofan.value() {
            V8_FLAGS.efficiency_mode_disable_turbofan.overwrite(self.saved_efficiency_mode_disable_turbofan);
        }
        if self.saved_efficiency_mode_delay_turbofan_multiply
            != V8_FLAGS.efficiency_mode_delay_turbofan_multiply.value()
        {
            V8_FLAGS
                .efficiency_mode_delay_turbofan_multiply
                .overwrite(self.saved_efficiency_mode_delay_turbofan_multiply);
        }
        // Flag to select wasm trace mark type
        if self.saved_wasm_trace_native != V8_FLAGS.wasm_trace_native.value() {
            V8_FLAGS.wasm_trace_native.overwrite(self.saved_wasm_trace_native);
        }
        if self.saved_jitless != V8_FLAGS.jitless.value() {
            V8_FLAGS.jitless.overwrite(self.saved_jitless);
        }
        if self.saved_disable_optimizing_compilers != V8_FLAGS.disable_optimizing_compilers.value() {
            V8_FLAGS.disable_optimizing_compilers.overwrite(self.saved_disable_optimizing_compilers);
        }
        if self.saved_memory_protection_keys != V8_FLAGS.memory_protection_keys.value() {
            V8_FLAGS.memory_protection_keys.overwrite(self.saved_memory_protection_keys);
        }
        if self.saved_force_memory_protection_keys != V8_FLAGS.force_memory_protection_keys.value() {
            V8_FLAGS.force_memory_protection_keys.overwrite(self.saved_force_memory_protection_keys);
        }
        if self.saved_assert_types != V8_FLAGS.assert_types.value() {
            V8_FLAGS.assert_types.overwrite(self.saved_assert_types);
        }
        if self.saved_turboshaft_assert_types != V8_FLAGS.turboshaft_assert_types.value() {
            V8_FLAGS.turboshaft_assert_types.overwrite(self.saved_turboshaft_assert_types);
        }
        // Enable verification of SimplifiedLowering in debug builds.
        if self.saved_verify_simplified_lowering != V8_FLAGS.verify_simplified_lowering.value() {
            V8_FLAGS.verify_simplified_lowering.overwrite(self.saved_verify_simplified_lowering);
        }
        if self.saved_trace_compilation_dependencies != V8_FLAGS.trace_compilation_dependencies.value() {
            V8_FLAGS.trace_compilation_dependencies.overwrite(self.saved_trace_compilation_dependencies);
        }
        if self.saved_unmap_holes != V8_FLAGS.unmap_holes.value() {
            V8_FLAGS.unmap_holes.overwrite(self.saved_unmap_holes);
        }
        // Flags for experimental implementation features.
        if self.saved_page_promotion != V8_FLAGS.page_promotion.value() {
            V8_FLAGS.page_promotion.overwrite(self.saved_page_promotion);
        }
        if self.saved_page_promotion_on_evacuation_failure != V8_FLAGS.page_promotion_on_evacuation_failure.value() {
            V8_FLAGS.page_promotion_on_evacuation_failure.overwrite(self.saved_page_promotion_on_evacuation_failure);
        }
        if self.saved_page_promotion_threshold != V8_FLAGS.page_promotion_threshold.value() {
            V8_FLAGS.page_promotion_threshold.overwrite(self.saved_page_promotion_threshold);
        }
        if self.saved_minor_ms_page_promotion_threshold != V8_FLAGS.minor_ms_page_promotion_threshold.value() {
            V8_FLAGS.minor_ms_page_promotion_threshold.overwrite(self.saved_minor_ms_page_promotion_threshold);
        }
        if self.saved_minor_ms_page_promotion_max_lab_threshold
            != V8_FLAGS.minor_ms_page_promotion_max_lab_threshold.value()
        {
            V8_FLAGS
                .minor_ms_page_promotion_max_lab_threshold
                .overwrite(self.saved_minor_ms_page_promotion_max_lab_threshold);
        }
        if self.saved_minor_ms_max_page_age != V8_FLAGS.minor_ms_max_page_age.value() {
            V8_FLAGS.minor_ms_max_page_age.overwrite(self.saved_minor_ms_max_page_age);
        }
        if self.saved_trace_page_promotions != V8_FLAGS.trace_page_promotions.value() {
            V8_FLAGS.trace_page_promotions.overwrite(self.saved_trace_page_promotions);
        }
        if self.saved_trace_resize_large_object != V8_FLAGS.trace_resize_large_object.value() {
            V8_FLAGS.trace_resize_large_object.overwrite(self.saved_trace_resize_large_object);
        }
        if self.saved_track_field_types != V8_FLAGS.track_field_types.value() {
            V8_FLAGS.track_field_types.overwrite(self.saved_track_field_types);
        }
        if self.saved_trace_block_coverage != V8_FLAGS.trace_block_coverage.value() {
            V8_FLAGS.trace_block_coverage.overwrite(self.saved_trace_block_coverage);
        }
        if self.saved_trace_protector_invalidation != V8_FLAGS.trace_protector_invalidation.value() {
            V8_FLAGS.trace_protector_invalidation.overwrite(self.saved_trace_protector_invalidation);
        }
        if self.saved_zero_unused_memory != V8_FLAGS.zero_unused_memory.value() {
            V8_FLAGS.zero_unused_memory.overwrite(self.saved_zero_unused_memory);
        }
        if self.saved_high_end_android != V8_FLAGS.high_end_android.value() {
            V8_FLAGS.high_end_android.overwrite(self.saved_high_end_android);
        }
        if self.saved_high_end_android_physical_memory_threshold
            != V8_FLAGS.high_end_android_physical_memory_threshold.value()
        {
            V8_FLAGS
                .high_end_android_physical_memory_threshold
                .overwrite(self.saved_high_end_android_physical_memory_threshold);
        }
        // Flags for data representation optimizations
        if self.saved_unbox_double_arrays != V8_FLAGS.unbox_double_arrays.value() {
            V8_FLAGS.unbox_double_arrays.overwrite(self.saved_unbox_double_arrays);
        }
        // Tiering: Sparkplug / feedback vector allocation.
        if self.saved_invocation_count_for_feedback_allocation
            != V8_FLAGS.invocation_count_for_feedback_allocation.value()
        {
            V8_FLAGS
                .invocation_count_for_feedback_allocation
                .overwrite(self.saved_invocation_count_for_feedback_allocation);
        }
        if self.saved_invocation_count_for_maglev != V8_FLAGS.invocation_count_for_maglev.value() {
            V8_FLAGS.invocation_count_for_maglev.overwrite(self.saved_invocation_count_for_maglev);
        }
        if self.saved_invocation_count_for_maglev_osr != V8_FLAGS.invocation_count_for_maglev_osr.value() {
            V8_FLAGS.invocation_count_for_maglev_osr.overwrite(self.saved_invocation_count_for_maglev_osr);
        }
        if self.saved_osr_from_maglev != V8_FLAGS.osr_from_maglev.value() {
            V8_FLAGS.osr_from_maglev.overwrite(self.saved_osr_from_maglev);
        }
        if self.saved_osr_from_maglev_interrupt_scale_factor != V8_FLAGS.osr_from_maglev_interrupt_scale_factor.value()
        {
            V8_FLAGS
                .osr_from_maglev_interrupt_scale_factor
                .overwrite(self.saved_osr_from_maglev_interrupt_scale_factor);
        }
        if self.saved_always_osr_from_maglev != V8_FLAGS.always_osr_from_maglev.value() {
            V8_FLAGS.always_osr_from_maglev.overwrite(self.saved_always_osr_from_maglev);
        }
        // Tiering: Turbofan.
        if self.saved_invocation_count_for_turbofan != V8_FLAGS.invocation_count_for_turbofan.value() {
            V8_FLAGS.invocation_count_for_turbofan.overwrite(self.saved_invocation_count_for_turbofan);
        }
        if self.saved_invocation_count_for_osr != V8_FLAGS.invocation_count_for_osr.value() {
            V8_FLAGS.invocation_count_for_osr.overwrite(self.saved_invocation_count_for_osr);
        }
        if self.saved_invocation_count_for_osr_factor_while_tiering_in_progress
            != V8_FLAGS.invocation_count_for_osr_factor_while_tiering_in_progress.value()
        {
            V8_FLAGS
                .invocation_count_for_osr_factor_while_tiering_in_progress
                .overwrite(self.saved_invocation_count_for_osr_factor_while_tiering_in_progress);
        }
        if self.saved_osr_to_tierup != V8_FLAGS.osr_to_tierup.value() {
            V8_FLAGS.osr_to_tierup.overwrite(self.saved_osr_to_tierup);
        }
        if self.saved_minimum_invocations_after_ic_update != V8_FLAGS.minimum_invocations_after_ic_update.value() {
            V8_FLAGS.minimum_invocations_after_ic_update.overwrite(self.saved_minimum_invocations_after_ic_update);
        }
        if self.saved_minimum_invocations_before_optimization
            != V8_FLAGS.minimum_invocations_before_optimization.value()
        {
            V8_FLAGS
                .minimum_invocations_before_optimization
                .overwrite(self.saved_minimum_invocations_before_optimization);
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
        if self.saved_jit_fuzzing != V8_FLAGS.jit_fuzzing.value() {
            V8_FLAGS.jit_fuzzing.overwrite(self.saved_jit_fuzzing);
        }
        if self.saved_use_std_math_pow != V8_FLAGS.use_std_math_pow.value() {
            V8_FLAGS.use_std_math_pow.overwrite(self.saved_use_std_math_pow);
        }
        // Flags for inline caching and feedback vectors.
        if self.saved_use_ic != V8_FLAGS.use_ic.value() {
            V8_FLAGS.use_ic.overwrite(self.saved_use_ic);
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if self.saved_lazy_feedback_allocation != V8_FLAGS.lazy_feedback_allocation.value() {
            V8_FLAGS.lazy_feedback_allocation.overwrite(self.saved_lazy_feedback_allocation);
        }
        if self.saved_stress_ic != V8_FLAGS.stress_ic.value() {
            V8_FLAGS.stress_ic.overwrite(self.saved_stress_ic);
        }
        // Flags for Ignition.
        if self.saved_ignition_elide_noneffectful_bytecodes != V8_FLAGS.ignition_elide_noneffectful_bytecodes.value() {
            V8_FLAGS.ignition_elide_noneffectful_bytecodes.overwrite(self.saved_ignition_elide_noneffectful_bytecodes);
        }
        if self.saved_ignition_reo != V8_FLAGS.ignition_reo.value() {
            V8_FLAGS.ignition_reo.overwrite(self.saved_ignition_reo);
        }
        if self.saved_ignition_filter_expression_positions != V8_FLAGS.ignition_filter_expression_positions.value() {
            V8_FLAGS.ignition_filter_expression_positions.overwrite(self.saved_ignition_filter_expression_positions);
        }
        if self.saved_ignition_share_named_property_feedback != V8_FLAGS.ignition_share_named_property_feedback.value()
        {
            V8_FLAGS
                .ignition_share_named_property_feedback
                .overwrite(self.saved_ignition_share_named_property_feedback);
        }
        if self.saved_ignition_elide_redundant_tdz_checks != V8_FLAGS.ignition_elide_redundant_tdz_checks.value() {
            V8_FLAGS.ignition_elide_redundant_tdz_checks.overwrite(self.saved_ignition_elide_redundant_tdz_checks);
        }
        if self.saved_print_bytecode != V8_FLAGS.print_bytecode.value() {
            V8_FLAGS.print_bytecode.overwrite(self.saved_print_bytecode);
        }
        if self.saved_enable_lazy_source_positions != V8_FLAGS.enable_lazy_source_positions.value() {
            V8_FLAGS.enable_lazy_source_positions.overwrite(self.saved_enable_lazy_source_positions);
        }
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if self.saved_stress_lazy_source_positions != V8_FLAGS.stress_lazy_source_positions.value() {
            V8_FLAGS.stress_lazy_source_positions.overwrite(self.saved_stress_lazy_source_positions);
        }
        // Compile functions twice and ensure that the generated bytecode is the same.
        // This can help find bugs such as crbug.com/1394403 as it avoids the need for
        // bytecode aging to kick in to trigger the recomplication.
        //
        // Note: when fuzzing, it's typically desired to enable it (except for sandbox
        // fuzzers since it might trigger benign CHECKs that could mask actual sandbox
        // violations).
        if self.saved_stress_lazy != V8_FLAGS.stress_lazy.value() {
            V8_FLAGS.stress_lazy.overwrite(self.saved_stress_lazy);
        }
        if self.saved_print_bytecode_filter != V8_FLAGS.print_bytecode_filter.value() {
            V8_FLAGS.print_bytecode_filter.overwrite(self.saved_print_bytecode_filter);
        }
        if self.saved_omit_default_ctors != V8_FLAGS.omit_default_ctors.value() {
            V8_FLAGS.omit_default_ctors.overwrite(self.saved_omit_default_ctors);
        }
        if self.saved_trace_ignition_codegen != V8_FLAGS.trace_ignition_codegen.value() {
            V8_FLAGS.trace_ignition_codegen.overwrite(self.saved_trace_ignition_codegen);
        }
        if self.saved_trace_track_allocation_sites != V8_FLAGS.trace_track_allocation_sites.value() {
            V8_FLAGS.trace_track_allocation_sites.overwrite(self.saved_trace_track_allocation_sites);
        }
        if self.saved_trace_migration != V8_FLAGS.trace_migration.value() {
            V8_FLAGS.trace_migration.overwrite(self.saved_trace_migration);
        }
        if self.saved_trace_generalization != V8_FLAGS.trace_generalization.value() {
            V8_FLAGS.trace_generalization.overwrite(self.saved_trace_generalization);
        }
        // Flags for Sparkplug

        if self.saved_sparkplug != V8_FLAGS.sparkplug.value() {
            V8_FLAGS.sparkplug.overwrite(self.saved_sparkplug);
        }
        if self.saved_always_sparkplug != V8_FLAGS.always_sparkplug.value() {
            V8_FLAGS.always_sparkplug.overwrite(self.saved_always_sparkplug);
        }
        // Note: when fuzzing, it's typically desired to disable it as that allows
        // reaching higher JIT tiers faster (although a hard implication isn't used, to
        // avoid having production path untested).
        if self.saved_baseline_batch_compilation != V8_FLAGS.baseline_batch_compilation.value() {
            V8_FLAGS.baseline_batch_compilation.overwrite(self.saved_baseline_batch_compilation);
        }
        if self.saved_concurrent_sparkplug != V8_FLAGS.concurrent_sparkplug.value() {
            V8_FLAGS.concurrent_sparkplug.overwrite(self.saved_concurrent_sparkplug);
        }
        if self.saved_concurrent_sparkplug_max_threads != V8_FLAGS.concurrent_sparkplug_max_threads.value() {
            V8_FLAGS.concurrent_sparkplug_max_threads.overwrite(self.saved_concurrent_sparkplug_max_threads);
        }
        if self.saved_concurrent_sparkplug_high_priority_threads
            != V8_FLAGS.concurrent_sparkplug_high_priority_threads.value()
        {
            V8_FLAGS
                .concurrent_sparkplug_high_priority_threads
                .overwrite(self.saved_concurrent_sparkplug_high_priority_threads);
        }
        if self.saved_sparkplug_filter != V8_FLAGS.sparkplug_filter.value() {
            V8_FLAGS.sparkplug_filter.overwrite(self.saved_sparkplug_filter);
        }
        if self.saved_sparkplug_needs_short_builtins != V8_FLAGS.sparkplug_needs_short_builtins.value() {
            V8_FLAGS.sparkplug_needs_short_builtins.overwrite(self.saved_sparkplug_needs_short_builtins);
        }
        if self.saved_baseline_batch_compilation_threshold != V8_FLAGS.baseline_batch_compilation_threshold.value() {
            V8_FLAGS.baseline_batch_compilation_threshold.overwrite(self.saved_baseline_batch_compilation_threshold);
        }
        if self.saved_trace_baseline != V8_FLAGS.trace_baseline.value() {
            V8_FLAGS.trace_baseline.overwrite(self.saved_trace_baseline);
        }
        if self.saved_trace_baseline_batch_compilation != V8_FLAGS.trace_baseline_batch_compilation.value() {
            V8_FLAGS.trace_baseline_batch_compilation.overwrite(self.saved_trace_baseline_batch_compilation);
        }
        // Internalize into a shared string table in the shared isolate
        if self.saved_shared_strings != V8_FLAGS.shared_strings.value() {
            V8_FLAGS.shared_strings.overwrite(self.saved_shared_strings);
        }
        if self.saved_initial_shared_heap_size != V8_FLAGS.initial_shared_heap_size.value() {
            V8_FLAGS.initial_shared_heap_size.overwrite(self.saved_initial_shared_heap_size);
        }
        if self.saved_max_shared_heap_size != V8_FLAGS.max_shared_heap_size.value() {
            V8_FLAGS.max_shared_heap_size.overwrite(self.saved_max_shared_heap_size);
        }
        if self.saved_concurrent_builtin_generation != V8_FLAGS.concurrent_builtin_generation.value() {
            V8_FLAGS.concurrent_builtin_generation.overwrite(self.saved_concurrent_builtin_generation);
        }
        // Flags for concurrent recompilation.
        if self.saved_concurrent_recompilation != V8_FLAGS.concurrent_recompilation.value() {
            V8_FLAGS.concurrent_recompilation.overwrite(self.saved_concurrent_recompilation);
        }
        if self.saved_trace_concurrent_recompilation != V8_FLAGS.trace_concurrent_recompilation.value() {
            V8_FLAGS.trace_concurrent_recompilation.overwrite(self.saved_trace_concurrent_recompilation);
        }
        if self.saved_concurrent_recompilation_queue_length != V8_FLAGS.concurrent_recompilation_queue_length.value() {
            V8_FLAGS.concurrent_recompilation_queue_length.overwrite(self.saved_concurrent_recompilation_queue_length);
        }
        if self.saved_concurrent_recompilation_delay != V8_FLAGS.concurrent_recompilation_delay.value() {
            V8_FLAGS.concurrent_recompilation_delay.overwrite(self.saved_concurrent_recompilation_delay);
        }
        if self.saved_concurrent_recompilation_front_running != V8_FLAGS.concurrent_recompilation_front_running.value()
        {
            V8_FLAGS
                .concurrent_recompilation_front_running
                .overwrite(self.saved_concurrent_recompilation_front_running);
        }
        if self.saved_concurrent_turbofan_max_threads != V8_FLAGS.concurrent_turbofan_max_threads.value() {
            V8_FLAGS.concurrent_turbofan_max_threads.overwrite(self.saved_concurrent_turbofan_max_threads);
        }
        if self.saved_stress_concurrent_inlining != V8_FLAGS.stress_concurrent_inlining.value() {
            V8_FLAGS.stress_concurrent_inlining.overwrite(self.saved_stress_concurrent_inlining);
        }
        if self.saved_maglev_overwrite_budget != V8_FLAGS.maglev_overwrite_budget.value() {
            V8_FLAGS.maglev_overwrite_budget.overwrite(self.saved_maglev_overwrite_budget);
        }
        if self.saved_maglev_overwrite_osr_budget != V8_FLAGS.maglev_overwrite_osr_budget.value() {
            V8_FLAGS.maglev_overwrite_osr_budget.overwrite(self.saved_maglev_overwrite_osr_budget);
        }
        if self.saved_stress_concurrent_inlining_attach_code != V8_FLAGS.stress_concurrent_inlining_attach_code.value()
        {
            V8_FLAGS
                .stress_concurrent_inlining_attach_code
                .overwrite(self.saved_stress_concurrent_inlining_attach_code);
        }
        if self.saved_max_serializer_nesting != V8_FLAGS.max_serializer_nesting.value() {
            V8_FLAGS.max_serializer_nesting.overwrite(self.saved_max_serializer_nesting);
        }
        if self.saved_trace_heap_broker_verbose != V8_FLAGS.trace_heap_broker_verbose.value() {
            V8_FLAGS.trace_heap_broker_verbose.overwrite(self.saved_trace_heap_broker_verbose);
        }
        if self.saved_trace_heap_broker != V8_FLAGS.trace_heap_broker.value() {
            V8_FLAGS.trace_heap_broker.overwrite(self.saved_trace_heap_broker);
        }
        // Flags for stress-testing the compiler.
        if self.saved_stress_runs != V8_FLAGS.stress_runs.value() {
            V8_FLAGS.stress_runs.overwrite(self.saved_stress_runs);
        }
        if self.saved_deopt_every_n_times != V8_FLAGS.deopt_every_n_times.value() {
            V8_FLAGS.deopt_every_n_times.overwrite(self.saved_deopt_every_n_times);
        }
        if self.saved_print_deopt_stress != V8_FLAGS.print_deopt_stress.value() {
            V8_FLAGS.print_deopt_stress.overwrite(self.saved_print_deopt_stress);
        }
        if self.saved_disable_loop_stack_checks != V8_FLAGS.disable_loop_stack_checks.value() {
            V8_FLAGS.disable_loop_stack_checks.overwrite(self.saved_disable_loop_stack_checks);
        }
        // Flags for TurboFan.

        if self.saved_turbofan != V8_FLAGS.turbofan.value() {
            V8_FLAGS.turbofan.overwrite(self.saved_turbofan);
        }
        if self.saved_turbo_wasm_address_reassociation != V8_FLAGS.turbo_wasm_address_reassociation.value() {
            V8_FLAGS.turbo_wasm_address_reassociation.overwrite(self.saved_turbo_wasm_address_reassociation);
        }
        if self.saved_concurrent_turbo_tracing != V8_FLAGS.concurrent_turbo_tracing.value() {
            V8_FLAGS.concurrent_turbo_tracing.overwrite(self.saved_concurrent_turbo_tracing);
        }
        if self.saved_optimize_maglev_optimizes_to_turbofan != V8_FLAGS.optimize_maglev_optimizes_to_turbofan.value() {
            V8_FLAGS.optimize_maglev_optimizes_to_turbofan.overwrite(self.saved_optimize_maglev_optimizes_to_turbofan);
        }
        if self.saved_turbo_filter != V8_FLAGS.turbo_filter.value() {
            V8_FLAGS.turbo_filter.overwrite(self.saved_turbo_filter);
        }
        if self.saved_trace_turbo != V8_FLAGS.trace_turbo.value() {
            V8_FLAGS.trace_turbo.overwrite(self.saved_trace_turbo);
        }
        if self.saved_trace_turbo_path != V8_FLAGS.trace_turbo_path.value() {
            V8_FLAGS.trace_turbo_path.overwrite(self.saved_trace_turbo_path);
        }
        if self.saved_trace_turbo_filter != V8_FLAGS.trace_turbo_filter.value() {
            V8_FLAGS.trace_turbo_filter.overwrite(self.saved_trace_turbo_filter);
        }
        if self.saved_trace_turbo_graph != V8_FLAGS.trace_turbo_graph.value() {
            V8_FLAGS.trace_turbo_graph.overwrite(self.saved_trace_turbo_graph);
        }
        if self.saved_trace_turbo_scheduled != V8_FLAGS.trace_turbo_scheduled.value() {
            V8_FLAGS.trace_turbo_scheduled.overwrite(self.saved_trace_turbo_scheduled);
        }
        if self.saved_trace_turbo_file_prefix != V8_FLAGS.trace_turbo_file_prefix.value() {
            V8_FLAGS.trace_turbo_file_prefix.overwrite(self.saved_trace_turbo_file_prefix);
        }
        if self.saved_trace_turbo_cfg_file != V8_FLAGS.trace_turbo_cfg_file.value() {
            V8_FLAGS.trace_turbo_cfg_file.overwrite(self.saved_trace_turbo_cfg_file);
        }
        if self.saved_trace_turbo_types != V8_FLAGS.trace_turbo_types.value() {
            V8_FLAGS.trace_turbo_types.overwrite(self.saved_trace_turbo_types);
        }
        if self.saved_trace_turbo_scheduler != V8_FLAGS.trace_turbo_scheduler.value() {
            V8_FLAGS.trace_turbo_scheduler.overwrite(self.saved_trace_turbo_scheduler);
        }
        if self.saved_trace_turbo_reduction != V8_FLAGS.trace_turbo_reduction.value() {
            V8_FLAGS.trace_turbo_reduction.overwrite(self.saved_trace_turbo_reduction);
        }
        if self.saved_trace_turbo_bailouts != V8_FLAGS.trace_turbo_bailouts.value() {
            V8_FLAGS.trace_turbo_bailouts.overwrite(self.saved_trace_turbo_bailouts);
        }
        if self.saved_trace_turbo_stack_accesses != V8_FLAGS.trace_turbo_stack_accesses.value() {
            V8_FLAGS.trace_turbo_stack_accesses.overwrite(self.saved_trace_turbo_stack_accesses);
        }
        // When fuzzing and concurrent compilation is enabled, disable Turbofan
        // tracing flags since reading/printing heap state is not thread-safe and
        // leads to false positives on TSAN bots.
        // TODO(chromium:1205289): Teach relevant fuzzers to not pass TF tracing
        // flags instead, and remove this section.
        if self.saved_fuzzing_and_concurrent_recompilation != V8_FLAGS.fuzzing_and_concurrent_recompilation.value() {
            V8_FLAGS.fuzzing_and_concurrent_recompilation.overwrite(self.saved_fuzzing_and_concurrent_recompilation);
        }
        if self.saved_turbo_verify != V8_FLAGS.turbo_verify.value() {
            V8_FLAGS.turbo_verify.overwrite(self.saved_turbo_verify);
        }
        if self.saved_turbo_verify_machine_graph != V8_FLAGS.turbo_verify_machine_graph.value() {
            V8_FLAGS.turbo_verify_machine_graph.overwrite(self.saved_turbo_verify_machine_graph);
        }
        if self.saved_trace_verify_csa != V8_FLAGS.trace_verify_csa.value() {
            V8_FLAGS.trace_verify_csa.overwrite(self.saved_trace_verify_csa);
        }
        if self.saved_csa_trap_on_node != V8_FLAGS.csa_trap_on_node.value() {
            V8_FLAGS.csa_trap_on_node.overwrite(self.saved_csa_trap_on_node);
        }
        if self.saved_builtins_effects_src != V8_FLAGS.builtins_effects_src.value() {
            V8_FLAGS.builtins_effects_src.overwrite(self.saved_builtins_effects_src);
        }
        if self.saved_turbo_stats != V8_FLAGS.turbo_stats.value() {
            V8_FLAGS.turbo_stats.overwrite(self.saved_turbo_stats);
        }
        if self.saved_turbo_stats_nvp != V8_FLAGS.turbo_stats_nvp.value() {
            V8_FLAGS.turbo_stats_nvp.overwrite(self.saved_turbo_stats_nvp);
        }
        if self.saved_turbo_stats_wasm != V8_FLAGS.turbo_stats_wasm.value() {
            V8_FLAGS.turbo_stats_wasm.overwrite(self.saved_turbo_stats_wasm);
        }
        if self.saved_turbo_inlining != V8_FLAGS.turbo_inlining.value() {
            V8_FLAGS.turbo_inlining.overwrite(self.saved_turbo_inlining);
        }
        if self.saved_forin_enumerator_holder != V8_FLAGS.forin_enumerator_holder.value() {
            V8_FLAGS.forin_enumerator_holder.overwrite(self.saved_forin_enumerator_holder);
        }
        if self.saved_turbo_elide_frames != V8_FLAGS.turbo_elide_frames.value() {
            V8_FLAGS.turbo_elide_frames.overwrite(self.saved_turbo_elide_frames);
        }
        if self.saved_max_inlined_bytecode_size != V8_FLAGS.max_inlined_bytecode_size.value() {
            V8_FLAGS.max_inlined_bytecode_size.overwrite(self.saved_max_inlined_bytecode_size);
        }
        // {max_inlined_bytecode_size_cumulative} and
        // {max_inlined_bytecode_size_absolute} are the inlining limits for the regular
        // case. By being not too high, we ensure that Turbofan compilation doesn't take
        // too long.
        // Still, inlining very small functions is usually very beneficial (removes call
        // overhead, enable better load elimination and escape analysis, removes heap
        // number allocations...), so small functions usually ignore the limits above
        // and use {max_inlined_bytecode_size_small_total} instead.
        if self.saved_max_inlined_bytecode_size_cumulative != V8_FLAGS.max_inlined_bytecode_size_cumulative.value() {
            V8_FLAGS.max_inlined_bytecode_size_cumulative.overwrite(self.saved_max_inlined_bytecode_size_cumulative);
        }
        if self.saved_max_inlined_bytecode_size_absolute != V8_FLAGS.max_inlined_bytecode_size_absolute.value() {
            V8_FLAGS.max_inlined_bytecode_size_absolute.overwrite(self.saved_max_inlined_bytecode_size_absolute);
        }
        if self.saved_max_inlined_bytecode_size_small_total != V8_FLAGS.max_inlined_bytecode_size_small_total.value() {
            V8_FLAGS.max_inlined_bytecode_size_small_total.overwrite(self.saved_max_inlined_bytecode_size_small_total);
        }
        if self.saved_reserve_inline_budget_scale_factor != V8_FLAGS.reserve_inline_budget_scale_factor.value() {
            V8_FLAGS.reserve_inline_budget_scale_factor.overwrite(self.saved_reserve_inline_budget_scale_factor);
        }
        if self.saved_max_inlined_bytecode_size_small != V8_FLAGS.max_inlined_bytecode_size_small.value() {
            V8_FLAGS.max_inlined_bytecode_size_small.overwrite(self.saved_max_inlined_bytecode_size_small);
        }
        if self.saved_max_inlined_bytecode_size_small_with_heapnum_in_out
            != V8_FLAGS.max_inlined_bytecode_size_small_with_heapnum_in_out.value()
        {
            V8_FLAGS
                .max_inlined_bytecode_size_small_with_heapnum_in_out
                .overwrite(self.saved_max_inlined_bytecode_size_small_with_heapnum_in_out);
        }
        if self.saved_max_inlined_recursion_depth != V8_FLAGS.max_inlined_recursion_depth.value() {
            V8_FLAGS.max_inlined_recursion_depth.overwrite(self.saved_max_inlined_recursion_depth);
        }
        if self.saved_max_optimized_bytecode_size != V8_FLAGS.max_optimized_bytecode_size.value() {
            V8_FLAGS.max_optimized_bytecode_size.overwrite(self.saved_max_optimized_bytecode_size);
        }
        if self.saved_max_maglev_optimized_bytecode_size != V8_FLAGS.max_maglev_optimized_bytecode_size.value() {
            V8_FLAGS.max_maglev_optimized_bytecode_size.overwrite(self.saved_max_maglev_optimized_bytecode_size);
        }
        if self.saved_min_inlining_frequency != V8_FLAGS.min_inlining_frequency.value() {
            V8_FLAGS.min_inlining_frequency.overwrite(self.saved_min_inlining_frequency);
        }
        // Inlining saves about the same for each call, however large the function is,
        // but each byte of its bytecode costs compile time and code size. So a function
        // of 100 bytes has to be called at least once for every ten times that its
        // caller runs, and one of 400 bytes four times as often.
        if self.saved_min_inlining_frequency_per_byte != V8_FLAGS.min_inlining_frequency_per_byte.value() {
            V8_FLAGS.min_inlining_frequency_per_byte.overwrite(self.saved_min_inlining_frequency_per_byte);
        }
        if self.saved_stress_inline != V8_FLAGS.stress_inline.value() {
            V8_FLAGS.stress_inline.overwrite(self.saved_stress_inline);
        }
        if self.saved_trace_turbo_inlining != V8_FLAGS.trace_turbo_inlining.value() {
            V8_FLAGS.trace_turbo_inlining.overwrite(self.saved_trace_turbo_inlining);
        }
        if self.saved_turbo_inline_array_builtins != V8_FLAGS.turbo_inline_array_builtins.value() {
            V8_FLAGS.turbo_inline_array_builtins.overwrite(self.saved_turbo_inline_array_builtins);
        }
        if self.saved_use_osr != V8_FLAGS.use_osr.value() {
            V8_FLAGS.use_osr.overwrite(self.saved_use_osr);
        }
        if self.saved_maglev_osr != V8_FLAGS.maglev_osr.value() {
            V8_FLAGS.maglev_osr.overwrite(self.saved_maglev_osr);
        }
        // Threshold to determine if a function is eager or non-eager inlined. Separate
        // cumulative budgets (small vs. large) still apply regardless of the inlining
        // type.
        if self.saved_max_maglev_eager_inlined_bytecode_size != V8_FLAGS.max_maglev_eager_inlined_bytecode_size.value()
        {
            V8_FLAGS
                .max_maglev_eager_inlined_bytecode_size
                .overwrite(self.saved_max_maglev_eager_inlined_bytecode_size);
        }
        if self.saved_max_turbolev_eager_inlined_bytecode_size
            != V8_FLAGS.max_turbolev_eager_inlined_bytecode_size.value()
        {
            V8_FLAGS
                .max_turbolev_eager_inlined_bytecode_size
                .overwrite(self.saved_max_turbolev_eager_inlined_bytecode_size);
        }
        if self.saved_concurrent_osr != V8_FLAGS.concurrent_osr.value() {
            V8_FLAGS.concurrent_osr.overwrite(self.saved_concurrent_osr);
        }
        if self.saved_maglev_allocation_folding != V8_FLAGS.maglev_allocation_folding.value() {
            V8_FLAGS.maglev_allocation_folding.overwrite(self.saved_maglev_allocation_folding);
        }
        if self.saved_maglev_escape_analysis != V8_FLAGS.maglev_escape_analysis.value() {
            V8_FLAGS.maglev_escape_analysis.overwrite(self.saved_maglev_escape_analysis);
        }
        if self.saved_trace_maglev_escape_analysis != V8_FLAGS.trace_maglev_escape_analysis.value() {
            V8_FLAGS.trace_maglev_escape_analysis.overwrite(self.saved_trace_maglev_escape_analysis);
        }
        if self.saved_trace_osr != V8_FLAGS.trace_osr.value() {
            V8_FLAGS.trace_osr.overwrite(self.saved_trace_osr);
        }
        if self.saved_log_or_trace_osr != V8_FLAGS.log_or_trace_osr.value() {
            V8_FLAGS.log_or_trace_osr.overwrite(self.saved_log_or_trace_osr);
        }
        if self.saved_analyze_environment_liveness != V8_FLAGS.analyze_environment_liveness.value() {
            V8_FLAGS.analyze_environment_liveness.overwrite(self.saved_analyze_environment_liveness);
        }
        if self.saved_trace_environment_liveness != V8_FLAGS.trace_environment_liveness.value() {
            V8_FLAGS.trace_environment_liveness.overwrite(self.saved_trace_environment_liveness);
        }
        if self.saved_turbo_load_elimination != V8_FLAGS.turbo_load_elimination.value() {
            V8_FLAGS.turbo_load_elimination.overwrite(self.saved_turbo_load_elimination);
        }
        if self.saved_trace_turbo_load_elimination != V8_FLAGS.trace_turbo_load_elimination.value() {
            V8_FLAGS.trace_turbo_load_elimination.overwrite(self.saved_trace_turbo_load_elimination);
        }
        if self.saved_turbo_profiling != V8_FLAGS.turbo_profiling.value() {
            V8_FLAGS.turbo_profiling.overwrite(self.saved_turbo_profiling);
        }
        if self.saved_turbo_profiling_verbose != V8_FLAGS.turbo_profiling_verbose.value() {
            V8_FLAGS.turbo_profiling_verbose.overwrite(self.saved_turbo_profiling_verbose);
        }
        if self.saved_turbo_profiling_output != V8_FLAGS.turbo_profiling_output.value() {
            V8_FLAGS.turbo_profiling_output.overwrite(self.saved_turbo_profiling_output);
        }
        if self.saved_reorder_builtins != V8_FLAGS.reorder_builtins.value() {
            V8_FLAGS.reorder_builtins.overwrite(self.saved_reorder_builtins);
        }
        if self.saved_abort_on_bad_builtin_profile_data != V8_FLAGS.abort_on_bad_builtin_profile_data.value() {
            V8_FLAGS.abort_on_bad_builtin_profile_data.overwrite(self.saved_abort_on_bad_builtin_profile_data);
        }
        if self.saved_warn_about_builtin_profile_data != V8_FLAGS.warn_about_builtin_profile_data.value() {
            V8_FLAGS.warn_about_builtin_profile_data.overwrite(self.saved_warn_about_builtin_profile_data);
        }
        if self.saved_dump_builtins_hashes_to_file != V8_FLAGS.dump_builtins_hashes_to_file.value() {
            V8_FLAGS.dump_builtins_hashes_to_file.overwrite(self.saved_dump_builtins_hashes_to_file);
        }
        if self.saved_turbo_verify_allocation != V8_FLAGS.turbo_verify_allocation.value() {
            V8_FLAGS.turbo_verify_allocation.overwrite(self.saved_turbo_verify_allocation);
        }
        if self.saved_turbo_move_optimization != V8_FLAGS.turbo_move_optimization.value() {
            V8_FLAGS.turbo_move_optimization.overwrite(self.saved_turbo_move_optimization);
        }
        if self.saved_turbo_jt != V8_FLAGS.turbo_jt.value() {
            V8_FLAGS.turbo_jt.overwrite(self.saved_turbo_jt);
        }
        if self.saved_turbo_loop_peeling != V8_FLAGS.turbo_loop_peeling.value() {
            V8_FLAGS.turbo_loop_peeling.overwrite(self.saved_turbo_loop_peeling);
        }
        if self.saved_turbo_loop_variable != V8_FLAGS.turbo_loop_variable.value() {
            V8_FLAGS.turbo_loop_variable.overwrite(self.saved_turbo_loop_variable);
        }
        if self.saved_turbo_loop_rotation != V8_FLAGS.turbo_loop_rotation.value() {
            V8_FLAGS.turbo_loop_rotation.overwrite(self.saved_turbo_loop_rotation);
        }
        if self.saved_turbo_cf_optimization != V8_FLAGS.turbo_cf_optimization.value() {
            V8_FLAGS.turbo_cf_optimization.overwrite(self.saved_turbo_cf_optimization);
        }
        if self.saved_turbo_escape != V8_FLAGS.turbo_escape.value() {
            V8_FLAGS.turbo_escape.overwrite(self.saved_turbo_escape);
        }
        if self.saved_turbo_allocation_folding != V8_FLAGS.turbo_allocation_folding.value() {
            V8_FLAGS.turbo_allocation_folding.overwrite(self.saved_turbo_allocation_folding);
        }
        if self.saved_turbo_instruction_scheduling != V8_FLAGS.turbo_instruction_scheduling.value() {
            V8_FLAGS.turbo_instruction_scheduling.overwrite(self.saved_turbo_instruction_scheduling);
        }
        if self.saved_experimental_turbo_instruction_scheduling
            != V8_FLAGS.experimental_turbo_instruction_scheduling.value()
        {
            V8_FLAGS
                .experimental_turbo_instruction_scheduling
                .overwrite(self.saved_experimental_turbo_instruction_scheduling);
        }
        if self.saved_turbo_stress_instruction_scheduling != V8_FLAGS.turbo_stress_instruction_scheduling.value() {
            V8_FLAGS.turbo_stress_instruction_scheduling.overwrite(self.saved_turbo_stress_instruction_scheduling);
        }
        if self.saved_trace_turbo_instruction_scheduling != V8_FLAGS.trace_turbo_instruction_scheduling.value() {
            V8_FLAGS.trace_turbo_instruction_scheduling.overwrite(self.saved_trace_turbo_instruction_scheduling);
        }
        if self.saved_turbo_store_elimination != V8_FLAGS.turbo_store_elimination.value() {
            V8_FLAGS.turbo_store_elimination.overwrite(self.saved_turbo_store_elimination);
        }
        if self.saved_trace_store_elimination != V8_FLAGS.trace_store_elimination.value() {
            V8_FLAGS.trace_store_elimination.overwrite(self.saved_trace_store_elimination);
        }
        if self.saved_turbo_rewrite_far_jumps != V8_FLAGS.turbo_rewrite_far_jumps.value() {
            V8_FLAGS.turbo_rewrite_far_jumps.overwrite(self.saved_turbo_rewrite_far_jumps);
        }
        if self.saved_stress_gc_during_compilation != V8_FLAGS.stress_gc_during_compilation.value() {
            V8_FLAGS.stress_gc_during_compilation.overwrite(self.saved_stress_gc_during_compilation);
        }
        if self.saved_turbo_fast_api_calls != V8_FLAGS.turbo_fast_api_calls.value() {
            V8_FLAGS.turbo_fast_api_calls.overwrite(self.saved_turbo_fast_api_calls);
        }
        if self.saved_fast_api_allow_float_in_sim != V8_FLAGS.fast_api_allow_float_in_sim.value() {
            V8_FLAGS.fast_api_allow_float_in_sim.overwrite(self.saved_fast_api_allow_float_in_sim);
        }
        if self.saved_turbo_inline_js_wasm_calls != V8_FLAGS.turbo_inline_js_wasm_calls.value() {
            V8_FLAGS.turbo_inline_js_wasm_calls.overwrite(self.saved_turbo_inline_js_wasm_calls);
        }
        if self.saved_turbo_optimize_inlined_js_wasm_wrappers
            != V8_FLAGS.turbo_optimize_inlined_js_wasm_wrappers.value()
        {
            V8_FLAGS
                .turbo_optimize_inlined_js_wasm_wrappers
                .overwrite(self.saved_turbo_optimize_inlined_js_wasm_wrappers);
        }
        if self.saved_turbo_optimize_apply != V8_FLAGS.turbo_optimize_apply.value() {
            V8_FLAGS.turbo_optimize_apply.overwrite(self.saved_turbo_optimize_apply);
        }
        if self.saved_turbo_optimize_math_minmax != V8_FLAGS.turbo_optimize_math_minmax.value() {
            V8_FLAGS.turbo_optimize_math_minmax.overwrite(self.saved_turbo_optimize_math_minmax);
        }
        if self.saved_turboshaft != V8_FLAGS.turboshaft.value() {
            V8_FLAGS.turboshaft.overwrite(self.saved_turboshaft);
        }
        if self.saved_turboshaft_enable_debug_features != V8_FLAGS.turboshaft_enable_debug_features.value() {
            V8_FLAGS.turboshaft_enable_debug_features.overwrite(self.saved_turboshaft_enable_debug_features);
        }
        if self.saved_turboshaft_wasm_load_elimination != V8_FLAGS.turboshaft_wasm_load_elimination.value() {
            V8_FLAGS.turboshaft_wasm_load_elimination.overwrite(self.saved_turboshaft_wasm_load_elimination);
        }
        if self.saved_wasm_in_js_inlining_body != V8_FLAGS.wasm_in_js_inlining_body.value() {
            V8_FLAGS.wasm_in_js_inlining_body.overwrite(self.saved_wasm_in_js_inlining_body);
        }
        if self.saved_wasm_in_js_inlining_wrapper != V8_FLAGS.wasm_in_js_inlining_wrapper.value() {
            V8_FLAGS.wasm_in_js_inlining_wrapper.overwrite(self.saved_wasm_in_js_inlining_wrapper);
        }
        if self.saved_wasm_in_js_inlining_opt != V8_FLAGS.wasm_in_js_inlining_opt.value() {
            V8_FLAGS.wasm_in_js_inlining_opt.overwrite(self.saved_wasm_in_js_inlining_opt);
        }
        if self.saved_turboshaft_load_elimination != V8_FLAGS.turboshaft_load_elimination.value() {
            V8_FLAGS.turboshaft_load_elimination.overwrite(self.saved_turboshaft_load_elimination);
        }
        if self.saved_turboshaft_loop_unrolling != V8_FLAGS.turboshaft_loop_unrolling.value() {
            V8_FLAGS.turboshaft_loop_unrolling.overwrite(self.saved_turboshaft_loop_unrolling);
        }
        if self.saved_turboshaft_loop_optimization != V8_FLAGS.turboshaft_loop_optimization.value() {
            V8_FLAGS.turboshaft_loop_optimization.overwrite(self.saved_turboshaft_loop_optimization);
        }
        if self.saved_turboshaft_random_rescheduling != V8_FLAGS.turboshaft_random_rescheduling.value() {
            V8_FLAGS.turboshaft_random_rescheduling.overwrite(self.saved_turboshaft_random_rescheduling);
        }
        if self.saved_turboshaft_string_concat_escape_analysis
            != V8_FLAGS.turboshaft_string_concat_escape_analysis.value()
        {
            V8_FLAGS
                .turboshaft_string_concat_escape_analysis
                .overwrite(self.saved_turboshaft_string_concat_escape_analysis);
        }
        if self.saved_turboshaft_max_inline_string_equal_length
            != V8_FLAGS.turboshaft_max_inline_string_equal_length.value()
        {
            V8_FLAGS
                .turboshaft_max_inline_string_equal_length
                .overwrite(self.saved_turboshaft_max_inline_string_equal_length);
        }
        if self.saved_turboshaft_trusted_load_elimination != V8_FLAGS.turboshaft_trusted_load_elimination.value() {
            V8_FLAGS.turboshaft_trusted_load_elimination.overwrite(self.saved_turboshaft_trusted_load_elimination);
        }
        if self.saved_turboshaft_typed_optimizations != V8_FLAGS.turboshaft_typed_optimizations.value() {
            V8_FLAGS.turboshaft_typed_optimizations.overwrite(self.saved_turboshaft_typed_optimizations);
        }
        if self.saved_turbolev != V8_FLAGS.turbolev.value() {
            V8_FLAGS.turbolev.overwrite(self.saved_turbolev);
        }
        if self.saved_print_turbolev_frontend != V8_FLAGS.print_turbolev_frontend.value() {
            V8_FLAGS.print_turbolev_frontend.overwrite(self.saved_print_turbolev_frontend);
        }
        if self.saved_turbolev_phase_filter != V8_FLAGS.turbolev_phase_filter.value() {
            V8_FLAGS.turbolev_phase_filter.overwrite(self.saved_turbolev_phase_filter);
        }
        if self.saved_print_turbolev_inline_functions != V8_FLAGS.print_turbolev_inline_functions.value() {
            V8_FLAGS.print_turbolev_inline_functions.overwrite(self.saved_print_turbolev_inline_functions);
        }
        if self.saved_turbolev_future != V8_FLAGS.turbolev_future.value() {
            V8_FLAGS.turbolev_future.overwrite(self.saved_turbolev_future);
        }
        if self.saved_turbolev_escape_analysis != V8_FLAGS.turbolev_escape_analysis.value() {
            V8_FLAGS.turbolev_escape_analysis.overwrite(self.saved_turbolev_escape_analysis);
        }
        if self.saved_trace_turbolev_escape_analysis != V8_FLAGS.trace_turbolev_escape_analysis.value() {
            V8_FLAGS.trace_turbolev_escape_analysis.overwrite(self.saved_trace_turbolev_escape_analysis);
        }
        if self.saved_turbolev_branch_threading != V8_FLAGS.turbolev_branch_threading.value() {
            V8_FLAGS.turbolev_branch_threading.overwrite(self.saved_turbolev_branch_threading);
        }
        if self.saved_trace_turbolev_branch_threading != V8_FLAGS.trace_turbolev_branch_threading.value() {
            V8_FLAGS.trace_turbolev_branch_threading.overwrite(self.saved_trace_turbolev_branch_threading);
        }
        if self.saved_typed_array_length_loading != V8_FLAGS.typed_array_length_loading.value() {
            V8_FLAGS.typed_array_length_loading.overwrite(self.saved_typed_array_length_loading);
        }
        if self.saved_deduplicate_heap_number_requests != V8_FLAGS.deduplicate_heap_number_requests.value() {
            V8_FLAGS.deduplicate_heap_number_requests.overwrite(self.saved_deduplicate_heap_number_requests);
        }
        if self.saved_profile_guided_optimization != V8_FLAGS.profile_guided_optimization.value() {
            V8_FLAGS.profile_guided_optimization.overwrite(self.saved_profile_guided_optimization);
        }
        if self.saved_profile_guided_optimization_for_empty_feedback_vector
            != V8_FLAGS.profile_guided_optimization_for_empty_feedback_vector.value()
        {
            V8_FLAGS
                .profile_guided_optimization_for_empty_feedback_vector
                .overwrite(self.saved_profile_guided_optimization_for_empty_feedback_vector);
        }
        if self.saved_invocation_count_for_early_optimization
            != V8_FLAGS.invocation_count_for_early_optimization.value()
        {
            V8_FLAGS
                .invocation_count_for_early_optimization
                .overwrite(self.saved_invocation_count_for_early_optimization);
        }
        if self.saved_invocation_count_for_maglev_with_delay != V8_FLAGS.invocation_count_for_maglev_with_delay.value()
        {
            V8_FLAGS
                .invocation_count_for_maglev_with_delay
                .overwrite(self.saved_invocation_count_for_maglev_with_delay);
        }
        // Favor memory over execution speed.
        if self.saved_optimize_for_size != V8_FLAGS.optimize_for_size.value() {
            V8_FLAGS.optimize_for_size.overwrite(self.saved_optimize_for_size);
        }
        if self.saved_reopt_after_lazy_deopts != V8_FLAGS.reopt_after_lazy_deopts.value() {
            V8_FLAGS.reopt_after_lazy_deopts.overwrite(self.saved_reopt_after_lazy_deopts);
        }
        // This verification doesn't work for debugger tests which set breakpoints
        // into builtin functions and thus make certain core JS builtins look like
        // they are not used.
        if self.saved_verify_get_js_builtin_state != V8_FLAGS.verify_get_js_builtin_state.value() {
            V8_FLAGS.verify_get_js_builtin_state.overwrite(self.saved_verify_get_js_builtin_state);
        }
        // Declare command-line flags for V8 features.

        // This flag implies experimental features for our fuzzers without needing to
        // stage them yet. Once sufficiently stable, they should be moved to
        // --future, --wasm-staging or a similar flag that indicates its readiness
        // for staging.
        if self.saved_experimental_fuzzing != V8_FLAGS.experimental_fuzzing.value() {
            V8_FLAGS.experimental_fuzzing.overwrite(self.saved_experimental_fuzzing);
        }
        if self.saved_future != V8_FLAGS.future.value() {
            V8_FLAGS.future.overwrite(self.saved_future);
        }
        if self.saved_harmony != V8_FLAGS.harmony.value() {
            V8_FLAGS.harmony.overwrite(self.saved_harmony);
        }
        if self.saved_js_staging != V8_FLAGS.js_staging.value() {
            V8_FLAGS.js_staging.overwrite(self.saved_js_staging);
        }
        if self.saved_wasm_staging != V8_FLAGS.wasm_staging.value() {
            V8_FLAGS.wasm_staging.overwrite(self.saved_wasm_staging);
        }
        if self.saved_js_shipping != V8_FLAGS.js_shipping.value() {
            V8_FLAGS.js_shipping.overwrite(self.saved_js_shipping);
        }
        if self.saved_harmony_shipping != V8_FLAGS.harmony_shipping.value() {
            V8_FLAGS.harmony_shipping.overwrite(self.saved_harmony_shipping);
        }
        if self.saved_harmony_shadow_realm != V8_FLAGS.harmony_shadow_realm.value() {
            V8_FLAGS.harmony_shadow_realm.overwrite(self.saved_harmony_shadow_realm);
        }
        if self.saved_harmony_intl_best_fit_matcher != V8_FLAGS.harmony_intl_best_fit_matcher.value() {
            V8_FLAGS.harmony_intl_best_fit_matcher.overwrite(self.saved_harmony_intl_best_fit_matcher);
        }
        if self.saved_js_decorators != V8_FLAGS.js_decorators.value() {
            V8_FLAGS.js_decorators.overwrite(self.saved_js_decorators);
        }
        if self.saved_js_source_phase_imports != V8_FLAGS.js_source_phase_imports.value() {
            V8_FLAGS.js_source_phase_imports.overwrite(self.saved_js_source_phase_imports);
        }
        if self.saved_sparkplug_inline_smi != V8_FLAGS.sparkplug_inline_smi.value() {
            V8_FLAGS.sparkplug_inline_smi.overwrite(self.saved_sparkplug_inline_smi);
        }
        if self.saved_wasm_instruction_tracing != V8_FLAGS.wasm_instruction_tracing.value() {
            V8_FLAGS.wasm_instruction_tracing.overwrite(self.saved_wasm_instruction_tracing);
        }
        if self.saved_wasm_shared != V8_FLAGS.wasm_shared.value() {
            V8_FLAGS.wasm_shared.overwrite(self.saved_wasm_shared);
        }
        if self.saved_wasm_fp16 != V8_FLAGS.wasm_fp16.value() {
            V8_FLAGS.wasm_fp16.overwrite(self.saved_wasm_fp16);
        }
        if self.saved_wasm_memory_control != V8_FLAGS.wasm_memory_control.value() {
            V8_FLAGS.wasm_memory_control.overwrite(self.saved_wasm_memory_control);
        }
        if self.saved_wasm_wasmfx != V8_FLAGS.wasm_wasmfx.value() {
            V8_FLAGS.wasm_wasmfx.overwrite(self.saved_wasm_wasmfx);
        }
        if self.saved_wasm_compilation_hints != V8_FLAGS.wasm_compilation_hints.value() {
            V8_FLAGS.wasm_compilation_hints.overwrite(self.saved_wasm_compilation_hints);
        }
        if self.saved_wasm_growable_stacks != V8_FLAGS.wasm_growable_stacks.value() {
            V8_FLAGS.wasm_growable_stacks.overwrite(self.saved_wasm_growable_stacks);
        }
        if self.saved_wasm_stringref != V8_FLAGS.wasm_stringref.value() {
            V8_FLAGS.wasm_stringref.overwrite(self.saved_wasm_stringref);
        }
        if self.saved_wasm_imported_strings_utf8 != V8_FLAGS.wasm_imported_strings_utf8.value() {
            V8_FLAGS.wasm_imported_strings_utf8.overwrite(self.saved_wasm_imported_strings_utf8);
        }
        if self.saved_wasm_acquire_release != V8_FLAGS.wasm_acquire_release.value() {
            V8_FLAGS.wasm_acquire_release.overwrite(self.saved_wasm_acquire_release);
        }
        if self.saved_wasm_compact_imports != V8_FLAGS.wasm_compact_imports.value() {
            V8_FLAGS.wasm_compact_imports.overwrite(self.saved_wasm_compact_imports);
        }
        if self.saved_js_immutable_arraybuffer != V8_FLAGS.js_immutable_arraybuffer.value() {
            V8_FLAGS.js_immutable_arraybuffer.overwrite(self.saved_js_immutable_arraybuffer);
        }
        if self.saved_js_import_bytes != V8_FLAGS.js_import_bytes.value() {
            V8_FLAGS.js_import_bytes.overwrite(self.saved_js_import_bytes);
        }
        if self.saved_js_defer_import_eval != V8_FLAGS.js_defer_import_eval.value() {
            V8_FLAGS.js_defer_import_eval.overwrite(self.saved_js_defer_import_eval);
        }
        if self.saved_js_regexp_buffer_boundaries != V8_FLAGS.js_regexp_buffer_boundaries.value() {
            V8_FLAGS.js_regexp_buffer_boundaries.overwrite(self.saved_js_regexp_buffer_boundaries);
        }
        if self.saved_always_specialize_for_script_context != V8_FLAGS.always_specialize_for_script_context.value() {
            V8_FLAGS.always_specialize_for_script_context.overwrite(self.saved_always_specialize_for_script_context);
        }
        if self.saved_wasm_custom_descriptors != V8_FLAGS.wasm_custom_descriptors.value() {
            V8_FLAGS.wasm_custom_descriptors.overwrite(self.saved_wasm_custom_descriptors);
        }
        if self.saved_wasm_wide_arithmetic != V8_FLAGS.wasm_wide_arithmetic.value() {
            V8_FLAGS.wasm_wide_arithmetic.overwrite(self.saved_wasm_wide_arithmetic);
        }
        if self.saved_harmony_import_attributes != V8_FLAGS.harmony_import_attributes.value() {
            V8_FLAGS.harmony_import_attributes.overwrite(self.saved_harmony_import_attributes);
        }
        if self.saved_harmony_temporal != V8_FLAGS.harmony_temporal.value() {
            V8_FLAGS.harmony_temporal.overwrite(self.saved_harmony_temporal);
        }
        if self.saved_js_esm_ns_reexport != V8_FLAGS.js_esm_ns_reexport.value() {
            V8_FLAGS.js_esm_ns_reexport.overwrite(self.saved_js_esm_ns_reexport);
        }
        if self.saved_js_iterator_join != V8_FLAGS.js_iterator_join.value() {
            V8_FLAGS.js_iterator_join.overwrite(self.saved_js_iterator_join);
        }
        if self.saved_js_iterator_sequencing != V8_FLAGS.js_iterator_sequencing.value() {
            V8_FLAGS.js_iterator_sequencing.overwrite(self.saved_js_iterator_sequencing);
        }
        if self.saved_js_joint_iteration != V8_FLAGS.js_joint_iteration.value() {
            V8_FLAGS.js_joint_iteration.overwrite(self.saved_js_joint_iteration);
        }
        if self.saved_js_pr_3883 != V8_FLAGS.js_pr_3883.value() {
            V8_FLAGS.js_pr_3883.overwrite(self.saved_js_pr_3883);
        }
        if self.saved_js_iterator_includes != V8_FLAGS.js_iterator_includes.value() {
            V8_FLAGS.js_iterator_includes.overwrite(self.saved_js_iterator_includes);
        }
        if self.saved_js_import_text != V8_FLAGS.js_import_text.value() {
            V8_FLAGS.js_import_text.overwrite(self.saved_js_import_text);
        }
        if self.saved_wasm_legacy_eh != V8_FLAGS.wasm_legacy_eh.value() {
            V8_FLAGS.wasm_legacy_eh.overwrite(self.saved_wasm_legacy_eh);
        }
        if self.saved_wasm_revectorize != V8_FLAGS.wasm_revectorize.value() {
            V8_FLAGS.wasm_revectorize.overwrite(self.saved_wasm_revectorize);
        }
        if self.saved_sparkplug_plus != V8_FLAGS.sparkplug_plus.value() {
            V8_FLAGS.sparkplug_plus.overwrite(self.saved_sparkplug_plus);
        }
        if self.saved_homomorphic_ic != V8_FLAGS.homomorphic_ic.value() {
            V8_FLAGS.homomorphic_ic.overwrite(self.saved_homomorphic_ic);
        }
        if self.saved_code_cache_source_hash_sha256 != V8_FLAGS.code_cache_source_hash_sha256.value() {
            V8_FLAGS.code_cache_source_hash_sha256.overwrite(self.saved_code_cache_source_hash_sha256);
        }
        // Non-feature flags for WebAssembly.

        if self.saved_wasm_generic_wrapper != V8_FLAGS.wasm_generic_wrapper.value() {
            V8_FLAGS.wasm_generic_wrapper.overwrite(self.saved_wasm_generic_wrapper);
        }
        if self.saved_wasm_unsafe_fast_api_wrapper != V8_FLAGS.wasm_unsafe_fast_api_wrapper.value() {
            V8_FLAGS.wasm_unsafe_fast_api_wrapper.overwrite(self.saved_wasm_unsafe_fast_api_wrapper);
        }
        if self.saved_wasm_num_compilation_tasks != V8_FLAGS.wasm_num_compilation_tasks.value() {
            V8_FLAGS.wasm_num_compilation_tasks.overwrite(self.saved_wasm_num_compilation_tasks);
        }
        if self.saved_trace_wasm_offheap_memory != V8_FLAGS.trace_wasm_offheap_memory.value() {
            V8_FLAGS.trace_wasm_offheap_memory.overwrite(self.saved_trace_wasm_offheap_memory);
        }
        if self.saved_print_wasm_offheap_memory_size != V8_FLAGS.print_wasm_offheap_memory_size.value() {
            V8_FLAGS.print_wasm_offheap_memory_size.overwrite(self.saved_print_wasm_offheap_memory_size);
        }
        if self.saved_wasm_test_streaming != V8_FLAGS.wasm_test_streaming.value() {
            V8_FLAGS.wasm_test_streaming.overwrite(self.saved_wasm_test_streaming);
        }
        if self.saved_wasm_native_module_cache != V8_FLAGS.wasm_native_module_cache.value() {
            V8_FLAGS.wasm_native_module_cache.overwrite(self.saved_wasm_native_module_cache);
        }
        // The actual value used at runtime is clamped to kV8MaxWasmMemory{32,64}Pages.
        if self.saved_wasm_max_mem_pages != V8_FLAGS.wasm_max_mem_pages.value() {
            V8_FLAGS.wasm_max_mem_pages.overwrite(self.saved_wasm_max_mem_pages);
        }
        if self.saved_wasm_max_table_size != V8_FLAGS.wasm_max_table_size.value() {
            V8_FLAGS.wasm_max_table_size.overwrite(self.saved_wasm_max_table_size);
        }
        if self.saved_wasm_max_committed_code_mb != V8_FLAGS.wasm_max_committed_code_mb.value() {
            V8_FLAGS.wasm_max_committed_code_mb.overwrite(self.saved_wasm_max_committed_code_mb);
        }
        if self.saved_wasm_max_code_space_size_mb != V8_FLAGS.wasm_max_code_space_size_mb.value() {
            V8_FLAGS.wasm_max_code_space_size_mb.overwrite(self.saved_wasm_max_code_space_size_mb);
        }
        if self.saved_wasm_tier_up != V8_FLAGS.wasm_tier_up.value() {
            V8_FLAGS.wasm_tier_up.overwrite(self.saved_wasm_tier_up);
        }
        if self.saved_wasm_dynamic_tiering != V8_FLAGS.wasm_dynamic_tiering.value() {
            V8_FLAGS.wasm_dynamic_tiering.overwrite(self.saved_wasm_dynamic_tiering);
        }
        if self.saved_wasm_sync_tier_up != V8_FLAGS.wasm_sync_tier_up.value() {
            V8_FLAGS.wasm_sync_tier_up.overwrite(self.saved_wasm_sync_tier_up);
        }
        if self.saved_wasm_tiering_budget != V8_FLAGS.wasm_tiering_budget.value() {
            V8_FLAGS.wasm_tiering_budget.overwrite(self.saved_wasm_tiering_budget);
        }
        if self.saved_wasm_tiering_runs != V8_FLAGS.wasm_tiering_runs.value() {
            V8_FLAGS.wasm_tiering_runs.overwrite(self.saved_wasm_tiering_runs);
        }
        if self.saved_wasm_wrapper_tiering_budget != V8_FLAGS.wasm_wrapper_tiering_budget.value() {
            V8_FLAGS.wasm_wrapper_tiering_budget.overwrite(self.saved_wasm_wrapper_tiering_budget);
        }
        if self.saved_max_wasm_functions != V8_FLAGS.max_wasm_functions.value() {
            V8_FLAGS.max_wasm_functions.overwrite(self.saved_max_wasm_functions);
        }
        if self.saved_wasm_caching_threshold != V8_FLAGS.wasm_caching_threshold.value() {
            V8_FLAGS.wasm_caching_threshold.overwrite(self.saved_wasm_caching_threshold);
        }
        // Note: wasm_caching_hard_threshold should always be larger than
        // wasm_caching_threshold. If wasm_caching_timeout_ms is 0, the hard threshold
        // will be ignored.
        if self.saved_wasm_caching_hard_threshold != V8_FLAGS.wasm_caching_hard_threshold.value() {
            V8_FLAGS.wasm_caching_hard_threshold.overwrite(self.saved_wasm_caching_hard_threshold);
        }
        if self.saved_wasm_caching_timeout_ms != V8_FLAGS.wasm_caching_timeout_ms.value() {
            V8_FLAGS.wasm_caching_timeout_ms.overwrite(self.saved_wasm_caching_timeout_ms);
        }
        if self.saved_trace_wasm_compilation_times != V8_FLAGS.trace_wasm_compilation_times.value() {
            V8_FLAGS.trace_wasm_compilation_times.overwrite(self.saved_trace_wasm_compilation_times);
        }
        if self.saved_wasm_tier_up_filter != V8_FLAGS.wasm_tier_up_filter.value() {
            V8_FLAGS.wasm_tier_up_filter.overwrite(self.saved_wasm_tier_up_filter);
        }
        if self.saved_wasm_eager_tier_up_function != V8_FLAGS.wasm_eager_tier_up_function.value() {
            V8_FLAGS.wasm_eager_tier_up_function.overwrite(self.saved_wasm_eager_tier_up_function);
        }
        if self.saved_stress_wasm_stack_switching != V8_FLAGS.stress_wasm_stack_switching.value() {
            V8_FLAGS.stress_wasm_stack_switching.overwrite(self.saved_stress_wasm_stack_switching);
        }
        if self.saved_wasm_stack_switching_stack_size != V8_FLAGS.wasm_stack_switching_stack_size.value() {
            V8_FLAGS.wasm_stack_switching_stack_size.overwrite(self.saved_wasm_stack_switching_stack_size);
        }
        if self.saved_wasm_stack_pool_capacity_mb != V8_FLAGS.wasm_stack_pool_capacity_mb.value() {
            V8_FLAGS.wasm_stack_pool_capacity_mb.overwrite(self.saved_wasm_stack_pool_capacity_mb);
        }
        if self.saved_liftoff != V8_FLAGS.liftoff.value() {
            V8_FLAGS.liftoff.overwrite(self.saved_liftoff);
        }
        if self.saved_liftoff_only != V8_FLAGS.liftoff_only.value() {
            V8_FLAGS.liftoff_only.overwrite(self.saved_liftoff_only);
        }
        if self.saved_trace_wasm_memory != V8_FLAGS.trace_wasm_memory.value() {
            V8_FLAGS.trace_wasm_memory.overwrite(self.saved_trace_wasm_memory);
        }
        if self.saved_trace_wasm_globals != V8_FLAGS.trace_wasm_globals.value() {
            V8_FLAGS.trace_wasm_globals.overwrite(self.saved_trace_wasm_globals);
        }
        // Fuzzers use {wasm_tier_mask_for_testing} and {wasm_debug_mask_for_testing}
        // together with {liftoff} and {no_wasm_tier_up} to force some functions to be
        // compiled with TurboFan or for debug.
        if self.saved_wasm_tier_mask_for_testing != V8_FLAGS.wasm_tier_mask_for_testing.value() {
            V8_FLAGS.wasm_tier_mask_for_testing.overwrite(self.saved_wasm_tier_mask_for_testing);
        }
        if self.saved_wasm_debug_mask_for_testing != V8_FLAGS.wasm_debug_mask_for_testing.value() {
            V8_FLAGS.wasm_debug_mask_for_testing.overwrite(self.saved_wasm_debug_mask_for_testing);
        }
        if self.saved_wasm_pgo_to_file != V8_FLAGS.wasm_pgo_to_file.value() {
            V8_FLAGS.wasm_pgo_to_file.overwrite(self.saved_wasm_pgo_to_file);
        }
        if self.saved_wasm_pgo_from_file != V8_FLAGS.wasm_pgo_from_file.value() {
            V8_FLAGS.wasm_pgo_from_file.overwrite(self.saved_wasm_pgo_from_file);
        }
        if self.saved_dump_wasm_module_path != V8_FLAGS.dump_wasm_module_path.value() {
            V8_FLAGS.dump_wasm_module_path.overwrite(self.saved_dump_wasm_module_path);
        }
        if self.saved_wasm_fast_api != V8_FLAGS.wasm_fast_api.value() {
            V8_FLAGS.wasm_fast_api.overwrite(self.saved_wasm_fast_api);
        }
        if self.saved_wasm_assert_types != V8_FLAGS.wasm_assert_types.value() {
            V8_FLAGS.wasm_assert_types.overwrite(self.saved_wasm_assert_types);
        }
        if self.saved_wasm_deopt != V8_FLAGS.wasm_deopt.value() {
            V8_FLAGS.wasm_deopt.overwrite(self.saved_wasm_deopt);
        }
        // Note that this limit doesn't guarantee an upper bound, as e.g. with multiple
        // frames of the same function on the stack, many more deopts can happen.
        if self.saved_wasm_deopts_per_function_limit != V8_FLAGS.wasm_deopts_per_function_limit.value() {
            V8_FLAGS.wasm_deopts_per_function_limit.overwrite(self.saved_wasm_deopts_per_function_limit);
        }
        // Unsafe additions to the GC proposal for performance experiments.
        if self.saved_wasm_assume_ref_cast_succeeds != V8_FLAGS.wasm_assume_ref_cast_succeeds.value() {
            V8_FLAGS.wasm_assume_ref_cast_succeeds.overwrite(self.saved_wasm_assume_ref_cast_succeeds);
        }
        if self.saved_wasm_ref_cast_nop != V8_FLAGS.wasm_ref_cast_nop.value() {
            V8_FLAGS.wasm_ref_cast_nop.overwrite(self.saved_wasm_ref_cast_nop);
        }
        if self.saved_wasm_skip_null_checks != V8_FLAGS.wasm_skip_null_checks.value() {
            V8_FLAGS.wasm_skip_null_checks.overwrite(self.saved_wasm_skip_null_checks);
        }
        if self.saved_wasm_skip_bounds_checks != V8_FLAGS.wasm_skip_bounds_checks.value() {
            V8_FLAGS.wasm_skip_bounds_checks.overwrite(self.saved_wasm_skip_bounds_checks);
        }
        // Experimental variants of the Custom Descriptors prototype implementation.
        if self.saved_wasm_js_interop != V8_FLAGS.wasm_js_interop.value() {
            V8_FLAGS.wasm_js_interop.overwrite(self.saved_wasm_js_interop);
        }
        if self.saved_wasm_custom_descriptors_permitted != V8_FLAGS.wasm_custom_descriptors_permitted.value() {
            V8_FLAGS.wasm_custom_descriptors_permitted.overwrite(self.saved_wasm_custom_descriptors_permitted);
        }
        if self.saved_wasm_merged_descriptors != V8_FLAGS.wasm_merged_descriptors.value() {
            V8_FLAGS.wasm_merged_descriptors.overwrite(self.saved_wasm_merged_descriptors);
        }
        if self.saved_wasm_bounds_checks != V8_FLAGS.wasm_bounds_checks.value() {
            V8_FLAGS.wasm_bounds_checks.overwrite(self.saved_wasm_bounds_checks);
        }
        if self.saved_wasm_stack_checks != V8_FLAGS.wasm_stack_checks.value() {
            V8_FLAGS.wasm_stack_checks.overwrite(self.saved_wasm_stack_checks);
        }
        if self.saved_wasm_enforce_bounds_checks != V8_FLAGS.wasm_enforce_bounds_checks.value() {
            V8_FLAGS.wasm_enforce_bounds_checks.overwrite(self.saved_wasm_enforce_bounds_checks);
        }
        // The Arm architecture does not specify the results in memory of
        // partially-in-bound writes, which does not align with the wasm spec. This
        // affects when trap handlers can be used for OOB detection; however, Mac
        // systems with Apple silicon currently do provide trapping behaviour for
        // partially-out-of-bound writes, so we assume we can rely on that on MacOS,
        // since doing so provides better performance for writes.
        if self.saved_wasm_partial_oob_writes_are_noops != V8_FLAGS.wasm_partial_oob_writes_are_noops.value() {
            V8_FLAGS.wasm_partial_oob_writes_are_noops.overwrite(self.saved_wasm_partial_oob_writes_are_noops);
        }
        if self.saved_wasm_math_intrinsics != V8_FLAGS.wasm_math_intrinsics.value() {
            V8_FLAGS.wasm_math_intrinsics.overwrite(self.saved_wasm_math_intrinsics);
        }
        if self.saved_wasm_inlining != V8_FLAGS.wasm_inlining.value() {
            V8_FLAGS.wasm_inlining.overwrite(self.saved_wasm_inlining);
        }
        if self.saved_wasm_inlining_budget != V8_FLAGS.wasm_inlining_budget.value() {
            V8_FLAGS.wasm_inlining_budget.overwrite(self.saved_wasm_inlining_budget);
        }
        if self.saved_wasm_inlining_max_size != V8_FLAGS.wasm_inlining_max_size.value() {
            V8_FLAGS.wasm_inlining_max_size.overwrite(self.saved_wasm_inlining_max_size);
        }
        if self.saved_wasm_inlining_factor != V8_FLAGS.wasm_inlining_factor.value() {
            V8_FLAGS.wasm_inlining_factor.overwrite(self.saved_wasm_inlining_factor);
        }
        if self.saved_wasm_inlining_min_budget != V8_FLAGS.wasm_inlining_min_budget.value() {
            V8_FLAGS.wasm_inlining_min_budget.overwrite(self.saved_wasm_inlining_min_budget);
        }
        if self.saved_wasm_inlining_ignore_call_counts != V8_FLAGS.wasm_inlining_ignore_call_counts.value() {
            V8_FLAGS.wasm_inlining_ignore_call_counts.overwrite(self.saved_wasm_inlining_ignore_call_counts);
        }
        if self.saved_trace_wasm_inlining != V8_FLAGS.trace_wasm_inlining.value() {
            V8_FLAGS.trace_wasm_inlining.overwrite(self.saved_trace_wasm_inlining);
        }
        if self.saved_trace_wasm_typer != V8_FLAGS.trace_wasm_typer.value() {
            V8_FLAGS.trace_wasm_typer.overwrite(self.saved_trace_wasm_typer);
        }
        if self.saved_trace_wasm_simd_shuffle != V8_FLAGS.trace_wasm_simd_shuffle.value() {
            V8_FLAGS.trace_wasm_simd_shuffle.overwrite(self.saved_trace_wasm_simd_shuffle);
        }
        if self.saved_wasm_inlining_call_indirect != V8_FLAGS.wasm_inlining_call_indirect.value() {
            V8_FLAGS.wasm_inlining_call_indirect.overwrite(self.saved_wasm_inlining_call_indirect);
        }
        if self.saved_wasm_bulkmem_inlining != V8_FLAGS.wasm_bulkmem_inlining.value() {
            V8_FLAGS.wasm_bulkmem_inlining.overwrite(self.saved_wasm_bulkmem_inlining);
        }
        if self.saved_wasm_loop_unrolling != V8_FLAGS.wasm_loop_unrolling.value() {
            V8_FLAGS.wasm_loop_unrolling.overwrite(self.saved_wasm_loop_unrolling);
        }
        if self.saved_wasm_random_rescheduling != V8_FLAGS.wasm_random_rescheduling.value() {
            V8_FLAGS.wasm_random_rescheduling.overwrite(self.saved_wasm_random_rescheduling);
        }
        if self.saved_wasm_loop_peeling != V8_FLAGS.wasm_loop_peeling.value() {
            V8_FLAGS.wasm_loop_peeling.overwrite(self.saved_wasm_loop_peeling);
        }
        if self.saved_wasm_loop_peeling_max_size != V8_FLAGS.wasm_loop_peeling_max_size.value() {
            V8_FLAGS.wasm_loop_peeling_max_size.overwrite(self.saved_wasm_loop_peeling_max_size);
        }
        if self.saved_trace_wasm_loop_peeling != V8_FLAGS.trace_wasm_loop_peeling.value() {
            V8_FLAGS.trace_wasm_loop_peeling.overwrite(self.saved_trace_wasm_loop_peeling);
        }
        if self.saved_wasm_fuzzer_gen_test != V8_FLAGS.wasm_fuzzer_gen_test.value() {
            V8_FLAGS.wasm_fuzzer_gen_test.overwrite(self.saved_wasm_fuzzer_gen_test);
        }
        if self.saved_print_wasm_code != V8_FLAGS.print_wasm_code.value() {
            V8_FLAGS.print_wasm_code.overwrite(self.saved_print_wasm_code);
        }
        if self.saved_print_wasm_code_function_index != V8_FLAGS.print_wasm_code_function_index.value() {
            V8_FLAGS.print_wasm_code_function_index.overwrite(self.saved_print_wasm_code_function_index);
        }
        if self.saved_print_wasm_stub_code != V8_FLAGS.print_wasm_stub_code.value() {
            V8_FLAGS.print_wasm_stub_code.overwrite(self.saved_print_wasm_stub_code);
        }
        if self.saved_wasm_lazy_compilation != V8_FLAGS.wasm_lazy_compilation.value() {
            V8_FLAGS.wasm_lazy_compilation.overwrite(self.saved_wasm_lazy_compilation);
        }
        if self.saved_wasm_code_gc != V8_FLAGS.wasm_code_gc.value() {
            V8_FLAGS.wasm_code_gc.overwrite(self.saved_wasm_code_gc);
        }
        if self.saved_trace_wasm_code_gc != V8_FLAGS.trace_wasm_code_gc.value() {
            V8_FLAGS.trace_wasm_code_gc.overwrite(self.saved_trace_wasm_code_gc);
        }
        if self.saved_stress_wasm_code_gc != V8_FLAGS.stress_wasm_code_gc.value() {
            V8_FLAGS.stress_wasm_code_gc.overwrite(self.saved_stress_wasm_code_gc);
        }
        if self.saved_wasm_max_initial_code_space_reservation
            != V8_FLAGS.wasm_max_initial_code_space_reservation.value()
        {
            V8_FLAGS
                .wasm_max_initial_code_space_reservation
                .overwrite(self.saved_wasm_max_initial_code_space_reservation);
        }
        if self.saved_stress_wasm_memory_moving != V8_FLAGS.stress_wasm_memory_moving.value() {
            V8_FLAGS.stress_wasm_memory_moving.overwrite(self.saved_stress_wasm_memory_moving);
        }
        if self.saved_flush_liftoff_code != V8_FLAGS.flush_liftoff_code.value() {
            V8_FLAGS.flush_liftoff_code.overwrite(self.saved_flush_liftoff_code);
        }
        if self.saved_stress_branch_hinting != V8_FLAGS.stress_branch_hinting.value() {
            V8_FLAGS.stress_branch_hinting.overwrite(self.saved_stress_branch_hinting);
        }
        if self.saved_wasm_max_module_size != V8_FLAGS.wasm_max_module_size.value() {
            V8_FLAGS.wasm_max_module_size.overwrite(self.saved_wasm_max_module_size);
        }
        if self.saved_wasm_disassembly_max_mb != V8_FLAGS.wasm_disassembly_max_mb.value() {
            V8_FLAGS.wasm_disassembly_max_mb.overwrite(self.saved_wasm_disassembly_max_mb);
        }
        if self.saved_wasm_capi_thread_pool_size != V8_FLAGS.wasm_capi_thread_pool_size.value() {
            V8_FLAGS.wasm_capi_thread_pool_size.overwrite(self.saved_wasm_capi_thread_pool_size);
        }
        if self.saved_trace_wasm != V8_FLAGS.trace_wasm.value() {
            V8_FLAGS.trace_wasm.overwrite(self.saved_trace_wasm);
        }
        // Flags for WASM SIMD256 revectorize

        if self.saved_trace_wasm_revectorize != V8_FLAGS.trace_wasm_revectorize.value() {
            V8_FLAGS.trace_wasm_revectorize.overwrite(self.saved_trace_wasm_revectorize);
        }
        if self.saved_wasm_memory64_trap_handling != V8_FLAGS.wasm_memory64_trap_handling.value() {
            V8_FLAGS.wasm_memory64_trap_handling.overwrite(self.saved_wasm_memory64_trap_handling);
        }
        if self.saved_wasm_jitless_if_available_for_testing != V8_FLAGS.wasm_jitless_if_available_for_testing.value() {
            V8_FLAGS.wasm_jitless_if_available_for_testing.overwrite(self.saved_wasm_jitless_if_available_for_testing);
        }
        if self.saved_wasm_allow_mixed_eh_for_testing != V8_FLAGS.wasm_allow_mixed_eh_for_testing.value() {
            V8_FLAGS.wasm_allow_mixed_eh_for_testing.overwrite(self.saved_wasm_allow_mixed_eh_for_testing);
        }
        if self.saved_wasm_code_coverage != V8_FLAGS.wasm_code_coverage.value() {
            V8_FLAGS.wasm_code_coverage.overwrite(self.saved_wasm_code_coverage);
        }
        if self.saved_trace_wasm_compilation_hints != V8_FLAGS.trace_wasm_compilation_hints.value() {
            V8_FLAGS.trace_wasm_compilation_hints.overwrite(self.saved_trace_wasm_compilation_hints);
        }
        if self.saved_wasm_generate_compilation_hints != V8_FLAGS.wasm_generate_compilation_hints.value() {
            V8_FLAGS.wasm_generate_compilation_hints.overwrite(self.saved_wasm_generate_compilation_hints);
        }
        if self.saved_trace_wasm_generate_compilation_hints != V8_FLAGS.trace_wasm_generate_compilation_hints.value() {
            V8_FLAGS.trace_wasm_generate_compilation_hints.overwrite(self.saved_trace_wasm_generate_compilation_hints);
        }
        if self.saved_stress_sampling_allocation_profiler != V8_FLAGS.stress_sampling_allocation_profiler.value() {
            V8_FLAGS.stress_sampling_allocation_profiler.overwrite(self.saved_stress_sampling_allocation_profiler);
        }
        // Garbage collections flags.
        if self.saved_lazy_new_space_shrinking != V8_FLAGS.lazy_new_space_shrinking.value() {
            V8_FLAGS.lazy_new_space_shrinking.overwrite(self.saved_lazy_new_space_shrinking);
        }
        if self.saved_min_semi_space_size != V8_FLAGS.min_semi_space_size.value() {
            V8_FLAGS.min_semi_space_size.overwrite(self.saved_min_semi_space_size);
        }
        if self.saved_max_semi_space_size != V8_FLAGS.max_semi_space_size.value() {
            V8_FLAGS.max_semi_space_size.overwrite(self.saved_max_semi_space_size);
        }
        if self.saved_semi_space_growth_factor != V8_FLAGS.semi_space_growth_factor.value() {
            V8_FLAGS.semi_space_growth_factor.overwrite(self.saved_semi_space_growth_factor);
        }
        if self.saved_max_old_space_size != V8_FLAGS.max_old_space_size.value() {
            V8_FLAGS.max_old_space_size.overwrite(self.saved_max_old_space_size);
        }
        if self.saved_max_heap_size != V8_FLAGS.max_heap_size.value() {
            V8_FLAGS.max_heap_size.overwrite(self.saved_max_heap_size);
        }
        if self.saved_initial_heap_size != V8_FLAGS.initial_heap_size.value() {
            V8_FLAGS.initial_heap_size.overwrite(self.saved_initial_heap_size);
        }
        if self.saved_initial_old_space_size != V8_FLAGS.initial_old_space_size.value() {
            V8_FLAGS.initial_old_space_size.overwrite(self.saved_initial_old_space_size);
        }
        if self.saved_preconfigured_old_space_size != V8_FLAGS.preconfigured_old_space_size.value() {
            V8_FLAGS.preconfigured_old_space_size.overwrite(self.saved_preconfigured_old_space_size);
        }
        if self.saved_gc_global != V8_FLAGS.gc_global.value() {
            V8_FLAGS.gc_global.overwrite(self.saved_gc_global);
        }
        // TODO(12950): The next three flags only have an effect if
        // V8_ENABLE_ALLOCATION_TIMEOUT is set, so we should only define them in that
        // config. That currently breaks Node's parallel/test-domain-error-types test
        // though.
        if self.saved_random_gc_interval != V8_FLAGS.random_gc_interval.value() {
            V8_FLAGS.random_gc_interval.overwrite(self.saved_random_gc_interval);
        }
        if self.saved_gc_interval != V8_FLAGS.gc_interval.value() {
            V8_FLAGS.gc_interval.overwrite(self.saved_gc_interval);
        }
        if self.saved_cppgc_random_gc_interval != V8_FLAGS.cppgc_random_gc_interval.value() {
            V8_FLAGS.cppgc_random_gc_interval.overwrite(self.saved_cppgc_random_gc_interval);
        }
        if self.saved_dispatch_table_gc_interval != V8_FLAGS.dispatch_table_gc_interval.value() {
            V8_FLAGS.dispatch_table_gc_interval.overwrite(self.saved_dispatch_table_gc_interval);
        }
        if self.saved_retain_maps_for_n_gc != V8_FLAGS.retain_maps_for_n_gc.value() {
            V8_FLAGS.retain_maps_for_n_gc.overwrite(self.saved_retain_maps_for_n_gc);
        }
        if self.saved_trace_gc != V8_FLAGS.trace_gc.value() {
            V8_FLAGS.trace_gc.overwrite(self.saved_trace_gc);
        }
        if self.saved_trace_gc_nvp != V8_FLAGS.trace_gc_nvp.value() {
            V8_FLAGS.trace_gc_nvp.overwrite(self.saved_trace_gc_nvp);
        }
        if self.saved_trace_gc_ignore_scavenger != V8_FLAGS.trace_gc_ignore_scavenger.value() {
            V8_FLAGS.trace_gc_ignore_scavenger.overwrite(self.saved_trace_gc_ignore_scavenger);
        }
        if self.saved_trace_memory_reducer != V8_FLAGS.trace_memory_reducer.value() {
            V8_FLAGS.trace_memory_reducer.overwrite(self.saved_trace_memory_reducer);
        }
        if self.saved_trace_gc_verbose != V8_FLAGS.trace_gc_verbose.value() {
            V8_FLAGS.trace_gc_verbose.overwrite(self.saved_trace_gc_verbose);
        }
        if self.saved_trace_gc_freelists != V8_FLAGS.trace_gc_freelists.value() {
            V8_FLAGS.trace_gc_freelists.overwrite(self.saved_trace_gc_freelists);
        }
        if self.saved_trace_gc_freelists_verbose != V8_FLAGS.trace_gc_freelists_verbose.value() {
            V8_FLAGS.trace_gc_freelists_verbose.overwrite(self.saved_trace_gc_freelists_verbose);
        }
        if self.saved_trace_gc_heap_layout != V8_FLAGS.trace_gc_heap_layout.value() {
            V8_FLAGS.trace_gc_heap_layout.overwrite(self.saved_trace_gc_heap_layout);
        }
        if self.saved_trace_gc_heap_layout_ignore_minor_gc != V8_FLAGS.trace_gc_heap_layout_ignore_minor_gc.value() {
            V8_FLAGS.trace_gc_heap_layout_ignore_minor_gc.overwrite(self.saved_trace_gc_heap_layout_ignore_minor_gc);
        }
        if self.saved_trace_evacuation_candidates != V8_FLAGS.trace_evacuation_candidates.value() {
            V8_FLAGS.trace_evacuation_candidates.overwrite(self.saved_trace_evacuation_candidates);
        }
        if self.saved_trace_pending_allocations != V8_FLAGS.trace_pending_allocations.value() {
            V8_FLAGS.trace_pending_allocations.overwrite(self.saved_trace_pending_allocations);
        }
        if self.saved_trace_allocation_stack_interval != V8_FLAGS.trace_allocation_stack_interval.value() {
            V8_FLAGS.trace_allocation_stack_interval.overwrite(self.saved_trace_allocation_stack_interval);
        }
        if self.saved_trace_duplicate_threshold_kb != V8_FLAGS.trace_duplicate_threshold_kb.value() {
            V8_FLAGS.trace_duplicate_threshold_kb.overwrite(self.saved_trace_duplicate_threshold_kb);
        }
        if self.saved_trace_fragmentation != V8_FLAGS.trace_fragmentation.value() {
            V8_FLAGS.trace_fragmentation.overwrite(self.saved_trace_fragmentation);
        }
        if self.saved_trace_fragmentation_verbose != V8_FLAGS.trace_fragmentation_verbose.value() {
            V8_FLAGS.trace_fragmentation_verbose.overwrite(self.saved_trace_fragmentation_verbose);
        }
        if self.saved_minor_ms_trace_fragmentation != V8_FLAGS.minor_ms_trace_fragmentation.value() {
            V8_FLAGS.minor_ms_trace_fragmentation.overwrite(self.saved_minor_ms_trace_fragmentation);
        }
        if self.saved_trace_evacuation != V8_FLAGS.trace_evacuation.value() {
            V8_FLAGS.trace_evacuation.overwrite(self.saved_trace_evacuation);
        }
        if self.saved_trace_mutator_utilization != V8_FLAGS.trace_mutator_utilization.value() {
            V8_FLAGS.trace_mutator_utilization.overwrite(self.saved_trace_mutator_utilization);
        }
        if self.saved_incremental_marking != V8_FLAGS.incremental_marking.value() {
            V8_FLAGS.incremental_marking.overwrite(self.saved_incremental_marking);
        }
        if self.saved_incremental_marking_task != V8_FLAGS.incremental_marking_task.value() {
            V8_FLAGS.incremental_marking_task.overwrite(self.saved_incremental_marking_task);
        }
        if self.saved_incremental_marking_soft_trigger != V8_FLAGS.incremental_marking_soft_trigger.value() {
            V8_FLAGS.incremental_marking_soft_trigger.overwrite(self.saved_incremental_marking_soft_trigger);
        }
        if self.saved_incremental_marking_hard_trigger != V8_FLAGS.incremental_marking_hard_trigger.value() {
            V8_FLAGS.incremental_marking_hard_trigger.overwrite(self.saved_incremental_marking_hard_trigger);
        }
        if self.saved_incremental_marking_unified_schedule != V8_FLAGS.incremental_marking_unified_schedule.value() {
            V8_FLAGS.incremental_marking_unified_schedule.overwrite(self.saved_incremental_marking_unified_schedule);
        }
        if self.saved_trace_unmapper != V8_FLAGS.trace_unmapper.value() {
            V8_FLAGS.trace_unmapper.overwrite(self.saved_trace_unmapper);
        }
        if self.saved_parallel_scavenge != V8_FLAGS.parallel_scavenge.value() {
            V8_FLAGS.parallel_scavenge.overwrite(self.saved_parallel_scavenge);
        }
        if self.saved_minor_gc_task != V8_FLAGS.minor_gc_task.value() {
            V8_FLAGS.minor_gc_task.overwrite(self.saved_minor_gc_task);
        }
        if self.saved_minor_gc_task_trigger != V8_FLAGS.minor_gc_task_trigger.value() {
            V8_FLAGS.minor_gc_task_trigger.overwrite(self.saved_minor_gc_task_trigger);
        }
        if self.saved_minor_gc_task_with_lower_priority != V8_FLAGS.minor_gc_task_with_lower_priority.value() {
            V8_FLAGS.minor_gc_task_with_lower_priority.overwrite(self.saved_minor_gc_task_with_lower_priority);
        }
        if self.saved_trace_parallel_scavenge != V8_FLAGS.trace_parallel_scavenge.value() {
            V8_FLAGS.trace_parallel_scavenge.overwrite(self.saved_trace_parallel_scavenge);
        }
        if self.saved_cppgc_young_generation != V8_FLAGS.cppgc_young_generation.value() {
            V8_FLAGS.cppgc_young_generation.overwrite(self.saved_cppgc_young_generation);
        }
        if self.saved_optimize_gc_for_battery != V8_FLAGS.optimize_gc_for_battery.value() {
            V8_FLAGS.optimize_gc_for_battery.overwrite(self.saved_optimize_gc_for_battery);
        }
        if self.saved_concurrent_marking != V8_FLAGS.concurrent_marking.value() {
            V8_FLAGS.concurrent_marking.overwrite(self.saved_concurrent_marking);
        }
        if self.saved_concurrent_marking_max_worker_num != V8_FLAGS.concurrent_marking_max_worker_num.value() {
            V8_FLAGS.concurrent_marking_max_worker_num.overwrite(self.saved_concurrent_marking_max_worker_num);
        }
        if self.saved_concurrent_array_buffer_sweeping != V8_FLAGS.concurrent_array_buffer_sweeping.value() {
            V8_FLAGS.concurrent_array_buffer_sweeping.overwrite(self.saved_concurrent_array_buffer_sweeping);
        }
        if self.saved_stress_concurrent_allocation != V8_FLAGS.stress_concurrent_allocation.value() {
            V8_FLAGS.stress_concurrent_allocation.overwrite(self.saved_stress_concurrent_allocation);
        }
        if self.saved_parallel_marking != V8_FLAGS.parallel_marking.value() {
            V8_FLAGS.parallel_marking.overwrite(self.saved_parallel_marking);
        }
        if self.saved_ephemeron_fixpoint_iterations != V8_FLAGS.ephemeron_fixpoint_iterations.value() {
            V8_FLAGS.ephemeron_fixpoint_iterations.overwrite(self.saved_ephemeron_fixpoint_iterations);
        }
        if self.saved_trace_concurrent_marking != V8_FLAGS.trace_concurrent_marking.value() {
            V8_FLAGS.trace_concurrent_marking.overwrite(self.saved_trace_concurrent_marking);
        }
        if self.saved_concurrent_sweeping != V8_FLAGS.concurrent_sweeping.value() {
            V8_FLAGS.concurrent_sweeping.overwrite(self.saved_concurrent_sweeping);
        }
        if self.saved_parallel_compaction != V8_FLAGS.parallel_compaction.value() {
            V8_FLAGS.parallel_compaction.overwrite(self.saved_parallel_compaction);
        }
        if self.saved_parallel_pointer_update != V8_FLAGS.parallel_pointer_update.value() {
            V8_FLAGS.parallel_pointer_update.overwrite(self.saved_parallel_pointer_update);
        }
        if self.saved_parallel_gc_clearing != V8_FLAGS.parallel_gc_clearing.value() {
            V8_FLAGS.parallel_gc_clearing.overwrite(self.saved_parallel_gc_clearing);
        }
        if self.saved_detect_ineffective_gcs_near_heap_limit != V8_FLAGS.detect_ineffective_gcs_near_heap_limit.value()
        {
            V8_FLAGS
                .detect_ineffective_gcs_near_heap_limit
                .overwrite(self.saved_detect_ineffective_gcs_near_heap_limit);
        }
        if self.saved_enforce_global_heap_limit != V8_FLAGS.enforce_global_heap_limit.value() {
            V8_FLAGS.enforce_global_heap_limit.overwrite(self.saved_enforce_global_heap_limit);
        }
        // Since the maximum v8_limit is 4Gb, this aligns with
        // ArrayBuffer::MAX_BYTE_LENGTH.
        if self.saved_maximum_global_heap_limit_factor != V8_FLAGS.maximum_global_heap_limit_factor.value() {
            V8_FLAGS.maximum_global_heap_limit_factor.overwrite(self.saved_maximum_global_heap_limit_factor);
        }
        if self.saved_ineffective_gc_size_threshold != V8_FLAGS.ineffective_gc_size_threshold.value() {
            V8_FLAGS.ineffective_gc_size_threshold.overwrite(self.saved_ineffective_gc_size_threshold);
        }
        if self.saved_ineffective_gc_mutator_utilization_threshold
            != V8_FLAGS.ineffective_gc_mutator_utilization_threshold.value()
        {
            V8_FLAGS
                .ineffective_gc_mutator_utilization_threshold
                .overwrite(self.saved_ineffective_gc_mutator_utilization_threshold);
        }
        if self.saved_trace_incremental_marking != V8_FLAGS.trace_incremental_marking.value() {
            V8_FLAGS.trace_incremental_marking.overwrite(self.saved_trace_incremental_marking);
        }
        if self.saved_print_gc_clearing_dependency_graph != V8_FLAGS.print_gc_clearing_dependency_graph.value() {
            V8_FLAGS.print_gc_clearing_dependency_graph.overwrite(self.saved_print_gc_clearing_dependency_graph);
        }
        if self.saved_trace_stress_marking != V8_FLAGS.trace_stress_marking.value() {
            V8_FLAGS.trace_stress_marking.overwrite(self.saved_trace_stress_marking);
        }
        if self.saved_trace_stress_scavenge != V8_FLAGS.trace_stress_scavenge.value() {
            V8_FLAGS.trace_stress_scavenge.overwrite(self.saved_trace_stress_scavenge);
        }
        if self.saved_track_gc_object_stats != V8_FLAGS.track_gc_object_stats.value() {
            V8_FLAGS.track_gc_object_stats.overwrite(self.saved_track_gc_object_stats);
        }
        if self.saved_trace_gc_object_stats != V8_FLAGS.trace_gc_object_stats.value() {
            V8_FLAGS.trace_gc_object_stats.overwrite(self.saved_trace_gc_object_stats);
        }
        if self.saved_trace_zone_stats != V8_FLAGS.trace_zone_stats.value() {
            V8_FLAGS.trace_zone_stats.overwrite(self.saved_trace_zone_stats);
        }
        if self.saved_zone_stats_tolerance != V8_FLAGS.zone_stats_tolerance.value() {
            V8_FLAGS.zone_stats_tolerance.overwrite(self.saved_zone_stats_tolerance);
        }
        if self.saved_trace_zone_type_stats != V8_FLAGS.trace_zone_type_stats.value() {
            V8_FLAGS.trace_zone_type_stats.overwrite(self.saved_trace_zone_type_stats);
        }
        if self.saved_gc_stats != V8_FLAGS.gc_stats.value() {
            V8_FLAGS.gc_stats.overwrite(self.saved_gc_stats);
        }
        if self.saved_trace_gc_object_stats_all_objects != V8_FLAGS.trace_gc_object_stats_all_objects.value() {
            V8_FLAGS.trace_gc_object_stats_all_objects.overwrite(self.saved_trace_gc_object_stats_all_objects);
        }
        if self.saved_track_detached_contexts != V8_FLAGS.track_detached_contexts.value() {
            V8_FLAGS.track_detached_contexts.overwrite(self.saved_track_detached_contexts);
        }
        if self.saved_trace_detached_contexts != V8_FLAGS.trace_detached_contexts.value() {
            V8_FLAGS.trace_detached_contexts.overwrite(self.saved_trace_detached_contexts);
        }
        if self.saved_safepoint_bump_qos_class != V8_FLAGS.safepoint_bump_qos_class.value() {
            V8_FLAGS.safepoint_bump_qos_class.overwrite(self.saved_safepoint_bump_qos_class);
        }
        if self.saved_freeze_forces_marking_finalization != V8_FLAGS.freeze_forces_marking_finalization.value() {
            V8_FLAGS.freeze_forces_marking_finalization.overwrite(self.saved_freeze_forces_marking_finalization);
        }
        if self.saved_move_object_start != V8_FLAGS.move_object_start.value() {
            V8_FLAGS.move_object_start.overwrite(self.saved_move_object_start);
        }
        if self.saved_memory_reducer != V8_FLAGS.memory_reducer.value() {
            V8_FLAGS.memory_reducer.overwrite(self.saved_memory_reducer);
        }
        if self.saved_memory_reducer_for_small_heaps != V8_FLAGS.memory_reducer_for_small_heaps.value() {
            V8_FLAGS.memory_reducer_for_small_heaps.overwrite(self.saved_memory_reducer_for_small_heaps);
        }
        if self.saved_memory_reducer_gc_count != V8_FLAGS.memory_reducer_gc_count.value() {
            V8_FLAGS.memory_reducer_gc_count.overwrite(self.saved_memory_reducer_gc_count);
        }
        if self.saved_memory_reducer_delay_ms != V8_FLAGS.memory_reducer_delay_ms.value() {
            V8_FLAGS.memory_reducer_delay_ms.overwrite(self.saved_memory_reducer_delay_ms);
        }
        if self.saved_gc_memory_reducer_start_delay_ms != V8_FLAGS.gc_memory_reducer_start_delay_ms.value() {
            V8_FLAGS.gc_memory_reducer_start_delay_ms.overwrite(self.saved_gc_memory_reducer_start_delay_ms);
        }
        if self.saved_memory_reducer_limit_based != V8_FLAGS.memory_reducer_limit_based.value() {
            V8_FLAGS.memory_reducer_limit_based.overwrite(self.saved_memory_reducer_limit_based);
        }
        if self.saved_external_memory_max_growing_factor != V8_FLAGS.external_memory_max_growing_factor.value() {
            V8_FLAGS.external_memory_max_growing_factor.overwrite(self.saved_external_memory_max_growing_factor);
        }
        if self.saved_external_memory_max_reasonable_size != V8_FLAGS.external_memory_max_reasonable_size.value() {
            V8_FLAGS.external_memory_max_reasonable_size.overwrite(self.saved_external_memory_max_reasonable_size);
        }
        if self.saved_sqrt_allocation_limits != V8_FLAGS.sqrt_allocation_limits.value() {
            V8_FLAGS.sqrt_allocation_limits.overwrite(self.saved_sqrt_allocation_limits);
        }
        if self.saved_sqrt_allocation_limits_factor != V8_FLAGS.sqrt_allocation_limits_factor.value() {
            V8_FLAGS.sqrt_allocation_limits_factor.overwrite(self.saved_sqrt_allocation_limits_factor);
        }
        if self.saved_sqrt_allocation_limits_slow_factor != V8_FLAGS.sqrt_allocation_limits_slow_factor.value() {
            V8_FLAGS.sqrt_allocation_limits_slow_factor.overwrite(self.saved_sqrt_allocation_limits_slow_factor);
        }
        if self.saved_sqrt_allocation_limits_minimal_factor != V8_FLAGS.sqrt_allocation_limits_minimal_factor.value() {
            V8_FLAGS.sqrt_allocation_limits_minimal_factor.overwrite(self.saved_sqrt_allocation_limits_minimal_factor);
        }
        if self.saved_sqrt_allocation_limits_min_growing_factor
            != V8_FLAGS.sqrt_allocation_limits_min_growing_factor.value()
        {
            V8_FLAGS
                .sqrt_allocation_limits_min_growing_factor
                .overwrite(self.saved_sqrt_allocation_limits_min_growing_factor);
        }
        if self.saved_sqrt_allocation_limits_max_growing_factor
            != V8_FLAGS.sqrt_allocation_limits_max_growing_factor.value()
        {
            V8_FLAGS
                .sqrt_allocation_limits_max_growing_factor
                .overwrite(self.saved_sqrt_allocation_limits_max_growing_factor);
        }
        if self.saved_gc_speed_uses_counters != V8_FLAGS.gc_speed_uses_counters.value() {
            V8_FLAGS.gc_speed_uses_counters.overwrite(self.saved_gc_speed_uses_counters);
        }
        if self.saved_heap_growing_percent != V8_FLAGS.heap_growing_percent.value() {
            V8_FLAGS.heap_growing_percent.overwrite(self.saved_heap_growing_percent);
        }
        if self.saved_v8_os_page_size != V8_FLAGS.v8_os_page_size.value() {
            V8_FLAGS.v8_os_page_size.overwrite(self.saved_v8_os_page_size);
        }
        if self.saved_allocation_buffer_parking != V8_FLAGS.allocation_buffer_parking.value() {
            V8_FLAGS.allocation_buffer_parking.overwrite(self.saved_allocation_buffer_parking);
        }
        if self.saved_compact != V8_FLAGS.compact.value() {
            V8_FLAGS.compact.overwrite(self.saved_compact);
        }
        if self.saved_compact_code_space != V8_FLAGS.compact_code_space.value() {
            V8_FLAGS.compact_code_space.overwrite(self.saved_compact_code_space);
        }
        if self.saved_compact_on_every_full_gc != V8_FLAGS.compact_on_every_full_gc.value() {
            V8_FLAGS.compact_on_every_full_gc.overwrite(self.saved_compact_on_every_full_gc);
        }
        if self.saved_compaction_on_regular_gcs != V8_FLAGS.compaction_on_regular_gcs.value() {
            V8_FLAGS.compaction_on_regular_gcs.overwrite(self.saved_compaction_on_regular_gcs);
        }
        if self.saved_compact_with_stack != V8_FLAGS.compact_with_stack.value() {
            V8_FLAGS.compact_with_stack.overwrite(self.saved_compact_with_stack);
        }
        if self.saved_compaction_max_evacuated_bytes_mb != V8_FLAGS.compaction_max_evacuated_bytes_mb.value() {
            V8_FLAGS.compaction_max_evacuated_bytes_mb.overwrite(self.saved_compaction_max_evacuated_bytes_mb);
        }
        if self.saved_compaction_max_evacuated_bytes_mb_for_reduce_memory
            != V8_FLAGS.compaction_max_evacuated_bytes_mb_for_reduce_memory.value()
        {
            V8_FLAGS
                .compaction_max_evacuated_bytes_mb_for_reduce_memory
                .overwrite(self.saved_compaction_max_evacuated_bytes_mb_for_reduce_memory);
        }
        if self.saved_compaction_max_evacuated_bytes_mb_for_optimize_memory
            != V8_FLAGS.compaction_max_evacuated_bytes_mb_for_optimize_memory.value()
        {
            V8_FLAGS
                .compaction_max_evacuated_bytes_mb_for_optimize_memory
                .overwrite(self.saved_compaction_max_evacuated_bytes_mb_for_optimize_memory);
        }
        if self.saved_compaction_target_fragmentation_percent_for_reduce_memory
            != V8_FLAGS.compaction_target_fragmentation_percent_for_reduce_memory.value()
        {
            V8_FLAGS
                .compaction_target_fragmentation_percent_for_reduce_memory
                .overwrite(self.saved_compaction_target_fragmentation_percent_for_reduce_memory);
        }
        if self.saved_compaction_target_fragmentation_percent_for_optimize_memory
            != V8_FLAGS.compaction_target_fragmentation_percent_for_optimize_memory.value()
        {
            V8_FLAGS
                .compaction_target_fragmentation_percent_for_optimize_memory
                .overwrite(self.saved_compaction_target_fragmentation_percent_for_optimize_memory);
        }
        if self.saved_shortcut_strings_with_stack != V8_FLAGS.shortcut_strings_with_stack.value() {
            V8_FLAGS.shortcut_strings_with_stack.overwrite(self.saved_shortcut_strings_with_stack);
        }
        if self.saved_stress_compaction != V8_FLAGS.stress_compaction.value() {
            V8_FLAGS.stress_compaction.overwrite(self.saved_stress_compaction);
        }
        if self.saved_resize_large_object != V8_FLAGS.resize_large_object.value() {
            V8_FLAGS.resize_large_object.overwrite(self.saved_resize_large_object);
        }
        if self.saved_stress_compaction_random != V8_FLAGS.stress_compaction_random.value() {
            V8_FLAGS.stress_compaction_random.overwrite(self.saved_stress_compaction_random);
        }
        if self.saved_stress_descriptor_array_trimming != V8_FLAGS.stress_descriptor_array_trimming.value() {
            V8_FLAGS.stress_descriptor_array_trimming.overwrite(self.saved_stress_descriptor_array_trimming);
        }
        if self.saved_flush_baseline_code != V8_FLAGS.flush_baseline_code.value() {
            V8_FLAGS.flush_baseline_code.overwrite(self.saved_flush_baseline_code);
        }
        if self.saved_flush_bytecode != V8_FLAGS.flush_bytecode.value() {
            V8_FLAGS.flush_bytecode.overwrite(self.saved_flush_bytecode);
        }
        if self.saved_bytecode_old_time != V8_FLAGS.bytecode_old_time.value() {
            V8_FLAGS.bytecode_old_time.overwrite(self.saved_bytecode_old_time);
        }
        if self.saved_stress_flush_code != V8_FLAGS.stress_flush_code.value() {
            V8_FLAGS.stress_flush_code.overwrite(self.saved_stress_flush_code);
        }
        if self.saved_trace_flush_code != V8_FLAGS.trace_flush_code.value() {
            V8_FLAGS.trace_flush_code.overwrite(self.saved_trace_flush_code);
        }
        if self.saved_use_marking_progress_bar != V8_FLAGS.use_marking_progress_bar.value() {
            V8_FLAGS.use_marking_progress_bar.overwrite(self.saved_use_marking_progress_bar);
        }
        if self.saved_fixed_margin_for_input_handling != V8_FLAGS.fixed_margin_for_input_handling.value() {
            V8_FLAGS.fixed_margin_for_input_handling.overwrite(self.saved_fixed_margin_for_input_handling);
        }
        if self.saved_optimize_for_input_handling != V8_FLAGS.optimize_for_input_handling.value() {
            V8_FLAGS.optimize_for_input_handling.overwrite(self.saved_optimize_for_input_handling);
        }
        if self.saved_stress_per_context_marking_worklist != V8_FLAGS.stress_per_context_marking_worklist.value() {
            V8_FLAGS.stress_per_context_marking_worklist.overwrite(self.saved_stress_per_context_marking_worklist);
        }
        if self.saved_stress_incremental_marking != V8_FLAGS.stress_incremental_marking.value() {
            V8_FLAGS.stress_incremental_marking.overwrite(self.saved_stress_incremental_marking);
        }
        if self.saved_memory_pool != V8_FLAGS.memory_pool.value() {
            V8_FLAGS.memory_pool.overwrite(self.saved_memory_pool);
        }
        if self.saved_memory_pool_share_memory_on_teardown != V8_FLAGS.memory_pool_share_memory_on_teardown.value() {
            V8_FLAGS.memory_pool_share_memory_on_teardown.overwrite(self.saved_memory_pool_share_memory_on_teardown);
        }
        if self.saved_memory_pool_release_on_malloc_failures != V8_FLAGS.memory_pool_release_on_malloc_failures.value()
        {
            V8_FLAGS
                .memory_pool_release_on_malloc_failures
                .overwrite(self.saved_memory_pool_release_on_malloc_failures);
        }
        if self.saved_memory_pool_timeout != V8_FLAGS.memory_pool_timeout.value() {
            V8_FLAGS.memory_pool_timeout.overwrite(self.saved_memory_pool_timeout);
        }
        if self.saved_large_page_pool != V8_FLAGS.large_page_pool.value() {
            V8_FLAGS.large_page_pool.overwrite(self.saved_large_page_pool);
        }
        if self.saved_max_large_page_pool_size != V8_FLAGS.max_large_page_pool_size.value() {
            V8_FLAGS.max_large_page_pool_size.overwrite(self.saved_max_large_page_pool_size);
        }
        if self.saved_max_zone_pool_size != V8_FLAGS.max_zone_pool_size.value() {
            V8_FLAGS.max_zone_pool_size.overwrite(self.saved_max_zone_pool_size);
        }
        if self.saved_managed_zone_memory != V8_FLAGS.managed_zone_memory.value() {
            V8_FLAGS.managed_zone_memory.overwrite(self.saved_managed_zone_memory);
        }
        if self.saved_managed_zone_memory_for_isolate_independent_memory
            != V8_FLAGS.managed_zone_memory_for_isolate_independent_memory.value()
        {
            V8_FLAGS
                .managed_zone_memory_for_isolate_independent_memory
                .overwrite(self.saved_managed_zone_memory_for_isolate_independent_memory);
        }
        if self.saved_prepare_pages != V8_FLAGS.prepare_pages.value() {
            V8_FLAGS.prepare_pages.overwrite(self.saved_prepare_pages);
        }
        if self.saved_fuzzer_gc_analysis != V8_FLAGS.fuzzer_gc_analysis.value() {
            V8_FLAGS.fuzzer_gc_analysis.overwrite(self.saved_fuzzer_gc_analysis);
        }
        if self.saved_stress_marking != V8_FLAGS.stress_marking.value() {
            V8_FLAGS.stress_marking.overwrite(self.saved_stress_marking);
        }
        if self.saved_stress_scavenge != V8_FLAGS.stress_scavenge.value() {
            V8_FLAGS.stress_scavenge.overwrite(self.saved_stress_scavenge);
        }
        if self.saved_reclaim_unmodified_wrappers != V8_FLAGS.reclaim_unmodified_wrappers.value() {
            V8_FLAGS.reclaim_unmodified_wrappers.overwrite(self.saved_reclaim_unmodified_wrappers);
        }
        if self.saved_parallel_reclaim_unmodified_wrappers != V8_FLAGS.parallel_reclaim_unmodified_wrappers.value() {
            V8_FLAGS.parallel_reclaim_unmodified_wrappers.overwrite(self.saved_parallel_reclaim_unmodified_wrappers);
        }
        if self.saved_concurrent_marking_high_priority_threads
            != V8_FLAGS.concurrent_marking_high_priority_threads.value()
        {
            V8_FLAGS
                .concurrent_marking_high_priority_threads
                .overwrite(self.saved_concurrent_marking_high_priority_threads);
        }
        if self.saved_disable_abortjs != V8_FLAGS.disable_abortjs.value() {
            V8_FLAGS.disable_abortjs.overwrite(self.saved_disable_abortjs);
        }
        if self.saved_randomize_all_allocations != V8_FLAGS.randomize_all_allocations.value() {
            V8_FLAGS.randomize_all_allocations.overwrite(self.saved_randomize_all_allocations);
        }
        if self.saved_manual_evacuation_candidates_selection != V8_FLAGS.manual_evacuation_candidates_selection.value()
        {
            V8_FLAGS
                .manual_evacuation_candidates_selection
                .overwrite(self.saved_manual_evacuation_candidates_selection);
        }
        if self.saved_clear_free_memory != V8_FLAGS.clear_free_memory.value() {
            V8_FLAGS.clear_free_memory.overwrite(self.saved_clear_free_memory);
        }
        if self.saved_idle_gc_on_context_disposal != V8_FLAGS.idle_gc_on_context_disposal.value() {
            V8_FLAGS.idle_gc_on_context_disposal.overwrite(self.saved_idle_gc_on_context_disposal);
        }
        if self.saved_trace_context_disposal != V8_FLAGS.trace_context_disposal.value() {
            V8_FLAGS.trace_context_disposal.overwrite(self.saved_trace_context_disposal);
        }
        // v8::CppHeap flags that allow fine-grained control of how C++ memory is
        // reclaimed in the garbage collector.
        if self.saved_cppheap_incremental_marking != V8_FLAGS.cppheap_incremental_marking.value() {
            V8_FLAGS.cppheap_incremental_marking.overwrite(self.saved_cppheap_incremental_marking);
        }
        if self.saved_cppheap_concurrent_marking != V8_FLAGS.cppheap_concurrent_marking.value() {
            V8_FLAGS.cppheap_concurrent_marking.overwrite(self.saved_cppheap_concurrent_marking);
        }
        if self.saved_memory_balancer != V8_FLAGS.memory_balancer.value() {
            V8_FLAGS.memory_balancer.overwrite(self.saved_memory_balancer);
        }
        if self.saved_memory_balancer_c_value != V8_FLAGS.memory_balancer_c_value.value() {
            V8_FLAGS.memory_balancer_c_value.overwrite(self.saved_memory_balancer_c_value);
        }
        if self.saved_trace_memory_balancer != V8_FLAGS.trace_memory_balancer.value() {
            V8_FLAGS.trace_memory_balancer.overwrite(self.saved_trace_memory_balancer);
        }
        if self.saved_enable_sse3 != V8_FLAGS.enable_sse3.value() {
            V8_FLAGS.enable_sse3.overwrite(self.saved_enable_sse3);
        }
        if self.saved_enable_ssse3 != V8_FLAGS.enable_ssse3.value() {
            V8_FLAGS.enable_ssse3.overwrite(self.saved_enable_ssse3);
        }
        if self.saved_enable_sse4_1 != V8_FLAGS.enable_sse4_1.value() {
            V8_FLAGS.enable_sse4_1.overwrite(self.saved_enable_sse4_1);
        }
        if self.saved_enable_sse4_2 != V8_FLAGS.enable_sse4_2.value() {
            V8_FLAGS.enable_sse4_2.overwrite(self.saved_enable_sse4_2);
        }
        if self.saved_enable_sahf != V8_FLAGS.enable_sahf.value() {
            V8_FLAGS.enable_sahf.overwrite(self.saved_enable_sahf);
        }
        if self.saved_enable_avx != V8_FLAGS.enable_avx.value() {
            V8_FLAGS.enable_avx.overwrite(self.saved_enable_avx);
        }
        if self.saved_enable_avx2 != V8_FLAGS.enable_avx2.value() {
            V8_FLAGS.enable_avx2.overwrite(self.saved_enable_avx2);
        }
        if self.saved_enable_avx_vnni != V8_FLAGS.enable_avx_vnni.value() {
            V8_FLAGS.enable_avx_vnni.overwrite(self.saved_enable_avx_vnni);
        }
        if self.saved_enable_avx_vnni_int8 != V8_FLAGS.enable_avx_vnni_int8.value() {
            V8_FLAGS.enable_avx_vnni_int8.overwrite(self.saved_enable_avx_vnni_int8);
        }
        if self.saved_enable_fma3 != V8_FLAGS.enable_fma3.value() {
            V8_FLAGS.enable_fma3.overwrite(self.saved_enable_fma3);
        }
        if self.saved_enable_f16c != V8_FLAGS.enable_f16c.value() {
            V8_FLAGS.enable_f16c.overwrite(self.saved_enable_f16c);
        }
        if self.saved_enable_bmi1 != V8_FLAGS.enable_bmi1.value() {
            V8_FLAGS.enable_bmi1.overwrite(self.saved_enable_bmi1);
        }
        if self.saved_enable_bmi2 != V8_FLAGS.enable_bmi2.value() {
            V8_FLAGS.enable_bmi2.overwrite(self.saved_enable_bmi2);
        }
        if self.saved_enable_lzcnt != V8_FLAGS.enable_lzcnt.value() {
            V8_FLAGS.enable_lzcnt.overwrite(self.saved_enable_lzcnt);
        }
        if self.saved_enable_popcnt != V8_FLAGS.enable_popcnt.value() {
            V8_FLAGS.enable_popcnt.overwrite(self.saved_enable_popcnt);
        }
        if self.saved_arm_arch != V8_FLAGS.arm_arch.value() {
            V8_FLAGS.arm_arch.overwrite(self.saved_arm_arch);
        }
        if self.saved_force_long_branches != V8_FLAGS.force_long_branches.value() {
            V8_FLAGS.force_long_branches.overwrite(self.saved_force_long_branches);
        }
        if self.saved_mcpu != V8_FLAGS.mcpu.value() {
            V8_FLAGS.mcpu.overwrite(self.saved_mcpu);
        }
        if self.saved_partial_constant_pool != V8_FLAGS.partial_constant_pool.value() {
            V8_FLAGS.partial_constant_pool.overwrite(self.saved_partial_constant_pool);
        }
        if self.saved_sim_arm64_optional_features != V8_FLAGS.sim_arm64_optional_features.value() {
            V8_FLAGS.sim_arm64_optional_features.overwrite(self.saved_sim_arm64_optional_features);
        }
        if self.saved_sim_arm64_tbi != V8_FLAGS.sim_arm64_tbi.value() {
            V8_FLAGS.sim_arm64_tbi.overwrite(self.saved_sim_arm64_tbi);
        }
        if self.saved_intel_jcc_erratum_mitigation != V8_FLAGS.intel_jcc_erratum_mitigation.value() {
            V8_FLAGS.intel_jcc_erratum_mitigation.overwrite(self.saved_intel_jcc_erratum_mitigation);
        }
        // Controlling source positions for Torque/CSA code.
        if self.saved_enable_source_at_csa_bind != V8_FLAGS.enable_source_at_csa_bind.value() {
            V8_FLAGS.enable_source_at_csa_bind.overwrite(self.saved_enable_source_at_csa_bind);
        }
        // Deprecated ARM flags (replaced by arm_arch).
        if ne_bool(self.saved_enable_armv7.p(), Ptr::to(&mut V8_FLAGS.enable_armv7.value())) {
            V8_FLAGS.enable_armv7.overwrite(self.saved_enable_armv7);
        }
        if ne_bool(self.saved_enable_vfp3.p(), Ptr::to(&mut V8_FLAGS.enable_vfp3.value())) {
            V8_FLAGS.enable_vfp3.overwrite(self.saved_enable_vfp3);
        }
        if ne_bool(self.saved_enable_32dregs.p(), Ptr::to(&mut V8_FLAGS.enable_32dregs.value())) {
            V8_FLAGS.enable_32dregs.overwrite(self.saved_enable_32dregs);
        }
        if ne_bool(self.saved_enable_neon.p(), Ptr::to(&mut V8_FLAGS.enable_neon.value())) {
            V8_FLAGS.enable_neon.overwrite(self.saved_enable_neon);
        }
        if ne_bool(self.saved_enable_sudiv.p(), Ptr::to(&mut V8_FLAGS.enable_sudiv.value())) {
            V8_FLAGS.enable_sudiv.overwrite(self.saved_enable_sudiv);
        }
        if ne_bool(self.saved_enable_armv8.p(), Ptr::to(&mut V8_FLAGS.enable_armv8.value())) {
            V8_FLAGS.enable_armv8.overwrite(self.saved_enable_armv8);
        }
        // regexp-macro-assembler-*.cc
        if self.saved_enable_regexp_unaligned_accesses != V8_FLAGS.enable_regexp_unaligned_accesses.value() {
            V8_FLAGS.enable_regexp_unaligned_accesses.overwrite(self.saved_enable_regexp_unaligned_accesses);
        }
        // api.cc
        if self.saved_script_streaming != V8_FLAGS.script_streaming.value() {
            V8_FLAGS.script_streaming.overwrite(self.saved_script_streaming);
        }
        if self.saved_stress_background_compile != V8_FLAGS.stress_background_compile.value() {
            V8_FLAGS.stress_background_compile.overwrite(self.saved_stress_background_compile);
        }
        if self.saved_concurrent_cache_deserialization != V8_FLAGS.concurrent_cache_deserialization.value() {
            V8_FLAGS.concurrent_cache_deserialization.overwrite(self.saved_concurrent_cache_deserialization);
        }
        if self.saved_merge_background_deserialized_script_with_compilation_cache
            != V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.value()
        {
            V8_FLAGS
                .merge_background_deserialized_script_with_compilation_cache
                .overwrite(self.saved_merge_background_deserialized_script_with_compilation_cache);
        }
        if self.saved_verify_code_merge != V8_FLAGS.verify_code_merge.value() {
            V8_FLAGS.verify_code_merge.overwrite(self.saved_verify_code_merge);
        }
        // bootstrapper.cc
        if self.saved_expose_gc != V8_FLAGS.expose_gc.value() {
            V8_FLAGS.expose_gc.overwrite(self.saved_expose_gc);
        }
        if self.saved_expose_gc_as != V8_FLAGS.expose_gc_as.value() {
            V8_FLAGS.expose_gc_as.overwrite(self.saved_expose_gc_as);
        }
        if self.saved_expose_externalize_string != V8_FLAGS.expose_externalize_string.value() {
            V8_FLAGS.expose_externalize_string.overwrite(self.saved_expose_externalize_string);
        }
        if self.saved_expose_statistics != V8_FLAGS.expose_statistics.value() {
            V8_FLAGS.expose_statistics.overwrite(self.saved_expose_statistics);
        }
        if self.saved_expose_trigger_failure != V8_FLAGS.expose_trigger_failure.value() {
            V8_FLAGS.expose_trigger_failure.overwrite(self.saved_expose_trigger_failure);
        }
        if self.saved_stack_trace_limit != V8_FLAGS.stack_trace_limit.value() {
            V8_FLAGS.stack_trace_limit.overwrite(self.saved_stack_trace_limit);
        }
        if self.saved_builtins_in_stack_traces != V8_FLAGS.builtins_in_stack_traces.value() {
            V8_FLAGS.builtins_in_stack_traces.overwrite(self.saved_builtins_in_stack_traces);
        }
        if self.saved_experimental_stack_trace_frames != V8_FLAGS.experimental_stack_trace_frames.value() {
            V8_FLAGS.experimental_stack_trace_frames.overwrite(self.saved_experimental_stack_trace_frames);
        }
        if self.saved_disallow_code_generation_from_strings != V8_FLAGS.disallow_code_generation_from_strings.value() {
            V8_FLAGS.disallow_code_generation_from_strings.overwrite(self.saved_disallow_code_generation_from_strings);
        }
        if self.saved_expose_async_hooks != V8_FLAGS.expose_async_hooks.value() {
            V8_FLAGS.expose_async_hooks.overwrite(self.saved_expose_async_hooks);
        }
        if self.saved_expose_cputracemark_as != V8_FLAGS.expose_cputracemark_as.value() {
            V8_FLAGS.expose_cputracemark_as.overwrite(self.saved_expose_cputracemark_as);
        }
        if self.saved_experimental_report_exceptions_from_callbacks
            != V8_FLAGS.experimental_report_exceptions_from_callbacks.value()
        {
            V8_FLAGS
                .experimental_report_exceptions_from_callbacks
                .overwrite(self.saved_experimental_report_exceptions_from_callbacks);
        }
        // builtins.cc
        if self.saved_allow_unsafe_function_constructor != V8_FLAGS.allow_unsafe_function_constructor.value() {
            V8_FLAGS.allow_unsafe_function_constructor.overwrite(self.saved_allow_unsafe_function_constructor);
        }
        if self.saved_force_slow_path != V8_FLAGS.force_slow_path.value() {
            V8_FLAGS.force_slow_path.overwrite(self.saved_force_slow_path);
        }
        if self.saved_test_small_max_function_context_stub_size
            != V8_FLAGS.test_small_max_function_context_stub_size.value()
        {
            V8_FLAGS
                .test_small_max_function_context_stub_size
                .overwrite(self.saved_test_small_max_function_context_stub_size);
        }
        if self.saved_fast_api_indexof != V8_FLAGS.fast_api_indexof.value() {
            V8_FLAGS.fast_api_indexof.overwrite(self.saved_fast_api_indexof);
        }
        if self.saved_fast_api_iterable_to_list != V8_FLAGS.fast_api_iterable_to_list.value() {
            V8_FLAGS.fast_api_iterable_to_list.overwrite(self.saved_fast_api_iterable_to_list);
        }
        if self.saved_inline_new != V8_FLAGS.inline_new.value() {
            V8_FLAGS.inline_new.overwrite(self.saved_inline_new);
        }
        // bytecode-generator.cc
        if self.saved_switch_table_spread_threshold != V8_FLAGS.switch_table_spread_threshold.value() {
            V8_FLAGS.switch_table_spread_threshold.overwrite(self.saved_switch_table_spread_threshold);
        }
        if self.saved_switch_table_min_cases != V8_FLAGS.switch_table_min_cases.value() {
            V8_FLAGS.switch_table_min_cases.overwrite(self.saved_switch_table_min_cases);
        }
        // Note that enabling this stress mode might result in a failure to compile
        // even a top-level code.
        if self.saved_stress_lazy_compilation != V8_FLAGS.stress_lazy_compilation.value() {
            V8_FLAGS.stress_lazy_compilation.overwrite(self.saved_stress_lazy_compilation);
        }
        // codegen-ia32.cc / codegen-arm.cc
        if self.saved_trace != V8_FLAGS.trace.value() {
            V8_FLAGS.trace.overwrite(self.saved_trace);
        }
        // codegen.cc
        if self.saved_lazy != V8_FLAGS.lazy.value() {
            V8_FLAGS.lazy.overwrite(self.saved_lazy);
        }
        if self.saved_lazy_eval != V8_FLAGS.lazy_eval.value() {
            V8_FLAGS.lazy_eval.overwrite(self.saved_lazy_eval);
        }
        if self.saved_lazy_streaming != V8_FLAGS.lazy_streaming.value() {
            V8_FLAGS.lazy_streaming.overwrite(self.saved_lazy_streaming);
        }
        if self.saved_max_lazy != V8_FLAGS.max_lazy.value() {
            V8_FLAGS.max_lazy.overwrite(self.saved_max_lazy);
        }
        if self.saved_compile_hints_magic != V8_FLAGS.compile_hints_magic.value() {
            V8_FLAGS.compile_hints_magic.overwrite(self.saved_compile_hints_magic);
        }
        if self.saved_trace_opt != V8_FLAGS.trace_opt.value() {
            V8_FLAGS.trace_opt.overwrite(self.saved_trace_opt);
        }
        if self.saved_trace_opt_status != V8_FLAGS.trace_opt_status.value() {
            V8_FLAGS.trace_opt_status.overwrite(self.saved_trace_opt_status);
        }
        if self.saved_trace_opt_verbose != V8_FLAGS.trace_opt_verbose.value() {
            V8_FLAGS.trace_opt_verbose.overwrite(self.saved_trace_opt_verbose);
        }
        if self.saved_trace_opt_stats != V8_FLAGS.trace_opt_stats.value() {
            V8_FLAGS.trace_opt_stats.overwrite(self.saved_trace_opt_stats);
        }
        if self.saved_trace_deopt != V8_FLAGS.trace_deopt.value() {
            V8_FLAGS.trace_deopt.overwrite(self.saved_trace_deopt);
        }
        if self.saved_log_deopt != V8_FLAGS.log_deopt.value() {
            V8_FLAGS.log_deopt.overwrite(self.saved_log_deopt);
        }
        if self.saved_trace_deopt_verbose != V8_FLAGS.trace_deopt_verbose.value() {
            V8_FLAGS.trace_deopt_verbose.overwrite(self.saved_trace_deopt_verbose);
        }
        if self.saved_trace_file_names != V8_FLAGS.trace_file_names.value() {
            V8_FLAGS.trace_file_names.overwrite(self.saved_trace_file_names);
        }
        if self.saved_always_osr != V8_FLAGS.always_osr.value() {
            V8_FLAGS.always_osr.overwrite(self.saved_always_osr);
        }
        if self.saved_trace_serializer != V8_FLAGS.trace_serializer.value() {
            V8_FLAGS.trace_serializer.overwrite(self.saved_trace_serializer);
        }
        // Dumpling flags end.
        // compilation-cache.cc
        if self.saved_compilation_cache != V8_FLAGS.compilation_cache.value() {
            V8_FLAGS.compilation_cache.overwrite(self.saved_compilation_cache);
        }
        if self.saved_cache_prototype_transitions != V8_FLAGS.cache_prototype_transitions.value() {
            V8_FLAGS.cache_prototype_transitions.overwrite(self.saved_cache_prototype_transitions);
        }
        // lazy-compile-dispatcher.cc
        if self.saved_lazy_compile_dispatcher != V8_FLAGS.lazy_compile_dispatcher.value() {
            V8_FLAGS.lazy_compile_dispatcher.overwrite(self.saved_lazy_compile_dispatcher);
        }
        if self.saved_lazy_compile_dispatcher_max_threads != V8_FLAGS.lazy_compile_dispatcher_max_threads.value() {
            V8_FLAGS.lazy_compile_dispatcher_max_threads.overwrite(self.saved_lazy_compile_dispatcher_max_threads);
        }
        if self.saved_trace_compiler_dispatcher != V8_FLAGS.trace_compiler_dispatcher.value() {
            V8_FLAGS.trace_compiler_dispatcher.overwrite(self.saved_trace_compiler_dispatcher);
        }
        if self.saved_parallel_compile_tasks_for_eager_toplevel
            != V8_FLAGS.parallel_compile_tasks_for_eager_toplevel.value()
        {
            V8_FLAGS
                .parallel_compile_tasks_for_eager_toplevel
                .overwrite(self.saved_parallel_compile_tasks_for_eager_toplevel);
        }
        if self.saved_parallel_compile_tasks_for_lazy != V8_FLAGS.parallel_compile_tasks_for_lazy.value() {
            V8_FLAGS.parallel_compile_tasks_for_lazy.overwrite(self.saved_parallel_compile_tasks_for_lazy);
        }
        // cpu-profiler.cc
        if self.saved_cpu_profiler_sampling_interval != V8_FLAGS.cpu_profiler_sampling_interval.value() {
            V8_FLAGS.cpu_profiler_sampling_interval.overwrite(self.saved_cpu_profiler_sampling_interval);
        }
        // debugger
        if self.saved_simulator_debugger != V8_FLAGS.simulator_debugger.value() {
            V8_FLAGS.simulator_debugger.overwrite(self.saved_simulator_debugger);
        }
        if self.saved_trace_side_effect_free_debug_evaluate != V8_FLAGS.trace_side_effect_free_debug_evaluate.value() {
            V8_FLAGS.trace_side_effect_free_debug_evaluate.overwrite(self.saved_trace_side_effect_free_debug_evaluate);
        }
        if self.saved_hard_abort != V8_FLAGS.hard_abort.value() {
            V8_FLAGS.hard_abort.overwrite(self.saved_hard_abort);
        }
        // disassembler
        if self.saved_log_colour != V8_FLAGS.log_colour.value() {
            V8_FLAGS.log_colour.overwrite(self.saved_log_colour);
        }
        // inspector
        if self.saved_expose_inspector_scripts != V8_FLAGS.expose_inspector_scripts.value() {
            V8_FLAGS.expose_inspector_scripts.overwrite(self.saved_expose_inspector_scripts);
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
        if self.saved_stack_size != V8_FLAGS.stack_size.value() {
            V8_FLAGS.stack_size.overwrite(self.saved_stack_size);
        }
        // frames.cc
        if self.saved_max_stack_trace_source_length != V8_FLAGS.max_stack_trace_source_length.value() {
            V8_FLAGS.max_stack_trace_source_length.overwrite(self.saved_max_stack_trace_source_length);
        }
        // execution.cc, messages.cc
        if self.saved_clear_exceptions_on_js_entry != V8_FLAGS.clear_exceptions_on_js_entry.value() {
            V8_FLAGS.clear_exceptions_on_js_entry.overwrite(self.saved_clear_exceptions_on_js_entry);
        }
        if self.saved_use_original_message_for_stack_trace != V8_FLAGS.use_original_message_for_stack_trace.value() {
            V8_FLAGS.use_original_message_for_stack_trace.overwrite(self.saved_use_original_message_for_stack_trace);
        }
        // counters.cc
        if self.saved_histogram_interval != V8_FLAGS.histogram_interval.value() {
            V8_FLAGS.histogram_interval.overwrite(self.saved_histogram_interval);
        }
        // heap-snapshot-generator.cc
        if self.saved_heap_profiler_trace_objects != V8_FLAGS.heap_profiler_trace_objects.value() {
            V8_FLAGS.heap_profiler_trace_objects.overwrite(self.saved_heap_profiler_trace_objects);
        }
        if self.saved_heap_profiler_use_embedder_graph != V8_FLAGS.heap_profiler_use_embedder_graph.value() {
            V8_FLAGS.heap_profiler_use_embedder_graph.overwrite(self.saved_heap_profiler_use_embedder_graph);
        }
        if self.saved_heap_snapshot_on_oom != V8_FLAGS.heap_snapshot_on_oom.value() {
            V8_FLAGS.heap_snapshot_on_oom.overwrite(self.saved_heap_snapshot_on_oom);
        }
        if self.saved_heap_snapshot_path != V8_FLAGS.heap_snapshot_path.value() {
            V8_FLAGS.heap_snapshot_path.overwrite(self.saved_heap_snapshot_path);
        }
        if self.saved_heap_snapshot_on_gc != V8_FLAGS.heap_snapshot_on_gc.value() {
            V8_FLAGS.heap_snapshot_on_gc.overwrite(self.saved_heap_snapshot_on_gc);
        }
        if self.saved_heap_snapshot_string_limit != V8_FLAGS.heap_snapshot_string_limit.value() {
            V8_FLAGS.heap_snapshot_string_limit.overwrite(self.saved_heap_snapshot_string_limit);
        }
        if self.saved_profile_heap_snapshot != V8_FLAGS.profile_heap_snapshot.value() {
            V8_FLAGS.profile_heap_snapshot.overwrite(self.saved_profile_heap_snapshot);
        }
        // sampling-heap-profiler.cc
        if self.saved_sampling_heap_profiler_suppress_randomness
            != V8_FLAGS.sampling_heap_profiler_suppress_randomness.value()
        {
            V8_FLAGS
                .sampling_heap_profiler_suppress_randomness
                .overwrite(self.saved_sampling_heap_profiler_suppress_randomness);
        }
        // ic.cc
        if self.saved_log_ic != V8_FLAGS.log_ic.value() {
            V8_FLAGS.log_ic.overwrite(self.saved_log_ic);
        }
        if self.saved_max_valid_polymorphic_map_count != V8_FLAGS.max_valid_polymorphic_map_count.value() {
            V8_FLAGS.max_valid_polymorphic_map_count.overwrite(self.saved_max_valid_polymorphic_map_count);
        }
        if self.saved_clone_object_sidestep_transitions != V8_FLAGS.clone_object_sidestep_transitions.value() {
            V8_FLAGS.clone_object_sidestep_transitions.overwrite(self.saved_clone_object_sidestep_transitions);
        }
        // map-inl.h
        if self.saved_fast_properties_soft_limit != V8_FLAGS.fast_properties_soft_limit.value() {
            V8_FLAGS.fast_properties_soft_limit.overwrite(self.saved_fast_properties_soft_limit);
        }
        if self.saved_native_code_counters != V8_FLAGS.native_code_counters.value() {
            V8_FLAGS.native_code_counters.overwrite(self.saved_native_code_counters);
        }
        if self.saved_super_ic != V8_FLAGS.super_ic.value() {
            V8_FLAGS.super_ic.overwrite(self.saved_super_ic);
        }
        if self.saved_mega_dom_ic != V8_FLAGS.mega_dom_ic.value() {
            V8_FLAGS.mega_dom_ic.overwrite(self.saved_mega_dom_ic);
        }
        if self.saved_homomorphic_ic_count != V8_FLAGS.homomorphic_ic_count.value() {
            V8_FLAGS.homomorphic_ic_count.overwrite(self.saved_homomorphic_ic_count);
        }
        // objects.cc
        if self.saved_trace_prototype_users != V8_FLAGS.trace_prototype_users.value() {
            V8_FLAGS.trace_prototype_users.overwrite(self.saved_trace_prototype_users);
        }
        if self.saved_trace_for_in_enumerate != V8_FLAGS.trace_for_in_enumerate.value() {
            V8_FLAGS.trace_for_in_enumerate.overwrite(self.saved_trace_for_in_enumerate);
        }
        if self.saved_log_maps != V8_FLAGS.log_maps.value() {
            V8_FLAGS.log_maps.overwrite(self.saved_log_maps);
        }
        if self.saved_log_maps_details != V8_FLAGS.log_maps_details.value() {
            V8_FLAGS.log_maps_details.overwrite(self.saved_log_maps_details);
        }
        // parser.cc
        if self.saved_allow_natives_syntax != V8_FLAGS.allow_natives_syntax.value() {
            V8_FLAGS.allow_natives_syntax.overwrite(self.saved_allow_natives_syntax);
        }
        if self.saved_allow_natives_for_differential_fuzzing != V8_FLAGS.allow_natives_for_differential_fuzzing.value()
        {
            V8_FLAGS
                .allow_natives_for_differential_fuzzing
                .overwrite(self.saved_allow_natives_for_differential_fuzzing);
        }
        if self.saved_parse_only != V8_FLAGS.parse_only.value() {
            V8_FLAGS.parse_only.overwrite(self.saved_parse_only);
        }
        if self.saved_parallel_preparse != V8_FLAGS.parallel_preparse.value() {
            V8_FLAGS.parallel_preparse.overwrite(self.saved_parallel_preparse);
        }
        if self.saved_parallel_preparse_min_size != V8_FLAGS.parallel_preparse_min_size.value() {
            V8_FLAGS.parallel_preparse_min_size.overwrite(self.saved_parallel_preparse_min_size);
        }
        if self.saved_stress_parallel_preparse != V8_FLAGS.stress_parallel_preparse.value() {
            V8_FLAGS.stress_parallel_preparse.overwrite(self.saved_stress_parallel_preparse);
        }
        // isolate.cc
        if self.saved_async_stack_traces != V8_FLAGS.async_stack_traces.value() {
            V8_FLAGS.async_stack_traces.overwrite(self.saved_async_stack_traces);
        }
        if self.saved_stack_trace_on_illegal != V8_FLAGS.stack_trace_on_illegal.value() {
            V8_FLAGS.stack_trace_on_illegal.overwrite(self.saved_stack_trace_on_illegal);
        }
        if self.saved_abort_on_uncaught_exception != V8_FLAGS.abort_on_uncaught_exception.value() {
            V8_FLAGS.abort_on_uncaught_exception.overwrite(self.saved_abort_on_uncaught_exception);
        }
        if self.saved_correctness_fuzzer_suppressions != V8_FLAGS.correctness_fuzzer_suppressions.value() {
            V8_FLAGS.correctness_fuzzer_suppressions.overwrite(self.saved_correctness_fuzzer_suppressions);
        }
        if self.saved_correctness_fuzzer_cross_arch_suppressions
            != V8_FLAGS.correctness_fuzzer_cross_arch_suppressions.value()
        {
            V8_FLAGS
                .correctness_fuzzer_cross_arch_suppressions
                .overwrite(self.saved_correctness_fuzzer_cross_arch_suppressions);
        }
        if self.saved_rehash_snapshot != V8_FLAGS.rehash_snapshot.value() {
            V8_FLAGS.rehash_snapshot.overwrite(self.saved_rehash_snapshot);
        }
        if self.saved_hash_seed != V8_FLAGS.hash_seed.value() {
            V8_FLAGS.hash_seed.overwrite(self.saved_hash_seed);
        }
        if self.saved_random_seed != V8_FLAGS.random_seed.value() {
            V8_FLAGS.random_seed.overwrite(self.saved_random_seed);
        }
        if self.saved_fuzzer_random_seed != V8_FLAGS.fuzzer_random_seed.value() {
            V8_FLAGS.fuzzer_random_seed.overwrite(self.saved_fuzzer_random_seed);
        }
        if self.saved_hashes_collide != V8_FLAGS.hashes_collide.value() {
            V8_FLAGS.hashes_collide.overwrite(self.saved_hashes_collide);
        }
        if self.saved_trace_rail != V8_FLAGS.trace_rail.value() {
            V8_FLAGS.trace_rail.overwrite(self.saved_trace_rail);
        }
        if self.saved_print_all_exceptions != V8_FLAGS.print_all_exceptions.value() {
            V8_FLAGS.print_all_exceptions.overwrite(self.saved_print_all_exceptions);
        }
        if self.saved_adjust_os_scheduling_parameters != V8_FLAGS.adjust_os_scheduling_parameters.value() {
            V8_FLAGS.adjust_os_scheduling_parameters.overwrite(self.saved_adjust_os_scheduling_parameters);
        }
        if self.saved_experimental_flush_embedded_blob_icache
            != V8_FLAGS.experimental_flush_embedded_blob_icache.value()
        {
            V8_FLAGS
                .experimental_flush_embedded_blob_icache
                .overwrite(self.saved_experimental_flush_embedded_blob_icache);
        }
        // Flags for short builtin calls feature

        if self.saved_short_builtin_calls != V8_FLAGS.short_builtin_calls.value() {
            V8_FLAGS.short_builtin_calls.overwrite(self.saved_short_builtin_calls);
        }
        if self.saved_trace_code_range_allocation != V8_FLAGS.trace_code_range_allocation.value() {
            V8_FLAGS.trace_code_range_allocation.overwrite(self.saved_trace_code_range_allocation);
        }
        if self.saved_better_code_range_allocation != V8_FLAGS.better_code_range_allocation.value() {
            V8_FLAGS.better_code_range_allocation.overwrite(self.saved_better_code_range_allocation);
        }
        if self.saved_abort_on_far_code_range != V8_FLAGS.abort_on_far_code_range.value() {
            V8_FLAGS.abort_on_far_code_range.overwrite(self.saved_abort_on_far_code_range);
        }
        // runtime.cc
        if self.saved_runtime_call_stats != V8_FLAGS.runtime_call_stats.value() {
            V8_FLAGS.runtime_call_stats.overwrite(self.saved_runtime_call_stats);
        }
        if self.saved_rcs != V8_FLAGS.rcs.value() {
            V8_FLAGS.rcs.overwrite(self.saved_rcs);
        }
        if self.saved_rcs_cpu_time != V8_FLAGS.rcs_cpu_time.value() {
            V8_FLAGS.rcs_cpu_time.overwrite(self.saved_rcs_cpu_time);
        }
        // snapshot-common.cc
        if self.saved_verify_snapshot_checksum != V8_FLAGS.verify_snapshot_checksum.value() {
            V8_FLAGS.verify_snapshot_checksum.overwrite(self.saved_verify_snapshot_checksum);
        }
        if self.saved_profile_deserialization != V8_FLAGS.profile_deserialization.value() {
            V8_FLAGS.profile_deserialization.overwrite(self.saved_profile_deserialization);
        }
        if self.saved_trace_deserialization != V8_FLAGS.trace_deserialization.value() {
            V8_FLAGS.trace_deserialization.overwrite(self.saved_trace_deserialization);
        }
        if self.saved_serialization_statistics != V8_FLAGS.serialization_statistics.value() {
            V8_FLAGS.serialization_statistics.overwrite(self.saved_serialization_statistics);
        }
        // Regexp
        if self.saved_regexp_optimization != V8_FLAGS.regexp_optimization.value() {
            V8_FLAGS.regexp_optimization.overwrite(self.saved_regexp_optimization);
        }
        if self.saved_regexp_atomic_loop != V8_FLAGS.regexp_atomic_loop.value() {
            V8_FLAGS.regexp_atomic_loop.overwrite(self.saved_regexp_atomic_loop);
        }
        if self.saved_regexp_unroll != V8_FLAGS.regexp_unroll.value() {
            V8_FLAGS.regexp_unroll.overwrite(self.saved_regexp_unroll);
        }
        if self.saved_regexp_masked_dispatch != V8_FLAGS.regexp_masked_dispatch.value() {
            V8_FLAGS.regexp_masked_dispatch.overwrite(self.saved_regexp_masked_dispatch);
        }
        if self.saved_regexp_quick_check != V8_FLAGS.regexp_quick_check.value() {
            V8_FLAGS.regexp_quick_check.overwrite(self.saved_regexp_quick_check);
        }
        if self.saved_regexp_interpret_all != V8_FLAGS.regexp_interpret_all.value() {
            V8_FLAGS.regexp_interpret_all.overwrite(self.saved_regexp_interpret_all);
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
        if self.saved_regexp_tier_up != V8_FLAGS.regexp_tier_up.value() {
            V8_FLAGS.regexp_tier_up.overwrite(self.saved_regexp_tier_up);
        }
        if self.saved_regexp_tier_up_ticks != V8_FLAGS.regexp_tier_up_ticks.value() {
            V8_FLAGS.regexp_tier_up_ticks.overwrite(self.saved_regexp_tier_up_ticks);
        }
        if self.saved_regexp_jit_all != V8_FLAGS.regexp_jit_all.value() {
            V8_FLAGS.regexp_jit_all.overwrite(self.saved_regexp_jit_all);
        }
        // clang-format on
        // Plain patterns begin with a search in the runtime, and get native code once
        // that has taken about as long as compiling them, which is 3 to 10 us. This
        // needs a processor with vectors that irregexp's search can use.
        if self.saved_regexp_tier_up_atoms != V8_FLAGS.regexp_tier_up_atoms.value() {
            V8_FLAGS.regexp_tier_up_atoms.overwrite(self.saved_regexp_tier_up_atoms);
        }
        if self.saved_regexp_tier_up_atoms_ticks != V8_FLAGS.regexp_tier_up_atoms_ticks.value() {
            V8_FLAGS.regexp_tier_up_atoms_ticks.overwrite(self.saved_regexp_tier_up_atoms_ticks);
        }
        if self.saved_regexp_peephole_optimization != V8_FLAGS.regexp_peephole_optimization.value() {
            V8_FLAGS.regexp_peephole_optimization.overwrite(self.saved_regexp_peephole_optimization);
        }
        if self.saved_regexp_results_cache != V8_FLAGS.regexp_results_cache.value() {
            V8_FLAGS.regexp_results_cache.overwrite(self.saved_regexp_results_cache);
        }
        if self.saved_regexp_assemble_from_bytecode != V8_FLAGS.regexp_assemble_from_bytecode.value() {
            V8_FLAGS.regexp_assemble_from_bytecode.overwrite(self.saved_regexp_assemble_from_bytecode);
        }
        if self.saved_regexp_simd_in_rc != V8_FLAGS.regexp_simd_in_rc.value() {
            V8_FLAGS.regexp_simd_in_rc.overwrite(self.saved_regexp_simd_in_rc);
        }
        if self.saved_enable_experimental_regexp_engine != V8_FLAGS.enable_experimental_regexp_engine.value() {
            V8_FLAGS.enable_experimental_regexp_engine.overwrite(self.saved_enable_experimental_regexp_engine);
        }
        if self.saved_default_to_experimental_regexp_engine != V8_FLAGS.default_to_experimental_regexp_engine.value() {
            V8_FLAGS.default_to_experimental_regexp_engine.overwrite(self.saved_default_to_experimental_regexp_engine);
        }
        if self.saved_experimental_regexp_engine_capture_group_opt
            != V8_FLAGS.experimental_regexp_engine_capture_group_opt.value()
        {
            V8_FLAGS
                .experimental_regexp_engine_capture_group_opt
                .overwrite(self.saved_experimental_regexp_engine_capture_group_opt);
        }
        if self.saved_experimental_regexp_engine_capture_group_opt_max_memory_usage
            != V8_FLAGS.experimental_regexp_engine_capture_group_opt_max_memory_usage.value()
        {
            V8_FLAGS
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .overwrite(self.saved_experimental_regexp_engine_capture_group_opt_max_memory_usage);
        }
        if self.saved_trace_experimental_regexp_engine != V8_FLAGS.trace_experimental_regexp_engine.value() {
            V8_FLAGS.trace_experimental_regexp_engine.overwrite(self.saved_trace_experimental_regexp_engine);
        }
        if self.saved_enable_experimental_regexp_engine_on_excessive_backtracks
            != V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.value()
        {
            V8_FLAGS
                .enable_experimental_regexp_engine_on_excessive_backtracks
                .overwrite(self.saved_enable_experimental_regexp_engine_on_excessive_backtracks);
        }
        if self.saved_regexp_backtracks_before_fallback != V8_FLAGS.regexp_backtracks_before_fallback.value() {
            V8_FLAGS.regexp_backtracks_before_fallback.overwrite(self.saved_regexp_backtracks_before_fallback);
        }
        if self.saved_regexp_simd != V8_FLAGS.regexp_simd.value() {
            V8_FLAGS.regexp_simd.overwrite(self.saved_regexp_simd);
        }
        if self.saved_trace_read_only_promotion != V8_FLAGS.trace_read_only_promotion.value() {
            V8_FLAGS.trace_read_only_promotion.overwrite(self.saved_trace_read_only_promotion);
        }
        if self.saved_trace_read_only_promotion_verbose != V8_FLAGS.trace_read_only_promotion_verbose.value() {
            V8_FLAGS.trace_read_only_promotion_verbose.overwrite(self.saved_trace_read_only_promotion_verbose);
        }
        // Testing flags for flag-definitions-unittest.cc
        if self.saved_testing_bool_flag != V8_FLAGS.testing_bool_flag.value() {
            V8_FLAGS.testing_bool_flag.overwrite(self.saved_testing_bool_flag);
        }
        if ne_bool(self.saved_testing_maybe_bool_flag.p(), Ptr::to(&mut V8_FLAGS.testing_maybe_bool_flag.value())) {
            V8_FLAGS.testing_maybe_bool_flag.overwrite(self.saved_testing_maybe_bool_flag);
        }
        if self.saved_testing_int_flag != V8_FLAGS.testing_int_flag.value() {
            V8_FLAGS.testing_int_flag.overwrite(self.saved_testing_int_flag);
        }
        if self.saved_testing_float_flag != V8_FLAGS.testing_float_flag.value() {
            V8_FLAGS.testing_float_flag.overwrite(self.saved_testing_float_flag);
        }
        if self.saved_testing_string_flag != V8_FLAGS.testing_string_flag.value() {
            V8_FLAGS.testing_string_flag.overwrite(self.saved_testing_string_flag);
        }
        if self.saved_testing_prng_seed != V8_FLAGS.testing_prng_seed.value() {
            V8_FLAGS.testing_prng_seed.overwrite(self.saved_testing_prng_seed);
        }
        // Testing flags for testing implicaton order in flag-definitions-unittest.cc
        if self.saved_testing_bool_flag_a != V8_FLAGS.testing_bool_flag_a.value() {
            V8_FLAGS.testing_bool_flag_a.overwrite(self.saved_testing_bool_flag_a);
        }
        if self.saved_testing_bool_flag_b != V8_FLAGS.testing_bool_flag_b.value() {
            V8_FLAGS.testing_bool_flag_b.overwrite(self.saved_testing_bool_flag_b);
        }
        if self.saved_testing_bool_flag_c != V8_FLAGS.testing_bool_flag_c.value() {
            V8_FLAGS.testing_bool_flag_c.overwrite(self.saved_testing_bool_flag_c);
        }
        if self.saved_strict_termination_checks != V8_FLAGS.strict_termination_checks.value() {
            V8_FLAGS.strict_termination_checks.overwrite(self.saved_strict_termination_checks);
        }
        // WARNING: Avoid adding implications to this flag unless they always make
        // sense. Unnecessary implications reduce default configuration coverage and
        // limit fuzzer exploration. Prefer flag randomization in fuzzer configs
        // instead.
        if self.saved_fuzzing != V8_FLAGS.fuzzing.value() {
            V8_FLAGS.fuzzing.overwrite(self.saved_fuzzing);
        }
        if self.saved_hole_fuzzing != V8_FLAGS.hole_fuzzing.value() {
            V8_FLAGS.hole_fuzzing.overwrite(self.saved_hole_fuzzing);
        }
        if self.saved_sandbox_testing != V8_FLAGS.sandbox_testing.value() {
            V8_FLAGS.sandbox_testing.overwrite(self.saved_sandbox_testing);
        }
        if self.saved_validate_generated_code_include_code != V8_FLAGS.validate_generated_code_include_code.value() {
            V8_FLAGS.validate_generated_code_include_code.overwrite(self.saved_validate_generated_code_include_code);
        }
        if self.saved_validate_generated_code_non_fatal != V8_FLAGS.validate_generated_code_non_fatal.value() {
            V8_FLAGS.validate_generated_code_non_fatal.overwrite(self.saved_validate_generated_code_non_fatal);
        }
        if self.saved_sandbox_trap_fuzzing != V8_FLAGS.sandbox_trap_fuzzing.value() {
            V8_FLAGS.sandbox_trap_fuzzing.overwrite(self.saved_sandbox_trap_fuzzing);
        }
        if self.saved_verify_bytecode_light != V8_FLAGS.verify_bytecode_light.value() {
            V8_FLAGS.verify_bytecode_light.overwrite(self.saved_verify_bytecode_light);
        }
        if self.saved_verify_bytecode_full != V8_FLAGS.verify_bytecode_full.value() {
            V8_FLAGS.verify_bytecode_full.overwrite(self.saved_verify_bytecode_full);
        }
        if self.saved_sandbox_prohibit_insecure_mode != V8_FLAGS.sandbox_prohibit_insecure_mode.value() {
            V8_FLAGS.sandbox_prohibit_insecure_mode.overwrite(self.saved_sandbox_prohibit_insecure_mode);
        }
        if self.saved_freeze_flags_after_init != V8_FLAGS.freeze_flags_after_init.value() {
            V8_FLAGS.freeze_flags_after_init.overwrite(self.saved_freeze_flags_after_init);
        }
        // mksnapshot.cc
        if self.saved_embedded_src != V8_FLAGS.embedded_src.value() {
            V8_FLAGS.embedded_src.overwrite(self.saved_embedded_src);
        }
        if self.saved_embedded_variant != V8_FLAGS.embedded_variant.value() {
            V8_FLAGS.embedded_variant.overwrite(self.saved_embedded_variant);
        }
        if self.saved_startup_src != V8_FLAGS.startup_src.value() {
            V8_FLAGS.startup_src.overwrite(self.saved_startup_src);
        }
        if self.saved_startup_blob != V8_FLAGS.startup_blob.value() {
            V8_FLAGS.startup_blob.overwrite(self.saved_startup_blob);
        }
        if self.saved_target_arch != V8_FLAGS.target_arch.value() {
            V8_FLAGS.target_arch.overwrite(self.saved_target_arch);
        }
        if self.saved_target_os != V8_FLAGS.target_os.value() {
            V8_FLAGS.target_os.overwrite(self.saved_target_os);
        }
        if self.saved_target_is_simulator != V8_FLAGS.target_is_simulator.value() {
            V8_FLAGS.target_is_simulator.overwrite(self.saved_target_is_simulator);
        }
        if self.saved_turbo_profiling_input != V8_FLAGS.turbo_profiling_input.value() {
            V8_FLAGS.turbo_profiling_input.overwrite(self.saved_turbo_profiling_input);
        }
        if self.saved_turbo_log_builtins_count_input != V8_FLAGS.turbo_log_builtins_count_input.value() {
            V8_FLAGS.turbo_log_builtins_count_input.overwrite(self.saved_turbo_log_builtins_count_input);
        }
        // On some platforms, the .text section only has execute permissions.
        if self.saved_text_is_readable != V8_FLAGS.text_is_readable.value() {
            V8_FLAGS.text_is_readable.overwrite(self.saved_text_is_readable);
        }
        //
        // Minor mark sweep collector flags.
        //
        if self.saved_trace_minor_ms_parallel_marking != V8_FLAGS.trace_minor_ms_parallel_marking.value() {
            V8_FLAGS.trace_minor_ms_parallel_marking.overwrite(self.saved_trace_minor_ms_parallel_marking);
        }
        if self.saved_minor_ms != V8_FLAGS.minor_ms.value() {
            V8_FLAGS.minor_ms.overwrite(self.saved_minor_ms);
        }
        if self.saved_concurrent_minor_ms_marking != V8_FLAGS.concurrent_minor_ms_marking.value() {
            V8_FLAGS.concurrent_minor_ms_marking.overwrite(self.saved_concurrent_minor_ms_marking);
        }
        if self.saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb
            != V8_FLAGS.minor_ms_min_new_space_capacity_for_concurrent_marking_mb.value()
        {
            V8_FLAGS
                .minor_ms_min_new_space_capacity_for_concurrent_marking_mb
                .overwrite(self.saved_minor_ms_min_new_space_capacity_for_concurrent_marking_mb);
        }
        if self.saved_minor_ms_concurrent_marking_trigger != V8_FLAGS.minor_ms_concurrent_marking_trigger.value() {
            V8_FLAGS.minor_ms_concurrent_marking_trigger.overwrite(self.saved_minor_ms_concurrent_marking_trigger);
        }
        if self.saved_minor_ms_min_lab_size_kb != V8_FLAGS.minor_ms_min_lab_size_kb.value() {
            V8_FLAGS.minor_ms_min_lab_size_kb.overwrite(self.saved_minor_ms_min_lab_size_kb);
        }
        if self.saved_handle_weak_ref_weakly_in_minor_gc != V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.value() {
            V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.overwrite(self.saved_handle_weak_ref_weakly_in_minor_gc);
        }
        //
        // Dev shell flags
        //

        if self.saved_help != V8_FLAGS.help.value() {
            V8_FLAGS.help.overwrite(self.saved_help);
        }
        if self.saved_print_flag_values != V8_FLAGS.print_flag_values.value() {
            V8_FLAGS.print_flag_values.overwrite(self.saved_print_flag_values);
        }
        if self.saved_print_feature_flags_json != V8_FLAGS.print_feature_flags_json.value() {
            V8_FLAGS.print_feature_flags_json.overwrite(self.saved_print_feature_flags_json);
        }
        // Slow histograms are also enabled via --dump-counters in d8.
        if self.saved_slow_histograms != V8_FLAGS.slow_histograms.value() {
            V8_FLAGS.slow_histograms.overwrite(self.saved_slow_histograms);
        }
        if self.saved_use_external_strings != V8_FLAGS.use_external_strings.value() {
            V8_FLAGS.use_external_strings.overwrite(self.saved_use_external_strings);
        }
        if self.saved_map_counters != V8_FLAGS.map_counters.value() {
            V8_FLAGS.map_counters.overwrite(self.saved_map_counters);
        }
        if self.saved_mock_arraybuffer_allocator != V8_FLAGS.mock_arraybuffer_allocator.value() {
            V8_FLAGS.mock_arraybuffer_allocator.overwrite(self.saved_mock_arraybuffer_allocator);
        }
        if self.saved_mock_arraybuffer_allocator_limit != V8_FLAGS.mock_arraybuffer_allocator_limit.value() {
            V8_FLAGS.mock_arraybuffer_allocator_limit.overwrite(self.saved_mock_arraybuffer_allocator_limit);
        }
        if self.saved_multi_mapped_mock_allocator != V8_FLAGS.multi_mapped_mock_allocator.value() {
            V8_FLAGS.multi_mapped_mock_allocator.overwrite(self.saved_multi_mapped_mock_allocator);
        }
        //
        // Logging and profiling flags
        //
        // Logging flag dependencies are also set separately in
        // V8::InitializeOncePerProcessImpl. Please add your flag to the log_all_flags
        // list in v8.cc to properly set v8_flags.log and automatically enable it with
        // --log-all.

        // log.cc
        if self.saved_logfile != V8_FLAGS.logfile.value() {
            V8_FLAGS.logfile.overwrite(self.saved_logfile);
        }
        if self.saved_logfile_per_isolate != V8_FLAGS.logfile_per_isolate.value() {
            V8_FLAGS.logfile_per_isolate.overwrite(self.saved_logfile_per_isolate);
        }
        if self.saved_log != V8_FLAGS.log.value() {
            V8_FLAGS.log.overwrite(self.saved_log);
        }
        if self.saved_log_all != V8_FLAGS.log_all.value() {
            V8_FLAGS.log_all.overwrite(self.saved_log_all);
        }
        if self.saved_log_internal_timer_events != V8_FLAGS.log_internal_timer_events.value() {
            V8_FLAGS.log_internal_timer_events.overwrite(self.saved_log_internal_timer_events);
        }
        if self.saved_log_timer_events != V8_FLAGS.log_timer_events.value() {
            V8_FLAGS.log_timer_events.overwrite(self.saved_log_timer_events);
        }
        if self.saved_log_source_code != V8_FLAGS.log_source_code.value() {
            V8_FLAGS.log_source_code.overwrite(self.saved_log_source_code);
        }
        if self.saved_log_source_position != V8_FLAGS.log_source_position.value() {
            V8_FLAGS.log_source_position.overwrite(self.saved_log_source_position);
        }
        if self.saved_log_code != V8_FLAGS.log_code.value() {
            V8_FLAGS.log_code.overwrite(self.saved_log_code);
        }
        if self.saved_log_feedback_vector != V8_FLAGS.log_feedback_vector.value() {
            V8_FLAGS.log_feedback_vector.overwrite(self.saved_log_feedback_vector);
        }
        if self.saved_log_code_disassemble != V8_FLAGS.log_code_disassemble.value() {
            V8_FLAGS.log_code_disassemble.overwrite(self.saved_log_code_disassemble);
        }
        if self.saved_log_function_events != V8_FLAGS.log_function_events.value() {
            V8_FLAGS.log_function_events.overwrite(self.saved_log_function_events);
        }
        if self.saved_detailed_line_info != V8_FLAGS.detailed_line_info.value() {
            V8_FLAGS.detailed_line_info.overwrite(self.saved_detailed_line_info);
        }
        if self.saved_prof_include_idle != V8_FLAGS.prof_include_idle.value() {
            V8_FLAGS.prof_include_idle.overwrite(self.saved_prof_include_idle);
        }
        // Phones and tablets have processors that are much slower than desktop
        // and laptop computers for which current heuristics are tuned.

        if self.saved_prof_sampling_interval != V8_FLAGS.prof_sampling_interval.value() {
            V8_FLAGS.prof_sampling_interval.overwrite(self.saved_prof_sampling_interval);
        }
        if self.saved_prof_cpp != V8_FLAGS.prof_cpp.value() {
            V8_FLAGS.prof_cpp.overwrite(self.saved_prof_cpp);
        }
        if self.saved_prof_browser_mode != V8_FLAGS.prof_browser_mode.value() {
            V8_FLAGS.prof_browser_mode.overwrite(self.saved_prof_browser_mode);
        }
        if self.saved_prof != V8_FLAGS.prof.value() {
            V8_FLAGS.prof.overwrite(self.saved_prof);
        }
        // Enable low-level linux profiler.
        // When active, V8 will log code events (like code creation and code moving)
        // to v8.log and will signal code-moving GC events to synchronize system-level
        // profilers (like Linux perf) with V8's heap relocations via fake mmaps.
        if self.saved_ll_prof != V8_FLAGS.ll_prof.value() {
            V8_FLAGS.ll_prof.overwrite(self.saved_ll_prof);
        }
        if self.saved_perf_basic_prof != V8_FLAGS.perf_basic_prof.value() {
            V8_FLAGS.perf_basic_prof.overwrite(self.saved_perf_basic_prof);
        }
        if self.saved_perf_basic_prof_path != V8_FLAGS.perf_basic_prof_path.value() {
            V8_FLAGS.perf_basic_prof_path.overwrite(self.saved_perf_basic_prof_path);
        }
        if self.saved_perf_basic_prof_only_functions != V8_FLAGS.perf_basic_prof_only_functions.value() {
            V8_FLAGS.perf_basic_prof_only_functions.overwrite(self.saved_perf_basic_prof_only_functions);
        }
        if self.saved_perf_prof != V8_FLAGS.perf_prof.value() {
            V8_FLAGS.perf_prof.overwrite(self.saved_perf_prof);
        }
        if self.saved_perf_prof_path != V8_FLAGS.perf_prof_path.value() {
            V8_FLAGS.perf_prof_path.overwrite(self.saved_perf_prof_path);
        }
        if self.saved_perf_prof_annotate_wasm != V8_FLAGS.perf_prof_annotate_wasm.value() {
            V8_FLAGS.perf_prof_annotate_wasm.overwrite(self.saved_perf_prof_annotate_wasm);
        }
        if self.saved_perf_prof_delete_file != V8_FLAGS.perf_prof_delete_file.value() {
            V8_FLAGS.perf_prof_delete_file.overwrite(self.saved_perf_prof_delete_file);
        }
        if self.saved_perf_prof_unwinding_info != V8_FLAGS.perf_prof_unwinding_info.value() {
            V8_FLAGS.perf_prof_unwinding_info.overwrite(self.saved_perf_prof_unwinding_info);
        }
        // Specify the name of the file for fake gc mmap used in ll_prof.
        // V8 will perform a temporary mmap/munmap on this file during a code-moving GC
        // event, which injects a marker into the system-level profiler (e.g. perf)
        // stream to align/synchronize V8 code log timestamps with the system trace.
        if self.saved_gc_fake_mmap != V8_FLAGS.gc_fake_mmap.value() {
            V8_FLAGS.gc_fake_mmap.overwrite(self.saved_gc_fake_mmap);
        }
        if self.saved_redirect_code_traces != V8_FLAGS.redirect_code_traces.value() {
            V8_FLAGS.redirect_code_traces.overwrite(self.saved_redirect_code_traces);
        }
        if self.saved_redirect_code_traces_to != V8_FLAGS.redirect_code_traces_to.value() {
            V8_FLAGS.redirect_code_traces_to.overwrite(self.saved_redirect_code_traces_to);
        }
        if self.saved_print_opt_source != V8_FLAGS.print_opt_source.value() {
            V8_FLAGS.print_opt_source.overwrite(self.saved_print_opt_source);
        }
        if self.saved_vtune_prof_annotate_wasm != V8_FLAGS.vtune_prof_annotate_wasm.value() {
            V8_FLAGS.vtune_prof_annotate_wasm.overwrite(self.saved_vtune_prof_annotate_wasm);
        }
        if self.saved_win64_unwinding_info != V8_FLAGS.win64_unwinding_info.value() {
            V8_FLAGS.win64_unwinding_info.overwrite(self.saved_win64_unwinding_info);
        }
        if self.saved_interpreted_frames_native_stack != V8_FLAGS.interpreted_frames_native_stack.value() {
            V8_FLAGS.interpreted_frames_native_stack.overwrite(self.saved_interpreted_frames_native_stack);
        }
        if self.saved_print_builtin_size != V8_FLAGS.print_builtin_size.value() {
            V8_FLAGS.print_builtin_size.overwrite(self.saved_print_builtin_size);
        }
        //
        // Predictable mode related flags.
        //

        if self.saved_predictable != V8_FLAGS.predictable.value() {
            V8_FLAGS.predictable.overwrite(self.saved_predictable);
        }
        if self.saved_predictable_gc_schedule != V8_FLAGS.predictable_gc_schedule.value() {
            V8_FLAGS.predictable_gc_schedule.overwrite(self.saved_predictable_gc_schedule);
        }
        //
        // Threading related flags.
        //

        if self.saved_single_threaded != V8_FLAGS.single_threaded.value() {
            V8_FLAGS.single_threaded.overwrite(self.saved_single_threaded);
        }
        //
        // Parallel and concurrent GC (Orinoco) related flags.
        //
        if self.saved_single_threaded_gc != V8_FLAGS.single_threaded_gc.value() {
            V8_FLAGS.single_threaded_gc.overwrite(self.saved_single_threaded_gc);
        }
        if self.saved_single_threaded_gc_in_background != V8_FLAGS.single_threaded_gc_in_background.value() {
            V8_FLAGS.single_threaded_gc_in_background.overwrite(self.saved_single_threaded_gc_in_background);
        }
        if self.saved_parallel_pause_for_gc_in_background != V8_FLAGS.parallel_pause_for_gc_in_background.value() {
            V8_FLAGS.parallel_pause_for_gc_in_background.overwrite(self.saved_parallel_pause_for_gc_in_background);
        }
        if self.saved_incremental_marking_for_gc_in_background
            != V8_FLAGS.incremental_marking_for_gc_in_background.value()
        {
            V8_FLAGS
                .incremental_marking_for_gc_in_background
                .overwrite(self.saved_incremental_marking_for_gc_in_background);
        }
        if self.saved_shared_heap != V8_FLAGS.shared_heap.value() {
            V8_FLAGS.shared_heap.overwrite(self.saved_shared_heap);
        }
        if self.saved_empty_shared_heap != V8_FLAGS.empty_shared_heap.value() {
            V8_FLAGS.empty_shared_heap.overwrite(self.saved_empty_shared_heap);
        }
        if self.saved_proto_assign_seq_opt != V8_FLAGS.proto_assign_seq_opt.value() {
            V8_FLAGS.proto_assign_seq_opt.overwrite(self.saved_proto_assign_seq_opt);
        }
        if self.saved_proto_assign_seq_opt_count != V8_FLAGS.proto_assign_seq_opt_count.value() {
            V8_FLAGS.proto_assign_seq_opt_count.overwrite(self.saved_proto_assign_seq_opt_count);
        }
        if self.saved_proto_assign_seq_lazy_func_opt != V8_FLAGS.proto_assign_seq_lazy_func_opt.value() {
            V8_FLAGS.proto_assign_seq_lazy_func_opt.overwrite(self.saved_proto_assign_seq_lazy_func_opt);
        }
        if self.saved_private_field_bytecodes != V8_FLAGS.private_field_bytecodes.value() {
            V8_FLAGS.private_field_bytecodes.overwrite(self.saved_private_field_bytecodes);
        }
        if self.saved_track_array_buffer_views != V8_FLAGS.track_array_buffer_views.value() {
            V8_FLAGS.track_array_buffer_views.overwrite(self.saved_track_array_buffer_views);
        }
        if self.saved_superspreading != V8_FLAGS.superspreading.value() {
            V8_FLAGS.superspreading.overwrite(self.saved_superspreading);
        }
        if self.saved_fast_proxy_ic != V8_FLAGS.fast_proxy_ic.value() {
            V8_FLAGS.fast_proxy_ic.overwrite(self.saved_fast_proxy_ic);
        }
        if self.saved_is_standalone_d8_shell != V8_FLAGS.is_standalone_d8_shell.value() {
            V8_FLAGS.is_standalone_d8_shell.overwrite(self.saved_is_standalone_d8_shell);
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
        if self.saved_run_as_security_poc != V8_FLAGS.run_as_security_poc.value() {
            V8_FLAGS.run_as_security_poc.overwrite(self.saved_run_as_security_poc);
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
        if self.saved_run_as_sandbox_security_poc != V8_FLAGS.run_as_sandbox_security_poc.value() {
            V8_FLAGS.run_as_sandbox_security_poc.overwrite(self.saved_run_as_sandbox_security_poc);
        }
        self.saved_flags.destroy();
    }
}
