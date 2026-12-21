// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime.cc, src/runtime/runtime.h

use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashmap::{
    CustomMatcherHashMap, DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy,
    TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::check_3;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::once::call_once_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::ic::ic::{
    runtime_clone_object_ic_miss, runtime_clone_object_ic_slow, runtime_define_keyed_own_ic_miss,
    runtime_define_keyed_own_ic_slow, runtime_define_named_own_ic_miss, runtime_define_named_own_ic_slow,
    runtime_elements_transition_and_store_ic_miss, runtime_get_string_length_and_update_feedback,
    runtime_has_element_with_interceptor, runtime_keyed_has_ic_miss, runtime_keyed_load_ic_miss,
    runtime_keyed_store_ic_miss, runtime_keyed_store_ic_slow, runtime_load_element_with_interceptor,
    runtime_load_global_ic_miss, runtime_load_global_ic_slow, runtime_load_ic_miss, runtime_load_ic_miss_from_baseline,
    runtime_load_no_feedback_ic_miss, runtime_load_property_past_interceptor, runtime_load_with_receiver_ic_miss,
    runtime_load_with_receiver_no_feedback_ic_miss, runtime_object_assign_try_fastcase,
    runtime_patch_load_ic_uninitialized_baseline, runtime_store_callback_property, runtime_store_global_ic_miss,
    runtime_store_global_ic_no_feedback_miss, runtime_store_global_ic_slow, runtime_store_ic_miss,
    runtime_store_in_array_literal_ic_miss, runtime_store_in_array_literal_ic_slow,
    runtime_store_property_past_interceptor,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::runtime::runtime_array::{
    runtime_array_includes_slow, runtime_array_index_of, runtime_array_is_array, runtime_array_species_constructor,
    runtime_grow_array_elements, runtime_is_array, runtime_new_array, runtime_normalize_elements,
    runtime_transition_elements_kind, runtime_transition_elements_kind_with_kind,
};
use crate::src::runtime::runtime_atomics::{
    runtime_atomics_add, runtime_atomics_and, runtime_atomics_compare_exchange, runtime_atomics_exchange,
    runtime_atomics_load64, runtime_atomics_or, runtime_atomics_store64, runtime_atomics_sub, runtime_atomics_xor,
};
use crate::src::runtime::runtime_bigint::{
    runtime_bigint_compare_to_number, runtime_bigint_compare_to_string, runtime_bigint_equal_to_bigint,
    runtime_bigint_equal_to_number, runtime_bigint_equal_to_string, runtime_bigint_exponentiate,
    runtime_bigint_to_number, runtime_bigint_unary_op, runtime_to_bigint, runtime_to_bigint_convert_number,
};
use crate::src::runtime::runtime_classes::{
    runtime_define_class, runtime_load_from_super, runtime_load_keyed_from_super, runtime_store_keyed_to_super,
    runtime_store_to_super, runtime_throw_constructor_non_callable_error, runtime_throw_not_super_constructor,
    runtime_throw_static_prototype_error, runtime_throw_super_already_called_error, runtime_throw_super_not_called,
    runtime_throw_unsupported_super_error,
};
use crate::src::runtime::runtime_collections::{
    runtime_map_grow, runtime_map_shrink, runtime_ordered_hash_map_grow, runtime_ordered_hash_set_grow,
    runtime_ordered_hash_set_shrink, runtime_set_grow, runtime_set_shrink, runtime_the_hole,
    runtime_weak_collection_delete, runtime_weak_collection_set,
};
use crate::src::runtime::runtime_compiler::{
    runtime_check_turboshaft_type_of, runtime_compile_lazy, runtime_compile_optimized_osr,
    runtime_compile_optimized_osr_from_maglev, runtime_compile_optimized_osr_from_maglev_inlined,
    runtime_function_log_next_execution, runtime_install_baseline_code, runtime_install_sfi_code,
    runtime_log_or_trace_optimized_osr_entry, runtime_mark_lazy_deoptimized_or_flushed, runtime_notify_deoptimized,
    runtime_observe_node, runtime_optimize_maglev_eager, runtime_optimize_turbofan_eager,
    runtime_patch_binop_baseline_code, runtime_patch_binop_baseline_code_and_throw,
    runtime_patch_compare_op_baseline_code, runtime_patch_compare_op_baseline_code_and_throw,
    runtime_patch_unary_op_baseline_code, runtime_patch_unary_op_baseline_code_and_throw,
    runtime_resolve_possibly_direct_eval, runtime_start_maglev_optimize_job, runtime_start_turbofan_optimize_job,
    runtime_verify_type,
};
use crate::src::runtime::runtime_date::runtime_date_current_time;
use crate::src::runtime::runtime_debug::{
    runtime_clear_stepping, runtime_collect_garbage, runtime_debug_async_function_suspended,
    runtime_debug_break_at_entry, runtime_debug_break_on_bytecode, runtime_debug_collect_coverage,
    runtime_debug_collect_wasm_coverage, runtime_debug_get_loaded_script_ids, runtime_debug_on_function_call,
    runtime_debug_prepare_step_in_suspended_generator, runtime_debug_promise_then, runtime_debug_toggle_block_coverage,
    runtime_debug_toggle_precise_coverage, runtime_function_get_inferred_name, runtime_get_break_locations,
    runtime_get_generator_scope_count, runtime_get_generator_scope_details, runtime_handle_debugger_statement,
    runtime_inc_block_counter, runtime_is_break_on_exception, runtime_iterable_for_each,
    runtime_profile_create_snapshot_data_blob, runtime_schedule_break, runtime_script_location_from_line2,
    runtime_set_generator_scope_variable_value,
};
use crate::src::runtime::runtime_forin::{runtime_for_in_enumerate, runtime_for_in_has_property};
use crate::src::runtime::runtime_function::{
    runtime_call, runtime_function_get_script_id, runtime_function_get_script_source,
    runtime_function_get_script_source_position, runtime_function_get_source_code, runtime_function_is_api_function,
};
use crate::src::runtime::runtime_futex::{
    runtime_atomics_num_unresolved_async_promises_for_testing, runtime_atomics_num_waiters_for_testing,
    runtime_set_allow_atomics_wait,
};
use crate::src::runtime::runtime_generator::{
    runtime_async_function_await, runtime_async_function_enter, runtime_async_function_reject,
    runtime_async_function_resolve, runtime_async_generator_await, runtime_async_generator_reject,
    runtime_async_generator_resolve, runtime_async_generator_yield_with_await, runtime_create_js_generator_object,
    runtime_generator_close, runtime_generator_get_function, runtime_generator_get_resume_mode,
    runtime_generator_yield_result,
};
use crate::src::runtime::runtime_internal::{
    runtime_access_check, runtime_add_lhs_is_string_constant_internalize,
    runtime_add_rhs_is_string_constant_internalize, runtime_allocate_byte_array, runtime_allocate_in_old_generation,
    runtime_allocate_in_shared_heap, runtime_allocate_in_young_generation, runtime_allow_dynamic_function,
    runtime_bytecode_budget_interrupt_ignition, runtime_bytecode_budget_interrupt_maglev,
    runtime_bytecode_budget_interrupt_sparkplug, runtime_bytecode_budget_interrupt_with_stack_check_ignition,
    runtime_bytecode_budget_interrupt_with_stack_check_sparkplug, runtime_bytecode_budget_loop_interrupt_maglev,
    runtime_create_async_from_sync_iterator, runtime_create_list_from_array_like, runtime_double_to_string_with_radix,
    runtime_fatal_invalid_size, runtime_fatal_process_out_of_memory_in_allocate_raw,
    runtime_fatal_process_out_of_memory_invalid_array_length, runtime_get_and_reset_runtime_call_stats,
    runtime_get_and_reset_turbo_profiling_data, runtime_get_initializer_function, runtime_get_template_object,
    runtime_handle_no_heap_writes_interrupts, runtime_increment_use_counter,
    runtime_invalidate_string_wrapper_to_primitive_protector, runtime_new_error, runtime_new_reference_error,
    runtime_new_type_error, runtime_notify_context_cell_state_will_change, runtime_ordinary_has_instance,
    runtime_propagate_exception, runtime_re_throw, runtime_re_throw_with_message,
    runtime_report_message_from_microtask, runtime_stack_guard, runtime_stack_guard_with_gap,
    runtime_terminate_execution, runtime_throw, runtime_throw_accessed_uninitialized_variable,
    runtime_throw_called_non_callable, runtime_throw_constructed_non_constructable,
    runtime_throw_constructor_returned_non_object, runtime_throw_invalid_string_length,
    runtime_throw_invalid_typed_array_alignment, runtime_throw_iterator_error,
    runtime_throw_iterator_result_not_an_object, runtime_throw_no_access, runtime_throw_not_constructor,
    runtime_throw_pattern_assignment_non_coercible, runtime_throw_range_error, runtime_throw_reference_error,
    runtime_throw_spread_arg_error, runtime_throw_stack_overflow, runtime_throw_symbol_async_iterator_invalid,
    runtime_throw_symbol_iterator_invalid, runtime_throw_target_non_function, runtime_throw_throw_method_missing,
    runtime_throw_type_error, runtime_throw_type_error_if_strict, runtime_typeof,
    runtime_unwind_and_find_exception_handler, runtime_vararg_stack_overflow,
};
use crate::src::runtime::runtime_intl::{
    runtime_format_list, runtime_format_list_to_parts, runtime_string_to_locale_lower_case,
    runtime_string_to_lower_case_intl, runtime_string_to_upper_case_intl,
};
use crate::src::runtime::runtime_literals::{
    runtime_create_array_literal, runtime_create_object_literal, runtime_create_regexp_literal,
    runtime_set_prototype_properties,
};
use crate::src::runtime::runtime_module::{
    runtime_dynamic_import_call, runtime_get_import_meta_object, runtime_get_module_namespace,
    runtime_get_module_namespace_export,
};
use crate::src::runtime::runtime_numbers::{
    runtime_float64_to_string_slow, runtime_is_smi, runtime_max_smi, runtime_number_to_string_slow,
    runtime_string_parse_float, runtime_string_parse_int, runtime_string_to_number,
};
use crate::src::runtime::runtime_object::{
    runtime_add_dictionary_property, runtime_add_private_brand, runtime_allocate_heap_number,
    runtime_check_fast_iterable_to_list_prototype, runtime_complete_inobject_slack_tracking_for_map,
    runtime_copy_data_properties, runtime_copy_data_properties_with_excluded_properties_on_stack,
    runtime_create_data_property, runtime_create_iter_result_object, runtime_create_private_accessors,
    runtime_define_accessor_property_unchecked, runtime_define_getter_property_unchecked,
    runtime_define_keyed_own_property_in_literal, runtime_define_object_own_property,
    runtime_define_setter_property_unchecked, runtime_delete_property, runtime_get_derived_map,
    runtime_get_function_name, runtime_get_own_property_descriptor_object, runtime_get_own_property_keys,
    runtime_get_private_member, runtime_get_property, runtime_has_fast_packed_elements, runtime_has_in_prototype_chain,
    runtime_has_own_const_data_property, runtime_has_private_member, runtime_has_property,
    runtime_internal_set_prototype, runtime_is_dict_property_const_tracking_enabled, runtime_is_js_receiver,
    runtime_iterable_to_list_with_interceptor, runtime_js_receiver_get_prototype_of,
    runtime_js_receiver_prevent_extensions_dont_throw, runtime_js_receiver_prevent_extensions_throw,
    runtime_js_receiver_set_prototype_of_dont_throw, runtime_js_receiver_set_prototype_of_throw,
    runtime_load_private_getter, runtime_load_private_setter, runtime_new_object, runtime_object_create,
    runtime_object_entries, runtime_object_entries_skip_fast_path, runtime_object_get_own_property_names,
    runtime_object_get_own_property_names_try_fast, runtime_object_has_own_property, runtime_object_is_extensible,
    runtime_object_keys, runtime_object_values, runtime_object_values_skip_fast_path,
    runtime_optimize_object_for_adding_multiple_properties, runtime_set_data_properties, runtime_set_function_name,
    runtime_set_keyed_property, runtime_set_named_property, runtime_set_own_property_ignore_attributes,
    runtime_set_private_member, runtime_shrink_name_dictionary, runtime_shrink_swiss_name_dictionary,
    runtime_swiss_table_add, runtime_swiss_table_allocate, runtime_swiss_table_delete, runtime_swiss_table_details_at,
    runtime_swiss_table_elements_count, runtime_swiss_table_equals, runtime_swiss_table_find_entry,
    runtime_swiss_table_key_at, runtime_swiss_table_update, runtime_swiss_table_value_at, runtime_to_fast_properties,
    runtime_to_length, runtime_to_name, runtime_to_number, runtime_to_numeric, runtime_to_object, runtime_to_string,
    runtime_try_migrate_instance, runtime_try_migrate_instance_and_mark_map_as_migration_target,
};
use crate::src::runtime::runtime_operators::{
    runtime_add, runtime_equal, runtime_greater_than, runtime_greater_than_or_equal, runtime_less_than,
    runtime_less_than_or_equal, runtime_not_equal, runtime_reference_equal, runtime_strict_equal,
    runtime_strict_not_equal,
};
use crate::src::runtime::runtime_promise::{
    runtime_construct_aggregate_error_helper, runtime_construct_internal_aggregate_error_helper,
    runtime_construct_suppressed_error, runtime_enqueue_microtask, runtime_perform_microtask_checkpoint,
    runtime_promise_hook_after, runtime_promise_hook_before, runtime_promise_hook_init,
    runtime_promise_reject_event_from_stack, runtime_promise_revoke_reject, runtime_reject_promise,
    runtime_resolve_promise, runtime_run_microtask_callback,
};
use crate::src::runtime::runtime_proxy::{
    runtime_check_proxy_delete_trap_result, runtime_check_proxy_get_set_trap_result,
    runtime_check_proxy_has_trap_result, runtime_get_property_with_receiver, runtime_is_js_proxy,
    runtime_js_proxy_get_handler, runtime_js_proxy_get_target, runtime_set_property_with_receiver,
};
use crate::src::runtime::runtime_regexp::{
    runtime_regexp_build_indices, runtime_regexp_exec, runtime_regexp_exec_multiple,
    runtime_regexp_experimental_oneshot_exec, runtime_regexp_grow_regexp_match_info,
    runtime_regexp_initialize_and_compile, runtime_regexp_match_global_atom, runtime_regexp_replace_rt,
    runtime_regexp_split, runtime_regexp_string_from_flags, runtime_string_replace_non_global_regexp_with_function,
    runtime_string_split,
};
use crate::src::runtime::runtime_scopes::{
    runtime_add_async_disposable_value, runtime_add_disposable_value, runtime_declare_eval_function,
    runtime_declare_eval_var, runtime_declare_globals, runtime_declare_module_exports, runtime_delete_lookup_slot,
    runtime_dispose_disposable_stack, runtime_handle_exceptions_in_dispose_disposable_stack,
    runtime_initialize_disposable_stack, runtime_load_lookup_slot, runtime_load_lookup_slot_for_call,
    runtime_load_lookup_slot_for_call_baseline, runtime_load_lookup_slot_inside_typeof, runtime_new_closure,
    runtime_new_function_context, runtime_new_rest_parameter, runtime_new_sloppy_arguments,
    runtime_new_strict_arguments, runtime_push_block_context, runtime_push_catch_context, runtime_push_with_context,
    runtime_store_global_no_hole_check_for_repl_let_or_const, runtime_store_lookup_slot_sloppy,
    runtime_store_lookup_slot_sloppy_hoisting, runtime_store_lookup_slot_strict,
    runtime_throw_await_using_assign_error, runtime_throw_const_assign_error, runtime_throw_using_assign_error,
};
use crate::src::runtime::runtime_shadow_realm::{
    runtime_shadow_realm_import_value, runtime_shadow_realm_throw, runtime_shadow_realm_wrapped_function_create,
};
use crate::src::runtime::runtime_strings::{
    runtime_flatten_string, runtime_get_substitution, runtime_internalize_string, runtime_string_add,
    runtime_string_add_lhs_is_string_constant_internalize, runtime_string_add_rhs_is_string_constant_internalize,
    runtime_string_builder_concat, runtime_string_char_code_at, runtime_string_code_point_at, runtime_string_compare,
    runtime_string_equal, runtime_string_escape_quotes, runtime_string_greater_than,
    runtime_string_greater_than_or_equal, runtime_string_is_well_formed, runtime_string_last_index_of,
    runtime_string_less_than, runtime_string_less_than_or_equal, runtime_string_max_length,
    runtime_string_replace_one_char_with_string, runtime_string_substring, runtime_string_to_array,
    runtime_string_to_well_formed,
};
use crate::src::runtime::runtime_symbol::{
    runtime_create_private_brand_symbol, runtime_create_private_name_symbol, runtime_create_private_symbol,
    runtime_symbol_descriptive_string, runtime_symbol_is_private,
};
use crate::src::runtime::runtime_test::{
    runtime_abort, runtime_abort_csa_dcheck, runtime_abort_js, runtime_active_tier_is_ignition,
    runtime_active_tier_is_maglev, runtime_active_tier_is_sparkplug, runtime_active_tier_is_turbofan,
    runtime_allocate_heap_number_with_value, runtime_array_buffer_detach_force_wasm, runtime_array_iterator_protector,
    runtime_array_species_protector, runtime_assert_escape_analysis_elided, runtime_assert_not_peeled,
    runtime_assert_peeled, runtime_baseline_osr, runtime_bench_maglev, runtime_bench_turbofan, runtime_bigint_max_bits,
    runtime_block_at, runtime_clear_function_feedback, runtime_clear_megamorphic_stub_cache, runtime_compile_baseline,
    runtime_complete_inobject_slack_tracking, runtime_construct_cons_string, runtime_construct_double,
    runtime_construct_internalized_string, runtime_construct_sliced_string, runtime_construct_thin_string,
    runtime_consume_code_cache, runtime_current_frame_is_turbofan, runtime_debug_print,
    runtime_debug_print_cpp_heap_pointer_table, runtime_debug_print_cpp_heap_pointer_table_filter_tag,
    runtime_debug_print_external_pointer_table, runtime_debug_print_external_pointer_table_filter_tag,
    runtime_debug_print_float, runtime_debug_print_generic, runtime_debug_print_ptr, runtime_debug_print_word,
    runtime_debug_trace, runtime_debug_trace_minimal, runtime_deoptimize_function, runtime_deoptimize_now,
    runtime_disable_eager_inlining, runtime_disable_optimization_finalization, runtime_disallow_codegen_from_strings,
    runtime_disassemble_function, runtime_enable_code_logging_for_testing, runtime_ensure_feedback_vector_for_function,
    runtime_exhaust_interrupt_budget, runtime_finalize_optimization, runtime_force_flush,
    runtime_get_abstract_module_source, runtime_get_bytecode, runtime_get_callable, runtime_get_code_cache,
    runtime_get_feedback, runtime_get_function_for_current_frame, runtime_get_hole_nan, runtime_get_hole_nan_lower,
    runtime_get_hole_nan_upper, runtime_get_optimization_status, runtime_get_undefined_nan, runtime_get_undetectable,
    runtime_get_weak_collection_size, runtime_global_print, runtime_has_cow_elements, runtime_has_dictionary_elements,
    runtime_has_double_elements, runtime_has_elements_in_a_large_object_space, runtime_has_fast_elements,
    runtime_has_fast_properties, runtime_has_fixed_big_uint64_elements, runtime_has_fixed_bigint64_elements,
    runtime_has_fixed_float16_elements, runtime_has_fixed_float32_elements, runtime_has_fixed_float64_elements,
    runtime_has_fixed_int16_elements, runtime_has_fixed_int32_elements, runtime_has_fixed_int8_elements,
    runtime_has_fixed_uint16_elements, runtime_has_fixed_uint32_elements, runtime_has_fixed_uint8_clamped_elements,
    runtime_has_fixed_uint8_elements, runtime_has_holey_elements, runtime_has_object_elements,
    runtime_has_packed_elements, runtime_has_sloppy_arguments_elements, runtime_has_smi_elements,
    runtime_has_smi_or_object_elements, runtime_have_same_map, runtime_heap_object_verify, runtime_ics_are_enabled,
    runtime_in_large_object_space, runtime_in_young_generation, runtime_install_bytecode, runtime_is64_bit,
    runtime_is_atomics_wait_allowed, runtime_is_being_interpreted, runtime_is_concat_spreadable_protector,
    runtime_is_concurrent_recompilation_supported, runtime_is_efficiency_mode_enabled,
    runtime_is_in_place_internalizable_string, runtime_is_in_writable_shared_space, runtime_is_internalized_string,
    runtime_is_maglev_enabled, runtime_is_same_heap_object, runtime_is_shared_string, runtime_is_sparkplug_enabled,
    runtime_is_turbofan_enabled, runtime_is_undefined_double_enabled, runtime_is_wasm_tiering_predictable,
    runtime_leak_hole, runtime_major_gc_for_compiler_testing, runtime_map_iterator_protector,
    runtime_never_optimize_function, runtime_new_regexp_with_backtrack_limit, runtime_no_elements_protector,
    runtime_notify_context_disposed, runtime_optimize_function_on_next_call, runtime_optimize_maglev_on_next_call,
    runtime_optimize_osr, runtime_prepare_function_for_optimization, runtime_print_with_name_for_assert,
    runtime_promise_species_protector, runtime_regexp_has_bytecode, runtime_regexp_has_native_code,
    runtime_regexp_is_unmodified, runtime_regexp_quick_check_rejects, runtime_regexp_species_protector,
    runtime_regexp_type_tag, runtime_resume, runtime_running_in_simulator, runtime_runtime_evaluate_repl,
    runtime_schedule_gc_in_stack_check, runtime_serialize_deserialize_now, runtime_set_allocation_timeout,
    runtime_set_battery_saver_mode, runtime_set_dispatch_table_gc_interval, runtime_set_force_slow_path,
    runtime_set_iterator_protector, runtime_set_priority_best_effort, runtime_set_priority_user_blocking,
    runtime_set_priority_user_visible, runtime_share_object, runtime_shared_gc, runtime_simulate_newspace_full,
    runtime_string_is_flat, runtime_string_is_one_byte_representation, runtime_string_iterator_protector,
    runtime_string_to_c_string, runtime_string_utf8_value, runtime_string_wrapper_to_primitive_protector,
    runtime_system_break, runtime_take_heap_snapshot, runtime_trace_enter, runtime_trace_exit,
    runtime_turbofan_static_assert, runtime_typed_array_species_protector, runtime_verify_get_js_builtin_state,
    runtime_wait_for_background_optimization, runtime_wait_until_blocked,
};
use crate::src::runtime::runtime_test_wasm::{
    runtime_build_ref_type_bitfield, runtime_check_is_on_central_stack, runtime_count_unoptimized_wasm_to_js_wrapper,
    runtime_disallow_wasm_codegen, runtime_estimate_current_memory_consumption, runtime_flush_liftoff_code,
    runtime_freeze_wasm_lazy_compilation, runtime_generate_wasm_compilation_hints, runtime_get_wasm_exception_tag_id,
    runtime_get_wasm_exception_values, runtime_get_wasm_recovered_trap_count,
    runtime_has_unoptimized_wasm_to_js_wrapper, runtime_is_liftoff_function, runtime_is_turbo_fan_function,
    runtime_is_uncompiled_wasm_function, runtime_is_wasm_code, runtime_is_wasm_debug_function,
    runtime_is_wasm_partial_oob_write_noop, runtime_is_wasm_trap_handler_enabled, runtime_set_wasm_compile_controls,
    runtime_set_wasm_instantiate_controls, runtime_wasm_array, runtime_wasm_compiled_export_wrappers_count,
    runtime_wasm_deopts_executed_count, runtime_wasm_deopts_executed_for_function, runtime_wasm_enter_debugging,
    runtime_wasm_generate_random_module, runtime_wasm_get_number_of_instances, runtime_wasm_leave_debugging,
    runtime_wasm_num_code_spaces, runtime_wasm_struct, runtime_wasm_switch_to_the_central_stack_count,
    runtime_wasm_tier_up_function, runtime_wasm_trace_enter, runtime_wasm_trace_exit, runtime_wasm_trace_global,
    runtime_wasm_trace_memory, runtime_wasm_trigger_code_gc, runtime_wasm_trigger_tier_up_for_testing,
};
use crate::src::runtime::runtime_typedarray::{
    runtime_array_buffer_detach, runtime_array_buffer_max_byte_length, runtime_array_buffer_set_detach_key,
    runtime_growable_shared_array_buffer_byte_length, runtime_typed_array_copy_elements,
    runtime_typed_array_get_buffer, runtime_typed_array_set, runtime_typed_array_sort_fast,
};
use crate::src::runtime::runtime_utils::ObjectPair;
use crate::src::runtime::runtime_wasm::{
    runtime_clear_wasm_suspender_resume_field, runtime_is_wasm_external_function, runtime_throw_wasm_error,
    runtime_throw_wasm_fx_suspend_error, runtime_throw_wasm_jspi_suspend_error, runtime_throw_wasm_stack_overflow,
    runtime_tier_up_js_to_wasm_wrapper, runtime_tier_up_wasm_to_js_wrapper, runtime_wasm_allocate_continuation,
    runtime_wasm_allocate_descriptor_struct, runtime_wasm_allocate_feedback_vector, runtime_wasm_allocate_suspender,
    runtime_wasm_array_copy, runtime_wasm_array_init_segment, runtime_wasm_array_new_segment,
    runtime_wasm_cast_to_special_primitive_array, runtime_wasm_compile_lazy, runtime_wasm_configure_all_prototypes,
    runtime_wasm_configure_all_prototypes_opt, runtime_wasm_debug_break, runtime_wasm_extern_convert_any,
    runtime_wasm_function_table_get, runtime_wasm_function_table_set, runtime_wasm_i32_atomic_wait,
    runtime_wasm_i64_atomic_wait, runtime_wasm_internal_function_create_external, runtime_wasm_js_to_wasm_object,
    runtime_wasm_liftoff_deopt_finish, runtime_wasm_managed_object_wait32, runtime_wasm_managed_object_wait64,
    runtime_wasm_managed_object_wait_ref, runtime_wasm_memory_grow, runtime_wasm_re_throw, runtime_wasm_ref_func,
    runtime_wasm_stack_guard, runtime_wasm_stack_guard_loop, runtime_wasm_string_add_no_map_check_shared,
    runtime_wasm_string_as_wtf8, runtime_wasm_string_const, runtime_wasm_string_encode_wtf16,
    runtime_wasm_string_encode_wtf8, runtime_wasm_string_encode_wtf8_array, runtime_wasm_string_from_code_point,
    runtime_wasm_string_hash, runtime_wasm_string_measure_utf8, runtime_wasm_string_measure_wtf8,
    runtime_wasm_string_new_segment_wtf8, runtime_wasm_string_new_wtf16, runtime_wasm_string_new_wtf16_array,
    runtime_wasm_string_new_wtf8, runtime_wasm_string_new_wtf8_array, runtime_wasm_string_to_utf8_array,
    runtime_wasm_string_view_wtf8_encode, runtime_wasm_string_view_wtf8_slice, runtime_wasm_substring,
    runtime_wasm_substring_shared, runtime_wasm_suspended, runtime_wasm_table_copy, runtime_wasm_table_fill,
    runtime_wasm_table_grow, runtime_wasm_table_init, runtime_wasm_throw, runtime_wasm_throw_data_view_detached_error,
    runtime_wasm_throw_data_view_type_error, runtime_wasm_throw_js_type_error, runtime_wasm_throw_range_error,
    runtime_wasm_throw_type_error, runtime_wasm_trigger_tier_up, runtime_wasm_type_assertion_failed,
    runtime_wasm_waitqueue_new, runtime_wasm_wasm_to_js_object,
};
use crate::src::runtime::runtime_weak_refs::{
    runtime_js_finalization_registry_register_weak_cell_with_unregister_token, runtime_js_weak_ref_add_to_kept_objects,
};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::utils::compare_chars_equal;
use rt::{Place as _, Ptr, Text as _};

// * Each intrinsic is exposed in JavaScript via:
//    * %#name, which is always a runtime call.
//    * (optionally) %_#name, which can be inlined or just a runtime call, the
//      compiler in question decides.
//
// * IntrinsicTypes are Runtime::RUNTIME and Runtime::INLINE, respectively.
//
// * IDs are Runtime::k##name and Runtime::kInline##name, respectively.
//
// * All intrinsics have a C++ implementation Runtime_##name.
//
// * Each compiler has an explicit list of intrinsics it supports, falling back
//   to a simple runtime call if necessary.

// Entries have the form F(name, number of arguments, number of return values):
// A variable number of arguments is specified by a -1, additional restrictions
// are specified by inline comments. To declare only the runtime version (no
// inline), use the F macro below. To declare the runtime version and the inline
// version simultaneously, use the I macro below.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RuntimeCallProperty {
    CannotTriggerGC,
}

pub unsafe fn runtime_abort_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_abort(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_abort_csa_dcheck_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_abort_csa_dcheck(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_abort_js_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_abort_js(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_access_check_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_access_check(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_active_tier_is_ignition_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_active_tier_is_ignition(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_active_tier_is_maglev_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_active_tier_is_maglev(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_active_tier_is_sparkplug_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_active_tier_is_sparkplug(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_active_tier_is_turbofan_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_active_tier_is_turbofan(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_async_disposable_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_async_disposable_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_dictionary_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_dictionary_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_disposable_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_disposable_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_lhs_is_string_constant_internalize_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_lhs_is_string_constant_internalize(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_private_brand_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_private_brand(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_add_rhs_is_string_constant_internalize_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_add_rhs_is_string_constant_internalize(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_byte_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_byte_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_heap_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_heap_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_heap_number_with_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_heap_number_with_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_in_old_generation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_in_old_generation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_in_shared_heap_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_in_shared_heap(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allocate_in_young_generation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allocate_in_young_generation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_allow_dynamic_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_allow_dynamic_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_buffer_detach_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_buffer_detach(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_buffer_detach_force_wasm_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_buffer_detach_force_wasm(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_buffer_max_byte_length_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_buffer_max_byte_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_buffer_set_detach_key_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_buffer_set_detach_key(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_includes_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_includes_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_index_of_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_index_of(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_is_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_is_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_iterator_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_iterator_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_species_constructor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_species_constructor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_array_species_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_array_species_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_assert_escape_analysis_elided_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_assert_escape_analysis_elided(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_assert_not_peeled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_assert_not_peeled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_assert_peeled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_assert_peeled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_function_await_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_function_await(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_function_enter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_function_enter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_function_reject_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_function_reject(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_function_resolve_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_function_resolve(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_generator_await_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_generator_await(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_generator_reject_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_generator_reject(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_generator_resolve_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_generator_resolve(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_async_generator_yield_with_await_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_async_generator_yield_with_await(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_add_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_add(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_and_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_and(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_compare_exchange_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_compare_exchange(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_exchange_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_exchange(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_load64_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_load64(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_num_unresolved_async_promises_for_testing_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_atomics_num_unresolved_async_promises_for_testing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_num_waiters_for_testing_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_num_waiters_for_testing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_or_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_or(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_store64_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_store64(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_sub_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_sub(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_atomics_xor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_atomics_xor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_baseline_osr_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_baseline_osr(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bench_maglev_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bench_maglev(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bench_turbofan_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bench_turbofan(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_compare_to_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_compare_to_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_compare_to_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_compare_to_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_equal_to_bigint_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_equal_to_bigint(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_equal_to_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_equal_to_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_equal_to_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_equal_to_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_exponentiate_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_exponentiate(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_max_bits_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_max_bits(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_to_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_to_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bigint_unary_op_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bigint_unary_op(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_block_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_block_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_build_ref_type_bitfield_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_build_ref_type_bitfield(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_ignition_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_bytecode_budget_interrupt_with_stack_check_ignition(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_sparkplug_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_bytecode_budget_interrupt_with_stack_check_sparkplug(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_interrupt_ignition_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bytecode_budget_interrupt_ignition(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_interrupt_maglev_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bytecode_budget_interrupt_maglev(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_interrupt_sparkplug_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bytecode_budget_interrupt_sparkplug(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_bytecode_budget_loop_interrupt_maglev_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_bytecode_budget_loop_interrupt_maglev(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_call(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_fast_iterable_to_list_prototype_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_fast_iterable_to_list_prototype(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_is_on_central_stack_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_is_on_central_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_proxy_delete_trap_result_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_proxy_delete_trap_result(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_proxy_get_set_trap_result_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_proxy_get_set_trap_result(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_proxy_has_trap_result_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_proxy_has_trap_result(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_check_turboshaft_type_of_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_check_turboshaft_type_of(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clear_function_feedback_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clear_function_feedback(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clear_megamorphic_stub_cache_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clear_megamorphic_stub_cache(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clear_stepping_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clear_stepping(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clear_wasm_suspender_resume_field_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clear_wasm_suspender_resume_field(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clone_object_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clone_object_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_clone_object_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_clone_object_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_collect_garbage_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_collect_garbage(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_compile_baseline_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_compile_baseline(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_compile_lazy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_compile_lazy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_compile_optimized_osr_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_compile_optimized_osr(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_compile_optimized_osr_from_maglev_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_compile_optimized_osr_from_maglev(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_compile_optimized_osr_from_maglev_inlined_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_compile_optimized_osr_from_maglev_inlined(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_complete_inobject_slack_tracking_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_complete_inobject_slack_tracking(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_complete_inobject_slack_tracking_for_map_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_complete_inobject_slack_tracking_for_map(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_aggregate_error_helper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_aggregate_error_helper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_cons_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_cons_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_double_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_double(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_internal_aggregate_error_helper_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_construct_internal_aggregate_error_helper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_internalized_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_internalized_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_sliced_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_sliced_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_suppressed_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_suppressed_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_construct_thin_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_construct_thin_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_consume_code_cache_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_consume_code_cache(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_copy_data_properties_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_copy_data_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_copy_data_properties_with_excluded_properties_on_stack_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_copy_data_properties_with_excluded_properties_on_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_count_unoptimized_wasm_to_js_wrapper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_count_unoptimized_wasm_to_js_wrapper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_array_literal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_array_literal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_async_from_sync_iterator_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_async_from_sync_iterator(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_data_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_data_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_iter_result_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_iter_result_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_js_generator_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_js_generator_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_list_from_array_like_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_list_from_array_like(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_object_literal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_object_literal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_private_accessors_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_private_accessors(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_private_brand_symbol_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_private_brand_symbol(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_private_name_symbol_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_private_name_symbol(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_private_symbol_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_private_symbol(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_create_regexp_literal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_create_regexp_literal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_current_frame_is_turbofan_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_current_frame_is_turbofan(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_date_current_time_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_date_current_time(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_async_function_suspended_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_async_function_suspended(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_break_at_entry_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_break_at_entry(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_collect_coverage_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_collect_coverage(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_collect_wasm_coverage_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_collect_wasm_coverage(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_get_loaded_script_ids_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_get_loaded_script_ids(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_on_function_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_on_function_call(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_prepare_step_in_suspended_generator_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_debug_prepare_step_in_suspended_generator(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_cpp_heap_pointer_table(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_cpp_heap_pointer_table_filter_tag_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_debug_print_cpp_heap_pointer_table_filter_tag(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_external_pointer_table_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_external_pointer_table(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_external_pointer_table_filter_tag_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_debug_print_external_pointer_table_filter_tag(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_float_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_float(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_generic_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_generic(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_ptr_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_ptr(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_print_word_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_print_word(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_promise_then_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_promise_then(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_toggle_block_coverage_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_toggle_block_coverage(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_toggle_precise_coverage_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_toggle_precise_coverage(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_trace_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_trace(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_debug_trace_minimal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_debug_trace_minimal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_declare_eval_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_declare_eval_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_declare_eval_var_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_declare_eval_var(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_declare_globals_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_declare_globals(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_declare_module_exports_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_declare_module_exports(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_accessor_property_unchecked_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_accessor_property_unchecked(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_class_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_class(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_getter_property_unchecked_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_getter_property_unchecked(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_keyed_own_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_keyed_own_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_keyed_own_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_keyed_own_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_keyed_own_property_in_literal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_keyed_own_property_in_literal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_named_own_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_named_own_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_named_own_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_named_own_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_object_own_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_object_own_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_define_setter_property_unchecked_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_define_setter_property_unchecked(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_delete_lookup_slot_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_delete_lookup_slot(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_delete_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_delete_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_deoptimize_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_deoptimize_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_deoptimize_now_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_deoptimize_now(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_disable_eager_inlining_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_disable_eager_inlining(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_disable_optimization_finalization_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_disable_optimization_finalization(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_disallow_codegen_from_strings_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_disallow_codegen_from_strings(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_disallow_wasm_codegen_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_disallow_wasm_codegen(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_disassemble_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_disassemble_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_dispose_disposable_stack_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_dispose_disposable_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_double_to_string_with_radix_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_double_to_string_with_radix(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_dynamic_import_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_dynamic_import_call(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_elements_transition_and_store_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_elements_transition_and_store_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_enable_code_logging_for_testing_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_enable_code_logging_for_testing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_enqueue_microtask_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_enqueue_microtask(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ensure_feedback_vector_for_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ensure_feedback_vector_for_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_estimate_current_memory_consumption_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_estimate_current_memory_consumption(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_exhaust_interrupt_budget_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_exhaust_interrupt_budget(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_fatal_invalid_size_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_fatal_invalid_size(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_fatal_process_out_of_memory_in_allocate_raw_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_fatal_process_out_of_memory_in_allocate_raw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_fatal_process_out_of_memory_invalid_array_length_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_fatal_process_out_of_memory_invalid_array_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_finalize_optimization_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_finalize_optimization(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_flatten_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_flatten_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_float64_to_string_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_float64_to_string_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_flush_liftoff_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_flush_liftoff_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_for_in_enumerate_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_for_in_enumerate(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_for_in_has_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_for_in_has_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_force_flush_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_force_flush(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_format_list_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_format_list(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_format_list_to_parts_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_format_list_to_parts(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_freeze_wasm_lazy_compilation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_freeze_wasm_lazy_compilation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_get_inferred_name_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_get_inferred_name(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_get_script_id_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_get_script_id(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_get_script_source_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_get_script_source(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_get_script_source_position_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_get_script_source_position(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_get_source_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_get_source_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_is_api_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_is_api_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_function_log_next_execution_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_function_log_next_execution(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_generate_wasm_compilation_hints_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_generate_wasm_compilation_hints(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_generator_close_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_generator_close(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_generator_get_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_generator_get_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_generator_get_resume_mode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_generator_get_resume_mode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_generator_yield_result_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_generator_yield_result(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_abstract_module_source_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_abstract_module_source(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_and_reset_runtime_call_stats_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_and_reset_runtime_call_stats(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_and_reset_turbo_profiling_data_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_and_reset_turbo_profiling_data(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_break_locations_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_break_locations(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_bytecode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_bytecode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_callable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_callable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_code_cache_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_code_cache(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_derived_map_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_derived_map(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_feedback_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_feedback(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_function_for_current_frame_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_function_for_current_frame(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_function_name_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_function_name(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_generator_scope_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_generator_scope_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_generator_scope_details_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_generator_scope_details(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_hole_nan_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_hole_nan(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_hole_nan_lower_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_hole_nan_lower(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_hole_nan_upper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_hole_nan_upper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_import_meta_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_import_meta_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_initializer_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_initializer_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_module_namespace_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_module_namespace(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_module_namespace_export_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_module_namespace_export(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_optimization_status_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_optimization_status(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_own_property_descriptor_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_own_property_descriptor_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_own_property_keys_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_own_property_keys(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_private_member_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_private_member(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_property_with_receiver_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_property_with_receiver(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_string_length_and_update_feedback_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_string_length_and_update_feedback(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_substitution_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_substitution(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_template_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_template_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_undefined_nan_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_undefined_nan(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_undetectable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_undetectable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_wasm_exception_tag_id_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_wasm_exception_tag_id(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_wasm_exception_values_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_wasm_exception_values(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_wasm_recovered_trap_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_wasm_recovered_trap_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_get_weak_collection_size_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_get_weak_collection_size(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_global_print_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_global_print(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_greater_than_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_greater_than(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_greater_than_or_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_greater_than_or_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_grow_array_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_grow_array_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_growable_shared_array_buffer_byte_length_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_growable_shared_array_buffer_byte_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_handle_debugger_statement_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_handle_debugger_statement(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_handle_exceptions_in_dispose_disposable_stack_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_handle_exceptions_in_dispose_disposable_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_handle_no_heap_writes_interrupts_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_handle_no_heap_writes_interrupts(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_cow_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_cow_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_dictionary_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_dictionary_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_double_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_double_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_element_with_interceptor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_element_with_interceptor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_elements_in_a_large_object_space_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_elements_in_a_large_object_space(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fast_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fast_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fast_packed_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fast_packed_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fast_properties_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fast_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_bigint64_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_bigint64_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_big_uint64_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_big_uint64_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_float16_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_float16_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_float32_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_float32_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_float64_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_float64_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_int16_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_int16_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_int32_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_int32_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_int8_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_int8_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_uint16_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_uint16_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_uint32_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_uint32_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_uint8_clamped_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_uint8_clamped_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_fixed_uint8_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_fixed_uint8_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_holey_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_holey_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_in_prototype_chain_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_in_prototype_chain(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_object_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_object_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_own_const_data_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_own_const_data_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_packed_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_packed_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_private_member_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_private_member(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_sloppy_arguments_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_sloppy_arguments_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_smi_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_smi_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_smi_or_object_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_smi_or_object_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_has_unoptimized_wasm_to_js_wrapper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_has_unoptimized_wasm_to_js_wrapper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_have_same_map_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_have_same_map(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_heap_object_verify_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_heap_object_verify(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ics_are_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ics_are_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_in_large_object_space_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_in_large_object_space(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_in_young_generation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_in_young_generation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_inc_block_counter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_inc_block_counter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_increment_use_counter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_increment_use_counter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_initialize_disposable_stack_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_initialize_disposable_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_install_baseline_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_install_baseline_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_install_bytecode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_install_bytecode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_install_sfi_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_install_sfi_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_internal_set_prototype_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_internal_set_prototype(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_internalize_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_internalize_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_invalidate_string_wrapper_to_primitive_protector_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_invalidate_string_wrapper_to_primitive_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is64_bit_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is64_bit(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_atomics_wait_allowed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_atomics_wait_allowed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_being_interpreted_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_being_interpreted(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_break_on_exception_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_break_on_exception(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_concat_spreadable_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_concat_spreadable_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_concurrent_recompilation_supported_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_concurrent_recompilation_supported(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_dict_property_const_tracking_enabled_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_is_dict_property_const_tracking_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_efficiency_mode_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_efficiency_mode_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_in_place_internalizable_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_in_place_internalizable_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_in_writable_shared_space_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_in_writable_shared_space(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_internalized_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_internalized_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_js_proxy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_js_proxy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_js_receiver_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_js_receiver(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_liftoff_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_liftoff_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_maglev_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_maglev_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_same_heap_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_same_heap_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_shared_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_shared_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_smi_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_smi(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_sparkplug_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_sparkplug_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_turbo_fan_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_turbo_fan_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_turbofan_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_turbofan_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_uncompiled_wasm_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_uncompiled_wasm_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_undefined_double_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_undefined_double_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_debug_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_debug_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_external_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_external_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_partial_oob_write_noop_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_partial_oob_write_noop(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_tiering_predictable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_tiering_predictable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_is_wasm_trap_handler_enabled_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_is_wasm_trap_handler_enabled(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_iterable_for_each_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_iterable_for_each(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_iterable_to_list_with_interceptor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_iterable_to_list_with_interceptor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_finalization_registry_register_weak_cell_with_unregister_token_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_js_finalization_registry_register_weak_cell_with_unregister_token(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_proxy_get_handler_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_proxy_get_handler(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_proxy_get_target_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_proxy_get_target(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_receiver_get_prototype_of_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_receiver_get_prototype_of(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_receiver_prevent_extensions_dont_throw_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_js_receiver_prevent_extensions_dont_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_receiver_prevent_extensions_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_receiver_prevent_extensions_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_receiver_set_prototype_of_dont_throw_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_js_receiver_set_prototype_of_dont_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_receiver_set_prototype_of_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_receiver_set_prototype_of_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_js_weak_ref_add_to_kept_objects_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_js_weak_ref_add_to_kept_objects(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_keyed_has_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_keyed_has_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_keyed_load_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_keyed_load_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_keyed_store_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_keyed_store_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_keyed_store_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_keyed_store_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_leak_hole_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_leak_hole(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_less_than_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_less_than(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_less_than_or_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_less_than_or_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_element_with_interceptor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_element_with_interceptor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_from_super_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_from_super(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_global_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_global_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_global_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_global_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_ic_miss_from_baseline_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_ic_miss_from_baseline(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_keyed_from_super_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_keyed_from_super(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_lookup_slot_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_lookup_slot(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_lookup_slot_for_call_baseline_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_lookup_slot_for_call_baseline(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_lookup_slot_inside_typeof_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_lookup_slot_inside_typeof(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_no_feedback_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_no_feedback_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_private_getter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_private_getter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_private_setter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_private_setter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_property_past_interceptor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_property_past_interceptor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_with_receiver_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_with_receiver_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_with_receiver_no_feedback_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_load_with_receiver_no_feedback_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_log_or_trace_optimized_osr_entry_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_log_or_trace_optimized_osr_entry(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_major_gc_for_compiler_testing_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_major_gc_for_compiler_testing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_map_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_map_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_map_iterator_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_map_iterator_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_map_shrink_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_map_shrink(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_mark_lazy_deoptimized_or_flushed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_mark_lazy_deoptimized_or_flushed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_max_smi_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_max_smi(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_never_optimize_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_never_optimize_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_closure_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_closure(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_function_context_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_function_context(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_reference_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_reference_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_regexp_with_backtrack_limit_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_regexp_with_backtrack_limit(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_rest_parameter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_rest_parameter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_sloppy_arguments_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_sloppy_arguments(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_strict_arguments_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_strict_arguments(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_new_type_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_new_type_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_no_elements_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_no_elements_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_normalize_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_normalize_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_not_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_not_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_notify_context_cell_state_will_change_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_notify_context_cell_state_will_change(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_notify_context_disposed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_notify_context_disposed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_notify_deoptimized_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_notify_deoptimized(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_number_to_string_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_number_to_string_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_assign_try_fastcase_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_assign_try_fastcase(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_create_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_create(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_entries_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_entries(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_entries_skip_fast_path_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_entries_skip_fast_path(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_get_own_property_names_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_get_own_property_names(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_get_own_property_names_try_fast_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_get_own_property_names_try_fast(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_has_own_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_has_own_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_is_extensible_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_is_extensible(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_keys_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_keys(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_values_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_values(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_object_values_skip_fast_path_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_object_values_skip_fast_path(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_observe_node_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_observe_node(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_function_on_next_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_optimize_function_on_next_call(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_maglev_eager_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_optimize_maglev_eager(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_maglev_on_next_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_optimize_maglev_on_next_call(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_object_for_adding_multiple_properties_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_optimize_object_for_adding_multiple_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_osr_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_optimize_osr(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_optimize_turbofan_eager_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_optimize_turbofan_eager(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ordered_hash_map_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ordered_hash_map_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ordered_hash_set_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ordered_hash_set_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ordered_hash_set_shrink_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ordered_hash_set_shrink(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_ordinary_has_instance_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_ordinary_has_instance(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_binop_baseline_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_binop_baseline_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_binop_baseline_code_and_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_binop_baseline_code_and_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_compare_op_baseline_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_compare_op_baseline_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_compare_op_baseline_code_and_throw_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_patch_compare_op_baseline_code_and_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_load_ic_uninitialized_baseline_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_load_ic_uninitialized_baseline(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_unary_op_baseline_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_unary_op_baseline_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_patch_unary_op_baseline_code_and_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_patch_unary_op_baseline_code_and_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_perform_microtask_checkpoint_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_perform_microtask_checkpoint(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_prepare_function_for_optimization_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_prepare_function_for_optimization(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_print_with_name_for_assert_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_print_with_name_for_assert(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_profile_create_snapshot_data_blob_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_profile_create_snapshot_data_blob(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_hook_after_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_hook_after(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_hook_before_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_hook_before(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_hook_init_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_hook_init(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_reject_event_from_stack_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_reject_event_from_stack(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_revoke_reject_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_revoke_reject(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_promise_species_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_promise_species_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_propagate_exception_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_propagate_exception(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_push_block_context_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_push_block_context(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_push_catch_context_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_push_catch_context(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_push_with_context_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_push_with_context(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_re_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_re_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_re_throw_with_message_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_re_throw_with_message(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_reference_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_reference_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_build_indices_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_build_indices(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_exec_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_exec(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_exec_multiple_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_exec_multiple(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_experimental_oneshot_exec_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_experimental_oneshot_exec(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_grow_regexp_match_info_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_grow_regexp_match_info(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_initialize_and_compile_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_initialize_and_compile(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_match_global_atom_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_match_global_atom(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_replace_rt_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_replace_rt(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_species_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_species_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_split_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_split(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_string_from_flags_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_string_from_flags(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_has_bytecode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_has_bytecode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_has_native_code_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_has_native_code(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_is_unmodified_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_is_unmodified(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_quick_check_rejects_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_quick_check_rejects(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_regexp_type_tag_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_regexp_type_tag(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_reject_promise_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_reject_promise(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_report_message_from_microtask_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_report_message_from_microtask(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_resolve_possibly_direct_eval_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_resolve_possibly_direct_eval(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_resolve_promise_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_resolve_promise(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_resume_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_resume(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_run_microtask_callback_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_run_microtask_callback(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_running_in_simulator_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_running_in_simulator(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_runtime_evaluate_repl_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_runtime_evaluate_repl(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_schedule_break_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_schedule_break(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_schedule_gc_in_stack_check_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_schedule_gc_in_stack_check(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_script_location_from_line2_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_script_location_from_line2(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_serialize_deserialize_now_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_serialize_deserialize_now(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_allocation_timeout_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_allocation_timeout(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_allow_atomics_wait_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_allow_atomics_wait(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_battery_saver_mode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_battery_saver_mode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_data_properties_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_data_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_dispatch_table_gc_interval_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_dispatch_table_gc_interval(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_force_slow_path_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_force_slow_path(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_function_name_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_function_name(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_generator_scope_variable_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_generator_scope_variable_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_iterator_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_iterator_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_keyed_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_keyed_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_named_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_named_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_own_property_ignore_attributes_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_own_property_ignore_attributes(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_priority_best_effort_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_priority_best_effort(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_priority_user_blocking_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_priority_user_blocking(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_priority_user_visible_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_priority_user_visible(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_private_member_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_private_member(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_property_with_receiver_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_property_with_receiver(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_prototype_properties_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_prototype_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_shrink_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_shrink(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_wasm_compile_controls_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_wasm_compile_controls(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_set_wasm_instantiate_controls_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_set_wasm_instantiate_controls(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shadow_realm_import_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shadow_realm_import_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shadow_realm_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shadow_realm_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shadow_realm_wrapped_function_create_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shadow_realm_wrapped_function_create(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_share_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_share_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shared_gc_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shared_gc(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shrink_name_dictionary_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shrink_name_dictionary(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_shrink_swiss_name_dictionary_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_shrink_swiss_name_dictionary(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_simulate_newspace_full_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_simulate_newspace_full(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_stack_guard_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_stack_guard(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_stack_guard_with_gap_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_stack_guard_with_gap(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_start_maglev_optimize_job_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_start_maglev_optimize_job(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_start_turbofan_optimize_job_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_start_turbofan_optimize_job(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_callback_property_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_callback_property(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_global_ic_no_feedback_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_global_ic_no_feedback_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_global_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_global_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_global_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_global_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_global_no_hole_check_for_repl_let_or_const_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_store_global_no_hole_check_for_repl_let_or_const(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_in_array_literal_ic_miss_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_in_array_literal_ic_miss(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_in_array_literal_ic_slow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_in_array_literal_ic_slow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_keyed_to_super_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_keyed_to_super(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_lookup_slot_sloppy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_lookup_slot_sloppy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_lookup_slot_sloppy_hoisting_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_lookup_slot_sloppy_hoisting(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_lookup_slot_strict_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_lookup_slot_strict(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_property_past_interceptor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_property_past_interceptor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_store_to_super_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_store_to_super(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_strict_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_strict_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_strict_not_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_strict_not_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_add_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_add(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_add_lhs_is_string_constant_internalize_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_string_add_lhs_is_string_constant_internalize(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_add_rhs_is_string_constant_internalize_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_string_add_rhs_is_string_constant_internalize(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_builder_concat_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_builder_concat(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_char_code_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_char_code_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_code_point_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_code_point_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_compare_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_compare(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_escape_quotes_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_escape_quotes(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_greater_than_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_greater_than(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_greater_than_or_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_greater_than_or_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_is_flat_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_is_flat(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_is_one_byte_representation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_is_one_byte_representation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_is_well_formed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_is_well_formed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_iterator_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_iterator_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_last_index_of_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_last_index_of(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_less_than_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_less_than(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_less_than_or_equal_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_less_than_or_equal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_max_length_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_max_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_parse_float_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_parse_float(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_parse_int_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_parse_int(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_replace_non_global_regexp_with_function_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_string_replace_non_global_regexp_with_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_replace_one_char_with_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_replace_one_char_with_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_split_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_split(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_substring_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_substring(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_c_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_c_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_locale_lower_case_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_locale_lower_case(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_lower_case_intl_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_lower_case_intl(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_upper_case_intl_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_upper_case_intl(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_to_well_formed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_to_well_formed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_utf8_value_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_utf8_value(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_string_wrapper_to_primitive_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_string_wrapper_to_primitive_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_add_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_add(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_allocate_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_allocate(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_delete_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_delete(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_details_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_details_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_elements_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_elements_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_equals_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_equals(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_find_entry_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_find_entry(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_key_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_key_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_update_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_update(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_swiss_table_value_at_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_swiss_table_value_at(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_symbol_descriptive_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_symbol_descriptive_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_symbol_is_private_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_symbol_is_private(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_system_break_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_system_break(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_take_heap_snapshot_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_take_heap_snapshot(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_terminate_execution_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_terminate_execution(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_the_hole_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_the_hole(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_accessed_uninitialized_variable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_accessed_uninitialized_variable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_await_using_assign_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_await_using_assign_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_called_non_callable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_called_non_callable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_const_assign_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_const_assign_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_constructed_non_constructable_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_constructed_non_constructable(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_constructor_non_callable_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_constructor_non_callable_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_constructor_returned_non_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_constructor_returned_non_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_invalid_string_length_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_invalid_string_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_invalid_typed_array_alignment_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_invalid_typed_array_alignment(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_iterator_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_iterator_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_iterator_result_not_an_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_iterator_result_not_an_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_no_access_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_no_access(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_not_constructor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_not_constructor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_not_super_constructor_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_not_super_constructor(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_pattern_assignment_non_coercible_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_pattern_assignment_non_coercible(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_range_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_range_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_reference_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_reference_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_spread_arg_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_spread_arg_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_stack_overflow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_stack_overflow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_static_prototype_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_static_prototype_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_super_already_called_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_super_already_called_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_super_not_called_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_super_not_called(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_symbol_async_iterator_invalid_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_symbol_async_iterator_invalid(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_symbol_iterator_invalid_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_symbol_iterator_invalid(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_target_non_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_target_non_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_throw_method_missing_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_throw_method_missing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_type_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_type_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_type_error_if_strict_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_type_error_if_strict(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_unsupported_super_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_unsupported_super_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_using_assign_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_using_assign_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_wasm_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_wasm_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_wasm_fx_suspend_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_wasm_fx_suspend_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_wasm_jspi_suspend_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_wasm_jspi_suspend_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_throw_wasm_stack_overflow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_throw_wasm_stack_overflow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_tier_up_js_to_wasm_wrapper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_tier_up_js_to_wasm_wrapper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_tier_up_wasm_to_js_wrapper_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_tier_up_wasm_to_js_wrapper(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_bigint_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_bigint(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_bigint_convert_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_bigint_convert_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_fast_properties_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_fast_properties(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_length_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_length(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_name_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_name(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_number_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_number(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_numeric_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_numeric(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_to_string_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_to_string(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_trace_enter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_trace_enter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_trace_exit_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_trace_exit(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_transition_elements_kind_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_transition_elements_kind(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_transition_elements_kind_with_kind_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_transition_elements_kind_with_kind(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_try_migrate_instance_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_try_migrate_instance(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_try_migrate_instance_and_mark_map_as_migration_target_plain(
    p0: i32,
    p1: *mut usize,
    p2: *mut Isolate,
) -> usize {
    runtime_try_migrate_instance_and_mark_map_as_migration_target(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_turbofan_static_assert_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_turbofan_static_assert(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typed_array_copy_elements_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typed_array_copy_elements(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typed_array_get_buffer_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typed_array_get_buffer(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typed_array_set_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typed_array_set(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typed_array_sort_fast_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typed_array_sort_fast(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typed_array_species_protector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typed_array_species_protector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_typeof_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_typeof(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_unwind_and_find_exception_handler_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_unwind_and_find_exception_handler(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_vararg_stack_overflow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_vararg_stack_overflow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_verify_get_js_builtin_state_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_verify_get_js_builtin_state(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_verify_type_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_verify_type(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wait_for_background_optimization_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wait_for_background_optimization(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wait_until_blocked_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wait_until_blocked(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_allocate_continuation_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_allocate_continuation(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_allocate_descriptor_struct_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_allocate_descriptor_struct(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_allocate_feedback_vector_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_allocate_feedback_vector(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_allocate_suspender_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_allocate_suspender(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_array_copy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_array_copy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_array_init_segment_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_array_init_segment(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_array_new_segment_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_array_new_segment(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_cast_to_special_primitive_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_cast_to_special_primitive_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_compile_lazy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_compile_lazy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_compiled_export_wrappers_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_compiled_export_wrappers_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_configure_all_prototypes_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_configure_all_prototypes(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_configure_all_prototypes_opt_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_configure_all_prototypes_opt(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_debug_break_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_debug_break(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_deopts_executed_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_deopts_executed_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_deopts_executed_for_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_deopts_executed_for_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_enter_debugging_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_enter_debugging(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_extern_convert_any_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_extern_convert_any(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_function_table_get_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_function_table_get(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_function_table_set_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_function_table_set(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_generate_random_module_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_generate_random_module(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_get_number_of_instances_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_get_number_of_instances(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_i32_atomic_wait_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_i32_atomic_wait(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_i64_atomic_wait_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_i64_atomic_wait(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_internal_function_create_external_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_internal_function_create_external(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_js_to_wasm_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_js_to_wasm_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_leave_debugging_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_leave_debugging(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_liftoff_deopt_finish_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_liftoff_deopt_finish(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_managed_object_wait32_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_managed_object_wait32(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_managed_object_wait64_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_managed_object_wait64(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_managed_object_wait_ref_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_managed_object_wait_ref(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_memory_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_memory_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_num_code_spaces_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_num_code_spaces(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_re_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_re_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_ref_func_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_ref_func(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_stack_guard_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_stack_guard(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_stack_guard_loop_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_stack_guard_loop(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_add_no_map_check_shared_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_add_no_map_check_shared(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_as_wtf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_as_wtf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_const_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_const(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_encode_wtf16_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_encode_wtf16(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_encode_wtf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_encode_wtf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_encode_wtf8_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_encode_wtf8_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_from_code_point_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_from_code_point(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_hash_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_hash(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_measure_utf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_measure_utf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_measure_wtf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_measure_wtf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_new_segment_wtf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_new_segment_wtf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_new_wtf16_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_new_wtf16(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_new_wtf16_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_new_wtf16_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_new_wtf8_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_new_wtf8(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_new_wtf8_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_new_wtf8_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_to_utf8_array_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_to_utf8_array(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_view_wtf8_encode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_view_wtf8_encode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_string_view_wtf8_slice_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_string_view_wtf8_slice(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_struct_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_struct(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_substring_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_substring(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_substring_shared_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_substring_shared(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_suspended_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_suspended(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_switch_to_the_central_stack_count_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_switch_to_the_central_stack_count(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_table_copy_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_table_copy(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_table_fill_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_table_fill(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_table_grow_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_table_grow(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_table_init_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_table_init(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_data_view_detached_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw_data_view_detached_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_data_view_type_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw_data_view_type_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_js_type_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw_js_type_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_range_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw_range_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_throw_type_error_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_throw_type_error(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_tier_up_function_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_tier_up_function(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trace_enter_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trace_enter(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trace_exit_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trace_exit(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trace_global_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trace_global(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trace_memory_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trace_memory(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trigger_code_gc_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trigger_code_gc(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trigger_tier_up_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trigger_tier_up(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_trigger_tier_up_for_testing_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_trigger_tier_up_for_testing(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_type_assertion_failed_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_type_assertion_failed(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_waitqueue_new_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_waitqueue_new(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_wasm_wasm_to_js_object_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_wasm_wasm_to_js_object(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_weak_collection_delete_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_weak_collection_delete(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_weak_collection_set_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> usize {
    runtime_weak_collection_set(p0, Ptr::new(p1), Ptr::new(p2))
}

// ---------------------------------------------------------------------------
// Runtime provides access to all C++ runtime functions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionId {
    DebugBreakOnBytecode,
    LoadLookupSlotForCall,
    ArrayIncludes_Slow,
    ArrayIndexOf,
    ArrayIsArray,
    ArraySpeciesConstructor,
    GrowArrayElements,
    IsArray,
    NewArray,
    NormalizeElements,
    TransitionElementsKind,
    TransitionElementsKindWithKind,
    AtomicsLoad64,
    AtomicsStore64,
    AtomicsAdd,
    AtomicsAnd,
    AtomicsCompareExchange,
    AtomicsExchange,
    AtomicsNumWaitersForTesting,
    AtomicsNumUnresolvedAsyncPromisesForTesting,
    AtomicsOr,
    AtomicsSub,
    AtomicsXor,
    SetAllowAtomicsWait,
    BigIntCompareToNumber,
    BigIntCompareToString,
    BigIntEqualToBigInt,
    BigIntEqualToNumber,
    BigIntEqualToString,
    BigIntExponentiate,
    BigIntToNumber,
    BigIntUnaryOp,
    ToBigInt,
    ToBigIntConvertNumber,
    ThrowConstructorNonCallableError,
    ThrowNotSuperConstructor,
    ThrowStaticPrototypeError,
    ThrowSuperAlreadyCalledError,
    ThrowSuperNotCalled,
    ThrowUnsupportedSuperError,
    DefineClass,
    LoadFromSuper,
    LoadKeyedFromSuper,
    StoreKeyedToSuper,
    StoreToSuper,
    MapGrow,
    MapShrink,
    OrderedHashSetGrow,
    SetGrow,
    SetShrink,
    OrderedHashSetShrink,
    TheHole,
    WeakCollectionDelete,
    WeakCollectionSet,
    OrderedHashMapGrow,
    CompileOptimizedOSR,
    CompileOptimizedOSRFromMaglev,
    CompileOptimizedOSRFromMaglevInlined,
    LogOrTraceOptimizedOSREntry,
    CompileLazy,
    InstallBaselineCode,
    InstallSFICode,
    NotifyDeoptimized,
    ObserveNode,
    ResolvePossiblyDirectEval,
    VerifyType,
    CheckTurboshaftTypeOf,
    PatchCompareOpBaselineCode,
    PatchCompareOpBaselineCodeAndThrow,
    PatchBinopBaselineCode,
    PatchBinopBaselineCodeAndThrow,
    PatchUnaryOpBaselineCode,
    PatchUnaryOpBaselineCodeAndThrow,
    FunctionLogNextExecution,
    OptimizeMaglevEager,
    StartMaglevOptimizeJob,
    OptimizeTurbofanEager,
    StartTurbofanOptimizeJob,
    MarkLazyDeoptimizedOrFlushed,
    DateCurrentTime,
    ClearStepping,
    CollectGarbage,
    DebugAsyncFunctionSuspended,
    DebugBreakAtEntry,
    DebugCollectCoverage,
    DebugGetLoadedScriptIds,
    DebugOnFunctionCall,
    DebugPrepareStepInSuspendedGenerator,
    DebugPromiseThen,
    DebugToggleBlockCoverage,
    DebugTogglePreciseCoverage,
    FunctionGetInferredName,
    GetBreakLocations,
    GetGeneratorScopeCount,
    GetGeneratorScopeDetails,
    HandleDebuggerStatement,
    IsBreakOnException,
    IterableForEach,
    ProfileCreateSnapshotDataBlob,
    ScheduleBreak,
    ScriptLocationFromLine2,
    SetGeneratorScopeVariableValue,
    IncBlockCounter,
    ForInEnumerate,
    ForInHasProperty,
    Call,
    FunctionGetScriptSource,
    FunctionGetScriptId,
    FunctionGetScriptSourcePosition,
    FunctionGetSourceCode,
    FunctionIsAPIFunction,
    AsyncFunctionAwait,
    AsyncFunctionEnter,
    AsyncFunctionReject,
    AsyncFunctionResolve,
    AsyncGeneratorAwait,
    AsyncGeneratorReject,
    AsyncGeneratorResolve,
    AsyncGeneratorYieldWithAwait,
    CreateJSGeneratorObject,
    GeneratorClose,
    GeneratorGetFunction,
    GeneratorGetResumeMode,
    ElementsTransitionAndStoreIC_Miss,
    KeyedLoadIC_Miss,
    KeyedStoreIC_Miss,
    DefineKeyedOwnIC_Miss,
    StoreInArrayLiteralIC_Miss,
    DefineNamedOwnIC_Slow,
    KeyedStoreIC_Slow,
    DefineKeyedOwnIC_Slow,
    LoadElementWithInterceptor,
    LoadGlobalIC_Miss,
    LoadGlobalIC_Slow,
    LoadIC_Miss,
    LoadIC_Miss_FromBaseline,
    PatchLoadICUninitializedBaseline,
    GetStringLengthAndUpdateFeedback,
    LoadNoFeedbackIC_Miss,
    LoadWithReceiverIC_Miss,
    LoadWithReceiverNoFeedbackIC_Miss,
    LoadPropertyPastInterceptor,
    StoreCallbackProperty,
    StoreGlobalIC_Miss,
    StoreGlobalICNoFeedback_Miss,
    StoreGlobalIC_Slow,
    StoreIC_Miss,
    DefineNamedOwnIC_Miss,
    StoreInArrayLiteralIC_Slow,
    StorePropertyPastInterceptor,
    CloneObjectIC_Slow,
    CloneObjectIC_Miss,
    KeyedHasIC_Miss,
    HasElementWithInterceptor,
    ObjectAssignTryFastcase,
    Throw,
    ThrowTargetNonFunction,
    ThrowCalledNonCallable,
    ThrowConstructedNonConstructable,
    ThrowConstructorReturnedNonObject,
    ThrowInvalidStringLength,
    ThrowInvalidTypedArrayAlignment,
    ThrowIteratorError,
    ThrowSpreadArgError,
    ThrowIteratorResultNotAnObject,
    ThrowNoAccess,
    ThrowNotConstructor,
    ThrowPatternAssignmentNonCoercible,
    ThrowRangeError,
    ThrowReferenceError,
    ThrowAccessedUninitializedVariable,
    VarargStackOverflow,
    ThrowStackOverflow,
    ThrowSymbolAsyncIteratorInvalid,
    ThrowSymbolIteratorInvalid,
    ThrowThrowMethodMissing,
    ThrowTypeError,
    ThrowTypeErrorIfStrict,
    ReThrow,
    ReThrowWithMessage,
    AccessCheck,
    AllocateByteArray,
    AllocateInYoungGeneration,
    AllocateInOldGeneration,
    AllocateInSharedHeap,
    AllowDynamicFunction,
    CreateAsyncFromSyncIterator,
    CreateListFromArrayLike,
    DoubleToStringWithRadix,
    FatalProcessOutOfMemoryInAllocateRaw,
    FatalProcessOutOfMemoryInvalidArrayLength,
    FatalInvalidSize,
    GetAndResetRuntimeCallStats,
    GetAndResetTurboProfilingData,
    GetTemplateObject,
    IncrementUseCounter,
    InvalidateStringWrapperToPrimitiveProtector,
    BytecodeBudgetInterrupt_Ignition,
    BytecodeBudgetInterruptWithStackCheck_Ignition,
    BytecodeBudgetInterrupt_Sparkplug,
    BytecodeBudgetInterruptWithStackCheck_Sparkplug,
    BytecodeBudgetInterrupt_Maglev,
    BytecodeBudgetLoopInterrupt_Maglev,
    NotifyContextCellStateWillChange,
    NewError,
    NewReferenceError,
    NewTypeError,
    OrdinaryHasInstance,
    PropagateException,
    ReportMessageFromMicrotask,
    RunMicrotaskCallback,
    PerformMicrotaskCheckpoint,
    StackGuard,
    HandleNoHeapWritesInterrupts,
    StackGuardWithGap,
    TerminateExecution,
    Typeof,
    UnwindAndFindExceptionHandler,
    AddLhsIsStringConstantInternalize,
    AddRhsIsStringConstantInternalize,
    FormatList,
    FormatListToParts,
    StringToLowerCaseIntl,
    StringToLocaleLowerCase,
    StringToUpperCaseIntl,
    CreateArrayLiteral,
    CreateObjectLiteral,
    SetPrototypeProperties,
    CreateRegExpLiteral,
    DynamicImportCall,
    GetImportMetaObject,
    GetModuleNamespace,
    GetModuleNamespaceExport,
    ArrayBufferMaxByteLength,
    IsSmi,
    MaxSmi,
    NumberToStringSlow,
    Float64ToStringSlow,
    StringParseFloat,
    StringParseInt,
    StringToNumber,
    AddAsyncDisposableValue,
    AddDictionaryProperty,
    AddDisposableValue,
    AddPrivateBrand,
    AllocateHeapNumber,
    CompleteInobjectSlackTrackingForMap,
    CopyDataProperties,
    CopyDataPropertiesWithExcludedPropertiesOnStack,
    CreateDataProperty,
    CreateIterResultObject,
    IterableToListWithInterceptor,
    CheckFastIterableToListPrototype,
    CreatePrivateAccessors,
    DefineAccessorPropertyUnchecked,
    DefineKeyedOwnPropertyInLiteral,
    DefineGetterPropertyUnchecked,
    DefineSetterPropertyUnchecked,
    DeleteProperty,
    DisposeDisposableStack,
    GeneratorYieldResult,
    GetDerivedMap,
    GetFunctionName,
    GetOwnPropertyDescriptorObject,
    GetOwnPropertyKeys,
    GetPrivateMember,
    GetProperty,
    HandleExceptionsInDisposeDisposableStack,
    HasFastPackedElements,
    HasInPrototypeChain,
    HasPrivateMember,
    HasProperty,
    InitializeDisposableStack,
    InternalSetPrototype,
    IsJSReceiver,
    JSReceiverPreventExtensionsDontThrow,
    JSReceiverPreventExtensionsThrow,
    JSReceiverGetPrototypeOf,
    JSReceiverSetPrototypeOfDontThrow,
    JSReceiverSetPrototypeOfThrow,
    LoadPrivateGetter,
    LoadPrivateSetter,
    NewObject,
    ObjectCreate,
    ObjectEntries,
    ObjectEntriesSkipFastPath,
    ObjectGetOwnPropertyNames,
    ObjectGetOwnPropertyNamesTryFast,
    ObjectHasOwnProperty,
    HasOwnConstDataProperty,
    ObjectIsExtensible,
    ObjectKeys,
    ObjectValues,
    ObjectValuesSkipFastPath,
    OptimizeObjectForAddingMultipleProperties,
    SetDataProperties,
    SetFunctionName,
    SetKeyedProperty,
    DefineObjectOwnProperty,
    SetNamedProperty,
    SetOwnPropertyIgnoreAttributes,
    ShrinkNameDictionary,
    ShrinkSwissNameDictionary,
    ToFastProperties,
    ToLength,
    ToName,
    ToNumber,
    ToNumeric,
    ToObject,
    ToString,
    TryMigrateInstance,
    TryMigrateInstanceAndMarkMapAsMigrationTarget,
    SetPrivateMember,
    SwissTableAdd,
    SwissTableAllocate,
    SwissTableDelete,
    SwissTableDetailsAt,
    SwissTableElementsCount,
    SwissTableEquals,
    SwissTableFindEntry,
    SwissTableUpdate,
    SwissTableValueAt,
    SwissTableKeyAt,
    Add,
    Equal,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    NotEqual,
    StrictEqual,
    StrictNotEqual,
    ReferenceEqual,
    EnqueueMicrotask,
    PromiseHookAfter,
    PromiseHookBefore,
    PromiseHookInit,
    PromiseRejectEventFromStack,
    PromiseRevokeReject,
    RejectPromise,
    ResolvePromise,
    ConstructSuppressedError,
    ConstructAggregateErrorHelper,
    ConstructInternalAggregateErrorHelper,
    CheckProxyGetSetTrapResult,
    CheckProxyHasTrapResult,
    CheckProxyDeleteTrapResult,
    GetPropertyWithReceiver,
    IsJSProxy,
    JSProxyGetHandler,
    JSProxyGetTarget,
    SetPropertyWithReceiver,
    RegExpBuildIndices,
    RegExpGrowRegExpMatchInfo,
    RegExpExecMultiple,
    RegExpInitializeAndCompile,
    RegExpMatchGlobalAtom,
    RegExpReplaceRT,
    RegExpSplit,
    RegExpStringFromFlags,
    StringReplaceNonGlobalRegExpWithFunction,
    StringSplit,
    RegExpExec,
    RegExpExperimentalOneshotExec,
    ThrowConstAssignError,
    ThrowUsingAssignError,
    ThrowAwaitUsingAssignError,
    DeclareEvalFunction,
    DeclareEvalVar,
    DeclareGlobals,
    DeclareModuleExports,
    DeleteLookupSlot,
    LoadLookupSlot,
    LoadLookupSlotInsideTypeof,
    LoadLookupSlotForCall_Baseline,
    NewClosure,
    NewFunctionContext,
    NewRestParameter,
    NewSloppyArguments,
    NewStrictArguments,
    PushBlockContext,
    PushCatchContext,
    PushWithContext,
    StoreGlobalNoHoleCheckForReplLetOrConst,
    StoreLookupSlot_Sloppy,
    StoreLookupSlot_SloppyHoisting,
    StoreLookupSlot_Strict,
    ShadowRealmWrappedFunctionCreate,
    ShadowRealmImportValue,
    ShadowRealmThrow,
    FlattenString,
    GetSubstitution,
    InternalizeString,
    StringAdd,
    StringAdd_LhsIsStringConstant_Internalize,
    StringAdd_RhsIsStringConstant_Internalize,
    StringBuilderConcat,
    StringCharCodeAt,
    StringCodePointAt,
    StringCompare,
    StringEqual,
    StringEscapeQuotes,
    StringGreaterThan,
    StringGreaterThanOrEqual,
    StringIsWellFormed,
    StringLastIndexOf,
    StringLessThan,
    StringLessThanOrEqual,
    StringMaxLength,
    StringReplaceOneCharWithString,
    StringSubstring,
    StringToArray,
    StringToWellFormed,
    CreatePrivateNameSymbol,
    CreatePrivateBrandSymbol,
    CreatePrivateSymbol,
    SymbolDescriptiveString,
    SymbolIsPrivate,
    Abort,
    AbortCSADcheck,
    AbortJS,
    ActiveTierIsIgnition,
    ActiveTierIsSparkplug,
    ActiveTierIsMaglev,
    ActiveTierIsTurbofan,
    AllocateHeapNumberWithValue,
    ArrayBufferDetachForceWasm,
    ArrayIteratorProtector,
    ArraySpeciesProtector,
    AssertNotPeeled,
    AssertPeeled,
    BaselineOsr,
    BenchMaglev,
    BenchTurbofan,
    BigIntMaxBits,
    BlockAt,
    VerifyGetJSBuiltinState,
    ClearFunctionFeedback,
    ClearMegamorphicStubCache,
    CompileBaseline,
    CompleteInobjectSlackTracking,
    ConstructConsString,
    ConstructDouble,
    ConstructInternalizedString,
    ConstructSlicedString,
    ConstructThinString,
    ConsumeCodeCache,
    CurrentFrameIsTurbofan,
    DebugPrint,
    DebugPrintCppHeapPointerTable,
    DebugPrintCppHeapPointerTableFilterTag,
    DebugPrintExternalPointerTable,
    DebugPrintExternalPointerTableFilterTag,
    DebugPrintGeneric,
    DebugPrintFloat,
    DebugPrintPtr,
    DebugPrintWord,
    DebugTrace,
    DebugTraceMinimal,
    DeoptimizeFunction,
    DisableEagerInlining,
    DisableOptimizationFinalization,
    DisallowCodegenFromStrings,
    DisassembleFunction,
    EnableCodeLoggingForTesting,
    EnsureFeedbackVectorForFunction,
    FinalizeOptimization,
    ForceFlush,
    MajorGCForCompilerTesting,
    GetAbstractModuleSource,
    GetBytecode,
    ExhaustInterruptBudget,
    GetCallable,
    GetCodeCache,
    GetFeedback,
    GetFunctionForCurrentFrame,
    GetInitializerFunction,
    GetOptimizationStatus,
    GetUndetectable,
    GetWeakCollectionSize,
    GlobalPrint,
    HasCowElements,
    HasDictionaryElements,
    HasDoubleElements,
    HasElementsInALargeObjectSpace,
    HasFastElements,
    HasFastProperties,
    HasFixedBigInt64Elements,
    HasFixedBigUint64Elements,
    HasFixedFloat16Elements,
    HasFixedFloat32Elements,
    HasFixedFloat64Elements,
    HasFixedInt16Elements,
    HasFixedInt32Elements,
    HasFixedInt8Elements,
    HasFixedUint16Elements,
    HasFixedUint32Elements,
    HasFixedUint8ClampedElements,
    HasFixedUint8Elements,
    HasHoleyElements,
    HasObjectElements,
    HasPackedElements,
    HasSloppyArgumentsElements,
    HasSmiElements,
    HasSmiOrObjectElements,
    HaveSameMap,
    HeapObjectVerify,
    ICsAreEnabled,
    InLargeObjectSpace,
    InstallBytecode,
    InYoungGeneration,
    Is64Bit,
    IsAtomicsWaitAllowed,
    IsBeingInterpreted,
    IsConcatSpreadableProtector,
    IsConcurrentRecompilationSupported,
    IsDictPropertyConstTrackingEnabled,
    IsEfficiencyModeEnabled,
    IsInPlaceInternalizableString,
    IsInternalizedString,
    StringToCString,
    StringUtf8Value,
    IsUndefinedDoubleEnabled,
    IsMaglevEnabled,
    IsSameHeapObject,
    IsSharedString,
    IsInWritableSharedSpace,
    IsSparkplugEnabled,
    IsTurbofanEnabled,
    IsWasmTieringPredictable,
    MapIteratorProtector,
    NeverOptimizeFunction,
    NewRegExpWithBacktrackLimit,
    NoElementsProtector,
    NotifyContextDisposed,
    SetPriorityBestEffort,
    SetPriorityUserVisible,
    SetPriorityUserBlocking,
    OptimizeMaglevOnNextCall,
    OptimizeFunctionOnNextCall,
    OptimizeOsr,
    PrepareFunctionForOptimization,
    PrintWithNameForAssert,
    PromiseSpeciesProtector,
    RegExpSpeciesProtector,
    RegexpHasBytecode,
    RegexpHasNativeCode,
    RegexpIsUnmodified,
    RegexpQuickCheckRejects,
    RegexpTypeTag,
    Resume,
    RunningInSimulator,
    RuntimeEvaluateREPL,
    ScheduleGCInStackCheck,
    SerializeDeserializeNow,
    SetAllocationTimeout,
    SetDispatchTableGCInterval,
    SetBatterySaverMode,
    SetForceSlowPath,
    SetIteratorProtector,
    SharedGC,
    ShareObject,
    SimulateNewspaceFull,
    StringIsFlat,
    StringIsOneByteRepresentation,
    StringIteratorProtector,
    StringWrapperToPrimitiveProtector,
    SystemBreak,
    TakeHeapSnapshot,
    TraceEnter,
    TraceExit,
    TurbofanStaticAssert,
    AssertEscapeAnalysisElided,
    TypedArraySpeciesProtector,
    WaitForBackgroundOptimization,
    WaitUntilBlocked,
    DeoptimizeNow,
    LeakHole,
    GetHoleNaNLower,
    GetHoleNaNUpper,
    GetHoleNaN,
    GetUndefinedNaN,
    ArrayBufferDetach,
    ArrayBufferSetDetachKey,
    GrowableSharedArrayBufferByteLength,
    TypedArrayCopyElements,
    TypedArrayGetBuffer,
    TypedArraySet,
    TypedArraySortFast,
    ThrowWasmJSPISuspendError,
    ThrowWasmFXSuspendError,
    ThrowWasmError,
    ThrowWasmStackOverflow,
    WasmI32AtomicWait,
    WasmI64AtomicWait,
    WasmManagedObjectWait32,
    WasmManagedObjectWait64,
    WasmManagedObjectWaitRef,
    WasmWaitqueueNew,
    WasmMemoryGrow,
    WasmStackGuard,
    WasmStackGuardLoop,
    WasmThrow,
    WasmReThrow,
    WasmThrowJSTypeError,
    WasmThrowTypeError,
    WasmThrowRangeError,
    WasmThrowDataViewTypeError,
    WasmThrowDataViewDetachedError,
    WasmRefFunc,
    WasmInternalFunctionCreateExternal,
    WasmFunctionTableGet,
    WasmFunctionTableSet,
    WasmTableInit,
    WasmTableCopy,
    WasmTableGrow,
    WasmTableFill,
    WasmJSToWasmObject,
    WasmWasmToJSObject,
    WasmExternConvertAny,
    WasmCompileLazy,
    WasmAllocateFeedbackVector,
    WasmLiftoffDeoptFinish,
    TierUpJSToWasmWrapper,
    IsWasmExternalFunction,
    TierUpWasmToJSWrapper,
    WasmTriggerTierUp,
    WasmDebugBreak,
    WasmAllocateDescriptorStruct,
    WasmArrayCopy,
    WasmArrayNewSegment,
    WasmArrayInitSegment,
    WasmAllocateSuspender,
    WasmSuspended,
    WasmAllocateContinuation,
    ClearWasmSuspenderResumeField,
    WasmCastToSpecialPrimitiveArray,
    WasmStringAdd_NoMapCheck_Shared,
    WasmStringNewSegmentWtf8,
    WasmStringNewWtf8,
    WasmStringNewWtf8Array,
    WasmStringNewWtf16,
    WasmStringNewWtf16Array,
    WasmStringConst,
    WasmStringMeasureUtf8,
    WasmStringMeasureWtf8,
    WasmStringEncodeWtf8,
    WasmStringEncodeWtf16,
    WasmStringEncodeWtf8Array,
    WasmStringToUtf8Array,
    WasmStringAsWtf8,
    WasmStringViewWtf8Encode,
    WasmStringViewWtf8Slice,
    WasmStringFromCodePoint,
    WasmStringHash,
    WasmSubstring,
    WasmSubstringShared,
    WasmConfigureAllPrototypes,
    WasmConfigureAllPrototypesOpt,
    DebugCollectWasmCoverage,
    WasmTypeAssertionFailed,
    BuildRefTypeBitfield,
    CheckIsOnCentralStack,
    CountUnoptimizedWasmToJSWrapper,
    DisallowWasmCodegen,
    EstimateCurrentMemoryConsumption,
    FlushLiftoffCode,
    FreezeWasmLazyCompilation,
    GenerateWasmCompilationHints,
    GetWasmExceptionTagId,
    GetWasmExceptionValues,
    GetWasmRecoveredTrapCount,
    HasUnoptimizedWasmToJSWrapper,
    IsLiftoffFunction,
    IsTurboFanFunction,
    IsUncompiledWasmFunction,
    IsWasmCode,
    IsWasmDebugFunction,
    IsWasmPartialOOBWriteNoop,
    IsWasmTrapHandlerEnabled,
    SetWasmCompileControls,
    SetWasmInstantiateControls,
    WasmArray,
    WasmCompiledExportWrappersCount,
    WasmDeoptsExecutedCount,
    WasmDeoptsExecutedForFunction,
    WasmEnterDebugging,
    WasmGenerateRandomModule,
    WasmGetNumberOfInstances,
    WasmLeaveDebugging,
    WasmNumCodeSpaces,
    WasmStruct,
    WasmSwitchToTheCentralStackCount,
    WasmTierUpFunction,
    WasmTraceEnter,
    WasmTraceExit,
    WasmTraceMemory,
    WasmTriggerCodeGC,
    WasmTraceGlobal,
    WasmTriggerTierUpForTesting,
    JSFinalizationRegistryRegisterWeakCellWithUnregisterToken,
    JSWeakRefAddToKeptObjects,
    InlineIncBlockCounter,
    InlineAsyncFunctionAwait,
    InlineAsyncFunctionEnter,
    InlineAsyncFunctionReject,
    InlineAsyncFunctionResolve,
    InlineAsyncGeneratorAwait,
    InlineAsyncGeneratorReject,
    InlineAsyncGeneratorResolve,
    InlineAsyncGeneratorYieldWithAwait,
    InlineCreateJSGeneratorObject,
    InlineGeneratorClose,
    InlineGeneratorGetResumeMode,
    InlineCreateAsyncFromSyncIterator,
    InlineAddLhsIsStringConstantInternalize,
    InlineAddRhsIsStringConstantInternalize,
    InlineGetImportMetaObject,
    InlineCopyDataProperties,
    InlineCopyDataPropertiesWithExcludedPropertiesOnStack,
    InlineCreateDataProperty,
    InlineCreateIterResultObject,
    InlineGeneratorYieldResult,
    InlineDeoptimizeNow,
    NumFunctions,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntrinsicType {
    RUNTIME,
    INLINE,
}

/// Intrinsic function descriptor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction {
    pub function_id: FunctionId,
    pub intrinsic_type: IntrinsicType,
    /// The JS name of the function.
    pub name: Ptr<i8>,
    /// For RUNTIME functions, this is the C++ entry point.
    /// For INLINE functions this is the C++ entry point of the fall back.
    pub entry: Ptr<rt::c_void>,
    /// The number of arguments expected. nargs is -1 if the function takes
    /// a variable number of arguments.
    pub nargs: i8,
    /// Size of result.  Most functions return a single pointer, size 1.
    pub result_size: i8,
}

impl FunctionId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::DebugBreakOnBytecode as i32 || number > Self::NumFunctions as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Runtime {
    pub const NUM_INLINE_FUNCTIONS: i32 = 22;
}

/// We don't put `can_trigger_gc` in Function, because we need to have static
/// access to this information in the RUNTIME_FUNCTION macro.
pub static CAN_TRIGGER_GC: rt::Const<[bool; 724]> = rt::Const::new([
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    RuntimeCallProperty::CannotTriggerGC as i32 != RuntimeCallProperty::CannotTriggerGC as i32,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
    true,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeState {
    pub redirected_intrinsic_functions: UniquePtrArray<DefaultDeleteArray<[RuntimeFunction; 0]>, RuntimeFunction>,
}

impl RuntimeState {
    #[inline]
    pub unsafe fn destroy(&self) { self.redirected_intrinsic_functions.destroy(); }

    #[inline]
    pub unsafe fn redirected_intrinsic_functions(&self) -> Ptr<RuntimeFunction> {
        self.redirected_intrinsic_functions.get()
    }

    #[inline]
    pub unsafe fn set_redirected_intrinsic_functions(&self, redirected_intrinsic_functions: Ptr<RuntimeFunction>) {
        self.redirected_intrinsic_functions.reset_with_ptr(redirected_intrinsic_functions);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { redirected_intrinsic_functions: UniquePtrArray::new() } }
}

// ---------------------------------------------------------------------------
// Constants used by interface to runtime functions.

/// A set of bits returned by runtime_get_optimization_status.
/// These bits must be in sync with bits defined in test/mjsunit/mjsunit.js
pub type OptimizationStatus = i32;
pub mod optimization_status {
    pub const IS_FUNCTION: i32 = 1 << 0;
    pub const NEVER_OPTIMIZE: i32 = 1 << 1;
    pub const MAYBE_DEOPTED: i32 = 1 << 2;
    pub const OPTIMIZED: i32 = 1 << 3;
    pub const MAGLEVVED: i32 = 1 << 4;
    pub const TURBO_FANNED: i32 = 1 << 5;
    pub const INTERPRETED: i32 = 1 << 6;
    pub const MARKED_FOR_OPTIMIZATION: i32 = 1 << 7;
    pub const MARKED_FOR_CONCURRENT_OPTIMIZATION: i32 = 1 << 8;
    pub const OPTIMIZING_CONCURRENTLY: i32 = 1 << 9;
    pub const IS_EXECUTING: i32 = 1 << 10;
    pub const TOPMOST_FRAME_IS_TURBO_FANNED: i32 = 1 << 11;
    pub const LITE_MODE: i32 = 1 << 12;
    pub const MARKED_FOR_DEOPTIMIZATION: i32 = 1 << 13;
    pub const BASELINE: i32 = 1 << 14;
    pub const TOPMOST_FRAME_IS_INTERPRETED: i32 = 1 << 15;
    pub const TOPMOST_FRAME_IS_BASELINE: i32 = 1 << 16;
    pub const IS_LAZY: i32 = 1 << 17;
    pub const TOPMOST_FRAME_IS_MAGLEV: i32 = 1 << 18;
    pub const OPTIMIZE_ON_NEXT_CALL_OPTIMIZES_TO_MAGLEV: i32 = 1 << 19;
    pub const OPTIMIZE_MAGLEV_OPTIMIZES_TO_TURBOFAN: i32 = 1 << 20;
    pub const MARKED_FOR_MAGLEV_OPTIMIZATION: i32 = 1 << 21;
    pub const MARKED_FOR_CONCURRENT_MAGLEV_OPTIMIZATION: i32 = 1 << 22;
}

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugPrintValueType {
    Word32,
    Word64,
    Float32,
    Float64,
    Tagged,
}

impl DebugPrintValueType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u16) -> Self {
        if number > Self::Tagged as u16 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn runtime_debug_break_on_bytecode_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> ObjectPair {
    runtime_debug_break_on_bytecode(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn runtime_load_lookup_slot_for_call_plain(p0: i32, p1: *mut usize, p2: *mut Isolate) -> ObjectPair {
    runtime_load_lookup_slot_for_call(p0, Ptr::new(p1), Ptr::new(p2))
}

// clang-format on

pub static INTRINSIC_FUNCTIONS: rt::Const<[RuntimeFunction; 724]> = rt::Const::new([
    RuntimeFunction {
        function_id: FunctionId::DebugBreakOnBytecode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugBreakOnBytecode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_break_on_bytecode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> ObjectPair,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 2,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadLookupSlotForCall,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadLookupSlotForCall".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_lookup_slot_for_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> ObjectPair,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 2,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayIncludes_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayIncludes_Slow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_array_includes_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayIndexOf,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayIndexOf".as_ptr()),
        entry: Ptr::new(rt::word(runtime_array_index_of_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayIsArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayIsArray".as_ptr()),
        entry: Ptr::new(rt::word(runtime_array_is_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArraySpeciesConstructor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArraySpeciesConstructor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_species_constructor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GrowArrayElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GrowArrayElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_grow_array_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsArray".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewArray".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NormalizeElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NormalizeElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_normalize_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TransitionElementsKind,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TransitionElementsKind".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_transition_elements_kind_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TransitionElementsKindWithKind,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TransitionElementsKindWithKind".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_transition_elements_kind_with_kind_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsLoad64,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsLoad64".as_ptr()),
        entry: Ptr::new(rt::word(runtime_atomics_load64_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsStore64,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsStore64".as_ptr()),
        entry: Ptr::new(rt::word(runtime_atomics_store64_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsAdd,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsAdd".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_atomics_add_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsAnd,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsAnd".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_atomics_and_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsCompareExchange,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsCompareExchange".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_atomics_compare_exchange_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsExchange,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsExchange".as_ptr()),
        entry: Ptr::new(rt::word(runtime_atomics_exchange_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsNumWaitersForTesting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsNumWaitersForTesting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_atomics_num_waiters_for_testing_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsNumUnresolvedAsyncPromisesForTesting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsNumUnresolvedAsyncPromisesForTesting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_atomics_num_unresolved_async_promises_for_testing_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsOr,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsOr".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_atomics_or_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsSub,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsSub".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_atomics_sub_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AtomicsXor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AtomicsXor".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_atomics_xor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetAllowAtomicsWait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetAllowAtomicsWait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_allow_atomics_wait_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntCompareToNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntCompareToNumber".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bigint_compare_to_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntCompareToString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntCompareToString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bigint_compare_to_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntEqualToBigInt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntEqualToBigInt".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bigint_equal_to_bigint_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntEqualToNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntEqualToNumber".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bigint_equal_to_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntEqualToString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntEqualToString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bigint_equal_to_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntExponentiate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntExponentiate".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_bigint_exponentiate_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntToNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntToNumber".as_ptr()),
        entry: Ptr::new(rt::word(runtime_bigint_to_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntUnaryOp,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntUnaryOp".as_ptr()),
        entry: Ptr::new(rt::word(runtime_bigint_unary_op_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToBigInt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToBigInt".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_bigint_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToBigIntConvertNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToBigIntConvertNumber".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_to_bigint_convert_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowConstructorNonCallableError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowConstructorNonCallableError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_constructor_non_callable_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowNotSuperConstructor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowNotSuperConstructor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_not_super_constructor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowStaticPrototypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowStaticPrototypeError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_static_prototype_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowSuperAlreadyCalledError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowSuperAlreadyCalledError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_super_already_called_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowSuperNotCalled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowSuperNotCalled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_super_not_called_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowUnsupportedSuperError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowUnsupportedSuperError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_unsupported_super_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineClass,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineClass".as_ptr()),
        entry: Ptr::new(rt::word(runtime_define_class_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadFromSuper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadFromSuper".as_ptr()),
        entry: Ptr::new(rt::word(runtime_load_from_super_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadKeyedFromSuper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadKeyedFromSuper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_keyed_from_super_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreKeyedToSuper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreKeyedToSuper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_keyed_to_super_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreToSuper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreToSuper".as_ptr()),
        entry: Ptr::new(rt::word(runtime_store_to_super_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MapGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MapGrow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_map_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MapShrink,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MapShrink".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_map_shrink_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OrderedHashSetGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OrderedHashSetGrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_ordered_hash_set_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetGrow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetShrink,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetShrink".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_shrink_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OrderedHashSetShrink,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OrderedHashSetShrink".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_ordered_hash_set_shrink_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TheHole,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TheHole".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_the_hole_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WeakCollectionDelete,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WeakCollectionDelete".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_weak_collection_delete_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WeakCollectionSet,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WeakCollectionSet".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_weak_collection_set_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OrderedHashMapGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OrderedHashMapGrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_ordered_hash_map_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompileOptimizedOSR,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompileOptimizedOSR".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_compile_optimized_osr_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompileOptimizedOSRFromMaglev,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompileOptimizedOSRFromMaglev".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_compile_optimized_osr_from_maglev_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompileOptimizedOSRFromMaglevInlined,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompileOptimizedOSRFromMaglevInlined".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_compile_optimized_osr_from_maglev_inlined_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LogOrTraceOptimizedOSREntry,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LogOrTraceOptimizedOSREntry".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_log_or_trace_optimized_osr_entry_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompileLazy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompileLazy".as_ptr()),
        entry: Ptr::new(rt::word(runtime_compile_lazy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InstallBaselineCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InstallBaselineCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_install_baseline_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InstallSFICode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InstallSFICode".as_ptr()),
        entry: Ptr::new(rt::word(runtime_install_sfi_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NotifyDeoptimized,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NotifyDeoptimized".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_notify_deoptimized_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObserveNode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObserveNode".as_ptr()),
        entry: Ptr::new(rt::word(runtime_observe_node_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ResolvePossiblyDirectEval,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ResolvePossiblyDirectEval".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_resolve_possibly_direct_eval_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::VerifyType,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"VerifyType".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_verify_type_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckTurboshaftTypeOf,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckTurboshaftTypeOf".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_turboshaft_type_of_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchCompareOpBaselineCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchCompareOpBaselineCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_compare_op_baseline_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchCompareOpBaselineCodeAndThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchCompareOpBaselineCodeAndThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_compare_op_baseline_code_and_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchBinopBaselineCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchBinopBaselineCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_binop_baseline_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchBinopBaselineCodeAndThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchBinopBaselineCodeAndThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_binop_baseline_code_and_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchUnaryOpBaselineCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchUnaryOpBaselineCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_unary_op_baseline_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchUnaryOpBaselineCodeAndThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchUnaryOpBaselineCodeAndThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_unary_op_baseline_code_and_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionLogNextExecution,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionLogNextExecution".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_log_next_execution_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeMaglevEager,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeMaglevEager".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_optimize_maglev_eager_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StartMaglevOptimizeJob,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StartMaglevOptimizeJob".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_start_maglev_optimize_job_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeTurbofanEager,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeTurbofanEager".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_optimize_turbofan_eager_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StartTurbofanOptimizeJob,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StartTurbofanOptimizeJob".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_start_turbofan_optimize_job_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MarkLazyDeoptimizedOrFlushed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MarkLazyDeoptimizedOrFlushed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_mark_lazy_deoptimized_or_flushed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DateCurrentTime,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DateCurrentTime".as_ptr()),
        entry: Ptr::new(rt::word(runtime_date_current_time_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ClearStepping,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ClearStepping".as_ptr()),
        entry: Ptr::new(rt::word(runtime_clear_stepping_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CollectGarbage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CollectGarbage".as_ptr()),
        entry: Ptr::new(rt::word(runtime_collect_garbage_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugAsyncFunctionSuspended,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugAsyncFunctionSuspended".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_async_function_suspended_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugBreakAtEntry,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugBreakAtEntry".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_break_at_entry_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugCollectCoverage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugCollectCoverage".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_collect_coverage_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugGetLoadedScriptIds,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugGetLoadedScriptIds".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_get_loaded_script_ids_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugOnFunctionCall,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugOnFunctionCall".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_on_function_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrepareStepInSuspendedGenerator,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrepareStepInSuspendedGenerator".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_prepare_step_in_suspended_generator_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPromiseThen,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPromiseThen".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_debug_promise_then_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugToggleBlockCoverage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugToggleBlockCoverage".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_toggle_block_coverage_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugTogglePreciseCoverage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugTogglePreciseCoverage".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_toggle_precise_coverage_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionGetInferredName,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionGetInferredName".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_get_inferred_name_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetBreakLocations,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetBreakLocations".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_get_break_locations_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetGeneratorScopeCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetGeneratorScopeCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_generator_scope_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetGeneratorScopeDetails,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetGeneratorScopeDetails".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_generator_scope_details_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HandleDebuggerStatement,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HandleDebuggerStatement".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_handle_debugger_statement_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsBreakOnException,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsBreakOnException".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_break_on_exception_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IterableForEach,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IterableForEach".as_ptr()),
        entry: Ptr::new(rt::word(runtime_iterable_for_each_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ProfileCreateSnapshotDataBlob,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ProfileCreateSnapshotDataBlob".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_profile_create_snapshot_data_blob_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ScheduleBreak,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ScheduleBreak".as_ptr()),
        entry: Ptr::new(rt::word(runtime_schedule_break_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ScriptLocationFromLine2,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ScriptLocationFromLine2".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_script_location_from_line2_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetGeneratorScopeVariableValue,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetGeneratorScopeVariableValue".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_generator_scope_variable_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IncBlockCounter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IncBlockCounter".as_ptr()),
        entry: Ptr::new(rt::word(runtime_inc_block_counter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ForInEnumerate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ForInEnumerate".as_ptr()),
        entry: Ptr::new(rt::word(runtime_for_in_enumerate_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ForInHasProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ForInHasProperty".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_for_in_has_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Call,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Call".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionGetScriptSource,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionGetScriptSource".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_get_script_source_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionGetScriptId,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionGetScriptId".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_get_script_id_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionGetScriptSourcePosition,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionGetScriptSourcePosition".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_get_script_source_position_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionGetSourceCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionGetSourceCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_get_source_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FunctionIsAPIFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FunctionIsAPIFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_function_is_api_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncFunctionAwait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncFunctionAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncFunctionEnter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncFunctionEnter".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_enter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncFunctionReject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncFunctionReject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_reject_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncFunctionResolve,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncFunctionResolve".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_resolve_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncGeneratorAwait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncGeneratorAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncGeneratorReject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncGeneratorReject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_reject_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncGeneratorResolve,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncGeneratorResolve".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_resolve_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AsyncGeneratorYieldWithAwait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AsyncGeneratorYieldWithAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_yield_with_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateJSGeneratorObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateJSGeneratorObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_js_generator_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GeneratorClose,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GeneratorClose".as_ptr()),
        entry: Ptr::new(rt::word(runtime_generator_close_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GeneratorGetFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GeneratorGetFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generator_get_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GeneratorGetResumeMode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GeneratorGetResumeMode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generator_get_resume_mode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ElementsTransitionAndStoreIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ElementsTransitionAndStoreIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_elements_transition_and_store_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::KeyedLoadIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"KeyedLoadIC_Miss".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_keyed_load_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::KeyedStoreIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"KeyedStoreIC_Miss".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_keyed_store_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineKeyedOwnIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineKeyedOwnIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_keyed_own_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreInArrayLiteralIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreInArrayLiteralIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_in_array_literal_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineNamedOwnIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineNamedOwnIC_Slow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_named_own_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::KeyedStoreIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"KeyedStoreIC_Slow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_keyed_store_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineKeyedOwnIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineKeyedOwnIC_Slow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_keyed_own_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadElementWithInterceptor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadElementWithInterceptor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_element_with_interceptor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadGlobalIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadGlobalIC_Miss".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_load_global_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadGlobalIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadGlobalIC_Slow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_load_global_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(runtime_load_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadIC_Miss_FromBaseline,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadIC_Miss_FromBaseline".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_ic_miss_from_baseline_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PatchLoadICUninitializedBaseline,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PatchLoadICUninitializedBaseline".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_patch_load_ic_uninitialized_baseline_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetStringLengthAndUpdateFeedback,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetStringLengthAndUpdateFeedback".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_string_length_and_update_feedback_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadNoFeedbackIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadNoFeedbackIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_no_feedback_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadWithReceiverIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadWithReceiverIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_with_receiver_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadWithReceiverNoFeedbackIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadWithReceiverNoFeedbackIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_with_receiver_no_feedback_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadPropertyPastInterceptor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadPropertyPastInterceptor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_property_past_interceptor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreCallbackProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreCallbackProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_callback_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreGlobalIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreGlobalIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_global_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreGlobalICNoFeedback_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreGlobalICNoFeedback_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_global_ic_no_feedback_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreGlobalIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreGlobalIC_Slow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_global_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(runtime_store_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineNamedOwnIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineNamedOwnIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_named_own_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreInArrayLiteralIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreInArrayLiteralIC_Slow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_in_array_literal_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StorePropertyPastInterceptor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StorePropertyPastInterceptor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_property_past_interceptor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CloneObjectIC_Slow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CloneObjectIC_Slow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_clone_object_ic_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CloneObjectIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CloneObjectIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_clone_object_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::KeyedHasIC_Miss,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"KeyedHasIC_Miss".as_ptr()),
        entry: Ptr::new(rt::word(runtime_keyed_has_ic_miss_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasElementWithInterceptor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasElementWithInterceptor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_element_with_interceptor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectAssignTryFastcase,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectAssignTryFastcase".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_assign_try_fastcase_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Throw,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Throw".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowTargetNonFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowTargetNonFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_target_non_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowCalledNonCallable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowCalledNonCallable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_called_non_callable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowConstructedNonConstructable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowConstructedNonConstructable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_constructed_non_constructable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowConstructorReturnedNonObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowConstructorReturnedNonObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_constructor_returned_non_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowInvalidStringLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowInvalidStringLength".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_invalid_string_length_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowInvalidTypedArrayAlignment,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowInvalidTypedArrayAlignment".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_invalid_typed_array_alignment_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowIteratorError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowIteratorError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_iterator_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowSpreadArgError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowSpreadArgError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_spread_arg_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowIteratorResultNotAnObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowIteratorResultNotAnObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_iterator_result_not_an_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowNoAccess,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowNoAccess".as_ptr()),
        entry: Ptr::new(rt::word(runtime_throw_no_access_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowNotConstructor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowNotConstructor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_not_constructor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowPatternAssignmentNonCoercible,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowPatternAssignmentNonCoercible".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_pattern_assignment_non_coercible_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowRangeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowRangeError".as_ptr()),
        entry: Ptr::new(rt::word(runtime_throw_range_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowReferenceError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowReferenceError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_reference_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowAccessedUninitializedVariable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowAccessedUninitializedVariable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_accessed_uninitialized_variable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::VarargStackOverflow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"VarargStackOverflow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_vararg_stack_overflow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowStackOverflow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowStackOverflow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_stack_overflow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowSymbolAsyncIteratorInvalid,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowSymbolAsyncIteratorInvalid".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_symbol_async_iterator_invalid_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowSymbolIteratorInvalid,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowSymbolIteratorInvalid".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_symbol_iterator_invalid_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowThrowMethodMissing,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowThrowMethodMissing".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_throw_method_missing_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowTypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowTypeError".as_ptr()),
        entry: Ptr::new(rt::word(runtime_throw_type_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowTypeErrorIfStrict,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowTypeErrorIfStrict".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_type_error_if_strict_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ReThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ReThrow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_re_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ReThrowWithMessage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ReThrowWithMessage".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_re_throw_with_message_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AccessCheck,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AccessCheck".as_ptr()),
        entry: Ptr::new(rt::word(runtime_access_check_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateByteArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateByteArray".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_allocate_byte_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateInYoungGeneration,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateInYoungGeneration".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allocate_in_young_generation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateInOldGeneration,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateInOldGeneration".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allocate_in_old_generation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateInSharedHeap,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateInSharedHeap".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allocate_in_shared_heap_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllowDynamicFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllowDynamicFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allow_dynamic_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateAsyncFromSyncIterator,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateAsyncFromSyncIterator".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_async_from_sync_iterator_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateListFromArrayLike,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateListFromArrayLike".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_list_from_array_like_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DoubleToStringWithRadix,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DoubleToStringWithRadix".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_double_to_string_with_radix_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FatalProcessOutOfMemoryInAllocateRaw,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FatalProcessOutOfMemoryInAllocateRaw".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_fatal_process_out_of_memory_in_allocate_raw_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FatalProcessOutOfMemoryInvalidArrayLength".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_fatal_process_out_of_memory_invalid_array_length_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FatalInvalidSize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FatalInvalidSize".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_fatal_invalid_size_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetAndResetRuntimeCallStats,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetAndResetRuntimeCallStats".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_and_reset_runtime_call_stats_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetAndResetTurboProfilingData,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetAndResetTurboProfilingData".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_and_reset_turbo_profiling_data_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetTemplateObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetTemplateObject".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_get_template_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IncrementUseCounter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IncrementUseCounter".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_increment_use_counter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InvalidateStringWrapperToPrimitiveProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InvalidateStringWrapperToPrimitiveProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_invalidate_string_wrapper_to_primitive_protector_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetInterrupt_Ignition,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetInterrupt_Ignition".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_interrupt_ignition_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetInterruptWithStackCheck_Ignition,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetInterruptWithStackCheck_Ignition".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_interrupt_with_stack_check_ignition_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetInterrupt_Sparkplug,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetInterrupt_Sparkplug".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_interrupt_sparkplug_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetInterruptWithStackCheck_Sparkplug".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_interrupt_with_stack_check_sparkplug_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetInterrupt_Maglev,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetInterrupt_Maglev".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_interrupt_maglev_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BytecodeBudgetLoopInterrupt_Maglev,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BytecodeBudgetLoopInterrupt_Maglev".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_bytecode_budget_loop_interrupt_maglev_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NotifyContextCellStateWillChange,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NotifyContextCellStateWillChange".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_notify_context_cell_state_will_change_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewError".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewReferenceError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewReferenceError".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_reference_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewTypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewTypeError".as_ptr()),
        entry: Ptr::new(rt::word(runtime_new_type_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OrdinaryHasInstance,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OrdinaryHasInstance".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_ordinary_has_instance_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PropagateException,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PropagateException".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_propagate_exception_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ReportMessageFromMicrotask,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ReportMessageFromMicrotask".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_report_message_from_microtask_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RunMicrotaskCallback,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RunMicrotaskCallback".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_run_microtask_callback_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PerformMicrotaskCheckpoint,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PerformMicrotaskCheckpoint".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_perform_microtask_checkpoint_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StackGuard,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StackGuard".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_stack_guard_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HandleNoHeapWritesInterrupts,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HandleNoHeapWritesInterrupts".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_handle_no_heap_writes_interrupts_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StackGuardWithGap,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StackGuardWithGap".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_stack_guard_with_gap_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TerminateExecution,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TerminateExecution".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_terminate_execution_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Typeof,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Typeof".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_typeof_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::UnwindAndFindExceptionHandler,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"UnwindAndFindExceptionHandler".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_unwind_and_find_exception_handler_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddLhsIsStringConstantInternalize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddLhsIsStringConstantInternalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_lhs_is_string_constant_internalize_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddRhsIsStringConstantInternalize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddRhsIsStringConstantInternalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_rhs_is_string_constant_internalize_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FormatList,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FormatList".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_format_list_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FormatListToParts,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FormatListToParts".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_format_list_to_parts_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToLowerCaseIntl,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToLowerCaseIntl".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_to_lower_case_intl_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToLocaleLowerCase,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToLocaleLowerCase".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_to_locale_lower_case_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToUpperCaseIntl,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToUpperCaseIntl".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_to_upper_case_intl_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateArrayLiteral,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateArrayLiteral".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_array_literal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateObjectLiteral,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateObjectLiteral".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_object_literal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPrototypeProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPrototypeProperties".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_prototype_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateRegExpLiteral,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateRegExpLiteral".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_regexp_literal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DynamicImportCall,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DynamicImportCall".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_dynamic_import_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetImportMetaObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetImportMetaObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_import_meta_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetModuleNamespace,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetModuleNamespace".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_module_namespace_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetModuleNamespaceExport,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetModuleNamespaceExport".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_module_namespace_export_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayBufferMaxByteLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayBufferMaxByteLength".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_buffer_max_byte_length_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsSmi,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsSmi".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_smi_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MaxSmi,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MaxSmi".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_max_smi_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NumberToStringSlow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NumberToStringSlow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_number_to_string_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Float64ToStringSlow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Float64ToStringSlow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_float64_to_string_slow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringParseFloat,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringParseFloat".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_string_parse_float_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringParseInt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringParseInt".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_parse_int_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToNumber".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_to_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddAsyncDisposableValue,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddAsyncDisposableValue".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_async_disposable_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddDictionaryProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddDictionaryProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_dictionary_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddDisposableValue,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddDisposableValue".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_disposable_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AddPrivateBrand,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AddPrivateBrand".as_ptr()),
        entry: Ptr::new(rt::word(runtime_add_private_brand_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateHeapNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateHeapNumber".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allocate_heap_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompleteInobjectSlackTrackingForMap,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompleteInobjectSlackTrackingForMap".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_complete_inobject_slack_tracking_for_map_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CopyDataProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CopyDataProperties".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_copy_data_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_copy_data_properties_with_excluded_properties_on_stack_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateDataProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateDataProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_data_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreateIterResultObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreateIterResultObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_iter_result_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IterableToListWithInterceptor,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IterableToListWithInterceptor".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_iterable_to_list_with_interceptor_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckFastIterableToListPrototype,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckFastIterableToListPrototype".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_fast_iterable_to_list_prototype_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreatePrivateAccessors,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreatePrivateAccessors".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_private_accessors_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineAccessorPropertyUnchecked,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineAccessorPropertyUnchecked".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_accessor_property_unchecked_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineKeyedOwnPropertyInLiteral,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineKeyedOwnPropertyInLiteral".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_keyed_own_property_in_literal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineGetterPropertyUnchecked,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineGetterPropertyUnchecked".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_getter_property_unchecked_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineSetterPropertyUnchecked,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineSetterPropertyUnchecked".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_setter_property_unchecked_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeleteProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeleteProperty".as_ptr()),
        entry: Ptr::new(rt::word(runtime_delete_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisposeDisposableStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisposeDisposableStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_dispose_disposable_stack_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GeneratorYieldResult,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GeneratorYieldResult".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generator_yield_result_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetDerivedMap,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetDerivedMap".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_derived_map_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetFunctionName,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetFunctionName".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_function_name_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetOwnPropertyDescriptorObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetOwnPropertyDescriptorObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_own_property_descriptor_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetOwnPropertyKeys,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetOwnPropertyKeys".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_own_property_keys_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetPrivateMember,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetPrivateMember".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_get_private_member_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetProperty".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HandleExceptionsInDisposeDisposableStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HandleExceptionsInDisposeDisposableStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_handle_exceptions_in_dispose_disposable_stack_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFastPackedElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFastPackedElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fast_packed_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasInPrototypeChain,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasInPrototypeChain".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_in_prototype_chain_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasPrivateMember,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasPrivateMember".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_private_member_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasProperty".as_ptr()),
        entry: Ptr::new(rt::word(runtime_has_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InitializeDisposableStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InitializeDisposableStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_initialize_disposable_stack_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InternalSetPrototype,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InternalSetPrototype".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_internal_set_prototype_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsJSReceiver,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsJSReceiver".as_ptr()),
        entry: Ptr::new(rt::word(runtime_is_js_receiver_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSReceiverPreventExtensionsDontThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSReceiverPreventExtensionsDontThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_receiver_prevent_extensions_dont_throw_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSReceiverPreventExtensionsThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSReceiverPreventExtensionsThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_receiver_prevent_extensions_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSReceiverGetPrototypeOf,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSReceiverGetPrototypeOf".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_receiver_get_prototype_of_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSReceiverSetPrototypeOfDontThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSReceiverSetPrototypeOfDontThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_receiver_set_prototype_of_dont_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSReceiverSetPrototypeOfThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSReceiverSetPrototypeOfThrow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_receiver_set_prototype_of_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadPrivateGetter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadPrivateGetter".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_load_private_getter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadPrivateSetter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadPrivateSetter".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_load_private_setter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewObject".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectCreate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectCreate".as_ptr()),
        entry: Ptr::new(rt::word(runtime_object_create_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectEntries,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectEntries".as_ptr()),
        entry: Ptr::new(rt::word(runtime_object_entries_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectEntriesSkipFastPath,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectEntriesSkipFastPath".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_entries_skip_fast_path_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectGetOwnPropertyNames,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectGetOwnPropertyNames".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_get_own_property_names_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectGetOwnPropertyNamesTryFast,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectGetOwnPropertyNamesTryFast".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_get_own_property_names_try_fast_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectHasOwnProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectHasOwnProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_has_own_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasOwnConstDataProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasOwnConstDataProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_own_const_data_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectIsExtensible,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectIsExtensible".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_is_extensible_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectKeys,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectKeys".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_object_keys_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectValues,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectValues".as_ptr()),
        entry: Ptr::new(rt::word(runtime_object_values_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ObjectValuesSkipFastPath,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ObjectValuesSkipFastPath".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_object_values_skip_fast_path_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeObjectForAddingMultipleProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeObjectForAddingMultipleProperties".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_optimize_object_for_adding_multiple_properties_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetDataProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetDataProperties".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_data_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetFunctionName,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetFunctionName".as_ptr()),
        entry: Ptr::new(rt::word(runtime_set_function_name_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetKeyedProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetKeyedProperty".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_keyed_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DefineObjectOwnProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DefineObjectOwnProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_define_object_own_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetNamedProperty,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetNamedProperty".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_named_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetOwnPropertyIgnoreAttributes,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetOwnPropertyIgnoreAttributes".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_own_property_ignore_attributes_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShrinkNameDictionary,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShrinkNameDictionary".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_shrink_name_dictionary_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShrinkSwissNameDictionary,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShrinkSwissNameDictionary".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_shrink_swiss_name_dictionary_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToFastProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToFastProperties".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_fast_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToLength".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_length_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToName,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToName".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_name_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToNumber,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToNumber".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_number_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToNumeric,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToNumeric".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_numeric_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToObject".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ToString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ToString".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_to_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TryMigrateInstance,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TryMigrateInstance".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_try_migrate_instance_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TryMigrateInstanceAndMarkMapAsMigrationTarget".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_try_migrate_instance_and_mark_map_as_migration_target_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPrivateMember,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPrivateMember".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_private_member_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableAdd,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableAdd".as_ptr()),
        entry: Ptr::new(rt::word(runtime_swiss_table_add_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableAllocate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableAllocate".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_swiss_table_allocate_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableDelete,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableDelete".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_swiss_table_delete_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableDetailsAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableDetailsAt".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_swiss_table_details_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableElementsCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableElementsCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_swiss_table_elements_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableEquals,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableEquals".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_swiss_table_equals_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableFindEntry,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableFindEntry".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_swiss_table_find_entry_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableUpdate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableUpdate".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_swiss_table_update_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableValueAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableValueAt".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_swiss_table_value_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SwissTableKeyAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SwissTableKeyAt".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_swiss_table_key_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Add,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Add".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_add_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Equal,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Equal".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GreaterThan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GreaterThan".as_ptr()),
        entry: Ptr::new(rt::word(runtime_greater_than_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GreaterThanOrEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GreaterThanOrEqual".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_greater_than_or_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LessThan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LessThan".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_less_than_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LessThanOrEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LessThanOrEqual".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_less_than_or_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NotEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NotEqual".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_not_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StrictEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StrictEqual".as_ptr()),
        entry: Ptr::new(rt::word(runtime_strict_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StrictNotEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StrictNotEqual".as_ptr()),
        entry: Ptr::new(rt::word(runtime_strict_not_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ReferenceEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ReferenceEqual".as_ptr()),
        entry: Ptr::new(rt::word(runtime_reference_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::EnqueueMicrotask,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"EnqueueMicrotask".as_ptr()),
        entry: Ptr::new(rt::word(runtime_enqueue_microtask_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseHookAfter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseHookAfter".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_promise_hook_after_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseHookBefore,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseHookBefore".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_promise_hook_before_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseHookInit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseHookInit".as_ptr()),
        entry: Ptr::new(rt::word(runtime_promise_hook_init_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseRejectEventFromStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseRejectEventFromStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_promise_reject_event_from_stack_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseRevokeReject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseRevokeReject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_promise_revoke_reject_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RejectPromise,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RejectPromise".as_ptr()),
        entry: Ptr::new(rt::word(runtime_reject_promise_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ResolvePromise,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ResolvePromise".as_ptr()),
        entry: Ptr::new(rt::word(runtime_resolve_promise_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructSuppressedError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructSuppressedError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_suppressed_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructAggregateErrorHelper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructAggregateErrorHelper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_aggregate_error_helper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructInternalAggregateErrorHelper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructInternalAggregateErrorHelper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_internal_aggregate_error_helper_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckProxyGetSetTrapResult,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckProxyGetSetTrapResult".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_proxy_get_set_trap_result_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckProxyHasTrapResult,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckProxyHasTrapResult".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_proxy_has_trap_result_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckProxyDeleteTrapResult,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckProxyDeleteTrapResult".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_proxy_delete_trap_result_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetPropertyWithReceiver,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetPropertyWithReceiver".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_property_with_receiver_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsJSProxy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsJSProxy".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_js_proxy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSProxyGetHandler,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSProxyGetHandler".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_proxy_get_handler_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSProxyGetTarget,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSProxyGetTarget".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_js_proxy_get_target_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPropertyWithReceiver,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPropertyWithReceiver".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_property_with_receiver_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpBuildIndices,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpBuildIndices".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_build_indices_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpGrowRegExpMatchInfo,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpGrowRegExpMatchInfo".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_grow_regexp_match_info_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpExecMultiple,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpExecMultiple".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_exec_multiple_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpInitializeAndCompile,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpInitializeAndCompile".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_initialize_and_compile_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpMatchGlobalAtom,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpMatchGlobalAtom".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_match_global_atom_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpReplaceRT,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpReplaceRT".as_ptr()),
        entry: Ptr::new(rt::word(runtime_regexp_replace_rt_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpSplit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpSplit".as_ptr()),
        entry: Ptr::new(rt::word(runtime_regexp_split_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpStringFromFlags,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpStringFromFlags".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_string_from_flags_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringReplaceNonGlobalRegExpWithFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringReplaceNonGlobalRegExpWithFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_replace_non_global_regexp_with_function_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringSplit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringSplit".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_split_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpExec,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpExec".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_regexp_exec_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpExperimentalOneshotExec,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpExperimentalOneshotExec".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_experimental_oneshot_exec_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowConstAssignError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowConstAssignError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_const_assign_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowUsingAssignError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowUsingAssignError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_using_assign_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowAwaitUsingAssignError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowAwaitUsingAssignError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_await_using_assign_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeclareEvalFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeclareEvalFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_declare_eval_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeclareEvalVar,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeclareEvalVar".as_ptr()),
        entry: Ptr::new(rt::word(runtime_declare_eval_var_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeclareGlobals,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeclareGlobals".as_ptr()),
        entry: Ptr::new(rt::word(runtime_declare_globals_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeclareModuleExports,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeclareModuleExports".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_declare_module_exports_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeleteLookupSlot,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeleteLookupSlot".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_delete_lookup_slot_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadLookupSlot,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadLookupSlot".as_ptr()),
        entry: Ptr::new(rt::word(runtime_load_lookup_slot_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadLookupSlotInsideTypeof,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadLookupSlotInsideTypeof".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_lookup_slot_inside_typeof_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LoadLookupSlotForCall_Baseline,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LoadLookupSlotForCall_Baseline".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_load_lookup_slot_for_call_baseline_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewClosure,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewClosure".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_closure_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewFunctionContext,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewFunctionContext".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_new_function_context_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewRestParameter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewRestParameter".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_new_rest_parameter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewSloppyArguments,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewSloppyArguments".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_new_sloppy_arguments_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewStrictArguments,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewStrictArguments".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_new_strict_arguments_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PushBlockContext,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PushBlockContext".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_push_block_context_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PushCatchContext,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PushCatchContext".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_push_catch_context_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PushWithContext,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PushWithContext".as_ptr()),
        entry: Ptr::new(rt::word(runtime_push_with_context_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreGlobalNoHoleCheckForReplLetOrConst,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreGlobalNoHoleCheckForReplLetOrConst".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_global_no_hole_check_for_repl_let_or_const_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreLookupSlot_Sloppy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreLookupSlot_Sloppy".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_lookup_slot_sloppy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreLookupSlot_SloppyHoisting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreLookupSlot_SloppyHoisting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_lookup_slot_sloppy_hoisting_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StoreLookupSlot_Strict,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StoreLookupSlot_Strict".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_store_lookup_slot_strict_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShadowRealmWrappedFunctionCreate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShadowRealmWrappedFunctionCreate".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_shadow_realm_wrapped_function_create_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShadowRealmImportValue,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShadowRealmImportValue".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_shadow_realm_import_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShadowRealmThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShadowRealmThrow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_shadow_realm_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FlattenString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FlattenString".as_ptr()),
        entry: Ptr::new(rt::word(runtime_flatten_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetSubstitution,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetSubstitution".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_substitution_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InternalizeString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InternalizeString".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_internalize_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringAdd,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringAdd".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_string_add_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringAdd_LhsIsStringConstant_Internalize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringAdd_LhsIsStringConstant_Internalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_add_lhs_is_string_constant_internalize_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringAdd_RhsIsStringConstant_Internalize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringAdd_RhsIsStringConstant_Internalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_add_rhs_is_string_constant_internalize_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringBuilderConcat,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringBuilderConcat".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_builder_concat_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringCharCodeAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringCharCodeAt".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_string_char_code_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringCodePointAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringCodePointAt".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_code_point_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringCompare,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringCompare".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_compare_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringEqual".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringEscapeQuotes,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringEscapeQuotes".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_escape_quotes_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringGreaterThan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringGreaterThan".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_string_greater_than_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringGreaterThanOrEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringGreaterThanOrEqual".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_greater_than_or_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringIsWellFormed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringIsWellFormed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_is_well_formed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringLastIndexOf,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringLastIndexOf".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_last_index_of_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringLessThan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringLessThan".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_less_than_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringLessThanOrEqual,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringLessThanOrEqual".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_less_than_or_equal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringMaxLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringMaxLength".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_max_length_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringReplaceOneCharWithString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringReplaceOneCharWithString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_replace_one_char_with_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringSubstring,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringSubstring".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_substring_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToArray".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_to_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToWellFormed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToWellFormed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_to_well_formed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreatePrivateNameSymbol,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreatePrivateNameSymbol".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_private_name_symbol_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreatePrivateBrandSymbol,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreatePrivateBrandSymbol".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_private_brand_symbol_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CreatePrivateSymbol,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CreatePrivateSymbol".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_private_symbol_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SymbolDescriptiveString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SymbolDescriptiveString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_symbol_descriptive_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SymbolIsPrivate,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SymbolIsPrivate".as_ptr()),
        entry: Ptr::new(rt::word(runtime_symbol_is_private_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Abort,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Abort".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_abort_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AbortCSADcheck,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AbortCSADcheck".as_ptr()),
        entry: Ptr::new(rt::word(runtime_abort_csa_dcheck_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AbortJS,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AbortJS".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_abort_js_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ActiveTierIsIgnition,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ActiveTierIsIgnition".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_active_tier_is_ignition_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ActiveTierIsSparkplug,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ActiveTierIsSparkplug".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_active_tier_is_sparkplug_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ActiveTierIsMaglev,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ActiveTierIsMaglev".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_active_tier_is_maglev_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ActiveTierIsTurbofan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ActiveTierIsTurbofan".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_active_tier_is_turbofan_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AllocateHeapNumberWithValue,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AllocateHeapNumberWithValue".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_allocate_heap_number_with_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayBufferDetachForceWasm,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayBufferDetachForceWasm".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_buffer_detach_force_wasm_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayIteratorProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayIteratorProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_iterator_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArraySpeciesProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArraySpeciesProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_species_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AssertNotPeeled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AssertNotPeeled".as_ptr()),
        entry: Ptr::new(rt::word(runtime_assert_not_peeled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AssertPeeled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AssertPeeled".as_ptr()),
        entry: Ptr::new(rt::word(runtime_assert_peeled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BaselineOsr,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BaselineOsr".as_ptr()),
        entry: Ptr::new(rt::word(runtime_baseline_osr_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BenchMaglev,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BenchMaglev".as_ptr()),
        entry: Ptr::new(rt::word(runtime_bench_maglev_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BenchTurbofan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BenchTurbofan".as_ptr()),
        entry: Ptr::new(rt::word(runtime_bench_turbofan_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BigIntMaxBits,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BigIntMaxBits".as_ptr()),
        entry: Ptr::new(rt::word(runtime_bigint_max_bits_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BlockAt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BlockAt".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_block_at_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::VerifyGetJSBuiltinState,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"VerifyGetJSBuiltinState".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_verify_get_js_builtin_state_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ClearFunctionFeedback,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ClearFunctionFeedback".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_clear_function_feedback_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ClearMegamorphicStubCache,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ClearMegamorphicStubCache".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_clear_megamorphic_stub_cache_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompileBaseline,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompileBaseline".as_ptr()),
        entry: Ptr::new(rt::word(runtime_compile_baseline_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CompleteInobjectSlackTracking,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CompleteInobjectSlackTracking".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_complete_inobject_slack_tracking_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructConsString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructConsString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_cons_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructDouble,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructDouble".as_ptr()),
        entry: Ptr::new(rt::word(runtime_construct_double_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructInternalizedString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructInternalizedString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_internalized_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructSlicedString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructSlicedString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_sliced_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConstructThinString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConstructThinString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_construct_thin_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ConsumeCodeCache,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ConsumeCodeCache".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_consume_code_cache_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CurrentFrameIsTurbofan,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CurrentFrameIsTurbofan".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_current_frame_is_turbofan_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrint,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrint".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_debug_print_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintCppHeapPointerTable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintCppHeapPointerTable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_print_cpp_heap_pointer_table_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintCppHeapPointerTableFilterTag,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintCppHeapPointerTableFilterTag".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_print_cpp_heap_pointer_table_filter_tag_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintExternalPointerTable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintExternalPointerTable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_print_external_pointer_table_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintExternalPointerTableFilterTag,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintExternalPointerTableFilterTag".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_print_external_pointer_table_filter_tag_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintGeneric,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintGeneric".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_debug_print_generic_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintFloat,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintFloat".as_ptr()),
        entry: Ptr::new(rt::word(runtime_debug_print_float_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintPtr,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintPtr".as_ptr()),
        entry: Ptr::new(rt::word(runtime_debug_print_ptr_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugPrintWord,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugPrintWord".as_ptr()),
        entry: Ptr::new(rt::word(runtime_debug_print_word_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugTrace,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugTrace".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_debug_trace_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugTraceMinimal,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugTraceMinimal".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_debug_trace_minimal_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeoptimizeFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeoptimizeFunction".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_deoptimize_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisableEagerInlining,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisableEagerInlining".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_disable_eager_inlining_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisableOptimizationFinalization,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisableOptimizationFinalization".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_disable_optimization_finalization_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisallowCodegenFromStrings,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisallowCodegenFromStrings".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_disallow_codegen_from_strings_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisassembleFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisassembleFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_disassemble_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::EnableCodeLoggingForTesting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"EnableCodeLoggingForTesting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_enable_code_logging_for_testing_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::EnsureFeedbackVectorForFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"EnsureFeedbackVectorForFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_ensure_feedback_vector_for_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FinalizeOptimization,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FinalizeOptimization".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_finalize_optimization_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ForceFlush,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ForceFlush".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_force_flush_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MajorGCForCompilerTesting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MajorGCForCompilerTesting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_major_gc_for_compiler_testing_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetAbstractModuleSource,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetAbstractModuleSource".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_abstract_module_source_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetBytecode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetBytecode".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_bytecode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ExhaustInterruptBudget,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ExhaustInterruptBudget".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_exhaust_interrupt_budget_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetCallable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetCallable".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_callable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetCodeCache,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetCodeCache".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_code_cache_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetFeedback,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetFeedback".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_feedback_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetFunctionForCurrentFrame,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetFunctionForCurrentFrame".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_function_for_current_frame_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetInitializerFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetInitializerFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_initializer_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetOptimizationStatus,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetOptimizationStatus".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_optimization_status_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetUndetectable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetUndetectable".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_undetectable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetWeakCollectionSize,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetWeakCollectionSize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_weak_collection_size_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GlobalPrint,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GlobalPrint".as_ptr()),
        entry: Ptr::new(rt::word(runtime_global_print_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasCowElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasCowElements".as_ptr()),
        entry: Ptr::new(rt::word(runtime_has_cow_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasDictionaryElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasDictionaryElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_dictionary_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasDoubleElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasDoubleElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_double_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasElementsInALargeObjectSpace,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasElementsInALargeObjectSpace".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_elements_in_a_large_object_space_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFastElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFastElements".as_ptr()),
        entry: Ptr::new(rt::word(runtime_has_fast_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFastProperties,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFastProperties".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_fast_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedBigInt64Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedBigInt64Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_bigint64_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedBigUint64Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedBigUint64Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_big_uint64_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedFloat16Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedFloat16Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_float16_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedFloat32Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedFloat32Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_float32_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedFloat64Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedFloat64Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_float64_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedInt16Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedInt16Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_int16_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedInt32Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedInt32Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_int32_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedInt8Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedInt8Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_int8_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedUint16Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedUint16Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_uint16_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedUint32Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedUint32Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_uint32_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedUint8ClampedElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedUint8ClampedElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_uint8_clamped_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasFixedUint8Elements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasFixedUint8Elements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_fixed_uint8_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasHoleyElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasHoleyElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_holey_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasObjectElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasObjectElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_object_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasPackedElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasPackedElements".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_has_packed_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasSloppyArgumentsElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasSloppyArgumentsElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_sloppy_arguments_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasSmiElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasSmiElements".as_ptr()),
        entry: Ptr::new(rt::word(runtime_has_smi_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasSmiOrObjectElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasSmiOrObjectElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_smi_or_object_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HaveSameMap,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HaveSameMap".as_ptr()),
        entry: Ptr::new(rt::word(runtime_have_same_map_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HeapObjectVerify,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HeapObjectVerify".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_heap_object_verify_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ICsAreEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ICsAreEnabled".as_ptr()),
        entry: Ptr::new(rt::word(runtime_ics_are_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InLargeObjectSpace,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InLargeObjectSpace".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_in_large_object_space_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InstallBytecode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InstallBytecode".as_ptr()),
        entry: Ptr::new(rt::word(runtime_install_bytecode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InYoungGeneration,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"InYoungGeneration".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_in_young_generation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Is64Bit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Is64Bit".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is64_bit_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsAtomicsWaitAllowed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsAtomicsWaitAllowed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_atomics_wait_allowed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsBeingInterpreted,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsBeingInterpreted".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_being_interpreted_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsConcatSpreadableProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsConcatSpreadableProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_concat_spreadable_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsConcurrentRecompilationSupported,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsConcurrentRecompilationSupported".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_concurrent_recompilation_supported_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsDictPropertyConstTrackingEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsDictPropertyConstTrackingEnabled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_dict_property_const_tracking_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsEfficiencyModeEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsEfficiencyModeEnabled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_efficiency_mode_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsInPlaceInternalizableString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsInPlaceInternalizableString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_in_place_internalizable_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsInternalizedString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsInternalizedString".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_internalized_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringToCString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringToCString".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_string_to_c_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringUtf8Value,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringUtf8Value".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_utf8_value_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsUndefinedDoubleEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsUndefinedDoubleEnabled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_undefined_double_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsMaglevEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsMaglevEnabled".as_ptr()),
        entry: Ptr::new(rt::word(runtime_is_maglev_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsSameHeapObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsSameHeapObject".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_same_heap_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsSharedString,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsSharedString".as_ptr()),
        entry: Ptr::new(rt::word(runtime_is_shared_string_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsInWritableSharedSpace,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsInWritableSharedSpace".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_in_writable_shared_space_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsSparkplugEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsSparkplugEnabled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_sparkplug_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsTurbofanEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsTurbofanEnabled".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_turbofan_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmTieringPredictable,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmTieringPredictable".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_wasm_tiering_predictable_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::MapIteratorProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"MapIteratorProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_map_iterator_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NeverOptimizeFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NeverOptimizeFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_never_optimize_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NewRegExpWithBacktrackLimit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NewRegExpWithBacktrackLimit".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_new_regexp_with_backtrack_limit_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NoElementsProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NoElementsProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_no_elements_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::NotifyContextDisposed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"NotifyContextDisposed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_notify_context_disposed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPriorityBestEffort,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPriorityBestEffort".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_priority_best_effort_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPriorityUserVisible,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPriorityUserVisible".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_priority_user_visible_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetPriorityUserBlocking,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetPriorityUserBlocking".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_priority_user_blocking_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeMaglevOnNextCall,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeMaglevOnNextCall".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_optimize_maglev_on_next_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeFunctionOnNextCall,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeFunctionOnNextCall".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_optimize_function_on_next_call_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::OptimizeOsr,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"OptimizeOsr".as_ptr()),
        entry: Ptr::new(rt::word(runtime_optimize_osr_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PrepareFunctionForOptimization,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PrepareFunctionForOptimization".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_prepare_function_for_optimization_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PrintWithNameForAssert,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PrintWithNameForAssert".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_print_with_name_for_assert_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::PromiseSpeciesProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"PromiseSpeciesProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_promise_species_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegExpSpeciesProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegExpSpeciesProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_species_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegexpHasBytecode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegexpHasBytecode".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_regexp_has_bytecode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegexpHasNativeCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegexpHasNativeCode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_has_native_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegexpIsUnmodified,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegexpIsUnmodified".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_is_unmodified_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegexpQuickCheckRejects,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegexpQuickCheckRejects".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_regexp_quick_check_rejects_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RegexpTypeTag,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RegexpTypeTag".as_ptr()),
        entry: Ptr::new(rt::word(runtime_regexp_type_tag_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::Resume,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"Resume".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_resume_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RunningInSimulator,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RunningInSimulator".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_running_in_simulator_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::RuntimeEvaluateREPL,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"RuntimeEvaluateREPL".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_runtime_evaluate_repl_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ScheduleGCInStackCheck,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ScheduleGCInStackCheck".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_schedule_gc_in_stack_check_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SerializeDeserializeNow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SerializeDeserializeNow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_serialize_deserialize_now_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetAllocationTimeout,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetAllocationTimeout".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_allocation_timeout_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetDispatchTableGCInterval,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetDispatchTableGCInterval".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_dispatch_table_gc_interval_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetBatterySaverMode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetBatterySaverMode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_battery_saver_mode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetForceSlowPath,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetForceSlowPath".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_set_force_slow_path_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetIteratorProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetIteratorProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_iterator_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SharedGC,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SharedGC".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_shared_gc_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ShareObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ShareObject".as_ptr()),
        entry: Ptr::new(rt::word(runtime_share_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SimulateNewspaceFull,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SimulateNewspaceFull".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_simulate_newspace_full_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringIsFlat,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringIsFlat".as_ptr()),
        entry: Ptr::new(rt::word(runtime_string_is_flat_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringIsOneByteRepresentation,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringIsOneByteRepresentation".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_is_one_byte_representation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringIteratorProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringIteratorProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_iterator_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::StringWrapperToPrimitiveProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"StringWrapperToPrimitiveProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_string_wrapper_to_primitive_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SystemBreak,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SystemBreak".as_ptr()),
        entry: Ptr::new(rt::word(runtime_system_break_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TakeHeapSnapshot,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TakeHeapSnapshot".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_take_heap_snapshot_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TraceEnter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TraceEnter".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_trace_enter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TraceExit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TraceExit".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_trace_exit_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TurbofanStaticAssert,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TurbofanStaticAssert".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_turbofan_static_assert_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::AssertEscapeAnalysisElided,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"AssertEscapeAnalysisElided".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_assert_escape_analysis_elided_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TypedArraySpeciesProtector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TypedArraySpeciesProtector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_typed_array_species_protector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WaitForBackgroundOptimization,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WaitForBackgroundOptimization".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wait_for_background_optimization_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WaitUntilBlocked,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WaitUntilBlocked".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wait_until_blocked_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DeoptimizeNow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DeoptimizeNow".as_ptr()),
        entry: Ptr::new(rt::word(runtime_deoptimize_now_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::LeakHole,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"LeakHole".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_leak_hole_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetHoleNaNLower,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetHoleNaNLower".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_get_hole_nan_lower_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetHoleNaNUpper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetHoleNaNUpper".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_get_hole_nan_upper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetHoleNaN,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetHoleNaN".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_hole_nan_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetUndefinedNaN,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetUndefinedNaN".as_ptr()),
        entry: Ptr::new(rt::word(runtime_get_undefined_nan_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayBufferDetach,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayBufferDetach".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_array_buffer_detach_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ArrayBufferSetDetachKey,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ArrayBufferSetDetachKey".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_array_buffer_set_detach_key_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GrowableSharedArrayBufferByteLength,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GrowableSharedArrayBufferByteLength".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_growable_shared_array_buffer_byte_length_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TypedArrayCopyElements,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TypedArrayCopyElements".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_typed_array_copy_elements_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TypedArrayGetBuffer,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TypedArrayGetBuffer".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_typed_array_get_buffer_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TypedArraySet,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TypedArraySet".as_ptr()),
        entry: Ptr::new(rt::word(runtime_typed_array_set_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TypedArraySortFast,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TypedArraySortFast".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_typed_array_sort_fast_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowWasmJSPISuspendError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowWasmJSPISuspendError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_wasm_jspi_suspend_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowWasmFXSuspendError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowWasmFXSuspendError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_wasm_fx_suspend_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowWasmError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowWasmError".as_ptr()),
        entry: Ptr::new(rt::word(runtime_throw_wasm_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ThrowWasmStackOverflow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ThrowWasmStackOverflow".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_throw_wasm_stack_overflow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmI32AtomicWait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmI32AtomicWait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_i32_atomic_wait_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmI64AtomicWait,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmI64AtomicWait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_i64_atomic_wait_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmManagedObjectWait32,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmManagedObjectWait32".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_managed_object_wait32_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmManagedObjectWait64,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmManagedObjectWait64".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_managed_object_wait64_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmManagedObjectWaitRef,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmManagedObjectWaitRef".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_managed_object_wait_ref_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmWaitqueueNew,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmWaitqueueNew".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wasm_waitqueue_new_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmMemoryGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmMemoryGrow".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_memory_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStackGuard,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStackGuard".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_stack_guard_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStackGuardLoop,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStackGuardLoop".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_stack_guard_loop_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrow".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wasm_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmReThrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmReThrow".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_re_throw_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrowJSTypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrowJSTypeError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_throw_js_type_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrowTypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrowTypeError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_throw_type_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrowRangeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrowRangeError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_throw_range_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrowDataViewTypeError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrowDataViewTypeError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_throw_data_view_type_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmThrowDataViewDetachedError,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmThrowDataViewDetachedError".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_throw_data_view_detached_error_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmRefFunc,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmRefFunc".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_ref_func_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmInternalFunctionCreateExternal,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmInternalFunctionCreateExternal".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_internal_function_create_external_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmFunctionTableGet,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmFunctionTableGet".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_function_table_get_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmFunctionTableSet,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmFunctionTableSet".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_function_table_set_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTableInit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTableInit".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_table_init_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTableCopy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTableCopy".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_table_copy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTableGrow,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTableGrow".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_table_grow_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTableFill,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTableFill".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_table_fill_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmJSToWasmObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmJSToWasmObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_js_to_wasm_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmWasmToJSObject,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmWasmToJSObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_wasm_to_js_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmExternConvertAny,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmExternConvertAny".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_extern_convert_any_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmCompileLazy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmCompileLazy".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_compile_lazy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmAllocateFeedbackVector,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmAllocateFeedbackVector".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_allocate_feedback_vector_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmLiftoffDeoptFinish,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmLiftoffDeoptFinish".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_liftoff_deopt_finish_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TierUpJSToWasmWrapper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TierUpJSToWasmWrapper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_tier_up_js_to_wasm_wrapper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmExternalFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmExternalFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_wasm_external_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::TierUpWasmToJSWrapper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"TierUpWasmToJSWrapper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_tier_up_wasm_to_js_wrapper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTriggerTierUp,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTriggerTierUp".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_trigger_tier_up_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmDebugBreak,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmDebugBreak".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_debug_break_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmAllocateDescriptorStruct,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmAllocateDescriptorStruct".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_allocate_descriptor_struct_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmArrayCopy,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmArrayCopy".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_array_copy_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmArrayNewSegment,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmArrayNewSegment".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_array_new_segment_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmArrayInitSegment,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmArrayInitSegment".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_array_init_segment_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 7,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmAllocateSuspender,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmAllocateSuspender".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_allocate_suspender_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmSuspended,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmSuspended".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_suspended_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmAllocateContinuation,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmAllocateContinuation".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_allocate_continuation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::ClearWasmSuspenderResumeField,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"ClearWasmSuspenderResumeField".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_clear_wasm_suspender_resume_field_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmCastToSpecialPrimitiveArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmCastToSpecialPrimitiveArray".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_cast_to_special_primitive_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringAdd_NoMapCheck_Shared,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringAdd_NoMapCheck_Shared".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_add_no_map_check_shared_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringNewSegmentWtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringNewSegmentWtf8".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_new_segment_wtf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringNewWtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringNewWtf8".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_new_wtf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringNewWtf8Array,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringNewWtf8Array".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_new_wtf8_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringNewWtf16,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringNewWtf16".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_new_wtf16_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringNewWtf16Array,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringNewWtf16Array".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_new_wtf16_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringConst,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringConst".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_string_const_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringMeasureUtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringMeasureUtf8".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_measure_utf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringMeasureWtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringMeasureWtf8".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_measure_wtf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringEncodeWtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringEncodeWtf8".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_encode_wtf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 5,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringEncodeWtf16,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringEncodeWtf16".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_encode_wtf16_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 6,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringEncodeWtf8Array,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringEncodeWtf8Array".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_encode_wtf8_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringToUtf8Array,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringToUtf8Array".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_to_utf8_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringAsWtf8,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringAsWtf8".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wasm_string_as_wtf8_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringViewWtf8Encode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringViewWtf8Encode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_view_wtf8_encode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 7,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringViewWtf8Slice,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringViewWtf8Slice".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_view_wtf8_slice_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringFromCodePoint,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringFromCodePoint".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_string_from_code_point_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStringHash,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStringHash".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_string_hash_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmSubstring,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmSubstring".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_substring_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmSubstringShared,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmSubstringShared".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_substring_shared_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmConfigureAllPrototypes,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmConfigureAllPrototypes".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_configure_all_prototypes_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmConfigureAllPrototypesOpt,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmConfigureAllPrototypesOpt".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_configure_all_prototypes_opt_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DebugCollectWasmCoverage,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DebugCollectWasmCoverage".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_debug_collect_wasm_coverage_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTypeAssertionFailed,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTypeAssertionFailed".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_type_assertion_failed_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::BuildRefTypeBitfield,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"BuildRefTypeBitfield".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_build_ref_type_bitfield_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CheckIsOnCentralStack,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CheckIsOnCentralStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_check_is_on_central_stack_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::CountUnoptimizedWasmToJSWrapper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"CountUnoptimizedWasmToJSWrapper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_count_unoptimized_wasm_to_js_wrapper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::DisallowWasmCodegen,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"DisallowWasmCodegen".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_disallow_wasm_codegen_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::EstimateCurrentMemoryConsumption,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"EstimateCurrentMemoryConsumption".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_estimate_current_memory_consumption_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FlushLiftoffCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FlushLiftoffCode".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_flush_liftoff_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::FreezeWasmLazyCompilation,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"FreezeWasmLazyCompilation".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_freeze_wasm_lazy_compilation_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GenerateWasmCompilationHints,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GenerateWasmCompilationHints".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generate_wasm_compilation_hints_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetWasmExceptionTagId,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetWasmExceptionTagId".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_wasm_exception_tag_id_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetWasmExceptionValues,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetWasmExceptionValues".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_wasm_exception_values_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::GetWasmRecoveredTrapCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"GetWasmRecoveredTrapCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_wasm_recovered_trap_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::HasUnoptimizedWasmToJSWrapper,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"HasUnoptimizedWasmToJSWrapper".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_has_unoptimized_wasm_to_js_wrapper_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsLiftoffFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsLiftoffFunction".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_is_liftoff_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
                as *mut rt::c_void,
        ),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsTurboFanFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsTurboFanFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_turbo_fan_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsUncompiledWasmFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsUncompiledWasmFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_uncompiled_wasm_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmCode,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmCode".as_ptr()),
        entry: Ptr::new(rt::word(runtime_is_wasm_code_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmDebugFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmDebugFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_wasm_debug_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmPartialOOBWriteNoop,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmPartialOOBWriteNoop".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_wasm_partial_oob_write_noop_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::IsWasmTrapHandlerEnabled,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"IsWasmTrapHandlerEnabled".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_is_wasm_trap_handler_enabled_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetWasmCompileControls,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetWasmCompileControls".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_wasm_compile_controls_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::SetWasmInstantiateControls,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"SetWasmInstantiateControls".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_set_wasm_instantiate_controls_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmArray,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmArray".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wasm_array_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmCompiledExportWrappersCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmCompiledExportWrappersCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_compiled_export_wrappers_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmDeoptsExecutedCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmDeoptsExecutedCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_deopts_executed_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmDeoptsExecutedForFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmDeoptsExecutedForFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_deopts_executed_for_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmEnterDebugging,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmEnterDebugging".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_enter_debugging_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmGenerateRandomModule,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmGenerateRandomModule".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_generate_random_module_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmGetNumberOfInstances,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmGetNumberOfInstances".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_get_number_of_instances_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmLeaveDebugging,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmLeaveDebugging".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_leave_debugging_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmNumCodeSpaces,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmNumCodeSpaces".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_num_code_spaces_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmStruct,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmStruct".as_ptr()),
        entry: Ptr::new(
            rt::word(runtime_wasm_struct_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize) as *mut rt::c_void
        ),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmSwitchToTheCentralStackCount,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmSwitchToTheCentralStackCount".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_switch_to_the_central_stack_count_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTierUpFunction,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTierUpFunction".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_tier_up_function_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTraceEnter,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTraceEnter".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_trace_enter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTraceExit,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTraceExit".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_trace_exit_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTraceMemory,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTraceMemory".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_trace_memory_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTriggerCodeGC,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTriggerCodeGC".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_trigger_code_gc_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTraceGlobal,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTraceGlobal".as_ptr()),
        entry: Ptr::new(rt::word(runtime_wasm_trace_global_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::WasmTriggerTierUpForTesting,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"WasmTriggerTierUpForTesting".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_wasm_trigger_tier_up_for_testing_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSFinalizationRegistryRegisterWeakCellWithUnregisterToken,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSFinalizationRegistryRegisterWeakCellWithUnregisterToken".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_finalization_registry_register_weak_cell_with_unregister_token_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::JSWeakRefAddToKeptObjects,
        intrinsic_type: IntrinsicType::RUNTIME,
        name: Ptr::new(c"JSWeakRefAddToKeptObjects".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_js_weak_ref_add_to_kept_objects_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineIncBlockCounter,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_IncBlockCounter".as_ptr()),
        entry: Ptr::new(rt::word(runtime_inc_block_counter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncFunctionAwait,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncFunctionAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncFunctionEnter,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncFunctionEnter".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_enter_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncFunctionReject,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncFunctionReject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_reject_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncFunctionResolve,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncFunctionResolve".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_function_resolve_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncGeneratorAwait,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncGeneratorAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncGeneratorReject,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncGeneratorReject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_reject_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncGeneratorResolve,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncGeneratorResolve".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_resolve_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAsyncGeneratorYieldWithAwait,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AsyncGeneratorYieldWithAwait".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_async_generator_yield_with_await_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCreateJSGeneratorObject,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CreateJSGeneratorObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_js_generator_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineGeneratorClose,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_GeneratorClose".as_ptr()),
        entry: Ptr::new(rt::word(runtime_generator_close_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineGeneratorGetResumeMode,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_GeneratorGetResumeMode".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generator_get_resume_mode_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCreateAsyncFromSyncIterator,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CreateAsyncFromSyncIterator".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_async_from_sync_iterator_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAddLhsIsStringConstantInternalize,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AddLhsIsStringConstantInternalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_lhs_is_string_constant_internalize_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineAddRhsIsStringConstantInternalize,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_AddRhsIsStringConstantInternalize".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_add_rhs_is_string_constant_internalize_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 4,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineGetImportMetaObject,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_GetImportMetaObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_get_import_meta_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCopyDataProperties,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CopyDataProperties".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_copy_data_properties_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_copy_data_properties_with_excluded_properties_on_stack_plain
                as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: -1,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCreateDataProperty,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CreateDataProperty".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_data_property_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 3,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineCreateIterResultObject,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_CreateIterResultObject".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_create_iter_result_object_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineGeneratorYieldResult,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_GeneratorYieldResult".as_ptr()),
        entry: Ptr::new(rt::word(
            runtime_generator_yield_result_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
        ) as *mut rt::c_void),
        nargs: 2,
        result_size: 1,
    },
    RuntimeFunction {
        function_id: FunctionId::InlineDeoptimizeNow,
        intrinsic_type: IntrinsicType::INLINE,
        name: Ptr::new(c"_DeoptimizeNow".as_ptr()),
        entry: Ptr::new(rt::word(runtime_deoptimize_now_plain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize)
            as *mut rt::c_void),
        nargs: 0,
        result_size: 1,
    },
]);

pub static INITIALIZE_FUNCTION_NAME_MAP_ONCE: rt::Global<atomic<u8, __atomic_base<u8>>> = rt::Global::zeroed();

pub static RUNTIME_FUNCTION_NAME_MAP: rt::Global<Ptr<CustomMatcherHashMap>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicFunctionIdentifier {
    pub data: Ptr<u8>,
    pub length: i32,
}

impl IntrinsicFunctionIdentifier {
    #[inline]
    pub unsafe fn new(data: Ptr<u8>, length: i32) -> Self { Self { data, length } }

    #[inline]
    pub unsafe fn match_(key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool {
        let lhs = key1.cast::<Self>();
        let rhs = key2.cast::<Self>();
        if lhs.length != rhs.length {
            return false;
        }
        compare_chars_equal(lhs.data, rhs.data, rhs.length as usize)
    }

    pub unsafe fn match_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) -> bool {
        Self::match_(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        StringHasher::hash_sequential_string(self.data, self.length as u32, HashSeed::default(), Ptr::null())
    }
}

pub unsafe fn initialize_intrinsic_function_names() {
    let function_name_map = rt::operator_new(size_of::<CustomMatcherHashMap>()).cast::<CustomMatcherHashMap>();
    function_name_map.construct(
        Some(IntrinsicFunctionIdentifier::match_plain),
        DEFAULT_HASH_MAP_CAPACITY,
        rt::zeroed!(DefaultAllocationPolicy),
    );
    let mut i: usize = 0;
    while i < rt::len(INTRINSIC_FUNCTIONS.p()) {
        let function = INTRINSIC_FUNCTIONS.p().cast::<RuntimeFunction>().add(i);
        let identifier = rt::new_at(
            rt::operator_new(size_of::<IntrinsicFunctionIdentifier>()).cast::<IntrinsicFunctionIdentifier>(),
            IntrinsicFunctionIdentifier::new(function.name.cast(), rt::strlen(function.name) as i32),
        );
        let entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::insert_new(
            &*function_name_map,
            Ptr::to(&mut identifier.cast()),
            identifier.hash(),
        );
        entry.m().value = function.cast();
        i += 1;
    }
    *RUNTIME_FUNCTION_NAME_MAP.p().m() = function_name_map;
}

impl Runtime {
    /// Checks whether the runtime function with the given {id} depends on the
    /// "current context", i.e. because it does scoped lookups, or whether it's
    /// fine to just pass any context within the same "native context".
    pub unsafe fn needs_exact_context(id: FunctionId) -> bool {
        match id {
            FunctionId::InlineAsyncFunctionReject | FunctionId::InlineAsyncFunctionResolve => {
                // For %_AsyncFunctionReject and %_AsyncFunctionResolve we don't
                // really need the current context, which in particular allows
                // us to usually eliminate the catch context for the implicit
                // try-catch in async function.
                false
            }
            FunctionId::CreatePrivateAccessors
            | FunctionId::CopyDataProperties
            | FunctionId::CreateDataProperty
            | FunctionId::CreatePrivateNameSymbol
            | FunctionId::CreatePrivateBrandSymbol
            | FunctionId::LoadPrivateGetter
            | FunctionId::LoadPrivateSetter
            | FunctionId::ReThrow
            | FunctionId::ReThrowWithMessage
            | FunctionId::Throw
            | FunctionId::ThrowTargetNonFunction
            | FunctionId::ThrowCalledNonCallable
            | FunctionId::ThrowConstAssignError
            | FunctionId::ThrowConstructorNonCallableError
            | FunctionId::ThrowConstructedNonConstructable
            | FunctionId::ThrowConstructorReturnedNonObject
            | FunctionId::ThrowInvalidStringLength
            | FunctionId::ThrowInvalidTypedArrayAlignment
            | FunctionId::ThrowIteratorError
            | FunctionId::ThrowIteratorResultNotAnObject
            | FunctionId::ThrowNotConstructor
            | FunctionId::ThrowRangeError
            | FunctionId::ThrowReferenceError
            | FunctionId::ThrowAccessedUninitializedVariable
            | FunctionId::ThrowStackOverflow
            | FunctionId::ThrowStaticPrototypeError
            | FunctionId::ThrowSuperAlreadyCalledError
            | FunctionId::ThrowSuperNotCalled
            | FunctionId::ThrowSymbolAsyncIteratorInvalid
            | FunctionId::ThrowSymbolIteratorInvalid
            | FunctionId::ThrowThrowMethodMissing
            | FunctionId::ThrowTypeError
            | FunctionId::ThrowUnsupportedSuperError
            | FunctionId::TerminateExecution
            | FunctionId::ThrowWasmError
            | FunctionId::ThrowWasmStackOverflow => false,
            _ => true,
        }
    }

    /// Checks whether the runtime function with the given {id} never returns
    /// to its caller normally, i.e. whether it'll always raise an exception.
    /// More specifically: The C++ implementation returns the Heap::exception
    /// sentinel, always.
    pub unsafe fn is_non_returning(id: FunctionId) -> bool {
        match id {
            FunctionId::ThrowUnsupportedSuperError
            | FunctionId::ThrowConstructorNonCallableError
            | FunctionId::ThrowStaticPrototypeError
            | FunctionId::ThrowSuperAlreadyCalledError
            | FunctionId::ThrowSuperNotCalled
            | FunctionId::ReThrow
            | FunctionId::ReThrowWithMessage
            | FunctionId::Throw
            | FunctionId::ThrowTargetNonFunction
            | FunctionId::ThrowCalledNonCallable
            | FunctionId::ThrowConstructedNonConstructable
            | FunctionId::ThrowConstructorReturnedNonObject
            | FunctionId::ThrowInvalidStringLength
            | FunctionId::ThrowInvalidTypedArrayAlignment
            | FunctionId::ThrowIteratorError
            | FunctionId::ThrowIteratorResultNotAnObject
            | FunctionId::ThrowThrowMethodMissing
            | FunctionId::ThrowSymbolIteratorInvalid
            | FunctionId::ThrowNotConstructor
            | FunctionId::ThrowRangeError
            | FunctionId::ThrowReferenceError
            | FunctionId::ThrowAccessedUninitializedVariable
            | FunctionId::ThrowStackOverflow
            | FunctionId::ThrowSymbolAsyncIteratorInvalid
            | FunctionId::ThrowTypeError
            | FunctionId::ThrowConstAssignError
            | FunctionId::TerminateExecution
            | FunctionId::ThrowWasmError
            | FunctionId::ThrowWasmStackOverflow
            | FunctionId::ThrowWasmJSPISuspendError
            | FunctionId::ThrowWasmFXSuspendError => true,
            _ => false,
        }
    }

    /// Check if a runtime function with the given {id} may trigger a heap
    /// allocation.
    pub unsafe fn may_allocate(id: FunctionId) -> bool {
        match id {
            FunctionId::CompleteInobjectSlackTracking
            | FunctionId::CompleteInobjectSlackTrackingForMap
            | FunctionId::GlobalPrint => false,
            _ => true,
        }
    }

    /// Check if a runtime function with the given {id} is enabled for fuzzing.
    pub unsafe fn is_enabled_for_fuzzing(id: FunctionId) -> bool {
        check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
        // In general, all runtime functions meant for testing should also be exposed
        // to the fuzzers. That way, the fuzzers are able to import and mutate
        // regression tests that use those functions. Internal runtime functions
        // (which are e.g. only called from other builtins, etc.) should not directly
        // be exposed as they are not meant to be called directly from JavaScript.
        // However, exceptions exist: some test functions cannot be used for certain
        // types of fuzzing (e.g. differential fuzzing), or would cause false
        // positive crashes and therefore should not be exposed to fuzzers at all.

        // For differential fuzzing, only a handful of functions are allowed,
        // everything else is disabled. Many runtime functions are unsuited for
        // differential fuzzing as they for example expose internal engine state
        // (e.g. functions such as %has_fast_properties). To avoid having to maintain a
        // large denylist of such functions, we instead use an allowlist for
        // differential fuzzing.
        let is_differential_fuzzing = V8_FLAGS.allow_natives_for_differential_fuzzing.to_value();
        if is_differential_fuzzing {
            match id {
                FunctionId::ArrayBufferDetach
                | FunctionId::DeoptimizeFunction
                | FunctionId::DeoptimizeNow
                | FunctionId::InlineDeoptimizeNow
                | FunctionId::DisableEagerInlining
                | FunctionId::DisableOptimizationFinalization
                | FunctionId::EnableCodeLoggingForTesting
                | FunctionId::FinalizeOptimization
                | FunctionId::GetUndetectable
                | FunctionId::NeverOptimizeFunction
                | FunctionId::OptimizeFunctionOnNextCall
                | FunctionId::OptimizeMaglevOnNextCall
                | FunctionId::OptimizeOsr
                | FunctionId::PrepareFunctionForOptimization
                | FunctionId::SetAllocationTimeout
                | FunctionId::SetDispatchTableGCInterval
                | FunctionId::SetForceSlowPath
                | FunctionId::SimulateNewspaceFull
                | FunctionId::WaitForBackgroundOptimization
                | FunctionId::SetBatterySaverMode
                | FunctionId::SetPriorityBestEffort
                | FunctionId::SetPriorityUserVisible
                | FunctionId::SetPriorityUserBlocking
                | FunctionId::IsEfficiencyModeEnabled
                | FunctionId::BaselineOsr
                | FunctionId::CompileBaseline
                | FunctionId::WasmGenerateRandomModule
                | FunctionId::WasmArray
                | FunctionId::WasmStruct
                | FunctionId::WasmTierUpFunction
                | FunctionId::WasmTriggerTierUpForTesting => return true,
                _ => return false,
            }
        }
        // Runtime functions disabled for all/most types of fuzzing.
        // These are mainly functions that are not fuzzing-safe and therefore would
        // cause false-positive crashes (e.g. %AbortJS).
        match id {
            // TODO(353685107): investigate whether these should be exposed to fuzzers.
            // TODO(353971258): investigate whether this should be exposed to fuzzers.
            // TODO(353928347): investigate whether this should be exposed to fuzzers.
            // TODO(354310130): investigate whether this should be exposed to fuzzers.
            FunctionId::Abort
            | FunctionId::AbortCSADcheck
            | FunctionId::AbortJS
            | FunctionId::SystemBreak
            | FunctionId::BenchMaglev
            | FunctionId::BenchTurbofan
            | FunctionId::DebugPrintPtr
            | FunctionId::DisassembleFunction
            | FunctionId::GetFunctionForCurrentFrame
            | FunctionId::GetCallable
            | FunctionId::GetAbstractModuleSource
            | FunctionId::AssertNotPeeled
            | FunctionId::AssertPeeled
            | FunctionId::TurbofanStaticAssert
            | FunctionId::AssertEscapeAnalysisElided
            | FunctionId::ClearFunctionFeedback
            | FunctionId::StringIsFlat
            | FunctionId::GetInitializerFunction
            | FunctionId::ArrayBufferDetachForceWasm
            | FunctionId::WasmTraceEnter
            | FunctionId::WasmTraceExit
            | FunctionId::WasmTraceMemory
            | FunctionId::WasmTraceGlobal
            | FunctionId::CheckIsOnCentralStack
            | FunctionId::SetWasmInstantiateControls
            | FunctionId::FreezeWasmLazyCompilation
            | FunctionId::ConstructDouble
            | FunctionId::SerializeDeserializeNow
            | FunctionId::CompleteInobjectSlackTracking
            | FunctionId::ForceFlush => return false,
            FunctionId::LeakHole => return V8_FLAGS.hole_fuzzing.to_value(),
            FunctionId::GetBytecode => {
                // %get_bytecode is designed for sandbox fuzzing. It is not safe to be
                // used during regular fuzzing as it exposes the objects in the
                // BytecodeArray's constant pool (which may be internal objects such
                // as ScopeInfo) to the caller.
                return V8_FLAGS.sandbox_testing.to_value() || FlagValues::SANDBOX_FUZZING.to_value();
            }
            FunctionId::InstallBytecode => {
                // %InstallBytecode exposes a threat model more powerful than the sandbox
                // one, this leads to fuzzers reporting bytecode corruptions that would
                // never be emitted by the bytecode compiler.
                return false;
            }
            FunctionId::GetCodeCache | FunctionId::ConsumeCodeCache => {
                // These consume code caches with a replaced untrusted section, which
                // only makes sense with the sandbox crash filter.
                return (V8_FLAGS.sandbox_testing.to_value() || FlagValues::SANDBOX_FUZZING.to_value())
                    && FlagValues::CODE_CACHE_FUZZING.to_value();
            }
            FunctionId::IsSmi => {
                // Enabled when not performing differential fuzzing.
                return true;
            }
            _ => {}
        }
        // The default case: test functions are exposed, everything else is not.
        match id {
            // Functions used in testing and outside
            FunctionId::ArrayBufferDetach
            | FunctionId::ArrayBufferSetDetachKey
            | FunctionId::Abort
            | FunctionId::AbortCSADcheck
            | FunctionId::AbortJS
            | FunctionId::ActiveTierIsIgnition
            | FunctionId::ActiveTierIsSparkplug
            | FunctionId::ActiveTierIsMaglev
            | FunctionId::ActiveTierIsTurbofan
            | FunctionId::AllocateHeapNumberWithValue
            | FunctionId::ArrayBufferDetachForceWasm
            | FunctionId::ArrayIteratorProtector
            | FunctionId::ArraySpeciesProtector
            | FunctionId::AssertNotPeeled
            | FunctionId::AssertPeeled
            | FunctionId::BaselineOsr
            | FunctionId::BenchMaglev
            | FunctionId::BenchTurbofan
            | FunctionId::BigIntMaxBits
            | FunctionId::BlockAt
            | FunctionId::VerifyGetJSBuiltinState
            | FunctionId::ClearFunctionFeedback
            | FunctionId::ClearMegamorphicStubCache
            | FunctionId::CompileBaseline
            | FunctionId::CompleteInobjectSlackTracking
            | FunctionId::ConstructConsString
            | FunctionId::ConstructDouble
            | FunctionId::ConstructInternalizedString
            | FunctionId::ConstructSlicedString
            | FunctionId::ConstructThinString
            | FunctionId::ConsumeCodeCache
            | FunctionId::CurrentFrameIsTurbofan
            | FunctionId::DebugPrint
            | FunctionId::DebugPrintCppHeapPointerTable
            | FunctionId::DebugPrintCppHeapPointerTableFilterTag
            | FunctionId::DebugPrintExternalPointerTable
            | FunctionId::DebugPrintExternalPointerTableFilterTag
            | FunctionId::DebugPrintGeneric
            | FunctionId::DebugPrintFloat
            | FunctionId::DebugPrintPtr
            | FunctionId::DebugPrintWord
            | FunctionId::DebugTrace
            | FunctionId::DebugTraceMinimal
            | FunctionId::DeoptimizeFunction
            | FunctionId::DisableEagerInlining
            | FunctionId::DisableOptimizationFinalization
            | FunctionId::DisallowCodegenFromStrings
            | FunctionId::DisassembleFunction
            | FunctionId::EnableCodeLoggingForTesting
            | FunctionId::EnsureFeedbackVectorForFunction
            | FunctionId::FinalizeOptimization
            | FunctionId::ForceFlush
            | FunctionId::MajorGCForCompilerTesting
            | FunctionId::GetAbstractModuleSource
            | FunctionId::GetBytecode
            | FunctionId::ExhaustInterruptBudget
            | FunctionId::GetCallable
            | FunctionId::GetCodeCache
            | FunctionId::GetFeedback
            | FunctionId::GetFunctionForCurrentFrame
            | FunctionId::GetInitializerFunction
            | FunctionId::GetOptimizationStatus
            | FunctionId::GetUndetectable
            | FunctionId::GetWeakCollectionSize
            | FunctionId::GlobalPrint
            | FunctionId::HasCowElements
            | FunctionId::HasDictionaryElements
            | FunctionId::HasDoubleElements
            | FunctionId::HasElementsInALargeObjectSpace
            | FunctionId::HasFastElements
            | FunctionId::HasFastProperties
            | FunctionId::HasFixedBigInt64Elements
            | FunctionId::HasFixedBigUint64Elements
            | FunctionId::HasFixedFloat16Elements
            | FunctionId::HasFixedFloat32Elements
            | FunctionId::HasFixedFloat64Elements
            | FunctionId::HasFixedInt16Elements
            | FunctionId::HasFixedInt32Elements
            | FunctionId::HasFixedInt8Elements
            | FunctionId::HasFixedUint16Elements
            | FunctionId::HasFixedUint32Elements
            | FunctionId::HasFixedUint8ClampedElements
            | FunctionId::HasFixedUint8Elements
            | FunctionId::HasHoleyElements
            | FunctionId::HasObjectElements
            | FunctionId::HasPackedElements
            | FunctionId::HasSloppyArgumentsElements
            | FunctionId::HasSmiElements
            | FunctionId::HasSmiOrObjectElements
            | FunctionId::HaveSameMap
            | FunctionId::HeapObjectVerify
            | FunctionId::ICsAreEnabled
            | FunctionId::InLargeObjectSpace
            | FunctionId::InstallBytecode
            | FunctionId::InYoungGeneration
            | FunctionId::Is64Bit
            | FunctionId::IsAtomicsWaitAllowed
            | FunctionId::IsBeingInterpreted
            | FunctionId::IsConcatSpreadableProtector
            | FunctionId::IsConcurrentRecompilationSupported
            | FunctionId::IsDictPropertyConstTrackingEnabled
            | FunctionId::IsEfficiencyModeEnabled
            | FunctionId::IsInPlaceInternalizableString
            | FunctionId::IsInternalizedString
            | FunctionId::StringToCString
            | FunctionId::StringUtf8Value
            | FunctionId::IsUndefinedDoubleEnabled
            | FunctionId::IsMaglevEnabled
            | FunctionId::IsSameHeapObject
            | FunctionId::IsSharedString
            | FunctionId::IsInWritableSharedSpace
            | FunctionId::IsSparkplugEnabled
            | FunctionId::IsTurbofanEnabled
            | FunctionId::IsWasmTieringPredictable
            | FunctionId::MapIteratorProtector
            | FunctionId::NeverOptimizeFunction
            | FunctionId::NewRegExpWithBacktrackLimit
            | FunctionId::NoElementsProtector
            | FunctionId::NotifyContextDisposed
            | FunctionId::SetPriorityBestEffort
            | FunctionId::SetPriorityUserVisible
            | FunctionId::SetPriorityUserBlocking
            | FunctionId::OptimizeMaglevOnNextCall
            | FunctionId::OptimizeFunctionOnNextCall
            | FunctionId::OptimizeOsr
            | FunctionId::PrepareFunctionForOptimization
            | FunctionId::PrintWithNameForAssert
            | FunctionId::PromiseSpeciesProtector
            | FunctionId::RegExpSpeciesProtector
            | FunctionId::RegexpHasBytecode
            | FunctionId::RegexpHasNativeCode
            | FunctionId::RegexpIsUnmodified
            | FunctionId::RegexpQuickCheckRejects
            | FunctionId::RegexpTypeTag
            | FunctionId::Resume
            | FunctionId::RunningInSimulator
            | FunctionId::RuntimeEvaluateREPL
            | FunctionId::ScheduleGCInStackCheck
            | FunctionId::SerializeDeserializeNow
            | FunctionId::SetAllocationTimeout
            | FunctionId::SetDispatchTableGCInterval
            | FunctionId::SetBatterySaverMode
            | FunctionId::SetForceSlowPath
            | FunctionId::SetIteratorProtector
            | FunctionId::SharedGC
            | FunctionId::ShareObject
            | FunctionId::SimulateNewspaceFull
            | FunctionId::StringIsFlat
            | FunctionId::StringIsOneByteRepresentation
            | FunctionId::StringIteratorProtector
            | FunctionId::StringWrapperToPrimitiveProtector
            | FunctionId::SystemBreak
            | FunctionId::TakeHeapSnapshot
            | FunctionId::TraceEnter
            | FunctionId::TraceExit
            | FunctionId::TurbofanStaticAssert
            | FunctionId::AssertEscapeAnalysisElided
            | FunctionId::TypedArraySpeciesProtector
            | FunctionId::WaitForBackgroundOptimization
            | FunctionId::WaitUntilBlocked
            | FunctionId::DeoptimizeNow
            | FunctionId::InlineDeoptimizeNow
            | FunctionId::LeakHole
            | FunctionId::GetHoleNaNLower
            | FunctionId::GetHoleNaNUpper
            | FunctionId::GetHoleNaN
            | FunctionId::GetUndefinedNaN
            | FunctionId::BuildRefTypeBitfield
            | FunctionId::CheckIsOnCentralStack
            | FunctionId::CountUnoptimizedWasmToJSWrapper
            | FunctionId::DisallowWasmCodegen
            | FunctionId::EstimateCurrentMemoryConsumption
            | FunctionId::FlushLiftoffCode
            | FunctionId::FreezeWasmLazyCompilation
            | FunctionId::GenerateWasmCompilationHints
            | FunctionId::GetWasmExceptionTagId
            | FunctionId::GetWasmExceptionValues
            | FunctionId::GetWasmRecoveredTrapCount
            | FunctionId::HasUnoptimizedWasmToJSWrapper
            | FunctionId::IsLiftoffFunction
            | FunctionId::IsTurboFanFunction
            | FunctionId::IsUncompiledWasmFunction
            | FunctionId::IsWasmCode
            | FunctionId::IsWasmDebugFunction
            | FunctionId::IsWasmPartialOOBWriteNoop
            | FunctionId::IsWasmTrapHandlerEnabled
            | FunctionId::SetWasmCompileControls
            | FunctionId::SetWasmInstantiateControls
            | FunctionId::WasmArray
            | FunctionId::WasmCompiledExportWrappersCount
            | FunctionId::WasmDeoptsExecutedCount
            | FunctionId::WasmDeoptsExecutedForFunction
            | FunctionId::WasmEnterDebugging
            | FunctionId::WasmGenerateRandomModule
            | FunctionId::WasmGetNumberOfInstances
            | FunctionId::WasmLeaveDebugging
            | FunctionId::WasmNumCodeSpaces
            | FunctionId::WasmStruct
            | FunctionId::WasmSwitchToTheCentralStackCount
            | FunctionId::WasmTierUpFunction
            | FunctionId::WasmTraceEnter
            | FunctionId::WasmTraceExit
            | FunctionId::WasmTraceMemory
            | FunctionId::WasmTriggerCodeGC
            | FunctionId::WasmTraceGlobal
            | FunctionId::WasmTriggerTierUpForTesting => true,
            _ => false,
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Get the intrinsic function with the given name.
    pub unsafe fn function_for_name(name: Ptr<u8>, length: i32) -> Ptr<RuntimeFunction> {
        call_once_u8(INITIALIZE_FUNCTION_NAME_MAP_ONCE.p(), Some(initialize_intrinsic_function_names));
        let mut identifier = IntrinsicFunctionIdentifier::new(name, length);
        let entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup(
            &*(*RUNTIME_FUNCTION_NAME_MAP.p()),
            Ptr::to(&mut identifier.p().cast()),
            identifier.hash(),
        );
        if !entry.is_null() {
            return entry.value.cast();
        }
        Ptr::null()
    }

    /// Get the intrinsic function with the given function entry address.
    pub unsafe fn function_for_entry(entry: usize) -> Ptr<RuntimeFunction> {
        for i in 0..rt::len(INTRINSIC_FUNCTIONS.p()) {
            if entry == INTRINSIC_FUNCTIONS.p().cast::<RuntimeFunction>().add(i).entry.raw() as usize {
                return INTRINSIC_FUNCTIONS.p().cast::<RuntimeFunction>().add(i);
            }
        }
        Ptr::null()
    }

    pub unsafe fn function_for_id(id: FunctionId) -> Ptr<RuntimeFunction> {
        INTRINSIC_FUNCTIONS.p().cast::<RuntimeFunction>().offset(id as isize)
    }

    /// Get the runtime intrinsic function table.
    pub unsafe fn runtime_function_table(isolate: Ptr<Isolate>) -> Ptr<RuntimeFunction> {
        // Where generated code calls C++ functions at other addresses, as on a
        // simulator, we need to provide a table which has redirected runtime entry
        // addresses.

        if isolate.runtime_state().redirected_intrinsic_functions().is_null() {
            let function_count: usize = rt::len(INTRINSIC_FUNCTIONS.p());
            let redirected_functions =
                rt::operator_new_array(rt::array_size::<RuntimeFunction>(function_count, 0)).cast::<RuntimeFunction>();
            rt::memcpy_inline(
                redirected_functions.cast::<rt::c_void>(),
                INTRINSIC_FUNCTIONS.p().cast::<rt::c_void>(),
                rt::len(INTRINSIC_FUNCTIONS.p()) * size_of::<RuntimeFunction>(),
            );
            for i in 0..function_count {
                let redirected_entry = ExternalReference::create_function_id(FunctionId::from_raw(i as i32));
                redirected_functions.add(i).m().entry = Ptr::new(redirected_entry.address() as *mut rt::c_void);
            }
            isolate.runtime_state().set_redirected_intrinsic_functions(redirected_functions);
        }
        isolate.runtime_state().redirected_intrinsic_functions()
    }
}

pub unsafe fn print_function_id(os: Ptr<ostream>, id: FunctionId) -> Ptr<ostream> {
    print_str(os, Runtime::function_for_id(id).name)
}

rt::forward!(Ptr<ostream> as OpShl<FunctionId>: op_shl(os: Self, id: FunctionId) -> Self = print_function_id);

pub static G_NUM_ISOLATES_FOR_TESTING: rt::Global<i32> = rt::Global::new(1);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
