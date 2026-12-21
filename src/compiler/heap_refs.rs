// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/heap-refs.cc, src/compiler/heap-refs.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{BOUNDED_SIZE_SHIFT, C_FUNCTION_TAG};
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::algorithm::{FILL, any_of_4};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{NULLOPT, nullopt_t, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4, shl_ptr};
use crate::lib::string::string;
use crate::src::base::bit_field::{BIT_FIELD_MASK_29, BIT_FIELD_SHIFT_29, BitField};
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags, bitand_4};
use crate::src::base::hashing::{hash_combine_with_arg, hash_value_i32};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{
    check, check_gt, check_implies, check_le, check_lt, check_not_null, check_with_msg, unreachable, v8_fatal,
};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::strong_alias::{JSDispatchHandle, SafeHeapObjectSize};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, CollectionKind, ConcurrencyMode, FUNCTION_LITERAL_ID_TOP_LEVEL,
    HeapObjectReferenceType, IterationKind, LanguageMode, MaybeAssignedFlag, RELAXED_LOAD, RelaxedLoadTag,
    SYSTEM_POINTER_SIZE, ScopeType, TAGGED_SIZE, TAGGED_SIZE_LOG2, VariableMode,
};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::{
    ASSUME_MEMORY_FENCE, BrokerMode, CRASH_ON_ERROR, JSHeapBroker, MapUpdaterGuardIfNeeded, New, RecentData,
    TraceScope, make_ref, make_ref_assume_memory_fence, make_ref_assume_memory_fence_2, make_ref_handle,
    make_ref_object, try_make_ref, try_make_ref_from_data, try_make_ref_handle_object, try_make_ref_heap_object,
    try_make_ref_object, try_make_ref_union, try_make_ref_union_2,
};
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::refs_map::AddressMatcher;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_shared_function_info_2;
use crate::src::copies::lib::ostream::{
    endl_plain, shl_heap_object, shl_js_object_ref, shl_map_ref, shl_string_2, shl_string_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::MutexGuardIfOffThread;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, print_object, unchecked_cast_2};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::call_optimization::HolderLookup;
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_reducer::{As, Is};
use crate::src::numbers::conversions::{try_string_to_double, try_string_to_int};
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{
    Context, ContextCell, ContextCellState, ContextField, NativeContext, ScriptContextTable,
};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, is_fast_elements_kind, is_fast_or_nonextensible_or_sealed_elements_kind,
    is_rab_gsab_typed_array_elements_kind, is_smi_or_object_elements_kind, is_string_wrapper_elements_kind,
    is_typed_array_elements_kind,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{
    ClosureFeedbackCellArray, FeedbackMetadata, FeedbackMetadataIterator, FeedbackVector, is_call_ic_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info, is_allocation_site, is_array_boilerplate_description, is_bytecode_array, is_cell,
    is_code, is_context, is_context_cell, is_data_handler, is_descriptor_array, is_external_string_heap_object,
    is_feedback_cell, is_feedback_vector, is_fixed_array, is_fixed_array_base, is_fixed_double_array,
    is_function_template_info, is_heap_number, is_internalized_string, is_js_array, is_js_array_heap_object,
    is_js_bound_function, is_js_data_view, is_js_function, is_js_function_with_prototype,
    is_js_function_without_prototype, is_js_global_object, is_js_global_proxy, is_js_primitive_wrapper, is_js_proxy,
    is_js_receiver, is_js_typed_array, is_name, is_native_context, is_object_boilerplate_description,
    is_property_array, is_property_cell, is_prototype_info, is_regexp_boilerplate_description, is_scope_info,
    is_script_context_table, is_seq_string_heap_object, is_shared_function_info, is_source_text_module, is_symbol,
    is_template_object_description, is_thin_string_heap_object, is_tuple2, is_uninitialized_heap_number,
    is_weak_homomorphic_fixed_array,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{
    InstanceType, is_abstract_code_map, is_access_check_info_map, is_accessor_info_map, is_accessor_pair_map,
    is_aliased_arguments_entry_map, is_allocation_site_map, is_array_boilerplate_description_map, is_array_list_map,
    is_async_generator_request_map, is_async_resume_task_map, is_atom_regexp_data_map, is_await_context_map, is_bigint,
    is_bigint64_typed_array_constructor_map, is_bigint_base_map, is_bigint_map,
    is_biguint64_typed_array_constructor_map, is_block_context_map, is_break_point_info_map, is_break_point_map,
    is_byte_array_map, is_bytecode_array_map, is_bytecode_wrapper_map, is_call_site_info_map,
    is_callable_js_function_map, is_callable_task_map, is_callback_task_map, is_catch_context_map, is_cell_map,
    is_class_boilerplate_map, is_class_positions_map, is_closure_feedback_cell_array_map, is_code_map,
    is_code_wrapper_map, is_cons_string_map, is_context_cell_map, is_context_map_, is_coverage_info_map,
    is_cpp_gc_managed_base_map, is_cpp_heap_external_object_map, is_cpp_heap_pointer_wrapper_object_map,
    is_data_handler_map, is_debug_evaluate_context_map, is_debug_info_map, is_debug_script_scope_info_map,
    is_descriptor_array_map, is_dictionary_template_info_map, is_double_string_cache_map, is_embedder_data_array_map,
    is_enum_cache_map, is_ephemeron_hash_table_map, is_error_stack_data_map, is_eval_context_map,
    is_exposed_trusted_object_map, is_external_one_byte_string, is_external_string_map, is_external_two_byte_string,
    is_feedback_cell_map, is_feedback_metadata_map, is_feedback_vector_map, is_filler_map, is_fixed_array_base_map,
    is_fixed_array_exact_map, is_fixed_array_map, is_fixed_double_array_map, is_float16_typed_array_constructor_map,
    is_float32_typed_array_constructor_map, is_float64_typed_array_constructor_map, is_for_in_enumerator_holder_map,
    is_foreign_map, is_free_space_map, is_free_space_or_filler, is_function_context_map, is_function_template_info_map,
    is_function_template_rare_data_map, is_gc_safe_code, is_global_dictionary_map, is_hash_seed_wrapper_map,
    is_hash_table_map, is_heap_number_map_, is_hole_map, is_instruction_stream_map,
    is_int16_typed_array_constructor_map, is_int32_typed_array_constructor_map, is_int8_typed_array_constructor_map,
    is_interceptor_info_map, is_internalized_string_map, is_interpreter_data_map, is_ir_regexp_data_map,
    is_js_api_object_map, is_js_api_wrapper_object_map_, is_js_arguments_object_map_, is_js_array_buffer_map,
    is_js_array_buffer_view_map, is_js_array_constructor_map, is_js_array_iterator_map,
    is_js_array_iterator_prototype_map, is_js_array_map_, is_js_async_disposable_stack_map,
    is_js_async_from_sync_iterator_map, is_js_async_function_object_map, is_js_async_generator_object_map,
    is_js_bound_function_map, is_js_class_constructor_map, is_js_collator_map, is_js_collection_iterator_map,
    is_js_collection_map, is_js_context_extension_object_map, is_js_custom_elements_object_map, is_js_data_view_map,
    is_js_data_view_or_rab_gsab_data_view_map, is_js_date_map, is_js_date_time_format_map,
    is_js_deferred_module_namespace_map, is_js_detached_typed_array_map, is_js_display_names_map,
    is_js_disposable_stack_base_map, is_js_duration_format_map, is_js_error_map_, is_js_external_object_map,
    is_js_finalization_registry_map, is_js_function_map, is_js_function_or_bound_function_or_wrapped_function_map,
    is_js_function_with_prototype_map, is_js_function_without_prototype_map_, is_js_generator_object_map,
    is_js_global_object_map_, is_js_global_proxy_map_, is_js_internal_prototype_base_map,
    is_js_iterator_concat_helper_map, is_js_iterator_drop_helper_map, is_js_iterator_filter_helper_map,
    is_js_iterator_flat_map_helper_map, is_js_iterator_helper_map, is_js_iterator_helper_simple_map,
    is_js_iterator_map_helper_map, is_js_iterator_prototype_map, is_js_iterator_take_helper_map,
    is_js_iterator_zip_helper_map, is_js_iterator_zip_keyed_helper_map, is_js_last_dummy_api_object_map,
    is_js_list_format_map, is_js_locale_map, is_js_map_iterator_map, is_js_map_iterator_prototype_map,
    is_js_map_key_iterator_map, is_js_map_key_value_iterator_map, is_js_map_map, is_js_map_value_iterator_map,
    is_js_message_object_map, is_js_module_namespace_map_, is_js_number_format_map, is_js_object,
    is_js_object_exact_map, is_js_object_map_, is_js_object_prototype_map, is_js_object_with_embedder_slots_map,
    is_js_plural_rules_map, is_js_primitive_wrapper_map, is_js_promise_constructor_map, is_js_promise_map,
    is_js_promise_prototype_map, is_js_proxy_map_, is_js_rab_gsab_data_view_map, is_js_raw_json_map,
    is_js_receiver_map_, is_js_regexp_constructor_map, is_js_regexp_map, is_js_regexp_prototype_map,
    is_js_regexp_string_iterator_map, is_js_relative_time_format_map, is_js_segment_iterator_map, is_js_segmenter_map,
    is_js_segments_map, is_js_set_iterator_map, is_js_set_iterator_prototype_map, is_js_set_key_value_iterator_map,
    is_js_set_map, is_js_set_prototype_map, is_js_set_value_iterator_map, is_js_shadow_realm_map,
    is_js_special_api_object_map, is_js_special_object_map, is_js_string_iterator_map,
    is_js_string_iterator_prototype_map, is_js_sync_disposable_stack_map, is_js_temporal_duration_map,
    is_js_temporal_instant_map, is_js_temporal_plain_date_map, is_js_temporal_plain_date_time_map,
    is_js_temporal_plain_month_day_map, is_js_temporal_plain_time_map, is_js_temporal_plain_year_month_map,
    is_js_temporal_zoned_date_time_map, is_js_typed_array_map_, is_js_typed_array_prototype_map,
    is_js_valid_iterator_wrapper_map, is_js_weak_collection_map, is_js_weak_map_map, is_js_weak_ref_map,
    is_js_weak_set_map, is_js_wrapped_function_map, is_jsapi_object_with_embedder_slots_map,
    is_jsv8_break_iterator_map, is_load_handler_map, is_map, is_map_map, is_maybe_read_only_js_object,
    is_maybe_read_only_js_object_map_, is_mega_dom_handler_map, is_microtask_map, is_module_context_map, is_module_map,
    is_module_request_map, is_name_dictionary_map, is_name_map, is_name_to_index_hash_table_map, is_native_context_map,
    is_number_dictionary_map, is_object_boilerplate_description_map, is_object_template_info_map, is_oddball_map,
    is_on_heap_basic_block_profiler_data_map, is_one_byte_string, is_ordered_hash_map_map, is_ordered_hash_set_map,
    is_ordered_name_dictionary_map, is_preparse_data_map, is_primitive_heap_object_map, is_promise_capability_map,
    is_promise_fulfill_reaction_job_task_map, is_promise_reaction_job_task_map, is_promise_reaction_map,
    is_promise_reject_reaction_job_task_map, is_promise_resolve_thenable_job_task_map, is_property_array_map,
    is_property_cell_map, is_property_descriptor_object_map, is_property_dictionary_map, is_protected_fixed_array_map,
    is_protected_weak_fixed_array_map, is_prototype_info_map, is_prototype_shared_closure_info_map,
    is_regexp_boilerplate_description_map, is_regexp_data_map, is_regexp_data_wrapper_map, is_regexp_match_info_map,
    is_registered_symbol_table_map, is_scope_info_map, is_script_context_map, is_script_context_table_map,
    is_script_map, is_script_or_module_map, is_seq_one_byte_string_map, is_seq_string_map, is_seq_two_byte_string_map,
    is_shared_function_info_map, is_shared_function_info_wrapper_map, is_simple_name_dictionary_map,
    is_simple_number_dictionary_map, is_sliced_string_map, is_sloppy_arguments_elements_map,
    is_small_ordered_hash_map_map, is_small_ordered_hash_set_map, is_small_ordered_hash_table_map,
    is_small_ordered_name_dictionary_map, is_sort_state_map, is_source_text_module_info_entry_map,
    is_source_text_module_map, is_stack_frame_info_map, is_stack_trace_info_map, is_store_handler_map, is_string,
    is_string_map_, is_struct_map, is_swiss_name_dictionary_map, is_symbol_map, is_synthetic_module_map,
    is_template_info_map, is_template_info_with_properties_map, is_template_object_description_map, is_thin_string_map,
    is_transition_array_map, is_trusted_byte_array_map, is_trusted_fixed_array_base_map, is_trusted_fixed_array_map,
    is_trusted_foreign_map, is_trusted_object_map, is_trusted_weak_fixed_array_map, is_tuple2_map,
    is_turbofan_bitset_type_map, is_turbofan_heap_constant_type_map, is_turbofan_other_number_constant_type_map,
    is_turbofan_range_type_map, is_turbofan_type_map, is_turbofan_union_type_map, is_turboshaft_float64_range_type_map,
    is_turboshaft_float64_set_type_map, is_turboshaft_float64_type_map, is_turboshaft_type_map,
    is_turboshaft_word32_range_type_map, is_turboshaft_word32_set_type_map, is_turboshaft_word32_type_map,
    is_turboshaft_word64_range_type_map, is_turboshaft_word64_set_type_map, is_turboshaft_word64_type_map,
    is_two_byte_string, is_typed_array_constructor_map, is_uint16_typed_array_constructor_map,
    is_uint32_typed_array_constructor_map, is_uint8_clamped_typed_array_constructor_map,
    is_uint8_typed_array_constructor_map, is_uncompiled_data_map, is_uncompiled_data_with_preparse_data_and_job_map,
    is_uncompiled_data_with_preparse_data_map, is_uncompiled_data_without_preparse_data_map,
    is_uncompiled_data_without_preparse_data_with_job_map, is_uninitialized_heap_number_map, is_wasm_array_map,
    is_wasm_capi_function_data_map, is_wasm_continuation_object_map, is_wasm_custom_map_map_,
    is_wasm_custom_map_wrapper_map, is_wasm_dispatch_table_for_imports_map, is_wasm_dispatch_table_map,
    is_wasm_exception_package_map, is_wasm_exception_tag_map, is_wasm_exported_function_data_map,
    is_wasm_fast_api_call_data_map, is_wasm_func_ref_map, is_wasm_function_data_map, is_wasm_global_object_map,
    is_wasm_import_data_map, is_wasm_instance_object_map, is_wasm_internal_function_map, is_wasm_memory_object_map,
    is_wasm_module_object_map, is_wasm_object_map_, is_wasm_resume_data_map, is_wasm_stack_object_map,
    is_wasm_string_view_iter_map, is_wasm_struct_map, is_wasm_suspender_object_map, is_wasm_suspending_object_map,
    is_wasm_table_object_map, is_wasm_tag_object_map, is_wasm_trusted_instance_data_map, is_wasm_type_info_map,
    is_wasm_value_object_map, is_weak_array_list_map, is_weak_cell_map, is_weak_fixed_array_map,
    is_weak_homomorphic_fixed_array_map, is_with_context_map,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSDataView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{ConcurrentLookupIterator, ConcurrentLookupIteratorResult, SearchCachedProperty};
use crate::src::objects::map::{Map, MapBits2, MapBits3};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_arguments_marker_object, is_basic_block_counters_marker_object, is_exception_hole_object,
    is_false_object, is_hash_table_hole_object, is_null_object, is_null_or_undefined, is_optimized_out_object,
    is_promise_hole_object, is_property_cell_hole_object, is_self_reference_marker_object, is_stale_register_object,
    is_tdz_hole_object, is_termination_exception_object, is_the_hole_object, is_true_object, is_undefined,
    is_undefined_context_cell, is_undefined_object, is_uninitialized_hole_object,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{FieldStorageLocation, PropertyCellType, PropertyDetails, Representation};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String, ThinString};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{JSCallable, JSPrototype, MaybeObject, Union, Union3, Union4};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{HandleToPointer, PointerToHandle, ZoneCompactSet};
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Whether we are loading a property or storing to a property.
/// For a store during literal creation, do not walk up the prototype chain.
/// For a define operation, we behave similarly to StoreInLiteral, but with
/// distinct semantics for private class fields (in which private field
/// accesses must throw when storing a field which does not exist, or
/// adding/defining a field which already exists).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    Load,
    Store,
    StoreInLiteral,
    Has,
    Define,
}

#[inline]
pub unsafe fn is_any_store(mode: AccessMode) -> bool {
    matches!(mode, AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define)
}

#[inline]
pub unsafe fn is_defining_store(mode: AccessMode) -> bool {
    matches!(mode, AccessMode::StoreInLiteral | AccessMode::Define)
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OddballType {
    /// Not an Oddball.
    None,
    /// True or False.
    Boolean,
    Undefined,
    Null,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HoleType {
    /// Not a Hole.
    None,
    TheHole,
    PropertyCellHole,
    HashTableHole,
    PromiseHole,
    TdzHole,
    ExceptionHole,
    TerminationException,
    UninitializedHole,
    ArgumentsMarker,
    OptimizedOut,
    StaleRegister,
    SelfReferenceMarker,
    BasicBlockCountersMarker,
}

impl HoleType {
    pub const GENERIC: Self = Self::TheHole;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RefSerializationKind {
    /// Skips serialization.
    NeverSerialized,
    /// Can be serialized on demand from the background thread.
    BackgroundSerialized,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsAccessorInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsAllocationSite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsArrayBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsBigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsBytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsContextCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsDataHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsDescriptorArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFeedbackVector {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFixedArrayBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFixedDoubleArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsFunctionTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsHeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsHeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsInternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSBoundFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSDataView {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSFunctionWithPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSFunctionWithoutPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSGlobalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSGlobalProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSPrimitiveWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsJSTypedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsNativeContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsObjectBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsPropertyCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsRegExpBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsScriptContextTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsSharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsSourceTextModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsSymbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsTemplateObjectDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsTuple2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsUninitializedHeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTraitsWeakHomomorphicFixedArray {
    pub _empty: u8,
}

impl RefTraitsAccessorInfo {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsAllocationSite {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsArrayBoilerplateDescription {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsBigInt {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsBytecodeArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsCell {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsCode {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsContext {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsContextCell {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsDataHandler {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsDescriptorArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsFeedbackCell {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsFeedbackVector {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsFixedArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsFixedArrayBase {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsFixedDoubleArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsFunctionTemplateInfo {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsHeapNumber {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsHeapObject {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsInternalizedString {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsJSArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSBoundFunction {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSDataView {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSFunction {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSFunctionWithPrototype {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSFunctionWithoutPrototype {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSGlobalObject {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSGlobalProxy {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSObject {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSPrimitiveWrapper {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSProxy {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSReceiver {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsJSTypedArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsMap {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsName {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsNativeContext {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsObjectBoilerplateDescription {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsPropertyCell {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsRegExpBoilerplateDescription {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsScopeInfo {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsScriptContextTable {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::BackgroundSerialized;
}

impl RefTraitsSharedFunctionInfo {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsSourceTextModule {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsString {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsSymbol {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsTemplateObjectDescription {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsTuple2 {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsUninitializedHeapNumber {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

impl RefTraitsWeakHomomorphicFixedArray {
    pub const REF_SERIALIZATION_KIND: RefSerializationKind = RefSerializationKind::NeverSerialized;
}

/// Wrapper around heap refs which works roughly like a std::optional, but
/// doesn't use extra storage for a boolean, but instead uses a null data pointer
/// as a sentinel no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalRef<TRef> {
    pub data: Ptr<ObjectData>,
    pub _of: PhantomData<TRef>,
}

pub type OptionalAllocationSiteRef = OptionalRef<AllocationSiteRef>;

pub type OptionalArrayBoilerplateDescriptionRef = OptionalRef<ArrayBoilerplateDescriptionRef>;

pub type OptionalBytecodeArrayRef = OptionalRef<BytecodeArrayRef>;

pub type OptionalCellRef = OptionalRef<CellRef>;

pub type OptionalCodeRef = OptionalRef<CodeRef>;

pub type OptionalContextCellRef = OptionalRef<ContextCellRef>;

pub type OptionalContextRef = OptionalRef<ContextRef>;

pub type OptionalDescriptorArrayRef = OptionalRef<DescriptorArrayRef>;

pub type OptionalFeedbackCellRef = OptionalRef<FeedbackCellRef>;

pub type OptionalFeedbackVectorRef = OptionalRef<FeedbackVectorRef>;

pub type OptionalFixedArrayBaseRef = OptionalRef<FixedArrayBaseRef>;

pub type OptionalFixedArrayRef = OptionalRef<FixedArrayRef>;

pub type OptionalFunctionTemplateInfoRef = OptionalRef<FunctionTemplateInfoRef>;

pub type OptionalHeapNumberRef = OptionalRef<HeapNumberRef>;

pub type OptionalHeapObjectRef = OptionalRef<HeapObjectRef>;

pub type OptionalInternalizedStringRef = OptionalRef<InternalizedStringRef>;

pub type OptionalJSArrayRef = OptionalRef<JSArrayRef>;

pub type OptionalJSFunctionRef = OptionalRef<JSFunctionRef>;

pub type OptionalJSGlobalObjectRef = OptionalRef<JSGlobalObjectRef>;

pub type OptionalJSGlobalProxyRef = OptionalRef<JSGlobalProxyRef>;

pub type OptionalJSObjectRef = OptionalRef<JSObjectRef>;

pub type OptionalJSReceiverRef = OptionalRef<JSReceiverRef>;

pub type OptionalJSTypedArrayRef = OptionalRef<JSTypedArrayRef>;

pub type OptionalMapRef = OptionalRef<MapRef>;

pub type OptionalNameRef = OptionalRef<NameRef>;

pub type OptionalNativeContextRef = OptionalRef<NativeContextRef>;

pub type OptionalObjectBoilerplateDescriptionRef = OptionalRef<ObjectBoilerplateDescriptionRef>;

pub type OptionalObjectRef = OptionalRef<ObjectRef>;

pub type OptionalPropertyCellRef = OptionalRef<PropertyCellRef>;

pub type OptionalRegExpBoilerplateDescriptionRef = OptionalRef<RegExpBoilerplateDescriptionRef>;

pub type OptionalScopeInfoRef = OptionalRef<ScopeInfoRef>;

pub type OptionalScriptContextTableRef = OptionalRef<ScriptContextTableRef>;

pub type OptionalSharedFunctionInfoRef = OptionalRef<SharedFunctionInfoRef>;

pub type OptionalStringRef = OptionalRef<StringRef>;

pub type OptionalSymbolRef = OptionalRef<SymbolRef>;

pub type OptionalTemplateObjectDescriptionRef = OptionalRef<TemplateObjectDescriptionRef>;

pub type OptionalWeakHomomorphicFixedArrayRef = OptionalRef<WeakHomomorphicFixedArrayRef>;

/// {ArrowOperatorHelper} is returned by {OptionalRef::operator->}. It should
/// never be stored anywhere or used in any other code; no one should ever have
/// to spell out {ArrowOperatorHelper} in code. Its only purpose is to be
/// dereferenced immediately by "operator-> chaining". Returning the address of
/// the field is valid because this objects lifetime only ends at the end of
/// the full statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowOperatorHelper<TRef> {
    pub object: TRef,
}

impl<TRef: Copy> ArrowOperatorHelper<TRef> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<TRef> { self.object.p() }

    #[inline]
    pub unsafe fn new(object: TRef) -> Self { Self { object } }
}

impl<TRef: Copy> OptionalRef<TRef> {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: Ptr::null(), _of: PhantomData } }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self { Self::new() }

    /// Allow implicit upcasting from compatible refs.
    #[inline(always)]
    pub unsafe fn from_ref_cell_ref(ref_: CellRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_context_ref(ref_: ContextRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_heap_object_ref(ref_: HeapObjectRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_js_function_ref(ref_: JSFunctionRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_map_ref(ref_: MapRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_2(ref_: InternalizedStringRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_symbol_ref(ref_: SymbolRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_ref_property_cell_ref(ref_: PropertyCellRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data.is_null() }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }

    #[inline]
    pub unsafe fn value(self) -> TRef
    where
        TRef: Construct,
    {
        // DCHECK(has_value());
        rt::local!(TRef, v = <TRef as Construct>::construct(self.data, false));
        *v
    }

    #[inline]
    pub unsafe fn deref(self) -> TRef
    where
        TRef: Construct,
    {
        self.value()
    }

    #[inline]
    pub unsafe fn arrow(self) -> ArrowOperatorHelper<TRef>
    where
        TRef: Construct,
    {
        ArrowOperatorHelper::new(self.value())
    }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data == other.data }
}

impl OptionalObjectRef {
    /// Allow implicit upcasting from OptionalRefs with compatible refs.
    #[inline(always)]
    pub unsafe fn from_ref<SRef: Copy>(ref_: OptionalRef<SRef>) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalAllocationSiteRef {
    #[inline(always)]
    pub unsafe fn from_ref_allocation_site_ref(ref_: AllocationSiteRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalArrayBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn from_ref_array_boilerplate_description_ref(ref_: ArrayBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalBytecodeArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_bytecode_array_ref(ref_: BytecodeArrayRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalCodeRef {
    #[inline(always)]
    pub unsafe fn from_ref_code_ref(ref_: CodeRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalContextCellRef {
    #[inline(always)]
    pub unsafe fn from_ref_context_cell_ref(ref_: ContextCellRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalDescriptorArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_descriptor_array_ref(ref_: DescriptorArrayRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalFeedbackCellRef {
    #[inline(always)]
    pub unsafe fn from_ref_feedback_cell_ref(ref_: FeedbackCellRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalFeedbackVectorRef {
    #[inline(always)]
    pub unsafe fn from_ref_feedback_vector_ref(ref_: FeedbackVectorRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalFixedArrayBaseRef {
    #[inline(always)]
    pub unsafe fn from_ref_fixed_array_base_ref(ref_: FixedArrayBaseRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalFixedArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_fixed_array_ref(ref_: FixedArrayRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalFunctionTemplateInfoRef {
    #[inline(always)]
    pub unsafe fn from_ref_function_template_info_ref(ref_: FunctionTemplateInfoRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalHeapNumberRef {
    #[inline(always)]
    pub unsafe fn from_ref_heap_number_ref(ref_: HeapNumberRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalJSArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_array_ref(ref_: JSArrayRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalJSGlobalObjectRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_global_object_ref(ref_: JSGlobalObjectRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalJSGlobalProxyRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_global_proxy_ref(ref_: JSGlobalProxyRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalJSObjectRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_object_ref(ref_: JSObjectRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalJSReceiverRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_receiver_ref(ref_: JSReceiverRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalJSTypedArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_js_typed_array_ref(ref_: JSTypedArrayRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalNameRef {
    #[inline(always)]
    pub unsafe fn from_ref_name_ref(ref_: NameRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalNativeContextRef {
    #[inline(always)]
    pub unsafe fn from_ref_native_context_ref(ref_: NativeContextRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalObjectBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn from_ref_object_boilerplate_description_ref(ref_: ObjectBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalObjectRef {
    #[inline(always)]
    pub unsafe fn from_ref_object_ref(ref_: ObjectRef) -> Self { Self { data: ref_.data, _of: PhantomData } }

    #[inline]
    // DCHECK(has_value());
    pub unsafe fn value_object_ref(self) -> ObjectRef { ObjectRef::new(self.data) }

    #[inline]
    pub unsafe fn deref_object_ref(self) -> ObjectRef { self.value_object_ref() }

    #[inline]
    pub unsafe fn arrow_object_ref(self) -> ArrowOperatorHelper<ObjectRef> {
        ArrowOperatorHelper::new(self.value_object_ref())
    }
}

impl OptionalRegExpBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn from_ref_regexp_boilerplate_description_ref(ref_: RegExpBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalScopeInfoRef {
    #[inline(always)]
    pub unsafe fn from_ref_scope_info_ref(ref_: ScopeInfoRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalScriptContextTableRef {
    #[inline(always)]
    pub unsafe fn from_ref_script_context_table_ref(ref_: ScriptContextTableRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalSharedFunctionInfoRef {
    #[inline(always)]
    pub unsafe fn from_ref_shared_function_info_ref(ref_: SharedFunctionInfoRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalStringRef {
    #[inline(always)]
    pub unsafe fn from_ref_string_ref(ref_: StringRef) -> Self { Self { data: ref_.data, _of: PhantomData } }
}

impl OptionalTemplateObjectDescriptionRef {
    #[inline(always)]
    pub unsafe fn from_ref_template_object_description_ref(ref_: TemplateObjectDescriptionRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalWeakHomomorphicFixedArrayRef {
    #[inline(always)]
    pub unsafe fn from_ref_weak_homomorphic_fixed_array_ref(ref_: WeakHomomorphicFixedArrayRef) -> Self {
        Self { data: ref_.data, _of: PhantomData }
    }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn hash_value(self) -> usize {
        if self.has_value() { Ptr::to(&mut self.value()).hash_value() } else { hash_value_i32(0) }
    }
}

rt::forward!(OptionalAllocationSiteRef as New<AllocationSiteRef>: new(ref_: AllocationSiteRef) -> Self = Self::from_ref_allocation_site_ref);
rt::forward!(OptionalArrayBoilerplateDescriptionRef as New<ArrayBoilerplateDescriptionRef>: new(ref_: ArrayBoilerplateDescriptionRef) -> Self = Self::from_ref_array_boilerplate_description_ref);
rt::forward!(OptionalBytecodeArrayRef as New<BytecodeArrayRef>: new(ref_: BytecodeArrayRef) -> Self = Self::from_ref_bytecode_array_ref);

impl<TRef: Copy> New<CellRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: CellRef) -> Self { OptionalRef::<TRef>::from_ref_cell_ref(ref_) }
}

rt::forward!(OptionalCodeRef as New<CodeRef>: new(ref_: CodeRef) -> Self = Self::from_ref_code_ref);
rt::forward!(OptionalContextCellRef as New<ContextCellRef>: new(ref_: ContextCellRef) -> Self = Self::from_ref_context_cell_ref);

impl<TRef: Copy> New<ContextRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: ContextRef) -> Self { OptionalRef::<TRef>::from_ref_context_ref(ref_) }
}

rt::forward!(OptionalDescriptorArrayRef as New<DescriptorArrayRef>: new(ref_: DescriptorArrayRef) -> Self = Self::from_ref_descriptor_array_ref);
rt::forward!(OptionalFeedbackCellRef as New<FeedbackCellRef>: new(ref_: FeedbackCellRef) -> Self = Self::from_ref_feedback_cell_ref);
rt::forward!(OptionalFeedbackVectorRef as New<FeedbackVectorRef>: new(ref_: FeedbackVectorRef) -> Self = Self::from_ref_feedback_vector_ref);
rt::forward!(OptionalFixedArrayBaseRef as New<FixedArrayBaseRef>: new(ref_: FixedArrayBaseRef) -> Self = Self::from_ref_fixed_array_base_ref);
rt::forward!(OptionalFixedArrayRef as New<FixedArrayRef>: new(ref_: FixedArrayRef) -> Self = Self::from_ref_fixed_array_ref);
rt::forward!(OptionalFunctionTemplateInfoRef as New<FunctionTemplateInfoRef>: new(ref_: FunctionTemplateInfoRef) -> Self = Self::from_ref_function_template_info_ref);
rt::forward!(OptionalHeapNumberRef as New<HeapNumberRef>: new(ref_: HeapNumberRef) -> Self = Self::from_ref_heap_number_ref);

impl<TRef: Copy> New<HeapObjectRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: HeapObjectRef) -> Self { OptionalRef::<TRef>::from_ref_heap_object_ref(ref_) }
}

impl<TRef: Copy> New<JSFunctionRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSFunctionRef) -> Self { OptionalRef::<TRef>::from_ref_js_function_ref(ref_) }
}

impl<TRef: Copy> New<MapRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: MapRef) -> Self { OptionalRef::<TRef>::from_ref_map_ref(ref_) }
}

impl<TRef: Copy> New<InternalizedStringRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: InternalizedStringRef) -> Self { OptionalRef::<TRef>::from_ref_2(ref_) }
}

rt::forward!(OptionalJSArrayRef as New<JSArrayRef>: new(ref_: JSArrayRef) -> Self = Self::from_ref_js_array_ref);
rt::forward!(OptionalJSGlobalObjectRef as New<JSGlobalObjectRef>: new(ref_: JSGlobalObjectRef) -> Self = Self::from_ref_js_global_object_ref);
rt::forward!(OptionalJSGlobalProxyRef as New<JSGlobalProxyRef>: new(ref_: JSGlobalProxyRef) -> Self = Self::from_ref_js_global_proxy_ref);
rt::forward!(OptionalJSObjectRef as New<JSObjectRef>: new(ref_: JSObjectRef) -> Self = Self::from_ref_js_object_ref);
rt::forward!(OptionalJSReceiverRef as New<JSReceiverRef>: new(ref_: JSReceiverRef) -> Self = Self::from_ref_js_receiver_ref);
rt::forward!(OptionalJSTypedArrayRef as New<JSTypedArrayRef>: new(ref_: JSTypedArrayRef) -> Self = Self::from_ref_js_typed_array_ref);
rt::forward!(OptionalNameRef as New<NameRef>: new(ref_: NameRef) -> Self = Self::from_ref_name_ref);

impl<TRef: Copy> New<SymbolRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: SymbolRef) -> Self { OptionalRef::<TRef>::from_ref_symbol_ref(ref_) }
}

rt::forward!(OptionalNativeContextRef as New<NativeContextRef>: new(ref_: NativeContextRef) -> Self = Self::from_ref_native_context_ref);
rt::forward!(OptionalObjectBoilerplateDescriptionRef as New<ObjectBoilerplateDescriptionRef>: new(ref_: ObjectBoilerplateDescriptionRef) -> Self = Self::from_ref_object_boilerplate_description_ref);

impl<TRef: Copy> New<PropertyCellRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: PropertyCellRef) -> Self { OptionalRef::<TRef>::from_ref_property_cell_ref(ref_) }
}

rt::forward!(OptionalRegExpBoilerplateDescriptionRef as New<RegExpBoilerplateDescriptionRef>: new(ref_: RegExpBoilerplateDescriptionRef) -> Self = Self::from_ref_regexp_boilerplate_description_ref);
rt::forward!(OptionalScopeInfoRef as New<ScopeInfoRef>: new(ref_: ScopeInfoRef) -> Self = Self::from_ref_scope_info_ref);
rt::forward!(OptionalScriptContextTableRef as New<ScriptContextTableRef>: new(ref_: ScriptContextTableRef) -> Self = Self::from_ref_script_context_table_ref);
rt::forward!(OptionalSharedFunctionInfoRef as New<SharedFunctionInfoRef>: new(ref_: SharedFunctionInfoRef) -> Self = Self::from_ref_shared_function_info_ref);
rt::forward!(OptionalStringRef as New<StringRef>: new(ref_: StringRef) -> Self = Self::from_ref_string_ref);
rt::forward!(OptionalTemplateObjectDescriptionRef as New<TemplateObjectDescriptionRef>: new(ref_: TemplateObjectDescriptionRef) -> Self = Self::from_ref_template_object_description_ref);
rt::forward!(OptionalWeakHomomorphicFixedArrayRef as New<WeakHomomorphicFixedArrayRef>: new(ref_: WeakHomomorphicFixedArrayRef) -> Self = Self::from_ref_weak_homomorphic_fixed_array_ref);

pub trait Construct: Sized {
    unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool);
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: OptionalRef<T>, rhs: OptionalRef<T>) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn hash_value(ref_: OptionalMapRef) -> usize { ref_.hash_value() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRef {
    /// Should be used only by object() getters.
    pub data: Ptr<ObjectData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRefHash {
    pub _empty: u8,
}

impl ObjectRefHash {
    #[inline]
    pub unsafe fn call(self, ref_: ObjectRef) -> usize { ref_.hash_value() }
}

impl ObjectRef {
    #[inline]
    pub unsafe fn new(data: Ptr<ObjectData>) -> Self {
        let this = Self { data };
        check_not_null!(this.data, c"(data_) != nullptr");
        this
    }

    #[inline]
    pub unsafe fn hash_value(&self) -> usize { hash_combine_with_arg(self.object().address()) }
}

#[inline]
pub unsafe fn eq_object_ref(lhs: ObjectRef, rhs: ObjectRef) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn ne(lhs: ObjectRef, rhs: ObjectRef) -> bool { !lhs.equals(rhs) }

#[inline]
pub unsafe fn lt(lhs: ObjectRef, rhs: ObjectRef) -> bool { lhs.data < rhs.data }

/// Temporary class that carries information from a Map. We'd like to remove
/// this class and use MapRef instead, but we can't as long as we support the
/// kDisabled broker mode. That's because obtaining the MapRef via
/// HeapObjectRef::map() requires a HandleScope when the broker is disabled.
/// During OptimizeGraph we generally don't have a HandleScope, however. There
/// are two places where we therefore use get_heap_object_type() instead. Both that
/// function and this class should eventually be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectType {
    pub instance_type: InstanceType,
    pub elements_kind: ElementsKind,
    pub oddball_type: OddballType,
    pub hole_type: HoleType,
    pub flags: BytecodeGraphBuilderFlags,
}

pub type HeapObjectTypeFlag = u8;
impl HeapObjectType {
    pub const UNDETECTABLE: HeapObjectTypeFlag = 1 << 0;
    pub const CALLABLE: HeapObjectTypeFlag = 1 << 1;

    #[inline]
    // DCHECK_EQ(instance_type == ODDBALL_TYPE, oddball_type != OddballType::kNone);
    pub unsafe fn new(
        instance_type: InstanceType,
        elements_kind: ElementsKind,
        flags: BytecodeGraphBuilderFlags,
        oddball_type: OddballType,
        hole_type: HoleType,
    ) -> Self {
        Self { instance_type, elements_kind, oddball_type, hole_type, flags }
    }

    #[inline]
    pub unsafe fn oddball_type(self) -> OddballType { self.oddball_type }

    /// For compatibility with MapRef.
    #[inline]
    pub unsafe fn oddball_type_with_broker(self, broker: Ptr<JSHeapBroker>) -> OddballType { self.oddball_type }

    #[inline]
    pub unsafe fn instance_type(self) -> InstanceType { self.instance_type }

    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.elements_kind }

    #[inline]
    pub unsafe fn is_callable(&self) -> bool { bitand_4(self.flags, Self::CALLABLE).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn is_undetectable(&self) -> bool { bitand_4(self.flags, Self::UNDETECTABLE).to_mask_type() != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRef {
    pub base: ObjectRef,
}

rt::derives!(HeapObjectRef, base: ObjectRef);

impl HeapObjectRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        *self.p().cast::<ObjectRef>().m() = ObjectRef::new(data);
        if check_type {
            rt::check!(self.is_heap_object(), v8_fatal, c"IsHeapObject()");
        }
    }
}

rt::forward!(HeapObjectRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellRef {
    pub base: HeapObjectRef,
}

rt::derives!(PropertyCellRef, base: HeapObjectRef);

impl PropertyCellRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_property_cell(), v8_fatal, c"IsPropertyCell()");
        }
    }

    #[inline]
    pub unsafe fn cache_as_protector(&self, broker: Ptr<JSHeapBroker>) {
        let cached = self.cache(broker);
        // A protector always holds a Smi value and its cell type never changes, so
        // Cache can't fail.
        check!(cached, c"cached");
    }
}

rt::forward!(PropertyCellRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverRef {
    pub base: HeapObjectRef,
}

rt::derives!(JSReceiverRef, base: HeapObjectRef);

impl JSReceiverRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_receiver(), v8_fatal, c"IsJSReceiver()");
        }
    }
}

rt::forward!(JSReceiverRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyRef {
    pub base: JSReceiverRef,
}

rt::derives!(JSProxyRef, base: JSReceiverRef);

impl JSProxyRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSReceiverRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_proxy(), v8_fatal, c"IsJSProxy()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectRef {
    pub base: JSReceiverRef,
}

rt::derives!(JSObjectRef, base: JSReceiverRef);

impl JSObjectRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSReceiverRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_object(), v8_fatal, c"IsJSObject()");
        }
    }
}

rt::forward!(JSObjectRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewRef {
    pub base: JSObjectRef,
}

rt::derives!(JSDataViewRef, base: JSObjectRef);

impl JSDataViewRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_data_view(), v8_fatal, c"IsJSDataView()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionRef {
    pub base: JSObjectRef,
}

rt::derives!(JSBoundFunctionRef, base: JSObjectRef);

impl JSBoundFunctionRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_bound_function(), v8_fatal, c"IsJSBoundFunction()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionRef {
    pub base: JSObjectRef,
}

rt::derives!(JSFunctionRef, base: JSObjectRef);

impl JSFunctionRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_function(), v8_fatal, c"IsJSFunction()");
        }
    }
}

rt::forward!(JSFunctionRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeRef {
    pub base: JSFunctionRef,
}

rt::derives!(JSFunctionWithoutPrototypeRef, base: JSFunctionRef);

impl JSFunctionWithoutPrototypeRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSFunctionRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_function_without_prototype(), v8_fatal, c"IsJSFunctionWithoutPrototype()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeRef {
    pub base: JSFunctionRef,
}

rt::derives!(JSFunctionWithPrototypeRef, base: JSFunctionRef);

impl JSFunctionWithPrototypeRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSFunctionRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_function_with_prototype(), v8_fatal, c"IsJSFunctionWithPrototype()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

rt::derives!(RegExpBoilerplateDescriptionRef, base: HeapObjectRef);

impl RegExpBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_regexp_boilerplate_description(), v8_fatal, c"IsRegExpBoilerplateDescription()");
        }
    }
}

rt::forward!(RegExpBoilerplateDescriptionRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

/// HeapNumberRef is only created for immutable HeapNumbers and for initialized
/// Double fields of boilerplate objects read via raw_inobject_property_at.
/// Mutable HeapNumbers (those owned by in-object or backing store fields with
/// representation type Double) are not exposed to the compiler through
/// HeapNumberRef. Instead, we read their value, and protect that read
/// with a field-constness Dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberRef {
    pub base: HeapObjectRef,
}

rt::derives!(HeapNumberRef, base: HeapObjectRef);

impl HeapNumberRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_heap_number(), v8_fatal, c"IsHeapNumber()");
        }
    }
}

rt::forward!(HeapNumberRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

/// UninitializedHeapNumberRef is only created for uninitialized Double fields
/// of boilerplate objects read via raw_inobject_property_at.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumberRef {
    pub base: HeapObjectRef,
}

rt::derives!(UninitializedHeapNumberRef, base: HeapObjectRef);

impl UninitializedHeapNumberRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_uninitialized_heap_number(), v8_fatal, c"IsUninitializedHeapNumber()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandlerRef {
    pub base: HeapObjectRef,
}

rt::derives!(DataHandlerRef, base: HeapObjectRef);

impl DataHandlerRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_data_handler(), v8_fatal, c"IsDataHandler()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellRef {
    pub base: HeapObjectRef,
}

rt::derives!(ContextCellRef, base: HeapObjectRef);

impl ContextCellRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_context_cell(), v8_fatal, c"IsContextCell()");
        }
    }
}

rt::forward!(ContextCellRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextRef {
    pub base: HeapObjectRef,
}

rt::derives!(ContextRef, base: HeapObjectRef);

impl ContextRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_context(), v8_fatal, c"IsContext()");
        }
    }
}

rt::forward!(ContextRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextRef {
    pub base: ContextRef,
}

rt::derives!(NativeContextRef, base: ContextRef);

impl NativeContextRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        ContextRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_native_context(), v8_fatal, c"IsNativeContext()");
        }
    }
}

rt::forward!(NativeContextRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameRef {
    pub base: HeapObjectRef,
}

rt::derives!(NameRef, base: HeapObjectRef);

impl NameRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_name(), v8_fatal, c"IsName()");
        }
    }
}

rt::forward!(NameRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayRef {
    pub base: HeapObjectRef,
}

rt::derives!(DescriptorArrayRef, base: HeapObjectRef);

impl DescriptorArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_descriptor_array(), v8_fatal, c"IsDescriptorArray()");
        }
    }
}

rt::forward!(DescriptorArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCellRef {
    pub base: HeapObjectRef,
}

rt::derives!(FeedbackCellRef, base: HeapObjectRef);

impl FeedbackCellRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_feedback_cell(), v8_fatal, c"IsFeedbackCell()");
        }
    }
}

rt::forward!(FeedbackCellRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorRef {
    pub base: HeapObjectRef,
}

rt::derives!(FeedbackVectorRef, base: HeapObjectRef);

impl FeedbackVectorRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_feedback_vector(), v8_fatal, c"IsFeedbackVector()");
        }
    }
}

rt::forward!(FeedbackVectorRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoRef {
    pub base: HeapObjectRef,
}

rt::derives!(AccessorInfoRef, base: HeapObjectRef);

impl AccessorInfoRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_accessor_info(), v8_fatal, c"IsAccessorInfo()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteRef {
    pub base: HeapObjectRef,
}

rt::derives!(AllocationSiteRef, base: HeapObjectRef);

impl AllocationSiteRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_allocation_site(), v8_fatal, c"IsAllocationSite()");
        }
    }
}

rt::forward!(AllocationSiteRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntRef {
    pub base: HeapObjectRef,
}

rt::derives!(BigIntRef, base: HeapObjectRef);

impl BigIntRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_bigint(), v8_fatal, c"IsBigInt()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapRef {
    pub base: HeapObjectRef,
}

rt::derives!(MapRef, base: HeapObjectRef);

impl MapRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_map(), v8_fatal, c"IsMap()");
        }
    }
}

rt::forward!(MapRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HolderLookupResult {
    pub lookup: HolderLookup,
    pub holder: OptionalJSObjectRef,
}

impl HolderLookupResult {
    #[inline]
    pub unsafe fn new(lookup_: HolderLookup, holder_: OptionalJSObjectRef) -> Self {
        Self { lookup: lookup_, holder: holder_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoWithDetails {
    pub address: usize,
    pub signature: Ptr<CFunctionInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoRef {
    pub base: HeapObjectRef,
}

rt::derives!(FunctionTemplateInfoRef, base: HeapObjectRef);

impl FunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_function_template_info(), v8_fatal, c"IsFunctionTemplateInfo()");
        }
    }
}

rt::forward!(FunctionTemplateInfoRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseRef {
    pub base: HeapObjectRef,
}

rt::derives!(FixedArrayBaseRef, base: HeapObjectRef);

impl FixedArrayBaseRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_fixed_array_base(), v8_fatal, c"IsFixedArrayBase()");
        }
    }
}

rt::forward!(FixedArrayBaseRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

rt::derives!(ArrayBoilerplateDescriptionRef, base: HeapObjectRef);

impl ArrayBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<ObjectData>, p2: bool) { HeapObjectRef::construct(self, p1, p2); }
}

rt::forward!(ArrayBoilerplateDescriptionRef as Construct: construct(&self, p1: Ptr<ObjectData>, p2: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayRef {
    pub base: FixedArrayBaseRef,
}

rt::derives!(FixedArrayRef, base: FixedArrayBaseRef);

impl FixedArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        FixedArrayBaseRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_fixed_array(), v8_fatal, c"IsFixedArray()");
        }
    }
}

rt::forward!(FixedArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArrayRef {
    pub base: FixedArrayBaseRef,
}

rt::derives!(FixedDoubleArrayRef, base: FixedArrayBaseRef);

impl FixedDoubleArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        FixedArrayBaseRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_fixed_double_array(), v8_fatal, c"IsFixedDoubleArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayRef {
    pub base: HeapObjectRef,
}

rt::derives!(WeakHomomorphicFixedArrayRef, base: HeapObjectRef);

impl WeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_weak_homomorphic_fixed_array(), v8_fatal, c"IsWeakHomomorphicFixedArray()");
        }
    }
}

rt::forward!(WeakHomomorphicFixedArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRef {
    pub base: HeapObjectRef,
}

rt::derives!(BytecodeArrayRef, base: HeapObjectRef);

impl BytecodeArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_bytecode_array(), v8_fatal, c"IsBytecodeArray()");
        }
    }
}

rt::forward!(BytecodeArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableRef {
    pub base: HeapObjectRef,
}

rt::derives!(ScriptContextTableRef, base: HeapObjectRef);

impl ScriptContextTableRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_script_context_table(), v8_fatal, c"IsScriptContextTable()");
        }
    }
}

rt::forward!(ScriptContextTableRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionRef {
    pub base: FixedArrayRef,
}

rt::derives!(ObjectBoilerplateDescriptionRef, base: FixedArrayRef);

impl ObjectBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        FixedArrayRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_object_boilerplate_description(), v8_fatal, c"IsObjectBoilerplateDescription()");
        }
    }
}

rt::forward!(ObjectBoilerplateDescriptionRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayRef {
    pub base: JSObjectRef,
}

rt::derives!(JSArrayRef, base: JSObjectRef);

impl JSArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_array(), v8_fatal, c"IsJSArray()");
        }
    }
}

rt::forward!(JSArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoRef {
    pub base: HeapObjectRef,
}

rt::derives!(ScopeInfoRef, base: HeapObjectRef);

impl ScopeInfoRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_scope_info(), v8_fatal, c"IsScopeInfo()");
        }
    }
}

rt::forward!(ScopeInfoRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoRef {
    pub base: HeapObjectRef,
}

rt::derives!(SharedFunctionInfoRef, base: HeapObjectRef);

impl SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_shared_function_info(), v8_fatal, c"IsSharedFunctionInfo()");
        }
    }

    #[inline]
    pub unsafe fn is_inlineable(&self, code_kind: CodeKind, broker: Ptr<JSHeapBroker>) -> bool {
        matches!(self.get_inlineability(code_kind, broker), SharedFunctionInfoInlineability::IsInlineable)
    }
}

rt::forward!(SharedFunctionInfoRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringRef {
    pub base: NameRef,
}

rt::derives!(StringRef, base: NameRef);

impl StringRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        NameRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_string(), v8_fatal, c"IsString()");
        }
    }
}

rt::forward!(StringRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolRef {
    pub base: NameRef,
}

rt::derives!(SymbolRef, base: NameRef);

impl SymbolRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        NameRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_symbol(), v8_fatal, c"IsSymbol()");
        }
    }
}

rt::forward!(SymbolRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayRef {
    pub base: JSObjectRef,
}

rt::derives!(JSTypedArrayRef, base: JSObjectRef);

impl JSTypedArrayRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_typed_array(), v8_fatal, c"IsJSTypedArray()");
        }
    }

    #[inline]
    pub unsafe fn is_off_heap_non_rab_gsab(&self, broker: Ptr<JSHeapBroker>) -> bool {
        !self.is_on_heap() && !is_rab_gsab_typed_array_elements_kind(self.elements_kind(broker))
    }
}

rt::forward!(JSTypedArrayRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperRef {
    pub base: JSObjectRef,
}

rt::derives!(JSPrimitiveWrapperRef, base: JSObjectRef);

impl JSPrimitiveWrapperRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_primitive_wrapper(), v8_fatal, c"IsJSPrimitiveWrapper()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleRef {
    pub base: HeapObjectRef,
}

rt::derives!(SourceTextModuleRef, base: HeapObjectRef);

impl SourceTextModuleRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_source_text_module(), v8_fatal, c"IsSourceTextModule()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescriptionRef {
    pub base: HeapObjectRef,
}

rt::derives!(TemplateObjectDescriptionRef, base: HeapObjectRef);

impl TemplateObjectDescriptionRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_template_object_description(), v8_fatal, c"IsTemplateObjectDescription()");
        }
    }
}

rt::forward!(TemplateObjectDescriptionRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple2Ref {
    pub base: HeapObjectRef,
}

rt::derives!(Tuple2Ref, base: HeapObjectRef);

impl Tuple2Ref {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_tuple2(), v8_fatal, c"IsTuple2()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CellRef {
    pub base: HeapObjectRef,
}

rt::derives!(CellRef, base: HeapObjectRef);

impl CellRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_cell(), v8_fatal, c"IsCell()");
        }
    }
}

rt::forward!(CellRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectRef {
    pub base: JSObjectRef,
}

rt::derives!(JSGlobalObjectRef, base: JSObjectRef);

impl JSGlobalObjectRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_global_object(), v8_fatal, c"IsJSGlobalObject()");
        }
    }
}

rt::forward!(JSGlobalObjectRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyRef {
    pub base: JSObjectRef,
}

rt::derives!(JSGlobalProxyRef, base: JSObjectRef);

impl JSGlobalProxyRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        JSObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_js_global_proxy(), v8_fatal, c"IsJSGlobalProxy()");
        }
    }
}

rt::forward!(JSGlobalProxyRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRef {
    pub base: HeapObjectRef,
}

rt::derives!(CodeRef, base: HeapObjectRef);

impl CodeRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        HeapObjectRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_code(), v8_fatal, c"IsCode()");
        }
    }
}

rt::forward!(CodeRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringRef {
    pub base: StringRef,
}

rt::derives!(InternalizedStringRef, base: StringRef);

impl InternalizedStringRef {
    #[inline]
    pub unsafe fn construct(&self, data: Ptr<ObjectData>, check_type: bool) {
        StringRef::construct(self, data, false);
        if check_type {
            rt::check!(self.is_internalized_string(), v8_fatal, c"IsInternalizedString()");
        }
    }
}

rt::forward!(InternalizedStringRef as Construct: construct(&self, data: Ptr<ObjectData>, check_type: bool) = Self::construct);

const _: () = assert!(size_of::<AllocationSiteRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSBoundFunctionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<Tuple2Ref>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<HeapObjectRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FeedbackVectorRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<AccessorInfoRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<StringRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSPrimitiveWrapperRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ObjectBoilerplateDescriptionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<InternalizedStringRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSObjectRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FixedArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSProxyRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<DataHandlerRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSFunctionWithoutPrototypeRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FixedDoubleArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSDataViewRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<SourceTextModuleRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<RegExpBoilerplateDescriptionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSGlobalObjectRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSFunctionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<UninitializedHeapNumberRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSReceiverRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<NameRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<BigIntRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<HeapNumberRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSFunctionWithPrototypeRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSTypedArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ArrayBoilerplateDescriptionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<CellRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<SharedFunctionInfoRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<PropertyCellRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<JSGlobalProxyRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<MapRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<DescriptorArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<OptionalNameRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<OptionalNameRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ScopeInfoRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<NativeContextRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<BytecodeArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<TemplateObjectDescriptionRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FixedArrayBaseRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ContextRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ObjectRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<SymbolRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FunctionTemplateInfoRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<WeakHomomorphicFixedArrayRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ScriptContextTableRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<ContextCellRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<FeedbackCellRef>() == SYSTEM_POINTER_SIZE as usize);

const _: () = assert!(size_of::<CodeRef>() == SYSTEM_POINTER_SIZE as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTraitsMapRef {
    pub _empty: u8,
}

impl ZoneCompactSetTraitsMapRef {
    #[inline]
    pub unsafe fn handle_to_pointer(handle: MapRef) -> Ptr<ObjectData> { handle.data() }

    #[inline]
    pub unsafe fn pointer_to_handle(ptr: Ptr<ObjectData>) -> MapRef {
        rt::local!(v = MapRef::construct(ptr, true));
        *v
    }
}

rt::forward!(ZoneCompactSetTraitsMapRef as HandleToPointer<MapRef, ObjectData>: handle_to_pointer(handle: MapRef) -> Ptr<ObjectData> = Self::handle_to_pointer);
rt::forward!(ZoneCompactSetTraitsMapRef as PointerToHandle<ObjectData, MapRef>: pointer_to_handle(ptr: Ptr<ObjectData>) -> MapRef = Self::pointer_to_handle);

#[inline]
pub unsafe fn any_map_is_heap_number(maps: Ptr<ZoneCompactSet<MapRef>>) -> bool {
    any_of_4(maps.begin(), maps.end(), |map: MapRef| map.is_heap_number_map())
}

/// There are several kinds of ObjectData values.
///
/// kSmi: The underlying V8 object is a Smi and the data is an instance of the
///   base class (ObjectData), i.e. it's basically just the handle.  Because the
///   object is a Smi, it's safe to access the handle in order to extract the
///   number value, and as_smi() does exactly that.
///
/// BackgroundSerializedHeapObject: The underlying V8 object is a HeapObject
///   and the data is an instance of the corresponding (most-specific) subclass,
///   e.g. JSFunctionData, which provides serialized information about the
///   object. Allows serialization from the background thread.
///
/// UnserializedHeapObject: The underlying V8 object is a HeapObject and the
///   data is an instance of the base class (ObjectData), i.e. it basically
///   carries no information other than the handle.
///
/// NeverSerializedHeapObject: The underlying V8 object is a (potentially
///   mutable) HeapObject and the data is an instance of ObjectData. Its handle
///   must be persistent so that the GC can update it at a safepoint. Via this
///   handle, the object can be accessed concurrently to the main thread.
///
/// UnserializedReadOnlyHeapObject: The underlying V8 object is a read-only
///   HeapObject and the data is an instance of ObjectData. For
///   ReadOnlyHeapObjects, it is OK to access heap even from off-thread, so
///   these objects need not be serialized.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectDataKind {
    Smi,
    BackgroundSerializedHeapObject,
    UnserializedHeapObject,
    NeverSerializedHeapObject,
    UnserializedReadOnlyHeapObject,
}

pub unsafe fn is64() -> bool { SYSTEM_POINTER_SIZE == 8 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectData {
    pub object: Handle<Object>,
    pub kind: ObjectDataKind,
}

impl ObjectData {
    /// This constructor is called from CREATE_DATA macro and exists just for
    /// signature compatibility with HeapObjectData's constructor. We create
    /// ObjectData for Smis and never serialized/unserialized HeapObjects.
    #[inline]
    pub unsafe fn construct_instance_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<Self>>,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        self.construct(broker, storage, object, kind);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<Self>>,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        self.m().object = object;
        self.m().kind = kind;
        // This assignment ensures we don't end up inserting the same object
        // in an endless recursion.
        *storage.m() = self.p();
        if broker.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl_4(
                shl::<_, 2>(
                    shl_3::<_, Ptr<Brief>>(
                        shl::<_, 3>(
                            shl_2(
                                shl::<_, 13>(
                                    shl_ptr(
                                        shl::<_, 15>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Creating data \0"))),
                                        self.p(),
                                    ),
                                    Ptr::new(rt::literal(b" for handle \0")),
                                ),
                                object.address(),
                            ),
                            Ptr::new(rt::literal(b" (\0")),
                        ),
                        Ptr::to(&mut Brief::new(object.deref_object().base)),
                    ),
                    Ptr::new(rt::literal(b")\0")),
                ),
                b'\n' as i8,
            );
        }
        // It is safe to access read only heap objects and builtins from a
        // background thread. When we read fields of these objects, we may create
        // ObjectData on the background thread.
        // This is safe too since we don't create handles but just get handles from
        // read only root table or builtins table.
        // All other objects need to be canonicalized in a persistent handle scope,
        // or in the persistent handles of the broker's local isolate.
        // See CanonicalPersistentHandle().
        // DCHECK_IMPLIES(broker->mode() == JSHeapBroker::Disabled || broker->mode() == JSHeapBroker::Serializing,
        //     (broker->local_isolate() != nullptr || PersistentHandlesScope::is_active(isolate)) &&
        //     broker->IsCanonicalHandle(object));
        rt::dcheck!(
            !matches!(broker.mode(), BrokerMode::Serialized)
                || matches!(
                    kind,
                    ObjectDataKind::UnserializedReadOnlyHeapObject
                        | ObjectDataKind::Smi
                        | ObjectDataKind::NeverSerializedHeapObject
                        | ObjectDataKind::BackgroundSerializedHeapObject
                )
        );
        // DCHECK_IMPLIES(kind == UnserializedReadOnlyHeapObject, i::is_heap_object(*object) &&
        //     ReadOnlyHeap::Contains(Cast<HeapObject>(*object)));
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<Object> { self.object }

    #[inline]
    pub unsafe fn kind(self) -> ObjectDataKind { self.kind }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { matches!(self.kind, ObjectDataKind::Smi) }

    #[inline]
    pub unsafe fn should_access_heap(self) -> bool {
        const {
            assert!(
                (ObjectDataKind::UnserializedHeapObject as i32) < ObjectDataKind::NeverSerializedHeapObject as i32
                    && (ObjectDataKind::UnserializedHeapObject as i32)
                        < ObjectDataKind::UnserializedReadOnlyHeapObject as i32
            )
        };
        self.kind as i32 >= ObjectDataKind::UnserializedHeapObject as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectData {
    pub object: Handle<Object>,
    pub kind: ObjectDataKind,
    /// This instance type defines HeapObjectData's subclass type and used by
    /// ObjectData::IsBlah() predicates. This works since usually we don't expect
    /// objects to drastically change their instance types - i.e. JSArray objects
    /// should always match is_js_array(object) predicate even if V8 decides to
    /// change the object's instance type "a little bit". Example of an instance
    /// type change is JS_TYPED_ARRAY_TYPE -> JS_DETACHED_TYPED_ARRAY_TYPE.
    pub data_instance_type: InstanceType,
    /// The instance type of {map}, once somebody has asked for it. It can't
    /// change: the data of maps is a copy, and other maps are read-only.
    pub map_instance_type: optional_2<u16>,
    pub map: Ptr<ObjectData>,
}

impl HeapObjectData {
    #[inline]
    pub unsafe fn data_instance_type(&self) -> InstanceType { self.data_instance_type }

    #[inline]
    pub unsafe fn map(&self) -> Ptr<ObjectData> { self.map }

    #[inline]
    pub unsafe fn get_map_instance_type(&self) -> InstanceType {
        if !self.map_instance_type.has_value() {
            self.m().map_instance_type = optional_2::from_value(self.read_map_instance_type());
        }
        *self.map_instance_type.deref_mut()
    }
}

rt::derives!(HeapObjectData as ObjectData);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellData {
    pub base: HeapObjectData,
    pub property_details: PropertyDetails,
    pub value: Ptr<ObjectData>,
}

rt::derives!(PropertyCellData, base: HeapObjectData);

impl PropertyCellData {
    #[inline]
    pub unsafe fn property_details(&self) -> PropertyDetails {
        check!(self.serialized(), c"serialized()");
        self.property_details
    }

    #[inline]
    // DCHECK(serialized());
    pub unsafe fn value(&self) -> Ptr<ObjectData> { self.value }

    #[inline]
    pub unsafe fn serialized(&self) -> bool { !self.value.is_null() }
}

pub unsafe fn get_c_functions_with_signatures(
    ret: Ptr<ZoneVector<CFunctionInfoWithDetails>>,
    function_overloads: Tagged<FixedArray>,
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
) {
    let len = *Ptr::to(&mut function_overloads.ulength()).value_move();
    *ret.m() = ZoneVector::with_size_usize_zone_2(len as usize, zone);
    for i in 0..len {
        let c_function = Ptr::new(
            cast::<Foreign, Object, _, Tagged<Foreign>>(function_overloads.get(i))
                .foreign_address::<{ C_FUNCTION_TAG }>() as *mut CFunction,
        );
        *ret.index_mut(i as usize).m() = CFunctionInfoWithDetails {
            address: c_function.get_address().raw() as usize,
            signature: c_function.get_type_info(),
        };
    }
}

impl PropertyCellData {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<PropertyCell>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        self.m().property_details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        self.m().value = Ptr::null();
    }

    pub unsafe fn cache(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.serialized() {
            return true;
        }
        let _tracer = rt::scoped(TraceScope::with_data(broker, self.p().cast(), c"PropertyCellData::Serialize".p()));
        let cell = cast::<PropertyCell, Object, _, Handle_2<PropertyCell>>(self.object());
        // While this code runs on a background thread, the property cell might
        // undergo state transitions via calls to PropertyCell::Transition. These
        // transitions follow a certain protocol on which we rely here to ensure that
        // we only report success when we can guarantee consistent data. A key
        // property is that after transitioning from cell type A to B (A != B), there
        // will never be a transition back to A, unless A is kConstant and the new
        // value is the hole (i.e. the property cell was invalidated, which is a final
        // state).

        let property_details = cell.property_details_with_tag(ACQUIRE_LOAD);
        let value = broker.canonical_persistent_handle::<Object, _, Handle<Object>>(cell.value_with_tag(ACQUIRE_LOAD));
        if broker.object_may_be_uninitialized(DirectHandle::from_handle(value)) {
            rt::dcheck!(!broker.is_main_thread());
            return false;
        }
        let property_details_again = cell.property_details_with_tag(ACQUIRE_LOAD);
        if property_details.ne(property_details_again) {
            rt::dcheck!(!broker.is_main_thread());
            return false;
        }
        if matches!(property_details.cell_type(), PropertyCellType::InTransition) {
            rt::dcheck!(!broker.is_main_thread());
            return false;
        }
        let value_data = broker.try_get_or_create_data_object_2(value, Flags::<u32, u32, u32>::new());
        if value_data.is_null() {
            rt::dcheck!(!broker.is_main_thread());
            return false;
        }
        PropertyCell::check_data_is_compatible(property_details, value.deref_object());
        rt::dcheck!(!self.serialized());
        self.m().property_details = property_details;
        self.m().value = value_data;
        rt::dcheck!(self.serialized());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverData {
    pub base: HeapObjectData,
}

rt::derives!(JSReceiverData, base: HeapObjectData);

impl JSReceiverData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSReceiver>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectData {
    pub base: JSReceiverData,
}

rt::derives!(JSObjectData, base: JSReceiverData);

impl JSObjectData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSObject>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyData {
    pub base: JSReceiverData,
}

rt::derives!(JSProxyData, base: JSReceiverData);

impl JSProxyData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSProxy>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

/// Separate function for racy HeapNumber value read, so that we can explicitly
/// suppress it in TSAN.
pub unsafe fn racy_read_heap_number_bits(value: Tagged<HeapNumber>) -> usize {
    let result = value.value_as_bits();
    result
}

pub unsafe fn get_own_fast_constant_data_property_from_heap(
    broker: Ptr<JSHeapBroker>,
    holder: JSObjectRef,
    representation: Representation,
    field_index: FieldIndex,
) -> optional_3<TaggedObject> {
    let mut constant = optional_3::<TaggedObject>::new();
    // This check to ensure the live map is the same as the cached map to
    // to protect us against reads outside the bounds of the heap. This could
    // happen if the Ref was created in a prior GC epoch, and the object
    // shrunk in size. It might end up at the edge of a heap boundary. If
    // we see that the map is the same in this GC epoch, we are safe.
    let map = holder.object().map_with_tag(ACQUIRE_LOAD);
    if holder.map(broker).object().deref().base.base.ne(map.base.base) {
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 32>(
                            shl::<_, 3>(
                                shl_js_object_ref(
                                    shl::<_, 17>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"Map changed for \0")),
                                    ),
                                    holder,
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    359,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return optional_3::new();
    }
    if field_index.is_inobject() {
        // The main thread can store into this field while we read it. The race is
        // benign: the snapshot protocol keeps the load in bounds, and
        // OwnConstantDataPropertyDependency revalidates the value on the main
        // thread.
        constant = holder.object().raw_inobject_property_at(map, field_index);
        if !constant.base.has_value() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 19>(
                                        shl_js_object_ref(
                                            shl::<_, 19>(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                Ptr::new(rt::literal(b"Constant field in \0")),
                                            ),
                                            holder,
                                        ),
                                        Ptr::new(rt::literal(b" is unsafe to read\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        373,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_3::new();
        }
    } else {
        let raw_properties_or_hash = holder.object().raw_properties_or_hash_with_tag(RELAXED_LOAD);
        // Ensure that the object is safe to inspect.
        if broker.object_may_be_uninitialized_tagged(raw_properties_or_hash.base) {
            return optional_3::new();
        }
        if !is_property_array(raw_properties_or_hash.base) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 2>(
                                        shl_js_object_ref(
                                            shl::<_, 45>(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                Ptr::new(rt::literal(
                                                    b"Expected PropertyArray for backing store in \0",
                                                )),
                                            ),
                                            holder,
                                        ),
                                        Ptr::new(rt::literal(b".\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        386,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_3::new();
        }
        let properties = cast::<
            PropertyArray,
            Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>,
            _,
            Tagged<PropertyArray>,
        >(raw_properties_or_hash);
        let array_index = field_index.outobject_array_index();
        if (array_index as u32) < *Ptr::to(&mut properties.length_with_acquire_load_tag(ACQUIRE_LOAD)).value_move() {
            constant.assign_value(properties.get(array_index));
        } else {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 18>(
                                        shl_js_object_ref(
                                            shl::<_, 19>(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                Ptr::new(rt::literal(b"Backing store for \0")),
                                            ),
                                            holder,
                                        ),
                                        Ptr::new(rt::literal(b" not long enough.\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        397,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_3::new();
        }
    }
    // We might read the uninitialized sentinel, if we race with the main
    // thread adding a new property to the object (having set the map, but not
    // yet initialised the property value). Since this is a tight race, it won't
    // happen very often, so we can just abort the load.
    // TODO(leszeks): We could instead sleep/yield and spin the load, since the
    // timing on this is tight enough that we wouldn't delay the compiler thread
    // by much.
    if is_uninitialized_hole_object(*constant.value_mut()) || is_uninitialized_heap_number(*constant.value_mut()) {
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 32>(
                            shl::<_, 3>(
                                shl::<_, 29>(
                                    shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                    Ptr::new(rt::literal(b"Read uninitialized property.\0")),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    410,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return optional_3::new();
    }
    // {constant} needs to pass the gc predicate before we can introspect on it.
    if broker.object_may_be_uninitialized_tagged(*constant.value_mut()) {
        return optional_3::new();
    }
    // Ensure that {constant} matches the {representation} we expect for the
    // field.
    if !Object::fits_representation(*constant.deref_mut_2(), representation, false) {
        let rep_string: Ptr<i8> = if is_smi_object(*constant.deref_mut_2()) {
            c"Smi".p()
        } else {
            (if is_heap_number(*constant.deref_mut_2()) {
                Ptr::new(rt::literal(b"HeapNumber\0"))
            } else {
                Ptr::new(rt::literal(b"HeapObject\0"))
            })
            .cast()
        };
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 32>(
                            shl::<_, 3>(
                                shl_4(
                                    shl::<_, 19>(
                                        shl_3(
                                            shl::<_, 12>(
                                                shl_js_object_ref(
                                                    shl::<_, 31>(
                                                        shl::<_, 9>(
                                                            shl_string_2(t, t_2),
                                                            Ptr::new(rt::literal(b"Missing \0")),
                                                        ),
                                                        Ptr::new(rt::literal(b"Mismatched representation for \0")),
                                                    ),
                                                    holder,
                                                ),
                                                Ptr::new(rt::literal(b". Expected \0")),
                                            ),
                                            representation.p(),
                                        ),
                                        Ptr::new(rt::literal(b", but object is a \0")),
                                    ),
                                    rep_string,
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    426,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        return optional_3::new();
    }
    constant
}

/// Tries to get the property at {dict_index}. If we are within bounds of the
/// object, we are guaranteed to see valid heap words even if the data is wrong.
pub unsafe fn get_own_dictionary_property_from_heap(
    broker: Ptr<JSHeapBroker>,
    receiver: DirectHandle<JSObject>,
    dict_index: InternalIndex,
) -> OptionalObjectRef {
    // dictionary_property_at will check that we are within the bounds of the
    // object.
    let maybe_constant = JSObject::dictionary_property_at_js_object(receiver, dict_index, broker.isolate().heap_mut());
    // DCHECK_IMPLIES(broker->is_main_thread(), maybe_constant);
    if !maybe_constant.to_bool() {
        return OptionalObjectRef::new();
    }
    let constant = broker.canonical_persistent_handle::<Object, _, Handle<Object>>(*maybe_constant.value_mut());
    try_make_ref_handle_object(broker, constant, Flags::<u32, u32, u32>::new())
}

/// Separate function for racy JSTypedArray length read, so that we can
/// explicitly suppress it in TSAN.
pub unsafe fn racy_read_js_typed_array_length(object: Tagged<JSTypedArray>) -> usize {
    let field_address = object.address().wrapping_add(offset_of!(JSArrayBufferView, raw_byte_length));
    let raw_value = read_unaligned_value::<usize>(field_address);
    let result = raw_value >> BOUNDED_SIZE_SHIFT;
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayData {
    pub base: JSObjectData,
    pub byte_length: usize,
}

rt::derives!(JSTypedArrayData, base: JSObjectData);

impl JSTypedArrayData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSTypedArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        let length = racy_read_js_typed_array_length(object.deref());
        if object.buffer().was_detached_with_acquire_load_tag(ACQUIRE_LOAD) {
            self.m().byte_length = 0;
        } else {
            self.m().byte_length = length;
        }
    }

    #[inline]
    pub unsafe fn byte_length(&self) -> usize { self.byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewData {
    pub base: JSObjectData,
}

rt::derives!(JSDataViewData, base: JSObjectData);

impl JSDataViewData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSDataView>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperData {
    pub base: JSObjectData,
}

rt::derives!(JSPrimitiveWrapperData, base: JSObjectData);

impl JSPrimitiveWrapperData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionData {
    pub base: JSObjectData,
}

rt::derives!(JSBoundFunctionData, base: JSObjectData);

impl JSBoundFunctionData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSBoundFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionData {
    pub base: JSObjectData,
    /// Only used while this data is queued for caching, see
    /// JSHeapBroker::drain_js_function_cache_worklist.
    pub next_in_cache_worklist: Ptr<JSFunctionData>,
    pub used_fields: Flags<u32, u32, u32>,
    pub prototype_or_initial_map: Ptr<ObjectData>,
    pub has_initial_map: bool,
    pub has_instance_prototype: bool,
    pub prototype_requires_runtime_lookup: bool,
    pub context: Ptr<ObjectData>,
    /// Derives from prototype_or_initial_map.
    pub initial_map: Ptr<MapData>,
    /// Derives from prototype_or_initial_map.
    pub instance_prototype: Ptr<ObjectData>,
    pub shared: Ptr<ObjectData>,
    pub feedback_cell: Ptr<ObjectData>,
    /// Derives from
    /// prototype_or_initial_map.
    pub initial_map_instance_size_with_min_slack: i32,
}

rt::derives!(JSFunctionData, base: JSObjectData);

/// Track serialized fields that are actually used, in order to relax
/// ConsistentJSFunctionView dependency validation as much as possible.
pub type UsedField = u32;
impl JSFunctionData {
    pub const HAS_FEEDBACK_VECTOR: UsedField = 1 << 0;
    pub const PROTOTYPE_OR_INITIAL_MAP: UsedField = 1 << 1;
    pub const HAS_INITIAL_MAP: UsedField = 1 << 2;
    pub const HAS_INSTANCE_PROTOTYPE: UsedField = 1 << 3;
    pub const PROTOTYPE_REQUIRES_RUNTIME_LOOKUP: UsedField = 1 << 4;
    pub const INITIAL_MAP: UsedField = 1 << 5;
    pub const INSTANCE_PROTOTYPE: UsedField = 1 << 6;
    pub const FEEDBACK_VECTOR: UsedField = 1 << 7;
    pub const FEEDBACK_CELL: UsedField = 1 << 8;
    pub const INITIAL_MAP_INSTANCE_SIZE_WITH_MIN_SLACK: UsedField = 1 << 9;

    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        self.m().next_in_cache_worklist = Ptr::null();
        self.m().used_fields = Flags::<u32, u32, u32>::new();
        self.m().prototype_or_initial_map = Ptr::null();
        self.m().has_initial_map = false;
        self.m().has_instance_prototype = false;
        self.m().prototype_requires_runtime_lookup = false;
        self.m().context = Ptr::null();
        self.m().initial_map = Ptr::null();
        self.m().instance_prototype = Ptr::null();
        self.m().shared = Ptr::null();
        self.m().feedback_cell = Ptr::null();
        broker.add_to_js_function_cache_worklist(self.p());
    }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn has_initial_map(&self) -> bool { self.has_initial_map }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn has_instance_prototype(&self) -> bool { self.has_instance_prototype }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn prototype_requires_runtime_lookup(&self) -> bool { self.prototype_requires_runtime_lookup }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn context(&self) -> Ptr<ObjectData> { self.context }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn initial_map(&self) -> Ptr<MapData> { self.initial_map }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn instance_prototype(&self) -> Ptr<ObjectData> { self.instance_prototype }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn shared(&self) -> Ptr<ObjectData> { self.shared }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn raw_feedback_cell(&self) -> Ptr<ObjectData> { self.feedback_cell }

    #[inline]
    // DCHECK(serialized);
    pub unsafe fn initial_map_instance_size_with_min_slack(&self) -> i32 {
        self.initial_map_instance_size_with_min_slack
    }

    #[inline]
    pub unsafe fn has_any_used_field(&self) -> bool { self.used_fields.to_mask_type() != 0 }

    #[inline]
    pub unsafe fn has_used_field(&self, used_field: UsedField) -> bool {
        bitand_4(self.used_fields, used_field).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn set_used_field(&self, used_field: UsedField) { self.used_fields.bitor_assign(used_field); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeData {
    pub base: JSFunctionData,
}

rt::derives!(JSFunctionWithoutPrototypeData, base: JSFunctionData);

impl JSFunctionWithoutPrototypeData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::construct(self, broker, storage, instance_type, object, kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeData {
    pub base: JSFunctionData,
}

rt::derives!(JSFunctionWithPrototypeData, base: JSFunctionData);

impl JSFunctionWithPrototypeData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::construct(self, broker, storage, instance_type, object, kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntData {
    pub base: HeapObjectData,
    pub as_uint64: usize,
    pub as_int64: isize,
    pub lossless: bool,
}

rt::derives!(BigIntData, base: HeapObjectData);

impl BigIntData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<BigInt>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        self.m().as_uint64 = object.as_uint64(Ptr::null());
        self.m().as_int64 = object.as_int64(self.lossless.p());
    }

    #[inline]
    pub unsafe fn as_uint64(&self) -> usize { self.as_uint64 }

    #[inline]
    pub unsafe fn as_int64(&self, lossless: Ptr<bool>) -> isize {
        *lossless.m() = self.lossless;
        self.as_int64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapData {
    pub base: HeapObjectData,
    // The following fields should be const in principle, but construction
    // requires locking the MapUpdater lock. For this reason, it's easier to
    // initialize these inside the constructor body, not in the initializer list.
    pub instance_type: InstanceType,
    pub instance_size: i32,
    pub inobject_properties_start_or_constructor_function_index: u8,
    pub bit_field2: MapBits2,
    pub bit_field3: MapBits3,
    pub unused_property_fields: i32,
    pub is_abandoned_prototype_map: bool,
    pub in_object_properties: i32,
}

rt::derives!(MapData, base: HeapObjectData);

impl MapData {
    #[inline]
    pub unsafe fn instance_type(&self) -> InstanceType { self.instance_type }

    #[inline]
    pub unsafe fn instance_size(&self) -> i32 { self.instance_size }

    #[inline]
    pub unsafe fn bit_field2(&self) -> MapBits2 { self.bit_field2 }

    #[inline]
    pub unsafe fn bit_field3(&self) -> MapBits3 { self.bit_field3 }

    #[inline]
    pub unsafe fn in_object_properties(&self) -> i32 {
        check!(is_js_object(self.instance_type()), c"InstanceTypeChecker::IsJSObject(instance_type())");
        self.in_object_properties
    }

    #[inline]
    // DCHECK(InstanceTypeChecker::is_js_object(instance_type()));
    pub unsafe fn get_in_object_properties_start_in_words(&self) -> u8 {
        self.inobject_properties_start_or_constructor_function_index
    }

    #[inline]
    // DCHECK(instance_type() <= LAST_PRIMITIVE_HEAP_OBJECT_TYPE || instance_type() == WASM_NULL_TYPE);
    pub unsafe fn get_constructor_function_index(&self) -> i32 {
        self.inobject_properties_start_or_constructor_function_index as i32
    }

    #[inline]
    pub unsafe fn unused_property_fields(&self) -> i32 { self.unused_property_fields }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(&self) -> bool { self.is_abandoned_prototype_map }
}

pub unsafe fn instance_size_with_min_slack(broker: Ptr<JSHeapBroker>, map: MapRef) -> i32 {
    // This operation is split into two phases (1. map collection, 2. map
    // processing). This is to avoid having to take two locks
    // (full_transition_array_access and map_updater_access) at once and thus
    // having to deal with related deadlock issues.
    let mut maps = ZoneVector::<Handle_2<Map>>::new(broker.zone());
    maps.push_back(Ptr::to(&mut map.object()));
    // Has to be an initial map.
    // DCHECK(IsUndefined(map.object()->get_back_pointer()));
    Ptr::to(&mut TransitionsAccessor::new(broker.isolate(), map.object().deref(), CONCURRENT_ACCESS))
        .traverse_transition_tree(Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut Tagged<Map>>>(rt::function!({
                let maps = maps.p();
                move |m: *mut Tagged<Map>| {
                    let m = *m;
                    maps.push_back(Ptr::to(&mut broker.canonical_persistent_handle::<Map, _, Handle_2<Map>>(m)));
                }
            }))
            .0,
        ));
    // The lock is needed for unused_property_fields and instance_size_from_slack.
    rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(broker));
    let mut slack: i32 = i32::MAX;
    for at_1 in rt::each(maps.begin_mut(), maps.end_mut()) {
        let m = <DirectHandle<Map>>::from_handle(*at_1);
        slack = slack.min(m.unused_property_fields());
    }
    map.object().instance_size_from_slack(slack)
}

pub const CONCURRENT_ACCESS: bool = true;

impl JSFunctionData {
    /// IMPORTANT: Keep this sync'd with JSFunctionData::is_consistent_with_heap_state.
    /// IMPORTANT: This runs deferred (see
    /// JSHeapBroker::drain_js_function_cache_worklist) and must therefore not read
    /// cached fields of another JSFunctionData, which may not be cached yet; the
    /// DCHECKs in the accessors guard against that. Reading ObjectData kinds and
    /// MapData is fine, both are complete once their constructor has run.
    pub unsafe fn cache(&self, broker: Ptr<JSHeapBroker>) {
        // DCHECK(!serialized);
        let _tracer = rt::scoped(TraceScope::with_data(broker, self.p().cast(), c"JSFunctionData::Cache".p()));
        let function =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(self.object()));
        // This function may run on the background thread and thus must be individual
        // fields in a thread-safe manner. Consistency between fields is *not*
        // guaranteed here, instead we verify it in `is_consistent_with_heap_state`,
        // called during job finalization. Relaxed loads are thus okay: we're
        // guaranteed to see an initialized JSFunction object, and after
        // initialization fields remain in a valid state.

        // `context` can be updated in-place with a newly allocated Context by
        // `Compiler::get_function_from_eval` using `RELEASE_STORE`, so it needs
        // `ACQUIRE_LOAD` to synchronize with the new Context's initialization.
        let context = make_ref_assume_memory_fence::<Context, _, ContextRef>(
            broker,
            function.context_with_acquire_load_tag(ACQUIRE_LOAD),
        );
        self.m().context = context.data();
        let shared = make_ref_assume_memory_fence::<SharedFunctionInfo, _, SharedFunctionInfoRef>(
            broker,
            function.shared_with_relaxed_load_tag(RELAXED_LOAD),
        );
        self.m().shared = shared.data();
        if function.has_prototype_slot() {
            self.m().prototype_or_initial_map = broker
                .get_or_create_data::<Union4<JSReceiver, Map, Tuple2, TheHole>, _>(
                    function.prototype_or_initial_map(ACQUIRE_LOAD),
                    Flags::from_flag(ASSUME_MEMORY_FENCE),
                );
            // See JSFunctionWithPrototype::has_instance_prototype().
            self.m().has_instance_prototype = self.prototype_or_initial_map != broker.the_hole_value().data();
            if self.has_instance_prototype {
                // Unwrap prototype_or_initial_map to get initial map and instance
                // prototype values. See JSFunction::initial_map() and
                // JSFunction::instance_prototype().
                let mut proto_or_map = self.prototype_or_initial_map;
                if proto_or_map.is_tuple2() {
                    let tuple = cast::<Tuple2, Object, _, Tagged<Tuple2>>(proto_or_map.object().deref_object());
                    proto_or_map = broker.get_or_create_data::<Object, _>(
                        tuple.value1_with_acquire_load_tag(ACQUIRE_LOAD),
                        Flags::from_flag(ASSUME_MEMORY_FENCE),
                    );
                }
                self.m().has_initial_map = proto_or_map.is_map();
                if self.has_initial_map {
                    self.m().initial_map = proto_or_map.as_map();
                    let initial_map_ref = try_make_ref_from_data::<MapRef>(broker, self.initial_map.cast()).value();
                    if initial_map_ref.is_inobject_slack_tracking_in_progress() {
                        self.m().initial_map_instance_size_with_min_slack =
                            instance_size_with_min_slack(broker, initial_map_ref);
                    } else {
                        self.m().initial_map_instance_size_with_min_slack = initial_map_ref.instance_size();
                    }
                    check_gt!(
                        self.initial_map_instance_size_with_min_slack,
                        0,
                        c"initial_map_instance_size_with_min_slack_ > 0"
                    );
                    self.m().instance_prototype = make_ref_assume_memory_fence_2::<JSPrototype, _>(
                        broker,
                        cast::<Map, Object, _, Handle_2<Map>>(self.initial_map.object()).prototype(),
                    )
                    .data();
                } else {
                    rt::dcheck!(proto_or_map.is_js_receiver());
                    self.m().instance_prototype = proto_or_map;
                }
            }
        }
        self.m().prototype_requires_runtime_lookup = function.prototype_requires_runtime_lookup();
        let feedback_cell = make_ref_assume_memory_fence::<FeedbackCell, _, FeedbackCellRef>(
            broker,
            function.raw_feedback_cell_with_acquire_load_tag(ACQUIRE_LOAD),
        );
        self.m().feedback_cell = feedback_cell.data();
    }

    /// IMPORTANT: Keep this sync'd with JSFunctionData::cache.
    pub unsafe fn is_consistent_with_heap_state(&self, broker: Ptr<JSHeapBroker>) -> bool {
        // DCHECK(serialized);
        let f =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(self.object()));
        if self.context.object().deref_object().ne(f.context().base.base) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 20>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"JSFunction::context\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        839,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        let _cmp = cmp_eq_impl_lhs_shared_function_info_2(self.shared.object().deref_object(), f.shared());
        rt::check!(_cmp, v8_fatal, c"*shared_->object() == f->shared()");
        if f.has_prototype_slot() {
            if self.has_used_field(Self::PROTOTYPE_OR_INITIAL_MAP)
                && self
                    .prototype_or_initial_map
                    .object()
                    .deref_object()
                    .ne(f.prototype_or_initial_map(ACQUIRE_LOAD).base.base)
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 37>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::prototype_or_initial_map\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            849,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            if self.has_used_field(Self::HAS_INITIAL_MAP) && self.has_initial_map != f.has_initial_map() {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 28>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::has_initial_map\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            854,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            if self.has_used_field(Self::HAS_INSTANCE_PROTOTYPE)
                && self.has_instance_prototype != f.has_instance_prototype()
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 35>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::has_instance_prototype\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            859,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            // DCHECK(!has_initial_map);
            // DCHECK(!has_instance_prototype);
        }
        if self.has_initial_map() {
            if self.has_used_field(Self::INITIAL_MAP)
                && self.initial_map.object().deref_object().ne(f.initial_map().base.base)
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 24>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::initial_map\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            870,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            if self.has_used_field(Self::INITIAL_MAP_INSTANCE_SIZE_WITH_MIN_SLACK)
                && self.initial_map_instance_size_with_min_slack
                    != f.compute_instance_size_with_min_slack(broker.isolate())
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 44>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::ComputeInstanceSizeWithMinSlack\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            877,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            // DCHECK_NULL(initial_map);
        }
        if self.has_instance_prototype {
            if self.has_used_field(Self::INSTANCE_PROTOTYPE)
                && self.instance_prototype.object().deref_object().ne(f.instance_prototype().base.base)
            {
                if broker.tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = broker.trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 32>(
                                    shl::<_, 3>(
                                        shl::<_, 31>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"JSFunction::instance_prototype\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            887,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return false;
            }
            // DCHECK_NULL(instance_prototype);
        }
        if self.has_used_field(Self::PROTOTYPE_REQUIRES_RUNTIME_LOOKUP)
            && self.prototype_requires_runtime_lookup != f.prototype_requires_runtime_lookup()
        {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 43>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"JSFunction::PrototypeRequiresRuntimeLookup\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        896,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        if self.has_used_field(Self::FEEDBACK_CELL)
            && self.feedback_cell.object().deref_object().ne(f.raw_feedback_cell().base.base)
        {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl::<_, 30>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"JSFunction::raw_feedback_cell\0")),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        902,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return false;
        }
        true
    }
}

impl JSFunctionRef {
    /// Returns true, iff the serialized JSFunctionData contents are consistent
    /// with the state of the underlying JSFunction object. Must be called from
    /// the main thread.
    // DCHECK(broker->is_main_thread());
    pub unsafe fn is_consistent_with_heap_state(&self, broker: Ptr<JSHeapBroker>) -> bool {
        self.data().as_js_function().is_consistent_with_heap_state(broker)
    }
}

impl HeapObjectData {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<HeapObject>,
        kind: ObjectDataKind,
    ) {
        ObjectData::construct(self, broker, storage, Handle::from_handle(object), kind);
        self.m().data_instance_type = instance_type;
        self.m().map_instance_type = optional_2::<u16>::new();
        self.m().map = Ptr::null();
        // At this point, this object may already be in the RefsMap. get_or_create_data
        // will lookup objects in there. If (e.g. due to in-sandbox corruption) the
        // object graph is such that we end up retrieving ourselves from the RefsMap
        // in the recursive get_or_create_data call, then we'll see uninitialized data
        // for the map field. To avoid this, initialize it to nullptr first.
        self.m().map = broker
            .get_or_create_data::<Map, _>(object.map_with_tag(ACQUIRE_LOAD), Flags::from_flag(ASSUME_MEMORY_FENCE));
        check_implies!(
            matches!(broker.mode(), BrokerMode::Serialized),
            matches!(kind, ObjectDataKind::BackgroundSerializedHeapObject),
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn construct_with_map(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<HeapObject>,
        map: MapRef,
        kind: ObjectDataKind,
    ) {
        ObjectData::construct(self, broker, storage, Handle::from_handle(object), kind);
        self.m().data_instance_type = instance_type;
        self.m().map_instance_type = optional_2::<u16>::new();
        self.m().map = map.data();
        check_implies!(
            matches!(broker.mode(), BrokerMode::Serialized),
            matches!(kind, ObjectDataKind::BackgroundSerializedHeapObject),
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn try_get_boolean_value(&self, broker: Ptr<JSHeapBroker>) -> optional_2<bool> {
        // Keep in sync with Object::boolean_value.
        let result = self.try_get_boolean_value_impl(broker);
        // DCHECK_IMPLIES(broker->is_main_thread() && result.has_value() && !is_any_hole(*object()), result.value() ==
        //     Object::boolean_value(*object(), broker->isolate()));
        result
    }

    pub unsafe fn try_get_boolean_value_impl(&self, broker: Ptr<JSHeapBroker>) -> optional_2<bool> {
        let o = self.object().deref_object();
        let t = self.get_map_instance_type();
        if is_true_object(o) {
            return optional_2::from_value(true);
        } else if is_false_object(o) {
            return optional_2::from_value(false);
        } else if is_null_or_undefined(o) {
            return optional_2::from_value(false);
        } else if {
            rt::local!(t_2 = MapRef::construct(self.map(), true));
            t_2.is_undetectable()
        } {
            // Undetectable object is false.
            return optional_2::from_value(false);
        } else if is_string(t) {
            // TODO(jgruber): Implement in possible cases.
            return optional_2::new();
        } else if instance_type::is_heap_number(t) {
            return optional_2::new();
        } else if is_bigint(t) {
            return optional_2::new();
        }
        optional_2::from_value(true)
    }

    pub unsafe fn read_map_instance_type(&self) -> InstanceType {
        let map_data = self.map();
        if map_data.should_access_heap() {
            // The map instance type is used to check if a static_cast to the right
            // subclass is valid. We shouldn't read the value from the heap except if
            // it's coming from the ReadOnly pages.
            let _cmp = matches!(map_data.kind(), ObjectDataKind::UnserializedReadOnlyHeapObject);
            rt::check!(_cmp, v8_fatal, c"map_data->kind() == kUnserializedReadOnlyHeapObject");
            return cast::<Map, Object, _, Handle_2<Map>>(map_data.object()).instance_type();
        }
        if self.p().cast() == map_data {
            // Handle infinite recursion in case this object is a meta map (i.e. has
            // itself as a map) by customizing ObjectData::as_map() implementation
            // for the meta map case and reading instance type from this MapData
            // object.
            sbxcheck!(is_map(self.data_instance_type), c"InstanceTypeChecker::IsMap(data_instance_type_)");
            let _cmp = matches!(self.kind(), ObjectDataKind::BackgroundSerializedHeapObject);
            rt::check!(_cmp, v8_fatal, c"kind() == kBackgroundSerializedHeapObject");
            return self.p().cast::<MapData>().instance_type();
        }
        map_data.as_map().instance_type()
    }
}

pub unsafe fn is_read_only_length_descriptor(broker: Ptr<JSHeapBroker>, jsarray_map: MapRef) -> bool {
    rt::dcheck!(!jsarray_map.is_dictionary_map());
    let descriptors = jsarray_map.instance_descriptors(broker);
    const {
        assert!(
            offset_of!(JSArray, length) == JSObject::HEADER_SIZE as usize,
            "The length should be the first property on the descriptor array"
        )
    };
    let offset = InternalIndex::new(0);
    descriptors.get_property_details(offset).is_read_only()
}

/// Important: this predicate does not check Protectors::is_no_elements_intact. The
/// compiler checks protectors through the compilation dependency mechanism; it
/// doesn't make sense to do that here as part of every MapData construction.
/// Callers *must* take care to take the correct dependency themselves.
pub unsafe fn supports_fast_array_iteration(broker: Ptr<JSHeapBroker>, map: MapRef) -> bool {
    if map.instance_type() != instance_types::JS_ARRAY_TYPE || !is_fast_elements_kind(map.elements_kind()) {
        return false;
    }
    let prototype = map.prototype(broker);
    prototype.is_js_array() && prototype.as_js_array().is_array_or_object_prototype(broker)
}

pub unsafe fn supports_fast_array_resize(broker: Ptr<JSHeapBroker>, map: MapRef) -> bool {
    supports_fast_array_iteration(broker, map)
        && map.is_extensible()
        && !map.is_dictionary_map()
        && !is_read_only_length_descriptor(broker, map)
}

impl MapData {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<Map>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        self.m().bit_field2 = MapBits2::new();
        self.m().bit_field3 = MapBits3::new();
        // This lock ensure that MapData can always be background-serialized, i.e.
        // while the lock is held the Map object may not be modified (except in
        // benign ways).
        // TODO(jgruber): Consider removing this lock by being smrt.
        rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(broker));
        // When background serializing the map, we can perform a lite serialization
        // since the MapRef will read some of the Map's fields directly.
        self.m().instance_type = object.instance_type();
        self.m().instance_size = object.instance_size();
        self.m().inobject_properties_start_or_constructor_function_index =
            object.inobject_properties_start_or_constructor_function_index();
        self.m().bit_field2 = object.bit_field2();
        // Both bit_field3 (and below bit_field) are special fields: Even though most
        // of the individual bits inside of the bitfield could be read / written
        // non-atomically, the bitfield itself has to use atomic relaxed accessors
        // since some fields since can be modified in live objects.
        // TODO(solanes, v8:7790): Assess if adding the exclusive lock in more places
        // (e.g for set_has_non_instance_prototype) makes sense. Pros: these fields
        // can use the non-atomic accessors. Cons: We would be acquiring an exclusive
        // lock in more places.
        self.m().bit_field3 = object.relaxed_bit_field3();
        self.m().is_abandoned_prototype_map = object.is_abandoned_prototype_map();
        if is_js_object(self.instance_type) {
            self.m().unused_property_fields = object.unused_property_fields();
            self.m().in_object_properties = (self.instance_size >> TAGGED_SIZE_LOG2)
                - self.inobject_properties_start_or_constructor_function_index as i32;
        } else {
            self.m().unused_property_fields = 0;
            self.m().in_object_properties = 0;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseData {
    pub base: HeapObjectData,
    pub length: u32,
}

rt::derives!(FixedArrayBaseData, base: HeapObjectData);

impl FixedArrayBaseData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<FixedArrayBase>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
        self.m().length = *Ptr::to(&mut object.length_with_tag(ACQUIRE_LOAD)).value_move();
    }

    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayData {
    pub base: FixedArrayBaseData,
}

rt::derives!(FixedArrayData, base: FixedArrayBaseData);

impl FixedArrayData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<FixedArray>,
        kind: ObjectDataKind,
    ) {
        FixedArrayBaseData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

/// Only used in JSNativeContextSpecialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableData {
    pub base: HeapObjectData,
}

rt::derives!(ScriptContextTableData, base: HeapObjectData);

impl ScriptContextTableData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<ScriptContextTable>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayData {
    pub base: JSObjectData,
}

rt::derives!(JSArrayData, base: JSObjectData);

impl JSArrayData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectData {
    pub base: JSObjectData,
}

rt::derives!(JSGlobalObjectData, base: JSObjectData);

impl JSGlobalObjectData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSGlobalObject>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyData {
    pub base: JSObjectData,
}

rt::derives!(JSGlobalProxyData, base: JSObjectData);

impl JSGlobalProxyData {
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(self, broker, storage, instance_type, Handle_2::from_handle(object), kind);
    }
}

impl ObjectData {
    pub unsafe fn is_accessor_info(&self) -> bool {
        if self.should_access_heap() {
            return is_accessor_info(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_accessor_info(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_accessor_info(instance_type)
    }

    pub unsafe fn is_allocation_site(&self) -> bool {
        if self.should_access_heap() {
            return is_allocation_site(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_allocation_site(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_allocation_site(instance_type)
    }

    pub unsafe fn is_array_boilerplate_description(&self) -> bool {
        if self.should_access_heap() {
            return is_array_boilerplate_description(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_array_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_array_boilerplate_description(instance_type)
    }

    pub unsafe fn is_bigint(&self) -> bool {
        if self.should_access_heap() {
            return heap_object::is_bigint(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !is_bigint(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        is_bigint(instance_type)
    }

    pub unsafe fn is_bytecode_array(&self) -> bool {
        if self.should_access_heap() {
            return is_bytecode_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_bytecode_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_bytecode_array(instance_type)
    }

    pub unsafe fn is_cell(&self) -> bool {
        if self.should_access_heap() {
            return is_cell(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_cell(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_cell(instance_type)
    }

    pub unsafe fn is_code(&self) -> bool {
        if self.should_access_heap() {
            return is_code(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_code(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_code(instance_type)
    }

    pub unsafe fn is_context(&self) -> bool {
        if self.should_access_heap() {
            return is_context(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_context(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_context(instance_type)
    }

    pub unsafe fn is_context_cell(&self) -> bool {
        if self.should_access_heap() {
            return is_context_cell(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_context_cell(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_context_cell(instance_type)
    }

    pub unsafe fn is_data_handler(&self) -> bool {
        if self.should_access_heap() {
            return is_data_handler(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_data_handler(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_data_handler(instance_type)
    }

    pub unsafe fn is_descriptor_array(&self) -> bool {
        if self.should_access_heap() {
            return is_descriptor_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_descriptor_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_descriptor_array(instance_type)
    }

    pub unsafe fn is_feedback_cell(&self) -> bool {
        if self.should_access_heap() {
            return is_feedback_cell(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_feedback_cell(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_feedback_cell(instance_type)
    }

    pub unsafe fn is_feedback_vector(&self) -> bool {
        if self.should_access_heap() {
            return is_feedback_vector(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_feedback_vector(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_feedback_vector(instance_type)
    }

    pub unsafe fn is_fixed_array(&self) -> bool {
        if self.should_access_heap() {
            return is_fixed_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_fixed_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_fixed_array(instance_type)
    }

    pub unsafe fn is_fixed_array_base(&self) -> bool {
        if self.should_access_heap() {
            return is_fixed_array_base(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_fixed_array_base(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_fixed_array_base(instance_type)
    }

    pub unsafe fn is_fixed_double_array(&self) -> bool {
        if self.should_access_heap() {
            return is_fixed_double_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_fixed_double_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_fixed_double_array(instance_type)
    }

    pub unsafe fn is_function_template_info(&self) -> bool {
        if self.should_access_heap() {
            return is_function_template_info(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_function_template_info(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_function_template_info(instance_type)
    }

    pub unsafe fn is_heap_number(&self) -> bool {
        if self.should_access_heap() {
            return is_heap_number(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_heap_number(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_heap_number(instance_type)
    }

    pub unsafe fn is_heap_object(&self) -> bool {
        if self.should_access_heap() {
            return is_heap_object(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_heap_object(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_heap_object(instance_type)
    }

    pub unsafe fn is_internalized_string(&self) -> bool {
        if self.should_access_heap() {
            return is_internalized_string(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_internalized_string(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_internalized_string(instance_type)
    }

    pub unsafe fn is_js_array(&self) -> bool {
        if self.should_access_heap() {
            return is_js_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_array(instance_type)
    }

    pub unsafe fn is_js_bound_function(&self) -> bool {
        if self.should_access_heap() {
            return is_js_bound_function(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_bound_function(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_bound_function(instance_type)
    }

    pub unsafe fn is_js_data_view(&self) -> bool {
        if self.should_access_heap() {
            return is_js_data_view(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_data_view(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_data_view(instance_type)
    }

    pub unsafe fn is_js_function(&self) -> bool {
        if self.should_access_heap() {
            return is_js_function(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_function(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_function(instance_type)
    }

    pub unsafe fn is_js_function_with_prototype(&self) -> bool {
        if self.should_access_heap() {
            return is_js_function_with_prototype(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_function_with_prototype(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_function_with_prototype(instance_type)
    }

    pub unsafe fn is_js_function_without_prototype(&self) -> bool {
        if self.should_access_heap() {
            return is_js_function_without_prototype(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_function_without_prototype(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_function_without_prototype(instance_type)
    }

    pub unsafe fn is_js_global_object(&self) -> bool {
        if self.should_access_heap() {
            return is_js_global_object(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_global_object(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_global_object(instance_type)
    }

    pub unsafe fn is_js_global_proxy(&self) -> bool {
        if self.should_access_heap() {
            return is_js_global_proxy(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_global_proxy(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_global_proxy(instance_type)
    }

    pub unsafe fn is_js_object(&self) -> bool {
        if self.should_access_heap() {
            return heap_object::is_js_object(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !is_js_object(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        is_js_object(instance_type)
    }

    pub unsafe fn is_js_primitive_wrapper(&self) -> bool {
        if self.should_access_heap() {
            return is_js_primitive_wrapper(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_primitive_wrapper(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_primitive_wrapper(instance_type)
    }

    pub unsafe fn is_js_proxy(&self) -> bool {
        if self.should_access_heap() {
            return is_js_proxy(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_proxy(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_proxy(instance_type)
    }

    pub unsafe fn is_js_receiver(&self) -> bool {
        if self.should_access_heap() {
            return is_js_receiver(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_receiver(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_receiver(instance_type)
    }

    pub unsafe fn is_js_typed_array(&self) -> bool {
        if self.should_access_heap() {
            return is_js_typed_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_js_typed_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_js_typed_array(instance_type)
    }

    pub unsafe fn is_map(&self) -> bool {
        if self.should_access_heap() {
            return heap_object::is_map(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !is_map(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        is_map(instance_type)
    }

    pub unsafe fn is_name(&self) -> bool {
        if self.should_access_heap() {
            return is_name(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_name(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_name(instance_type)
    }

    pub unsafe fn is_native_context(&self) -> bool {
        if self.should_access_heap() {
            return is_native_context(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_native_context(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_native_context(instance_type)
    }

    pub unsafe fn is_object_boilerplate_description(&self) -> bool {
        if self.should_access_heap() {
            return is_object_boilerplate_description(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_object_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_object_boilerplate_description(instance_type)
    }

    pub unsafe fn is_property_cell(&self) -> bool {
        if self.should_access_heap() {
            return is_property_cell(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_property_cell(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_property_cell(instance_type)
    }

    pub unsafe fn is_regexp_boilerplate_description(&self) -> bool {
        if self.should_access_heap() {
            return is_regexp_boilerplate_description(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_regexp_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_regexp_boilerplate_description(instance_type)
    }

    pub unsafe fn is_scope_info(&self) -> bool {
        if self.should_access_heap() {
            return is_scope_info(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_scope_info(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_scope_info(instance_type)
    }

    pub unsafe fn is_script_context_table(&self) -> bool {
        if self.should_access_heap() {
            return is_script_context_table(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_script_context_table(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_script_context_table(instance_type)
    }

    pub unsafe fn is_shared_function_info(&self) -> bool {
        if self.should_access_heap() {
            return is_shared_function_info(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_shared_function_info(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_shared_function_info(instance_type)
    }

    pub unsafe fn is_source_text_module(&self) -> bool {
        if self.should_access_heap() {
            return is_source_text_module(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_source_text_module(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_source_text_module(instance_type)
    }

    pub unsafe fn is_string(&self) -> bool {
        if self.should_access_heap() {
            return heap_object::is_string(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !is_string(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        is_string(instance_type)
    }

    pub unsafe fn is_symbol(&self) -> bool {
        if self.should_access_heap() {
            return is_symbol(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_symbol(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_symbol(instance_type)
    }

    pub unsafe fn is_template_object_description(&self) -> bool {
        if self.should_access_heap() {
            return is_template_object_description(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_template_object_description(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_template_object_description(instance_type)
    }

    pub unsafe fn is_tuple2(&self) -> bool {
        if self.should_access_heap() {
            return is_tuple2(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_tuple2(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_tuple2(instance_type)
    }

    pub unsafe fn is_uninitialized_heap_number(&self) -> bool {
        if self.should_access_heap() {
            return is_uninitialized_heap_number(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_uninitialized_heap_number(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_uninitialized_heap_number(instance_type)
    }

    pub unsafe fn is_weak_homomorphic_fixed_array(&self) -> bool {
        if self.should_access_heap() {
            return is_weak_homomorphic_fixed_array(self.object().deref_object());
        }
        if self.is_smi() {
            return false;
        }
        let ho_data = self.p().cast::<HeapObjectData>();
        let data_instance_type = ho_data.data_instance_type();
        if !instance_type::is_weak_homomorphic_fixed_array(data_instance_type) {
            return false;
        }
        let instance_type = ho_data.get_map_instance_type();
        rt::dcheck!(
            data_instance_type == instance_type
                || (data_instance_type == instance_types::JS_TYPED_ARRAY_TYPE
                    && instance_type == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE)
        );
        instance_type::is_weak_homomorphic_fixed_array(instance_type)
    }

    pub unsafe fn as_bigint(&self) -> Ptr<BigIntData> {
        rt::check!(self.is_bigint(), v8_fatal, c"IsBigInt()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_fixed_array(&self) -> Ptr<FixedArrayData> {
        rt::check!(self.is_fixed_array(), v8_fatal, c"IsFixedArray()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_fixed_array_base(&self) -> Ptr<FixedArrayBaseData> {
        rt::check!(self.is_fixed_array_base(), v8_fatal, c"IsFixedArrayBase()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_heap_object(&self) -> Ptr<HeapObjectData> {
        rt::check!(self.is_heap_object(), v8_fatal, c"IsHeapObject()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_array(&self) -> Ptr<JSArrayData> {
        rt::check!(self.is_js_array(), v8_fatal, c"IsJSArray()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_bound_function(&self) -> Ptr<JSBoundFunctionData> {
        rt::check!(self.is_js_bound_function(), v8_fatal, c"IsJSBoundFunction()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_data_view(&self) -> Ptr<JSDataViewData> {
        rt::check!(self.is_js_data_view(), v8_fatal, c"IsJSDataView()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_function(&self) -> Ptr<JSFunctionData> {
        rt::check!(self.is_js_function(), v8_fatal, c"IsJSFunction()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_function_with_prototype(&self) -> Ptr<JSFunctionWithPrototypeData> {
        rt::check!(self.is_js_function_with_prototype(), v8_fatal, c"IsJSFunctionWithPrototype()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_function_without_prototype(&self) -> Ptr<JSFunctionWithoutPrototypeData> {
        rt::check!(self.is_js_function_without_prototype(), v8_fatal, c"IsJSFunctionWithoutPrototype()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_global_object(&self) -> Ptr<JSGlobalObjectData> {
        rt::check!(self.is_js_global_object(), v8_fatal, c"IsJSGlobalObject()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_global_proxy(&self) -> Ptr<JSGlobalProxyData> {
        rt::check!(self.is_js_global_proxy(), v8_fatal, c"IsJSGlobalProxy()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_object(&self) -> Ptr<JSObjectData> {
        rt::check!(self.is_js_object(), v8_fatal, c"IsJSObject()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_primitive_wrapper(&self) -> Ptr<JSPrimitiveWrapperData> {
        rt::check!(self.is_js_primitive_wrapper(), v8_fatal, c"IsJSPrimitiveWrapper()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_proxy(&self) -> Ptr<JSProxyData> {
        rt::check!(self.is_js_proxy(), v8_fatal, c"IsJSProxy()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_receiver(&self) -> Ptr<JSReceiverData> {
        rt::check!(self.is_js_receiver(), v8_fatal, c"IsJSReceiver()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_js_typed_array(&self) -> Ptr<JSTypedArrayData> {
        rt::check!(self.is_js_typed_array(), v8_fatal, c"IsJSTypedArray()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_map(&self) -> Ptr<MapData> {
        rt::check!(self.is_map(), v8_fatal, c"IsMap()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_property_cell(&self) -> Ptr<PropertyCellData> {
        rt::check!(self.is_property_cell(), v8_fatal, c"IsPropertyCell()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }

    pub unsafe fn as_script_context_table(&self) -> Ptr<ScriptContextTableData> {
        rt::check!(self.is_script_context_table(), v8_fatal, c"IsScriptContextTable()");
        rt::check!(
            matches!(self.kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        self.p().cast()
    }
}

impl ObjectRef {
    pub unsafe fn equals(&self, other: Self) -> bool { self.data == other.data }
}

impl ContextRef {
    /// {previous} decrements {depth} by 1 for each previous link successfully
    /// followed. If {depth} != 0 on function return, then it only got partway to
    /// the desired depth.
    pub unsafe fn previous(&self, broker: Ptr<JSHeapBroker>, depth: Ptr<usize>) -> Self {
        rt::dcheck!(!depth.is_null());
        if *depth == 0 {
            return *self;
        }
        let mut current = self.object().deref();
        while *depth != 0 && is_context(current.unchecked_previous()) {
            current = cast::<Context, Object, _, Tagged<Context>>(current.unchecked_previous());
            *depth.m() = (*depth).wrapping_sub(1);
        }
        // The `previous` field is immutable after initialization and the
        // context itself is read through an atomic load.
        make_ref_assume_memory_fence::<Context, _, _>(broker, current)
    }

    /// Only returns a value if the index is valid for this ContextRef.
    pub unsafe fn get(&self, broker: Ptr<JSHeapBroker>, index: i32) -> OptionalObjectRef {
        check_le!(0, index, c"0 <= index");
        // Length is immutable after initialization.
        if index >= self.object().length_with_relaxed_load_tag(RELAXED_LOAD) {
            return OptionalObjectRef::new();
        }
        try_make_ref_object(broker, self.object().get(index, RELAXED_LOAD), Flags::<u32, u32, u32>::new())
    }
}

impl JSHeapBroker {
    pub unsafe fn initialize_and_start_serializing(&self, target_native_context: DirectHandle<NativeContext>) {
        let _tracer = rt::scoped(TraceScope::new(self.p(), c"JSHeapBroker::InitializeAndStartSerializing".p()));
        let _cmp = matches!(self.mode, BrokerMode::Disabled);
        rt::check!(_cmp, v8_fatal, c"mode_ == kDisabled");
        self.m().mode = BrokerMode::Serializing;
        // Throw away the dummy data that we created while disabled.
        self.feedback.clear();
        self.refs.clear();
        self.m().refs =
            self.zone().make_refs_map(Self::INITIAL_REFS_BUCKET_COUNT, rt::zeroed!(AddressMatcher), self.zone());
        FILL.call(self.recent_data.p(), Ptr::to(&mut RecentData { location: Ptr::null(), data: Ptr::null() }));
        self.set_target_native_context_ref(target_native_context);
    }
}

#[inline]
pub unsafe fn object_data_kind_for(kind: RefSerializationKind) -> ObjectDataKind {
    match kind {
        RefSerializationKind::BackgroundSerialized => ObjectDataKind::BackgroundSerializedHeapObject,
        RefSerializationKind::NeverSerialized => ObjectDataKind::NeverSerializedHeapObject,
    }
}

impl JSHeapBroker {
    /// Gets data only if we have it. However, thin wrappers will be created for
    /// smis, read-only objects and never-serialized objects.
    pub unsafe fn try_get_or_create_data_object_2(
        &self,
        object: Handle<Object>,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData> {
        let entry = self.refs.lookup(Ptr::to(&mut object.address()));
        if !entry.is_null() {
            rt::dcheck!(!entry.value.is_null());
            return entry.value;
        }
        self.try_create_data(object, flags)
    }

    /// For handles that have no ObjectData yet.
    pub unsafe fn try_create_data(&self, object: Handle<Object>, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> {
        rt::dcheck!(self.refs.lookup(Ptr::to(&mut object.base.address())).is_null());
        let mut entry = Ptr::<TemplateHashMapEntry<usize, Ptr<ObjectData>>>::null();
        if matches!(self.mode(), BrokerMode::Disabled) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            return self.zone().make_object_data_object(
                self.p(),
                entry.value.p(),
                object,
                if is_smi_object(object.deref_object()) {
                    ObjectDataKind::Smi
                } else {
                    ObjectDataKind::UnserializedHeapObject
                },
            );
        }
        check!(
            matches!(self.mode(), BrokerMode::Serializing) || matches!(self.mode(), BrokerMode::Serialized),
            c"mode() == JSHeapBroker::kSerializing || mode() == JSHeapBroker::kSerialized"
        );
        if is_smi_object(object.deref_object()) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            return self.zone().make_object_data_object(self.p(), entry.value.p(), object, ObjectDataKind::Smi);
        }
        let heap_object = cast::<HeapObject, Object, _, Handle_2<HeapObject>>(object);
        // DCHECK(!is_smi(*heap_object));
        let crash_on_error = bitand_4(flags, CRASH_ON_ERROR).to_mask_type() != 0;
        if bitand_4(flags, ASSUME_MEMORY_FENCE).to_mask_type() == 0
            && self.object_may_be_uninitialized(DirectHandle::<Object, Handle<Object>>::from_handle_heap_object(
                heap_object,
            ))
        {
            if self.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_heap_object(
                                        shl::<_, 29>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"Object may be uninitialized \0")),
                                        ),
                                        heap_object.deref_heap_object(),
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1254,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            check_with_msg!(!crash_on_error, c"Ref construction failed");
            return Ptr::null();
        }
        if ReadOnlyHeap::sandbox_safe_contains(heap_object.deref_heap_object()) {
            entry = self.refs.insert_new(Ptr::to(&mut heap_object.base.address()));
            return self.zone().make_object_data_object(
                self.p(),
                entry.value.p(),
                Handle::from_handle(heap_object),
                ObjectDataKind::UnserializedReadOnlyHeapObject,
            );
        }
        let instance_type = heap_object.map().instance_type();
        let object_data: Ptr<ObjectData>;
        if instance_type::is_js_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_array_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSArray::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_bound_function(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_bound_function_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSBoundFunction::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_data_view(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_data_view_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSDataView::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_function(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_function_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSFunction::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_function_without_prototype(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_function_without_prototype_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    Handle_2::from_handle(unchecked_cast_2::<_, Handle_2<JSFunctionWithoutPrototype>>(object)),
                    object_data_kind_for(RefTraitsJSFunctionWithoutPrototype::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_function_with_prototype(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_function_with_prototype_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    Handle_2::from_handle(unchecked_cast_2::<_, Handle_2<JSFunctionWithPrototype>>(object)),
                    object_data_kind_for(RefTraitsJSFunctionWithPrototype::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_global_object(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_global_object_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSGlobalObject::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_global_proxy(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_global_proxy_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSGlobalProxy::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_typed_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_typed_array_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSTypedArray::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_primitive_wrapper(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_primitive_wrapper_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSPrimitiveWrapper::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_native_context(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<NativeContext>>(object)),
                object_data_kind_for(RefTraitsNativeContext::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_object_boilerplate_description(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<ObjectBoilerplateDescription>>(object)),
                object_data_kind_for(RefTraitsObjectBoilerplateDescription::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_script_context_table(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_script_context_table_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsScriptContextTable::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_internalized_string(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<InternalizedString>>(object)),
                object_data_kind_for(RefTraitsInternalizedString::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_fixed_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_fixed_array_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsFixedArray::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_fixed_double_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<FixedDoubleArray>>(object)),
                object_data_kind_for(RefTraitsFixedDoubleArray::REF_SERIALIZATION_KIND),
            );
        } else if is_string(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<String>>(object)),
                object_data_kind_for(RefTraitsString::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_symbol(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Symbol>>(object)),
                object_data_kind_for(RefTraitsSymbol::REF_SERIALIZATION_KIND),
            );
        } else if is_js_object(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_object_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSObject::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_js_proxy(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_proxy_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSProxy::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_accessor_info(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<AccessorInfo>>(object)),
                object_data_kind_for(RefTraitsAccessorInfo::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_allocation_site(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<AllocationSite>>(object)),
                object_data_kind_for(RefTraitsAllocationSite::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_array_boilerplate_description(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<ArrayBoilerplateDescription>>(object)),
                object_data_kind_for(RefTraitsArrayBoilerplateDescription::REF_SERIALIZATION_KIND),
            );
        } else if is_bigint(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_bigint_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsBigInt::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_bytecode_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<BytecodeArray>>(object)),
                object_data_kind_for(RefTraitsBytecodeArray::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_cell(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Cell>>(object)),
                object_data_kind_for(RefTraitsCell::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_code(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Code>>(object)),
                object_data_kind_for(RefTraitsCode::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_context(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Context>>(object)),
                object_data_kind_for(RefTraitsContext::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_data_handler(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<DataHandler>>(object)),
                object_data_kind_for(RefTraitsDataHandler::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_descriptor_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<DescriptorArray>>(object)),
                object_data_kind_for(RefTraitsDescriptorArray::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_feedback_cell(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<FeedbackCell>>(object)),
                object_data_kind_for(RefTraitsFeedbackCell::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_feedback_vector(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<FeedbackVector>>(object)),
                object_data_kind_for(RefTraitsFeedbackVector::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_fixed_array_base(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_fixed_array_base_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsFixedArrayBase::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_function_template_info(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<FunctionTemplateInfo>>(object)),
                object_data_kind_for(RefTraitsFunctionTemplateInfo::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_heap_number(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<HeapNumber>>(object)),
                object_data_kind_for(RefTraitsHeapNumber::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_uninitialized_heap_number(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<UninitializedHeapNumber>>(object)),
                object_data_kind_for(RefTraitsUninitializedHeapNumber::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_context_cell(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<ContextCell>>(object)),
                object_data_kind_for(RefTraitsContextCell::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_js_receiver(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_js_receiver_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsJSReceiver::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if is_map(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_map_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsMap::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_name(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Name>>(object)),
                object_data_kind_for(RefTraitsName::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_property_cell(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_property_cell_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsPropertyCell::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else if instance_type::is_regexp_boilerplate_description(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<RegExpBoilerplateDescription>>(object)),
                object_data_kind_for(RefTraitsRegExpBoilerplateDescription::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_scope_info(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<ScopeInfo>>(object)),
                object_data_kind_for(RefTraitsScopeInfo::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_shared_function_info(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<SharedFunctionInfo>>(object)),
                object_data_kind_for(RefTraitsSharedFunctionInfo::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_source_text_module(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<SourceTextModule>>(object)),
                object_data_kind_for(RefTraitsSourceTextModule::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_template_object_description(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<TemplateObjectDescription>>(object)),
                object_data_kind_for(RefTraitsTemplateObjectDescription::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_tuple2(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<Tuple2>>(object)),
                object_data_kind_for(RefTraitsTuple2::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_weak_homomorphic_fixed_array(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self.zone().make_object_data_instance_type(
                self.p(),
                entry.value.p(),
                instance_type,
                Handle::from_handle(unchecked_cast_2::<_, Handle_2<WeakHomomorphicFixedArray>>(object)),
                object_data_kind_for(RefTraitsWeakHomomorphicFixedArray::REF_SERIALIZATION_KIND),
            );
        } else if instance_type::is_heap_object(instance_type) {
            entry = self.refs.insert_new(Ptr::to(&mut object.address()));
            object_data = self
                .zone()
                .make_heap_object_data(
                    self.p(),
                    entry.value.p(),
                    instance_type,
                    unchecked_cast_2(object),
                    object_data_kind_for(RefTraitsHeapObject::REF_SERIALIZATION_KIND),
                )
                .cast();
        } else {
            unreachable!();
        }
        // At this point the entry pointer is not guaranteed to be valid as
        // the refs hash hable could be resized by one of the constructors above.
        rt::dcheck!(object_data == self.refs.lookup(Ptr::to(&mut object.base.address())).value);
        self.drain_js_function_cache_worklist();
        object_data
    }

    /// JSFunctionData::cache creates data for the function's prototype, which may
    /// be another JSFunction. Caching straight from the constructor would thus
    /// recurse once per link of a prototype chain whose length is under script
    /// control, and overflow the stack. Construction instead only adds to this
    /// worklist, which TryGetOrCreateData drains iteratively before returning; no
    /// caller can observe an uncached JSFunctionData.
    pub unsafe fn add_to_js_function_cache_worklist(&self, data: Ptr<JSFunctionData>) {
        rt::dcheck!(data.next_in_cache_worklist.is_null());
        data.m().next_in_cache_worklist = self.js_function_cache_worklist;
        self.m().js_function_cache_worklist = data;
    }

    pub unsafe fn drain_js_function_cache_worklist(&self) {
        // Caching creates data for the function's prototype and thus reenters
        // TryGetOrCreateData. Such nested calls just add to the worklist; the
        // outermost call below drains it.
        if self.is_draining_js_function_cache_worklist {
            return;
        }
        let _is_draining = rt::scoped(ScopedModification::new(self.is_draining_js_function_cache_worklist.p(), true));
        while !self.js_function_cache_worklist.is_null() {
            let data = self.js_function_cache_worklist;
            self.m().js_function_cache_worklist = data.next_in_cache_worklist;
            data.m().next_in_cache_worklist = Ptr::null();
            data.cache(self.p());
        }
    }
}

impl ObjectRef {
    pub unsafe fn as_(&self) -> AccessorInfoRef { self.as_accessor_info() }

    pub unsafe fn as_allocation_site_(&self) -> AllocationSiteRef { self.as_allocation_site() }

    pub unsafe fn as_array_boilerplate_description_(&self) -> ArrayBoilerplateDescriptionRef {
        self.as_array_boilerplate_description()
    }

    pub unsafe fn as_bigint_(&self) -> BigIntRef { self.as_bigint() }

    pub unsafe fn as_bytecode_array_(&self) -> BytecodeArrayRef { self.as_bytecode_array() }

    pub unsafe fn as_cell_(&self) -> CellRef { self.as_cell() }

    pub unsafe fn as_code_(&self) -> CodeRef { self.as_code() }

    pub unsafe fn as_context_(&self) -> ContextRef { self.as_context() }

    pub unsafe fn as_context_cell_(&self) -> ContextCellRef { self.as_context_cell() }

    pub unsafe fn as_data_handler_(&self) -> DataHandlerRef { self.as_data_handler() }

    pub unsafe fn as_descriptor_array_(&self) -> DescriptorArrayRef { self.as_descriptor_array() }

    pub unsafe fn as_feedback_cell_(&self) -> FeedbackCellRef { self.as_feedback_cell() }

    pub unsafe fn as_feedback_vector_(&self) -> FeedbackVectorRef { self.as_feedback_vector() }

    pub unsafe fn as_fixed_array_(&self) -> FixedArrayRef { self.as_fixed_array() }

    pub unsafe fn as_fixed_array_base_(&self) -> FixedArrayBaseRef { self.as_fixed_array_base() }

    pub unsafe fn as_fixed_double_array_(&self) -> FixedDoubleArrayRef { self.as_fixed_double_array() }

    pub unsafe fn as_function_template_info_(&self) -> FunctionTemplateInfoRef { self.as_function_template_info() }

    pub unsafe fn as_heap_number_(&self) -> HeapNumberRef { self.as_heap_number() }

    pub unsafe fn as_heap_object_(&self) -> HeapObjectRef { self.as_heap_object() }

    pub unsafe fn as_internalized_string_(&self) -> InternalizedStringRef { self.as_internalized_string() }

    pub unsafe fn as_js_array_(&self) -> JSArrayRef { self.as_js_array() }

    pub unsafe fn as_js_bound_function_(&self) -> JSBoundFunctionRef { self.as_js_bound_function() }

    pub unsafe fn as_js_data_view_(&self) -> JSDataViewRef { self.as_js_data_view() }

    pub unsafe fn as_js_function_(&self) -> JSFunctionRef { self.as_js_function() }

    pub unsafe fn as_js_function_with_prototype_(&self) -> JSFunctionWithPrototypeRef {
        self.as_js_function_with_prototype()
    }

    pub unsafe fn as_js_function_without_prototype_(&self) -> JSFunctionWithoutPrototypeRef {
        self.as_js_function_without_prototype()
    }

    pub unsafe fn as_js_global_object_(&self) -> JSGlobalObjectRef { self.as_js_global_object() }

    pub unsafe fn as_js_global_proxy_(&self) -> JSGlobalProxyRef { self.as_js_global_proxy() }

    pub unsafe fn as_js_object_(&self) -> JSObjectRef { self.as_js_object() }

    pub unsafe fn as_js_primitive_wrapper_(&self) -> JSPrimitiveWrapperRef { self.as_js_primitive_wrapper() }

    pub unsafe fn as_js_proxy_(&self) -> JSProxyRef { self.as_js_proxy() }

    pub unsafe fn as_js_receiver_(&self) -> JSReceiverRef { self.as_js_receiver() }

    pub unsafe fn as_js_typed_array_(&self) -> JSTypedArrayRef { self.as_js_typed_array() }

    pub unsafe fn as_map_(&self) -> MapRef { self.as_map() }

    pub unsafe fn as_name_(&self) -> NameRef { self.as_name() }

    pub unsafe fn as_native_context_(&self) -> NativeContextRef { self.as_native_context() }

    pub unsafe fn as_object_boilerplate_description_(&self) -> ObjectBoilerplateDescriptionRef {
        self.as_object_boilerplate_description()
    }

    pub unsafe fn as_property_cell_(&self) -> PropertyCellRef { self.as_property_cell() }

    pub unsafe fn as_regexp_boilerplate_description_(&self) -> RegExpBoilerplateDescriptionRef {
        self.as_regexp_boilerplate_description()
    }

    pub unsafe fn as_scope_info_(&self) -> ScopeInfoRef { self.as_scope_info() }

    pub unsafe fn as_script_context_table_(&self) -> ScriptContextTableRef { self.as_script_context_table() }

    pub unsafe fn as_shared_function_info_(&self) -> SharedFunctionInfoRef { self.as_shared_function_info() }

    pub unsafe fn as_source_text_module_(&self) -> SourceTextModuleRef { self.as_source_text_module() }

    pub unsafe fn as_string_(&self) -> StringRef { self.as_string() }

    pub unsafe fn as_symbol_(&self) -> SymbolRef { self.as_symbol() }

    pub unsafe fn as_template_object_description_(&self) -> TemplateObjectDescriptionRef {
        self.as_template_object_description()
    }

    pub unsafe fn as_tuple2_(&self) -> Tuple2Ref { self.as_tuple2() }

    pub unsafe fn as_uninitialized_heap_number_(&self) -> UninitializedHeapNumberRef {
        self.as_uninitialized_heap_number()
    }

    pub unsafe fn as_weak_homomorphic_fixed_array_(&self) -> WeakHomomorphicFixedArrayRef {
        self.as_weak_homomorphic_fixed_array()
    }

    pub unsafe fn as_accessor_info(&self) -> AccessorInfoRef {
        rt::dcheck!(self.is_accessor_info());
        rt::local!(v = AccessorInfoRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_allocation_site(&self) -> AllocationSiteRef {
        rt::dcheck!(self.is_allocation_site());
        rt::local!(v = AllocationSiteRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_array_boilerplate_description(&self) -> ArrayBoilerplateDescriptionRef {
        rt::dcheck!(self.is_array_boilerplate_description());
        rt::local!(v = ArrayBoilerplateDescriptionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_bigint(&self) -> BigIntRef {
        rt::dcheck!(self.is_bigint());
        rt::local!(v = BigIntRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_bytecode_array(&self) -> BytecodeArrayRef {
        rt::dcheck!(self.is_bytecode_array());
        rt::local!(v = BytecodeArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_cell(&self) -> CellRef {
        rt::dcheck!(self.is_cell());
        rt::local!(v = CellRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_code(&self) -> CodeRef {
        rt::dcheck!(self.is_code());
        rt::local!(v = CodeRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_context(&self) -> ContextRef {
        rt::dcheck!(self.is_context());
        rt::local!(v = ContextRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_context_cell(&self) -> ContextCellRef {
        rt::dcheck!(self.is_context_cell());
        rt::local!(v = ContextCellRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_data_handler(&self) -> DataHandlerRef {
        rt::dcheck!(self.is_data_handler());
        rt::local!(v = DataHandlerRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_descriptor_array(&self) -> DescriptorArrayRef {
        rt::dcheck!(self.is_descriptor_array());
        rt::local!(v = DescriptorArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_feedback_cell(&self) -> FeedbackCellRef {
        rt::dcheck!(self.is_feedback_cell());
        rt::local!(v = FeedbackCellRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_feedback_vector(&self) -> FeedbackVectorRef {
        rt::dcheck!(self.is_feedback_vector());
        rt::local!(v = FeedbackVectorRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_fixed_array(&self) -> FixedArrayRef {
        rt::dcheck!(self.is_fixed_array());
        rt::local!(v = FixedArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_fixed_array_base(&self) -> FixedArrayBaseRef {
        rt::dcheck!(self.is_fixed_array_base());
        rt::local!(v = FixedArrayBaseRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_fixed_double_array(&self) -> FixedDoubleArrayRef {
        rt::dcheck!(self.is_fixed_double_array());
        rt::local!(v = FixedDoubleArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_function_template_info(&self) -> FunctionTemplateInfoRef {
        rt::dcheck!(self.is_function_template_info());
        rt::local!(v = FunctionTemplateInfoRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_heap_number(&self) -> HeapNumberRef {
        rt::dcheck!(self.is_heap_number());
        rt::local!(v = HeapNumberRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_heap_object(&self) -> HeapObjectRef {
        rt::dcheck!(self.is_heap_object());
        rt::local!(v = HeapObjectRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_internalized_string(&self) -> InternalizedStringRef {
        rt::dcheck!(self.is_internalized_string());
        rt::local!(v = InternalizedStringRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_array(&self) -> JSArrayRef {
        rt::dcheck!(self.is_js_array());
        rt::local!(v = JSArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_bound_function(&self) -> JSBoundFunctionRef {
        rt::dcheck!(self.is_js_bound_function());
        rt::local!(v = JSBoundFunctionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_data_view(&self) -> JSDataViewRef {
        rt::dcheck!(self.is_js_data_view());
        rt::local!(v = JSDataViewRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_function(&self) -> JSFunctionRef {
        rt::dcheck!(self.is_js_function());
        rt::local!(v = JSFunctionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_function_with_prototype(&self) -> JSFunctionWithPrototypeRef {
        rt::dcheck!(self.is_js_function_with_prototype());
        rt::local!(v = JSFunctionWithPrototypeRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_function_without_prototype(&self) -> JSFunctionWithoutPrototypeRef {
        rt::dcheck!(self.is_js_function_without_prototype());
        rt::local!(v = JSFunctionWithoutPrototypeRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_global_object(&self) -> JSGlobalObjectRef {
        rt::dcheck!(self.is_js_global_object());
        rt::local!(v = JSGlobalObjectRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_global_proxy(&self) -> JSGlobalProxyRef {
        rt::dcheck!(self.is_js_global_proxy());
        rt::local!(v = JSGlobalProxyRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_object(&self) -> JSObjectRef {
        rt::dcheck!(self.is_js_object());
        rt::local!(v = JSObjectRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_primitive_wrapper(&self) -> JSPrimitiveWrapperRef {
        rt::dcheck!(self.is_js_primitive_wrapper());
        rt::local!(v = JSPrimitiveWrapperRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_proxy(&self) -> JSProxyRef {
        rt::dcheck!(self.is_js_proxy());
        rt::local!(v = JSProxyRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_receiver(&self) -> JSReceiverRef {
        rt::dcheck!(self.is_js_receiver());
        rt::local!(v = JSReceiverRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_js_typed_array(&self) -> JSTypedArrayRef {
        rt::dcheck!(self.is_js_typed_array());
        rt::local!(v = JSTypedArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_map(&self) -> MapRef {
        rt::dcheck!(self.is_map());
        rt::local!(v = MapRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_name(&self) -> NameRef {
        rt::dcheck!(self.is_name());
        rt::local!(v = NameRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_native_context(&self) -> NativeContextRef {
        rt::dcheck!(self.is_native_context());
        rt::local!(v = NativeContextRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_object_boilerplate_description(&self) -> ObjectBoilerplateDescriptionRef {
        rt::dcheck!(self.is_object_boilerplate_description());
        rt::local!(v = ObjectBoilerplateDescriptionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_property_cell(&self) -> PropertyCellRef {
        rt::dcheck!(self.is_property_cell());
        rt::local!(v = PropertyCellRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_regexp_boilerplate_description(&self) -> RegExpBoilerplateDescriptionRef {
        rt::dcheck!(self.is_regexp_boilerplate_description());
        rt::local!(v = RegExpBoilerplateDescriptionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_scope_info(&self) -> ScopeInfoRef {
        rt::dcheck!(self.is_scope_info());
        rt::local!(v = ScopeInfoRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_script_context_table(&self) -> ScriptContextTableRef {
        rt::dcheck!(self.is_script_context_table());
        rt::local!(v = ScriptContextTableRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_shared_function_info(&self) -> SharedFunctionInfoRef {
        rt::dcheck!(self.is_shared_function_info());
        rt::local!(v = SharedFunctionInfoRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_source_text_module(&self) -> SourceTextModuleRef {
        rt::dcheck!(self.is_source_text_module());
        rt::local!(v = SourceTextModuleRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_string(&self) -> StringRef {
        rt::dcheck!(self.is_string());
        rt::local!(v = StringRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_symbol(&self) -> SymbolRef {
        rt::dcheck!(self.is_symbol());
        rt::local!(v = SymbolRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_template_object_description(&self) -> TemplateObjectDescriptionRef {
        rt::dcheck!(self.is_template_object_description());
        rt::local!(v = TemplateObjectDescriptionRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_tuple2(&self) -> Tuple2Ref {
        rt::dcheck!(self.is_tuple2());
        rt::local!(v = Tuple2Ref::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_uninitialized_heap_number(&self) -> UninitializedHeapNumberRef {
        rt::dcheck!(self.is_uninitialized_heap_number());
        rt::local!(v = UninitializedHeapNumberRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn as_weak_homomorphic_fixed_array(&self) -> WeakHomomorphicFixedArrayRef {
        rt::dcheck!(self.is_weak_homomorphic_fixed_array());
        rt::local!(v = WeakHomomorphicFixedArrayRef::construct(self.data(), true));
        *v
    }

    pub unsafe fn is(&self) -> bool { self.is_accessor_info() }

    pub unsafe fn is_allocation_site_(&self) -> bool { self.is_allocation_site() }

    pub unsafe fn is_array_boilerplate_description_(&self) -> bool { self.is_array_boilerplate_description() }

    pub unsafe fn is_bigint_(&self) -> bool { self.is_bigint() }

    pub unsafe fn is_bytecode_array_(&self) -> bool { self.is_bytecode_array() }

    pub unsafe fn is_cell_(&self) -> bool { self.is_cell() }

    pub unsafe fn is_code_(&self) -> bool { self.is_code() }

    pub unsafe fn is_context_(&self) -> bool { self.is_context() }

    pub unsafe fn is_context_cell_(&self) -> bool { self.is_context_cell() }

    pub unsafe fn is_data_handler_(&self) -> bool { self.is_data_handler() }

    pub unsafe fn is_descriptor_array_(&self) -> bool { self.is_descriptor_array() }

    pub unsafe fn is_feedback_cell_(&self) -> bool { self.is_feedback_cell() }

    pub unsafe fn is_feedback_vector_(&self) -> bool { self.is_feedback_vector() }

    pub unsafe fn is_fixed_array_(&self) -> bool { self.is_fixed_array() }

    pub unsafe fn is_fixed_array_base_(&self) -> bool { self.is_fixed_array_base() }

    pub unsafe fn is_fixed_double_array_(&self) -> bool { self.is_fixed_double_array() }

    pub unsafe fn is_function_template_info_(&self) -> bool { self.is_function_template_info() }

    pub unsafe fn is_heap_number_(&self) -> bool { self.is_heap_number() }

    pub unsafe fn is_heap_object_(&self) -> bool { self.is_heap_object() }

    pub unsafe fn is_internalized_string_(&self) -> bool { self.is_internalized_string() }

    pub unsafe fn is_js_array_(&self) -> bool { self.is_js_array() }

    pub unsafe fn is_js_bound_function_(&self) -> bool { self.is_js_bound_function() }

    pub unsafe fn is_js_data_view_(&self) -> bool { self.is_js_data_view() }

    pub unsafe fn is_js_function_(&self) -> bool { self.is_js_function() }

    pub unsafe fn is_js_function_with_prototype_(&self) -> bool { self.is_js_function_with_prototype() }

    pub unsafe fn is_js_function_without_prototype_(&self) -> bool { self.is_js_function_without_prototype() }

    pub unsafe fn is_js_global_object_(&self) -> bool { self.is_js_global_object() }

    pub unsafe fn is_js_global_proxy_(&self) -> bool { self.is_js_global_proxy() }

    pub unsafe fn is_js_object_(&self) -> bool { self.is_js_object() }

    pub unsafe fn is_js_primitive_wrapper_(&self) -> bool { self.is_js_primitive_wrapper() }

    pub unsafe fn is_js_proxy_(&self) -> bool { self.is_js_proxy() }

    pub unsafe fn is_js_receiver_(&self) -> bool { self.is_js_receiver() }

    pub unsafe fn is_js_typed_array_(&self) -> bool { self.is_js_typed_array() }

    pub unsafe fn is_map_(&self) -> bool { self.is_map() }

    pub unsafe fn is_name_(&self) -> bool { self.is_name() }

    pub unsafe fn is_native_context_(&self) -> bool { self.is_native_context() }

    pub unsafe fn is_object_boilerplate_description_(&self) -> bool { self.is_object_boilerplate_description() }

    pub unsafe fn is_property_cell_(&self) -> bool { self.is_property_cell() }

    pub unsafe fn is_regexp_boilerplate_description_(&self) -> bool { self.is_regexp_boilerplate_description() }

    pub unsafe fn is_scope_info_(&self) -> bool { self.is_scope_info() }

    pub unsafe fn is_script_context_table_(&self) -> bool { self.is_script_context_table() }

    pub unsafe fn is_shared_function_info_(&self) -> bool { self.is_shared_function_info() }

    pub unsafe fn is_source_text_module_(&self) -> bool { self.is_source_text_module() }

    pub unsafe fn is_string_(&self) -> bool { self.is_string() }

    pub unsafe fn is_symbol_(&self) -> bool { self.is_symbol() }

    pub unsafe fn is_template_object_description_(&self) -> bool { self.is_template_object_description() }

    pub unsafe fn is_tuple2_(&self) -> bool { self.is_tuple2() }

    pub unsafe fn is_uninitialized_heap_number_(&self) -> bool { self.is_uninitialized_heap_number() }

    pub unsafe fn is_weak_homomorphic_fixed_array_(&self) -> bool { self.is_weak_homomorphic_fixed_array() }

    pub unsafe fn is_accessor_info(&self) -> bool { self.data().is_accessor_info() }

    pub unsafe fn is_allocation_site(&self) -> bool { self.data().is_allocation_site() }

    pub unsafe fn is_array_boilerplate_description(&self) -> bool { self.data().is_array_boilerplate_description() }

    pub unsafe fn is_bigint(&self) -> bool { self.data().is_bigint() }

    pub unsafe fn is_bytecode_array(&self) -> bool { self.data().is_bytecode_array() }

    pub unsafe fn is_cell(&self) -> bool { self.data().is_cell() }

    pub unsafe fn is_code(&self) -> bool { self.data().is_code() }

    pub unsafe fn is_context(&self) -> bool { self.data().is_context() }

    pub unsafe fn is_context_cell(&self) -> bool { self.data().is_context_cell() }

    pub unsafe fn is_data_handler(&self) -> bool { self.data().is_data_handler() }

    pub unsafe fn is_descriptor_array(&self) -> bool { self.data().is_descriptor_array() }

    pub unsafe fn is_feedback_cell(&self) -> bool { self.data().is_feedback_cell() }

    pub unsafe fn is_feedback_vector(&self) -> bool { self.data().is_feedback_vector() }

    pub unsafe fn is_fixed_array(&self) -> bool { self.data().is_fixed_array() }

    pub unsafe fn is_fixed_array_base(&self) -> bool { self.data().is_fixed_array_base() }

    pub unsafe fn is_fixed_double_array(&self) -> bool { self.data().is_fixed_double_array() }

    pub unsafe fn is_function_template_info(&self) -> bool { self.data().is_function_template_info() }

    pub unsafe fn is_heap_number(&self) -> bool { self.data().is_heap_number() }

    pub unsafe fn is_heap_object(&self) -> bool { self.data().is_heap_object() }

    pub unsafe fn is_internalized_string(&self) -> bool { self.data().is_internalized_string() }

    pub unsafe fn is_js_array(&self) -> bool { self.data().is_js_array() }

    pub unsafe fn is_js_bound_function(&self) -> bool { self.data().is_js_bound_function() }

    pub unsafe fn is_js_data_view(&self) -> bool { self.data().is_js_data_view() }

    pub unsafe fn is_js_function(&self) -> bool { self.data().is_js_function() }

    pub unsafe fn is_js_function_with_prototype(&self) -> bool { self.data().is_js_function_with_prototype() }

    pub unsafe fn is_js_function_without_prototype(&self) -> bool { self.data().is_js_function_without_prototype() }

    pub unsafe fn is_js_global_object(&self) -> bool { self.data().is_js_global_object() }

    pub unsafe fn is_js_global_proxy(&self) -> bool { self.data().is_js_global_proxy() }

    pub unsafe fn is_js_object(&self) -> bool { self.data().is_js_object() }

    pub unsafe fn is_js_primitive_wrapper(&self) -> bool { self.data().is_js_primitive_wrapper() }

    pub unsafe fn is_js_proxy(&self) -> bool { self.data().is_js_proxy() }

    pub unsafe fn is_js_receiver(&self) -> bool { self.data().is_js_receiver() }

    pub unsafe fn is_js_typed_array(&self) -> bool { self.data().is_js_typed_array() }

    pub unsafe fn is_map(&self) -> bool { self.data().is_map() }

    pub unsafe fn is_name(&self) -> bool { self.data().is_name() }

    pub unsafe fn is_native_context(&self) -> bool { self.data().is_native_context() }

    pub unsafe fn is_object_boilerplate_description(&self) -> bool { self.data().is_object_boilerplate_description() }

    pub unsafe fn is_property_cell(&self) -> bool { self.data().is_property_cell() }

    pub unsafe fn is_regexp_boilerplate_description(&self) -> bool { self.data().is_regexp_boilerplate_description() }

    pub unsafe fn is_scope_info(&self) -> bool { self.data().is_scope_info() }

    pub unsafe fn is_script_context_table(&self) -> bool { self.data().is_script_context_table() }

    pub unsafe fn is_shared_function_info(&self) -> bool { self.data().is_shared_function_info() }

    pub unsafe fn is_source_text_module(&self) -> bool { self.data().is_source_text_module() }

    pub unsafe fn is_string(&self) -> bool { self.data().is_string() }

    pub unsafe fn is_symbol(&self) -> bool { self.data().is_symbol() }

    pub unsafe fn is_template_object_description(&self) -> bool { self.data().is_template_object_description() }

    pub unsafe fn is_tuple2(&self) -> bool { self.data().is_tuple2() }

    pub unsafe fn is_uninitialized_heap_number(&self) -> bool { self.data().is_uninitialized_heap_number() }

    pub unsafe fn is_weak_homomorphic_fixed_array(&self) -> bool { self.data().is_weak_homomorphic_fixed_array() }
}

rt::forward!(ObjectRef as As<ContextRef, Context>: as_(&self) -> ContextRef = Self::as_context_);
rt::forward!(ObjectRef as As<FixedArrayRef, FixedArray>: as_(&self) -> FixedArrayRef = Self::as_fixed_array_);
rt::forward!(ObjectRef as As<JSFunctionRef, JSFunction>: as_(&self) -> JSFunctionRef = Self::as_js_function_);
rt::forward!(ObjectRef as As<JSObjectRef, JSObject>: as_(&self) -> JSObjectRef = Self::as_js_object_);
rt::forward!(ObjectRef as As<JSReceiverRef, JSReceiver>: as_(&self) -> JSReceiverRef = Self::as_js_receiver_);
rt::forward!(ObjectRef as As<JSTypedArrayRef, JSTypedArray>: as_(&self) -> JSTypedArrayRef = Self::as_js_typed_array_);
rt::forward!(ObjectRef as As<MapRef, Map>: as_(&self) -> MapRef = Self::as_map_);
rt::forward!(ObjectRef as As<NameRef, Name>: as_(&self) -> NameRef = Self::as_name_);
rt::forward!(ObjectRef as As<StringRef, String>: as_(&self) -> StringRef = Self::as_string_);
rt::forward!(ObjectRef as Is<Context>: is(&self) -> bool = Self::is_context_);
rt::forward!(ObjectRef as Is<FixedArray>: is(&self) -> bool = Self::is_fixed_array_);
rt::forward!(ObjectRef as Is<JSFunction>: is(&self) -> bool = Self::is_js_function_);
rt::forward!(ObjectRef as Is<JSObject>: is(&self) -> bool = Self::is_js_object_);
rt::forward!(ObjectRef as Is<JSReceiver>: is(&self) -> bool = Self::is_js_receiver_);
rt::forward!(ObjectRef as Is<JSTypedArray>: is(&self) -> bool = Self::is_js_typed_array_);
rt::forward!(ObjectRef as Is<Map>: is(&self) -> bool = Self::is_map_);
rt::forward!(ObjectRef as Is<Name>: is(&self) -> bool = Self::is_name_);
rt::forward!(ObjectRef as Is<String>: is(&self) -> bool = Self::is_string_);

impl ObjectRef {
    pub unsafe fn is_smi(&self) -> bool { self.data().is_smi() }

    pub unsafe fn as_smi(&self) -> i32 {
        rt::dcheck!(self.is_smi());
        // Handle-dereference is always allowed for Handle<Smi>.
        cast::<Smi, Object, _, TaggedSmi>(self.object().deref_object()).value()
    }
}

impl MapRef {
    pub unsafe fn is_abstract_code_map(&self) -> bool { is_abstract_code_map(self.object().deref()) }

    pub unsafe fn is_access_check_info_map(&self) -> bool { is_access_check_info_map(self.object().deref()) }

    pub unsafe fn is_accessor_info_map(&self) -> bool { is_accessor_info_map(self.object().deref()) }

    pub unsafe fn is_accessor_pair_map(&self) -> bool { is_accessor_pair_map(self.object().deref()) }

    pub unsafe fn is_aliased_arguments_entry_map(&self) -> bool {
        is_aliased_arguments_entry_map(self.object().deref())
    }

    pub unsafe fn is_allocation_site_map(&self) -> bool { is_allocation_site_map(self.object().deref()) }

    pub unsafe fn is_array_boilerplate_description_map(&self) -> bool {
        is_array_boilerplate_description_map(self.object().deref())
    }

    pub unsafe fn is_array_list_map(&self) -> bool { is_array_list_map(self.object().deref()) }

    pub unsafe fn is_async_generator_request_map(&self) -> bool {
        is_async_generator_request_map(self.object().deref())
    }

    pub unsafe fn is_async_resume_task_map(&self) -> bool { is_async_resume_task_map(self.object().deref()) }

    pub unsafe fn is_atom_regexp_data_map(&self) -> bool { is_atom_regexp_data_map(self.object().deref()) }

    pub unsafe fn is_await_context_map(&self) -> bool { is_await_context_map(self.object().deref()) }

    pub unsafe fn is_bigint_base_map(&self) -> bool { is_bigint_base_map(self.object().deref()) }

    pub unsafe fn is_bigint_map(&self) -> bool { is_bigint_map(self.object().deref()) }

    pub unsafe fn is_bigint64_typed_array_constructor_map(&self) -> bool {
        is_bigint64_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_biguint64_typed_array_constructor_map(&self) -> bool {
        is_biguint64_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_block_context_map(&self) -> bool { is_block_context_map(self.object().deref()) }

    pub unsafe fn is_break_point_info_map(&self) -> bool { is_break_point_info_map(self.object().deref()) }

    pub unsafe fn is_break_point_map(&self) -> bool { is_break_point_map(self.object().deref()) }

    pub unsafe fn is_byte_array_map(&self) -> bool { is_byte_array_map(self.object().deref()) }

    pub unsafe fn is_bytecode_array_map(&self) -> bool { is_bytecode_array_map(self.object().deref()) }

    pub unsafe fn is_bytecode_wrapper_map(&self) -> bool { is_bytecode_wrapper_map(self.object().deref()) }

    pub unsafe fn is_call_site_info_map(&self) -> bool { is_call_site_info_map(self.object().deref()) }

    pub unsafe fn is_callable_js_function_map(&self) -> bool { is_callable_js_function_map(self.object().deref()) }

    pub unsafe fn is_callable_task_map(&self) -> bool { is_callable_task_map(self.object().deref()) }

    pub unsafe fn is_callback_task_map(&self) -> bool { is_callback_task_map(self.object().deref()) }

    pub unsafe fn is_catch_context_map(&self) -> bool { is_catch_context_map(self.object().deref()) }

    pub unsafe fn is_cell_map(&self) -> bool { is_cell_map(self.object().deref()) }

    pub unsafe fn is_class_boilerplate_map(&self) -> bool { is_class_boilerplate_map(self.object().deref()) }

    pub unsafe fn is_class_positions_map(&self) -> bool { is_class_positions_map(self.object().deref()) }

    pub unsafe fn is_closure_feedback_cell_array_map(&self) -> bool {
        is_closure_feedback_cell_array_map(self.object().deref())
    }

    pub unsafe fn is_code_map(&self) -> bool { is_code_map(self.object().deref()) }

    pub unsafe fn is_code_wrapper_map(&self) -> bool { is_code_wrapper_map(self.object().deref()) }

    pub unsafe fn is_cons_string_map(&self) -> bool { is_cons_string_map(self.object().deref()) }

    pub unsafe fn is_context_cell_map(&self) -> bool { is_context_cell_map(self.object().deref()) }

    pub unsafe fn is_context_map(&self) -> bool { is_context_map_(self.object().deref()) }

    pub unsafe fn is_coverage_info_map(&self) -> bool { is_coverage_info_map(self.object().deref()) }

    pub unsafe fn is_cpp_gc_managed_base_map(&self) -> bool { is_cpp_gc_managed_base_map(self.object().deref()) }

    pub unsafe fn is_cpp_heap_external_object_map(&self) -> bool {
        is_cpp_heap_external_object_map(self.object().deref())
    }

    pub unsafe fn is_cpp_heap_pointer_wrapper_object_map(&self) -> bool {
        is_cpp_heap_pointer_wrapper_object_map(self.object().deref())
    }

    pub unsafe fn is_data_handler_map(&self) -> bool { is_data_handler_map(self.object().deref()) }

    pub unsafe fn is_debug_evaluate_context_map(&self) -> bool { is_debug_evaluate_context_map(self.object().deref()) }

    pub unsafe fn is_debug_info_map(&self) -> bool { is_debug_info_map(self.object().deref()) }

    pub unsafe fn is_debug_script_scope_info_map(&self) -> bool {
        is_debug_script_scope_info_map(self.object().deref())
    }

    pub unsafe fn is_descriptor_array_map(&self) -> bool { is_descriptor_array_map(self.object().deref()) }

    pub unsafe fn is_dictionary_template_info_map(&self) -> bool {
        is_dictionary_template_info_map(self.object().deref())
    }

    pub unsafe fn is_double_string_cache_map(&self) -> bool { is_double_string_cache_map(self.object().deref()) }

    pub unsafe fn is_embedder_data_array_map(&self) -> bool { is_embedder_data_array_map(self.object().deref()) }

    pub unsafe fn is_enum_cache_map(&self) -> bool { is_enum_cache_map(self.object().deref()) }

    pub unsafe fn is_ephemeron_hash_table_map(&self) -> bool { is_ephemeron_hash_table_map(self.object().deref()) }

    pub unsafe fn is_error_stack_data_map(&self) -> bool { is_error_stack_data_map(self.object().deref()) }

    pub unsafe fn is_eval_context_map(&self) -> bool { is_eval_context_map(self.object().deref()) }

    pub unsafe fn is_exposed_trusted_object_map(&self) -> bool { is_exposed_trusted_object_map(self.object().deref()) }

    pub unsafe fn is_external_one_byte_string_map(&self) -> bool { is_external_one_byte_string(self.object().deref()) }

    pub unsafe fn is_external_string_map(&self) -> bool { is_external_string_map(self.object().deref()) }

    pub unsafe fn is_external_two_byte_string_map(&self) -> bool { is_external_two_byte_string(self.object().deref()) }

    pub unsafe fn is_feedback_cell_map(&self) -> bool { is_feedback_cell_map(self.object().deref()) }

    pub unsafe fn is_feedback_metadata_map(&self) -> bool { is_feedback_metadata_map(self.object().deref()) }

    pub unsafe fn is_feedback_vector_map(&self) -> bool { is_feedback_vector_map(self.object().deref()) }

    pub unsafe fn is_filler_map(&self) -> bool { is_filler_map(self.object().deref()) }

    pub unsafe fn is_fixed_array_base_map(&self) -> bool { is_fixed_array_base_map(self.object().deref()) }

    pub unsafe fn is_fixed_array_exact_map(&self) -> bool { is_fixed_array_exact_map(self.object().deref()) }

    pub unsafe fn is_fixed_array_map(&self) -> bool { is_fixed_array_map(self.object().deref()) }

    pub unsafe fn is_fixed_double_array_map(&self) -> bool { is_fixed_double_array_map(self.object().deref()) }

    pub unsafe fn is_float16_typed_array_constructor_map(&self) -> bool {
        is_float16_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_float32_typed_array_constructor_map(&self) -> bool {
        is_float32_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_float64_typed_array_constructor_map(&self) -> bool {
        is_float64_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_for_in_enumerator_holder_map(&self) -> bool {
        is_for_in_enumerator_holder_map(self.object().deref())
    }

    pub unsafe fn is_foreign_map(&self) -> bool { is_foreign_map(self.object().deref()) }

    pub unsafe fn is_free_space_map(&self) -> bool { is_free_space_map(self.object().deref()) }

    pub unsafe fn is_free_space_or_filler_map(&self) -> bool { is_free_space_or_filler(self.object().deref()) }

    pub unsafe fn is_function_context_map(&self) -> bool { is_function_context_map(self.object().deref()) }

    pub unsafe fn is_function_template_info_map(&self) -> bool { is_function_template_info_map(self.object().deref()) }

    pub unsafe fn is_function_template_rare_data_map(&self) -> bool {
        is_function_template_rare_data_map(self.object().deref())
    }

    pub unsafe fn is_gc_safe_code_map(&self) -> bool { is_gc_safe_code(self.object().deref()) }

    pub unsafe fn is_global_dictionary_map(&self) -> bool { is_global_dictionary_map(self.object().deref()) }

    pub unsafe fn is_hash_seed_wrapper_map(&self) -> bool { is_hash_seed_wrapper_map(self.object().deref()) }

    pub unsafe fn is_hash_table_map(&self) -> bool { is_hash_table_map(self.object().deref()) }

    pub unsafe fn is_heap_number_map(&self) -> bool { is_heap_number_map_(self.object().deref()) }

    pub unsafe fn is_hole_map(&self) -> bool { is_hole_map(self.object().deref()) }

    pub unsafe fn is_instruction_stream_map(&self) -> bool { is_instruction_stream_map(self.object().deref()) }

    pub unsafe fn is_int16_typed_array_constructor_map(&self) -> bool {
        is_int16_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_int32_typed_array_constructor_map(&self) -> bool {
        is_int32_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_int8_typed_array_constructor_map(&self) -> bool {
        is_int8_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_interceptor_info_map(&self) -> bool { is_interceptor_info_map(self.object().deref()) }

    pub unsafe fn is_internalized_string_map(&self) -> bool { is_internalized_string_map(self.object().deref()) }

    pub unsafe fn is_interpreter_data_map(&self) -> bool { is_interpreter_data_map(self.object().deref()) }

    pub unsafe fn is_ir_regexp_data_map(&self) -> bool { is_ir_regexp_data_map(self.object().deref()) }

    pub unsafe fn is_jsapi_object_with_embedder_slots_map(&self) -> bool {
        is_jsapi_object_with_embedder_slots_map(self.object().deref())
    }

    pub unsafe fn is_js_api_object_map(&self) -> bool { is_js_api_object_map(self.object().deref()) }

    pub unsafe fn is_js_api_wrapper_object_map(&self) -> bool { is_js_api_wrapper_object_map_(self.object().deref()) }

    pub unsafe fn is_js_arguments_object_map(&self) -> bool { is_js_arguments_object_map_(self.object().deref()) }

    pub unsafe fn is_js_array_buffer_map(&self) -> bool { is_js_array_buffer_map(self.object().deref()) }

    pub unsafe fn is_js_array_buffer_view_map(&self) -> bool { is_js_array_buffer_view_map(self.object().deref()) }

    pub unsafe fn is_js_array_constructor_map(&self) -> bool { is_js_array_constructor_map(self.object().deref()) }

    pub unsafe fn is_js_array_iterator_map(&self) -> bool { is_js_array_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_array_iterator_prototype_map(&self) -> bool {
        is_js_array_iterator_prototype_map(self.object().deref())
    }

    pub unsafe fn is_js_array_map(&self) -> bool { is_js_array_map_(self.object().deref()) }

    pub unsafe fn is_js_async_disposable_stack_map(&self) -> bool {
        is_js_async_disposable_stack_map(self.object().deref())
    }

    pub unsafe fn is_js_async_from_sync_iterator_map(&self) -> bool {
        is_js_async_from_sync_iterator_map(self.object().deref())
    }

    pub unsafe fn is_js_async_function_object_map(&self) -> bool {
        is_js_async_function_object_map(self.object().deref())
    }

    pub unsafe fn is_js_async_generator_object_map(&self) -> bool {
        is_js_async_generator_object_map(self.object().deref())
    }

    pub unsafe fn is_js_bound_function_map(&self) -> bool { is_js_bound_function_map(self.object().deref()) }

    pub unsafe fn is_js_class_constructor_map(&self) -> bool { is_js_class_constructor_map(self.object().deref()) }

    pub unsafe fn is_js_collator_map(&self) -> bool { is_js_collator_map(self.object().deref()) }

    pub unsafe fn is_js_collection_iterator_map(&self) -> bool { is_js_collection_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_collection_map(&self) -> bool { is_js_collection_map(self.object().deref()) }

    pub unsafe fn is_js_context_extension_object_map(&self) -> bool {
        is_js_context_extension_object_map(self.object().deref())
    }

    pub unsafe fn is_js_custom_elements_object_map(&self) -> bool {
        is_js_custom_elements_object_map(self.object().deref())
    }

    pub unsafe fn is_js_data_view_map(&self) -> bool { is_js_data_view_map(self.object().deref()) }

    pub unsafe fn is_js_data_view_or_rab_gsab_data_view_map(&self) -> bool {
        is_js_data_view_or_rab_gsab_data_view_map(self.object().deref())
    }

    pub unsafe fn is_js_date_map(&self) -> bool { is_js_date_map(self.object().deref()) }

    pub unsafe fn is_js_date_time_format_map(&self) -> bool { is_js_date_time_format_map(self.object().deref()) }

    pub unsafe fn is_js_deferred_module_namespace_map(&self) -> bool {
        is_js_deferred_module_namespace_map(self.object().deref())
    }

    pub unsafe fn is_js_detached_typed_array_map(&self) -> bool {
        is_js_detached_typed_array_map(self.object().deref())
    }

    pub unsafe fn is_js_display_names_map(&self) -> bool { is_js_display_names_map(self.object().deref()) }

    pub unsafe fn is_js_disposable_stack_base_map(&self) -> bool {
        is_js_disposable_stack_base_map(self.object().deref())
    }

    pub unsafe fn is_js_duration_format_map(&self) -> bool { is_js_duration_format_map(self.object().deref()) }

    pub unsafe fn is_js_error_map(&self) -> bool { is_js_error_map_(self.object().deref()) }

    pub unsafe fn is_js_external_object_map(&self) -> bool { is_js_external_object_map(self.object().deref()) }

    pub unsafe fn is_js_finalization_registry_map(&self) -> bool {
        is_js_finalization_registry_map(self.object().deref())
    }

    pub unsafe fn is_js_function_map(&self) -> bool { is_js_function_map(self.object().deref()) }

    pub unsafe fn is_js_function_or_bound_function_or_wrapped_function_map(&self) -> bool {
        is_js_function_or_bound_function_or_wrapped_function_map(self.object().deref())
    }

    pub unsafe fn is_js_function_with_prototype_map(&self) -> bool {
        is_js_function_with_prototype_map(self.object().deref())
    }

    pub unsafe fn is_js_function_without_prototype_map(&self) -> bool {
        is_js_function_without_prototype_map_(self.object().deref())
    }

    pub unsafe fn is_js_generator_object_map(&self) -> bool { is_js_generator_object_map(self.object().deref()) }

    pub unsafe fn is_js_global_object_map(&self) -> bool { is_js_global_object_map_(self.object().deref()) }

    pub unsafe fn is_js_global_proxy_map(&self) -> bool { is_js_global_proxy_map_(self.object().deref()) }

    pub unsafe fn is_js_internal_prototype_base_map(&self) -> bool {
        is_js_internal_prototype_base_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_concat_helper_map(&self) -> bool {
        is_js_iterator_concat_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_drop_helper_map(&self) -> bool {
        is_js_iterator_drop_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_filter_helper_map(&self) -> bool {
        is_js_iterator_filter_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_flat_map_helper_map(&self) -> bool {
        is_js_iterator_flat_map_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_helper_map(&self) -> bool { is_js_iterator_helper_map(self.object().deref()) }

    pub unsafe fn is_js_iterator_helper_simple_map(&self) -> bool {
        is_js_iterator_helper_simple_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_map_helper_map(&self) -> bool { is_js_iterator_map_helper_map(self.object().deref()) }

    pub unsafe fn is_js_iterator_prototype_map(&self) -> bool { is_js_iterator_prototype_map(self.object().deref()) }

    pub unsafe fn is_js_iterator_take_helper_map(&self) -> bool {
        is_js_iterator_take_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_iterator_zip_helper_map(&self) -> bool { is_js_iterator_zip_helper_map(self.object().deref()) }

    pub unsafe fn is_js_iterator_zip_keyed_helper_map(&self) -> bool {
        is_js_iterator_zip_keyed_helper_map(self.object().deref())
    }

    pub unsafe fn is_js_last_dummy_api_object_map(&self) -> bool {
        is_js_last_dummy_api_object_map(self.object().deref())
    }

    pub unsafe fn is_js_list_format_map(&self) -> bool { is_js_list_format_map(self.object().deref()) }

    pub unsafe fn is_js_locale_map(&self) -> bool { is_js_locale_map(self.object().deref()) }

    pub unsafe fn is_js_map_iterator_map(&self) -> bool { is_js_map_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_map_iterator_prototype_map(&self) -> bool {
        is_js_map_iterator_prototype_map(self.object().deref())
    }

    pub unsafe fn is_js_map_key_iterator_map(&self) -> bool { is_js_map_key_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_map_key_value_iterator_map(&self) -> bool {
        is_js_map_key_value_iterator_map(self.object().deref())
    }

    pub unsafe fn is_js_map_map(&self) -> bool { is_js_map_map(self.object().deref()) }

    pub unsafe fn is_js_map_value_iterator_map(&self) -> bool { is_js_map_value_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_message_object_map(&self) -> bool { is_js_message_object_map(self.object().deref()) }

    pub unsafe fn is_js_module_namespace_map(&self) -> bool { is_js_module_namespace_map_(self.object().deref()) }

    pub unsafe fn is_js_number_format_map(&self) -> bool { is_js_number_format_map(self.object().deref()) }

    pub unsafe fn is_js_object_exact_map(&self) -> bool { is_js_object_exact_map(self.object().deref()) }

    pub unsafe fn is_js_object_map(&self) -> bool { is_js_object_map_(self.object().deref()) }

    pub unsafe fn is_js_object_prototype_map(&self) -> bool { is_js_object_prototype_map(self.object().deref()) }

    pub unsafe fn is_js_object_with_embedder_slots_map(&self) -> bool {
        is_js_object_with_embedder_slots_map(self.object().deref())
    }

    pub unsafe fn is_js_plural_rules_map(&self) -> bool { is_js_plural_rules_map(self.object().deref()) }

    pub unsafe fn is_js_primitive_wrapper_map(&self) -> bool { is_js_primitive_wrapper_map(self.object().deref()) }

    pub unsafe fn is_js_promise_constructor_map(&self) -> bool { is_js_promise_constructor_map(self.object().deref()) }

    pub unsafe fn is_js_promise_map(&self) -> bool { is_js_promise_map(self.object().deref()) }

    pub unsafe fn is_js_promise_prototype_map(&self) -> bool { is_js_promise_prototype_map(self.object().deref()) }

    pub unsafe fn is_js_proxy_map(&self) -> bool { is_js_proxy_map_(self.object().deref()) }

    pub unsafe fn is_js_rab_gsab_data_view_map(&self) -> bool { is_js_rab_gsab_data_view_map(self.object().deref()) }

    pub unsafe fn is_js_raw_json_map(&self) -> bool { is_js_raw_json_map(self.object().deref()) }

    pub unsafe fn is_js_receiver_map(&self) -> bool { is_js_receiver_map_(self.object().deref()) }

    pub unsafe fn is_js_regexp_constructor_map(&self) -> bool { is_js_regexp_constructor_map(self.object().deref()) }

    pub unsafe fn is_js_regexp_map(&self) -> bool { is_js_regexp_map(self.object().deref()) }

    pub unsafe fn is_js_regexp_prototype_map(&self) -> bool { is_js_regexp_prototype_map(self.object().deref()) }

    pub unsafe fn is_js_regexp_string_iterator_map(&self) -> bool {
        is_js_regexp_string_iterator_map(self.object().deref())
    }

    pub unsafe fn is_js_relative_time_format_map(&self) -> bool {
        is_js_relative_time_format_map(self.object().deref())
    }

    pub unsafe fn is_js_segment_iterator_map(&self) -> bool { is_js_segment_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_segmenter_map(&self) -> bool { is_js_segmenter_map(self.object().deref()) }

    pub unsafe fn is_js_segments_map(&self) -> bool { is_js_segments_map(self.object().deref()) }

    pub unsafe fn is_js_set_iterator_map(&self) -> bool { is_js_set_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_set_iterator_prototype_map(&self) -> bool {
        is_js_set_iterator_prototype_map(self.object().deref())
    }

    pub unsafe fn is_js_set_key_value_iterator_map(&self) -> bool {
        is_js_set_key_value_iterator_map(self.object().deref())
    }

    pub unsafe fn is_js_set_map(&self) -> bool { is_js_set_map(self.object().deref()) }

    pub unsafe fn is_js_set_prototype_map(&self) -> bool { is_js_set_prototype_map(self.object().deref()) }

    pub unsafe fn is_js_set_value_iterator_map(&self) -> bool { is_js_set_value_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_shadow_realm_map(&self) -> bool { is_js_shadow_realm_map(self.object().deref()) }

    pub unsafe fn is_js_special_api_object_map(&self) -> bool { is_js_special_api_object_map(self.object().deref()) }

    pub unsafe fn is_js_special_object_map(&self) -> bool { is_js_special_object_map(self.object().deref()) }

    pub unsafe fn is_js_string_iterator_map(&self) -> bool { is_js_string_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_string_iterator_prototype_map(&self) -> bool {
        is_js_string_iterator_prototype_map(self.object().deref())
    }

    pub unsafe fn is_js_sync_disposable_stack_map(&self) -> bool {
        is_js_sync_disposable_stack_map(self.object().deref())
    }

    pub unsafe fn is_js_temporal_duration_map(&self) -> bool { is_js_temporal_duration_map(self.object().deref()) }

    pub unsafe fn is_js_temporal_instant_map(&self) -> bool { is_js_temporal_instant_map(self.object().deref()) }

    pub unsafe fn is_js_temporal_plain_date_map(&self) -> bool { is_js_temporal_plain_date_map(self.object().deref()) }

    pub unsafe fn is_js_temporal_plain_date_time_map(&self) -> bool {
        is_js_temporal_plain_date_time_map(self.object().deref())
    }

    pub unsafe fn is_js_temporal_plain_month_day_map(&self) -> bool {
        is_js_temporal_plain_month_day_map(self.object().deref())
    }

    pub unsafe fn is_js_temporal_plain_time_map(&self) -> bool { is_js_temporal_plain_time_map(self.object().deref()) }

    pub unsafe fn is_js_temporal_plain_year_month_map(&self) -> bool {
        is_js_temporal_plain_year_month_map(self.object().deref())
    }

    pub unsafe fn is_js_temporal_zoned_date_time_map(&self) -> bool {
        is_js_temporal_zoned_date_time_map(self.object().deref())
    }

    pub unsafe fn is_js_typed_array_map(&self) -> bool { is_js_typed_array_map_(self.object().deref()) }

    pub unsafe fn is_js_typed_array_prototype_map(&self) -> bool {
        is_js_typed_array_prototype_map(self.object().deref())
    }

    pub unsafe fn is_jsv8_break_iterator_map(&self) -> bool { is_jsv8_break_iterator_map(self.object().deref()) }

    pub unsafe fn is_js_valid_iterator_wrapper_map(&self) -> bool {
        is_js_valid_iterator_wrapper_map(self.object().deref())
    }

    pub unsafe fn is_js_weak_collection_map(&self) -> bool { is_js_weak_collection_map(self.object().deref()) }

    pub unsafe fn is_js_weak_map_map(&self) -> bool { is_js_weak_map_map(self.object().deref()) }

    pub unsafe fn is_js_weak_ref_map(&self) -> bool { is_js_weak_ref_map(self.object().deref()) }

    pub unsafe fn is_js_weak_set_map(&self) -> bool { is_js_weak_set_map(self.object().deref()) }

    pub unsafe fn is_js_wrapped_function_map(&self) -> bool { is_js_wrapped_function_map(self.object().deref()) }

    pub unsafe fn is_load_handler_map(&self) -> bool { is_load_handler_map(self.object().deref()) }

    pub unsafe fn is_map_map(&self) -> bool { is_map_map(self.object().deref()) }

    pub unsafe fn is_maybe_read_only_js_object_map(&self) -> bool {
        is_maybe_read_only_js_object_map_(self.object().deref())
    }

    pub unsafe fn is_mega_dom_handler_map(&self) -> bool { is_mega_dom_handler_map(self.object().deref()) }

    pub unsafe fn is_microtask_map(&self) -> bool { is_microtask_map(self.object().deref()) }

    pub unsafe fn is_module_context_map(&self) -> bool { is_module_context_map(self.object().deref()) }

    pub unsafe fn is_module_map(&self) -> bool { is_module_map(self.object().deref()) }

    pub unsafe fn is_module_request_map(&self) -> bool { is_module_request_map(self.object().deref()) }

    pub unsafe fn is_name_dictionary_map(&self) -> bool { is_name_dictionary_map(self.object().deref()) }

    pub unsafe fn is_name_map(&self) -> bool { is_name_map(self.object().deref()) }

    pub unsafe fn is_name_to_index_hash_table_map(&self) -> bool {
        is_name_to_index_hash_table_map(self.object().deref())
    }

    pub unsafe fn is_native_context_map(&self) -> bool { is_native_context_map(self.object().deref()) }

    pub unsafe fn is_number_dictionary_map(&self) -> bool { is_number_dictionary_map(self.object().deref()) }

    pub unsafe fn is_object_boilerplate_description_map(&self) -> bool {
        is_object_boilerplate_description_map(self.object().deref())
    }

    pub unsafe fn is_object_template_info_map(&self) -> bool { is_object_template_info_map(self.object().deref()) }

    pub unsafe fn is_oddball_map(&self) -> bool { is_oddball_map(self.object().deref()) }

    pub unsafe fn is_on_heap_basic_block_profiler_data_map(&self) -> bool {
        is_on_heap_basic_block_profiler_data_map(self.object().deref())
    }

    pub unsafe fn is_ordered_hash_map_map(&self) -> bool { is_ordered_hash_map_map(self.object().deref()) }

    pub unsafe fn is_ordered_hash_set_map(&self) -> bool { is_ordered_hash_set_map(self.object().deref()) }

    pub unsafe fn is_ordered_name_dictionary_map(&self) -> bool {
        is_ordered_name_dictionary_map(self.object().deref())
    }

    pub unsafe fn is_preparse_data_map(&self) -> bool { is_preparse_data_map(self.object().deref()) }

    pub unsafe fn is_primitive_heap_object_map(&self) -> bool { is_primitive_heap_object_map(self.object().deref()) }

    pub unsafe fn is_promise_capability_map(&self) -> bool { is_promise_capability_map(self.object().deref()) }

    pub unsafe fn is_promise_fulfill_reaction_job_task_map(&self) -> bool {
        is_promise_fulfill_reaction_job_task_map(self.object().deref())
    }

    pub unsafe fn is_promise_reaction_job_task_map(&self) -> bool {
        is_promise_reaction_job_task_map(self.object().deref())
    }

    pub unsafe fn is_promise_reaction_map(&self) -> bool { is_promise_reaction_map(self.object().deref()) }

    pub unsafe fn is_promise_reject_reaction_job_task_map(&self) -> bool {
        is_promise_reject_reaction_job_task_map(self.object().deref())
    }

    pub unsafe fn is_promise_resolve_thenable_job_task_map(&self) -> bool {
        is_promise_resolve_thenable_job_task_map(self.object().deref())
    }

    pub unsafe fn is_property_array_map(&self) -> bool { is_property_array_map(self.object().deref()) }

    pub unsafe fn is_property_cell_map(&self) -> bool { is_property_cell_map(self.object().deref()) }

    pub unsafe fn is_property_descriptor_object_map(&self) -> bool {
        is_property_descriptor_object_map(self.object().deref())
    }

    pub unsafe fn is_property_dictionary_map(&self) -> bool { is_property_dictionary_map(self.object().deref()) }

    pub unsafe fn is_protected_fixed_array_map(&self) -> bool { is_protected_fixed_array_map(self.object().deref()) }

    pub unsafe fn is_protected_weak_fixed_array_map(&self) -> bool {
        is_protected_weak_fixed_array_map(self.object().deref())
    }

    pub unsafe fn is_prototype_info_map(&self) -> bool { is_prototype_info_map(self.object().deref()) }

    pub unsafe fn is_prototype_shared_closure_info_map(&self) -> bool {
        is_prototype_shared_closure_info_map(self.object().deref())
    }

    pub unsafe fn is_regexp_boilerplate_description_map(&self) -> bool {
        is_regexp_boilerplate_description_map(self.object().deref())
    }

    pub unsafe fn is_regexp_data_map(&self) -> bool { is_regexp_data_map(self.object().deref()) }

    pub unsafe fn is_regexp_data_wrapper_map(&self) -> bool { is_regexp_data_wrapper_map(self.object().deref()) }

    pub unsafe fn is_regexp_match_info_map(&self) -> bool { is_regexp_match_info_map(self.object().deref()) }

    pub unsafe fn is_registered_symbol_table_map(&self) -> bool {
        is_registered_symbol_table_map(self.object().deref())
    }

    pub unsafe fn is_scope_info_map(&self) -> bool { is_scope_info_map(self.object().deref()) }

    pub unsafe fn is_script_context_map(&self) -> bool { is_script_context_map(self.object().deref()) }

    pub unsafe fn is_script_context_table_map(&self) -> bool { is_script_context_table_map(self.object().deref()) }

    pub unsafe fn is_script_map(&self) -> bool { is_script_map(self.object().deref()) }

    pub unsafe fn is_script_or_module_map(&self) -> bool { is_script_or_module_map(self.object().deref()) }

    pub unsafe fn is_seq_one_byte_string_map(&self) -> bool { is_seq_one_byte_string_map(self.object().deref()) }

    pub unsafe fn is_seq_string_map(&self) -> bool { is_seq_string_map(self.object().deref()) }

    pub unsafe fn is_seq_two_byte_string_map(&self) -> bool { is_seq_two_byte_string_map(self.object().deref()) }

    pub unsafe fn is_shared_function_info_map(&self) -> bool { is_shared_function_info_map(self.object().deref()) }

    pub unsafe fn is_shared_function_info_wrapper_map(&self) -> bool {
        is_shared_function_info_wrapper_map(self.object().deref())
    }

    pub unsafe fn is_simple_name_dictionary_map(&self) -> bool { is_simple_name_dictionary_map(self.object().deref()) }

    pub unsafe fn is_simple_number_dictionary_map(&self) -> bool {
        is_simple_number_dictionary_map(self.object().deref())
    }

    pub unsafe fn is_sliced_string_map(&self) -> bool { is_sliced_string_map(self.object().deref()) }

    pub unsafe fn is_sloppy_arguments_elements_map(&self) -> bool {
        is_sloppy_arguments_elements_map(self.object().deref())
    }

    pub unsafe fn is_small_ordered_hash_map_map(&self) -> bool { is_small_ordered_hash_map_map(self.object().deref()) }

    pub unsafe fn is_small_ordered_hash_set_map(&self) -> bool { is_small_ordered_hash_set_map(self.object().deref()) }

    pub unsafe fn is_small_ordered_hash_table_map(&self) -> bool {
        is_small_ordered_hash_table_map(self.object().deref())
    }

    pub unsafe fn is_small_ordered_name_dictionary_map(&self) -> bool {
        is_small_ordered_name_dictionary_map(self.object().deref())
    }

    pub unsafe fn is_sort_state_map(&self) -> bool { is_sort_state_map(self.object().deref()) }

    pub unsafe fn is_source_text_module_info_entry_map(&self) -> bool {
        is_source_text_module_info_entry_map(self.object().deref())
    }

    pub unsafe fn is_source_text_module_map(&self) -> bool { is_source_text_module_map(self.object().deref()) }

    pub unsafe fn is_stack_frame_info_map(&self) -> bool { is_stack_frame_info_map(self.object().deref()) }

    pub unsafe fn is_stack_trace_info_map(&self) -> bool { is_stack_trace_info_map(self.object().deref()) }

    pub unsafe fn is_store_handler_map(&self) -> bool { is_store_handler_map(self.object().deref()) }

    pub unsafe fn is_string_map(&self) -> bool { is_string_map_(self.object().deref()) }

    pub unsafe fn is_struct_map(&self) -> bool { is_struct_map(self.object().deref()) }

    pub unsafe fn is_swiss_name_dictionary_map(&self) -> bool { is_swiss_name_dictionary_map(self.object().deref()) }

    pub unsafe fn is_symbol_map(&self) -> bool { is_symbol_map(self.object().deref()) }

    pub unsafe fn is_synthetic_module_map(&self) -> bool { is_synthetic_module_map(self.object().deref()) }

    pub unsafe fn is_template_info_map(&self) -> bool { is_template_info_map(self.object().deref()) }

    pub unsafe fn is_template_info_with_properties_map(&self) -> bool {
        is_template_info_with_properties_map(self.object().deref())
    }

    pub unsafe fn is_template_object_description_map(&self) -> bool {
        is_template_object_description_map(self.object().deref())
    }

    pub unsafe fn is_thin_string_map(&self) -> bool { is_thin_string_map(self.object().deref()) }

    pub unsafe fn is_transition_array_map(&self) -> bool { is_transition_array_map(self.object().deref()) }

    pub unsafe fn is_trusted_byte_array_map(&self) -> bool { is_trusted_byte_array_map(self.object().deref()) }

    pub unsafe fn is_trusted_fixed_array_base_map(&self) -> bool {
        is_trusted_fixed_array_base_map(self.object().deref())
    }

    pub unsafe fn is_trusted_fixed_array_map(&self) -> bool { is_trusted_fixed_array_map(self.object().deref()) }

    pub unsafe fn is_trusted_foreign_map(&self) -> bool { is_trusted_foreign_map(self.object().deref()) }

    pub unsafe fn is_trusted_object_map(&self) -> bool { is_trusted_object_map(self.object().deref()) }

    pub unsafe fn is_trusted_weak_fixed_array_map(&self) -> bool {
        is_trusted_weak_fixed_array_map(self.object().deref())
    }

    pub unsafe fn is_tuple2_map(&self) -> bool { is_tuple2_map(self.object().deref()) }

    pub unsafe fn is_turbofan_bitset_type_map(&self) -> bool { is_turbofan_bitset_type_map(self.object().deref()) }

    pub unsafe fn is_turbofan_heap_constant_type_map(&self) -> bool {
        is_turbofan_heap_constant_type_map(self.object().deref())
    }

    pub unsafe fn is_turbofan_other_number_constant_type_map(&self) -> bool {
        is_turbofan_other_number_constant_type_map(self.object().deref())
    }

    pub unsafe fn is_turbofan_range_type_map(&self) -> bool { is_turbofan_range_type_map(self.object().deref()) }

    pub unsafe fn is_turbofan_type_map(&self) -> bool { is_turbofan_type_map(self.object().deref()) }

    pub unsafe fn is_turbofan_union_type_map(&self) -> bool { is_turbofan_union_type_map(self.object().deref()) }

    pub unsafe fn is_turboshaft_float64_range_type_map(&self) -> bool {
        is_turboshaft_float64_range_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_float64_set_type_map(&self) -> bool {
        is_turboshaft_float64_set_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_float64_type_map(&self) -> bool {
        is_turboshaft_float64_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_type_map(&self) -> bool { is_turboshaft_type_map(self.object().deref()) }

    pub unsafe fn is_turboshaft_word32_range_type_map(&self) -> bool {
        is_turboshaft_word32_range_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_word32_set_type_map(&self) -> bool {
        is_turboshaft_word32_set_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_word32_type_map(&self) -> bool { is_turboshaft_word32_type_map(self.object().deref()) }

    pub unsafe fn is_turboshaft_word64_range_type_map(&self) -> bool {
        is_turboshaft_word64_range_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_word64_set_type_map(&self) -> bool {
        is_turboshaft_word64_set_type_map(self.object().deref())
    }

    pub unsafe fn is_turboshaft_word64_type_map(&self) -> bool { is_turboshaft_word64_type_map(self.object().deref()) }

    pub unsafe fn is_typed_array_constructor_map(&self) -> bool {
        is_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_uint16_typed_array_constructor_map(&self) -> bool {
        is_uint16_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_uint32_typed_array_constructor_map(&self) -> bool {
        is_uint32_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_uint8_clamped_typed_array_constructor_map(&self) -> bool {
        is_uint8_clamped_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_uint8_typed_array_constructor_map(&self) -> bool {
        is_uint8_typed_array_constructor_map(self.object().deref())
    }

    pub unsafe fn is_uncompiled_data_map(&self) -> bool { is_uncompiled_data_map(self.object().deref()) }

    pub unsafe fn is_uncompiled_data_with_preparse_data_and_job_map(&self) -> bool {
        is_uncompiled_data_with_preparse_data_and_job_map(self.object().deref())
    }

    pub unsafe fn is_uncompiled_data_with_preparse_data_map(&self) -> bool {
        is_uncompiled_data_with_preparse_data_map(self.object().deref())
    }

    pub unsafe fn is_uncompiled_data_without_preparse_data_map(&self) -> bool {
        is_uncompiled_data_without_preparse_data_map(self.object().deref())
    }

    pub unsafe fn is_uncompiled_data_without_preparse_data_with_job_map(&self) -> bool {
        is_uncompiled_data_without_preparse_data_with_job_map(self.object().deref())
    }

    pub unsafe fn is_uninitialized_heap_number_map(&self) -> bool {
        is_uninitialized_heap_number_map(self.object().deref())
    }

    pub unsafe fn is_wasm_array_map(&self) -> bool { is_wasm_array_map(self.object().deref()) }

    pub unsafe fn is_wasm_capi_function_data_map(&self) -> bool {
        is_wasm_capi_function_data_map(self.object().deref())
    }

    pub unsafe fn is_wasm_continuation_object_map(&self) -> bool {
        is_wasm_continuation_object_map(self.object().deref())
    }

    pub unsafe fn is_wasm_custom_map_map(&self) -> bool { is_wasm_custom_map_map_(self.object().deref()) }

    pub unsafe fn is_wasm_custom_map_wrapper_map(&self) -> bool {
        is_wasm_custom_map_wrapper_map(self.object().deref())
    }

    pub unsafe fn is_wasm_dispatch_table_for_imports_map(&self) -> bool {
        is_wasm_dispatch_table_for_imports_map(self.object().deref())
    }

    pub unsafe fn is_wasm_dispatch_table_map(&self) -> bool { is_wasm_dispatch_table_map(self.object().deref()) }

    pub unsafe fn is_wasm_exception_package_map(&self) -> bool { is_wasm_exception_package_map(self.object().deref()) }

    pub unsafe fn is_wasm_exception_tag_map(&self) -> bool { is_wasm_exception_tag_map(self.object().deref()) }

    pub unsafe fn is_wasm_exported_function_data_map(&self) -> bool {
        is_wasm_exported_function_data_map(self.object().deref())
    }

    pub unsafe fn is_wasm_fast_api_call_data_map(&self) -> bool {
        is_wasm_fast_api_call_data_map(self.object().deref())
    }

    pub unsafe fn is_wasm_func_ref_map(&self) -> bool { is_wasm_func_ref_map(self.object().deref()) }

    pub unsafe fn is_wasm_function_data_map(&self) -> bool { is_wasm_function_data_map(self.object().deref()) }

    pub unsafe fn is_wasm_global_object_map(&self) -> bool { is_wasm_global_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_import_data_map(&self) -> bool { is_wasm_import_data_map(self.object().deref()) }

    pub unsafe fn is_wasm_instance_object_map(&self) -> bool { is_wasm_instance_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_internal_function_map(&self) -> bool { is_wasm_internal_function_map(self.object().deref()) }

    pub unsafe fn is_wasm_memory_object_map(&self) -> bool { is_wasm_memory_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_module_object_map(&self) -> bool { is_wasm_module_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_object_map(&self) -> bool { is_wasm_object_map_(self.object().deref()) }

    pub unsafe fn is_wasm_resume_data_map(&self) -> bool { is_wasm_resume_data_map(self.object().deref()) }

    pub unsafe fn is_wasm_stack_object_map(&self) -> bool { is_wasm_stack_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_string_view_iter_map(&self) -> bool { is_wasm_string_view_iter_map(self.object().deref()) }

    pub unsafe fn is_wasm_struct_map(&self) -> bool { is_wasm_struct_map(self.object().deref()) }

    pub unsafe fn is_wasm_suspender_object_map(&self) -> bool { is_wasm_suspender_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_suspending_object_map(&self) -> bool { is_wasm_suspending_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_table_object_map(&self) -> bool { is_wasm_table_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_tag_object_map(&self) -> bool { is_wasm_tag_object_map(self.object().deref()) }

    pub unsafe fn is_wasm_trusted_instance_data_map(&self) -> bool {
        is_wasm_trusted_instance_data_map(self.object().deref())
    }

    pub unsafe fn is_wasm_type_info_map(&self) -> bool { is_wasm_type_info_map(self.object().deref()) }

    pub unsafe fn is_wasm_value_object_map(&self) -> bool { is_wasm_value_object_map(self.object().deref()) }

    pub unsafe fn is_weak_array_list_map(&self) -> bool { is_weak_array_list_map(self.object().deref()) }

    pub unsafe fn is_weak_cell_map(&self) -> bool { is_weak_cell_map(self.object().deref()) }

    pub unsafe fn is_weak_fixed_array_map(&self) -> bool { is_weak_fixed_array_map(self.object().deref()) }

    pub unsafe fn is_weak_homomorphic_fixed_array_map(&self) -> bool {
        is_weak_homomorphic_fixed_array_map(self.object().deref())
    }

    pub unsafe fn is_with_context_map(&self) -> bool { is_with_context_map(self.object().deref()) }

    pub unsafe fn is_boolean_map(&self, broker: Ptr<JSHeapBroker>) -> bool {
        eq_object_ref(self.base.base, broker.boolean_map().base.base)
    }

    pub unsafe fn is_null_map(&self, broker: Ptr<JSHeapBroker>) -> bool {
        eq_object_ref(self.base.base, broker.null_map().base.base)
    }

    pub unsafe fn is_undefined_map(&self, broker: Ptr<JSHeapBroker>) -> bool {
        eq_object_ref(self.base.base, broker.undefined_map().base.base)
    }

    pub unsafe fn is_any_wasm_object_map(&self) -> bool { self.is_wasm_object_map() || self.is_wasm_custom_map_map() }

    pub unsafe fn is_string_wrapper_map(&self) -> bool {
        self.is_js_primitive_wrapper_map() && is_string_wrapper_elements_kind(self.elements_kind())
    }

    pub unsafe fn is_one_byte_string_map(&self) -> bool { is_one_byte_string(self.instance_type()) }

    pub unsafe fn is_two_byte_string_map(&self) -> bool { is_two_byte_string(self.instance_type()) }

    pub unsafe fn can_inline_element_access(&self) -> bool {
        if !self.is_js_object_map() {
            return false;
        }
        if self.is_access_check_needed() {
            return false;
        }
        if self.has_indexed_interceptor() {
            return false;
        }
        if self.instance_type() == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
            return false;
        }
        let kind = self.elements_kind();
        if is_fast_elements_kind(kind) {
            return true;
        }
        if is_typed_array_elements_kind(kind)
            && (is64() || !matches!(kind, ElementsKind::BIGINT64_ELEMENTS | ElementsKind::BIGUINT64_ELEMENTS))
        {
            return true;
        }
        if is_rab_gsab_typed_array_elements_kind(kind)
            && !matches!(kind, ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS)
        {
            return true;
        }
        false
    }

    /// Note: Only returns a value if the requested elements kind matches the
    /// current kind, or if the current map is an unmodified JSArray initial map.
    pub unsafe fn as_elements_kind(&self, broker: Ptr<JSHeapBroker>, kind: ElementsKind) -> OptionalMapRef {
        let current_kind = self.elements_kind();
        if kind == current_kind {
            return OptionalMapRef::from_ref_map_ref(*self);
        }
        let maybe_result = Map::try_as_elements_kind(
            broker.isolate(),
            DirectHandle::from_handle(self.object()),
            kind,
            ConcurrencyMode::Concurrent,
        );
        if !maybe_result.base.base.base.base.base.has_value() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_map_ref(
                                        shl::<_, 24>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"MapRef::AsElementsKind \0")),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1424,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return OptionalMapRef::new();
        }
        OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence::<Map, _, _>(broker, *maybe_result.value_mut()))
    }

    pub unsafe fn prototypes_elements_do_not_have_accessors_or_throw(
        &self,
        broker: Ptr<JSHeapBroker>,
        prototype_maps: Ptr<ZoneVector<Self>>,
    ) -> bool {
        rt::dcheck!(!prototype_maps.is_null());
        let mut prototype_map = self.prototype(broker).map(broker);
        while !matches!(prototype_map.oddball_type(broker), OddballType::Null) {
            // For the purposes of depending on prototypes' elements behavior when
            // doing keyed property sets, non-extensible and sealed fast elements are
            // okay because they behave like fast elements for stores into holes on
            // the receiver. In such cases, the value is stored on the receiver's
            // elements and does not trigger any setters and does not throw.
            //
            // Note that frozen elements are _not_ okay because of the "override
            // mistake":
            //
            //   Object.prototype[1] = "x";
            //   Object.freeze(Object.prototype);
            //   ([])[1] = "y"; <-- throws in strict mode, nop in sloppy mode
            if !prototype_map.is_js_object_map()
                || !prototype_map.is_stable()
                || !is_fast_or_nonextensible_or_sealed_elements_kind(prototype_map.elements_kind())
            {
                return false;
            }
            prototype_maps.push_back_copy(prototype_map.p());
            prototype_map = prototype_map.prototype(broker).map(broker);
        }
        true
    }

    pub unsafe fn supports_fast_array_iteration(&self, broker: Ptr<JSHeapBroker>) -> bool {
        supports_fast_array_iteration(broker, *self)
    }

    pub unsafe fn supports_fast_array_resize(&self, broker: Ptr<JSHeapBroker>) -> bool {
        supports_fast_array_resize(broker, *self)
    }
}

pub unsafe fn record_consistent_js_function_view_dependency_if_needed(
    broker: Ptr<JSHeapBroker>,
    ref_: JSFunctionRef,
    data: Ptr<JSFunctionData>,
    used_field: UsedField,
) {
    if !data.has_any_used_field() {
        // Deduplicate dependencies.
        broker.dependencies().depend_on_consistent_js_function_view(ref_);
    }
    data.set_used_field(used_field);
}

impl JSFunctionRef {
    pub unsafe fn feedback_vector(&self, broker: Ptr<JSHeapBroker>) -> OptionalFeedbackVectorRef {
        self.raw_feedback_cell(broker).feedback_vector(broker)
    }

    pub unsafe fn initial_map_instance_size_with_min_slack(&self, broker: Ptr<JSHeapBroker>) -> i32 {
        if self.data.should_access_heap() {
            return self.object().compute_instance_size_with_min_slack(broker.isolate());
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *self,
            self.data().as_js_function(),
            JSFunctionData::INITIAL_MAP_INSTANCE_SIZE_WITH_MIN_SLACK,
        );
        self.data().as_js_function().initial_map_instance_size_with_min_slack()
    }
}

impl MapRef {
    pub unsafe fn oddball_type(&self, broker: Ptr<JSHeapBroker>) -> OddballType {
        if self.instance_type() != instance_types::ODDBALL_TYPE {
            return OddballType::None;
        }
        if self.equals(broker.undefined_map().base.base) {
            return OddballType::Undefined;
        }
        if self.equals(broker.null_map().base.base) {
            return OddballType::Null;
        }
        if self.equals(broker.boolean_map().base.base) {
            return OddballType::Boolean;
        }
        unreachable!()
    }
}

impl FeedbackVectorRef {
    pub unsafe fn get_closure_feedback_cell(&self, broker: Ptr<JSHeapBroker>, index: i32) -> FeedbackCellRef {
        make_ref_assume_memory_fence::<FeedbackCell, _, _>(broker, self.object().closure_feedback_cell(index))
    }

    pub unsafe fn get_closure_feedback_cell_array_ref(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        make_ref_assume_memory_fence::<ClosureFeedbackCellArray, _, _>(
            broker,
            self.object().closure_feedback_cell_array(),
        )
    }
}

impl JSObjectRef {
    pub unsafe fn raw_properties_or_hash(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union(broker, self.object().raw_properties_or_hash(), Flags::<u32, u32, u32>::new())
    }

    /// Usable only for in-object properties. Only use this if the underlying
    /// value can be an uninitialized-sentinel. Otherwise, use the higher-level
    /// GetOwnFastConstantDataProperty/GetOwnFastConstantDoubleProperty.
    pub unsafe fn raw_inobject_property_at(&self, broker: Ptr<JSHeapBroker>, index: FieldIndex) -> OptionalObjectRef {
        check!(index.is_inobject(), c"index.is_inobject()");
        let current_map = self.object().map_with_tag(ACQUIRE_LOAD);
        // If the map changed in some prior GC epoch, our {index} could be
        // outside the valid bounds of the cached map.
        if self.map(broker).object().deref().base.base.ne(current_map.base.base) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_js_object_ref(
                                        shl::<_, 24>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"Map change detected in \0")),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1540,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return OptionalObjectRef::new();
        }
        let maybe_value = self.object().raw_inobject_property_at(current_map, index);
        if !maybe_value.base.has_value() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_js_object_ref(
                                        shl::<_, 35>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"Unable to safely read property in \0")),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1548,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return OptionalObjectRef::new();
        }
        let value = broker.canonical_persistent_handle::<Object, _, Handle<Object>>(*maybe_value.value_mut());
        try_make_ref_handle_object(broker, value, Flags::<u32, u32, u32>::new())
    }
}

impl MapRef {
    pub unsafe fn get_field_index_for(&self, descriptor_index: InternalIndex) -> FieldIndex {
        check_lt!(
            descriptor_index.as_int(),
            self.number_of_own_descriptors(),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        let result = FieldIndex::for_descriptor(self.object().deref(), descriptor_index);
        rt::dcheck!(result.is_inobject());
        result
    }

    pub unsafe fn get_in_object_property_offset(&self, i: i32) -> i32 {
        (self.get_in_object_properties_start_in_words() as i32).wrapping_add(i).wrapping_mul(TAGGED_SIZE)
    }

    pub unsafe fn get_property_details(
        &self,
        broker: Ptr<JSHeapBroker>,
        descriptor_index: InternalIndex,
    ) -> PropertyDetails {
        check_lt!(
            descriptor_index.as_int(),
            self.number_of_own_descriptors(),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        self.instance_descriptors(broker).get_property_details(descriptor_index)
    }

    pub unsafe fn get_property_key(&self, broker: Ptr<JSHeapBroker>, descriptor_index: InternalIndex) -> NameRef {
        check_lt!(
            descriptor_index.as_int(),
            self.number_of_own_descriptors(),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        self.instance_descriptors(broker).get_property_key(broker, descriptor_index)
    }

    pub unsafe fn is_fixed_cow_array_map(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let fixed_cow_array_map = broker.isolate().factory().fixed_cow_array_map();
        self.equals(make_ref_handle::<_, Self>(broker, fixed_cow_array_map).base.base)
    }

    pub unsafe fn is_primitive_map(&self) -> bool {
        self.instance_type() <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
    }

    pub unsafe fn find_field_owner(&self, broker: Ptr<JSHeapBroker>, descriptor_index: InternalIndex) -> Self {
        check_lt!(
            descriptor_index.as_int(),
            self.number_of_own_descriptors(),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        // TODO(solanes, v8:7790): Consider caching the result of the field owner on
        // the descriptor array. It would be useful for same map as well as any
        // other map sharing that descriptor array.
        make_ref_assume_memory_fence::<Map, _, _>(broker, self.object().find_field_owner(descriptor_index))
    }
}

impl StringRef {
    /// With concurrent inlining on, we return std::nullopt due to not being able
    /// to use LookupIterator in a thread-safe way.
    pub unsafe fn get_char_as_string_or_undefined(&self, broker: Ptr<JSHeapBroker>, index: u32) -> OptionalObjectRef {
        let mut maybe_char = <Tagged<String>>::new();
        let result = ConcurrentLookupIterator::try_get_own_char(
            maybe_char.p(),
            broker.isolate(),
            broker.local_isolate(),
            self.object().deref(),
            index as usize,
        );
        if matches!(result, ConcurrentLookupIteratorResult::GaveUp) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 11>(
                                            shl_string_ref(
                                                shl::<_, 42>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(
                                                        b"StringRef::GetCharAsStringOrUndefined on \0",
                                                    )),
                                                ),
                                                *self,
                                            ),
                                            Ptr::new(rt::literal(b" at index \0")),
                                        ),
                                        index,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1608,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return OptionalObjectRef::new();
        }
        rt::dcheck!(matches!(result, ConcurrentLookupIteratorResult::Present));
        OptionalObjectRef::from_ref(try_make_ref::<_, Self>(broker, maybe_char, Flags::<u32, u32, u32>::new()))
    }

    /// With concurrent inlining on, we currently support reading directly
    /// internalized strings, and thin strings (which are pointers to internalized
    /// strings).
    pub unsafe fn supported_string_kind(&self) -> bool {
        self.is_internalized_string() || is_thin_string_heap_object(self.object().deref().base)
    }

    pub unsafe fn is_content_accessible(&self) -> bool {
        !matches!(self.data.kind(), ObjectDataKind::NeverSerializedHeapObject) || self.supported_string_kind()
    }

    pub unsafe fn is_one_byte_representation(&self) -> bool { self.object().is_one_byte_representation() }

    /// When concurrently accessing non-read-only non-supported strings, we return
    /// std::nullopt for these methods.
    /// TODO(leszeks): The broker is only needed here for tracing, maybe we could get
    /// it from a thread local instead.
    pub unsafe fn object_if_content_accessible(&self, broker: Ptr<JSHeapBroker>) -> optional_3<Handle_2<String>> {
        if !self.is_content_accessible() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_string_ref(
                                        shl::<_, 54>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(
                                                b"content for kNeverSerialized unsupported string kind \0",
                                            )),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1635,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            optional_3::<Handle_2<String>>::from_nullopt_t(NULLOPT)
        } else {
            optional_3::from_value(self.object())
        }
    }

    pub unsafe fn length(&self) -> u32 { self.object().length_with_acquire_load_tag(ACQUIRE_LOAD) }

    pub unsafe fn get_first_char(&self, broker: Ptr<JSHeapBroker>) -> optional_2<u16> { self.get_char(broker, 0) }

    pub unsafe fn get_char(&self, broker: Ptr<JSHeapBroker>, index: u32) -> optional_2<u16> {
        if !self.is_content_accessible() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_string_ref(
                                        shl::<_, 55>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(
                                                b"get char for kNeverSerialized unsupported string kind \0",
                                            )),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1653,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_2::from_nullopt_t(NULLOPT);
        }
        if !broker.is_main_thread() {
            optional_2::from_value(self.object().get_with_local_isolate(index, broker.local_isolate()))
        } else {
            // TODO(solanes, v8:7790): Remove this case once the inlining phase is
            // done concurrently all the time.
            optional_2::from_value(self.object().get(index))
        }
    }

    pub unsafe fn to_number(&self, broker: Ptr<JSHeapBroker>) -> optional_2<f64> {
        if !self.is_content_accessible() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_string_ref(
                                        shl::<_, 53>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(
                                                b"number for kNeverSerialized unsupported string kind \0",
                                            )),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1670,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_2::from_nullopt_t(NULLOPT);
        }
        try_string_to_double(broker.local_isolate(), DirectHandle::from_handle(self.object()), 23)
    }

    pub unsafe fn to_int(&self, broker: Ptr<JSHeapBroker>, radix: i32) -> optional_2<f64> {
        if !self.is_content_accessible() {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_string_ref(
                                        shl::<_, 52>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(
                                                b"toInt for kNeverSerialized unsupported string kind \0",
                                            )),
                                        ),
                                        *self,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1680,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_2::from_nullopt_t(NULLOPT);
        }
        try_string_to_int(broker.local_isolate(), DirectHandle::from_handle(self.object()), radix)
    }

    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other strings.
    pub unsafe fn unpack_if_thin(&self, broker: Ptr<JSHeapBroker>) -> Self {
        let obj = self.object();
        if is_thin_string_map(obj.map_with_tag(ACQUIRE_LOAD)) {
            // String::make_thin sets the map with ReleaseStore after storing actual().
            return make_ref_assume_memory_fence::<InternalizedString, _, InternalizedStringRef>(
                broker,
                cast::<ThinString, String, _, Handle_2<ThinString>>(obj).actual(),
            )
            .base;
        }
        *self
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn constants_elements_length(&self) -> u32 {
        *Ptr::to(&mut self.object().constant_elements().ulength()).value_move()
    }
}

impl FixedArrayRef {
    pub unsafe fn try_get(&self, broker: Ptr<JSHeapBroker>, i: u32) -> OptionalObjectRef {
        let value = broker.canonical_persistent_handle::<Object, _, Handle<Object>>(
            self.object().get_with_acquire_load_tag(i, ACQUIRE_LOAD),
        );
        if i >= *Ptr::to(&mut self.object().length_with_tag(ACQUIRE_LOAD)).value_move() {
            // Right-trimming happened.
            check_lt!(i, self.length(), c"i < length()");
            return OptionalObjectRef::new();
        }
        try_make_ref_handle_object(broker, value, Flags::<u32, u32, u32>::new())
    }
}

impl FixedDoubleArrayRef {
    /// Due to 64-bit unaligned reads, only usable for
    /// immutable-after-initialization FixedDoubleArrays protected by
    /// acquire-release semantics (such as boilerplate elements).
    pub unsafe fn get_from_immutable_fixed_double_array(&self, i: i32) -> Float64 {
        const {
            assert!(
                RefTraitsFixedDoubleArray::REF_SERIALIZATION_KIND as i32
                    == RefSerializationKind::NeverSerialized as i32
            )
        };
        check!(self.data.should_access_heap(), c"data_->should_access_heap()");
        Float64::from_bits(self.object().get_representation(i as u32))
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn length(&self) -> SafeHeapObjectSize { self.object().length() }
}

impl BytecodeArrayRef {
    pub unsafe fn source_position_table(&self, broker: Ptr<JSHeapBroker>) -> Handle_2<TrustedByteArray> {
        broker.canonical_persistent_handle::<TrustedByteArray, _, Handle_2<TrustedByteArray>>(
            self.object().source_position_table(),
        )
    }

    /// Exception handler table.
    pub unsafe fn handler_table_address(&self) -> usize { self.object().handler_table().begin().raw() as usize }

    pub unsafe fn handler_table_size(&self) -> u32 {
        *Ptr::to(&mut self.object().handler_table().ulength()).value_move()
    }
}

impl AllocationSiteRef {
    pub unsafe fn nested_site(&self, broker: Ptr<JSHeapBroker>) -> ObjectRef {
        make_ref_assume_memory_fence_2(broker, self.object().nested_site())
    }

    pub unsafe fn is_speculation_disabled(&self) -> bool { self.object().is_speculation_disabled() }

    pub unsafe fn points_to_literal(&self) -> bool { self.object().points_to_literal() }

    pub unsafe fn get_elements_kind(&self) -> ElementsKind { self.object().get_elements_kind() }
}

impl BigIntRef {
    pub unsafe fn as_uint64(&self) -> usize {
        if self.data.should_access_heap() {
            return self.object().as_uint64(Ptr::null());
        }
        self.data().as_bigint().as_uint64()
    }

    pub unsafe fn as_int64(&self, lossless: Ptr<bool>) -> isize {
        if self.data.should_access_heap() {
            return self.object().as_int64(lossless);
        }
        self.data().as_bigint().as_int64(lossless)
    }
}

impl BytecodeArrayRef {
    // NOTE: Concurrent reads of the actual bytecodes as well as the constant pool
    // (both immutable) do not go through BytecodeArrayRef but are performed
    // directly through the handle by BytecodeArrayIterator.

    pub unsafe fn length(&self) -> i32 { self.object().length() }

    pub unsafe fn register_count(&self) -> i32 { self.object().register_count() }

    pub unsafe fn parameter_count(&self) -> u16 { self.object().parameter_count() }

    pub unsafe fn parameter_count_without_receiver(&self) -> u16 { self.object().parameter_count_without_receiver() }

    pub unsafe fn max_arguments(&self) -> u16 { self.object().max_arguments() }

    pub unsafe fn incoming_new_target_or_generator_register(&self) -> Register {
        self.object().incoming_new_target_or_generator_register()
    }
}

impl HeapObjectRef {
    pub unsafe fn map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        if self.data.should_access_heap() {
            return make_ref::<Map, _, _>(broker, cast::<Map, Map, _, Tagged<Map>>(self.object().map()));
        }
        rt::local!(v = MapRef::construct(self.data().as_heap_object().map(), true));
        *v
    }
}

impl HeapNumberRef {
    pub unsafe fn value(&self) -> f64 { self.object().value() }

    pub unsafe fn value_as_bits(&self) -> usize { self.object().value_as_bits() }
}

impl ContextCellRef {
    pub unsafe fn state(&self) -> ContextCellState { self.object().state() }

    pub unsafe fn tagged_value(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union(broker, self.object().tagged_value(), Flags::<u32, u32, u32>::new())
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn bound_target_function(&self, broker: Ptr<JSHeapBroker>) -> JSReceiverRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<JSCallable, _, _>(broker, self.object().bound_target_function())
    }

    pub unsafe fn bound_this(&self, broker: Ptr<JSHeapBroker>) -> ObjectRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence_2(broker, self.object().bound_this())
    }

    pub unsafe fn bound_arguments(&self, broker: Ptr<JSHeapBroker>) -> FixedArrayRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<FixedArray, _, _>(broker, self.object().bound_arguments())
    }
}

impl JSDataViewRef {
    pub unsafe fn byte_length(&self) -> usize {
        // Immutable after initialization.
        self.object().byte_length()
    }
}

impl MapRef {
    pub unsafe fn elements_kind(&self) -> ElementsKind {
        if self.data.should_access_heap() {
            return self.object().elements_kind();
        }
        BitField::<ElementsKind, 2, 6, u8>::decode(self.data().as_map().bit_field2().to_value())
    }

    pub unsafe fn is_dictionary_map(&self) -> bool { self.object().is_dictionary_map() }

    pub unsafe fn is_deprecated(&self) -> bool { self.object().is_deprecated() }

    pub unsafe fn number_of_own_descriptors(&self) -> i32 { self.object().number_of_own_descriptors() }

    pub unsafe fn is_migration_target(&self) -> bool { self.object().is_migration_target() }

    pub unsafe fn is_prototype_map(&self) -> bool { self.object().is_prototype_map() }

    pub unsafe fn is_extensible(&self) -> bool {
        if self.data.should_access_heap() {
            return self.object().is_extensible();
        }
        <BitField<bool, 27, 1>>::decode::<{ <BitField<bool, 27, 1>>::MASK_BOOL }>(
            self.data().as_map().bit_field3().to_value(),
        )
    }

    pub unsafe fn construction_counter(&self) -> i32 {
        if self.data.should_access_heap() {
            return self.object().construction_counter();
        }
        <BitField<i32, 29, 3>>::decode::<{ BIT_FIELD_MASK_29 }, { BIT_FIELD_SHIFT_29 }>(
            self.data().as_map().bit_field3().to_value(),
        )
    }

    pub unsafe fn is_access_check_needed(&self) -> bool { self.object().is_access_check_needed() }

    pub unsafe fn is_callable(&self) -> bool { self.object().is_callable() }

    pub unsafe fn has_indexed_interceptor(&self) -> bool { self.object().has_indexed_interceptor() }

    pub unsafe fn has_named_interceptor(&self) -> bool { self.object().has_named_interceptor() }

    pub unsafe fn is_constructor(&self) -> bool { self.object().is_constructor() }

    pub unsafe fn is_undetectable(&self) -> bool { self.object().is_undetectable() }

    pub unsafe fn instance_size(&self) -> i32 {
        if self.data.should_access_heap() {
            return self.object().instance_size();
        }
        self.data().as_map().instance_size()
    }

    pub unsafe fn next_free_field_storage_location(&self) -> FieldStorageLocation {
        self.object().next_free_field_storage_location()
    }

    pub unsafe fn unused_property_fields(&self) -> i32 {
        if self.data.should_access_heap() {
            return self.object().unused_property_fields();
        }
        self.data().as_map().unused_property_fields()
    }

    pub unsafe fn instance_type(&self) -> InstanceType { self.object().instance_type() }

    pub unsafe fn is_abandoned_prototype_map(&self) -> bool {
        if self.data.should_access_heap() {
            return self.object().is_abandoned_prototype_map();
        }
        self.data().as_map().is_abandoned_prototype_map()
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn boilerplate_properties_count(&self) -> i32 { self.object().boilerplate_properties_count() }
}

impl PropertyCellRef {
    pub unsafe fn value(&self, broker: Ptr<JSHeapBroker>) -> ObjectRef {
        if self.data.should_access_heap() {
            return make_ref_object(broker, cast::<Object, Object, _, _>(self.object().value()));
        }
        ObjectRef::new(self.data().as_property_cell().value())
    }

    pub unsafe fn property_details(&self) -> PropertyDetails {
        if self.data.should_access_heap() {
            return self.object().property_details();
        }
        self.data().as_property_cell().property_details()
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn data(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence(
            broker,
            cast::<HeapObject, RegExpData, _, TaggedHeapObject>(
                self.object().data(IsolateForSandbox::from_isolate(broker.isolate())),
            ),
        )
    }

    pub unsafe fn flags(&self) -> i32 { self.object().flags() }
}

impl FunctionTemplateInfoRef {
    /// Function pointer and a data value that should be passed to the callback.
    /// The |callback_data| must be read before the |callback|.
    pub unsafe fn callback(&self, broker: Ptr<JSHeapBroker>) -> usize {
        self.object().callback(IsolateForSandbox::from_isolate(broker.isolate()))
    }

    pub unsafe fn callback_data(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        let data = make_ref_assume_memory_fence_2(broker, self.object().callback_data(ACQUIRE_LOAD));
        if data.is_the_hole() {
            return OptionalObjectRef::new();
        }
        OptionalObjectRef::from_ref_object_ref(data)
    }

    pub unsafe fn is_signature_undefined(&self, broker: Ptr<JSHeapBroker>) -> bool {
        is_undefined(self.object().signature().base)
    }

    pub unsafe fn accept_any_receiver(&self) -> bool { self.object().accept_any_receiver() }

    pub unsafe fn allowed_receiver_instance_type_range_start(&self) -> i16 {
        self.object().allowed_receiver_instance_type_range_start() as i16
    }

    pub unsafe fn allowed_receiver_instance_type_range_end(&self) -> i16 {
        self.object().allowed_receiver_instance_type_range_end() as i16
    }

    pub unsafe fn lookup_holder_of_expected_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        receiver_map: MapRef,
    ) -> HolderLookupResult {
        let not_found =
            HolderLookupResult::new(HolderLookup::HolderNotFound, OptionalJSObjectRef::from_nullopt_t(NULLOPT));
        if !receiver_map.is_js_object_map()
            || (receiver_map.is_access_check_needed() && !self.object().accept_any_receiver())
        {
            return not_found;
        }
        let signature = self.object().signature().base;
        if is_undefined(signature) {
            return HolderLookupResult::new(
                HolderLookup::HolderIsReceiver,
                OptionalJSObjectRef::from_nullopt_t(NULLOPT),
            );
        }
        let expected_receiver_type = <DirectHandle<FunctionTemplateInfo>>::from_handle(
            broker.canonical_persistent_handle::<FunctionTemplateInfo, _, Handle_2<FunctionTemplateInfo>>(cast::<
                FunctionTemplateInfo,
                HeapObject,
                _,
                Tagged<FunctionTemplateInfo>,
            >(
                signature
            )),
        );
        if expected_receiver_type.is_template_for_map(receiver_map.object().deref()) {
            return HolderLookupResult::new(
                HolderLookup::HolderIsReceiver,
                OptionalJSObjectRef::from_nullopt_t(NULLOPT),
            );
        }
        if !receiver_map.is_js_global_proxy_map() {
            return not_found;
        }
        let prototype = receiver_map.prototype(broker);
        if prototype.is_null() {
            return not_found;
        }
        if !expected_receiver_type.is_template_for_map(prototype.object().map()) {
            return not_found;
        }
        check!(prototype.is_js_object(), c"prototype.IsJSObject()");
        HolderLookupResult::new(
            HolderLookup::HolderFound,
            OptionalJSObjectRef::from_ref_js_object_ref(prototype.as_js_object()),
        )
    }
}

impl ScopeInfoRef {
    pub unsafe fn context_length(&self) -> i32 { self.object().context_length() }

    pub unsafe fn context_header_length(&self) -> i32 { self.object().context_header_length() }

    pub unsafe fn function_context_slot_index(&self) -> i32 { self.object().function_context_slot_index() }

    pub unsafe fn context_local_maybe_assigned_flag(&self, var: i32) -> MaybeAssignedFlag {
        self.object().context_local_maybe_assigned_flag(var)
    }

    pub unsafe fn context_local_mode(&self, var: i32) -> VariableMode { self.object().context_local_mode(var) }

    pub unsafe fn has_context_extension_slot(&self) -> bool { self.object().has_context_extension_slot() }

    pub unsafe fn some_context_has_extension(&self) -> bool { self.object().some_context_has_extension() }

    pub unsafe fn has_outer_scope_info(&self) -> bool { self.object().has_outer_scope_info() }

    pub unsafe fn has_context(&self) -> bool { self.object().has_context() }

    pub unsafe fn has_context_cells(&self) -> bool { self.object().has_context_cells() }

    pub unsafe fn class_scope_has_private_brand(&self) -> bool { self.object().class_scope_has_private_brand() }

    pub unsafe fn sloppy_eval_can_extend_vars(&self) -> bool { self.object().sloppy_eval_can_extend_vars() }

    pub unsafe fn has_allocated_receiver(&self) -> bool { self.object().has_allocated_receiver() }

    pub unsafe fn scope_type(&self) -> ScopeType { self.object().scope_type() }

    pub unsafe fn function_kind(&self) -> FunctionKind { self.object().function_kind() }

    pub unsafe fn receiver_context_slot_index(&self) -> i32 { self.object().receiver_context_slot_index() }

    pub unsafe fn outer_scope_info(&self, broker: Ptr<JSHeapBroker>) -> Self {
        make_ref_assume_memory_fence::<ScopeInfo, _, _>(broker, self.object().outer_scope_info_2())
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn builtin_id(&self) -> Builtin { self.object().builtin_id() }

    pub unsafe fn get_bytecode_array(&self, broker: Ptr<JSHeapBroker>) -> BytecodeArrayRef {
        check!(self.has_bytecode_array(), c"HasBytecodeArray()");
        let bytecode_array: Tagged<BytecodeArray> = if !broker.is_main_thread() {
            self.object().get_bytecode_array_local_isolate(broker.local_isolate())
        } else {
            self.object().get_bytecode_array_isolate(broker.isolate())
        };
        make_ref_assume_memory_fence::<BytecodeArray, _, _>(broker, bytecode_array)
    }

    pub unsafe fn is_toplevel(&self) -> bool {
        self.object().function_literal_id(RELAXED_LOAD) == FUNCTION_LITERAL_ID_TOP_LEVEL
    }

    pub unsafe fn has_builtin_id(&self) -> bool { self.object().has_builtin_id() }

    pub unsafe fn has_bytecode_array(&self) -> bool { self.object().has_bytecode_array() }

    pub unsafe fn is_user_java_script(&self) -> bool { self.object().is_user_java_script() }

    pub unsafe fn start_position(&self) -> i32 { self.object().start_position() }

    pub unsafe fn construct_as_builtin(&self) -> bool { self.object().construct_as_builtin() }

    pub unsafe fn function_map_index(&self) -> i32 { self.object().function_map_index() }

    pub unsafe fn has_duplicate_parameters(&self) -> bool { self.object().has_duplicate_parameters() }

    pub unsafe fn has_simple_parameters(&self) -> bool { self.object().has_simple_parameters() }

    pub unsafe fn is_compiled(&self) -> bool { self.object().is_compiled() }

    pub unsafe fn kind(&self) -> FunctionKind { self.object().kind() }

    pub unsafe fn language_mode(&self) -> LanguageMode { self.object().language_mode() }

    pub unsafe fn native(&self) -> bool { self.object().native() }

    pub unsafe fn requires_instance_members_initializer(&self) -> bool {
        self.object().requires_instance_members_initializer()
    }

    pub unsafe fn is_eager_inlining_disabled(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if !V8_FLAGS.allow_natives_syntax.to_value() {
            return false;
        }
        ManualOptimizationTable::is_marked_for_disabled_eager_inlining(
            broker.local_isolate_or_isolate(),
            self.object().deref(),
        )
    }

    pub unsafe fn has_break_info(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if broker.is_main_thread() {
            self.object().has_break_info(broker.isolate())
        } else {
            let local_isolate = broker.local_isolate();
            rt::object!(
                mutex_guard =
                    MutexGuardIfOffThread::construct(local_isolate.shared_function_info_access(), local_isolate)
            );
            self.object().has_break_info(local_isolate.get_main_thread_isolate_unsafe())
        }
    }

    pub unsafe fn get_inlineability(
        &self,
        code_kind: CodeKind,
        broker: Ptr<JSHeapBroker>,
    ) -> SharedFunctionInfoInlineability {
        if broker.is_main_thread() {
            self.object().get_inlineability_isolate(code_kind, broker.isolate())
        } else {
            self.object().get_inlineability_local_isolate(code_kind, broker.local_isolate())
        }
    }
}

impl FeedbackCellRef {
    // DCHECK(data->should_access_heap());
    pub unsafe fn value(&self, broker: Ptr<JSHeapBroker>) -> ObjectRef {
        make_ref_assume_memory_fence_2::<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>, _>(
            broker,
            self.object().value_with_acquire_load_tag(ACQUIRE_LOAD),
        )
    }
}

impl MapRef {
    pub unsafe fn get_strong_value(
        &self,
        broker: Ptr<JSHeapBroker>,
        descriptor_index: InternalIndex,
    ) -> OptionalObjectRef {
        check_lt!(
            descriptor_index.as_int(),
            self.number_of_own_descriptors(),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        self.instance_descriptors(broker).get_strong_value(broker, descriptor_index)
    }

    /// Concerning the underlying instance_descriptors:
    pub unsafe fn instance_descriptors(&self, broker: Ptr<JSHeapBroker>) -> DescriptorArrayRef {
        make_ref_assume_memory_fence::<DescriptorArray, _, _>(
            broker,
            self.object().instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD),
        )
    }

    pub unsafe fn prototype(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        make_ref_assume_memory_fence(
            broker,
            cast::<HeapObject, JSPrototype, _, TaggedHeapObject>(self.object().prototype()),
        )
    }

    pub unsafe fn find_root_map(&self, broker: Ptr<JSHeapBroker>) -> Self {
        // TODO(solanes, v8:7790): Consider caching the result of the root map.
        make_ref_assume_memory_fence::<Map, _, _>(broker, self.object().find_root_map())
    }

    pub unsafe fn get_constructor(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        // Keep in sync with Map::get_constructor.
        let mut current = self.base;
        loop {
            // Follow any back pointers.
            let maybe_ctor = try_make_ref_object(
                broker,
                current.as_map().object().constructor_or_back_pointer_with_relaxed_load_tag(RELAXED_LOAD),
                Flags::<u32, u32, u32>::new(),
            );
            if !maybe_ctor.has_value() {
                return OptionalObjectRef::new();
            }
            current = Ptr::to(&mut maybe_ctor.arrow_object_ref()).arrow().as_heap_object();
            if !current.is_map() {
                break;
            }
        }
        if current.is_tuple2() {
            // Get constructor from the {constructor, non-instance_prototype} tuple.
            return current.as_tuple2().value1(broker);
        }
        OptionalObjectRef::from_ref_heap_object_ref(current)
    }

    pub unsafe fn native_context(&self, broker: Ptr<JSHeapBroker>) -> NativeContextRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<NativeContext, _, _>(broker, self.object().native_context())
    }

    pub unsafe fn belongs_to_same_native_context_as(&self, broker: Ptr<JSHeapBroker>, context: ContextRef) -> bool {
        let this_meta_map = self.map(broker);
        let context_meta_map = context.map(broker).map(broker);
        this_meta_map.equals(context_meta_map.base.base)
    }

    pub unsafe fn get_back_pointer(&self, broker: Ptr<JSHeapBroker>) -> OptionalHeapObjectRef {
        // Keep in sync with Map::GetBackpointer.
        let maybe_bptr = try_make_ref_object(
            broker,
            self.object().constructor_or_back_pointer_with_relaxed_load_tag(RELAXED_LOAD),
            Flags::<u32, u32, u32>::new(),
        );
        if !maybe_bptr.has_value() {
            return OptionalHeapObjectRef::new();
        }
        if Ptr::to(&mut maybe_bptr.arrow_object_ref()).arrow().is_map() {
            return OptionalHeapObjectRef::from_ref_map_ref(
                Ptr::to(&mut maybe_bptr.arrow_object_ref()).arrow().as_map(),
            );
        }
        OptionalHeapObjectRef::from_ref_heap_object_ref(broker.undefined_value())
    }
}

impl JSTypedArrayRef {
    pub unsafe fn is_on_heap(&self) -> bool {
        // Underlying field written 1. during initialization or 2. with release-store.
        self.object().is_on_heap_with_tag(ACQUIRE_LOAD)
    }

    pub unsafe fn length(&self, broker: Ptr<JSHeapBroker>) -> usize {
        if self.map(broker).instance_type() == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
            return 0;
        }
        rt::div(self.byte_length(), elements_kind_to_byte_size(self.elements_kind(broker)) as usize)
    }

    pub unsafe fn byte_length(&self) -> usize {
        if self.object().buffer().was_detached_with_acquire_load_tag(ACQUIRE_LOAD) {
            return 0;
        }
        self.data().as_js_typed_array().byte_length()
    }

    pub unsafe fn elements_kind(&self, broker: Ptr<JSHeapBroker>) -> ElementsKind {
        // Immutable after initialization.
        self.map(broker).elements_kind()
    }

    pub unsafe fn buffer(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        check!(!self.is_on_heap(), c"!is_on_heap()");
        // Immutable after initialization.
        make_ref(broker, self.object().buffer().base)
    }

    pub unsafe fn data_ptr(&self) -> Ptr<rt::c_void> {
        check!(!self.is_on_heap(), c"!is_on_heap()");
        // Underlying field written 1. during initialization or 2. protected by the
        // is_on_heap release/acquire semantics (external_pointer store happens-before
        // base_pointer store, and this external_pointer load happens-after
        // base_pointer load).
        self.object().data_ptr()
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn is_string_wrapper(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let elements_kind = self.map(broker).elements_kind();
        matches!(elements_kind, ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
    }
}

impl MapRef {
    pub unsafe fn is_inobject_slack_tracking_in_progress(&self) -> bool {
        self.construction_counter() != Map::NO_SLACK_TRACKING
    }

    pub unsafe fn constructor_function_index(&self) -> i32 {
        if self.data.should_access_heap() {
            return self.object().get_constructor_function_index();
        }
        self.data().as_map().get_constructor_function_index()
    }

    pub unsafe fn is_stable(&self) -> bool {
        if self.data.should_access_heap() {
            return self.object().is_stable();
        }
        !self.data().as_map().bit_field3().is_unstable()
    }

    pub unsafe fn can_be_deprecated(&self) -> bool { self.object().can_be_deprecated() }

    pub unsafe fn can_transition(&self) -> bool {
        let type_ = self.instance_type();
        is_js_object(type_) && !is_maybe_read_only_js_object(type_)
    }

    pub unsafe fn get_in_object_properties_start_in_words(&self) -> u8 {
        if self.data.should_access_heap() {
            return self.object().get_in_object_properties_start_in_words();
        }
        self.data().as_map().get_in_object_properties_start_in_words()
    }

    pub unsafe fn get_in_object_properties(&self) -> i32 {
        if self.data.should_access_heap() {
            return self.object().get_in_object_properties();
        }
        self.data().as_map().in_object_properties()
    }
}

impl StringRef {
    pub unsafe fn is_external_string(&self) -> bool { is_external_string_heap_object(self.object().deref().base) }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn c_functions_with_signatures(
        &self,
        ret: Ptr<ZoneVector<CFunctionInfoWithDetails>>,
        broker: Ptr<JSHeapBroker>,
    ) {
        get_c_functions_with_signatures(
            ret,
            cast::<FixedArray, FixedArray, _, _>(self.object().get_c_function_overloads()),
            broker.isolate(),
            broker.zone(),
        );
    }
}

impl StringRef {
    pub unsafe fn is_seq_string(&self) -> bool { is_seq_string_heap_object(self.object().deref().base) }
}

impl ContextRef {
    pub unsafe fn scope_info(&self, broker: Ptr<JSHeapBroker>) -> ScopeInfoRef {
        // The scope_info is immutable after initialization.
        make_ref_assume_memory_fence::<ScopeInfo, _, _>(broker, self.object().scope_info())
    }
}

impl NativeContextRef {
    pub unsafe fn get_function_map_from_index(&self, broker: Ptr<JSHeapBroker>, index: i32) -> MapRef {
        rt::dcheck!(index >= Context::FIRST_FUNCTION_MAP_INDEX);
        // DCHECK_LE(index, Context::LAST_FUNCTION_MAP_INDEX);
        check_lt!(index, self.object().length(), c"index < object()->length()");
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Object, _, Tagged<Map>>(
                self.object().get_no_cell_with_tag::<AcquireLoadTag>(index, ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn get_initial_js_array_map(&self, broker: Ptr<JSHeapBroker>, kind: ElementsKind) -> MapRef {
        match kind {
            ElementsKind::PACKED_SMI_ELEMENTS => self.js_array_packed_smi_elements_map(broker),
            ElementsKind::HOLEY_SMI_ELEMENTS => self.js_array_holey_smi_elements_map(broker),
            ElementsKind::PACKED_DOUBLE_ELEMENTS => self.js_array_packed_double_elements_map(broker),
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => self.js_array_holey_double_elements_map(broker),
            ElementsKind::PACKED_ELEMENTS => self.js_array_packed_elements_map(broker),
            ElementsKind::HOLEY_ELEMENTS => self.js_array_holey_elements_map(broker),
            _ => unreachable!(),
        }
    }

    pub unsafe fn get_collection_iterator_map(
        &self,
        broker: Ptr<JSHeapBroker>,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> MapRef {
        match collection_kind {
            CollectionKind::Set => match iteration_kind {
                IterationKind::Keys => unreachable!(),
                IterationKind::Values => self.set_value_iterator_map(broker),
                IterationKind::Entries => self.set_key_value_iterator_map(broker),
            },
            CollectionKind::Map => match iteration_kind {
                IterationKind::Keys => self.map_key_iterator_map(broker),
                IterationKind::Values => self.map_value_iterator_map(broker),
                IterationKind::Entries => self.map_key_value_iterator_map(broker),
            },
        }
    }

    pub unsafe fn array_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().array_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn async_function_object_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().async_function_object_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn bigint_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().bigint_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn block_context_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().block_context_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn boolean_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                self.object().boolean_function_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn bound_function_with_constructor_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().bound_function_with_constructor_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn bound_function_without_constructor_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(
                self.object().bound_function_without_constructor_map_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn catch_context_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().catch_context_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn eval_context_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().eval_context_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn fast_aliased_arguments_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().fast_aliased_arguments_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn function_context_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().function_context_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn function_prototype_apply(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                self.object().function_prototype_apply_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn global_object(&self, broker: Ptr<JSHeapBroker>) -> JSGlobalObjectRef {
        make_ref_assume_memory_fence::<JSGlobalObject, _, _>(
            broker,
            cast::<JSGlobalObject, JSGlobalObject, _, Tagged<JSGlobalObject>>(
                self.object().global_object_with_acquire_load_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn global_proxy_object(&self, broker: Ptr<JSHeapBroker>) -> JSGlobalProxyRef {
        make_ref_assume_memory_fence::<JSGlobalProxy, _, _>(
            broker,
            cast::<JSGlobalProxy, JSGlobalProxy, _, Tagged<JSGlobalProxy>>(
                self.object().global_proxy_object_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn initial_array_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().initial_array_iterator_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn initial_array_prototype(&self, broker: Ptr<JSHeapBroker>) -> JSObjectRef {
        make_ref_assume_memory_fence::<JSObject, _, _>(
            broker,
            cast::<JSObject, JSObject, _, Tagged<JSObject>>(
                self.object().initial_array_prototype_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn initial_object_prototype(&self, broker: Ptr<JSHeapBroker>) -> JSObjectRef {
        make_ref_assume_memory_fence::<JSObject, _, _>(
            broker,
            cast::<JSObject, JSObject, _, Tagged<JSObject>>(
                self.object().initial_object_prototype_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn initial_string_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().initial_string_iterator_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn iterator_result_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().iterator_result_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_holey_double_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_holey_double_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_holey_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_holey_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_holey_smi_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_holey_smi_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_packed_double_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_packed_double_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_packed_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_packed_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn js_array_packed_smi_elements_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().js_array_packed_smi_elements_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn map_key_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().map_key_iterator_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn map_key_value_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().map_key_value_iterator_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn map_value_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().map_value_iterator_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn meta_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().meta_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn number_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().number_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn object_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().object_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn promise_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                self.object().promise_function_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn promise_prototype(&self, broker: Ptr<JSHeapBroker>) -> JSObjectRef {
        make_ref_assume_memory_fence::<JSObject, _, _>(
            broker,
            cast::<JSObject, JSObject, _, Tagged<JSObject>>(self.object().promise_prototype(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn promise_then(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().promise_then_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn regexp_exec_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                self.object().regexp_exec_function_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn regexp_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().regexp_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn script_context_table(&self, broker: Ptr<JSHeapBroker>) -> ScriptContextTableRef {
        make_ref_assume_memory_fence::<ScriptContextTable, _, _>(
            broker,
            cast::<ScriptContextTable, ScriptContextTable, _, Tagged<ScriptContextTable>>(
                self.object().script_context_table_with_tag(ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn set_key_value_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().set_key_value_iterator_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn set_value_iterator_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().set_value_iterator_map(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn sloppy_arguments_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().sloppy_arguments_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn slow_object_with_null_prototype_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().slow_object_with_null_prototype_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn strict_arguments_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().strict_arguments_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn string_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().string_function_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn symbol_function(&self, broker: Ptr<JSHeapBroker>) -> JSFunctionRef {
        make_ref_assume_memory_fence::<JSFunction, _, _>(
            broker,
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(self.object().symbol_function(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn with_context_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        make_ref_assume_memory_fence::<Map, _, _>(
            broker,
            cast::<Map, Map, _, Tagged<Map>>(self.object().with_context_map_with_tag(ACQUIRE_LOAD)),
        )
    }

    pub unsafe fn get_constructor_function(&self, broker: Ptr<JSHeapBroker>, map: MapRef) -> OptionalJSFunctionRef {
        check!(map.is_primitive_map(), c"map.IsPrimitiveMap()");
        let index = map.constructor_function_index();
        if index == Map::NO_CONSTRUCTOR_FUNCTION_INDEX {
            return OptionalJSFunctionRef::from_nullopt_t(NULLOPT);
        }
        match ContextField::try_from_raw(index as u32) {
            Some(ContextField::BIGINT_FUNCTION_INDEX) => {
                OptionalJSFunctionRef::from_ref_js_function_ref(self.bigint_function(broker))
            }
            Some(ContextField::BOOLEAN_FUNCTION_INDEX) => {
                OptionalJSFunctionRef::from_ref_js_function_ref(self.boolean_function(broker))
            }
            Some(ContextField::NUMBER_FUNCTION_INDEX) => {
                OptionalJSFunctionRef::from_ref_js_function_ref(self.number_function(broker))
            }
            Some(ContextField::STRING_FUNCTION_INDEX) => {
                OptionalJSFunctionRef::from_ref_js_function_ref(self.string_function(broker))
            }
            Some(ContextField::SYMBOL_FUNCTION_INDEX) => {
                OptionalJSFunctionRef::from_ref_js_function_ref(self.symbol_function(broker))
            }
            _ => unreachable!(),
        }
    }
}

impl ObjectRef {
    pub unsafe fn is_null(&self) -> bool { is_null_object(self.object().deref_object()) }

    pub unsafe fn is_undefined(&self) -> bool { is_undefined_object(self.object().deref_object()) }

    pub unsafe fn is_any_hole(&self) -> bool { is_any_hole(self.object().deref_object()) }

    pub unsafe fn is_the_hole(&self) -> bool { is_the_hole_object(self.object().deref_object()) }

    pub unsafe fn is_tdz_hole(&self) -> bool { is_tdz_hole_object(self.object().deref_object()) }

    pub unsafe fn is_property_cell_hole(&self) -> bool { is_property_cell_hole_object(self.object().deref_object()) }

    pub unsafe fn is_hash_table_hole(&self) -> bool { is_hash_table_hole_object(self.object().deref_object()) }

    pub unsafe fn hole_type(&self) -> HoleType {
        if !is_any_hole(self.object().deref_object()) {
            return HoleType::None;
        }
        if is_the_hole_object(self.object().deref_object()) {
            return HoleType::TheHole;
        }
        if is_property_cell_hole_object(self.object().deref_object()) {
            return HoleType::PropertyCellHole;
        }
        if is_hash_table_hole_object(self.object().deref_object()) {
            return HoleType::HashTableHole;
        }
        if is_promise_hole_object(self.object().deref_object()) {
            return HoleType::PromiseHole;
        }
        if is_tdz_hole_object(self.object().deref_object()) {
            return HoleType::TdzHole;
        }
        if is_exception_hole_object(self.object().deref_object()) {
            return HoleType::ExceptionHole;
        }
        if is_termination_exception_object(self.object().deref_object()) {
            return HoleType::TerminationException;
        }
        if is_uninitialized_hole_object(self.object().deref_object()) {
            return HoleType::UninitializedHole;
        }
        if is_arguments_marker_object(self.object().deref_object()) {
            return HoleType::ArgumentsMarker;
        }
        if is_optimized_out_object(self.object().deref_object()) {
            return HoleType::OptimizedOut;
        }
        if is_stale_register_object(self.object().deref_object()) {
            return HoleType::StaleRegister;
        }
        if is_self_reference_marker_object(self.object().deref_object()) {
            return HoleType::SelfReferenceMarker;
        }
        if is_basic_block_counters_marker_object(self.object().deref_object()) {
            return HoleType::BasicBlockCountersMarker;
        }
        HoleType::None
    }

    pub unsafe fn is_null_or_undefined(&self) -> bool { self.is_null() || self.is_undefined() }

    pub unsafe fn is_undefined_context_cell(&self) -> bool { is_undefined_context_cell(self.object().deref_object()) }

    pub unsafe fn try_get_boolean_value(&self, broker: Ptr<JSHeapBroker>) -> optional_2<bool> {
        if self.data.should_access_heap() {
            return optional_2::from_value(Object::boolean_value(self.object().deref_object(), broker.isolate()));
        }
        if self.is_smi() {
            return optional_2::from_value(self.as_smi() != 0);
        }
        self.data().as_heap_object().try_get_boolean_value(broker)
    }

    pub unsafe fn oddball_to_number(&self, broker: Ptr<JSHeapBroker>) -> Maybe<f64> {
        let type_ = self.as_heap_object().map(broker).oddball_type(broker);
        match type_ {
            OddballType::Boolean => {
                let true_ref = broker.true_value().base;
                if self.equals(true_ref) { just::<f64>(1.0) } else { just::<f64>(0.0) }
            }
            OddballType::Undefined => just::<f64>(f64::NAN),
            OddballType::Null => just::<f64>(0.0),
            _ => nothing::<f64>(),
        }
    }

    pub unsafe fn should_access_heap(&self) -> bool { self.data().should_access_heap() }

    pub unsafe fn is_read_only(&self) -> bool {
        matches!(self.data().kind(), ObjectDataKind::UnserializedReadOnlyHeapObject)
    }
}

impl JSProxyRef {
    /// TODO(leszeks): Could/should these use the BIMODAL_ACCESSORS macro?
    pub unsafe fn get_target(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union_2(broker, self.object().target(), Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn get_handler(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union_2(broker, self.object().handler(), Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn is_revocable(&self) -> bool { self.object().is_revocable() }
}

impl JSObjectRef {
    /// Return the element at key {index} if {index} is known to be an own data
    /// property of the object that is non-writable and non-configurable. If
    /// {dependencies} is non-null, a dependency will be taken to protect
    /// against inconsistency due to weak memory concurrency.
    pub unsafe fn get_own_constant_element(
        &self,
        broker: Ptr<JSHeapBroker>,
        elements_ref: FixedArrayBaseRef,
        index: u32,
        dependencies: Ptr<CompilationDependencies>,
    ) -> OptionalObjectRef {
        let maybe_element = self.get_own_constant_element_from_heap(
            broker,
            elements_ref.object().deref(),
            self.map(broker).elements_kind(),
            index,
        );
        if !maybe_element.base.has_value() {
            return OptionalObjectRef::new();
        }
        let result = try_make_ref_object(broker, *maybe_element.value_mut(), Flags::<u32, u32, u32>::new());
        if result.has_value() {
            dependencies.depend_on_own_constant_element(*self, index, result.deref_object_ref());
        }
        result
    }

    /// The direct-read implementation of the above, extracted into a helper since
    /// it's also called from compilation-dependency validation. This helper is
    /// guaranteed to not create new Ref instances.
    pub unsafe fn get_own_constant_element_from_heap(
        &self,
        broker: Ptr<JSHeapBroker>,
        elements: Tagged<FixedArrayBase>,
        elements_kind: ElementsKind,
        index: u32,
    ) -> optional_3<TaggedObject> {
        rt::dcheck!(index <= JSObject::MAX_ELEMENT_INDEX);
        let holder = <DirectHandle<JSObject>>::from_handle(self.object());
        // This block is carefully constructed to avoid Ref creation and access since
        // this method may be called after the broker has retired.
        // The relaxed `length` read is safe to use in this case since:
        // - try_get_own_constant_element (below) only detects a constant for JSArray
        //   holders if the array is frozen.
        // - Frozen arrays can't change length.
        // - We've already seen the corresponding map (when this JSObjectRef was
        //   created);
        // - The release-load of that map ensures we read the newest value
        //   of `length` below.
        if is_js_array_heap_object(holder.deref().base) {
            let array_length_obj = cast::<JSArray, JSObject, _, Tagged<JSArray>>(holder.deref())
                .length_with_relaxed_load_tag(RELAXED_LOAD)
                .base;
            if !is_smi_object(array_length_obj) {
                // Can't safely read into HeapNumber objects without atomic semantics
                // (relaxed would be sufficient due to the guarantees above).
                return optional_3::new();
            }
            let mut array_length: u32 = 0;
            if !Object::to_array_length(array_length_obj, array_length.p()) {
                return optional_3::new();
            }
            // See also ElementsAccessorBase::GetMaxIndex.
            if index >= array_length {
                return optional_3::new();
            }
        }
        let mut maybe_element = TaggedObject::new();
        let result = ConcurrentLookupIterator::try_get_own_constant_element(
            maybe_element.p(),
            broker.isolate(),
            broker.local_isolate(),
            holder.deref(),
            elements,
            elements_kind,
            index as usize,
        );
        if matches!(result, ConcurrentLookupIteratorResult::GaveUp) {
            if broker.tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = broker.trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 32>(
                                shl::<_, 3>(
                                    shl_2(
                                        shl::<_, 11>(
                                            shl_js_object_ref(
                                                shl::<_, 36>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"JSObject::GetOwnConstantElement on \0")),
                                                ),
                                                *self,
                                            ),
                                            Ptr::new(rt::literal(b" at index \0")),
                                        ),
                                        index,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/heap-refs.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        2410,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return optional_3::new();
        } else if matches!(result, ConcurrentLookupIteratorResult::NotPresent) {
            return optional_3::new();
        }
        rt::dcheck!(matches!(result, ConcurrentLookupIteratorResult::Present));
        optional_3::from_value(maybe_element)
    }

    /// Return the value of the property identified by the field {index}
    /// if {index} is known to be an own data property of the object and the field
    /// is constant.
    /// If a property was successfully read, then the function will take a
    /// dependency to check the value of the property at code finalization time.
    ///
    /// This is *not* allowed to be a double representation field. Those should use
    /// GetOwnFastDoubleProperty, to avoid unnecessary HeapNumber allocation.
    pub unsafe fn get_own_fast_constant_data_property(
        &self,
        broker: Ptr<JSHeapBroker>,
        field_representation: Representation,
        index: FieldIndex,
        dependencies: Ptr<CompilationDependencies>,
    ) -> OptionalObjectRef {
        // Use get_own_fast_constant_double_property for doubles.
        rt::dcheck!(!field_representation.is_double());
        let constant = get_own_fast_constant_data_property_from_heap(broker, *self, field_representation, index);
        if !constant.to_bool() {
            return OptionalObjectRef::new();
        }
        let result = try_make_ref_handle_object(
            broker,
            broker.canonical_persistent_handle::<Object, _, Handle<Object>>(*constant.value_mut()),
            Flags::<u32, u32, u32>::new(),
        );
        if !result.has_value() {
            return OptionalObjectRef::new();
        }
        dependencies.depend_on_own_constant_data_property(*self, self.map(broker), index, result.deref_object_ref());
        result
    }

    /// Return the value of the double property identified by the field {index}
    /// if {index} is known to be an own data property of the object and the field
    /// is constant.
    /// If a property was successfully read, then the function will take a
    /// dependency to check the value of the property at code finalization time.
    pub unsafe fn get_own_fast_constant_double_property(
        &self,
        broker: Ptr<JSHeapBroker>,
        index: FieldIndex,
        dependencies: Ptr<CompilationDependencies>,
    ) -> optional_3<Float64> {
        let constant = get_own_fast_constant_data_property_from_heap(broker, *self, Representation::double(), index);
        if !constant.to_bool() {
            return optional_3::new();
        }
        // DCHECK(i::IsHeapNumber(constant.value()));
        let unboxed_value =
            Float64::from_bits(racy_read_heap_number_bits(cast::<HeapNumber, Object, _, _>(*constant.value_mut())));
        dependencies.depend_on_own_constant_double_property(*self, self.map(broker), index, unboxed_value);
        optional_3::from_value(unboxed_value)
    }

    /// Return the value of the dictionary property at {index} in the dictionary
    /// if {index} is known to be an own data property of the object.
    pub unsafe fn get_own_dictionary_property(
        &self,
        broker: Ptr<JSHeapBroker>,
        index: InternalIndex,
        dependencies: Ptr<CompilationDependencies>,
    ) -> OptionalObjectRef {
        check!(index.is_found(), c"index.is_found()");
        let result = get_own_dictionary_property_from_heap(broker, DirectHandle::from_handle(self.object()), index);
        if result.has_value() {
            dependencies.depend_on_own_constant_dictionary_property(*self, index, result.deref_object_ref());
        }
        result
    }
}

impl JSArrayRef {
    /// The `length` property of boilerplate JSArray objects. Boilerplates are
    /// immutable after initialization. Must not be used for non-boilerplate
    /// JSArrays.
    pub unsafe fn get_boilerplate_length(&self, broker: Ptr<JSHeapBroker>) -> ObjectRef {
        // Safe to read concurrently because:
        // - boilerplates are immutable after initialization.
        // - boilerplates are published into the feedback vector.
        // These facts also mean we can expect a valid value.
        self.length_unsafe(broker).value_object_ref()
    }

    /// The `JSArray::length` property; not safe to use in general, but can be
    /// used in some special cases that guarantee a valid `length` value despite
    /// concurrent reads. The result needs to be optional in case the
    /// return value was created too recently to pass the gc predicate.
    pub unsafe fn length_unsafe(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union(
            broker,
            self.object().length_with_relaxed_load_tag(RELAXED_LOAD),
            Flags::<u32, u32, u32>::new(),
        )
    }

    /// Return the element at key {index} if the array has a copy-on-write elements
    /// storage and {index} is known to be an own data property.
    /// Note the value returned by this function is only valid if we ensure at
    /// runtime that the backing store has not changed.
    pub unsafe fn get_own_cow_element(
        &self,
        broker: Ptr<JSHeapBroker>,
        elements_ref: FixedArrayBaseRef,
        index: u32,
    ) -> OptionalObjectRef {
        // Note: we'd like to check `elements_ref == elements()` here, but due to
        // concurrency this may not hold. The code below must be able to deal with
        // concurrent `elements` modifications.

        // Due to concurrency, the kind read here may not be consistent with
        // `elements_ref`. The caller has to guarantee consistency at runtime by
        // other means (e.g. through a runtime equality check or a compilation
        // dependency).
        let elements_kind = self.map(broker).elements_kind();
        // We only inspect fixed COW arrays, which may only occur for fast
        // smi/objects elements kinds.
        if !is_smi_or_object_elements_kind(elements_kind) {
            return OptionalObjectRef::new();
        }
        rt::dcheck!(is_fast_elements_kind(elements_kind));
        if !elements_ref.map(broker).is_fixed_cow_array_map(broker) {
            return OptionalObjectRef::new();
        }
        // As the name says, the `length` read here is unsafe and may not match
        // `elements`. We rely on the invariant that any `length` change will
        // also result in an `elements` change to make this safe. The `elements`
        // consistency check in the caller thus also guards the value of `length`.
        let length_ref = self.length_unsafe(broker);
        if !length_ref.has_value() {
            return OptionalObjectRef::new();
        }
        // Likewise we only deal with smi lengths.
        if !Ptr::to(&mut length_ref.arrow_object_ref()).arrow().is_smi() {
            return OptionalObjectRef::new();
        }
        let result = ConcurrentLookupIterator::try_get_own_cow_element(
            broker.isolate(),
            elements_ref.as_fixed_array().object().deref(),
            elements_kind,
            Ptr::to(&mut length_ref.arrow_object_ref()).arrow().as_smi(),
            index as usize,
        );
        if !result.base.has_value() {
            return OptionalObjectRef::new();
        }
        try_make_ref_object(broker, *result.value_mut(), Flags::<u32, u32, u32>::new())
    }
}

impl SourceTextModuleRef {
    pub unsafe fn get_cell(&self, broker: Ptr<JSHeapBroker>, cell_index: i32) -> OptionalCellRef {
        try_make_ref(broker, self.object().get_cell(cell_index), Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn import_meta(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_union_2(broker, self.object().import_meta(ACQUIRE_LOAD), Flags::<u32, u32, u32>::new())
    }
}

impl Tuple2Ref {
    pub unsafe fn value1(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_object(
            broker,
            self.object().value1_with_relaxed_load_tag(RELAXED_LOAD),
            Flags::<u32, u32, u32>::new(),
        )
    }

    pub unsafe fn value2(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        try_make_ref_object(
            broker,
            self.object().value2_with_relaxed_load_tag(RELAXED_LOAD),
            Flags::<u32, u32, u32>::new(),
        )
    }
}

impl HeapObjectRef {
    /// Only for use in special situations where we need to read the object's
    /// current map (instead of returning the cached map). Use with care.
    pub unsafe fn map_direct_read(&self, broker: Ptr<JSHeapBroker>) -> OptionalMapRef {
        try_make_ref(broker, self.object().map_with_tag(ACQUIRE_LOAD), Flags::from_flag(ASSUME_MEMORY_FENCE))
    }
}

pub unsafe fn get_oddball_type(isolate: Ptr<Isolate>, map: Tagged<Map>) -> OddballType {
    if map.instance_type() != instance_types::ODDBALL_TYPE {
        return OddballType::None;
    }
    let roots = ReadOnlyRoots::from_isolate(isolate);
    if map.base.base.eq(roots.undefined_map().base.base.base) {
        return OddballType::Undefined;
    }
    if map.base.base.eq(roots.null_map().base.base.base) {
        return OddballType::Null;
    }
    if map.base.base.eq(roots.boolean_map().base.base.base) {
        return OddballType::Boolean;
    }
    unreachable!()
}

impl HeapObjectRef {
    /// See the comment on the HeapObjectType class.
    pub unsafe fn get_heap_object_type(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectType {
        if self.data.should_access_heap() {
            let map = cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(self.object()).map();
            let flags = BytecodeGraphBuilderFlags::with_mask(0);
            if map.is_undetectable() {
                flags.bitor_assign(HeapObjectType::UNDETECTABLE);
            }
            if map.is_callable() {
                flags.bitor_assign(HeapObjectType::CALLABLE);
            }
            return HeapObjectType::new(
                map.instance_type(),
                map.elements_kind(),
                flags,
                get_oddball_type(broker.isolate(), map),
                self.hole_type(),
            );
        }
        let flags = BytecodeGraphBuilderFlags::with_mask(0);
        if self.map(broker).is_undetectable() {
            flags.bitor_assign(HeapObjectType::UNDETECTABLE);
        }
        if self.map(broker).is_callable() {
            flags.bitor_assign(HeapObjectType::CALLABLE);
        }
        HeapObjectType::new(
            self.map(broker).instance_type(),
            self.map(broker).elements_kind(),
            flags,
            self.map(broker).oddball_type(broker),
            self.hole_type(),
        )
    }
}

impl AllocationSiteRef {
    pub unsafe fn boilerplate(&self, broker: Ptr<JSHeapBroker>) -> OptionalJSObjectRef {
        if !self.points_to_literal() {
            return OptionalJSObjectRef::new();
        }
        rt::dcheck!(self.data.should_access_heap());
        try_make_ref(broker, self.object().boilerplate_with_tag(ACQUIRE_LOAD), Flags::<u32, u32, u32>::new())
    }
}

impl JSObjectRef {
    /// When concurrent inlining is enabled, reads the elements through a direct
    /// relaxed read. This is to ease the transition to unserialized (or
    /// background-serialized) elements.
    pub unsafe fn elements(&self, broker: Ptr<JSHeapBroker>, tag: RelaxedLoadTag) -> OptionalFixedArrayBaseRef {
        try_make_ref(broker, self.object().elements_with_relaxed_load_tag(tag), Flags::<u32, u32, u32>::new())
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn length(&self) -> u32 {
        if self.data.should_access_heap() {
            return *Ptr::to(&mut self.object().ulength()).value_move();
        }
        self.data().as_fixed_array_base().length()
    }
}

impl DescriptorArrayRef {
    pub unsafe fn get_property_details(&self, descriptor_index: InternalIndex) -> PropertyDetails {
        self.object().get_details(descriptor_index)
    }

    pub unsafe fn get_property_key(&self, broker: Ptr<JSHeapBroker>, descriptor_index: InternalIndex) -> NameRef {
        // A property key that has been written to a descriptor array must be being
        // read because it was observed in a map, which means this write must have
        // been published.
        let result = make_ref_assume_memory_fence::<Name, _, NameRef>(broker, self.object().get_key(descriptor_index));
        check!(result.is_unique_name(), c"result.IsUniqueName()");
        result
    }

    pub unsafe fn get_strong_value(
        &self,
        broker: Ptr<JSHeapBroker>,
        descriptor_index: InternalIndex,
    ) -> OptionalObjectRef {
        let mut heap_object = TaggedHeapObject::new();
        if !self.object().get_value(descriptor_index).get_heap_object_if_strong_weak(heap_object.p()) {
            return OptionalObjectRef::new();
        }
        // Since the descriptors in the descriptor array can be changed in-place
        // via DescriptorArray::replace, we might get a value that we haven't seen
        // before.
        OptionalObjectRef::from_ref(try_make_ref_heap_object(broker, heap_object, Flags::<u32, u32, u32>::new()))
    }
}

impl FeedbackCellRef {
    /// Convenience wrappers around {value()}:
    pub unsafe fn feedback_vector(&self, broker: Ptr<JSHeapBroker>) -> OptionalFeedbackVectorRef {
        let contents = self.value(broker);
        if !contents.is_feedback_vector() {
            return OptionalFeedbackVectorRef::new();
        }
        OptionalFeedbackVectorRef::from_ref_feedback_vector_ref(contents.as_feedback_vector())
    }

    pub unsafe fn shared_function_info(&self, broker: Ptr<JSHeapBroker>) -> OptionalSharedFunctionInfoRef {
        let vector = self.feedback_vector(broker);
        if !vector.has_value() {
            return OptionalSharedFunctionInfoRef::new();
        }
        OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
            Ptr::to(&mut vector.arrow()).arrow().shared_function_info(broker),
        )
    }

    pub unsafe fn dispatch_handle(&self) -> JSDispatchHandle { self.object().dispatch_handle() }
}

impl FeedbackVectorRef {
    /// The frequency of a call is its count for each invocation of the function.
    /// An activation that goes on in OSR code counts as an invocation, but doesn't
    /// count its calls there. This is the factor by which the frequency of the
    /// calls in and behind loops is too low.
    pub unsafe fn call_frequency_factor_for_osr(&self) -> f32 {
        let invocations = self.object().invocation_count_with_relaxed_load_tag(RELAXED_LOAD);
        let osr_entries = self.object().osr_entry_count(RELAXED_LOAD) as i32;
        if invocations == 0 {
            return 1.0;
        }
        // There can be more entries than invocations, as an activation can also leave
        // the OSR code by a deoptimization and enter it again.
        invocations as f32 / invocations.wrapping_sub(osr_entries).max(1) as f32
    }

    pub unsafe fn shared_function_info(&self, broker: Ptr<JSHeapBroker>) -> SharedFunctionInfoRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<SharedFunctionInfo, _, _>(broker, self.object().shared_function_info())
    }

    /// Whether the function calls itself more than once for each call from
    /// somewhere else, so that more than half of its invocations are its own. A
    /// call counts as such a call if its target isn't known.
    pub unsafe fn calls_itself_repeatedly(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let shared = self.shared_function_info(broker);
        let mut frequency: f32 = 0.0;
        let it = FeedbackMetadataIterator::new(
            broker.canonical_persistent_handle::<FeedbackMetadata, _, Handle_2<FeedbackMetadata>>(
                self.object().metadata_with_tag(ACQUIRE_LOAD),
            ),
        );
        while it.has_next() {
            let slot = it.next();
            if !is_call_ic_kind(it.kind()) {
                continue;
            }
            let feedback: Ptr<ProcessedFeedback> = {
                rt::local!(t, FeedbackSource);
                broker.get_feedback_for_call({
                    t.construct_feedback_vector_ref(*self, slot);
                    t
                })
            };
            if feedback.is_insufficient() {
                continue;
            }
            let target = feedback.as_call().target();
            if target.to_bool() {
                let mut target_shared = OptionalSharedFunctionInfoRef::new();
                if Ptr::to(&mut target.arrow()).arrow().is_js_function() {
                    target_shared = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                        Ptr::to(&mut target.arrow()).arrow().as_js_function().shared(broker),
                    );
                } else if Ptr::to(&mut target.arrow()).arrow().is_feedback_cell() {
                    target_shared =
                        Ptr::to(&mut target.arrow()).arrow().as_feedback_cell().shared_function_info(broker);
                }
                if !target_shared.has_value() || !Ptr::to(&mut target_shared.arrow()).arrow().equals(shared.base.base) {
                    continue;
                }
            }
            frequency += feedback.as_call().frequency();
        }
        frequency > 0.5
    }
}

impl NameRef {
    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other cases.
    pub unsafe fn unpack_if_thin(&self, broker: Ptr<JSHeapBroker>) -> Self {
        if self.is_string() {
            return Ptr::to(&mut self.as_string()).unpack_if_thin(broker).base;
        }
        *self
    }

    pub unsafe fn is_unique_name(&self) -> bool {
        // Must match Name::is_unique_name.
        self.is_internalized_string() || self.is_symbol()
    }
}

impl ObjectRef {
    pub unsafe fn object(&self) -> Handle<Object> { self.data.object() }
}

impl AccessorInfoRef {
    pub unsafe fn object(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl AllocationSiteRef {
    pub unsafe fn object(&self) -> Handle_2<AllocationSite> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn object(&self) -> Handle_2<ArrayBoilerplateDescription> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl BigIntRef {
    pub unsafe fn object(&self) -> Handle_2<BigInt> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl BytecodeArrayRef {
    pub unsafe fn object(&self) -> Handle_2<BytecodeArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl CellRef {
    pub unsafe fn object(&self) -> Handle_2<Cell> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl CodeRef {
    pub unsafe fn object(&self) -> Handle_2<Code> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ContextCellRef {
    pub unsafe fn object(&self) -> Handle_2<ContextCell> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ContextRef {
    pub unsafe fn object(&self) -> Handle_2<Context> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl DataHandlerRef {
    pub unsafe fn object(&self) -> Handle_2<DataHandler> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl DescriptorArrayRef {
    pub unsafe fn object(&self) -> Handle_2<DescriptorArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FeedbackCellRef {
    pub unsafe fn object(&self) -> Handle_2<FeedbackCell> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FeedbackVectorRef {
    pub unsafe fn object(&self) -> Handle_2<FeedbackVector> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn object(&self) -> Handle_2<FixedArrayBase> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FixedArrayRef {
    pub unsafe fn object(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FixedDoubleArrayRef {
    pub unsafe fn object(&self) -> Handle_2<FixedDoubleArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn object(&self) -> Handle_2<FunctionTemplateInfo> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl HeapNumberRef {
    pub unsafe fn object(&self) -> Handle_2<HeapNumber> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl HeapObjectRef {
    pub unsafe fn object(&self) -> Handle_2<HeapObject> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl InternalizedStringRef {
    pub unsafe fn object(&self) -> Handle_2<InternalizedString> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSArrayRef {
    pub unsafe fn object(&self) -> Handle_2<JSArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn object(&self) -> Handle_2<JSBoundFunction> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSDataViewRef {
    pub unsafe fn object(&self) -> Handle_2<JSDataView> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSFunctionRef {
    pub unsafe fn object(&self) -> Handle_2<JSFunction> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSFunctionWithPrototypeRef {
    pub unsafe fn object(&self) -> Handle_2<JSFunctionWithPrototype> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSFunctionWithoutPrototypeRef {
    pub unsafe fn object(&self) -> Handle_2<JSFunctionWithoutPrototype> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSGlobalObjectRef {
    pub unsafe fn object(&self) -> Handle_2<JSGlobalObject> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSGlobalProxyRef {
    pub unsafe fn object(&self) -> Handle_2<JSGlobalProxy> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSObjectRef {
    pub unsafe fn object(&self) -> Handle_2<JSObject> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn object(&self) -> Handle_2<JSPrimitiveWrapper> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSProxyRef {
    pub unsafe fn object(&self) -> Handle_2<JSProxy> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSReceiverRef {
    pub unsafe fn object(&self) -> Handle_2<JSReceiver> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl JSTypedArrayRef {
    pub unsafe fn object(&self) -> Handle_2<JSTypedArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl MapRef {
    pub unsafe fn object(&self) -> Handle_2<Map> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl NameRef {
    pub unsafe fn object(&self) -> Handle_2<Name> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl NativeContextRef {
    pub unsafe fn object(&self) -> Handle_2<NativeContext> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn object(&self) -> Handle_2<ObjectBoilerplateDescription> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl PropertyCellRef {
    pub unsafe fn object(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn object(&self) -> Handle_2<RegExpBoilerplateDescription> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ScopeInfoRef {
    pub unsafe fn object(&self) -> Handle_2<ScopeInfo> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ScriptContextTableRef {
    pub unsafe fn object(&self) -> Handle_2<ScriptContextTable> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn object(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl SourceTextModuleRef {
    pub unsafe fn object(&self) -> Handle_2<SourceTextModule> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl StringRef {
    pub unsafe fn object(&self) -> Handle_2<String> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl SymbolRef {
    pub unsafe fn object(&self) -> Handle_2<Symbol> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl TemplateObjectDescriptionRef {
    pub unsafe fn object(&self) -> Handle_2<TemplateObjectDescription> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl Tuple2Ref {
    pub unsafe fn object(&self) -> Handle_2<Tuple2> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl UninitializedHeapNumberRef {
    pub unsafe fn object(&self) -> Handle_2<UninitializedHeapNumber> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn object(&self) -> Handle_2<WeakHomomorphicFixedArray> {
        Handle_2::with_location(Ptr::new(self.data.object().address() as *mut usize))
    }
}

impl ObjectRef {
    pub unsafe fn data(&self) -> Ptr<ObjectData> { self.data }
}

impl JSFunctionRef {
    pub unsafe fn has_initial_map(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.data.should_access_heap() {
            return self.object().has_initial_map();
        }
        let result = self.data().as_js_function().has_initial_map();
        if result == true {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *self,
                self.data().as_js_function(),
                JSFunctionData::HAS_INITIAL_MAP,
            );
        }
        result
    }

    pub unsafe fn has_instance_prototype(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.data.should_access_heap() {
            return self.object().has_instance_prototype();
        }
        let result = self.data().as_js_function().has_instance_prototype();
        if result == true {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *self,
                self.data().as_js_function(),
                JSFunctionData::HAS_INSTANCE_PROTOTYPE,
            );
        }
        result
    }

    pub unsafe fn prototype_requires_runtime_lookup(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.data.should_access_heap() {
            return self.object().prototype_requires_runtime_lookup();
        }
        let result = self.data().as_js_function().prototype_requires_runtime_lookup();
        if result == false {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *self,
                self.data().as_js_function(),
                JSFunctionData::PROTOTYPE_REQUIRES_RUNTIME_LOOKUP,
            );
        }
        result
    }

    pub unsafe fn initial_map(&self, broker: Ptr<JSHeapBroker>) -> MapRef {
        if self.data.should_access_heap() {
            return make_ref::<Map, _, _>(broker, cast::<Map, Map, _, Tagged<Map>>(self.object().initial_map()));
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *self,
            self.data().as_js_function(),
            JSFunctionData::INITIAL_MAP,
        );
        rt::local!(v = MapRef::construct(self.data().as_js_function().initial_map().cast(), true));
        *v
    }

    pub unsafe fn instance_prototype(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        if self.data.should_access_heap() {
            return make_ref(
                broker,
                cast::<HeapObject, JSReceiver, _, TaggedHeapObject>(self.object().instance_prototype()),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *self,
            self.data().as_js_function(),
            JSFunctionData::INSTANCE_PROTOTYPE,
        );
        rt::local!(v = HeapObjectRef::construct(self.data().as_js_function().instance_prototype(), true));
        *v
    }

    pub unsafe fn raw_feedback_cell(&self, broker: Ptr<JSHeapBroker>) -> FeedbackCellRef {
        if self.data.should_access_heap() {
            return make_ref::<FeedbackCell, _, _>(
                broker,
                cast::<FeedbackCell, FeedbackCell, _, Tagged<FeedbackCell>>(self.object().raw_feedback_cell()),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *self,
            self.data().as_js_function(),
            JSFunctionData::FEEDBACK_CELL,
        );
        rt::local!(v = FeedbackCellRef::construct(self.data().as_js_function().raw_feedback_cell(), true));
        *v
    }

    pub unsafe fn context(&self, broker: Ptr<JSHeapBroker>) -> ContextRef {
        if self.data.should_access_heap() {
            return make_ref::<Context, _, _>(
                broker,
                cast::<Context, Context, _, Tagged<Context>>(self.object().context()),
            );
        }
        rt::local!(v = ContextRef::construct(self.data().as_js_function().context(), true));
        *v
    }

    pub unsafe fn shared(&self, broker: Ptr<JSHeapBroker>) -> SharedFunctionInfoRef {
        if self.data.should_access_heap() {
            return make_ref::<SharedFunctionInfo, _, _>(
                broker,
                cast::<SharedFunctionInfo, SharedFunctionInfo, _, Tagged<SharedFunctionInfo>>(self.object().shared()),
            );
        }
        rt::local!(v = SharedFunctionInfoRef::construct(self.data().as_js_function().shared(), true));
        *v
    }

    pub unsafe fn dispatch_handle(&self) -> JSDispatchHandle { self.object().dispatch_handle() }

    pub unsafe fn code(&self, broker: Ptr<JSHeapBroker>) -> OptionalCodeRef {
        try_make_ref(
            broker,
            self.object().code(IsolateForSandbox::from_isolate(broker.isolate())),
            Flags::<u32, u32, u32>::new(),
        )
    }

    pub unsafe fn native_context(&self, broker: Ptr<JSHeapBroker>) -> NativeContextRef {
        make_ref_assume_memory_fence::<NativeContext, _, _>(broker, self.context(broker).object().native_context())
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn function_template_info(&self, broker: Ptr<JSHeapBroker>) -> OptionalFunctionTemplateInfoRef {
        if !self.object().is_api_function() {
            return OptionalFunctionTemplateInfoRef::new();
        }
        try_make_ref(broker, self.object().api_func_data(), Flags::<u32, u32, u32>::new())
    }

    pub unsafe fn context_header_size(&self) -> i32 { self.object().scope_info().context_header_length() }

    pub unsafe fn context_parameters_start(&self) -> i32 { self.object().scope_info().parameters_start_index() }

    pub unsafe fn scope_info(&self, broker: Ptr<JSHeapBroker>) -> ScopeInfoRef {
        make_ref_assume_memory_fence::<ScopeInfo, _, _>(broker, self.object().scope_info_with_tag(ACQUIRE_LOAD))
    }

    /// TODO(370343328): The compiler should not rely on the parameter count
    /// stored on the SFI but instead use the parameter count from the
    /// BytecodeArray or JSDispatchTable. Once remaining uses of the field are
    /// gone, these accessors should probably be removed.
    pub unsafe fn internal_formal_parameter_count_with_receiver_deprecated(&self) -> i32 {
        self.object().internal_formal_parameter_count_with_receiver() as i32
    }

    pub unsafe fn internal_formal_parameter_count_without_receiver_deprecated(&self) -> i32 {
        self.object().internal_formal_parameter_count_without_receiver() as i32
    }
}

impl JSObjectRef {
    pub unsafe fn get_object_create_map(&self, broker: Ptr<JSHeapBroker>) -> OptionalMapRef {
        let map_ref = self.map(broker);
        // Note: implemented as an acquire-load.
        if !map_ref.is_prototype_map() {
            return OptionalMapRef::new();
        }
        let native_context = broker.target_native_context();
        if !map_ref.belongs_to_same_native_context_as(broker, native_context.base) {
            return OptionalMapRef::new();
        }
        let maybe_proto_info = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_4(broker.canonical_persistent_handle::<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Handle<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>>>(map_ref.object().prototype_info_with_acquire_load_tag(ACQUIRE_LOAD)));
        if !is_prototype_info(maybe_proto_info.deref_object()) {
            return OptionalMapRef::new();
        }
        let maybe_object_create_map = cast::<PrototypeInfo, Object, _, DirectHandle<PrototypeInfo>>(maybe_proto_info)
            .object_create_map_acquire_load_tag(ACQUIRE_LOAD);
        if !maybe_object_create_map.is_weak_weak() {
            return OptionalMapRef::new();
        }
        rt::local!(
            object_create_map = MapRef::construct(
                broker.get_or_create_data::<HeapObject, _>(
                    maybe_object_create_map.get_heap_object_assume_weak_weak(),
                    Flags::from_flag(ASSUME_MEMORY_FENCE)
                ),
                true
            )
        );
        // A JSGlobalProxy might have navigated concurrently on the main thread and
        // populated PrototypeInfo with a map from a different native context.
        if !object_create_map.belongs_to_same_native_context_as(broker, native_context.base) {
            return OptionalMapRef::new();
        }
        if map_ref.is_js_global_proxy_map() {
            // Subscribe to map changes on the global proxy so that if it detaches or
            // navigates to another context, the optimized code is deoptimized and stops
            // using the pre-navigation object_create_map.
            if !map_ref.is_stable() {
                return OptionalMapRef::new();
            }
            broker.dependencies().depend_on_stable_map(map_ref);
        }
        OptionalMapRef::from_ref_map_ref(*object_create_map)
    }

    /// Check if this object is its creation context's %ArrayPrototype% or
    /// %ObjectPrototype%.
    pub unsafe fn is_array_or_object_prototype(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let map = self.map(broker);
        if map.instance_type() == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        // Keep in sync with Isolate::is_in_creation_context:
        let metamap = map.map(broker);
        // Filter out native-context independent objects.
        if metamap.object().deref().base.base.eq(get_read_only_roots().meta_map().base.base.base) {
            return false;
        }
        let native_context = OptionalNativeContextRef::from_ref_native_context_ref(metamap.native_context(broker));
        if !native_context.has_value() {
            return false;
        }
        Ptr::to(&mut native_context.arrow()).arrow().initial_array_prototype(broker).equals(self.base.base.base)
    }
}

impl PropertyCellRef {
    pub unsafe fn cache(&self, broker: Ptr<JSHeapBroker>) -> bool {
        if self.data.should_access_heap() {
            return true;
        }
        check!(
            matches!(broker.mode(), BrokerMode::Serializing) || matches!(broker.mode(), BrokerMode::Serialized),
            c"broker->mode() == JSHeapBroker::kSerializing || broker->mode() == JSHeapBroker::kSerialized"
        );
        self.data().as_property_cell().cache(broker)
    }
}

impl NativeContextRef {
    pub unsafe fn global_is_detached(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let proxy_proto = self.global_proxy_object(broker).map(broker).prototype(broker).base;
        !proxy_proto.equals(self.global_object(broker).base.base.base.base)
    }
}

impl JSGlobalObjectRef {
    /// Can be called even when there is no property cell for the given name.
    pub unsafe fn get_property_cell(
        &self,
        broker: Ptr<JSHeapBroker>,
        name: NameRef,
        access_mode: AccessMode,
    ) -> OptionalPropertyCellRef {
        let maybe_cell = ConcurrentLookupIterator::try_get_property_cell(
            broker.isolate(),
            broker.local_isolate_or_isolate(),
            DirectHandle::from_handle(broker.target_native_context().global_object(broker).object()),
            DirectHandle::from_handle(name.object()),
            if matches!(access_mode, AccessMode::Load) { SearchCachedProperty::Yes } else { SearchCachedProperty::No },
        );
        if !maybe_cell.base.base.base.base.base.has_value() {
            return OptionalPropertyCellRef::new();
        }
        try_make_ref(broker, *maybe_cell.deref_mut_2(), Flags::<u32, u32, u32>::new())
    }
}

pub unsafe fn print_object_ref(os: Ptr<ostream>, ref_: ObjectRef) -> Ptr<ostream> {
    if !V8_FLAGS.concurrent_recompilation.to_value() {
        // We cannot be in a background thread so it's safe to read the heap.
        print_str(print_object(print_str(os.shl_void(ref_.data().cast()), c" {".p()), ref_.object()), c"}".p())
    } else if ref_.data.should_access_heap() {
        print_str(print_object(print_str(os.shl_void(ref_.data().cast()), c" {".p()), ref_.object()), c"}".p())
    } else {
        os.shl_void(ref_.data().cast())
    }
}

impl CodeRef {
    pub unsafe fn get_inlined_bytecode_size(&self) -> u32 {
        let code = self.object().deref();
        let value = code.inlined_bytecode_size();
        if value != 0 && code.marked_for_deoptimization() {
            // Don't report inlined bytecode size if the code object was already
            // deoptimized.
            return 0;
        }
        value
    }
}

impl DataHandlerRef {
    pub unsafe fn data_field_count(&self) -> i32 { self.object().data_field_count() }

    pub unsafe fn data(&self, broker: Ptr<JSHeapBroker>, index: i32) -> OptionalObjectRef {
        rt::dcheck!(index >= 1);
        let array_index = index.wrapping_sub(1);
        rt::dcheck!(array_index < self.data_field_count());
        let data_val = self
            .object()
            .data_mut()
            .cast::<TaggedMember<MaybeObject>>()
            .offset(array_index as isize)
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(
        );
        if data_val.is_smi() {
            return OptionalObjectRef::from_ref_object_ref(make_ref_assume_memory_fence_2(
                broker,
                cast::<Smi, MaybeObject, _, TaggedSmi>(data_val),
            ));
        }
        let mut heap_object = TaggedHeapObject::new();
        if data_val.get_heap_object_with_result_weak(heap_object.p()) {
            return try_make_ref_object(
                broker,
                TaggedObject::from_tagged_impl(heap_object.base),
                Flags::from_flag(ASSUME_MEMORY_FENCE),
            );
        }
        OptionalObjectRef::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn is_fast_proxy_handler(&self) -> bool {
        let smi_handler = self.object().smi_handler();
        if !smi_handler.is_smi() {
            return false;
        }
        if !matches!(
            <BitField<LoadHandlerKind, 0, 4>>::decode(
                cast::<Smi, Union<Smi, Code>, _, TaggedSmi>(smi_handler).value() as u32
            ),
            LoadHandlerKind::Proxy
        ) {
            return false;
        }
        self.data_field_count() == LoadHandler::PROXY_DATA_FIELD_COUNT
    }
}
