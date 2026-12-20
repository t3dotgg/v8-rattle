// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/heap-refs.cc, src/compiler/heap-refs.h

use crate::instance_types;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{BOUNDED_SIZE_SHIFT, C_FUNCTION_TAG};
use crate::include::v8_maybe::{Maybe, just_move, nothing_f64};
use crate::lib::algorithm::any_of_const_iterator;
use crate::lib::functional::function_107;
use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_2, shl_3, shl_4, shl_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::unordered_map::UnorderedMapProcessedFeedback;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_29, BIT_FIELD_SHIFT_29, BitFieldBool27, BitFieldElementsKind2, BitFieldI32_29,
    BitFieldLoadHandlerKind,
};
use crate::src::base::flags::{FlagsBytecodeGraphBuilderFlag, FlagsFooEnum, bitand_4};
use crate::src::base::hashing::{hash_combine_2, hash_value_i32};
use crate::src::base::hashmap::TemplateHashMapImplAddressMatcher;
use crate::src::base::logging::{
    check, check_gt, check_implies, check_le_2, check_lt, check_lt_2, check_not_null, check_with_msg, unreachable,
    v8_fatal,
};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, ConcurrencyMode, FUNCTION_LITERAL_ID_TOP_LEVEL, HeapObjectReferenceType,
    LanguageMode, MaybeAssignedFlag, RELAXED_LOAD, RelaxedLoadTag, SYSTEM_POINTER_SIZE, ScopeType, TAGGED_SIZE,
    TAGGED_SIZE_LOG2, VariableMode,
};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::js_heap_broker::{
    ASSUME_MEMORY_FENCE, BrokerMode, CRASH_ON_ERROR, GetOrCreateDataFlag, JSHeapBroker, MapUpdaterGuardIfNeeded,
    TraceScope, make_ref, make_ref_assume_memory_fence, make_ref_assume_memory_fence_2, make_ref_handle,
    make_ref_object, try_make_ref, try_make_ref_from_data, try_make_ref_handle_object, try_make_ref_heap_object,
    try_make_ref_object, try_make_ref_union, try_make_ref_union_2,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::base::logging::{
    cmp_eq_impl_broker_mode, cmp_eq_impl_object_data_kind, cmp_eq_impl_shared_function_info_2,
};
use crate::src::copies::handles::handles::print_object;
use crate::src::copies::lib::ostream::{
    endl, shl_heap_object, shl_js_object_ref, shl_map_ref, shl_string_2, shl_string_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, unchecked_cast};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::call_optimization::HolderLookup;
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind};
use crate::src::interpreter::bytecode_register::Register;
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
use crate::src::objects::contexts::{Context, ContextCell, ContextCellState, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, is_fast_elements_kind, is_fast_or_nonextensible_or_sealed_elements_kind,
    is_rab_gsab_typed_array_elements_kind, is_smi_or_object_elements_kind, is_string_wrapper_elements_kind,
    is_typed_array_elements_kind,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray};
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
    is_script_map, is_script_or_module_map, is_seq_one_byte_string, is_seq_string_map, is_seq_two_byte_string,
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
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{ConcurrentLookupIterator, ConcurrentLookupIteratorResult, SearchCachedProperty};
use crate::src::objects::map::{Map, MapBits2, MapBits3};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::Null;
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
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedMaybeObject, TaggedObject, TaggedSmi,
    TaggedSmiUnionAllocationSite, TaggedSmiUnionCode, TaggedUnion,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{
    Union, UnionFeedbackVectorUndefined, UnionHeapNumberBigInt, UnionHeapNumberSourceTextModule, UnionHeapObject,
    UnionJSFunctionJSBoundFunction, UnionMapTheHole, UnionPrototypeInfoSmi, UnionSwissNameDictionary,
};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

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
    pub const Generic: Self = Self::TheHole;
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
    pub data: *mut ObjectData,
    pub _of: std::marker::PhantomData<TRef>,
}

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
    pub unsafe fn arrow(this: *mut Self) -> *mut TRef { &raw mut (*this).object }

    #[inline]
    pub unsafe fn new(object: TRef) -> Self { Self { object } }
}

impl<TRef: Copy> OptionalRef<TRef> {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: std::ptr::null_mut::<ObjectData>(), _of: std::marker::PhantomData } }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self { Self::new() }

    /// Allow implicit upcasting from compatible refs.
    #[inline(always)]
    pub unsafe fn from_ref_cell_ref(ref_: CellRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_context_ref(ref_: ContextRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_heap_object_ref(ref_: HeapObjectRef) -> Self {
        Self { data: ref_.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_js_function_ref(ref_: JSFunctionRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_map_ref(ref_: MapRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_2(ref_: InternalizedStringRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_symbol_ref(ref_: SymbolRef) -> Self {
        Self { data: ref_.base.base.base.data, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_ref_property_cell_ref(ref_: PropertyCellRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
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
        ArrowOperatorHelper::<TRef>::new(self.value())
    }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data == other.data }
}

impl OptionalRef<ObjectRef> {
    /// Allow implicit upcasting from OptionalRefs with compatible refs.
    #[inline(always)]
    pub unsafe fn from_ref<SRef: Copy>(ref_: OptionalRef<SRef>) -> Self {
        Self { data: ref_.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<AllocationSiteRef> {
    #[inline(always)]
    pub unsafe fn from_ref_allocation_site_ref(ref_: AllocationSiteRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ArrayBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn from_ref_array_boilerplate_description_ref(ref_: ArrayBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<BytecodeArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_bytecode_array_ref(ref_: BytecodeArrayRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<CodeRef> {
    #[inline(always)]
    pub unsafe fn from_ref_code_ref(ref_: CodeRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ContextCellRef> {
    #[inline(always)]
    pub unsafe fn from_ref_context_cell_ref(ref_: ContextCellRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<DescriptorArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_descriptor_array_ref(ref_: DescriptorArrayRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<FeedbackCellRef> {
    #[inline(always)]
    pub unsafe fn from_ref_feedback_cell_ref(ref_: FeedbackCellRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<FeedbackVectorRef> {
    #[inline(always)]
    pub unsafe fn from_ref_feedback_vector_ref(ref_: FeedbackVectorRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<FixedArrayBaseRef> {
    #[inline(always)]
    pub unsafe fn from_ref_fixed_array_base_ref(ref_: FixedArrayBaseRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<FixedArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_fixed_array_ref(ref_: FixedArrayRef) -> Self {
        Self { data: ref_.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<FunctionTemplateInfoRef> {
    #[inline(always)]
    pub unsafe fn from_ref_function_template_info_ref(ref_: FunctionTemplateInfoRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<HeapNumberRef> {
    #[inline(always)]
    pub unsafe fn from_ref_heap_number_ref(ref_: HeapNumberRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_array_ref(ref_: JSArrayRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSGlobalObjectRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_global_object_ref(ref_: JSGlobalObjectRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSGlobalProxyRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_global_proxy_ref(ref_: JSGlobalProxyRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSObjectRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_object_ref(ref_: JSObjectRef) -> Self {
        Self { data: ref_.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSReceiverRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_receiver_ref(ref_: JSReceiverRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<JSTypedArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_js_typed_array_ref(ref_: JSTypedArrayRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<NameRef> {
    #[inline(always)]
    pub unsafe fn from_ref_name_ref(ref_: NameRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<NativeContextRef> {
    #[inline(always)]
    pub unsafe fn from_ref_native_context_ref(ref_: NativeContextRef) -> Self {
        Self { data: ref_.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ObjectBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn from_ref_object_boilerplate_description_ref(ref_: ObjectBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.base.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ObjectRef> {
    #[inline(always)]
    pub unsafe fn from_ref_object_ref(ref_: ObjectRef) -> Self {
        Self { data: ref_.data, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn value_object_ref(self) -> ObjectRef { ObjectRef::new(self.data) }

    #[inline]
    pub unsafe fn deref_object_ref(self) -> ObjectRef { self.value_object_ref() }

    #[inline]
    pub unsafe fn arrow_object_ref(self) -> ArrowOperatorHelper<ObjectRef> {
        ArrowOperatorHelper::<ObjectRef>::new(self.value_object_ref())
    }
}

impl OptionalRef<RegExpBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn from_ref_regexp_boilerplate_description_ref(ref_: RegExpBoilerplateDescriptionRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ScopeInfoRef> {
    #[inline(always)]
    pub unsafe fn from_ref_scope_info_ref(ref_: ScopeInfoRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<ScriptContextTableRef> {
    #[inline(always)]
    pub unsafe fn from_ref_script_context_table_ref(ref_: ScriptContextTableRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<SharedFunctionInfoRef> {
    #[inline(always)]
    pub unsafe fn from_ref_shared_function_info_ref(ref_: SharedFunctionInfoRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<StringRef> {
    #[inline(always)]
    pub unsafe fn from_ref_string_ref(ref_: StringRef) -> Self {
        Self { data: ref_.base.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<TemplateObjectDescriptionRef> {
    #[inline(always)]
    pub unsafe fn from_ref_template_object_description_ref(ref_: TemplateObjectDescriptionRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<WeakHomomorphicFixedArrayRef> {
    #[inline(always)]
    pub unsafe fn from_ref_weak_homomorphic_fixed_array_ref(ref_: WeakHomomorphicFixedArrayRef) -> Self {
        Self { data: ref_.base.base.data, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<MapRef> {
    #[inline]
    pub unsafe fn hash_value(self) -> usize {
        if self.has_value() {
            ObjectRef::hash_value(&mut self.value() as *mut MapRef as *const ObjectRef)
        } else {
            hash_value_i32(0)
        }
    }
}

pub trait New<SRef>: Sized {
    unsafe fn new(ref_: SRef) -> Self;
}

impl New<AllocationSiteRef> for OptionalRef<AllocationSiteRef> {
    #[inline(always)]
    unsafe fn new(ref_: AllocationSiteRef) -> Self {
        OptionalRef::<AllocationSiteRef>::from_ref_allocation_site_ref(ref_)
    }
}

impl New<ArrayBoilerplateDescriptionRef> for OptionalRef<ArrayBoilerplateDescriptionRef> {
    #[inline(always)]
    unsafe fn new(ref_: ArrayBoilerplateDescriptionRef) -> Self {
        OptionalRef::<ArrayBoilerplateDescriptionRef>::from_ref_array_boilerplate_description_ref(ref_)
    }
}

impl New<BytecodeArrayRef> for OptionalRef<BytecodeArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: BytecodeArrayRef) -> Self { OptionalRef::<BytecodeArrayRef>::from_ref_bytecode_array_ref(ref_) }
}

impl<TRef: Copy> New<CellRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: CellRef) -> Self { OptionalRef::<TRef>::from_ref_cell_ref(ref_) }
}

impl New<CodeRef> for OptionalRef<CodeRef> {
    #[inline(always)]
    unsafe fn new(ref_: CodeRef) -> Self { OptionalRef::<CodeRef>::from_ref_code_ref(ref_) }
}

impl New<ContextCellRef> for OptionalRef<ContextCellRef> {
    #[inline(always)]
    unsafe fn new(ref_: ContextCellRef) -> Self { OptionalRef::<ContextCellRef>::from_ref_context_cell_ref(ref_) }
}

impl<TRef: Copy> New<ContextRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: ContextRef) -> Self { OptionalRef::<TRef>::from_ref_context_ref(ref_) }
}

impl New<DescriptorArrayRef> for OptionalRef<DescriptorArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: DescriptorArrayRef) -> Self {
        OptionalRef::<DescriptorArrayRef>::from_ref_descriptor_array_ref(ref_)
    }
}

impl New<FeedbackCellRef> for OptionalRef<FeedbackCellRef> {
    #[inline(always)]
    unsafe fn new(ref_: FeedbackCellRef) -> Self { OptionalRef::<FeedbackCellRef>::from_ref_feedback_cell_ref(ref_) }
}

impl New<FixedArrayBaseRef> for OptionalRef<FixedArrayBaseRef> {
    #[inline(always)]
    unsafe fn new(ref_: FixedArrayBaseRef) -> Self {
        OptionalRef::<FixedArrayBaseRef>::from_ref_fixed_array_base_ref(ref_)
    }
}

impl New<FixedArrayRef> for OptionalRef<FixedArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: FixedArrayRef) -> Self { OptionalRef::<FixedArrayRef>::from_ref_fixed_array_ref(ref_) }
}

impl New<FunctionTemplateInfoRef> for OptionalRef<FunctionTemplateInfoRef> {
    #[inline(always)]
    unsafe fn new(ref_: FunctionTemplateInfoRef) -> Self {
        OptionalRef::<FunctionTemplateInfoRef>::from_ref_function_template_info_ref(ref_)
    }
}

impl New<HeapNumberRef> for OptionalRef<HeapNumberRef> {
    #[inline(always)]
    unsafe fn new(ref_: HeapNumberRef) -> Self { OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(ref_) }
}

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

impl New<JSArrayRef> for OptionalRef<JSArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSArrayRef) -> Self { OptionalRef::<JSArrayRef>::from_ref_js_array_ref(ref_) }
}

impl New<JSGlobalObjectRef> for OptionalRef<JSGlobalObjectRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSGlobalObjectRef) -> Self {
        OptionalRef::<JSGlobalObjectRef>::from_ref_js_global_object_ref(ref_)
    }
}

impl New<JSGlobalProxyRef> for OptionalRef<JSGlobalProxyRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSGlobalProxyRef) -> Self {
        OptionalRef::<JSGlobalProxyRef>::from_ref_js_global_proxy_ref(ref_)
    }
}

impl New<JSObjectRef> for OptionalRef<JSObjectRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSObjectRef) -> Self { OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ref_) }
}

impl New<JSReceiverRef> for OptionalRef<JSReceiverRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSReceiverRef) -> Self { OptionalRef::<JSReceiverRef>::from_ref_js_receiver_ref(ref_) }
}

impl New<JSTypedArrayRef> for OptionalRef<JSTypedArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: JSTypedArrayRef) -> Self { OptionalRef::<JSTypedArrayRef>::from_ref_js_typed_array_ref(ref_) }
}

impl New<NameRef> for OptionalRef<NameRef> {
    #[inline(always)]
    unsafe fn new(ref_: NameRef) -> Self { OptionalRef::<NameRef>::from_ref_name_ref(ref_) }
}

impl<TRef: Copy> New<SymbolRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: SymbolRef) -> Self { OptionalRef::<TRef>::from_ref_symbol_ref(ref_) }
}

impl New<NativeContextRef> for OptionalRef<NativeContextRef> {
    #[inline(always)]
    unsafe fn new(ref_: NativeContextRef) -> Self { OptionalRef::<NativeContextRef>::from_ref_native_context_ref(ref_) }
}

impl New<ObjectBoilerplateDescriptionRef> for OptionalRef<ObjectBoilerplateDescriptionRef> {
    #[inline(always)]
    unsafe fn new(ref_: ObjectBoilerplateDescriptionRef) -> Self {
        OptionalRef::<ObjectBoilerplateDescriptionRef>::from_ref_object_boilerplate_description_ref(ref_)
    }
}

impl<TRef: Copy> New<PropertyCellRef> for OptionalRef<TRef> {
    #[inline(always)]
    unsafe fn new(ref_: PropertyCellRef) -> Self { OptionalRef::<TRef>::from_ref_property_cell_ref(ref_) }
}

impl New<RegExpBoilerplateDescriptionRef> for OptionalRef<RegExpBoilerplateDescriptionRef> {
    #[inline(always)]
    unsafe fn new(ref_: RegExpBoilerplateDescriptionRef) -> Self {
        OptionalRef::<RegExpBoilerplateDescriptionRef>::from_ref_regexp_boilerplate_description_ref(ref_)
    }
}

impl New<ScopeInfoRef> for OptionalRef<ScopeInfoRef> {
    #[inline(always)]
    unsafe fn new(ref_: ScopeInfoRef) -> Self { OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(ref_) }
}

impl New<ScriptContextTableRef> for OptionalRef<ScriptContextTableRef> {
    #[inline(always)]
    unsafe fn new(ref_: ScriptContextTableRef) -> Self {
        OptionalRef::<ScriptContextTableRef>::from_ref_script_context_table_ref(ref_)
    }
}

impl New<SharedFunctionInfoRef> for OptionalRef<SharedFunctionInfoRef> {
    #[inline(always)]
    unsafe fn new(ref_: SharedFunctionInfoRef) -> Self {
        OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(ref_)
    }
}

impl New<StringRef> for OptionalRef<StringRef> {
    #[inline(always)]
    unsafe fn new(ref_: StringRef) -> Self { OptionalRef::<StringRef>::from_ref_string_ref(ref_) }
}

impl New<TemplateObjectDescriptionRef> for OptionalRef<TemplateObjectDescriptionRef> {
    #[inline(always)]
    unsafe fn new(ref_: TemplateObjectDescriptionRef) -> Self {
        OptionalRef::<TemplateObjectDescriptionRef>::from_ref_template_object_description_ref(ref_)
    }
}

impl New<WeakHomomorphicFixedArrayRef> for OptionalRef<WeakHomomorphicFixedArrayRef> {
    #[inline(always)]
    unsafe fn new(ref_: WeakHomomorphicFixedArrayRef) -> Self {
        OptionalRef::<WeakHomomorphicFixedArrayRef>::from_ref_weak_homomorphic_fixed_array_ref(ref_)
    }
}

#[inline]
pub unsafe fn eq<T: Copy>(lhs: OptionalRef<T>, rhs: OptionalRef<T>) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn hash_value(ref_: OptionalRef<MapRef>) -> usize { ref_.hash_value() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRef {
    /// Should be used only by object() getters.
    pub data: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRefHash {
    pub _empty: u8,
}

impl ObjectRefHash {
    #[inline]
    pub unsafe fn call(self, ref_: ObjectRef) -> usize { ObjectRef::hash_value(&raw const ref_) }
}

impl ObjectRef {
    #[inline]
    pub unsafe fn new(data: *mut ObjectData) -> Self {
        let this = Self { data };
        check_not_null!(this.data, c"(data_) != nullptr");
        this
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize { hash_combine_2::<usize>(Self::object(this).base.address()) }
}

#[inline]
pub unsafe fn eq_object_ref(lhs: ObjectRef, rhs: ObjectRef) -> bool { ObjectRef::equals(&raw const lhs, rhs) }

#[inline]
pub unsafe fn ne(lhs: ObjectRef, rhs: ObjectRef) -> bool { !ObjectRef::equals(&raw const lhs, rhs) }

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
    pub flags: FlagsBytecodeGraphBuilderFlag,
}

pub type HeapObjectTypeFlag = u8;
impl HeapObjectType {
    pub const UNDETECTABLE: HeapObjectTypeFlag = 1 << 0;
    pub const CALLABLE: HeapObjectTypeFlag = 1 << 1;

    #[inline]
    pub unsafe fn new(
        instance_type: InstanceType,
        elements_kind: ElementsKind,
        flags: FlagsBytecodeGraphBuilderFlag,
        oddball_type: OddballType,
        hole_type: HoleType,
    ) -> Self {
        Self { instance_type, elements_kind, oddball_type, hole_type, flags }
    }

    #[inline]
    pub unsafe fn oddball_type(self) -> OddballType { self.oddball_type }

    /// For compatibility with MapRef.
    #[inline]
    pub unsafe fn oddball_type_with_broker(self, broker: *mut JSHeapBroker) -> OddballType { self.oddball_type }

    #[inline]
    pub unsafe fn instance_type(self) -> InstanceType { self.instance_type }

    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.elements_kind }

    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        bitand_4::<HeapObjectTypeFlag, u8>((*this).flags, Self::CALLABLE).to_u8() != 0
    }

    #[inline]
    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        bitand_4::<HeapObjectTypeFlag, u8>((*this).flags, Self::UNDETECTABLE).to_u8() != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRef {
    pub base: ObjectRef,
}

impl HeapObjectRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        *(this as *mut ObjectRef) = ObjectRef::new(data);
        if check_type {
            rt::check!(ObjectRef::is_heap_object(this as *const ObjectRef), v8_fatal, c"IsHeapObject()");
        }
    }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool);
}

impl Construct for HeapObjectRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellRef {
    pub base: HeapObjectRef,
}

impl PropertyCellRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_property_cell(&raw const (*this).base.base), v8_fatal, c"IsPropertyCell()");
        }
    }

    #[inline]
    pub unsafe fn cache_as_protector(this: *const Self, broker: *mut JSHeapBroker) {
        let cached = Self::cache(this, broker);
        // A protector always holds a Smi value and its cell type never changes, so
        // Cache can't fail.
        check!(cached, c"cached");
    }
}

impl Construct for PropertyCellRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        PropertyCellRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverRef {
    pub base: HeapObjectRef,
}

impl JSReceiverRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_receiver(&raw const (*this).base.base), v8_fatal, c"IsJSReceiver()");
        }
    }
}

impl Construct for JSReceiverRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSReceiverRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyRef {
    pub base: JSReceiverRef,
}

impl JSProxyRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSReceiverRef::construct(this as *mut JSReceiverRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_proxy(&raw const (*this).base.base.base), v8_fatal, c"IsJSProxy()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectRef {
    pub base: JSReceiverRef,
}

impl JSObjectRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSReceiverRef::construct(this as *mut JSReceiverRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_object(&raw const (*this).base.base.base), v8_fatal, c"IsJSObject()");
        }
    }
}

impl Construct for JSObjectRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewRef {
    pub base: JSObjectRef,
}

impl JSDataViewRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_data_view(&raw const (*this).base.base.base.base), v8_fatal, c"IsJSDataView()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionRef {
    pub base: JSObjectRef,
}

impl JSBoundFunctionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_bound_function(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsJSBoundFunction()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionRef {
    pub base: JSObjectRef,
}

impl JSFunctionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_function(&raw const (*this).base.base.base.base), v8_fatal, c"IsJSFunction()");
        }
    }
}

impl Construct for JSFunctionRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSFunctionRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeRef {
    pub base: JSFunctionRef,
}

impl JSFunctionWithoutPrototypeRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSFunctionRef::construct(this as *mut JSFunctionRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_function_without_prototype(&raw const (*this).base.base.base.base.base),
                v8_fatal,
                c"IsJSFunctionWithoutPrototype()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeRef {
    pub base: JSFunctionRef,
}

impl JSFunctionWithPrototypeRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSFunctionRef::construct(this as *mut JSFunctionRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_function_with_prototype(&raw const (*this).base.base.base.base.base),
                v8_fatal,
                c"IsJSFunctionWithPrototype()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

impl RegExpBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_regexp_boilerplate_description(&raw const (*this).base.base),
                v8_fatal,
                c"IsRegExpBoilerplateDescription()"
            );
        }
    }
}

impl Construct for RegExpBoilerplateDescriptionRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        RegExpBoilerplateDescriptionRef::construct(this, data, check_type)
    }
}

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

impl HeapNumberRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_heap_number(&raw const (*this).base.base), v8_fatal, c"IsHeapNumber()");
        }
    }
}

impl Construct for HeapNumberRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapNumberRef::construct(this, data, check_type)
    }
}

/// UninitializedHeapNumberRef is only created for uninitialized Double fields
/// of boilerplate objects read via raw_inobject_property_at.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumberRef {
    pub base: HeapObjectRef,
}

impl UninitializedHeapNumberRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_uninitialized_heap_number(&raw const (*this).base.base),
                v8_fatal,
                c"IsUninitializedHeapNumber()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandlerRef {
    pub base: HeapObjectRef,
}

impl DataHandlerRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_data_handler(&raw const (*this).base.base), v8_fatal, c"IsDataHandler()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellRef {
    pub base: HeapObjectRef,
}

impl ContextCellRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_context_cell(&raw const (*this).base.base), v8_fatal, c"IsContextCell()");
        }
    }
}

impl Construct for ContextCellRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ContextCellRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextRef {
    pub base: HeapObjectRef,
}

impl ContextRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_context(&raw const (*this).base.base), v8_fatal, c"IsContext()");
        }
    }
}

impl Construct for ContextRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ContextRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextRef {
    pub base: ContextRef,
}

impl NativeContextRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ContextRef::construct(this as *mut ContextRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_native_context(&raw const (*this).base.base.base), v8_fatal, c"IsNativeContext()");
        }
    }
}

impl Construct for NativeContextRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NativeContextRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameRef {
    pub base: HeapObjectRef,
}

impl NameRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_name(&raw const (*this).base.base), v8_fatal, c"IsName()");
        }
    }
}

impl Construct for NameRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NameRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayRef {
    pub base: HeapObjectRef,
}

impl DescriptorArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_descriptor_array(&raw const (*this).base.base), v8_fatal, c"IsDescriptorArray()");
        }
    }
}

impl Construct for DescriptorArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        DescriptorArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCellRef {
    pub base: HeapObjectRef,
}

impl FeedbackCellRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_feedback_cell(&raw const (*this).base.base), v8_fatal, c"IsFeedbackCell()");
        }
    }
}

impl Construct for FeedbackCellRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FeedbackCellRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorRef {
    pub base: HeapObjectRef,
}

impl FeedbackVectorRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_feedback_vector(&raw const (*this).base.base), v8_fatal, c"IsFeedbackVector()");
        }
    }
}

impl Construct for FeedbackVectorRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FeedbackVectorRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoRef {
    pub base: HeapObjectRef,
}

impl AccessorInfoRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_accessor_info(&raw const (*this).base.base), v8_fatal, c"IsAccessorInfo()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteRef {
    pub base: HeapObjectRef,
}

impl AllocationSiteRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_allocation_site(&raw const (*this).base.base), v8_fatal, c"IsAllocationSite()");
        }
    }
}

impl Construct for AllocationSiteRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        AllocationSiteRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntRef {
    pub base: HeapObjectRef,
}

impl BigIntRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_bigint(&raw const (*this).base.base), v8_fatal, c"IsBigInt()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapRef {
    pub base: HeapObjectRef,
}

impl MapRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_map(&raw const (*this).base.base), v8_fatal, c"IsMap()");
        }
    }
}

impl Construct for MapRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        MapRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HolderLookupResult {
    pub lookup: HolderLookup,
    pub holder: OptionalRef<JSObjectRef>,
}

impl HolderLookupResult {
    #[inline]
    pub unsafe fn new(lookup_: HolderLookup, holder_: OptionalRef<JSObjectRef>) -> Self {
        Self { lookup: lookup_, holder: holder_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoWithDetails {
    pub address: usize,
    pub signature: *const CFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoRef {
    pub base: HeapObjectRef,
}

impl FunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_function_template_info(&raw const (*this).base.base),
                v8_fatal,
                c"IsFunctionTemplateInfo()"
            );
        }
    }
}

impl Construct for FunctionTemplateInfoRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FunctionTemplateInfoRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseRef {
    pub base: HeapObjectRef,
}

impl FixedArrayBaseRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_fixed_array_base(&raw const (*this).base.base), v8_fatal, c"IsFixedArrayBase()");
        }
    }
}

impl Construct for FixedArrayBaseRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayBaseRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

impl ArrayBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut ObjectData, p2: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, p1, p2);
    }
}

impl Construct for ArrayBoilerplateDescriptionRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut ObjectData, p2: bool) {
        ArrayBoilerplateDescriptionRef::construct(this, p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayRef {
    pub base: FixedArrayBaseRef,
}

impl FixedArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayBaseRef::construct(this as *mut FixedArrayBaseRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_fixed_array(&raw const (*this).base.base.base), v8_fatal, c"IsFixedArray()");
        }
    }
}

impl Construct for FixedArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArrayRef {
    pub base: FixedArrayBaseRef,
}

impl FixedDoubleArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayBaseRef::construct(this as *mut FixedArrayBaseRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_fixed_double_array(&raw const (*this).base.base.base),
                v8_fatal,
                c"IsFixedDoubleArray()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayRef {
    pub base: HeapObjectRef,
}

impl WeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_weak_homomorphic_fixed_array(&raw const (*this).base.base),
                v8_fatal,
                c"IsWeakHomomorphicFixedArray()"
            );
        }
    }
}

impl Construct for WeakHomomorphicFixedArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        WeakHomomorphicFixedArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRef {
    pub base: HeapObjectRef,
}

impl BytecodeArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_bytecode_array(&raw const (*this).base.base), v8_fatal, c"IsBytecodeArray()");
        }
    }
}

impl Construct for BytecodeArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        BytecodeArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableRef {
    pub base: HeapObjectRef,
}

impl ScriptContextTableRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_script_context_table(&raw const (*this).base.base),
                v8_fatal,
                c"IsScriptContextTable()"
            );
        }
    }
}

impl Construct for ScriptContextTableRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ScriptContextTableRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionRef {
    pub base: FixedArrayRef,
}

impl ObjectBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayRef::construct(this as *mut FixedArrayRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_object_boilerplate_description(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsObjectBoilerplateDescription()"
            );
        }
    }
}

impl Construct for ObjectBoilerplateDescriptionRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ObjectBoilerplateDescriptionRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayRef {
    pub base: JSObjectRef,
}

impl JSArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_js_array(&raw const (*this).base.base.base.base), v8_fatal, c"IsJSArray()");
        }
    }
}

impl Construct for JSArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoRef {
    pub base: HeapObjectRef,
}

impl ScopeInfoRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_scope_info(&raw const (*this).base.base), v8_fatal, c"IsScopeInfo()");
        }
    }
}

impl Construct for ScopeInfoRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ScopeInfoRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoRef {
    pub base: HeapObjectRef,
}

impl SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_shared_function_info(&raw const (*this).base.base),
                v8_fatal,
                c"IsSharedFunctionInfo()"
            );
        }
    }

    #[inline]
    pub unsafe fn is_inlineable(this: *const Self, code_kind: CodeKind, broker: *mut JSHeapBroker) -> bool {
        matches!(Self::get_inlineability(this, code_kind, broker), SharedFunctionInfoInlineability::IsInlineable)
    }
}

impl Construct for SharedFunctionInfoRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        SharedFunctionInfoRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringRef {
    pub base: NameRef,
}

impl StringRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NameRef::construct(this as *mut NameRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_string(&raw const (*this).base.base.base), v8_fatal, c"IsString()");
        }
    }
}

impl Construct for StringRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        StringRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolRef {
    pub base: NameRef,
}

impl SymbolRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NameRef::construct(this as *mut NameRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_symbol(&raw const (*this).base.base.base), v8_fatal, c"IsSymbol()");
        }
    }
}

impl Construct for SymbolRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        SymbolRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayRef {
    pub base: JSObjectRef,
}

impl JSTypedArrayRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_typed_array(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsJSTypedArray()"
            );
        }
    }

    #[inline]
    pub unsafe fn is_off_heap_non_rab_gsab(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Self::is_on_heap(this) && !is_rab_gsab_typed_array_elements_kind(Self::elements_kind(this, broker))
    }
}

impl Construct for JSTypedArrayRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSTypedArrayRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperRef {
    pub base: JSObjectRef,
}

impl JSPrimitiveWrapperRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_primitive_wrapper(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsJSPrimitiveWrapper()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleRef {
    pub base: HeapObjectRef,
}

impl SourceTextModuleRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_source_text_module(&raw const (*this).base.base),
                v8_fatal,
                c"IsSourceTextModule()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescriptionRef {
    pub base: HeapObjectRef,
}

impl TemplateObjectDescriptionRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_template_object_description(&raw const (*this).base.base),
                v8_fatal,
                c"IsTemplateObjectDescription()"
            );
        }
    }
}

impl Construct for TemplateObjectDescriptionRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        TemplateObjectDescriptionRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple2Ref {
    pub base: HeapObjectRef,
}

impl Tuple2Ref {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_tuple2(&raw const (*this).base.base), v8_fatal, c"IsTuple2()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CellRef {
    pub base: HeapObjectRef,
}

impl CellRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_cell(&raw const (*this).base.base), v8_fatal, c"IsCell()");
        }
    }
}

impl Construct for CellRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        CellRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectRef {
    pub base: JSObjectRef,
}

impl JSGlobalObjectRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_global_object(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsJSGlobalObject()"
            );
        }
    }
}

impl Construct for JSGlobalObjectRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSGlobalObjectRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyRef {
    pub base: JSObjectRef,
}

impl JSGlobalProxyRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::construct(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_js_global_proxy(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsJSGlobalProxy()"
            );
        }
    }
}

impl Construct for JSGlobalProxyRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSGlobalProxyRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRef {
    pub base: HeapObjectRef,
}

impl CodeRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::construct(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::is_code(&raw const (*this).base.base), v8_fatal, c"IsCode()");
        }
    }
}

impl Construct for CodeRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        CodeRef::construct(this, data, check_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringRef {
    pub base: StringRef,
}

impl InternalizedStringRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        StringRef::construct(this as *mut StringRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::is_internalized_string(&raw const (*this).base.base.base.base),
                v8_fatal,
                c"IsInternalizedString()"
            );
        }
    }
}

impl Construct for InternalizedStringRef {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        InternalizedStringRef::construct(this, data, check_type)
    }
}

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
    pub unsafe fn handle_to_pointer(handle: MapRef) -> *mut ObjectData { ObjectRef::data(&raw const handle.base.base) }

    #[inline]
    pub unsafe fn pointer_to_handle(ptr: *mut ObjectData) -> MapRef {
        rt::local!(v = MapRef::construct(ptr, true));
        *v
    }
}

#[inline]
pub unsafe fn any_map_is_heap_number(maps: *const ZoneCompactSet<MapRef>) -> bool {
    any_of_const_iterator::<AnyMapIsHeapNumberClosure>(
        ZoneCompactSet::<MapRef>::begin(maps),
        ZoneCompactSet::<MapRef>::end(maps),
        AnyMapIsHeapNumberClosure { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyMapIsHeapNumberClosure {
    pub _empty: u8,
}

impl AnyMapIsHeapNumberClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::is_heap_number_map(&raw const map) }
}

impl Call<MapRef, bool, 0, (), 0> for AnyMapIsHeapNumberClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { AnyMapIsHeapNumberClosure::call(this, map) }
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
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        Self::construct(this, broker, storage, object, kind);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        (*this).object = object;
        (*this).kind = kind;
        // This assignment ensures we don't end up inserting the same object
        // in an endless recursion.
        *storage = this;
        if JSHeapBroker::tracing_enabled(broker) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl::<StdoutStream, 2>(
                        shl_4::<StdoutStream, *const Brief>(
                            shl::<StdoutStream, 3>(
                                shl_3::<StdoutStream, usize>(
                                    shl::<StdoutStream, 13>(
                                        shl_ptr::<Self>(
                                            shl::<StdoutStream, 15>(
                                                shl_string_2(t.live(), {
                                                    JSHeapBroker::trace(t_2.p(), broker);
                                                    t_2.live()
                                                }),
                                                rt::literal(b"Creating data \0"),
                                            ),
                                            this,
                                        ),
                                        rt::literal(b" for handle \0"),
                                    ),
                                    object.base.address(),
                                ),
                                rt::literal(b" (\0"),
                            ),
                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(object.deref_object().base),
                        ),
                        rt::literal(b")\0"),
                    ),
                    b'\n' as i8,
                );
            }
        }
        // It is safe to access read only heap objects and builtins from a
        // background thread. When we read fields of these objects, we may create
        // ObjectData on the background thread.
        // This is safe too since we don't create handles but just get handles from
        // read only root table or builtins table.
        // All other objects need to be canonicalized in a persistent handle scope.
        // See CanonicalPersistentHandle().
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
    pub map: *mut ObjectData,
}

impl HeapObjectData {
    #[inline]
    pub unsafe fn data_instance_type(this: *const Self) -> InstanceType { (*this).data_instance_type }

    #[inline]
    pub unsafe fn map(this: *const Self) -> *mut ObjectData { (*this).map }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellData {
    pub base: HeapObjectData,
    pub property_details: PropertyDetails,
    pub value: *mut ObjectData,
}

impl PropertyCellData {
    #[inline]
    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        check!(Self::serialized(this), c"serialized()");
        (*this).property_details
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut ObjectData { (*this).value }

    #[inline]
    pub unsafe fn serialized(this: *const Self) -> bool { !(*this).value.is_null() }
}

pub unsafe fn get_c_functions_with_signatures(
    ret: *mut ZoneVector<CFunctionInfoWithDetails>,
    function_overloads: Tagged<FixedArray>,
    isolate: *mut Isolate,
    zone: *mut Zone,
) {
    let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        function_overloads.arrow() as *const FixedArrayBase
    ));
    *ret = ZoneVector::<CFunctionInfoWithDetails>::with_size_usize_zone_2(len as usize, zone);
    for i in 0..len {
        let c_function = Foreign::foreign_address::<{ C_FUNCTION_TAG }>(
            cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                function_overloads.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ))
            .arrow(),
        ) as *const CFunction;
        *ZoneVector::<CFunctionInfoWithDetails>::index(ret, i as usize) = CFunctionInfoWithDetails {
            address: (*c_function).get_address() as usize,
            signature: (*c_function).get_type_info(),
        };
    }
}

pub trait Construct_2<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<T>,
        kind: ObjectDataKind,
    );
}

impl PropertyCellData {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<PropertyCell>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<PropertyCell>(object),
            kind,
        );
        (*this).property_details = PropertyDetails::empty(PropertyCellType::NoCell);
        (*this).value = std::ptr::null_mut::<ObjectData>();
    }
}

impl Construct_2<PropertyCell> for PropertyCellData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<PropertyCell>,
        kind: ObjectDataKind,
    ) {
        PropertyCellData::construct(this, broker, storage, instance_type, object, kind)
    }
}

impl PropertyCellData {
    pub unsafe fn cache(this: *mut Self, broker: *mut JSHeapBroker) -> bool {
        if Self::serialized(this) {
            return true;
        }
        let _tracer =
            rt::scoped(TraceScope::with_data(broker, this as *mut ObjectData, c"PropertyCellData::Serialize".as_ptr()));
        let cell =
            cast::<Handle<Object>, Handle<PropertyCell>, PropertyCell, Object>((*(this as *const ObjectData)).object());
        // While this code runs on a background thread, the property cell might
        // undergo state transitions via calls to PropertyCell::Transition. These
        // transitions follow a certain protocol on which we rely here to ensure that
        // we only report success when we can guarantee consistent data. A key
        // property is that after transitioning from cell type A to B (A != B), there
        // will never be a transition back to A, unless A is kConstant and the new
        // value is the hole (i.e. the property cell was invalidated, which is a final
        // state).

        let property_details = PropertyCell::property_details_with_tag(cell.arrow().arrow(), ACQUIRE_LOAD);
        let value = JSHeapBroker::canonical_persistent_handle_object(
            broker,
            PropertyCell::value_with_tag(cell.arrow().arrow(), ACQUIRE_LOAD),
        );
        if JSHeapBroker::object_may_be_uninitialized(broker, DirectHandle::<Object>::from_handle(value)) {
            return false;
        }
        let property_details_again = PropertyCell::property_details_with_tag(cell.arrow().arrow(), ACQUIRE_LOAD);
        if property_details.ne(property_details_again) {
            return false;
        }
        if matches!(property_details.cell_type(), PropertyCellType::InTransition) {
            return false;
        }
        let value_data = JSHeapBroker::try_get_or_create_data_object_2(broker, value, FlagsFooEnum::new());
        if value_data.is_null() {
            return false;
        }
        PropertyCell::check_data_is_compatible(property_details, value.deref_object());
        (*this).property_details = property_details;
        (*this).value = value_data;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverData {
    pub base: HeapObjectData,
}

impl JSReceiverData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSReceiver>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<JSReceiver>(object),
            kind,
        );
    }
}

impl Construct_2<JSReceiver> for JSReceiverData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSReceiver>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectData {
    pub base: JSReceiverData,
}

impl JSObjectData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSObject>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::construct(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle::<JSReceiver>::from_handle::<JSObject>(object),
            kind,
        );
    }
}

impl Construct_2<JSObject> for JSObjectData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSObject>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyData {
    pub base: JSReceiverData,
}

impl JSProxyData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSProxy>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::construct(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle::<JSReceiver>::from_handle::<JSProxy>(object),
            kind,
        );
    }
}

impl Construct_2<JSProxy> for JSProxyData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSProxy>,
        kind: ObjectDataKind,
    ) {
        JSProxyData::construct(this, broker, storage, instance_type, object, kind)
    }
}

/// Separate function for racy HeapNumber value read, so that we can explicitly
/// suppress it in TSAN.
pub unsafe fn racy_read_heap_number_bits(value: Tagged<HeapNumber>) -> usize {
    let result = HeapNumber::value_as_bits(value.arrow());
    result
}

pub unsafe fn get_own_fast_constant_data_property_from_heap(
    broker: *mut JSHeapBroker,
    holder: JSObjectRef,
    representation: Representation,
    field_index: FieldIndex,
) -> optional<TaggedObject> {
    let mut constant = optional::<TaggedObject>::new();
    // This check to ensure the live map is the same as the cached map to
    // to protect us against reads outside the bounds of the heap. This could
    // happen if the Ref was created in a prior GC epoch, and the object
    // shrunk in size. It might end up at the edge of a heap boundary. If
    // we see that the map is the same in this GC epoch, we are safe.
    let map = HeapObject::map_with_tag(
        JSObjectRef::object(&raw const holder).arrow().arrow() as *const HeapObject,
        ACQUIRE_LOAD,
    );
    if MapRef::object(&HeapObjectRef::map(&raw const holder.base.base, broker)).deref().base.base.ne(map.base.base) {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 32>(
                                    shl::<StdoutStream, 3>(
                                        shl_js_object_ref(
                                            shl::<StdoutStream, 17>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"Map changed for \0"),
                                            ),
                                            holder,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            348,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return optional::new();
    }
    if field_index.is_inobject() {
        // The main thread can store into this field while we read it. The race is
        // benign: the snapshot protocol keeps the load in bounds, and
        // OwnConstantDataPropertyDependency revalidates the value on the main
        // thread.
        constant = JSObject::raw_inobject_property_at(
            JSObjectRef::object(&raw const holder).arrow().arrow(),
            map,
            field_index,
        );
        if !constant.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 19>(
                                                shl_js_object_ref(
                                                    shl::<StdoutStream, 19>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Constant field in \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b" is unsafe to read\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                362,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::new();
        }
    } else {
        let raw_properties_or_hash = JSReceiver::raw_properties_or_hash_with_tag(
            JSObjectRef::object(&raw const holder).arrow().arrow() as *const JSReceiver,
            RELAXED_LOAD,
        );
        // Ensure that the object is safe to inspect.
        if JSHeapBroker::object_may_be_uninitialized_tagged(broker, raw_properties_or_hash.base) {
            return optional::new();
        }
        if !is_property_array(raw_properties_or_hash.base) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 2>(
                                                shl_js_object_ref(
                                                    shl::<StdoutStream, 45>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Expected PropertyArray for backing store in \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b".\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                375,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::new();
        }
        let properties = cast::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            Tagged<PropertyArray>,
            PropertyArray,
            UnionSwissNameDictionary,
        >(raw_properties_or_hash);
        let array_index = field_index.outobject_array_index();
        if (array_index as u32)
            < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length_with_acquire_load_tag(
                properties.arrow(),
                ACQUIRE_LOAD,
            ))
        {
            optional::<TaggedObject>::assign_v(&raw mut constant, PropertyArray::get(properties.arrow(), array_index));
        } else {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 18>(
                                                shl_js_object_ref(
                                                    shl::<StdoutStream, 19>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Backing store for \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b" not long enough.\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                386,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::new();
        }
    }
    // We might read the uninitialized sentinel, if we race with the main
    // thread adding a new property to the object (having set the map, but not
    // yet initialised the property value). Since this is a tight race, it won't
    // happen very often, so we can just abort the load.
    // TODO(leszeks): We could instead sleep/yield and spin the load, since the
    // timing on this is tight enough that we wouldn't delay the compiler thread
    // by much.
    if is_uninitialized_hole_object(*optional::<TaggedObject>::value_mut(&raw mut constant))
        || is_uninitialized_heap_number(*optional::<TaggedObject>::value_mut(&raw mut constant))
    {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 32>(
                                    shl::<StdoutStream, 3>(
                                        shl::<StdoutStream, 29>(
                                            shl::<StdoutStream, 9>(
                                                shl_string_2(t.live(), {
                                                    JSHeapBroker::trace(t_2.p(), broker);
                                                    t_2.live()
                                                }),
                                                rt::literal(b"Missing \0"),
                                            ),
                                            rt::literal(b"Read uninitialized property.\0"),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            399,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return optional::new();
    }
    // {constant} needs to pass the gc predicate before we can introspect on it.
    if JSHeapBroker::object_may_be_uninitialized_tagged(broker, *optional::<TaggedObject>::value_mut(&raw mut constant))
    {
        return optional::new();
    }
    // Ensure that {constant} matches the {representation} we expect for the
    // field.
    if !Object::fits_representation(*optional::<TaggedObject>::deref_mut(&raw mut constant), representation, false) {
        let rep_string: *const i8 = if is_smi_object(*optional::<TaggedObject>::deref_mut(&raw mut constant)) {
            c"Smi".as_ptr()
        } else {
            (if is_heap_number(*optional::<TaggedObject>::deref_mut(&raw mut constant)) {
                rt::literal(b"HeapNumber\0")
            } else {
                rt::literal(b"HeapObject\0")
            }) as *const i8
        };
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 32>(
                                    shl::<StdoutStream, 3>(
                                        shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                            shl::<StdoutStream, 19>(
                                                shl_4::<StdoutStream, *const Representation>(
                                                    shl::<StdoutStream, 12>(
                                                        shl_js_object_ref(
                                                            shl::<StdoutStream, 31>(
                                                                shl::<StdoutStream, 9>(
                                                                    shl_string_2(t.live(), {
                                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                                        t_2.live()
                                                                    }),
                                                                    rt::literal(b"Missing \0"),
                                                                ),
                                                                rt::literal(b"Mismatched representation for \0"),
                                                            ),
                                                            holder,
                                                        ),
                                                        rt::literal(b". Expected \0"),
                                                    ),
                                                    &raw const representation,
                                                ),
                                                rt::literal(b", but object is a \0"),
                                            ),
                                            rep_string,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            415,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        return optional::new();
    }
    constant
}

/// Tries to get the property at {dict_index}. If we are within bounds of the
/// object, we are guaranteed to see valid heap words even if the data is wrong.
pub unsafe fn get_own_dictionary_property_from_heap(
    broker: *mut JSHeapBroker,
    receiver: DirectHandle<JSObject>,
    dict_index: InternalIndex,
) -> OptionalRef<ObjectRef> {
    // dictionary_property_at will check that we are within the bounds of the
    // object.
    let mut maybe_constant =
        JSObject::dictionary_property_at_js_object(receiver, dict_index, Isolate::heap(JSHeapBroker::isolate(broker)));
    if !maybe_constant.to_bool() {
        return OptionalRef::new();
    }
    let constant = JSHeapBroker::canonical_persistent_handle_object(
        broker,
        *optional::<TaggedObject>::value_mut(&raw mut maybe_constant),
    );
    try_make_ref_handle_object(broker, constant, FlagsFooEnum::new())
}

/// Separate function for racy JSTypedArray length read, so that we can
/// explicitly suppress it in TSAN.
pub unsafe fn racy_read_js_typed_array_length(object: Tagged<JSTypedArray>) -> usize {
    let field_address = HeapObject::address(object.arrow() as *const HeapObject)
        .wrapping_add(offset_of!(JSArrayBufferView, raw_byte_length));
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

impl JSTypedArrayData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSTypedArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSTypedArray>(object),
            kind,
        );
        let length = racy_read_js_typed_array_length(object.deref());
        if JSArrayBuffer::was_detached_with_acquire_load_tag(
            JSArrayBufferView::buffer(object.arrow().arrow() as *const JSArrayBufferView).arrow(),
            ACQUIRE_LOAD,
        ) {
            (*this).byte_length = 0;
        } else {
            (*this).byte_length = length;
        }
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize { (*this).byte_length }
}

impl Construct_2<JSTypedArray> for JSTypedArrayData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSTypedArray>,
        kind: ObjectDataKind,
    ) {
        JSTypedArrayData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewData {
    pub base: JSObjectData,
}

impl JSDataViewData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSDataView>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSDataView>(object),
            kind,
        );
    }
}

impl Construct_2<JSDataView> for JSDataViewData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSDataView>,
        kind: ObjectDataKind,
    ) {
        JSDataViewData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperData {
    pub base: JSObjectData,
}

impl JSPrimitiveWrapperData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSPrimitiveWrapper>(object),
            kind,
        );
    }
}

impl Construct_2<JSPrimitiveWrapper> for JSPrimitiveWrapperData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) {
        JSPrimitiveWrapperData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionData {
    pub base: JSObjectData,
}

impl JSBoundFunctionData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSBoundFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSBoundFunction>(object),
            kind,
        );
    }
}

impl Construct_2<JSBoundFunction> for JSBoundFunctionData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSBoundFunction>,
        kind: ObjectDataKind,
    ) {
        JSBoundFunctionData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionData {
    pub base: JSObjectData,
    /// Only used while this data is queued for caching, see
    /// JSHeapBroker::drain_js_function_cache_worklist.
    pub next_in_cache_worklist: *mut JSFunctionData,
    pub used_fields: FlagsFooEnum,
    pub prototype_or_initial_map: *mut ObjectData,
    pub has_initial_map: bool,
    pub has_instance_prototype: bool,
    pub prototype_requires_runtime_lookup: bool,
    pub context: *mut ObjectData,
    /// Derives from prototype_or_initial_map.
    pub initial_map: *mut MapData,
    /// Derives from prototype_or_initial_map.
    pub instance_prototype: *mut ObjectData,
    pub shared: *mut ObjectData,
    pub feedback_cell: *mut ObjectData,
    /// Derives from
    /// prototype_or_initial_map.
    pub initial_map_instance_size_with_min_slack: i32,
}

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
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSFunction>(object),
            kind,
        );
        (*this).next_in_cache_worklist = std::ptr::null_mut::<Self>();
        (*this).used_fields = FlagsFooEnum::new();
        (*this).prototype_or_initial_map = std::ptr::null_mut::<ObjectData>();
        (*this).has_initial_map = false;
        (*this).has_instance_prototype = false;
        (*this).prototype_requires_runtime_lookup = false;
        (*this).context = std::ptr::null_mut::<ObjectData>();
        (*this).initial_map = std::ptr::null_mut::<MapData>();
        (*this).instance_prototype = std::ptr::null_mut::<ObjectData>();
        (*this).shared = std::ptr::null_mut::<ObjectData>();
        (*this).feedback_cell = std::ptr::null_mut::<ObjectData>();
        JSHeapBroker::add_to_js_function_cache_worklist(broker, this);
    }

    #[inline]
    pub unsafe fn has_initial_map(this: *const Self) -> bool { (*this).has_initial_map }

    #[inline]
    pub unsafe fn has_instance_prototype(this: *const Self) -> bool { (*this).has_instance_prototype }

    #[inline]
    pub unsafe fn prototype_requires_runtime_lookup(this: *const Self) -> bool {
        (*this).prototype_requires_runtime_lookup
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut ObjectData { (*this).context }

    #[inline]
    pub unsafe fn initial_map(this: *const Self) -> *mut MapData { (*this).initial_map }

    #[inline]
    pub unsafe fn instance_prototype(this: *const Self) -> *mut ObjectData { (*this).instance_prototype }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> *mut ObjectData { (*this).shared }

    #[inline]
    pub unsafe fn raw_feedback_cell(this: *const Self) -> *mut ObjectData { (*this).feedback_cell }

    #[inline]
    pub unsafe fn initial_map_instance_size_with_min_slack(this: *const Self) -> i32 {
        (*this).initial_map_instance_size_with_min_slack
    }

    #[inline]
    pub unsafe fn has_any_used_field(this: *const Self) -> bool { (*this).used_fields.to_u32() != 0 }

    #[inline]
    pub unsafe fn has_used_field(this: *const Self, used_field: UsedField) -> bool {
        bitand_4::<UsedField, u32>((*this).used_fields, used_field).to_u32() != 0
    }

    #[inline]
    pub unsafe fn set_used_field(this: *mut Self, used_field: UsedField) {
        FlagsFooEnum::bitor_assign(&raw mut (*this).used_fields, used_field);
    }
}

impl Construct_2<JSFunction> for JSFunctionData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeData {
    pub base: JSFunctionData,
}

impl JSFunctionWithoutPrototypeData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::construct(this as *mut JSFunctionData, broker, storage, instance_type, object, kind);
    }
}

impl Construct_2<JSFunction> for JSFunctionWithoutPrototypeData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionWithoutPrototypeData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeData {
    pub base: JSFunctionData,
}

impl JSFunctionWithPrototypeData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::construct(this as *mut JSFunctionData, broker, storage, instance_type, object, kind);
    }
}

impl Construct_2<JSFunction> for JSFunctionWithPrototypeData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionWithPrototypeData::construct(this, broker, storage, instance_type, object, kind)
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

impl BigIntData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<BigInt>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<BigInt>(object),
            kind,
        );
        (*this).as_uint64 = BigInt::as_uint64(object.arrow().arrow(), std::ptr::null_mut::<bool>());
        (*this).as_int64 = BigInt::as_int64(object.arrow().arrow(), &raw mut (*this).lossless);
    }

    #[inline]
    pub unsafe fn as_uint64(this: *const Self) -> usize { (*this).as_uint64 }

    #[inline]
    pub unsafe fn as_int64(this: *const Self, lossless: *mut bool) -> isize {
        *lossless = (*this).lossless;
        (*this).as_int64
    }
}

impl Construct_2<BigInt> for BigIntData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<BigInt>,
        kind: ObjectDataKind,
    ) {
        BigIntData::construct(this, broker, storage, instance_type, object, kind)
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

impl MapData {
    #[inline]
    pub unsafe fn instance_type(this: *const Self) -> InstanceType { (*this).instance_type }

    #[inline]
    pub unsafe fn instance_size(this: *const Self) -> i32 { (*this).instance_size }

    #[inline]
    pub unsafe fn bit_field2(this: *const Self) -> MapBits2 { (*this).bit_field2 }

    #[inline]
    pub unsafe fn bit_field3(this: *const Self) -> MapBits3 { (*this).bit_field3 }

    #[inline]
    pub unsafe fn in_object_properties(this: *const Self) -> i32 {
        check!(is_js_object(Self::instance_type(this)), c"InstanceTypeChecker::IsJSObject(instance_type())");
        (*this).in_object_properties
    }

    #[inline]
    pub unsafe fn get_in_object_properties_start_in_words(this: *const Self) -> u8 {
        (*this).inobject_properties_start_or_constructor_function_index
    }

    #[inline]
    pub unsafe fn get_constructor_function_index(this: *const Self) -> i32 {
        (*this).inobject_properties_start_or_constructor_function_index as i32
    }

    #[inline]
    pub unsafe fn unused_property_fields(this: *const Self) -> i32 { (*this).unused_property_fields }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool { (*this).is_abandoned_prototype_map }
}

pub unsafe fn instance_size_with_min_slack(mut broker: *mut JSHeapBroker, map: MapRef) -> i32 {
    // This operation is split into two phases (1. map collection, 2. map
    // processing). This is to avoid having to take two locks
    // (full_transition_array_access and map_updater_access) at once and thus
    // having to deal with related deadlock issues.
    let mut maps = ZoneVector::<Handle<Map>>::new(JSHeapBroker::zone(broker));
    ZoneVector::<Handle<Map>>::push_back_move(&raw mut maps, &mut MapRef::object(&raw const map));
    // Has to be an initial map.
    {
        rt::temp!(t, function_107);
        TransitionsAccessor::traverse_transition_tree(
            &mut TransitionsAccessor::new(
                JSHeapBroker::isolate(broker),
                MapRef::object(&raw const map).deref(),
                CONCURRENT_ACCESS,
            ),
            {
                function_107::construct::<InstanceSizeWithMinSlackClosure>(
                    t.p(),
                    InstanceSizeWithMinSlackClosure { maps: &raw mut maps, broker: &raw mut broker },
                );
                t.live()
            },
        );
    }
    // The lock is needed for unused_property_fields and instance_size_from_slack.
    rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(broker));
    let mut slack: i32 = i32::MAX;
    for at_1 in rt::each(ZoneVector::<Handle<Map>>::begin(&raw mut maps), ZoneVector::<Handle<Map>>::end(&raw mut maps))
    {
        let m = DirectHandle::<Map>::from_handle(*at_1);
        slack = slack.min(Map::unused_property_fields(m.arrow().arrow().arrow()));
    }
    Map::instance_size_from_slack(MapRef::object(&raw const map).arrow().arrow(), slack)
}

pub const CONCURRENT_ACCESS: bool = true;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceSizeWithMinSlackClosure {
    pub maps: *mut ZoneVector<Handle<Map>>,
    pub broker: *mut *mut JSHeapBroker,
}

impl InstanceSizeWithMinSlackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: Tagged<Map>) {
        ZoneVector::<Handle<Map>>::push_back_move(
            (*this).maps,
            &mut JSHeapBroker::canonical_persistent_handle::<Map>(*(*this).broker, m),
        );
    }
}

impl builtins_array_gen::Call<Tagged<Map>, ()> for InstanceSizeWithMinSlackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: Tagged<Map>) { InstanceSizeWithMinSlackClosure::call(this, m) }
}

impl JSFunctionData {
    /// IMPORTANT: Keep this sync'd with JSFunctionData::is_consistent_with_heap_state.
    /// IMPORTANT: This runs deferred (see
    /// JSHeapBroker::drain_js_function_cache_worklist) and must therefore not read
    /// cached fields of another JSFunctionData, which may not be cached yet; the
    /// DCHECKs in the accessors guard against that. Reading ObjectData kinds and
    /// MapData is fine, both are complete once their constructor has run.
    pub unsafe fn cache(this: *mut Self, broker: *mut JSHeapBroker) {
        let _tracer =
            rt::scoped(TraceScope::with_data(broker, this as *mut ObjectData, c"JSFunctionData::Cache".as_ptr()));
        let function =
            DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                (*(this as *const ObjectData)).object(),
            ));
        // This function may run on the background thread and thus must be individual
        // fields in a thread-safe manner. Consistency between fields is *not*
        // guaranteed here, instead we verify it in `is_consistent_with_heap_state`,
        // called during job finalization. Relaxed loads are thus okay: we're
        // guaranteed to see an initialized JSFunction object, and after
        // initialization fields remain in a valid state.

        // `context` can be updated in-place with a newly allocated Context by
        // `Compiler::get_function_from_eval` using `RELEASE_STORE`, so it needs
        // `ACQUIRE_LOAD` to synchronize with the new Context's initialization.
        let context = make_ref_assume_memory_fence::<Tagged<Context>, ContextRef, Context>(
            broker,
            JSFunction::context_with_acquire_load_tag(function.arrow().arrow().arrow(), ACQUIRE_LOAD),
        );
        (*this).context = ObjectRef::data(&raw const context.base.base);
        let shared =
            make_ref_assume_memory_fence::<Tagged<SharedFunctionInfo>, SharedFunctionInfoRef, SharedFunctionInfo>(
                broker,
                JSFunction::shared_with_relaxed_load_tag(function.arrow().arrow().arrow(), RELAXED_LOAD),
            );
        (*this).shared = ObjectRef::data(&raw const shared.base.base);
        if JSFunction::has_prototype_slot(function.arrow().arrow().arrow()) {
            (*this).prototype_or_initial_map =
                JSHeapBroker::get_or_create_data::<TaggedUnion<UnionMapTheHole>, UnionMapTheHole>(
                    broker,
                    JSFunction::prototype_or_initial_map(function.arrow().arrow().arrow(), ACQUIRE_LOAD),
                    FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE),
                );
            // See JSFunctionWithPrototype::has_instance_prototype().
            (*this).has_instance_prototype =
                (*this).prototype_or_initial_map != ObjectRef::data(&JSHeapBroker::the_hole_value(broker).base);
            if (*this).has_instance_prototype {
                // Unwrap prototype_or_initial_map to get initial map and instance
                // prototype values. See JSFunction::initial_map() and
                // JSFunction::instance_prototype().
                let mut proto_or_map = (*this).prototype_or_initial_map;
                if ObjectData::is_tuple2(proto_or_map) {
                    let tuple =
                        cast::<TaggedObject, Tagged<Tuple2>, Tuple2, Object>((*proto_or_map).object().deref_object());
                    proto_or_map = JSHeapBroker::get_or_create_data_object(
                        broker,
                        Tuple2::value1_with_acquire_load_tag(tuple.arrow(), ACQUIRE_LOAD),
                        FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE),
                    );
                }
                (*this).has_initial_map = ObjectData::is_map(proto_or_map);
                if (*this).has_initial_map {
                    (*this).initial_map = ObjectData::as_map(proto_or_map);
                    let initial_map_ref =
                        try_make_ref_from_data::<MapRef>(broker, (*this).initial_map as *mut ObjectData).value();
                    if MapRef::is_inobject_slack_tracking_in_progress(&raw const initial_map_ref) {
                        (*this).initial_map_instance_size_with_min_slack =
                            instance_size_with_min_slack(broker, initial_map_ref);
                    } else {
                        (*this).initial_map_instance_size_with_min_slack =
                            MapRef::instance_size(&raw const initial_map_ref);
                    }
                    check_gt!(
                        (*this).initial_map_instance_size_with_min_slack,
                        0,
                        c"initial_map_instance_size_with_min_slack_ > 0"
                    );
                    (*this).instance_prototype =
                        ObjectRef::data(&make_ref_assume_memory_fence_2::<TaggedJSPrototype, Union<JSReceiver, Null>>(
                            broker,
                            Map::prototype(
                                cast::<Handle<Object>, Handle<Map>, Map, Object>(
                                    (*((*this).initial_map as *const ObjectData)).object(),
                                )
                                .arrow()
                                .arrow(),
                            ),
                        ));
                } else {
                    (*this).instance_prototype = proto_or_map;
                }
            }
        }
        (*this).prototype_requires_runtime_lookup =
            JSFunction::prototype_requires_runtime_lookup(function.arrow().arrow().arrow());
        let feedback_cell = make_ref_assume_memory_fence::<Tagged<FeedbackCell>, FeedbackCellRef, FeedbackCell>(
            broker,
            JSFunction::raw_feedback_cell_with_acquire_load_tag(function.arrow().arrow().arrow(), ACQUIRE_LOAD),
        );
        (*this).feedback_cell = ObjectRef::data(&raw const feedback_cell.base.base);
    }

    /// IMPORTANT: Keep this sync'd with JSFunctionData::cache.
    pub unsafe fn is_consistent_with_heap_state(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let f = DirectHandle::<JSFunction>::from_handle(
            cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>((*(this as *const ObjectData)).object()),
        );
        if (*(*this).context).object().deref_object().base.ne(JSFunction::context(f.arrow().arrow().arrow()).base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 20>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::context\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                828,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        let _cmp = cmp_eq_impl_shared_function_info_2(
            (*(*this).shared).object().deref_object(),
            JSFunction::shared(f.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"*shared_->object() == f->shared()");
        if JSFunction::has_prototype_slot(f.arrow().arrow().arrow()) {
            if Self::has_used_field(this, Self::PROTOTYPE_OR_INITIAL_MAP)
                && (*(*this).prototype_or_initial_map)
                    .object()
                    .deref_object()
                    .base
                    .ne(JSFunction::prototype_or_initial_map(f.arrow().arrow().arrow(), ACQUIRE_LOAD).base.base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 37>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::prototype_or_initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    838,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::HAS_INITIAL_MAP)
                && (*this).has_initial_map != JSFunction::has_initial_map(f.arrow().arrow().arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 28>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::has_initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    843,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::HAS_INSTANCE_PROTOTYPE)
                && (*this).has_instance_prototype != JSFunction::has_instance_prototype(f.arrow().arrow().arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 35>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::has_instance_prototype\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    848,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
        }
        if Self::has_initial_map(this) {
            if Self::has_used_field(this, Self::INITIAL_MAP)
                && (*((*this).initial_map as *const ObjectData))
                    .object()
                    .deref_object()
                    .base
                    .ne(JSFunction::initial_map(f.arrow().arrow().arrow()).base.base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    859,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::INITIAL_MAP_INSTANCE_SIZE_WITH_MIN_SLACK)
                && (*this).initial_map_instance_size_with_min_slack
                    != JSFunction::compute_instance_size_with_min_slack(
                        f.arrow().arrow().arrow(),
                        JSHeapBroker::isolate(broker),
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 44>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::ComputeInstanceSizeWithMinSlack\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    866,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
        }
        if (*this).has_instance_prototype {
            if Self::has_used_field(this, Self::INSTANCE_PROTOTYPE)
                && (*(*this).instance_prototype).object().deref_object().base.ne(JSFunction::instance_prototype(
                    f.arrow().arrow().arrow(),
                )
                .base
                .base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 32>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 31>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::instance_prototype\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    876,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
        }
        if Self::has_used_field(this, Self::PROTOTYPE_REQUIRES_RUNTIME_LOOKUP)
            && (*this).prototype_requires_runtime_lookup
                != JSFunction::prototype_requires_runtime_lookup(f.arrow().arrow().arrow())
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 43>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::PrototypeRequiresRuntimeLookup\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                885,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        if Self::has_used_field(this, Self::FEEDBACK_CELL)
            && (*(*this).feedback_cell).object().deref_object().base.ne(JSFunction::raw_feedback_cell(
                f.arrow().arrow().arrow(),
            )
            .base
            .base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl::<StdoutStream, 30>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::raw_feedback_cell\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                891,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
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
    pub unsafe fn is_consistent_with_heap_state(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        JSFunctionData::is_consistent_with_heap_state(
            ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
            broker,
        )
    }
}

impl HeapObjectData {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        kind: ObjectDataKind,
    ) {
        ObjectData::construct(
            this as *mut ObjectData,
            broker,
            storage,
            Handle::<Object>::from_handle::<HeapObject>(object),
            kind,
        );
        (*this).data_instance_type = instance_type;
        (*this).map = std::ptr::null_mut::<ObjectData>();
        // At this point, this object may already be in the RefsMap. get_or_create_data
        // will lookup objects in there. If (e.g. due to in-sandbox corruption) the
        // object graph is such that we end up retrieving ourselves from the RefsMap
        // in the recursive get_or_create_data call, then we'll see uninitialized data
        // for the map field. To avoid this, initialize it to nullptr first.
        (*this).map = JSHeapBroker::get_or_create_data::<Tagged<Map>, Map>(
            broker,
            HeapObject::map_with_tag(object.arrow_heap_object().arrow(), ACQUIRE_LOAD),
            FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE),
        );
        check_implies!(
            matches!(JSHeapBroker::mode(broker), BrokerMode::Serialized),
            matches!(kind, ObjectDataKind::BackgroundSerializedHeapObject),
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }
}

impl Construct_2<HeapObject> for HeapObjectData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(this, broker, storage, instance_type, object, kind)
    }
}

impl HeapObjectData {
    pub unsafe fn construct_with_map(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        map: MapRef,
        kind: ObjectDataKind,
    ) {
        ObjectData::construct(
            this as *mut ObjectData,
            broker,
            storage,
            Handle::<Object>::from_handle::<HeapObject>(object),
            kind,
        );
        (*this).data_instance_type = instance_type;
        (*this).map = ObjectRef::data(&raw const map.base.base);
        check_implies!(
            matches!(JSHeapBroker::mode(broker), BrokerMode::Serialized),
            matches!(kind, ObjectDataKind::BackgroundSerializedHeapObject),
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn try_get_boolean_value(this: *const Self, broker: *mut JSHeapBroker) -> optional<bool> {
        // Keep in sync with Object::boolean_value.
        let result = Self::try_get_boolean_value_impl(this, broker);
        result
    }

    pub unsafe fn try_get_boolean_value_impl(this: *const Self, broker: *mut JSHeapBroker) -> optional<bool> {
        let o = (*(this as *const ObjectData)).object().deref_object();
        let t = Self::get_map_instance_type(this);
        if is_true_object(o) {
            return optional::from_v(true);
        } else if is_false_object(o) {
            return optional::from_v(false);
        } else if is_null_or_undefined(o) {
            return optional::from_v(false);
        } else if {
            rt::local!(t_2 = MapRef::construct(Self::map(this), true));
            MapRef::is_undetectable(t_2)
        } {
            // Undetectable object is false.
            return optional::from_v(false);
        } else if is_string(t) {
            // TODO(jgruber): Implement in possible cases.
            return optional::<bool>::new_bool();
        } else if instance_type::is_heap_number(t) {
            return optional::<bool>::new_bool();
        } else if is_bigint(t) {
            return optional::<bool>::new_bool();
        }
        optional::from_v(true)
    }

    pub unsafe fn get_map_instance_type(this: *const Self) -> InstanceType {
        let map_data = Self::map(this);
        if (*map_data).should_access_heap() {
            // The map instance type is used to check if a static_cast to the right
            // subclass is valid. We shouldn't read the value from the heap except if
            // it's coming from the ReadOnly pages.
            let _cmp = cmp_eq_impl_object_data_kind((*map_data).kind(), ObjectDataKind::UnserializedReadOnlyHeapObject);
            rt::check!(_cmp, v8_fatal, c"map_data->kind() == kUnserializedReadOnlyHeapObject");
            return Map::instance_type(
                cast::<Handle<Object>, Handle<Map>, Map, Object>((*map_data).object()).arrow().arrow(),
            );
        }
        if this as *const ObjectData == map_data as *const ObjectData {
            // Handle infinite recursion in case this object is a meta map (i.e. has
            // itself as a map) by customizing ObjectData::as_map() implementation
            // for the meta map case and reading instance type from this MapData
            // object.
            sbxcheck!(is_map((*this).data_instance_type), c"InstanceTypeChecker::IsMap(data_instance_type_)");
            let _cmp = cmp_eq_impl_object_data_kind(
                (*(this as *const ObjectData)).kind(),
                ObjectDataKind::BackgroundSerializedHeapObject,
            );
            rt::check!(_cmp, v8_fatal, c"kind() == kBackgroundSerializedHeapObject");
            return MapData::instance_type(this as *const MapData);
        }
        MapData::instance_type(ObjectData::as_map(map_data))
    }
}

pub unsafe fn is_read_only_length_descriptor(broker: *mut JSHeapBroker, jsarray_map: MapRef) -> bool {
    let descriptors = MapRef::instance_descriptors(&raw const jsarray_map, broker);
    const {
        assert!(
            offset_of!(JSArray, length) == JSObject::HEADER_SIZE as usize,
            "The length should be the first property on the descriptor array"
        )
    };
    let offset = InternalIndex::new(0);
    DescriptorArrayRef::get_property_details(&raw const descriptors, offset).is_read_only()
}

/// Important: this predicate does not check Protectors::is_no_elements_intact. The
/// compiler checks protectors through the compilation dependency mechanism; it
/// doesn't make sense to do that here as part of every MapData construction.
/// Callers *must* take care to take the correct dependency themselves.
pub unsafe fn supports_fast_array_iteration(broker: *mut JSHeapBroker, map: MapRef) -> bool {
    if MapRef::instance_type(&raw const map) != instance_types::JS_ARRAY_TYPE
        || !is_fast_elements_kind(MapRef::elements_kind(&raw const map))
    {
        return false;
    }
    let prototype = MapRef::prototype(&raw const map, broker);
    ObjectRef::is_js_array(&raw const prototype.base)
        && JSObjectRef::is_array_or_object_prototype(&ObjectRef::as_js_array(&raw const prototype.base).base, broker)
}

pub unsafe fn supports_fast_array_resize(broker: *mut JSHeapBroker, map: MapRef) -> bool {
    supports_fast_array_iteration(broker, map)
        && MapRef::is_extensible(&raw const map)
        && !MapRef::is_dictionary_map(&raw const map)
        && !is_read_only_length_descriptor(broker, map)
}

impl MapData {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<Map>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<Map>(object),
            kind,
        );
        (*this).bit_field2 = MapBits2::new();
        (*this).bit_field3 = MapBits3::new();
        // This lock ensure that MapData can always be background-serialized, i.e.
        // while the lock is held the Map object may not be modified (except in
        // benign ways).
        // TODO(jgruber): Consider removing this lock by being smrt.
        rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(broker));
        // When background serializing the map, we can perform a lite serialization
        // since the MapRef will read some of the Map's fields directly.
        (*this).instance_type = Map::instance_type(object.arrow().arrow());
        (*this).instance_size = Map::instance_size(object.arrow().arrow());
        (*this).inobject_properties_start_or_constructor_function_index =
            Map::inobject_properties_start_or_constructor_function_index(object.arrow().arrow());
        (*this).bit_field2 = Map::bit_field2(object.arrow().arrow());
        // Both bit_field3 (and below bit_field) are special fields: Even though most
        // of the individual bits inside of the bitfield could be read / written
        // non-atomically, the bitfield itself has to use atomic relaxed accessors
        // since some fields since can be modified in live objects.
        // TODO(solanes, v8:7790): Assess if adding the exclusive lock in more places
        // (e.g for set_has_non_instance_prototype) makes sense. Pros: these fields
        // can use the non-atomic accessors. Cons: We would be acquiring an exclusive
        // lock in more places.
        (*this).bit_field3 = Map::relaxed_bit_field3(object.arrow().arrow());
        (*this).is_abandoned_prototype_map = Map::is_abandoned_prototype_map(object.arrow().arrow());
        if is_js_object((*this).instance_type) {
            (*this).unused_property_fields = Map::unused_property_fields(object.arrow().arrow());
            (*this).in_object_properties = ((*this).instance_size >> TAGGED_SIZE_LOG2)
                - (*this).inobject_properties_start_or_constructor_function_index as i32;
        } else {
            (*this).unused_property_fields = 0;
            (*this).in_object_properties = 0;
        }
    }
}

impl Construct_2<Map> for MapData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<Map>,
        kind: ObjectDataKind,
    ) {
        MapData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseData {
    pub base: HeapObjectData,
    pub length: u32,
}

impl FixedArrayBaseData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArrayBase>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<FixedArrayBase>(object),
            kind,
        );
        (*this).length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length_with_tag(
            object.arrow().arrow(),
            ACQUIRE_LOAD,
        ));
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }
}

impl Construct_2<FixedArrayBase> for FixedArrayBaseData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArrayBase>,
        kind: ObjectDataKind,
    ) {
        FixedArrayBaseData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayData {
    pub base: FixedArrayBaseData,
}

impl FixedArrayData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArray>,
        kind: ObjectDataKind,
    ) {
        FixedArrayBaseData::construct(
            this as *mut FixedArrayBaseData,
            broker,
            storage,
            instance_type,
            Handle::<FixedArrayBase>::from_handle::<FixedArray>(object),
            kind,
        );
    }
}

impl Construct_2<FixedArray> for FixedArrayData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArray>,
        kind: ObjectDataKind,
    ) {
        FixedArrayData::construct(this, broker, storage, instance_type, object, kind)
    }
}

/// Only used in JSNativeContextSpecialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableData {
    pub base: HeapObjectData,
}

impl ScriptContextTableData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<ScriptContextTable>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::construct(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::from_handle::<ScriptContextTable>(object),
            kind,
        );
    }
}

impl Construct_2<ScriptContextTable> for ScriptContextTableData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<ScriptContextTable>,
        kind: ObjectDataKind,
    ) {
        ScriptContextTableData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayData {
    pub base: JSObjectData,
}

impl JSArrayData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSArray>(object),
            kind,
        );
    }
}

impl Construct_2<JSArray> for JSArrayData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSArray>,
        kind: ObjectDataKind,
    ) {
        JSArrayData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectData {
    pub base: JSObjectData,
}

impl JSGlobalObjectData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalObject>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSGlobalObject>(object),
            kind,
        );
    }
}

impl Construct_2<JSGlobalObject> for JSGlobalObjectData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalObject>,
        kind: ObjectDataKind,
    ) {
        JSGlobalObjectData::construct(this, broker, storage, instance_type, object, kind)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyData {
    pub base: JSObjectData,
}

impl JSGlobalProxyData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::construct(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::from_handle::<JSGlobalProxy>(object),
            kind,
        );
    }
}

impl Construct_2<JSGlobalProxy> for JSGlobalProxyData {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) {
        JSGlobalProxyData::construct(this, broker, storage, instance_type, object, kind)
    }
}

impl ObjectData {
    pub unsafe fn is_accessor_info(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_accessor_info((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_accessor_info(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_accessor_info(instance_type)
    }

    pub unsafe fn is_allocation_site(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_allocation_site((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_allocation_site(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_allocation_site(instance_type)
    }

    pub unsafe fn is_array_boilerplate_description(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_array_boilerplate_description((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_array_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_array_boilerplate_description(instance_type)
    }

    pub unsafe fn is_bigint(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return heap_object::is_bigint((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !is_bigint(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        is_bigint(instance_type)
    }

    pub unsafe fn is_bytecode_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_bytecode_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_bytecode_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_bytecode_array(instance_type)
    }

    pub unsafe fn is_cell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_cell((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_cell(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_cell(instance_type)
    }

    pub unsafe fn is_code(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_code((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_code(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_code(instance_type)
    }

    pub unsafe fn is_context(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_context((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_context(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_context(instance_type)
    }

    pub unsafe fn is_context_cell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_context_cell((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_context_cell(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_context_cell(instance_type)
    }

    pub unsafe fn is_data_handler(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_data_handler((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_data_handler(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_data_handler(instance_type)
    }

    pub unsafe fn is_descriptor_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_descriptor_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_descriptor_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_descriptor_array(instance_type)
    }

    pub unsafe fn is_feedback_cell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_feedback_cell((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_feedback_cell(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_feedback_cell(instance_type)
    }

    pub unsafe fn is_feedback_vector(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_feedback_vector((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_feedback_vector(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_feedback_vector(instance_type)
    }

    pub unsafe fn is_fixed_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_fixed_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_fixed_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_fixed_array(instance_type)
    }

    pub unsafe fn is_fixed_array_base(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_fixed_array_base((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_fixed_array_base(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_fixed_array_base(instance_type)
    }

    pub unsafe fn is_fixed_double_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_fixed_double_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_fixed_double_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_fixed_double_array(instance_type)
    }

    pub unsafe fn is_function_template_info(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_function_template_info((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_function_template_info(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_function_template_info(instance_type)
    }

    pub unsafe fn is_heap_number(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_heap_number((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_heap_number(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_heap_number(instance_type)
    }

    pub unsafe fn is_heap_object(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_heap_object((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_heap_object(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_heap_object(instance_type)
    }

    pub unsafe fn is_internalized_string(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_internalized_string((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_internalized_string(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_internalized_string(instance_type)
    }

    pub unsafe fn is_js_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_array(instance_type)
    }

    pub unsafe fn is_js_bound_function(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_bound_function((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_bound_function(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_bound_function(instance_type)
    }

    pub unsafe fn is_js_data_view(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_data_view((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_data_view(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_data_view(instance_type)
    }

    pub unsafe fn is_js_function(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_function((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_function(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_function(instance_type)
    }

    pub unsafe fn is_js_function_with_prototype(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_function_with_prototype((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_function_with_prototype(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_function_with_prototype(instance_type)
    }

    pub unsafe fn is_js_function_without_prototype(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_function_without_prototype((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_function_without_prototype(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_function_without_prototype(instance_type)
    }

    pub unsafe fn is_js_global_object(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_global_object((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_global_object(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_global_object(instance_type)
    }

    pub unsafe fn is_js_global_proxy(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_global_proxy((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_global_proxy(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_global_proxy(instance_type)
    }

    pub unsafe fn is_js_object(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return heap_object::is_js_object((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !is_js_object(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        is_js_object(instance_type)
    }

    pub unsafe fn is_js_primitive_wrapper(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_primitive_wrapper((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_primitive_wrapper(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_primitive_wrapper(instance_type)
    }

    pub unsafe fn is_js_proxy(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_proxy((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_proxy(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_proxy(instance_type)
    }

    pub unsafe fn is_js_receiver(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_receiver((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_receiver(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_receiver(instance_type)
    }

    pub unsafe fn is_js_typed_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_js_typed_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_js_typed_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_js_typed_array(instance_type)
    }

    pub unsafe fn is_map(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return heap_object::is_map((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !is_map(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        is_map(instance_type)
    }

    pub unsafe fn is_name(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_name((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_name(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_name(instance_type)
    }

    pub unsafe fn is_native_context(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_native_context((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_native_context(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_native_context(instance_type)
    }

    pub unsafe fn is_object_boilerplate_description(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_object_boilerplate_description((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_object_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_object_boilerplate_description(instance_type)
    }

    pub unsafe fn is_property_cell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_property_cell((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_property_cell(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_property_cell(instance_type)
    }

    pub unsafe fn is_regexp_boilerplate_description(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_regexp_boilerplate_description((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_regexp_boilerplate_description(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_regexp_boilerplate_description(instance_type)
    }

    pub unsafe fn is_scope_info(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_scope_info((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_scope_info(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_scope_info(instance_type)
    }

    pub unsafe fn is_script_context_table(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_script_context_table((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_script_context_table(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_script_context_table(instance_type)
    }

    pub unsafe fn is_shared_function_info(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_shared_function_info((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_shared_function_info(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_shared_function_info(instance_type)
    }

    pub unsafe fn is_source_text_module(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_source_text_module((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_source_text_module(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_source_text_module(instance_type)
    }

    pub unsafe fn is_string(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return heap_object::is_string((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !is_string(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        is_string(instance_type)
    }

    pub unsafe fn is_symbol(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_symbol((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_symbol(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_symbol(instance_type)
    }

    pub unsafe fn is_template_object_description(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_template_object_description((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_template_object_description(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_template_object_description(instance_type)
    }

    pub unsafe fn is_tuple2(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_tuple2((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_tuple2(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_tuple2(instance_type)
    }

    pub unsafe fn is_uninitialized_heap_number(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_uninitialized_heap_number((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_uninitialized_heap_number(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_uninitialized_heap_number(instance_type)
    }

    pub unsafe fn is_weak_homomorphic_fixed_array(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return is_weak_homomorphic_fixed_array((*this).object().deref_object());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !instance_type::is_weak_homomorphic_fixed_array(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::get_map_instance_type(ho_data);
        instance_type::is_weak_homomorphic_fixed_array(instance_type)
    }

    pub unsafe fn as_bigint(this: *mut Self) -> *mut BigIntData {
        rt::check!(Self::is_bigint(this), v8_fatal, c"IsBigInt()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut BigIntData
    }

    pub unsafe fn as_fixed_array(this: *mut Self) -> *mut FixedArrayData {
        rt::check!(Self::is_fixed_array(this), v8_fatal, c"IsFixedArray()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut FixedArrayData
    }

    pub unsafe fn as_fixed_array_base(this: *mut Self) -> *mut FixedArrayBaseData {
        rt::check!(Self::is_fixed_array_base(this), v8_fatal, c"IsFixedArrayBase()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut FixedArrayBaseData
    }

    pub unsafe fn as_heap_object(this: *mut Self) -> *mut HeapObjectData {
        rt::check!(Self::is_heap_object(this), v8_fatal, c"IsHeapObject()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut HeapObjectData
    }

    pub unsafe fn as_js_array(this: *mut Self) -> *mut JSArrayData {
        rt::check!(Self::is_js_array(this), v8_fatal, c"IsJSArray()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSArrayData
    }

    pub unsafe fn as_js_bound_function(this: *mut Self) -> *mut JSBoundFunctionData {
        rt::check!(Self::is_js_bound_function(this), v8_fatal, c"IsJSBoundFunction()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSBoundFunctionData
    }

    pub unsafe fn as_js_data_view(this: *mut Self) -> *mut JSDataViewData {
        rt::check!(Self::is_js_data_view(this), v8_fatal, c"IsJSDataView()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSDataViewData
    }

    pub unsafe fn as_js_function(this: *mut Self) -> *mut JSFunctionData {
        rt::check!(Self::is_js_function(this), v8_fatal, c"IsJSFunction()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionData
    }

    pub unsafe fn as_js_function_with_prototype(this: *mut Self) -> *mut JSFunctionWithPrototypeData {
        rt::check!(Self::is_js_function_with_prototype(this), v8_fatal, c"IsJSFunctionWithPrototype()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionWithPrototypeData
    }

    pub unsafe fn as_js_function_without_prototype(this: *mut Self) -> *mut JSFunctionWithoutPrototypeData {
        rt::check!(Self::is_js_function_without_prototype(this), v8_fatal, c"IsJSFunctionWithoutPrototype()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionWithoutPrototypeData
    }

    pub unsafe fn as_js_global_object(this: *mut Self) -> *mut JSGlobalObjectData {
        rt::check!(Self::is_js_global_object(this), v8_fatal, c"IsJSGlobalObject()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSGlobalObjectData
    }

    pub unsafe fn as_js_global_proxy(this: *mut Self) -> *mut JSGlobalProxyData {
        rt::check!(Self::is_js_global_proxy(this), v8_fatal, c"IsJSGlobalProxy()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSGlobalProxyData
    }

    pub unsafe fn as_js_object(this: *mut Self) -> *mut JSObjectData {
        rt::check!(Self::is_js_object(this), v8_fatal, c"IsJSObject()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSObjectData
    }

    pub unsafe fn as_js_primitive_wrapper(this: *mut Self) -> *mut JSPrimitiveWrapperData {
        rt::check!(Self::is_js_primitive_wrapper(this), v8_fatal, c"IsJSPrimitiveWrapper()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSPrimitiveWrapperData
    }

    pub unsafe fn as_js_proxy(this: *mut Self) -> *mut JSProxyData {
        rt::check!(Self::is_js_proxy(this), v8_fatal, c"IsJSProxy()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSProxyData
    }

    pub unsafe fn as_js_receiver(this: *mut Self) -> *mut JSReceiverData {
        rt::check!(Self::is_js_receiver(this), v8_fatal, c"IsJSReceiver()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSReceiverData
    }

    pub unsafe fn as_js_typed_array(this: *mut Self) -> *mut JSTypedArrayData {
        rt::check!(Self::is_js_typed_array(this), v8_fatal, c"IsJSTypedArray()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSTypedArrayData
    }

    pub unsafe fn as_map(this: *mut Self) -> *mut MapData {
        rt::check!(Self::is_map(this), v8_fatal, c"IsMap()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut MapData
    }

    pub unsafe fn as_property_cell(this: *mut Self) -> *mut PropertyCellData {
        rt::check!(Self::is_property_cell(this), v8_fatal, c"IsPropertyCell()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut PropertyCellData
    }

    pub unsafe fn as_script_context_table(this: *mut Self) -> *mut ScriptContextTableData {
        rt::check!(Self::is_script_context_table(this), v8_fatal, c"IsScriptContextTable()");
        rt::check!(
            matches!((*this).kind, ObjectDataKind::BackgroundSerializedHeapObject),
            v8_fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut ScriptContextTableData
    }
}

impl ObjectRef {
    pub unsafe fn equals(this: *const Self, other: Self) -> bool { (*this).data == other.data }
}

impl ContextRef {
    /// {previous} decrements {depth} by 1 for each previous link successfully
    /// followed. If {depth} != 0 on function return, then it only got partway to
    /// the desired depth.
    pub unsafe fn previous(this: *const Self, broker: *mut JSHeapBroker, depth: *mut usize) -> Self {
        if *depth == 0 {
            return *this;
        }
        let mut current = Self::object(this).deref();
        while *depth != 0 && is_context(Context::unchecked_previous(current.arrow())) {
            current =
                cast::<TaggedObject, Tagged<Context>, Context, Object>(Context::unchecked_previous(current.arrow()));
            *depth = (*depth).wrapping_sub(1);
        }
        // The `previous` field is immutable after initialization and the
        // context itself is read through an atomic load.
        make_ref_assume_memory_fence::<Tagged<Context>, Self, Context>(broker, current)
    }

    /// Only returns a value if the index is valid for this ContextRef.
    pub unsafe fn get(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalRef<ObjectRef> {
        check_le_2!(0, index, c"0 <= index");
        // Length is immutable after initialization.
        if index >= Context::length_with_relaxed_load_tag(Self::object(this).arrow().arrow(), RELAXED_LOAD) {
            return OptionalRef::new();
        }
        try_make_ref_object(
            broker,
            Context::get(Self::object(this).arrow().arrow(), index, RELAXED_LOAD),
            FlagsFooEnum::new(),
        )
    }
}

impl JSHeapBroker {
    pub unsafe fn initialize_and_start_serializing(
        this: *mut Self,
        target_native_context: DirectHandle<NativeContext>,
    ) {
        let _tracer = rt::scoped(TraceScope::new(this, c"JSHeapBroker::InitializeAndStartSerializing".as_ptr()));
        let _cmp = cmp_eq_impl_broker_mode((*this).mode, BrokerMode::Disabled);
        rt::check!(_cmp, v8_fatal, c"mode_ == kDisabled");
        (*this).mode = BrokerMode::Serializing;
        // Throw away the dummy data that we created while disabled.
        UnorderedMapProcessedFeedback::clear(&raw mut (*this).feedback.base);
        TemplateHashMapImplAddressMatcher::clear((*this).refs as *mut TemplateHashMapImplAddressMatcher);
        (*this).refs = Zone::make_refs_map(
            Self::zone(this),
            Self::INITIAL_REFS_BUCKET_COUNT,
            rt::zeroed!(AddressMatcher),
            Self::zone(this),
        );
        Self::set_target_native_context_ref(this, target_native_context);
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
        this: *mut Self,
        object: Handle<Object>,
        flags: FlagsFooEnum,
    ) -> *mut ObjectData {
        let mut entry = RefsMap::lookup((*this).refs, &object.base.address());
        if !entry.is_null() {
            return (*entry).value;
        }
        if matches!(Self::mode(this), BrokerMode::Disabled) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            return Zone::make_object_data_object(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                object,
                if is_smi_object(object.deref_object()) {
                    ObjectDataKind::Smi
                } else {
                    ObjectDataKind::UnserializedHeapObject
                },
            );
        }
        check!(
            matches!(Self::mode(this), BrokerMode::Serializing) || matches!(Self::mode(this), BrokerMode::Serialized),
            c"mode() == JSHeapBroker::kSerializing || mode() == JSHeapBroker::kSerialized"
        );
        if is_smi_object(object.deref_object()) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            return Zone::make_object_data_object(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                object,
                ObjectDataKind::Smi,
            );
        }
        let heap_object = cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(object);
        let crash_on_error = bitand_4::<GetOrCreateDataFlag, u32>(flags, CRASH_ON_ERROR).to_u32() != 0;
        if bitand_4::<GetOrCreateDataFlag, u32>(flags, ASSUME_MEMORY_FENCE).to_u32() == 0
            && Self::object_may_be_uninitialized(this, DirectHandle::<Object>::from_handle_heap_object(heap_object))
        {
            if Self::tracing_enabled(this) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_heap_object(
                                                shl::<StdoutStream, 29>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            Self::trace(t_2.p(), this);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Object may be uninitialized \0"),
                                                ),
                                                heap_object.deref_heap_object(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1235,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            check_with_msg!(!crash_on_error, c"Ref construction failed");
            return std::ptr::null_mut::<ObjectData>();
        }
        if ReadOnlyHeap::sandbox_safe_contains(heap_object.deref_heap_object()) {
            entry = RefsMap::insert_new((*this).refs, &heap_object.base.address());
            return Zone::make_object_data_object(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                Handle::<Object>::from_handle::<HeapObject>(heap_object),
                ObjectDataKind::UnserializedReadOnlyHeapObject,
            );
        }
        let instance_type = Map::instance_type(HeapObject::map(heap_object.arrow_heap_object().arrow()).arrow());
        let object_data: *mut ObjectData = if instance_type::is_js_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSArray, JSArrayData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSArray>(object),
                object_data_kind_for(RefTraitsJSArray::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_bound_function(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSBoundFunction, JSBoundFunctionData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSBoundFunction>(object),
                object_data_kind_for(RefTraitsJSBoundFunction::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_data_view(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSDataView, JSDataViewData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSDataView>(object),
                object_data_kind_for(RefTraitsJSDataView::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_function(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSFunction, JSFunctionData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSFunction>(object),
                object_data_kind_for(RefTraitsJSFunction::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_function_without_prototype(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSFunction, JSFunctionWithoutPrototypeData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<JSFunction>::from_handle::<JSFunctionWithoutPrototype>(unchecked_cast::<
                    Object,
                    JSFunctionWithoutPrototype,
                >(object)),
                object_data_kind_for(RefTraitsJSFunctionWithoutPrototype::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_function_with_prototype(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSFunction, JSFunctionWithPrototypeData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<JSFunction>::from_handle::<JSFunctionWithPrototype>(unchecked_cast::<
                    Object,
                    JSFunctionWithPrototype,
                >(object)),
                object_data_kind_for(RefTraitsJSFunctionWithPrototype::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_global_object(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSGlobalObject, JSGlobalObjectData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSGlobalObject>(object),
                object_data_kind_for(RefTraitsJSGlobalObject::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_global_proxy(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSGlobalProxy, JSGlobalProxyData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSGlobalProxy>(object),
                object_data_kind_for(RefTraitsJSGlobalProxy::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_typed_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSTypedArray, JSTypedArrayData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSTypedArray>(object),
                object_data_kind_for(RefTraitsJSTypedArray::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_primitive_wrapper(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSPrimitiveWrapper, JSPrimitiveWrapperData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSPrimitiveWrapper>(object),
                object_data_kind_for(RefTraitsJSPrimitiveWrapper::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_native_context(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<NativeContext>(unchecked_cast::<Object, NativeContext>(object)),
                object_data_kind_for(RefTraitsNativeContext::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_object_boilerplate_description(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(unchecked_cast::<
                    Object,
                    ObjectBoilerplateDescription,
                >(object)),
                object_data_kind_for(RefTraitsObjectBoilerplateDescription::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_script_context_table(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<ScriptContextTable, ScriptContextTableData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, ScriptContextTable>(object),
                object_data_kind_for(RefTraitsScriptContextTable::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_internalized_string(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<InternalizedString>(unchecked_cast::<Object, InternalizedString>(
                    object,
                )),
                object_data_kind_for(RefTraitsInternalizedString::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_fixed_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<FixedArray, FixedArrayData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, FixedArray>(object),
                object_data_kind_for(RefTraitsFixedArray::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_fixed_double_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<FixedDoubleArray>(unchecked_cast::<Object, FixedDoubleArray>(object)),
                object_data_kind_for(RefTraitsFixedDoubleArray::REF_SERIALIZATION_KIND),
            )
        } else if is_string(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<String>(unchecked_cast::<Object, String>(object)),
                object_data_kind_for(RefTraitsString::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_symbol(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Symbol>(unchecked_cast::<Object, Symbol>(object)),
                object_data_kind_for(RefTraitsSymbol::REF_SERIALIZATION_KIND),
            )
        } else if is_js_object(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSObject, JSObjectData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSObject>(object),
                object_data_kind_for(RefTraitsJSObject::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_js_proxy(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSProxy, JSProxyData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSProxy>(object),
                object_data_kind_for(RefTraitsJSProxy::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_accessor_info(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<AccessorInfo>(unchecked_cast::<Object, AccessorInfo>(object)),
                object_data_kind_for(RefTraitsAccessorInfo::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_allocation_site(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<AllocationSite>(unchecked_cast::<Object, AllocationSite>(object)),
                object_data_kind_for(RefTraitsAllocationSite::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_array_boilerplate_description(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(unchecked_cast::<
                    Object,
                    ArrayBoilerplateDescription,
                >(object)),
                object_data_kind_for(RefTraitsArrayBoilerplateDescription::REF_SERIALIZATION_KIND),
            )
        } else if is_bigint(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<BigInt, BigIntData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, BigInt>(object),
                object_data_kind_for(RefTraitsBigInt::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_bytecode_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<BytecodeArray>(unchecked_cast::<Object, BytecodeArray>(object)),
                object_data_kind_for(RefTraitsBytecodeArray::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_cell(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Cell>(unchecked_cast::<Object, Cell>(object)),
                object_data_kind_for(RefTraitsCell::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_code(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Code>(unchecked_cast::<Object, Code>(object)),
                object_data_kind_for(RefTraitsCode::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_context(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Context>(unchecked_cast::<Object, Context>(object)),
                object_data_kind_for(RefTraitsContext::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_data_handler(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<DataHandler>(unchecked_cast::<Object, DataHandler>(object)),
                object_data_kind_for(RefTraitsDataHandler::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_descriptor_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<DescriptorArray>(unchecked_cast::<Object, DescriptorArray>(object)),
                object_data_kind_for(RefTraitsDescriptorArray::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_feedback_cell(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<FeedbackCell>(unchecked_cast::<Object, FeedbackCell>(object)),
                object_data_kind_for(RefTraitsFeedbackCell::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_feedback_vector(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<FeedbackVector>(unchecked_cast::<Object, FeedbackVector>(object)),
                object_data_kind_for(RefTraitsFeedbackVector::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_fixed_array_base(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<FixedArrayBase, FixedArrayBaseData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, FixedArrayBase>(object),
                object_data_kind_for(RefTraitsFixedArrayBase::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_function_template_info(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<FunctionTemplateInfo>(unchecked_cast::<Object, FunctionTemplateInfo>(
                    object,
                )),
                object_data_kind_for(RefTraitsFunctionTemplateInfo::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_heap_number(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<HeapNumber>(unchecked_cast::<Object, HeapNumber>(object)),
                object_data_kind_for(RefTraitsHeapNumber::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_uninitialized_heap_number(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<UninitializedHeapNumber>(unchecked_cast::<
                    Object,
                    UninitializedHeapNumber,
                >(object)),
                object_data_kind_for(RefTraitsUninitializedHeapNumber::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_context_cell(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<ContextCell>(unchecked_cast::<Object, ContextCell>(object)),
                object_data_kind_for(RefTraitsContextCell::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_js_receiver(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<JSReceiver, JSReceiverData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, JSReceiver>(object),
                object_data_kind_for(RefTraitsJSReceiver::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if is_map(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<Map, MapData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, Map>(object),
                object_data_kind_for(RefTraitsMap::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_name(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Name>(unchecked_cast::<Object, Name>(object)),
                object_data_kind_for(RefTraitsName::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_property_cell(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<PropertyCell, PropertyCellData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, PropertyCell>(object),
                object_data_kind_for(RefTraitsPropertyCell::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else if instance_type::is_regexp_boilerplate_description(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<RegExpBoilerplateDescription>(unchecked_cast::<
                    Object,
                    RegExpBoilerplateDescription,
                >(object)),
                object_data_kind_for(RefTraitsRegExpBoilerplateDescription::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_scope_info(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<ScopeInfo>(unchecked_cast::<Object, ScopeInfo>(object)),
                object_data_kind_for(RefTraitsScopeInfo::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_shared_function_info(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(unchecked_cast::<Object, SharedFunctionInfo>(
                    object,
                )),
                object_data_kind_for(RefTraitsSharedFunctionInfo::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_source_text_module(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<SourceTextModule>(unchecked_cast::<Object, SourceTextModule>(object)),
                object_data_kind_for(RefTraitsSourceTextModule::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_template_object_description(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<TemplateObjectDescription>(unchecked_cast::<
                    Object,
                    TemplateObjectDescription,
                >(object)),
                object_data_kind_for(RefTraitsTemplateObjectDescription::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_tuple2(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<Tuple2>(unchecked_cast::<Object, Tuple2>(object)),
                object_data_kind_for(RefTraitsTuple2::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_weak_homomorphic_fixed_array(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_object_data_instance_type(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::from_handle::<WeakHomomorphicFixedArray>(unchecked_cast::<
                    Object,
                    WeakHomomorphicFixedArray,
                >(object)),
                object_data_kind_for(RefTraitsWeakHomomorphicFixedArray::REF_SERIALIZATION_KIND),
            )
        } else if instance_type::is_heap_object(instance_type) {
            entry = RefsMap::insert_new((*this).refs, &object.base.address());
            Zone::make_js_heap_broker::<HeapObject, HeapObjectData>(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                unchecked_cast::<Object, HeapObject>(object),
                object_data_kind_for(RefTraitsHeapObject::REF_SERIALIZATION_KIND),
            ) as *mut ObjectData
        } else {
            unreachable!()
        };
        // At this point the entry pointer is not guaranteed to be valid as
        // the refs hash hable could be resized by one of the constructors above.
        Self::drain_js_function_cache_worklist(this);
        object_data
    }

    /// JSFunctionData::cache creates data for the function's prototype, which may
    /// be another JSFunction. Caching straight from the constructor would thus
    /// recurse once per link of a prototype chain whose length is under script
    /// control, and overflow the stack. Construction instead only adds to this
    /// worklist, which try_get_or_create_data drains iteratively before returning; no
    /// caller can observe an uncached JSFunctionData.
    pub unsafe fn add_to_js_function_cache_worklist(this: *mut Self, data: *mut JSFunctionData) {
        (*data).next_in_cache_worklist = (*this).js_function_cache_worklist;
        (*this).js_function_cache_worklist = data;
    }

    pub unsafe fn drain_js_function_cache_worklist(this: *mut Self) {
        // Caching creates data for the function's prototype and thus reenters
        // try_get_or_create_data. Such nested calls just add to the worklist; the
        // outermost call below drains it.
        if (*this).is_draining_js_function_cache_worklist {
            return;
        }
        let _is_draining =
            rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).is_draining_js_function_cache_worklist, true));
        while !(*this).js_function_cache_worklist.is_null() {
            let data = (*this).js_function_cache_worklist;
            (*this).js_function_cache_worklist = (*data).next_in_cache_worklist;
            (*data).next_in_cache_worklist = std::ptr::null_mut::<JSFunctionData>();
            JSFunctionData::cache(data, this);
        }
    }
}

impl ObjectRef {
    pub unsafe fn as_(this: *const Self) -> AccessorInfoRef { Self::as_accessor_info(this) }

    pub unsafe fn as_allocation_site_(this: *const Self) -> AllocationSiteRef { Self::as_allocation_site(this) }

    pub unsafe fn as_array_boilerplate_description_(this: *const Self) -> ArrayBoilerplateDescriptionRef {
        Self::as_array_boilerplate_description(this)
    }

    pub unsafe fn as_bigint_(this: *const Self) -> BigIntRef { Self::as_bigint(this) }

    pub unsafe fn as_bytecode_array_(this: *const Self) -> BytecodeArrayRef { Self::as_bytecode_array(this) }

    pub unsafe fn as_cell_(this: *const Self) -> CellRef { Self::as_cell(this) }

    pub unsafe fn as_code_(this: *const Self) -> CodeRef { Self::as_code(this) }
}

pub trait As<T, T_2>: Sized {
    unsafe fn as_(this: *const ObjectRef) -> T;
}

impl ObjectRef {
    pub unsafe fn as_context_(this: *const Self) -> ContextRef { Self::as_context(this) }

    pub unsafe fn as_context_cell_(this: *const Self) -> ContextCellRef { Self::as_context_cell(this) }

    pub unsafe fn as_data_handler_(this: *const Self) -> DataHandlerRef { Self::as_data_handler(this) }

    pub unsafe fn as_descriptor_array_(this: *const Self) -> DescriptorArrayRef { Self::as_descriptor_array(this) }

    pub unsafe fn as_feedback_cell_(this: *const Self) -> FeedbackCellRef { Self::as_feedback_cell(this) }

    pub unsafe fn as_feedback_vector_(this: *const Self) -> FeedbackVectorRef { Self::as_feedback_vector(this) }

    pub unsafe fn as_fixed_array_(this: *const Self) -> FixedArrayRef { Self::as_fixed_array(this) }

    pub unsafe fn as_fixed_array_base_(this: *const Self) -> FixedArrayBaseRef { Self::as_fixed_array_base(this) }

    pub unsafe fn as_fixed_double_array_(this: *const Self) -> FixedDoubleArrayRef { Self::as_fixed_double_array(this) }

    pub unsafe fn as_function_template_info_(this: *const Self) -> FunctionTemplateInfoRef {
        Self::as_function_template_info(this)
    }

    pub unsafe fn as_heap_number_(this: *const Self) -> HeapNumberRef { Self::as_heap_number(this) }

    pub unsafe fn as_heap_object_(this: *const Self) -> HeapObjectRef { Self::as_heap_object(this) }

    pub unsafe fn as_internalized_string_(this: *const Self) -> InternalizedStringRef {
        Self::as_internalized_string(this)
    }

    pub unsafe fn as_js_array_(this: *const Self) -> JSArrayRef { Self::as_js_array(this) }

    pub unsafe fn as_js_bound_function_(this: *const Self) -> JSBoundFunctionRef { Self::as_js_bound_function(this) }

    pub unsafe fn as_js_data_view_(this: *const Self) -> JSDataViewRef { Self::as_js_data_view(this) }

    pub unsafe fn as_js_function_(this: *const Self) -> JSFunctionRef { Self::as_js_function(this) }

    pub unsafe fn as_js_function_with_prototype_(this: *const Self) -> JSFunctionWithPrototypeRef {
        Self::as_js_function_with_prototype(this)
    }

    pub unsafe fn as_js_function_without_prototype_(this: *const Self) -> JSFunctionWithoutPrototypeRef {
        Self::as_js_function_without_prototype(this)
    }

    pub unsafe fn as_js_global_object_(this: *const Self) -> JSGlobalObjectRef { Self::as_js_global_object(this) }

    pub unsafe fn as_js_global_proxy_(this: *const Self) -> JSGlobalProxyRef { Self::as_js_global_proxy(this) }

    pub unsafe fn as_js_object_(this: *const Self) -> JSObjectRef { Self::as_js_object(this) }

    pub unsafe fn as_js_primitive_wrapper_(this: *const Self) -> JSPrimitiveWrapperRef {
        Self::as_js_primitive_wrapper(this)
    }

    pub unsafe fn as_js_proxy_(this: *const Self) -> JSProxyRef { Self::as_js_proxy(this) }

    pub unsafe fn as_js_receiver_(this: *const Self) -> JSReceiverRef { Self::as_js_receiver(this) }

    pub unsafe fn as_js_typed_array_(this: *const Self) -> JSTypedArrayRef { Self::as_js_typed_array(this) }

    pub unsafe fn as_map_(this: *const Self) -> MapRef { Self::as_map(this) }

    pub unsafe fn as_name_(this: *const Self) -> NameRef { Self::as_name(this) }

    pub unsafe fn as_native_context_(this: *const Self) -> NativeContextRef { Self::as_native_context(this) }

    pub unsafe fn as_object_boilerplate_description_(this: *const Self) -> ObjectBoilerplateDescriptionRef {
        Self::as_object_boilerplate_description(this)
    }

    pub unsafe fn as_property_cell_(this: *const Self) -> PropertyCellRef { Self::as_property_cell(this) }

    pub unsafe fn as_regexp_boilerplate_description_(this: *const Self) -> RegExpBoilerplateDescriptionRef {
        Self::as_regexp_boilerplate_description(this)
    }

    pub unsafe fn as_scope_info_(this: *const Self) -> ScopeInfoRef { Self::as_scope_info(this) }

    pub unsafe fn as_script_context_table_(this: *const Self) -> ScriptContextTableRef {
        Self::as_script_context_table(this)
    }

    pub unsafe fn as_shared_function_info_(this: *const Self) -> SharedFunctionInfoRef {
        Self::as_shared_function_info(this)
    }

    pub unsafe fn as_source_text_module_(this: *const Self) -> SourceTextModuleRef { Self::as_source_text_module(this) }

    pub unsafe fn as_string_(this: *const Self) -> StringRef { Self::as_string(this) }

    pub unsafe fn as_symbol_(this: *const Self) -> SymbolRef { Self::as_symbol(this) }

    pub unsafe fn as_template_object_description_(this: *const Self) -> TemplateObjectDescriptionRef {
        Self::as_template_object_description(this)
    }

    pub unsafe fn as_tuple2_(this: *const Self) -> Tuple2Ref { Self::as_tuple2(this) }

    pub unsafe fn as_uninitialized_heap_number_(this: *const Self) -> UninitializedHeapNumberRef {
        Self::as_uninitialized_heap_number(this)
    }

    pub unsafe fn as_weak_homomorphic_fixed_array_(this: *const Self) -> WeakHomomorphicFixedArrayRef {
        Self::as_weak_homomorphic_fixed_array(this)
    }

    pub unsafe fn as_accessor_info(this: *const Self) -> AccessorInfoRef {
        rt::local!(v = AccessorInfoRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_allocation_site(this: *const Self) -> AllocationSiteRef {
        rt::local!(v = AllocationSiteRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_array_boilerplate_description(this: *const Self) -> ArrayBoilerplateDescriptionRef {
        rt::local!(v = ArrayBoilerplateDescriptionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_bigint(this: *const Self) -> BigIntRef {
        rt::local!(v = BigIntRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_bytecode_array(this: *const Self) -> BytecodeArrayRef {
        rt::local!(v = BytecodeArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_cell(this: *const Self) -> CellRef {
        rt::local!(v = CellRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_code(this: *const Self) -> CodeRef {
        rt::local!(v = CodeRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_context(this: *const Self) -> ContextRef {
        rt::local!(v = ContextRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_context_cell(this: *const Self) -> ContextCellRef {
        rt::local!(v = ContextCellRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_data_handler(this: *const Self) -> DataHandlerRef {
        rt::local!(v = DataHandlerRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_descriptor_array(this: *const Self) -> DescriptorArrayRef {
        rt::local!(v = DescriptorArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_feedback_cell(this: *const Self) -> FeedbackCellRef {
        rt::local!(v = FeedbackCellRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_feedback_vector(this: *const Self) -> FeedbackVectorRef {
        rt::local!(v = FeedbackVectorRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_fixed_array(this: *const Self) -> FixedArrayRef {
        rt::local!(v = FixedArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_fixed_array_base(this: *const Self) -> FixedArrayBaseRef {
        rt::local!(v = FixedArrayBaseRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_fixed_double_array(this: *const Self) -> FixedDoubleArrayRef {
        rt::local!(v = FixedDoubleArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_function_template_info(this: *const Self) -> FunctionTemplateInfoRef {
        rt::local!(v = FunctionTemplateInfoRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_heap_number(this: *const Self) -> HeapNumberRef {
        rt::local!(v = HeapNumberRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_heap_object(this: *const Self) -> HeapObjectRef {
        rt::local!(v = HeapObjectRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_internalized_string(this: *const Self) -> InternalizedStringRef {
        rt::local!(v = InternalizedStringRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_array(this: *const Self) -> JSArrayRef {
        rt::local!(v = JSArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_bound_function(this: *const Self) -> JSBoundFunctionRef {
        rt::local!(v = JSBoundFunctionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_data_view(this: *const Self) -> JSDataViewRef {
        rt::local!(v = JSDataViewRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_function(this: *const Self) -> JSFunctionRef {
        rt::local!(v = JSFunctionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_function_with_prototype(this: *const Self) -> JSFunctionWithPrototypeRef {
        rt::local!(v = JSFunctionWithPrototypeRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_function_without_prototype(this: *const Self) -> JSFunctionWithoutPrototypeRef {
        rt::local!(v = JSFunctionWithoutPrototypeRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_global_object(this: *const Self) -> JSGlobalObjectRef {
        rt::local!(v = JSGlobalObjectRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_global_proxy(this: *const Self) -> JSGlobalProxyRef {
        rt::local!(v = JSGlobalProxyRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_object(this: *const Self) -> JSObjectRef {
        rt::local!(v = JSObjectRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_primitive_wrapper(this: *const Self) -> JSPrimitiveWrapperRef {
        rt::local!(v = JSPrimitiveWrapperRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_proxy(this: *const Self) -> JSProxyRef {
        rt::local!(v = JSProxyRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_receiver(this: *const Self) -> JSReceiverRef {
        rt::local!(v = JSReceiverRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_js_typed_array(this: *const Self) -> JSTypedArrayRef {
        rt::local!(v = JSTypedArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_map(this: *const Self) -> MapRef {
        rt::local!(v = MapRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_name(this: *const Self) -> NameRef {
        rt::local!(v = NameRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_native_context(this: *const Self) -> NativeContextRef {
        rt::local!(v = NativeContextRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_object_boilerplate_description(this: *const Self) -> ObjectBoilerplateDescriptionRef {
        rt::local!(v = ObjectBoilerplateDescriptionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_property_cell(this: *const Self) -> PropertyCellRef {
        rt::local!(v = PropertyCellRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_regexp_boilerplate_description(this: *const Self) -> RegExpBoilerplateDescriptionRef {
        rt::local!(v = RegExpBoilerplateDescriptionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_scope_info(this: *const Self) -> ScopeInfoRef {
        rt::local!(v = ScopeInfoRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_script_context_table(this: *const Self) -> ScriptContextTableRef {
        rt::local!(v = ScriptContextTableRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_shared_function_info(this: *const Self) -> SharedFunctionInfoRef {
        rt::local!(v = SharedFunctionInfoRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_source_text_module(this: *const Self) -> SourceTextModuleRef {
        rt::local!(v = SourceTextModuleRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_string(this: *const Self) -> StringRef {
        rt::local!(v = StringRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_symbol(this: *const Self) -> SymbolRef {
        rt::local!(v = SymbolRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_template_object_description(this: *const Self) -> TemplateObjectDescriptionRef {
        rt::local!(v = TemplateObjectDescriptionRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_tuple2(this: *const Self) -> Tuple2Ref {
        rt::local!(v = Tuple2Ref::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_uninitialized_heap_number(this: *const Self) -> UninitializedHeapNumberRef {
        rt::local!(v = UninitializedHeapNumberRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn as_weak_homomorphic_fixed_array(this: *const Self) -> WeakHomomorphicFixedArrayRef {
        rt::local!(v = WeakHomomorphicFixedArrayRef::construct(Self::data(this), true));
        *v
    }

    pub unsafe fn is(this: *const Self) -> bool { Self::is_accessor_info(this) }

    pub unsafe fn is_allocation_site_(this: *const Self) -> bool { Self::is_allocation_site(this) }

    pub unsafe fn is_array_boilerplate_description_(this: *const Self) -> bool {
        Self::is_array_boilerplate_description(this)
    }

    pub unsafe fn is_bigint_(this: *const Self) -> bool { Self::is_bigint(this) }

    pub unsafe fn is_bytecode_array_(this: *const Self) -> bool { Self::is_bytecode_array(this) }

    pub unsafe fn is_cell_(this: *const Self) -> bool { Self::is_cell(this) }

    pub unsafe fn is_code_(this: *const Self) -> bool { Self::is_code(this) }
}

pub trait Is<T>: Sized {
    unsafe fn is(this: *const ObjectRef) -> bool;
}

impl ObjectRef {
    pub unsafe fn is_context_(this: *const Self) -> bool { Self::is_context(this) }

    pub unsafe fn is_context_cell_(this: *const Self) -> bool { Self::is_context_cell(this) }

    pub unsafe fn is_data_handler_(this: *const Self) -> bool { Self::is_data_handler(this) }

    pub unsafe fn is_descriptor_array_(this: *const Self) -> bool { Self::is_descriptor_array(this) }

    pub unsafe fn is_feedback_cell_(this: *const Self) -> bool { Self::is_feedback_cell(this) }

    pub unsafe fn is_feedback_vector_(this: *const Self) -> bool { Self::is_feedback_vector(this) }

    pub unsafe fn is_fixed_array_(this: *const Self) -> bool { Self::is_fixed_array(this) }

    pub unsafe fn is_fixed_array_base_(this: *const Self) -> bool { Self::is_fixed_array_base(this) }

    pub unsafe fn is_fixed_double_array_(this: *const Self) -> bool { Self::is_fixed_double_array(this) }

    pub unsafe fn is_function_template_info_(this: *const Self) -> bool { Self::is_function_template_info(this) }

    pub unsafe fn is_heap_number_(this: *const Self) -> bool { Self::is_heap_number(this) }

    pub unsafe fn is_heap_object_(this: *const Self) -> bool { Self::is_heap_object(this) }

    pub unsafe fn is_internalized_string_(this: *const Self) -> bool { Self::is_internalized_string(this) }

    pub unsafe fn is_js_array_(this: *const Self) -> bool { Self::is_js_array(this) }

    pub unsafe fn is_js_bound_function_(this: *const Self) -> bool { Self::is_js_bound_function(this) }

    pub unsafe fn is_js_data_view_(this: *const Self) -> bool { Self::is_js_data_view(this) }

    pub unsafe fn is_js_function_(this: *const Self) -> bool { Self::is_js_function(this) }

    pub unsafe fn is_js_function_with_prototype_(this: *const Self) -> bool {
        Self::is_js_function_with_prototype(this)
    }

    pub unsafe fn is_js_function_without_prototype_(this: *const Self) -> bool {
        Self::is_js_function_without_prototype(this)
    }

    pub unsafe fn is_js_global_object_(this: *const Self) -> bool { Self::is_js_global_object(this) }

    pub unsafe fn is_js_global_proxy_(this: *const Self) -> bool { Self::is_js_global_proxy(this) }

    pub unsafe fn is_js_object_(this: *const Self) -> bool { Self::is_js_object(this) }

    pub unsafe fn is_js_primitive_wrapper_(this: *const Self) -> bool { Self::is_js_primitive_wrapper(this) }

    pub unsafe fn is_js_proxy_(this: *const Self) -> bool { Self::is_js_proxy(this) }

    pub unsafe fn is_js_receiver_(this: *const Self) -> bool { Self::is_js_receiver(this) }

    pub unsafe fn is_js_typed_array_(this: *const Self) -> bool { Self::is_js_typed_array(this) }

    pub unsafe fn is_map_(this: *const Self) -> bool { Self::is_map(this) }

    pub unsafe fn is_name_(this: *const Self) -> bool { Self::is_name(this) }

    pub unsafe fn is_native_context_(this: *const Self) -> bool { Self::is_native_context(this) }

    pub unsafe fn is_object_boilerplate_description_(this: *const Self) -> bool {
        Self::is_object_boilerplate_description(this)
    }

    pub unsafe fn is_property_cell_(this: *const Self) -> bool { Self::is_property_cell(this) }

    pub unsafe fn is_regexp_boilerplate_description_(this: *const Self) -> bool {
        Self::is_regexp_boilerplate_description(this)
    }

    pub unsafe fn is_scope_info_(this: *const Self) -> bool { Self::is_scope_info(this) }

    pub unsafe fn is_script_context_table_(this: *const Self) -> bool { Self::is_script_context_table(this) }

    pub unsafe fn is_shared_function_info_(this: *const Self) -> bool { Self::is_shared_function_info(this) }

    pub unsafe fn is_source_text_module_(this: *const Self) -> bool { Self::is_source_text_module(this) }

    pub unsafe fn is_string_(this: *const Self) -> bool { Self::is_string(this) }

    pub unsafe fn is_symbol_(this: *const Self) -> bool { Self::is_symbol(this) }

    pub unsafe fn is_template_object_description_(this: *const Self) -> bool {
        Self::is_template_object_description(this)
    }

    pub unsafe fn is_tuple2_(this: *const Self) -> bool { Self::is_tuple2(this) }

    pub unsafe fn is_uninitialized_heap_number_(this: *const Self) -> bool { Self::is_uninitialized_heap_number(this) }

    pub unsafe fn is_weak_homomorphic_fixed_array_(this: *const Self) -> bool {
        Self::is_weak_homomorphic_fixed_array(this)
    }

    pub unsafe fn is_accessor_info(this: *const Self) -> bool { ObjectData::is_accessor_info(Self::data(this)) }

    pub unsafe fn is_allocation_site(this: *const Self) -> bool { ObjectData::is_allocation_site(Self::data(this)) }

    pub unsafe fn is_array_boilerplate_description(this: *const Self) -> bool {
        ObjectData::is_array_boilerplate_description(Self::data(this))
    }

    pub unsafe fn is_bigint(this: *const Self) -> bool { ObjectData::is_bigint(Self::data(this)) }

    pub unsafe fn is_bytecode_array(this: *const Self) -> bool { ObjectData::is_bytecode_array(Self::data(this)) }

    pub unsafe fn is_cell(this: *const Self) -> bool { ObjectData::is_cell(Self::data(this)) }

    pub unsafe fn is_code(this: *const Self) -> bool { ObjectData::is_code(Self::data(this)) }

    pub unsafe fn is_context(this: *const Self) -> bool { ObjectData::is_context(Self::data(this)) }

    pub unsafe fn is_context_cell(this: *const Self) -> bool { ObjectData::is_context_cell(Self::data(this)) }

    pub unsafe fn is_data_handler(this: *const Self) -> bool { ObjectData::is_data_handler(Self::data(this)) }

    pub unsafe fn is_descriptor_array(this: *const Self) -> bool { ObjectData::is_descriptor_array(Self::data(this)) }

    pub unsafe fn is_feedback_cell(this: *const Self) -> bool { ObjectData::is_feedback_cell(Self::data(this)) }

    pub unsafe fn is_feedback_vector(this: *const Self) -> bool { ObjectData::is_feedback_vector(Self::data(this)) }

    pub unsafe fn is_fixed_array(this: *const Self) -> bool { ObjectData::is_fixed_array(Self::data(this)) }

    pub unsafe fn is_fixed_array_base(this: *const Self) -> bool { ObjectData::is_fixed_array_base(Self::data(this)) }

    pub unsafe fn is_fixed_double_array(this: *const Self) -> bool {
        ObjectData::is_fixed_double_array(Self::data(this))
    }

    pub unsafe fn is_function_template_info(this: *const Self) -> bool {
        ObjectData::is_function_template_info(Self::data(this))
    }

    pub unsafe fn is_heap_number(this: *const Self) -> bool { ObjectData::is_heap_number(Self::data(this)) }

    pub unsafe fn is_heap_object(this: *const Self) -> bool { ObjectData::is_heap_object(Self::data(this)) }

    pub unsafe fn is_internalized_string(this: *const Self) -> bool {
        ObjectData::is_internalized_string(Self::data(this))
    }

    pub unsafe fn is_js_array(this: *const Self) -> bool { ObjectData::is_js_array(Self::data(this)) }

    pub unsafe fn is_js_bound_function(this: *const Self) -> bool { ObjectData::is_js_bound_function(Self::data(this)) }

    pub unsafe fn is_js_data_view(this: *const Self) -> bool { ObjectData::is_js_data_view(Self::data(this)) }

    pub unsafe fn is_js_function(this: *const Self) -> bool { ObjectData::is_js_function(Self::data(this)) }

    pub unsafe fn is_js_function_with_prototype(this: *const Self) -> bool {
        ObjectData::is_js_function_with_prototype(Self::data(this))
    }

    pub unsafe fn is_js_function_without_prototype(this: *const Self) -> bool {
        ObjectData::is_js_function_without_prototype(Self::data(this))
    }

    pub unsafe fn is_js_global_object(this: *const Self) -> bool { ObjectData::is_js_global_object(Self::data(this)) }

    pub unsafe fn is_js_global_proxy(this: *const Self) -> bool { ObjectData::is_js_global_proxy(Self::data(this)) }

    pub unsafe fn is_js_object(this: *const Self) -> bool { ObjectData::is_js_object(Self::data(this)) }

    pub unsafe fn is_js_primitive_wrapper(this: *const Self) -> bool {
        ObjectData::is_js_primitive_wrapper(Self::data(this))
    }

    pub unsafe fn is_js_proxy(this: *const Self) -> bool { ObjectData::is_js_proxy(Self::data(this)) }

    pub unsafe fn is_js_receiver(this: *const Self) -> bool { ObjectData::is_js_receiver(Self::data(this)) }

    pub unsafe fn is_js_typed_array(this: *const Self) -> bool { ObjectData::is_js_typed_array(Self::data(this)) }

    pub unsafe fn is_map(this: *const Self) -> bool { ObjectData::is_map(Self::data(this)) }

    pub unsafe fn is_name(this: *const Self) -> bool { ObjectData::is_name(Self::data(this)) }

    pub unsafe fn is_native_context(this: *const Self) -> bool { ObjectData::is_native_context(Self::data(this)) }

    pub unsafe fn is_object_boilerplate_description(this: *const Self) -> bool {
        ObjectData::is_object_boilerplate_description(Self::data(this))
    }

    pub unsafe fn is_property_cell(this: *const Self) -> bool { ObjectData::is_property_cell(Self::data(this)) }

    pub unsafe fn is_regexp_boilerplate_description(this: *const Self) -> bool {
        ObjectData::is_regexp_boilerplate_description(Self::data(this))
    }

    pub unsafe fn is_scope_info(this: *const Self) -> bool { ObjectData::is_scope_info(Self::data(this)) }

    pub unsafe fn is_script_context_table(this: *const Self) -> bool {
        ObjectData::is_script_context_table(Self::data(this))
    }

    pub unsafe fn is_shared_function_info(this: *const Self) -> bool {
        ObjectData::is_shared_function_info(Self::data(this))
    }

    pub unsafe fn is_source_text_module(this: *const Self) -> bool {
        ObjectData::is_source_text_module(Self::data(this))
    }

    pub unsafe fn is_string(this: *const Self) -> bool { ObjectData::is_string(Self::data(this)) }

    pub unsafe fn is_symbol(this: *const Self) -> bool { ObjectData::is_symbol(Self::data(this)) }

    pub unsafe fn is_template_object_description(this: *const Self) -> bool {
        ObjectData::is_template_object_description(Self::data(this))
    }

    pub unsafe fn is_tuple2(this: *const Self) -> bool { ObjectData::is_tuple2(Self::data(this)) }

    pub unsafe fn is_uninitialized_heap_number(this: *const Self) -> bool {
        ObjectData::is_uninitialized_heap_number(Self::data(this))
    }

    pub unsafe fn is_weak_homomorphic_fixed_array(this: *const Self) -> bool {
        ObjectData::is_weak_homomorphic_fixed_array(Self::data(this))
    }
}

impl As<ContextRef, Context> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> ContextRef { ObjectRef::as_context_(this) }
}

impl As<FixedArrayRef, FixedArray> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> FixedArrayRef { ObjectRef::as_fixed_array_(this) }
}

impl As<JSFunctionRef, JSFunction> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> JSFunctionRef { ObjectRef::as_js_function_(this) }
}

impl As<JSObjectRef, JSObject> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> JSObjectRef { ObjectRef::as_js_object_(this) }
}

impl As<JSReceiverRef, JSReceiver> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> JSReceiverRef { ObjectRef::as_js_receiver_(this) }
}

impl As<JSTypedArrayRef, JSTypedArray> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> JSTypedArrayRef { ObjectRef::as_js_typed_array_(this) }
}

impl As<MapRef, Map> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> MapRef { ObjectRef::as_map_(this) }
}

impl As<NameRef, Name> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> NameRef { ObjectRef::as_name_(this) }
}

impl As<StringRef, String> for ObjectRef {
    #[inline(always)]
    unsafe fn as_(this: *const Self) -> StringRef { ObjectRef::as_string_(this) }
}

impl Is<Context> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_context_(this) }
}

impl Is<FixedArray> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_fixed_array_(this) }
}

impl Is<JSFunction> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_js_function_(this) }
}

impl Is<JSObject> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_js_object_(this) }
}

impl Is<JSReceiver> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_js_receiver_(this) }
}

impl Is<JSTypedArray> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_js_typed_array_(this) }
}

impl Is<Map> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_map_(this) }
}

impl Is<Name> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_name_(this) }
}

impl Is<String> for ObjectRef {
    #[inline(always)]
    unsafe fn is(this: *const Self) -> bool { ObjectRef::is_string_(this) }
}

impl ObjectRef {
    pub unsafe fn is_smi(this: *const Self) -> bool { (*Self::data(this)).is_smi() }

    pub unsafe fn as_smi(this: *const Self) -> i32 {
        // Handle-dereference is always allowed for Handle<Smi>.
        cast::<TaggedObject, TaggedSmi, Smi, Object>(Self::object(this).deref_object()).value()
    }
}

impl MapRef {
    pub unsafe fn is_abstract_code_map(this: *const Self) -> bool { is_abstract_code_map(Self::object(this).deref()) }

    pub unsafe fn is_access_check_info_map(this: *const Self) -> bool {
        is_access_check_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_accessor_info_map(this: *const Self) -> bool { is_accessor_info_map(Self::object(this).deref()) }

    pub unsafe fn is_accessor_pair_map(this: *const Self) -> bool { is_accessor_pair_map(Self::object(this).deref()) }

    pub unsafe fn is_aliased_arguments_entry_map(this: *const Self) -> bool {
        is_aliased_arguments_entry_map(Self::object(this).deref())
    }

    pub unsafe fn is_allocation_site_map(this: *const Self) -> bool {
        is_allocation_site_map(Self::object(this).deref())
    }

    pub unsafe fn is_array_boilerplate_description_map(this: *const Self) -> bool {
        is_array_boilerplate_description_map(Self::object(this).deref())
    }

    pub unsafe fn is_array_list_map(this: *const Self) -> bool { is_array_list_map(Self::object(this).deref()) }

    pub unsafe fn is_async_generator_request_map(this: *const Self) -> bool {
        is_async_generator_request_map(Self::object(this).deref())
    }

    pub unsafe fn is_async_resume_task_map(this: *const Self) -> bool {
        is_async_resume_task_map(Self::object(this).deref())
    }

    pub unsafe fn is_atom_regexp_data_map(this: *const Self) -> bool {
        is_atom_regexp_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_await_context_map(this: *const Self) -> bool { is_await_context_map(Self::object(this).deref()) }

    pub unsafe fn is_bigint_base_map(this: *const Self) -> bool { is_bigint_base_map(Self::object(this).deref()) }

    pub unsafe fn is_bigint_map(this: *const Self) -> bool { is_bigint_map(Self::object(this).deref()) }

    pub unsafe fn is_bigint64_typed_array_constructor_map(this: *const Self) -> bool {
        is_bigint64_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_biguint64_typed_array_constructor_map(this: *const Self) -> bool {
        is_biguint64_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_block_context_map(this: *const Self) -> bool { is_block_context_map(Self::object(this).deref()) }

    pub unsafe fn is_break_point_info_map(this: *const Self) -> bool {
        is_break_point_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_break_point_map(this: *const Self) -> bool { is_break_point_map(Self::object(this).deref()) }

    pub unsafe fn is_byte_array_map(this: *const Self) -> bool { is_byte_array_map(Self::object(this).deref()) }

    pub unsafe fn is_bytecode_array_map(this: *const Self) -> bool { is_bytecode_array_map(Self::object(this).deref()) }

    pub unsafe fn is_bytecode_wrapper_map(this: *const Self) -> bool {
        is_bytecode_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_call_site_info_map(this: *const Self) -> bool { is_call_site_info_map(Self::object(this).deref()) }

    pub unsafe fn is_callable_js_function_map(this: *const Self) -> bool {
        is_callable_js_function_map(Self::object(this).deref())
    }

    pub unsafe fn is_callable_task_map(this: *const Self) -> bool { is_callable_task_map(Self::object(this).deref()) }

    pub unsafe fn is_callback_task_map(this: *const Self) -> bool { is_callback_task_map(Self::object(this).deref()) }

    pub unsafe fn is_catch_context_map(this: *const Self) -> bool { is_catch_context_map(Self::object(this).deref()) }

    pub unsafe fn is_cell_map(this: *const Self) -> bool { is_cell_map(Self::object(this).deref()) }

    pub unsafe fn is_class_boilerplate_map(this: *const Self) -> bool {
        is_class_boilerplate_map(Self::object(this).deref())
    }

    pub unsafe fn is_class_positions_map(this: *const Self) -> bool {
        is_class_positions_map(Self::object(this).deref())
    }

    pub unsafe fn is_closure_feedback_cell_array_map(this: *const Self) -> bool {
        is_closure_feedback_cell_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_code_map(this: *const Self) -> bool { is_code_map(Self::object(this).deref()) }

    pub unsafe fn is_code_wrapper_map(this: *const Self) -> bool { is_code_wrapper_map(Self::object(this).deref()) }

    pub unsafe fn is_cons_string_map(this: *const Self) -> bool { is_cons_string_map(Self::object(this).deref()) }

    pub unsafe fn is_context_cell_map(this: *const Self) -> bool { is_context_cell_map(Self::object(this).deref()) }

    pub unsafe fn is_context_map(this: *const Self) -> bool { is_context_map_(Self::object(this).deref()) }

    pub unsafe fn is_coverage_info_map(this: *const Self) -> bool { is_coverage_info_map(Self::object(this).deref()) }

    pub unsafe fn is_cpp_gc_managed_base_map(this: *const Self) -> bool {
        is_cpp_gc_managed_base_map(Self::object(this).deref())
    }

    pub unsafe fn is_cpp_heap_external_object_map(this: *const Self) -> bool {
        is_cpp_heap_external_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_cpp_heap_pointer_wrapper_object_map(this: *const Self) -> bool {
        is_cpp_heap_pointer_wrapper_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_data_handler_map(this: *const Self) -> bool { is_data_handler_map(Self::object(this).deref()) }

    pub unsafe fn is_debug_evaluate_context_map(this: *const Self) -> bool {
        is_debug_evaluate_context_map(Self::object(this).deref())
    }

    pub unsafe fn is_debug_info_map(this: *const Self) -> bool { is_debug_info_map(Self::object(this).deref()) }

    pub unsafe fn is_debug_script_scope_info_map(this: *const Self) -> bool {
        is_debug_script_scope_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_descriptor_array_map(this: *const Self) -> bool {
        is_descriptor_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_dictionary_template_info_map(this: *const Self) -> bool {
        is_dictionary_template_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_double_string_cache_map(this: *const Self) -> bool {
        is_double_string_cache_map(Self::object(this).deref())
    }

    pub unsafe fn is_embedder_data_array_map(this: *const Self) -> bool {
        is_embedder_data_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_enum_cache_map(this: *const Self) -> bool { is_enum_cache_map(Self::object(this).deref()) }

    pub unsafe fn is_ephemeron_hash_table_map(this: *const Self) -> bool {
        is_ephemeron_hash_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_error_stack_data_map(this: *const Self) -> bool {
        is_error_stack_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_eval_context_map(this: *const Self) -> bool { is_eval_context_map(Self::object(this).deref()) }

    pub unsafe fn is_exposed_trusted_object_map(this: *const Self) -> bool {
        is_exposed_trusted_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_external_one_byte_string_map(this: *const Self) -> bool {
        is_external_one_byte_string(Self::object(this).deref())
    }

    pub unsafe fn is_external_string_map(this: *const Self) -> bool {
        is_external_string_map(Self::object(this).deref())
    }

    pub unsafe fn is_external_two_byte_string_map(this: *const Self) -> bool {
        is_external_two_byte_string(Self::object(this).deref())
    }

    pub unsafe fn is_feedback_cell_map(this: *const Self) -> bool { is_feedback_cell_map(Self::object(this).deref()) }

    pub unsafe fn is_feedback_metadata_map(this: *const Self) -> bool {
        is_feedback_metadata_map(Self::object(this).deref())
    }

    pub unsafe fn is_feedback_vector_map(this: *const Self) -> bool {
        is_feedback_vector_map(Self::object(this).deref())
    }

    pub unsafe fn is_filler_map(this: *const Self) -> bool { is_filler_map(Self::object(this).deref()) }

    pub unsafe fn is_fixed_array_base_map(this: *const Self) -> bool {
        is_fixed_array_base_map(Self::object(this).deref())
    }

    pub unsafe fn is_fixed_array_exact_map(this: *const Self) -> bool {
        is_fixed_array_exact_map(Self::object(this).deref())
    }

    pub unsafe fn is_fixed_array_map(this: *const Self) -> bool { is_fixed_array_map(Self::object(this).deref()) }

    pub unsafe fn is_fixed_double_array_map(this: *const Self) -> bool {
        is_fixed_double_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_float16_typed_array_constructor_map(this: *const Self) -> bool {
        is_float16_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_float32_typed_array_constructor_map(this: *const Self) -> bool {
        is_float32_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_float64_typed_array_constructor_map(this: *const Self) -> bool {
        is_float64_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_for_in_enumerator_holder_map(this: *const Self) -> bool {
        is_for_in_enumerator_holder_map(Self::object(this).deref())
    }

    pub unsafe fn is_foreign_map(this: *const Self) -> bool { is_foreign_map(Self::object(this).deref()) }

    pub unsafe fn is_free_space_map(this: *const Self) -> bool { is_free_space_map(Self::object(this).deref()) }

    pub unsafe fn is_free_space_or_filler_map(this: *const Self) -> bool {
        is_free_space_or_filler(Self::object(this).deref())
    }

    pub unsafe fn is_function_context_map(this: *const Self) -> bool {
        is_function_context_map(Self::object(this).deref())
    }

    pub unsafe fn is_function_template_info_map(this: *const Self) -> bool {
        is_function_template_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_function_template_rare_data_map(this: *const Self) -> bool {
        is_function_template_rare_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_gc_safe_code_map(this: *const Self) -> bool { is_gc_safe_code(Self::object(this).deref()) }

    pub unsafe fn is_global_dictionary_map(this: *const Self) -> bool {
        is_global_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_hash_seed_wrapper_map(this: *const Self) -> bool {
        is_hash_seed_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_hash_table_map(this: *const Self) -> bool { is_hash_table_map(Self::object(this).deref()) }

    pub unsafe fn is_heap_number_map(this: *const Self) -> bool { is_heap_number_map_(Self::object(this).deref()) }

    pub unsafe fn is_hole_map(this: *const Self) -> bool { is_hole_map(Self::object(this).deref()) }

    pub unsafe fn is_instruction_stream_map(this: *const Self) -> bool {
        is_instruction_stream_map(Self::object(this).deref())
    }

    pub unsafe fn is_int16_typed_array_constructor_map(this: *const Self) -> bool {
        is_int16_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_int32_typed_array_constructor_map(this: *const Self) -> bool {
        is_int32_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_int8_typed_array_constructor_map(this: *const Self) -> bool {
        is_int8_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_interceptor_info_map(this: *const Self) -> bool {
        is_interceptor_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_internalized_string_map(this: *const Self) -> bool {
        is_internalized_string_map(Self::object(this).deref())
    }

    pub unsafe fn is_interpreter_data_map(this: *const Self) -> bool {
        is_interpreter_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_ir_regexp_data_map(this: *const Self) -> bool { is_ir_regexp_data_map(Self::object(this).deref()) }

    pub unsafe fn is_jsapi_object_with_embedder_slots_map(this: *const Self) -> bool {
        is_jsapi_object_with_embedder_slots_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_api_object_map(this: *const Self) -> bool { is_js_api_object_map(Self::object(this).deref()) }

    pub unsafe fn is_js_api_wrapper_object_map(this: *const Self) -> bool {
        is_js_api_wrapper_object_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_arguments_object_map(this: *const Self) -> bool {
        is_js_arguments_object_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_buffer_map(this: *const Self) -> bool {
        is_js_array_buffer_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_buffer_view_map(this: *const Self) -> bool {
        is_js_array_buffer_view_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_constructor_map(this: *const Self) -> bool {
        is_js_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_iterator_map(this: *const Self) -> bool {
        is_js_array_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_iterator_prototype_map(this: *const Self) -> bool {
        is_js_array_iterator_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_array_map(this: *const Self) -> bool { is_js_array_map_(Self::object(this).deref()) }

    pub unsafe fn is_js_async_disposable_stack_map(this: *const Self) -> bool {
        is_js_async_disposable_stack_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_async_from_sync_iterator_map(this: *const Self) -> bool {
        is_js_async_from_sync_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_async_function_object_map(this: *const Self) -> bool {
        is_js_async_function_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_async_generator_object_map(this: *const Self) -> bool {
        is_js_async_generator_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_bound_function_map(this: *const Self) -> bool {
        is_js_bound_function_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_class_constructor_map(this: *const Self) -> bool {
        is_js_class_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_collator_map(this: *const Self) -> bool { is_js_collator_map(Self::object(this).deref()) }

    pub unsafe fn is_js_collection_iterator_map(this: *const Self) -> bool {
        is_js_collection_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_collection_map(this: *const Self) -> bool { is_js_collection_map(Self::object(this).deref()) }

    pub unsafe fn is_js_context_extension_object_map(this: *const Self) -> bool {
        is_js_context_extension_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_custom_elements_object_map(this: *const Self) -> bool {
        is_js_custom_elements_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_data_view_map(this: *const Self) -> bool { is_js_data_view_map(Self::object(this).deref()) }

    pub unsafe fn is_js_data_view_or_rab_gsab_data_view_map(this: *const Self) -> bool {
        is_js_data_view_or_rab_gsab_data_view_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_date_map(this: *const Self) -> bool { is_js_date_map(Self::object(this).deref()) }

    pub unsafe fn is_js_date_time_format_map(this: *const Self) -> bool {
        is_js_date_time_format_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_deferred_module_namespace_map(this: *const Self) -> bool {
        is_js_deferred_module_namespace_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_detached_typed_array_map(this: *const Self) -> bool {
        is_js_detached_typed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_display_names_map(this: *const Self) -> bool {
        is_js_display_names_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_disposable_stack_base_map(this: *const Self) -> bool {
        is_js_disposable_stack_base_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_duration_format_map(this: *const Self) -> bool {
        is_js_duration_format_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_error_map(this: *const Self) -> bool { is_js_error_map_(Self::object(this).deref()) }

    pub unsafe fn is_js_external_object_map(this: *const Self) -> bool {
        is_js_external_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_finalization_registry_map(this: *const Self) -> bool {
        is_js_finalization_registry_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_function_map(this: *const Self) -> bool { is_js_function_map(Self::object(this).deref()) }

    pub unsafe fn is_js_function_or_bound_function_or_wrapped_function_map(this: *const Self) -> bool {
        is_js_function_or_bound_function_or_wrapped_function_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_function_with_prototype_map(this: *const Self) -> bool {
        is_js_function_with_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_function_without_prototype_map(this: *const Self) -> bool {
        is_js_function_without_prototype_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_generator_object_map(this: *const Self) -> bool {
        is_js_generator_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_global_object_map(this: *const Self) -> bool {
        is_js_global_object_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_global_proxy_map(this: *const Self) -> bool {
        is_js_global_proxy_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_internal_prototype_base_map(this: *const Self) -> bool {
        is_js_internal_prototype_base_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_concat_helper_map(this: *const Self) -> bool {
        is_js_iterator_concat_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_drop_helper_map(this: *const Self) -> bool {
        is_js_iterator_drop_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_filter_helper_map(this: *const Self) -> bool {
        is_js_iterator_filter_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_flat_map_helper_map(this: *const Self) -> bool {
        is_js_iterator_flat_map_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_helper_map(this: *const Self) -> bool {
        is_js_iterator_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_helper_simple_map(this: *const Self) -> bool {
        is_js_iterator_helper_simple_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_map_helper_map(this: *const Self) -> bool {
        is_js_iterator_map_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_prototype_map(this: *const Self) -> bool {
        is_js_iterator_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_take_helper_map(this: *const Self) -> bool {
        is_js_iterator_take_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_zip_helper_map(this: *const Self) -> bool {
        is_js_iterator_zip_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_iterator_zip_keyed_helper_map(this: *const Self) -> bool {
        is_js_iterator_zip_keyed_helper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_last_dummy_api_object_map(this: *const Self) -> bool {
        is_js_last_dummy_api_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_list_format_map(this: *const Self) -> bool { is_js_list_format_map(Self::object(this).deref()) }

    pub unsafe fn is_js_locale_map(this: *const Self) -> bool { is_js_locale_map(Self::object(this).deref()) }

    pub unsafe fn is_js_map_iterator_map(this: *const Self) -> bool {
        is_js_map_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_map_iterator_prototype_map(this: *const Self) -> bool {
        is_js_map_iterator_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_map_key_iterator_map(this: *const Self) -> bool {
        is_js_map_key_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_map_key_value_iterator_map(this: *const Self) -> bool {
        is_js_map_key_value_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_map_map(this: *const Self) -> bool { is_js_map_map(Self::object(this).deref()) }

    pub unsafe fn is_js_map_value_iterator_map(this: *const Self) -> bool {
        is_js_map_value_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_message_object_map(this: *const Self) -> bool {
        is_js_message_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_module_namespace_map(this: *const Self) -> bool {
        is_js_module_namespace_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_number_format_map(this: *const Self) -> bool {
        is_js_number_format_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_object_exact_map(this: *const Self) -> bool {
        is_js_object_exact_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_object_map(this: *const Self) -> bool { is_js_object_map_(Self::object(this).deref()) }

    pub unsafe fn is_js_object_prototype_map(this: *const Self) -> bool {
        is_js_object_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_object_with_embedder_slots_map(this: *const Self) -> bool {
        is_js_object_with_embedder_slots_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_plural_rules_map(this: *const Self) -> bool {
        is_js_plural_rules_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_primitive_wrapper_map(this: *const Self) -> bool {
        is_js_primitive_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_promise_constructor_map(this: *const Self) -> bool {
        is_js_promise_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_promise_map(this: *const Self) -> bool { is_js_promise_map(Self::object(this).deref()) }

    pub unsafe fn is_js_promise_prototype_map(this: *const Self) -> bool {
        is_js_promise_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_proxy_map(this: *const Self) -> bool { is_js_proxy_map_(Self::object(this).deref()) }

    pub unsafe fn is_js_rab_gsab_data_view_map(this: *const Self) -> bool {
        is_js_rab_gsab_data_view_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_raw_json_map(this: *const Self) -> bool { is_js_raw_json_map(Self::object(this).deref()) }

    pub unsafe fn is_js_receiver_map(this: *const Self) -> bool { is_js_receiver_map_(Self::object(this).deref()) }

    pub unsafe fn is_js_regexp_constructor_map(this: *const Self) -> bool {
        is_js_regexp_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_regexp_map(this: *const Self) -> bool { is_js_regexp_map(Self::object(this).deref()) }

    pub unsafe fn is_js_regexp_prototype_map(this: *const Self) -> bool {
        is_js_regexp_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_regexp_string_iterator_map(this: *const Self) -> bool {
        is_js_regexp_string_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_relative_time_format_map(this: *const Self) -> bool {
        is_js_relative_time_format_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_segment_iterator_map(this: *const Self) -> bool {
        is_js_segment_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_segmenter_map(this: *const Self) -> bool { is_js_segmenter_map(Self::object(this).deref()) }

    pub unsafe fn is_js_segments_map(this: *const Self) -> bool { is_js_segments_map(Self::object(this).deref()) }

    pub unsafe fn is_js_set_iterator_map(this: *const Self) -> bool {
        is_js_set_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_set_iterator_prototype_map(this: *const Self) -> bool {
        is_js_set_iterator_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_set_key_value_iterator_map(this: *const Self) -> bool {
        is_js_set_key_value_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_set_map(this: *const Self) -> bool { is_js_set_map(Self::object(this).deref()) }

    pub unsafe fn is_js_set_prototype_map(this: *const Self) -> bool {
        is_js_set_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_set_value_iterator_map(this: *const Self) -> bool {
        is_js_set_value_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_shadow_realm_map(this: *const Self) -> bool {
        is_js_shadow_realm_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_special_api_object_map(this: *const Self) -> bool {
        is_js_special_api_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_special_object_map(this: *const Self) -> bool {
        is_js_special_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_string_iterator_map(this: *const Self) -> bool {
        is_js_string_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_string_iterator_prototype_map(this: *const Self) -> bool {
        is_js_string_iterator_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_sync_disposable_stack_map(this: *const Self) -> bool {
        is_js_sync_disposable_stack_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_duration_map(this: *const Self) -> bool {
        is_js_temporal_duration_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_instant_map(this: *const Self) -> bool {
        is_js_temporal_instant_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_plain_date_map(this: *const Self) -> bool {
        is_js_temporal_plain_date_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_plain_date_time_map(this: *const Self) -> bool {
        is_js_temporal_plain_date_time_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_plain_month_day_map(this: *const Self) -> bool {
        is_js_temporal_plain_month_day_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_plain_time_map(this: *const Self) -> bool {
        is_js_temporal_plain_time_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_plain_year_month_map(this: *const Self) -> bool {
        is_js_temporal_plain_year_month_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_temporal_zoned_date_time_map(this: *const Self) -> bool {
        is_js_temporal_zoned_date_time_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_typed_array_map(this: *const Self) -> bool {
        is_js_typed_array_map_(Self::object(this).deref())
    }

    pub unsafe fn is_js_typed_array_prototype_map(this: *const Self) -> bool {
        is_js_typed_array_prototype_map(Self::object(this).deref())
    }

    pub unsafe fn is_jsv8_break_iterator_map(this: *const Self) -> bool {
        is_jsv8_break_iterator_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_valid_iterator_wrapper_map(this: *const Self) -> bool {
        is_js_valid_iterator_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_weak_collection_map(this: *const Self) -> bool {
        is_js_weak_collection_map(Self::object(this).deref())
    }

    pub unsafe fn is_js_weak_map_map(this: *const Self) -> bool { is_js_weak_map_map(Self::object(this).deref()) }

    pub unsafe fn is_js_weak_ref_map(this: *const Self) -> bool { is_js_weak_ref_map(Self::object(this).deref()) }

    pub unsafe fn is_js_weak_set_map(this: *const Self) -> bool { is_js_weak_set_map(Self::object(this).deref()) }

    pub unsafe fn is_js_wrapped_function_map(this: *const Self) -> bool {
        is_js_wrapped_function_map(Self::object(this).deref())
    }

    pub unsafe fn is_load_handler_map(this: *const Self) -> bool { is_load_handler_map(Self::object(this).deref()) }

    pub unsafe fn is_map_map(this: *const Self) -> bool { is_map_map(Self::object(this).deref()) }

    pub unsafe fn is_maybe_read_only_js_object_map(this: *const Self) -> bool {
        is_maybe_read_only_js_object_map_(Self::object(this).deref())
    }

    pub unsafe fn is_mega_dom_handler_map(this: *const Self) -> bool {
        is_mega_dom_handler_map(Self::object(this).deref())
    }

    pub unsafe fn is_microtask_map(this: *const Self) -> bool { is_microtask_map(Self::object(this).deref()) }

    pub unsafe fn is_module_context_map(this: *const Self) -> bool { is_module_context_map(Self::object(this).deref()) }

    pub unsafe fn is_module_map(this: *const Self) -> bool { is_module_map(Self::object(this).deref()) }

    pub unsafe fn is_module_request_map(this: *const Self) -> bool { is_module_request_map(Self::object(this).deref()) }

    pub unsafe fn is_name_dictionary_map(this: *const Self) -> bool {
        is_name_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_name_map(this: *const Self) -> bool { is_name_map(Self::object(this).deref()) }

    pub unsafe fn is_name_to_index_hash_table_map(this: *const Self) -> bool {
        is_name_to_index_hash_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_native_context_map(this: *const Self) -> bool { is_native_context_map(Self::object(this).deref()) }

    pub unsafe fn is_number_dictionary_map(this: *const Self) -> bool {
        is_number_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_object_boilerplate_description_map(this: *const Self) -> bool {
        is_object_boilerplate_description_map(Self::object(this).deref())
    }

    pub unsafe fn is_object_template_info_map(this: *const Self) -> bool {
        is_object_template_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_oddball_map(this: *const Self) -> bool { is_oddball_map(Self::object(this).deref()) }

    pub unsafe fn is_on_heap_basic_block_profiler_data_map(this: *const Self) -> bool {
        is_on_heap_basic_block_profiler_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_ordered_hash_map_map(this: *const Self) -> bool {
        is_ordered_hash_map_map(Self::object(this).deref())
    }

    pub unsafe fn is_ordered_hash_set_map(this: *const Self) -> bool {
        is_ordered_hash_set_map(Self::object(this).deref())
    }

    pub unsafe fn is_ordered_name_dictionary_map(this: *const Self) -> bool {
        is_ordered_name_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_preparse_data_map(this: *const Self) -> bool { is_preparse_data_map(Self::object(this).deref()) }

    pub unsafe fn is_primitive_heap_object_map(this: *const Self) -> bool {
        is_primitive_heap_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_capability_map(this: *const Self) -> bool {
        is_promise_capability_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_fulfill_reaction_job_task_map(this: *const Self) -> bool {
        is_promise_fulfill_reaction_job_task_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_reaction_job_task_map(this: *const Self) -> bool {
        is_promise_reaction_job_task_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_reaction_map(this: *const Self) -> bool {
        is_promise_reaction_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_reject_reaction_job_task_map(this: *const Self) -> bool {
        is_promise_reject_reaction_job_task_map(Self::object(this).deref())
    }

    pub unsafe fn is_promise_resolve_thenable_job_task_map(this: *const Self) -> bool {
        is_promise_resolve_thenable_job_task_map(Self::object(this).deref())
    }

    pub unsafe fn is_property_array_map(this: *const Self) -> bool { is_property_array_map(Self::object(this).deref()) }

    pub unsafe fn is_property_cell_map(this: *const Self) -> bool { is_property_cell_map(Self::object(this).deref()) }

    pub unsafe fn is_property_descriptor_object_map(this: *const Self) -> bool {
        is_property_descriptor_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_property_dictionary_map(this: *const Self) -> bool {
        is_property_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_protected_fixed_array_map(this: *const Self) -> bool {
        is_protected_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_protected_weak_fixed_array_map(this: *const Self) -> bool {
        is_protected_weak_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_prototype_info_map(this: *const Self) -> bool { is_prototype_info_map(Self::object(this).deref()) }

    pub unsafe fn is_prototype_shared_closure_info_map(this: *const Self) -> bool {
        is_prototype_shared_closure_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_regexp_boilerplate_description_map(this: *const Self) -> bool {
        is_regexp_boilerplate_description_map(Self::object(this).deref())
    }

    pub unsafe fn is_regexp_data_map(this: *const Self) -> bool { is_regexp_data_map(Self::object(this).deref()) }

    pub unsafe fn is_regexp_data_wrapper_map(this: *const Self) -> bool {
        is_regexp_data_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_regexp_match_info_map(this: *const Self) -> bool {
        is_regexp_match_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_registered_symbol_table_map(this: *const Self) -> bool {
        is_registered_symbol_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_scope_info_map(this: *const Self) -> bool { is_scope_info_map(Self::object(this).deref()) }

    pub unsafe fn is_script_context_map(this: *const Self) -> bool { is_script_context_map(Self::object(this).deref()) }

    pub unsafe fn is_script_context_table_map(this: *const Self) -> bool {
        is_script_context_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_script_map(this: *const Self) -> bool { is_script_map(Self::object(this).deref()) }

    pub unsafe fn is_script_or_module_map(this: *const Self) -> bool {
        is_script_or_module_map(Self::object(this).deref())
    }

    pub unsafe fn is_seq_one_byte_string_map(this: *const Self) -> bool {
        is_seq_one_byte_string(Self::object(this).deref())
    }

    pub unsafe fn is_seq_string_map(this: *const Self) -> bool { is_seq_string_map(Self::object(this).deref()) }

    pub unsafe fn is_seq_two_byte_string_map(this: *const Self) -> bool {
        is_seq_two_byte_string(Self::object(this).deref())
    }

    pub unsafe fn is_shared_function_info_map(this: *const Self) -> bool {
        is_shared_function_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_shared_function_info_wrapper_map(this: *const Self) -> bool {
        is_shared_function_info_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_simple_name_dictionary_map(this: *const Self) -> bool {
        is_simple_name_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_simple_number_dictionary_map(this: *const Self) -> bool {
        is_simple_number_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_sliced_string_map(this: *const Self) -> bool { is_sliced_string_map(Self::object(this).deref()) }

    pub unsafe fn is_sloppy_arguments_elements_map(this: *const Self) -> bool {
        is_sloppy_arguments_elements_map(Self::object(this).deref())
    }

    pub unsafe fn is_small_ordered_hash_map_map(this: *const Self) -> bool {
        is_small_ordered_hash_map_map(Self::object(this).deref())
    }

    pub unsafe fn is_small_ordered_hash_set_map(this: *const Self) -> bool {
        is_small_ordered_hash_set_map(Self::object(this).deref())
    }

    pub unsafe fn is_small_ordered_hash_table_map(this: *const Self) -> bool {
        is_small_ordered_hash_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_small_ordered_name_dictionary_map(this: *const Self) -> bool {
        is_small_ordered_name_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_sort_state_map(this: *const Self) -> bool { is_sort_state_map(Self::object(this).deref()) }

    pub unsafe fn is_source_text_module_info_entry_map(this: *const Self) -> bool {
        is_source_text_module_info_entry_map(Self::object(this).deref())
    }

    pub unsafe fn is_source_text_module_map(this: *const Self) -> bool {
        is_source_text_module_map(Self::object(this).deref())
    }

    pub unsafe fn is_stack_frame_info_map(this: *const Self) -> bool {
        is_stack_frame_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_stack_trace_info_map(this: *const Self) -> bool {
        is_stack_trace_info_map(Self::object(this).deref())
    }

    pub unsafe fn is_store_handler_map(this: *const Self) -> bool { is_store_handler_map(Self::object(this).deref()) }

    pub unsafe fn is_string_map(this: *const Self) -> bool { is_string_map_(Self::object(this).deref()) }

    pub unsafe fn is_struct_map(this: *const Self) -> bool { is_struct_map(Self::object(this).deref()) }

    pub unsafe fn is_swiss_name_dictionary_map(this: *const Self) -> bool {
        is_swiss_name_dictionary_map(Self::object(this).deref())
    }

    pub unsafe fn is_symbol_map(this: *const Self) -> bool { is_symbol_map(Self::object(this).deref()) }

    pub unsafe fn is_synthetic_module_map(this: *const Self) -> bool {
        is_synthetic_module_map(Self::object(this).deref())
    }

    pub unsafe fn is_template_info_map(this: *const Self) -> bool { is_template_info_map(Self::object(this).deref()) }

    pub unsafe fn is_template_info_with_properties_map(this: *const Self) -> bool {
        is_template_info_with_properties_map(Self::object(this).deref())
    }

    pub unsafe fn is_template_object_description_map(this: *const Self) -> bool {
        is_template_object_description_map(Self::object(this).deref())
    }

    pub unsafe fn is_thin_string_map(this: *const Self) -> bool { is_thin_string_map(Self::object(this).deref()) }

    pub unsafe fn is_transition_array_map(this: *const Self) -> bool {
        is_transition_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_trusted_byte_array_map(this: *const Self) -> bool {
        is_trusted_byte_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_trusted_fixed_array_base_map(this: *const Self) -> bool {
        is_trusted_fixed_array_base_map(Self::object(this).deref())
    }

    pub unsafe fn is_trusted_fixed_array_map(this: *const Self) -> bool {
        is_trusted_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_trusted_foreign_map(this: *const Self) -> bool {
        is_trusted_foreign_map(Self::object(this).deref())
    }

    pub unsafe fn is_trusted_object_map(this: *const Self) -> bool { is_trusted_object_map(Self::object(this).deref()) }

    pub unsafe fn is_trusted_weak_fixed_array_map(this: *const Self) -> bool {
        is_trusted_weak_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_tuple2_map(this: *const Self) -> bool { is_tuple2_map(Self::object(this).deref()) }

    pub unsafe fn is_turbofan_bitset_type_map(this: *const Self) -> bool {
        is_turbofan_bitset_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turbofan_heap_constant_type_map(this: *const Self) -> bool {
        is_turbofan_heap_constant_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turbofan_other_number_constant_type_map(this: *const Self) -> bool {
        is_turbofan_other_number_constant_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turbofan_range_type_map(this: *const Self) -> bool {
        is_turbofan_range_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turbofan_type_map(this: *const Self) -> bool { is_turbofan_type_map(Self::object(this).deref()) }

    pub unsafe fn is_turbofan_union_type_map(this: *const Self) -> bool {
        is_turbofan_union_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_float64_range_type_map(this: *const Self) -> bool {
        is_turboshaft_float64_range_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_float64_set_type_map(this: *const Self) -> bool {
        is_turboshaft_float64_set_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_float64_type_map(this: *const Self) -> bool {
        is_turboshaft_float64_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_type_map(this: *const Self) -> bool {
        is_turboshaft_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word32_range_type_map(this: *const Self) -> bool {
        is_turboshaft_word32_range_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word32_set_type_map(this: *const Self) -> bool {
        is_turboshaft_word32_set_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word32_type_map(this: *const Self) -> bool {
        is_turboshaft_word32_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word64_range_type_map(this: *const Self) -> bool {
        is_turboshaft_word64_range_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word64_set_type_map(this: *const Self) -> bool {
        is_turboshaft_word64_set_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_turboshaft_word64_type_map(this: *const Self) -> bool {
        is_turboshaft_word64_type_map(Self::object(this).deref())
    }

    pub unsafe fn is_typed_array_constructor_map(this: *const Self) -> bool {
        is_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_uint16_typed_array_constructor_map(this: *const Self) -> bool {
        is_uint16_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_uint32_typed_array_constructor_map(this: *const Self) -> bool {
        is_uint32_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_uint8_clamped_typed_array_constructor_map(this: *const Self) -> bool {
        is_uint8_clamped_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_uint8_typed_array_constructor_map(this: *const Self) -> bool {
        is_uint8_typed_array_constructor_map(Self::object(this).deref())
    }

    pub unsafe fn is_uncompiled_data_map(this: *const Self) -> bool {
        is_uncompiled_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_uncompiled_data_with_preparse_data_and_job_map(this: *const Self) -> bool {
        is_uncompiled_data_with_preparse_data_and_job_map(Self::object(this).deref())
    }

    pub unsafe fn is_uncompiled_data_with_preparse_data_map(this: *const Self) -> bool {
        is_uncompiled_data_with_preparse_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_uncompiled_data_without_preparse_data_map(this: *const Self) -> bool {
        is_uncompiled_data_without_preparse_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_uncompiled_data_without_preparse_data_with_job_map(this: *const Self) -> bool {
        is_uncompiled_data_without_preparse_data_with_job_map(Self::object(this).deref())
    }

    pub unsafe fn is_uninitialized_heap_number_map(this: *const Self) -> bool {
        is_uninitialized_heap_number_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_array_map(this: *const Self) -> bool { is_wasm_array_map(Self::object(this).deref()) }

    pub unsafe fn is_wasm_capi_function_data_map(this: *const Self) -> bool {
        is_wasm_capi_function_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_continuation_object_map(this: *const Self) -> bool {
        is_wasm_continuation_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_custom_map_map(this: *const Self) -> bool {
        is_wasm_custom_map_map_(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_custom_map_wrapper_map(this: *const Self) -> bool {
        is_wasm_custom_map_wrapper_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_dispatch_table_for_imports_map(this: *const Self) -> bool {
        is_wasm_dispatch_table_for_imports_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_dispatch_table_map(this: *const Self) -> bool {
        is_wasm_dispatch_table_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_exception_package_map(this: *const Self) -> bool {
        is_wasm_exception_package_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_exception_tag_map(this: *const Self) -> bool {
        is_wasm_exception_tag_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_exported_function_data_map(this: *const Self) -> bool {
        is_wasm_exported_function_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_fast_api_call_data_map(this: *const Self) -> bool {
        is_wasm_fast_api_call_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_func_ref_map(this: *const Self) -> bool { is_wasm_func_ref_map(Self::object(this).deref()) }

    pub unsafe fn is_wasm_function_data_map(this: *const Self) -> bool {
        is_wasm_function_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_global_object_map(this: *const Self) -> bool {
        is_wasm_global_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_import_data_map(this: *const Self) -> bool {
        is_wasm_import_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_instance_object_map(this: *const Self) -> bool {
        is_wasm_instance_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_internal_function_map(this: *const Self) -> bool {
        is_wasm_internal_function_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_memory_object_map(this: *const Self) -> bool {
        is_wasm_memory_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_module_object_map(this: *const Self) -> bool {
        is_wasm_module_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_object_map(this: *const Self) -> bool { is_wasm_object_map_(Self::object(this).deref()) }

    pub unsafe fn is_wasm_resume_data_map(this: *const Self) -> bool {
        is_wasm_resume_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_stack_object_map(this: *const Self) -> bool {
        is_wasm_stack_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_string_view_iter_map(this: *const Self) -> bool {
        is_wasm_string_view_iter_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_struct_map(this: *const Self) -> bool { is_wasm_struct_map(Self::object(this).deref()) }

    pub unsafe fn is_wasm_suspender_object_map(this: *const Self) -> bool {
        is_wasm_suspender_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_suspending_object_map(this: *const Self) -> bool {
        is_wasm_suspending_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_table_object_map(this: *const Self) -> bool {
        is_wasm_table_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_tag_object_map(this: *const Self) -> bool {
        is_wasm_tag_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_trusted_instance_data_map(this: *const Self) -> bool {
        is_wasm_trusted_instance_data_map(Self::object(this).deref())
    }

    pub unsafe fn is_wasm_type_info_map(this: *const Self) -> bool { is_wasm_type_info_map(Self::object(this).deref()) }

    pub unsafe fn is_wasm_value_object_map(this: *const Self) -> bool {
        is_wasm_value_object_map(Self::object(this).deref())
    }

    pub unsafe fn is_weak_array_list_map(this: *const Self) -> bool {
        is_weak_array_list_map(Self::object(this).deref())
    }

    pub unsafe fn is_weak_cell_map(this: *const Self) -> bool { is_weak_cell_map(Self::object(this).deref()) }

    pub unsafe fn is_weak_fixed_array_map(this: *const Self) -> bool {
        is_weak_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_weak_homomorphic_fixed_array_map(this: *const Self) -> bool {
        is_weak_homomorphic_fixed_array_map(Self::object(this).deref())
    }

    pub unsafe fn is_with_context_map(this: *const Self) -> bool { is_with_context_map(Self::object(this).deref()) }

    pub unsafe fn is_boolean_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        eq_object_ref((*this).base.base, JSHeapBroker::boolean_map(broker).base.base)
    }

    pub unsafe fn is_null_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        eq_object_ref((*this).base.base, JSHeapBroker::null_map(broker).base.base)
    }

    pub unsafe fn is_undefined_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        eq_object_ref((*this).base.base, JSHeapBroker::undefined_map(broker).base.base)
    }

    pub unsafe fn is_any_wasm_object_map(this: *const Self) -> bool {
        Self::is_wasm_object_map(this) || Self::is_wasm_custom_map_map(this)
    }

    pub unsafe fn is_string_wrapper_map(this: *const Self) -> bool {
        Self::is_js_primitive_wrapper_map(this) && is_string_wrapper_elements_kind(Self::elements_kind(this))
    }

    pub unsafe fn is_one_byte_string_map(this: *const Self) -> bool { is_one_byte_string(Self::instance_type(this)) }

    pub unsafe fn is_two_byte_string_map(this: *const Self) -> bool { is_two_byte_string(Self::instance_type(this)) }

    pub unsafe fn can_inline_element_access(this: *const Self) -> bool {
        if !Self::is_js_object_map(this) {
            return false;
        }
        if Self::is_access_check_needed(this) {
            return false;
        }
        if Self::has_indexed_interceptor(this) {
            return false;
        }
        if Self::instance_type(this) == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
            return false;
        }
        let kind = Self::elements_kind(this);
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
    pub unsafe fn as_elements_kind(
        this: *const Self,
        broker: *mut JSHeapBroker,
        kind: ElementsKind,
    ) -> OptionalRef<Self> {
        let current_kind = Self::elements_kind(this);
        if kind == current_kind {
            return OptionalRef::from_ref_map_ref(*this);
        }
        let mut maybe_result = Map::try_as_elements_kind(
            JSHeapBroker::isolate(broker),
            DirectHandle::<Map>::from_handle(Self::object(this)),
            kind,
            ConcurrencyMode::Concurrent,
        );
        if !maybe_result.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_map_ref(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"MapRef::AsElementsKind \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1405,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return OptionalRef::new();
        }
        OptionalRef::from_ref_map_ref(make_ref_assume_memory_fence::<Tagged<Map>, Self, Map>(
            broker,
            *optional::<Tagged<Map>>::value_mut(&raw mut maybe_result),
        ))
    }

    pub unsafe fn prototypes_elements_do_not_have_accessors_or_throw(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        prototype_maps: *mut ZoneVector<Self>,
    ) -> bool {
        let mut prototype_map = HeapObjectRef::map(&Self::prototype(this, broker), broker);
        while !matches!(Self::oddball_type(&raw const prototype_map, broker), OddballType::Null) {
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
            if !Self::is_js_object_map(&raw const prototype_map)
                || !Self::is_stable(&raw const prototype_map)
                || !is_fast_or_nonextensible_or_sealed_elements_kind(Self::elements_kind(&raw const prototype_map))
            {
                return false;
            }
            ZoneVector::<Self>::push_back(prototype_maps, &raw const prototype_map);
            prototype_map = HeapObjectRef::map(&Self::prototype(&raw const prototype_map, broker), broker);
        }
        true
    }

    pub unsafe fn supports_fast_array_iteration(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        supports_fast_array_iteration(broker, *this)
    }

    pub unsafe fn supports_fast_array_resize(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        supports_fast_array_resize(broker, *this)
    }
}

pub unsafe fn record_consistent_js_function_view_dependency_if_needed(
    broker: *const JSHeapBroker,
    ref_: JSFunctionRef,
    data: *mut JSFunctionData,
    used_field: UsedField,
) {
    if !JSFunctionData::has_any_used_field(data) {
        // Deduplicate dependencies.
        CompilationDependencies::depend_on_consistent_js_function_view(JSHeapBroker::dependencies(broker), ref_);
    }
    JSFunctionData::set_used_field(data, used_field);
}

impl JSFunctionRef {
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<FeedbackVectorRef> {
        FeedbackCellRef::feedback_vector(&Self::raw_feedback_cell(this, broker), broker)
    }

    pub unsafe fn initial_map_instance_size_with_min_slack(this: *const Self, broker: *mut JSHeapBroker) -> i32 {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return JSFunction::compute_instance_size_with_min_slack(
                Self::object(this).arrow().arrow(),
                JSHeapBroker::isolate(broker),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *this,
            ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::INITIAL_MAP_INSTANCE_SIZE_WITH_MIN_SLACK,
        );
        JSFunctionData::initial_map_instance_size_with_min_slack(ObjectData::as_js_function(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )))
    }
}

impl MapRef {
    pub unsafe fn oddball_type(this: *const Self, broker: *mut JSHeapBroker) -> OddballType {
        if Self::instance_type(this) != instance_types::ODDBALL_TYPE {
            return OddballType::None;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::undefined_map(broker).base.base) {
            return OddballType::Undefined;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::null_map(broker).base.base) {
            return OddballType::Null;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::boolean_map(broker).base.base) {
            return OddballType::Boolean;
        }
        unreachable!()
    }
}

impl FeedbackVectorRef {
    pub unsafe fn get_closure_feedback_cell(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: i32,
    ) -> FeedbackCellRef {
        make_ref_assume_memory_fence::<Tagged<FeedbackCell>, FeedbackCellRef, FeedbackCell>(
            broker,
            FeedbackVector::closure_feedback_cell(Self::object(this).arrow().arrow(), index),
        )
    }

    pub unsafe fn get_closure_feedback_cell_array_ref(this: *mut Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        make_ref_assume_memory_fence::<Tagged<ClosureFeedbackCellArray>, HeapObjectRef, ClosureFeedbackCellArray>(
            broker,
            FeedbackVector::closure_feedback_cell_array(Self::object(this).arrow().arrow()),
        )
    }
}

impl JSObjectRef {
    pub unsafe fn raw_properties_or_hash(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union_2::<UnionSwissNameDictionary>(
            broker,
            JSReceiver::raw_properties_or_hash(Self::object(this).arrow().arrow() as *const JSReceiver),
            FlagsFooEnum::new(),
        )
    }

    /// Usable only for in-object properties. Only use this if the underlying
    /// value can be an uninitialized-sentinel. Otherwise, use the higher-level
    /// GetOwnFastConstantDataProperty/GetOwnFastConstantDoubleProperty.
    pub unsafe fn raw_inobject_property_at(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
    ) -> OptionalRef<ObjectRef> {
        check!(index.is_inobject(), c"index.is_inobject()");
        let current_map =
            HeapObject::map_with_tag(Self::object(this).arrow().arrow() as *const HeapObject, ACQUIRE_LOAD);
        // If the map changed in some prior GC epoch, our {index} could be
        // outside the valid bounds of the cached map.
        if MapRef::object(&HeapObjectRef::map(&raw const (*this).base.base, broker))
            .deref()
            .base
            .base
            .ne(current_map.base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_js_object_ref(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Map change detected in \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1521,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return OptionalRef::new();
        }
        let mut maybe_value =
            JSObject::raw_inobject_property_at(Self::object(this).arrow().arrow(), current_map, index);
        if !maybe_value.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_js_object_ref(
                                                shl::<StdoutStream, 35>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Unable to safely read property in \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1529,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return OptionalRef::new();
        }
        let value = JSHeapBroker::canonical_persistent_handle_object(
            broker,
            *optional::<TaggedObject>::value_mut(&raw mut maybe_value),
        );
        try_make_ref_handle_object(broker, value, FlagsFooEnum::new())
    }
}

impl MapRef {
    pub unsafe fn get_field_index_for(this: *const Self, descriptor_index: InternalIndex) -> FieldIndex {
        check_lt!(
            descriptor_index.as_int(),
            Self::number_of_own_descriptors(this),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        let result = FieldIndex::for_descriptor(Self::object(this).deref(), descriptor_index);
        result
    }

    pub unsafe fn get_in_object_property_offset(this: *const Self, i: i32) -> i32 {
        (Self::get_in_object_properties_start_in_words(this) as i32).wrapping_add(i).wrapping_mul(TAGGED_SIZE)
    }

    pub unsafe fn get_property_details(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> PropertyDetails {
        check_lt!(
            descriptor_index.as_int(),
            Self::number_of_own_descriptors(this),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        DescriptorArrayRef::get_property_details(&Self::instance_descriptors(this, broker), descriptor_index)
    }

    pub unsafe fn get_property_key(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> NameRef {
        check_lt!(
            descriptor_index.as_int(),
            Self::number_of_own_descriptors(this),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        DescriptorArrayRef::get_property_key(&Self::instance_descriptors(this, broker), broker, descriptor_index)
    }

    pub unsafe fn is_fixed_cow_array_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let fixed_cow_array_map = FactoryBase::<Factory>::fixed_cow_array_map::<Isolate>(Isolate::factory(
            JSHeapBroker::isolate(broker),
        )
            as *mut FactoryBase<Factory>);
        ObjectRef::equals(
            &raw const (*this).base.base,
            make_ref_handle::<Map, Self>(broker, fixed_cow_array_map).base.base,
        )
    }

    pub unsafe fn is_primitive_map(this: *const Self) -> bool {
        Self::instance_type(this) <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
    }

    pub unsafe fn find_field_owner(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> Self {
        check_lt!(
            descriptor_index.as_int(),
            Self::number_of_own_descriptors(this),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        // TODO(solanes, v8:7790): Consider caching the result of the field owner on
        // the descriptor array. It would be useful for same map as well as any
        // other map sharing that descriptor array.
        make_ref_assume_memory_fence::<Tagged<Map>, Self, Map>(
            broker,
            Map::find_field_owner(Self::object(this).arrow().arrow(), descriptor_index),
        )
    }
}

impl StringRef {
    /// With concurrent inlining on, we return std::nullopt due to not being able
    /// to use LookupIterator in a thread-safe way.
    pub unsafe fn get_char_as_string_or_undefined(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: u32,
    ) -> OptionalRef<ObjectRef> {
        let mut maybe_char = <Tagged<String>>::new();
        let result = ConcurrentLookupIterator::try_get_own_char(
            &raw mut maybe_char,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            Self::object(this).deref(),
            index as usize,
        );
        if matches!(result, ConcurrentLookupIteratorResult::GaveUp) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, u32>(
                                                shl::<StdoutStream, 11>(
                                                    shl_string_ref(
                                                        shl::<StdoutStream, 42>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"StringRef::GetCharAsStringOrUndefined on \0"),
                                                        ),
                                                        *this,
                                                    ),
                                                    rt::literal(b" at index \0"),
                                                ),
                                                index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1589,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return OptionalRef::new();
        }
        OptionalRef::from_ref::<Self>(try_make_ref::<String, Self>(broker, maybe_char, FlagsFooEnum::new()))
    }

    /// With concurrent inlining on, we currently support reading directly
    /// internalized strings, and thin strings (which are pointers to internalized
    /// strings).
    pub unsafe fn supported_string_kind(this: *const Self) -> bool {
        ObjectRef::is_internalized_string(&raw const (*this).base.base.base)
            || is_thin_string_heap_object(Self::object(this).deref().base)
    }

    pub unsafe fn is_content_accessible(this: *const Self) -> bool {
        !matches!((*(*this).base.base.base.data).kind(), ObjectDataKind::NeverSerializedHeapObject)
            || Self::supported_string_kind(this)
    }

    pub unsafe fn is_one_byte_representation(this: *const Self) -> bool {
        String::is_one_byte_representation(Self::object(this).arrow().arrow())
    }

    /// When concurrently accessing non-read-only non-supported strings, we return
    /// std::nullopt for these methods.
    /// TODO(leszeks): The broker is only needed here for tracing, maybe we could get
    /// it from a thread local instead.
    pub unsafe fn object_if_content_accessible(this: *mut Self, broker: *mut JSHeapBroker) -> optional<Handle<String>> {
        if !Self::is_content_accessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_string_ref(
                                                shl::<StdoutStream, 54>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"content for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1616,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            optional::<Handle<String>>::from_nullopt_t(NULLOPT)
        } else {
            optional::<Handle<String>>::from_v(Self::object(this))
        }
    }

    pub unsafe fn length(this: *const Self) -> u32 {
        String::length_with_acquire_load_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD)
    }

    pub unsafe fn get_first_char(this: *const Self, broker: *mut JSHeapBroker) -> optional<u16> {
        Self::get_char(this, broker, 0)
    }

    pub unsafe fn get_char(this: *const Self, broker: *mut JSHeapBroker, index: u32) -> optional<u16> {
        if !Self::is_content_accessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_string_ref(
                                                shl::<StdoutStream, 55>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"get char for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1634,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::<u16>::from_nullopt_t_u16(NULLOPT);
        }
        if !JSHeapBroker::is_main_thread(broker) {
            optional::<u16>::from_v(String::get_with_local_isolate(
                Self::object(this).arrow().arrow(),
                index,
                JSHeapBroker::local_isolate(broker),
            ))
        } else {
            // TODO(solanes, v8:7790): Remove this case once the inlining phase is
            // done concurrently all the time.
            optional::<u16>::from_v(String::get(Self::object(this).arrow().arrow(), index))
        }
    }

    pub unsafe fn to_number(this: *mut Self, broker: *mut JSHeapBroker) -> optional<f64> {
        if !Self::is_content_accessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_string_ref(
                                                shl::<StdoutStream, 53>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"number for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1651,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        try_string_to_double(
            JSHeapBroker::local_isolate(broker),
            DirectHandle::<String>::from_handle(Self::object(this)),
            23,
        )
    }

    pub unsafe fn to_int(this: *mut Self, broker: *mut JSHeapBroker, radix: i32) -> optional<f64> {
        if !Self::is_content_accessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_string_ref(
                                                shl::<StdoutStream, 52>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"toInt for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1661,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        try_string_to_int(
            JSHeapBroker::local_isolate(broker),
            DirectHandle::<String>::from_handle(Self::object(this)),
            radix,
        )
    }

    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other strings.
    pub unsafe fn unpack_if_thin(this: *mut Self, broker: *mut JSHeapBroker) -> Self {
        let obj = Self::object(this);
        if is_thin_string_map(HeapObject::map_with_tag(obj.arrow().arrow() as *const HeapObject, ACQUIRE_LOAD)) {
            // String::MakeThin sets the map with ReleaseStore after storing actual().
            return make_ref_assume_memory_fence::<Tagged<InternalizedString>, InternalizedStringRef, InternalizedString>(broker, ThinString::actual(cast::<Handle<String>, Handle<ThinString>, ThinString, String>(obj).arrow().arrow())).base;
        }
        *this
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn constants_elements_length(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            ArrayBoilerplateDescription::constant_elements(Self::object(this).arrow().arrow()).arrow(),
        ))
    }
}

impl FixedArrayRef {
    pub unsafe fn try_get(this: *const Self, broker: *mut JSHeapBroker, i: u32) -> OptionalRef<ObjectRef> {
        let value = JSHeapBroker::canonical_persistent_handle_object(
            broker,
            <TaggedArrayBase<FixedArray, Object>>::get_with_acquire_load_tag::<TaggedObject>(
                Self::object(this).arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
                ACQUIRE_LOAD,
            ),
        );
        if i >= *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length_with_tag(
            Self::object(this).arrow().arrow() as *const FixedArrayBase,
            ACQUIRE_LOAD,
        )) {
            // Right-trimming happened.
            check_lt_2!(i, FixedArrayBaseRef::length(this as *const FixedArrayBaseRef), c"i < length()");
            return OptionalRef::new();
        }
        try_make_ref_handle_object(broker, value, FlagsFooEnum::new())
    }
}

impl FixedDoubleArrayRef {
    /// Due to 64-bit unaligned reads, only usable for
    /// immutable-after-initialization FixedDoubleArrays protected by
    /// acquire-release semantics (such as boilerplate elements).
    pub unsafe fn get_from_immutable_fixed_double_array(this: *const Self, i: i32) -> Float64 {
        const {
            assert!(
                RefTraitsFixedDoubleArray::REF_SERIALIZATION_KIND as i32
                    == RefSerializationKind::NeverSerialized as i32
            )
        };
        check!((*(*this).base.base.base.data).should_access_heap(), c"data_->should_access_heap()");
        Float64::from_bits(FixedDoubleArray::get_representation(Self::object(this).arrow().arrow(), i as u32))
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        FixedArrayBase::length(Self::object(this).arrow().arrow() as *const FixedArrayBase)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn source_position_table(this: *const Self, broker: *mut JSHeapBroker) -> Handle<TrustedByteArray> {
        JSHeapBroker::canonical_persistent_handle::<TrustedByteArray>(
            broker,
            BytecodeArray::source_position_table(Self::object(this).arrow().arrow()),
        )
    }

    /// Exception handler table.
    pub unsafe fn handler_table_address(this: *const Self) -> usize {
        PrimitiveArrayBaseTrustedByteArray::begin(
            BytecodeArray::handler_table(Self::object(this).arrow().arrow()).arrow()
                as *mut PrimitiveArrayBaseTrustedByteArray,
        ) as usize
    }

    pub unsafe fn handler_table_size(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
            BytecodeArray::handler_table(Self::object(this).arrow().arrow()).arrow() as *const TrustedFixedArrayBase,
        ))
    }
}

impl AllocationSiteRef {
    pub unsafe fn nested_site(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        make_ref_assume_memory_fence_2::<TaggedSmiUnionAllocationSite, Union<Smi, AllocationSite>>(
            broker,
            AllocationSite::nested_site(Self::object(this).arrow().arrow()),
        )
    }

    pub unsafe fn is_speculation_disabled(this: *const Self) -> bool {
        AllocationSite::is_speculation_disabled(Self::object(this).arrow().arrow())
    }

    pub unsafe fn points_to_literal(this: *const Self) -> bool {
        AllocationSite::points_to_literal(Self::object(this).arrow().arrow())
    }

    pub unsafe fn get_elements_kind(this: *const Self) -> ElementsKind {
        AllocationSite::get_elements_kind(Self::object(this).arrow().arrow())
    }
}

impl BigIntRef {
    pub unsafe fn as_uint64(this: *const Self) -> usize {
        if (*(*this).base.base.data).should_access_heap() {
            return BigInt::as_uint64(Self::object(this).arrow().arrow(), std::ptr::null_mut::<bool>());
        }
        BigIntData::as_uint64(ObjectData::as_bigint(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn as_int64(this: *const Self, lossless: *mut bool) -> isize {
        if (*(*this).base.base.data).should_access_heap() {
            return BigInt::as_int64(Self::object(this).arrow().arrow(), lossless);
        }
        BigIntData::as_int64(ObjectData::as_bigint(ObjectRef::data(&raw const (*this).base.base)), lossless)
    }
}

impl BytecodeArrayRef {
    // NOTE: Concurrent reads of the actual bytecodes as well as the constant pool
    // (both immutable) do not go through BytecodeArrayRef but are performed
    // directly through the handle by BytecodeArrayIterator.

    pub unsafe fn length(this: *const Self) -> i32 { BytecodeArray::length(Self::object(this).arrow().arrow()) }

    pub unsafe fn register_count(this: *const Self) -> i32 {
        BytecodeArray::register_count(Self::object(this).arrow().arrow())
    }

    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        BytecodeArray::parameter_count(Self::object(this).arrow().arrow())
    }

    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        BytecodeArray::parameter_count_without_receiver(Self::object(this).arrow().arrow())
    }

    pub unsafe fn max_arguments(this: *const Self) -> u16 {
        BytecodeArray::max_arguments(Self::object(this).arrow().arrow())
    }

    pub unsafe fn incoming_new_target_or_generator_register(this: *const Self) -> Register {
        BytecodeArray::incoming_new_target_or_generator_register(Self::object(this).arrow().arrow())
    }
}

impl HeapObjectRef {
    pub unsafe fn map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        if (*(*this).base.data).should_access_heap() {
            return make_ref::<Tagged<Map>, MapRef, Map>(
                broker,
                cast::<Tagged<Map>, Tagged<Map>, Map, Map>(HeapObject::map(
                    Self::object(this).arrow_heap_object().arrow(),
                )),
            );
        }
        {
            rt::local!(
                v = MapRef::construct(
                    HeapObjectData::map(ObjectData::as_heap_object(ObjectRef::data(this as *const ObjectRef))),
                    true
                )
            );
            *v
        }
    }
}

impl HeapNumberRef {
    pub unsafe fn value(this: *const Self) -> f64 { HeapNumber::value(Self::object(this).arrow().arrow()) }

    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        HeapNumber::value_as_bits(Self::object(this).arrow().arrow())
    }
}

impl ContextCellRef {
    pub unsafe fn state(this: *const Self) -> ContextCellState {
        ContextCell::state(Self::object(this).arrow().arrow())
    }

    pub unsafe fn tagged_value(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union_2::<UnionHeapNumberBigInt>(
            broker,
            ContextCell::tagged_value(Self::object(this).arrow().arrow()),
            FlagsFooEnum::new(),
        )
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn bound_target_function(this: *const Self, broker: *mut JSHeapBroker) -> JSReceiverRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<
            TaggedUnion<UnionJSFunctionJSBoundFunction>,
            JSReceiverRef,
            UnionJSFunctionJSBoundFunction,
        >(broker, JSBoundFunction::bound_target_function(Self::object(this).arrow().arrow()))
    }

    pub unsafe fn bound_this(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence_2::<
            TaggedUnion<UnionHeapNumberSourceTextModule, TaggedObject>,
            UnionHeapNumberSourceTextModule,
        >(broker, JSBoundFunction::bound_this(Self::object(this).arrow().arrow()))
    }

    pub unsafe fn bound_arguments(this: *const Self, broker: *mut JSHeapBroker) -> FixedArrayRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<Tagged<FixedArray>, FixedArrayRef, FixedArray>(
            broker,
            JSBoundFunction::bound_arguments(Self::object(this).arrow().arrow()),
        )
    }
}

impl JSDataViewRef {
    pub unsafe fn byte_length(this: *const Self) -> usize {
        // Immutable after initialization.
        JSArrayBufferView::byte_length(Self::object(this).arrow().arrow() as *const JSArrayBufferView)
    }
}

impl MapRef {
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::elements_kind(Self::object(this).arrow().arrow());
        }
        BitFieldElementsKind2::decode_elements_kind(
            MapData::bit_field2(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base))).base.to_u8(),
        )
    }

    pub unsafe fn is_dictionary_map(this: *const Self) -> bool {
        Map::is_dictionary_map(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_deprecated(this: *const Self) -> bool { Map::is_deprecated(Self::object(this).arrow().arrow()) }

    pub unsafe fn number_of_own_descriptors(this: *const Self) -> i32 {
        Map::number_of_own_descriptors(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_migration_target(this: *const Self) -> bool {
        Map::is_migration_target(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_prototype_map(this: *const Self) -> bool {
        Map::is_prototype_map(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_extensible(this: *const Self) -> bool {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::is_extensible(Self::object(this).arrow().arrow());
        }
        BitFieldBool27::decode::<{ BitFieldBool27::MASK_BOOL }>(
            MapData::bit_field3(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn construction_counter(this: *const Self) -> i32 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::construction_counter(Self::object(this).arrow().arrow());
        }
        BitFieldI32_29::decode_u32::<{ BIT_FIELD_MASK_29 }, { BIT_FIELD_SHIFT_29 }>(
            MapData::bit_field3(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn is_access_check_needed(this: *const Self) -> bool {
        Map::is_access_check_needed(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_callable(this: *const Self) -> bool { Map::is_callable(Self::object(this).arrow().arrow()) }

    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_constructor(this: *const Self) -> bool { Map::is_constructor(Self::object(this).arrow().arrow()) }

    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        Map::is_undetectable(Self::object(this).arrow().arrow())
    }

    pub unsafe fn instance_size(this: *const Self) -> i32 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::instance_size(Self::object(this).arrow().arrow());
        }
        MapData::instance_size(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn next_free_field_storage_location(this: *const Self) -> FieldStorageLocation {
        Map::next_free_field_storage_location(Self::object(this).arrow().arrow())
    }

    pub unsafe fn unused_property_fields(this: *const Self) -> i32 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::unused_property_fields(Self::object(this).arrow().arrow());
        }
        MapData::unused_property_fields(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn instance_type(this: *const Self) -> InstanceType {
        Map::instance_type(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::is_abandoned_prototype_map(Self::object(this).arrow().arrow());
        }
        MapData::is_abandoned_prototype_map(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        ObjectBoilerplateDescription::boilerplate_properties_count(Self::object(this).arrow().arrow())
    }
}

impl PropertyCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        if (*(*this).base.base.data).should_access_heap() {
            return make_ref_object(
                broker,
                cast::<TaggedObject, TaggedObject, Object, Object>(PropertyCell::value(
                    Self::object(this).arrow().arrow(),
                )),
            );
        }
        ObjectRef::new(PropertyCellData::value(ObjectData::as_property_cell(ObjectRef::data(
            &raw const (*this).base.base,
        ))))
    }

    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        if (*(*this).base.base.data).should_access_heap() {
            return PropertyCell::property_details(Self::object(this).arrow().arrow());
        }
        PropertyCellData::property_details(ObjectData::as_property_cell(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<TaggedHeapObject, HeapObjectRef, HeapObject>(
            broker,
            cast::<Tagged<RegExpData>, TaggedHeapObject, HeapObject, RegExpData>(RegExpBoilerplateDescription::data(
                Self::object(this).arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(JSHeapBroker::isolate(broker)),
            )),
        )
    }

    pub unsafe fn flags(this: *const Self) -> i32 {
        RegExpBoilerplateDescription::flags(Self::object(this).arrow().arrow())
    }
}

impl FunctionTemplateInfoRef {
    /// Function pointer and a data value that should be passed to the callback.
    /// The |callback_data| must be read before the |callback|.
    pub unsafe fn callback(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        FunctionTemplateInfo::callback(
            Self::object(this).arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(JSHeapBroker::isolate(broker)),
        )
    }

    pub unsafe fn callback_data(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        let data = make_ref_assume_memory_fence_2::<TaggedObject, Object>(
            broker,
            FunctionTemplateInfo::callback_data(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
        );
        if ObjectRef::is_the_hole(&raw const data) {
            return OptionalRef::new();
        }
        OptionalRef::<ObjectRef>::from_ref_object_ref(data)
    }

    pub unsafe fn is_signature_undefined(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        is_undefined(FunctionTemplateInfo::signature(Self::object(this).arrow().arrow()).base)
    }

    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        FunctionTemplateInfo::accept_any_receiver(Self::object(this).arrow().arrow())
    }

    pub unsafe fn allowed_receiver_instance_type_range_start(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_start(Self::object(this).arrow().arrow()) as i16
    }

    pub unsafe fn allowed_receiver_instance_type_range_end(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_end(Self::object(this).arrow().arrow()) as i16
    }

    pub unsafe fn lookup_holder_of_expected_type(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        receiver_map: MapRef,
    ) -> HolderLookupResult {
        let not_found =
            HolderLookupResult::new(HolderLookup::HolderNotFound, OptionalRef::<JSObjectRef>::from_nullopt_t(NULLOPT));
        if !MapRef::is_js_object_map(&raw const receiver_map)
            || (MapRef::is_access_check_needed(&raw const receiver_map)
                && !FunctionTemplateInfo::accept_any_receiver(Self::object(this).arrow().arrow()))
        {
            return not_found;
        }
        let signature = FunctionTemplateInfo::signature(Self::object(this).arrow().arrow()).base;
        if is_undefined(signature) {
            return HolderLookupResult::new(
                HolderLookup::HolderIsReceiver,
                OptionalRef::<JSObjectRef>::from_nullopt_t(NULLOPT),
            );
        }
        let expected_receiver_type =
            DirectHandle::<FunctionTemplateInfo>::from_handle(JSHeapBroker::canonical_persistent_handle::<
                FunctionTemplateInfo,
            >(
                broker,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(signature),
            ));
        if FunctionTemplateInfo::is_template_for_map(
            expected_receiver_type.arrow().arrow().arrow(),
            MapRef::object(&raw const receiver_map).deref(),
        ) {
            return HolderLookupResult::new(
                HolderLookup::HolderIsReceiver,
                OptionalRef::<JSObjectRef>::from_nullopt_t(NULLOPT),
            );
        }
        if !MapRef::is_js_global_proxy_map(&raw const receiver_map) {
            return not_found;
        }
        let prototype = MapRef::prototype(&raw const receiver_map, broker);
        if ObjectRef::is_null(&raw const prototype.base) {
            return not_found;
        }
        if !FunctionTemplateInfo::is_template_for_map(
            expected_receiver_type.arrow().arrow().arrow(),
            HeapObject::map(HeapObjectRef::object(&raw const prototype).arrow_heap_object().arrow()),
        ) {
            return not_found;
        }
        check!(ObjectRef::is_js_object(&raw const prototype.base), c"prototype.IsJSObject()");
        HolderLookupResult::new(
            HolderLookup::HolderFound,
            OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ObjectRef::as_js_object(&raw const prototype.base)),
        )
    }
}

impl ScopeInfoRef {
    pub unsafe fn context_length(this: *const Self) -> i32 {
        ScopeInfo::context_length(Self::object(this).arrow().arrow())
    }

    pub unsafe fn context_header_length(this: *const Self) -> i32 {
        ScopeInfo::context_header_length(Self::object(this).arrow().arrow())
    }

    pub unsafe fn function_context_slot_index(this: *const Self) -> i32 {
        ScopeInfo::function_context_slot_index(Self::object(this).arrow().arrow())
    }

    pub unsafe fn context_local_maybe_assigned_flag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        ScopeInfo::context_local_maybe_assigned_flag(Self::object(this).arrow().arrow(), var)
    }

    pub unsafe fn context_local_mode(this: *const Self, var: i32) -> VariableMode {
        ScopeInfo::context_local_mode(Self::object(this).arrow().arrow(), var)
    }

    pub unsafe fn has_context_extension_slot(this: *const Self) -> bool {
        ScopeInfo::has_context_extension_slot(Self::object(this).arrow().arrow())
    }

    pub unsafe fn some_context_has_extension(this: *const Self) -> bool {
        ScopeInfo::some_context_has_extension(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_outer_scope_info(this: *const Self) -> bool {
        ScopeInfo::has_outer_scope_info(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_context(this: *const Self) -> bool { ScopeInfo::has_context(Self::object(this).arrow().arrow()) }

    pub unsafe fn has_context_cells(this: *const Self) -> bool {
        ScopeInfo::has_context_cells(Self::object(this).arrow().arrow())
    }

    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        ScopeInfo::class_scope_has_private_brand(Self::object(this).arrow().arrow())
    }

    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        ScopeInfo::sloppy_eval_can_extend_vars(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_allocated_receiver(this: *const Self) -> bool {
        ScopeInfo::has_allocated_receiver(Self::object(this).arrow().arrow())
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType {
        ScopeInfo::scope_type(Self::object(this).arrow().arrow())
    }

    pub unsafe fn function_kind(this: *const Self) -> FunctionKind {
        ScopeInfo::function_kind(Self::object(this).arrow().arrow())
    }

    pub unsafe fn receiver_context_slot_index(this: *const Self) -> i32 {
        ScopeInfo::receiver_context_slot_index(Self::object(this).arrow().arrow())
    }

    pub unsafe fn outer_scope_info(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        make_ref_assume_memory_fence::<Tagged<ScopeInfo>, Self, ScopeInfo>(
            broker,
            ScopeInfo::outer_scope_info_2(Self::object(this).arrow().arrow()),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        SharedFunctionInfo::builtin_id(Self::object(this).arrow().arrow())
    }

    pub unsafe fn get_bytecode_array(this: *const Self, broker: *mut JSHeapBroker) -> BytecodeArrayRef {
        check!(Self::has_bytecode_array(this), c"HasBytecodeArray()");
        let bytecode_array: Tagged<BytecodeArray> = if !JSHeapBroker::is_main_thread(broker) {
            SharedFunctionInfo::get_bytecode_array_local_isolate(
                Self::object(this).arrow().arrow(),
                JSHeapBroker::local_isolate(broker),
            )
        } else {
            SharedFunctionInfo::get_bytecode_array_isolate(
                Self::object(this).arrow().arrow(),
                JSHeapBroker::isolate(broker),
            )
        };
        make_ref_assume_memory_fence::<Tagged<BytecodeArray>, BytecodeArrayRef, BytecodeArray>(broker, bytecode_array)
    }

    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        SharedFunctionInfo::function_literal_id(Self::object(this).arrow().arrow(), RELAXED_LOAD)
            == FUNCTION_LITERAL_ID_TOP_LEVEL
    }

    pub unsafe fn has_builtin_id(this: *const Self) -> bool {
        SharedFunctionInfo::has_builtin_id(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_bytecode_array(this: *const Self) -> bool {
        SharedFunctionInfo::has_bytecode_array(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_user_java_script(this: *const Self) -> bool {
        SharedFunctionInfo::is_user_java_script(Self::object(this).arrow().arrow())
    }

    pub unsafe fn start_position(this: *const Self) -> i32 {
        SharedFunctionInfo::start_position(Self::object(this).arrow().arrow())
    }

    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        SharedFunctionInfo::construct_as_builtin(Self::object(this).arrow().arrow())
    }

    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        SharedFunctionInfo::function_map_index(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_duplicate_parameters(Self::object(this).arrow().arrow())
    }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_simple_parameters(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_compiled(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::object(this).arrow().arrow())
    }

    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        SharedFunctionInfo::kind(Self::object(this).arrow().arrow())
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        SharedFunctionInfo::language_mode(Self::object(this).arrow().arrow())
    }

    pub unsafe fn native(this: *const Self) -> bool { SharedFunctionInfo::native(Self::object(this).arrow().arrow()) }

    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        SharedFunctionInfo::requires_instance_members_initializer(Self::object(this).arrow().arrow())
    }

    pub unsafe fn is_eager_inlining_disabled(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if !(*V8_FLAGS.p()).allow_natives_syntax.to_bool() {
            return false;
        }
        ManualOptimizationTable::is_marked_for_disabled_eager_inlining(
            JSHeapBroker::local_isolate_or_isolate(broker),
            Self::object(this).deref(),
        )
    }

    pub unsafe fn has_break_info(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if JSHeapBroker::is_main_thread(broker) {
            SharedFunctionInfo::has_break_info(Self::object(this).arrow().arrow(), JSHeapBroker::isolate(broker))
        } else {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            rt::object!(
                mutex_guard = MutexGuardIfOffThread::construct(
                    LocalIsolate::shared_function_info_access(local_isolate),
                    local_isolate
                )
            );
            SharedFunctionInfo::has_break_info(
                Self::object(this).arrow().arrow(),
                LocalIsolate::get_main_thread_isolate_unsafe(local_isolate),
            )
        }
    }

    pub unsafe fn get_inlineability(
        this: *const Self,
        code_kind: CodeKind,
        broker: *mut JSHeapBroker,
    ) -> SharedFunctionInfoInlineability {
        if JSHeapBroker::is_main_thread(broker) {
            SharedFunctionInfo::get_inlineability_isolate(
                Self::object(this).arrow().arrow(),
                code_kind,
                JSHeapBroker::isolate(broker),
            )
        } else {
            SharedFunctionInfo::get_inlineability_local_isolate(
                Self::object(this).arrow().arrow(),
                code_kind,
                JSHeapBroker::local_isolate(broker),
            )
        }
    }
}

impl FeedbackCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        make_ref_assume_memory_fence_2::<TaggedUnion<UnionFeedbackVectorUndefined>, UnionFeedbackVectorUndefined>(
            broker,
            FeedbackCell::value_with_acquire_load_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
        )
    }
}

impl MapRef {
    pub unsafe fn get_strong_value(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalRef<ObjectRef> {
        check_lt!(
            descriptor_index.as_int(),
            Self::number_of_own_descriptors(this),
            c"descriptor_index.as_int() < NumberOfOwnDescriptors()"
        );
        DescriptorArrayRef::get_strong_value(&Self::instance_descriptors(this, broker), broker, descriptor_index)
    }

    /// Concerning the underlying instance_descriptors:
    pub unsafe fn instance_descriptors(this: *const Self, broker: *mut JSHeapBroker) -> DescriptorArrayRef {
        make_ref_assume_memory_fence::<Tagged<DescriptorArray>, DescriptorArrayRef, DescriptorArray>(
            broker,
            Map::instance_descriptors_with_acquire_load_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
        )
    }

    pub unsafe fn prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        make_ref_assume_memory_fence::<TaggedHeapObject, HeapObjectRef, HeapObject>(
            broker,
            cast::<TaggedJSPrototype, TaggedHeapObject, HeapObject, Union<JSReceiver, Null>>(Map::prototype(
                Self::object(this).arrow().arrow(),
            )),
        )
    }

    pub unsafe fn find_root_map(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        // TODO(solanes, v8:7790): Consider caching the result of the root map.
        make_ref_assume_memory_fence::<Tagged<Map>, Self, Map>(
            broker,
            Map::find_root_map(Self::object(this).arrow().arrow()),
        )
    }

    pub unsafe fn get_constructor(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        // Keep in sync with Map::get_constructor.
        let mut current = (*this).base;
        loop {
            // Follow any back pointers.
            let maybe_ctor = try_make_ref_object(
                broker,
                Map::constructor_or_back_pointer_with_relaxed_load_tag(
                    Self::object(&ObjectRef::as_map(&raw const current.base)).arrow().arrow(),
                    RELAXED_LOAD,
                ),
                FlagsFooEnum::new(),
            );
            if !maybe_ctor.has_value() {
                return OptionalRef::new();
            }
            current =
                ObjectRef::as_heap_object(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_ctor.arrow_object_ref()));
            if !ObjectRef::is_map(&raw const current.base) {
                break;
            }
        }
        if ObjectRef::is_tuple2(&raw const current.base) {
            // Get constructor from the {constructor, non-instance_prototype} tuple.
            return Tuple2Ref::value1(&ObjectRef::as_tuple2(&raw const current.base), broker);
        }
        OptionalRef::from_ref_heap_object_ref(current)
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<Tagged<NativeContext>, NativeContextRef, NativeContext>(
            broker,
            Map::native_context(Self::object(this).arrow().arrow()),
        )
    }

    pub unsafe fn belongs_to_same_native_context_as(
        this: *const Self,
        broker: *mut JSHeapBroker,
        context: ContextRef,
    ) -> bool {
        let this_meta_map = HeapObjectRef::map(this as *const HeapObjectRef, broker);
        let context_meta_map = HeapObjectRef::map(&HeapObjectRef::map(&raw const context.base, broker).base, broker);
        ObjectRef::equals(&raw const this_meta_map.base.base, context_meta_map.base.base)
    }

    pub unsafe fn get_back_pointer(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<HeapObjectRef> {
        // Keep in sync with Map::GetBackpointer.
        let maybe_bptr = try_make_ref_object(
            broker,
            Map::constructor_or_back_pointer_with_relaxed_load_tag(Self::object(this).arrow().arrow(), RELAXED_LOAD),
            FlagsFooEnum::new(),
        );
        if !maybe_bptr.has_value() {
            return OptionalRef::new();
        }
        if ObjectRef::is_map(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_bptr.arrow_object_ref())) {
            return OptionalRef::from_ref_map_ref(ObjectRef::as_map(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut maybe_bptr.arrow_object_ref(),
            )));
        }
        OptionalRef::from_ref_heap_object_ref(JSHeapBroker::undefined_value(broker))
    }
}

impl JSTypedArrayRef {
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Underlying field written 1. during initialization or 2. with release-store.
        JSTypedArray::is_on_heap_with_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD)
    }

    pub unsafe fn length(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        if MapRef::instance_type(&HeapObjectRef::map(&raw const (*this).base.base.base, broker))
            == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
        {
            return 0;
        }
        rt::div(Self::byte_length(this), elements_kind_to_byte_size(Self::elements_kind(this, broker)) as usize)
    }

    pub unsafe fn byte_length(this: *const Self) -> usize {
        if JSArrayBuffer::was_detached_with_acquire_load_tag(
            JSArrayBufferView::buffer(Self::object(this).arrow().arrow() as *const JSArrayBufferView).arrow(),
            ACQUIRE_LOAD,
        ) {
            return 0;
        }
        JSTypedArrayData::byte_length(ObjectData::as_js_typed_array(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )))
    }

    pub unsafe fn elements_kind(this: *const Self, broker: *mut JSHeapBroker) -> ElementsKind {
        // Immutable after initialization.
        MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker))
    }

    pub unsafe fn buffer(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        check!(!Self::is_on_heap(this), c"!is_on_heap()");
        // Immutable after initialization.
        make_ref::<TaggedHeapObject, HeapObjectRef, HeapObject>(
            broker,
            JSArrayBufferView::buffer(Self::object(this).arrow().arrow() as *const JSArrayBufferView).base,
        )
    }

    pub unsafe fn data_ptr(this: *const Self) -> *mut rt::c_void {
        check!(!Self::is_on_heap(this), c"!is_on_heap()");
        // Underlying field written 1. during initialization or 2. protected by the
        // is_on_heap release/acquire semantics (external_pointer store happens-before
        // base_pointer store, and this external_pointer load happens-after
        // base_pointer load).
        JSTypedArray::data_ptr(Self::object(this).arrow().arrow())
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn is_string_wrapper(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let elements_kind = MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker));
        matches!(elements_kind, ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
    }
}

impl MapRef {
    pub unsafe fn is_inobject_slack_tracking_in_progress(this: *const Self) -> bool {
        Self::construction_counter(this) != Map::NO_SLACK_TRACKING
    }

    pub unsafe fn constructor_function_index(this: *const Self) -> i32 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::get_constructor_function_index(Self::object(this).arrow().arrow());
        }
        MapData::get_constructor_function_index(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn is_stable(this: *const Self) -> bool {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::is_stable(Self::object(this).arrow().arrow());
        }
        !MapData::bit_field3(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base))).is_unstable()
    }

    pub unsafe fn can_be_deprecated(this: *const Self) -> bool {
        Map::can_be_deprecated(Self::object(this).arrow().arrow())
    }

    pub unsafe fn can_transition(this: *const Self) -> bool {
        let type_ = Self::instance_type(this);
        is_js_object(type_) && !is_maybe_read_only_js_object(type_)
    }

    pub unsafe fn get_in_object_properties_start_in_words(this: *const Self) -> u8 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::get_in_object_properties_start_in_words(Self::object(this).arrow().arrow());
        }
        MapData::get_in_object_properties_start_in_words(ObjectData::as_map(ObjectRef::data(
            &raw const (*this).base.base,
        )))
    }

    pub unsafe fn get_in_object_properties(this: *const Self) -> i32 {
        if (*(*this).base.base.data).should_access_heap() {
            return Map::get_in_object_properties(Self::object(this).arrow().arrow());
        }
        MapData::in_object_properties(ObjectData::as_map(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl StringRef {
    pub unsafe fn is_external_string(this: *const Self) -> bool {
        is_external_string_heap_object(Self::object(this).deref().base)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn c_functions_with_signatures(
        ret: *mut ZoneVector<CFunctionInfoWithDetails>,
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) {
        get_c_functions_with_signatures(
            ret,
            cast::<Tagged<FixedArray>, Tagged<FixedArray>, FixedArray, FixedArray>(
                FunctionTemplateInfo::get_c_function_overloads(Self::object(this).arrow().arrow()),
            ),
            JSHeapBroker::isolate(broker),
            JSHeapBroker::zone(broker),
        );
    }
}

impl StringRef {
    pub unsafe fn is_seq_string(this: *const Self) -> bool {
        is_seq_string_heap_object(Self::object(this).deref().base)
    }
}

impl ContextRef {
    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        // The scope_info is immutable after initialization.
        make_ref_assume_memory_fence::<Tagged<ScopeInfo>, ScopeInfoRef, ScopeInfo>(
            broker,
            Context::scope_info(Self::object(this).arrow().arrow()),
        )
    }
}

impl NativeContextRef {
    pub unsafe fn get_function_map_from_index(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> MapRef {
        check_lt!(
            index,
            Context::length(Self::object(this).arrow().arrow() as *const Context),
            c"index < object()->length()"
        );
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<TaggedObject, Tagged<Map>, Map, Object>(Context::get_no_cell_with_tag::<AcquireLoadTag>(
                Self::object(this).arrow().arrow() as *mut Context,
                index,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn get_initial_js_array_map(this: *const Self, broker: *mut JSHeapBroker, kind: ElementsKind) -> MapRef {
        match kind {
            ElementsKind::PACKED_SMI_ELEMENTS => Self::js_array_packed_smi_elements_map(this, broker),
            ElementsKind::HOLEY_SMI_ELEMENTS => Self::js_array_holey_smi_elements_map(this, broker),
            ElementsKind::PACKED_DOUBLE_ELEMENTS => Self::js_array_packed_double_elements_map(this, broker),
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => Self::js_array_holey_double_elements_map(this, broker),
            ElementsKind::PACKED_ELEMENTS => Self::js_array_packed_elements_map(this, broker),
            ElementsKind::HOLEY_ELEMENTS => Self::js_array_holey_elements_map(this, broker),
            _ => unreachable!(),
        }
    }

    pub unsafe fn array_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::array_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn async_function_object_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::async_function_object_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn bigint_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::bigint_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn block_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::block_context_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn boolean_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::boolean_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn bound_function_with_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::bound_function_with_constructor_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn bound_function_without_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::bound_function_without_constructor_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn catch_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::catch_context_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn eval_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::eval_context_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn fast_aliased_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::fast_aliased_arguments_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn function_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::function_context_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn function_prototype_apply(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::function_prototype_apply_with_tag(
                    Self::object(this).arrow().arrow() as *const Context,
                    ACQUIRE_LOAD,
                ),
            ),
        )
    }

    pub unsafe fn global_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalObjectRef {
        make_ref_assume_memory_fence::<Tagged<JSGlobalObject>, JSGlobalObjectRef, JSGlobalObject>(
            broker,
            cast::<Tagged<JSGlobalObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSGlobalObject>(
                NativeContext::global_object_with_acquire_load_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
            ),
        )
    }

    pub unsafe fn global_proxy_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalProxyRef {
        make_ref_assume_memory_fence::<Tagged<JSGlobalProxy>, JSGlobalProxyRef, JSGlobalProxy>(
            broker,
            cast::<Tagged<JSGlobalProxy>, Tagged<JSGlobalProxy>, JSGlobalProxy, JSGlobalProxy>(
                Context::global_proxy_object_with_tag(
                    Self::object(this).arrow().arrow() as *const Context,
                    ACQUIRE_LOAD,
                ),
            ),
        )
    }

    pub unsafe fn initial_array_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::initial_array_iterator_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn initial_array_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        make_ref_assume_memory_fence::<Tagged<JSObject>, JSObjectRef, JSObject>(
            broker,
            cast::<Tagged<JSObject>, Tagged<JSObject>, JSObject, JSObject>(Context::initial_array_prototype_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn initial_object_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        make_ref_assume_memory_fence::<Tagged<JSObject>, JSObjectRef, JSObject>(
            broker,
            cast::<Tagged<JSObject>, Tagged<JSObject>, JSObject, JSObject>(Context::initial_object_prototype_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn initial_string_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::initial_string_iterator_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn iterator_result_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::iterator_result_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_holey_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_holey_double_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_holey_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_holey_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_holey_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_holey_smi_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_packed_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_packed_double_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_packed_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_packed_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn js_array_packed_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::js_array_packed_smi_elements_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn map_key_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::map_key_iterator_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn map_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::map_key_value_iterator_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn map_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::map_value_iterator_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn meta_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::meta_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn number_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::number_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn object_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::object_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn promise_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::promise_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn promise_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        make_ref_assume_memory_fence::<Tagged<JSObject>, JSObjectRef, JSObject>(
            broker,
            cast::<Tagged<JSObject>, Tagged<JSObject>, JSObject, JSObject>(Context::promise_prototype(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn promise_then(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::promise_then_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn regexp_exec_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::regexp_exec_function_with_tag(
                    Self::object(this).arrow().arrow() as *const Context,
                    ACQUIRE_LOAD,
                ),
            ),
        )
    }

    pub unsafe fn regexp_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::regexp_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn script_context_table(this: *const Self, broker: *mut JSHeapBroker) -> ScriptContextTableRef {
        make_ref_assume_memory_fence::<Tagged<ScriptContextTable>, ScriptContextTableRef, ScriptContextTable>(
            broker,
            cast::<Tagged<ScriptContextTable>, Tagged<ScriptContextTable>, ScriptContextTable, ScriptContextTable>(
                Context::script_context_table_with_tag(
                    Self::object(this).arrow().arrow() as *const Context,
                    ACQUIRE_LOAD,
                ),
            ),
        )
    }

    pub unsafe fn set_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::set_key_value_iterator_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn set_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::set_value_iterator_map(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn sloppy_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::sloppy_arguments_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn slow_object_with_null_prototype_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::slow_object_with_null_prototype_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn strict_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::strict_arguments_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn string_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::string_function_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn symbol_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        make_ref_assume_memory_fence::<Tagged<JSFunction>, JSFunctionRef, JSFunction>(
            broker,
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::symbol_function(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn with_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(
            broker,
            cast::<Tagged<Map>, Tagged<Map>, Map, Map>(Context::with_context_map_with_tag(
                Self::object(this).arrow().arrow() as *const Context,
                ACQUIRE_LOAD,
            )),
        )
    }

    pub unsafe fn get_constructor_function(
        this: *const Self,
        broker: *mut JSHeapBroker,
        map: MapRef,
    ) -> OptionalRef<JSFunctionRef> {
        check!(MapRef::is_primitive_map(&raw const map), c"map.IsPrimitiveMap()");
        match MapRef::constructor_function_index(&raw const map) {
            Map::NO_CONSTRUCTOR_FUNCTION_INDEX => OptionalRef::<JSFunctionRef>::from_nullopt_t(NULLOPT),
            52 /* BIGINT_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(Self::bigint_function(this, broker)),
            53 /* BOOLEAN_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(Self::boolean_function(this, broker)),
            165 /* NUMBER_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(Self::number_function(this, broker)),
            224 /* STRING_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(Self::string_function(this, broker)),
            226 /* SYMBOL_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(Self::symbol_function(this, broker)),
            _ => unreachable!(),
        }
    }
}

impl ObjectRef {
    pub unsafe fn is_null(this: *const Self) -> bool { is_null_object(Self::object(this).deref_object()) }

    pub unsafe fn is_undefined(this: *const Self) -> bool { is_undefined_object(Self::object(this).deref_object()) }

    pub unsafe fn is_any_hole(this: *const Self) -> bool { is_any_hole(Self::object(this).deref_object()) }

    pub unsafe fn is_the_hole(this: *const Self) -> bool { is_the_hole_object(Self::object(this).deref_object()) }

    pub unsafe fn is_tdz_hole(this: *const Self) -> bool { is_tdz_hole_object(Self::object(this).deref_object()) }

    pub unsafe fn is_property_cell_hole(this: *const Self) -> bool {
        is_property_cell_hole_object(Self::object(this).deref_object())
    }

    pub unsafe fn is_hash_table_hole(this: *const Self) -> bool {
        is_hash_table_hole_object(Self::object(this).deref_object())
    }

    pub unsafe fn hole_type(this: *const Self) -> HoleType {
        if !is_any_hole(Self::object(this).deref_object()) {
            return HoleType::None;
        }
        if is_the_hole_object(Self::object(this).deref_object()) {
            return HoleType::TheHole;
        }
        if is_property_cell_hole_object(Self::object(this).deref_object()) {
            return HoleType::PropertyCellHole;
        }
        if is_hash_table_hole_object(Self::object(this).deref_object()) {
            return HoleType::HashTableHole;
        }
        if is_promise_hole_object(Self::object(this).deref_object()) {
            return HoleType::PromiseHole;
        }
        if is_tdz_hole_object(Self::object(this).deref_object()) {
            return HoleType::TdzHole;
        }
        if is_exception_hole_object(Self::object(this).deref_object()) {
            return HoleType::ExceptionHole;
        }
        if is_termination_exception_object(Self::object(this).deref_object()) {
            return HoleType::TerminationException;
        }
        if is_uninitialized_hole_object(Self::object(this).deref_object()) {
            return HoleType::UninitializedHole;
        }
        if is_arguments_marker_object(Self::object(this).deref_object()) {
            return HoleType::ArgumentsMarker;
        }
        if is_optimized_out_object(Self::object(this).deref_object()) {
            return HoleType::OptimizedOut;
        }
        if is_stale_register_object(Self::object(this).deref_object()) {
            return HoleType::StaleRegister;
        }
        if is_self_reference_marker_object(Self::object(this).deref_object()) {
            return HoleType::SelfReferenceMarker;
        }
        if is_basic_block_counters_marker_object(Self::object(this).deref_object()) {
            return HoleType::BasicBlockCountersMarker;
        }
        HoleType::None
    }

    pub unsafe fn is_null_or_undefined(this: *const Self) -> bool { Self::is_null(this) || Self::is_undefined(this) }

    pub unsafe fn is_undefined_context_cell(this: *const Self) -> bool {
        is_undefined_context_cell(Self::object(this).deref_object())
    }

    pub unsafe fn try_get_boolean_value(this: *const Self, broker: *mut JSHeapBroker) -> optional<bool> {
        if (*(*this).data).should_access_heap() {
            return optional::from_v(Object::boolean_value::<Isolate>(
                Self::object(this).deref_object(),
                JSHeapBroker::isolate(broker),
            ));
        }
        if Self::is_smi(this) {
            return optional::from_v(Self::as_smi(this) != 0);
        }
        HeapObjectData::try_get_boolean_value(ObjectData::as_heap_object(Self::data(this)), broker)
    }

    pub unsafe fn oddball_to_number(this: *const Self, broker: *mut JSHeapBroker) -> Maybe<f64> {
        let type_ = MapRef::oddball_type(&HeapObjectRef::map(&Self::as_heap_object(this), broker), broker);
        match type_ {
            OddballType::Boolean => {
                let true_ref = JSHeapBroker::true_value(broker).base;
                if Self::equals(this, true_ref) { just_move::<f64>(1.0) } else { just_move::<f64>(0.0) }
            }
            OddballType::Undefined => just_move::<f64>(f64::NAN),
            OddballType::Null => just_move::<f64>(0.0),
            _ => nothing_f64(),
        }
    }

    pub unsafe fn should_access_heap(this: *const Self) -> bool { (*Self::data(this)).should_access_heap() }

    pub unsafe fn is_read_only(this: *const Self) -> bool {
        matches!((*Self::data(this)).kind(), ObjectDataKind::UnserializedReadOnlyHeapObject)
    }
}

impl JSProxyRef {
    /// TODO(leszeks): Could/should these use the BIMODAL_ACCESSORS macro?
    pub unsafe fn get_target(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union::<Union<JSReceiver, Null>>(
            broker,
            JSProxy::target(Self::object(this).arrow().arrow()),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn get_handler(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union::<Union<JSReceiver, Null>>(
            broker,
            JSProxy::handler(Self::object(this).arrow().arrow()),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn is_revocable(this: *const Self) -> bool { JSProxy::is_revocable(Self::object(this).arrow().arrow()) }
}

impl JSObjectRef {
    /// Return the element at key {index} if {index} is known to be an own data
    /// property of the object that is non-writable and non-configurable. If
    /// {dependencies} is non-null, a dependency will be taken to protect
    /// against inconsistency due to weak memory concurrency.
    pub unsafe fn get_own_constant_element(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        let mut maybe_element = Self::get_own_constant_element_from_heap(
            this,
            broker,
            FixedArrayBaseRef::object(&raw const elements_ref).deref(),
            MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base, broker)),
            index,
        );
        if !maybe_element.base.base.base.base.base.has_value() {
            return OptionalRef::new();
        }
        let result = try_make_ref_object(
            broker,
            *optional::<TaggedObject>::value_mut(&raw mut maybe_element),
            FlagsFooEnum::new(),
        );
        if result.has_value() {
            CompilationDependencies::depend_on_own_constant_element(
                dependencies,
                *this,
                index,
                result.deref_object_ref(),
            );
        }
        result
    }

    /// The direct-read implementation of the above, extracted into a helper since
    /// it's also called from compilation-dependency validation. This helper is
    /// guaranteed to not create new Ref instances.
    pub unsafe fn get_own_constant_element_from_heap(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements: Tagged<FixedArrayBase>,
        elements_kind: ElementsKind,
        index: u32,
    ) -> optional<TaggedObject> {
        let holder = DirectHandle::<JSObject>::from_handle(Self::object(this));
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
            let array_length_obj = JSArray::length_with_relaxed_load_tag(
                cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(holder.deref()).arrow(),
                RELAXED_LOAD,
            )
            .base;
            if !is_smi_object(array_length_obj) {
                // Can't safely read into HeapNumber objects without atomic semantics
                // (relaxed would be sufficient due to the guarantees above).
                return optional::new();
            }
            let mut array_length: u32 = 0;
            if !Object::to_array_length(array_length_obj, &raw mut array_length) {
                return optional::new();
            }
            // See also ElementsAccessorBase::GetMaxIndex.
            if index >= array_length {
                return optional::new();
            }
        }
        let mut maybe_element = TaggedObject::new();
        let result = ConcurrentLookupIterator::try_get_own_constant_element(
            &raw mut maybe_element,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            holder.deref(),
            elements,
            elements_kind,
            index as usize,
        );
        if matches!(result, ConcurrentLookupIteratorResult::GaveUp) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 32>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, u32>(
                                                shl::<StdoutStream, 11>(
                                                    shl_js_object_ref(
                                                        shl::<StdoutStream, 36>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"JSObject::GetOwnConstantElement on \0"),
                                                        ),
                                                        *this,
                                                    ),
                                                    rt::literal(b" at index \0"),
                                                ),
                                                index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                2363,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return optional::new();
        } else if matches!(result, ConcurrentLookupIteratorResult::NotPresent) {
            return optional::new();
        }
        optional::from_v(maybe_element)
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
        this: *const Self,
        broker: *mut JSHeapBroker,
        field_representation: Representation,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        // Use get_own_fast_constant_double_property for doubles.
        let mut constant = get_own_fast_constant_data_property_from_heap(broker, *this, field_representation, index);
        if !constant.to_bool() {
            return OptionalRef::new();
        }
        let result = try_make_ref_handle_object(
            broker,
            JSHeapBroker::canonical_persistent_handle_object(
                broker,
                *optional::<TaggedObject>::value_mut(&raw mut constant),
            ),
            FlagsFooEnum::new(),
        );
        if !result.has_value() {
            return OptionalRef::new();
        }
        CompilationDependencies::depend_on_own_constant_data_property(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            result.deref_object_ref(),
        );
        result
    }

    /// Return the value of the double property identified by the field {index}
    /// if {index} is known to be an own data property of the object and the field
    /// is constant.
    /// If a property was successfully read, then the function will take a
    /// dependency to check the value of the property at code finalization time.
    pub unsafe fn get_own_fast_constant_double_property(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> optional<Float64> {
        let mut constant =
            get_own_fast_constant_data_property_from_heap(broker, *this, Representation::double(), index);
        if !constant.to_bool() {
            return optional::new();
        }
        let unboxed_value =
            Float64::from_bits(racy_read_heap_number_bits(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(*optional::<TaggedObject>::value_mut(
                    &raw mut constant,
                )),
            ));
        CompilationDependencies::depend_on_own_constant_double_property(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            unboxed_value,
        );
        optional::from_v(unboxed_value)
    }

    /// Return the value of the dictionary property at {index} in the dictionary
    /// if {index} is known to be an own data property of the object.
    pub unsafe fn get_own_dictionary_property(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: InternalIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        check!(index.is_found(), c"index.is_found()");
        let result = get_own_dictionary_property_from_heap(
            broker,
            DirectHandle::<JSObject>::from_handle(Self::object(this)),
            index,
        );
        if result.has_value() {
            CompilationDependencies::depend_on_own_constant_dictionary_property(
                dependencies,
                *this,
                index,
                result.deref_object_ref(),
            );
        }
        result
    }
}

impl JSArrayRef {
    /// The `length` property of boilerplate JSArray objects. Boilerplates are
    /// immutable after initialization. Must not be used for non-boilerplate
    /// JSArrays.
    pub unsafe fn get_boilerplate_length(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Safe to read concurrently because:
        // - boilerplates are immutable after initialization.
        // - boilerplates are published into the feedback vector.
        // These facts also mean we can expect a valid value.
        Self::length_unsafe(this, broker).value_object_ref()
    }

    /// The `JSArray::length` property; not safe to use in general, but can be
    /// used in some special cases that guarantee a valid `length` value despite
    /// concurrent reads. The result needs to be optional in case the
    /// return value was created too recently to pass the gc predicate.
    pub unsafe fn length_unsafe(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union_2::<Union<Smi, HeapNumber>>(
            broker,
            JSArray::length_with_relaxed_load_tag(Self::object(this).arrow().arrow(), RELAXED_LOAD),
            FlagsFooEnum::new(),
        )
    }

    /// Return the element at key {index} if the array has a copy-on-write elements
    /// storage and {index} is known to be an own data property.
    /// Note the value returned by this function is only valid if we ensure at
    /// runtime that the backing store has not changed.
    pub unsafe fn get_own_cow_element(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
    ) -> OptionalRef<ObjectRef> {
        // Note: we'd like to check `elements_ref == elements()` here, but due to
        // concurrency this may not hold. The code below must be able to deal with
        // concurrent `elements` modifications.

        // Due to concurrency, the kind read here may not be consistent with
        // `elements_ref`. The caller has to guarantee consistency at runtime by
        // other means (e.g. through a runtime equality check or a compilation
        // dependency).
        let elements_kind = MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker));
        // We only inspect fixed COW arrays, which may only occur for fast
        // smi/objects elements kinds.
        if !is_smi_or_object_elements_kind(elements_kind) {
            return OptionalRef::new();
        }
        if !MapRef::is_fixed_cow_array_map(&HeapObjectRef::map(&raw const elements_ref.base, broker), broker) {
            return OptionalRef::new();
        }
        // As the name says, the `length` read here is unsafe and may not match
        // `elements`. We rely on the invariant that any `length` change will
        // also result in an `elements` change to make this safe. The `elements`
        // consistency check in the caller thus also guards the value of `length`.
        let length_ref = Self::length_unsafe(this, broker);
        if !length_ref.has_value() {
            return OptionalRef::new();
        }
        // Likewise we only deal with smi lengths.
        if !ObjectRef::is_smi(ArrowOperatorHelper::<ObjectRef>::arrow(&mut length_ref.arrow_object_ref())) {
            return OptionalRef::new();
        }
        let mut result = ConcurrentLookupIterator::try_get_own_cow_element(
            JSHeapBroker::isolate(broker),
            FixedArrayRef::object(&ObjectRef::as_fixed_array(&raw const elements_ref.base.base)).deref(),
            elements_kind,
            ObjectRef::as_smi(ArrowOperatorHelper::<ObjectRef>::arrow(&mut length_ref.arrow_object_ref())),
            index as usize,
        );
        if !result.base.base.base.base.base.has_value() {
            return OptionalRef::new();
        }
        try_make_ref_object(broker, *optional::<TaggedObject>::value_mut(&raw mut result), FlagsFooEnum::new())
    }
}

impl SourceTextModuleRef {
    pub unsafe fn get_cell(this: *const Self, broker: *mut JSHeapBroker, cell_index: i32) -> OptionalRef<CellRef> {
        try_make_ref::<Cell, CellRef>(
            broker,
            SourceTextModule::get_cell(Self::object(this).arrow().arrow(), cell_index),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn import_meta(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_union::<Union<TheHole, JSObject>>(
            broker,
            SourceTextModule::import_meta(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
            FlagsFooEnum::new(),
        )
    }
}

impl Tuple2Ref {
    pub unsafe fn value1(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_object(
            broker,
            Tuple2::value1_with_relaxed_load_tag(Self::object(this).arrow().arrow(), RELAXED_LOAD),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn value2(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        try_make_ref_object(
            broker,
            Tuple2::value2_with_relaxed_load_tag(Self::object(this).arrow().arrow(), RELAXED_LOAD),
            FlagsFooEnum::new(),
        )
    }
}

impl HeapObjectRef {
    /// Only for use in special situations where we need to read the object's
    /// current map (instead of returning the cached map). Use with care.
    pub unsafe fn map_direct_read(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<MapRef> {
        try_make_ref::<Map, MapRef>(
            broker,
            HeapObject::map_with_tag(Self::object(this).arrow_heap_object().arrow(), ACQUIRE_LOAD),
            FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE),
        )
    }
}

pub unsafe fn get_oddball_type(isolate: *mut Isolate, map: Tagged<Map>) -> OddballType {
    if Map::instance_type(map.arrow()) != instance_types::ODDBALL_TYPE {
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
    pub unsafe fn get_heap_object_type(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectType {
        if (*(*this).base.data).should_access_heap() {
            let map = HeapObject::map(
                cast::<Handle<HeapObject>, Handle<HeapObject>, HeapObject, HeapObject>(Self::object(this))
                    .arrow_heap_object()
                    .arrow(),
            );
            let mut flags = FlagsBytecodeGraphBuilderFlag::with_mask(0);
            if Map::is_undetectable(map.arrow()) {
                FlagsBytecodeGraphBuilderFlag::bitor_assign(&raw mut flags, HeapObjectType::UNDETECTABLE);
            }
            if Map::is_callable(map.arrow()) {
                FlagsBytecodeGraphBuilderFlag::bitor_assign(&raw mut flags, HeapObjectType::CALLABLE);
            }
            return HeapObjectType::new(
                Map::instance_type(map.arrow()),
                Map::elements_kind(map.arrow()),
                flags,
                get_oddball_type(JSHeapBroker::isolate(broker), map),
                ObjectRef::hole_type(this as *const ObjectRef),
            );
        }
        let mut flags = FlagsBytecodeGraphBuilderFlag::with_mask(0);
        if MapRef::is_undetectable(&Self::map(this, broker)) {
            FlagsBytecodeGraphBuilderFlag::bitor_assign(&raw mut flags, HeapObjectType::UNDETECTABLE);
        }
        if MapRef::is_callable(&Self::map(this, broker)) {
            FlagsBytecodeGraphBuilderFlag::bitor_assign(&raw mut flags, HeapObjectType::CALLABLE);
        }
        HeapObjectType::new(
            MapRef::instance_type(&Self::map(this, broker)),
            MapRef::elements_kind(&Self::map(this, broker)),
            flags,
            MapRef::oddball_type(&Self::map(this, broker), broker),
            ObjectRef::hole_type(this as *const ObjectRef),
        )
    }
}

impl AllocationSiteRef {
    pub unsafe fn boilerplate(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<JSObjectRef> {
        if !Self::points_to_literal(this) {
            return OptionalRef::new();
        }
        try_make_ref::<JSObject, JSObjectRef>(
            broker,
            AllocationSite::boilerplate_with_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
            FlagsFooEnum::new(),
        )
    }
}

impl JSObjectRef {
    /// When concurrent inlining is enabled, reads the elements through a direct
    /// relaxed read. This is to ease the transition to unserialized (or
    /// background-serialized) elements.
    pub unsafe fn elements(
        this: *const Self,
        broker: *mut JSHeapBroker,
        tag: RelaxedLoadTag,
    ) -> OptionalRef<FixedArrayBaseRef> {
        try_make_ref::<FixedArrayBase, FixedArrayBaseRef>(
            broker,
            JSObject::elements_with_relaxed_load_tag(Self::object(this).arrow().arrow(), tag),
            FlagsFooEnum::new(),
        )
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn length(this: *const Self) -> u32 {
        if (*(*this).base.base.data).should_access_heap() {
            return *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                Self::object(this).arrow().arrow(),
            ));
        }
        FixedArrayBaseData::length(ObjectData::as_fixed_array_base(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl DescriptorArrayRef {
    pub unsafe fn get_property_details(this: *const Self, descriptor_index: InternalIndex) -> PropertyDetails {
        DescriptorArray::get_details(Self::object(this).arrow().arrow(), descriptor_index)
    }

    pub unsafe fn get_property_key(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> NameRef {
        // A property key that has been written to a descriptor array must be being
        // read because it was observed in a map, which means this write must have
        // been published.
        let result = make_ref_assume_memory_fence::<Tagged<Name>, NameRef, Name>(
            broker,
            DescriptorArray::get_key(Self::object(this).arrow().arrow(), descriptor_index),
        );
        check!(NameRef::is_unique_name(&raw const result), c"result.IsUniqueName()");
        result
    }

    pub unsafe fn get_strong_value(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalRef<ObjectRef> {
        let mut heap_object = TaggedHeapObject::new();
        if !DescriptorArray::get_value(Self::object(this).arrow().arrow(), descriptor_index).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>(&raw mut heap_object) {
            return OptionalRef::new();
        }
        // Since the descriptors in the descriptor array can be changed in-place
        // via DescriptorArray::replace, we might get a value that we haven't seen
        // before.
        OptionalRef::from_ref::<HeapObjectRef>(try_make_ref_heap_object(broker, heap_object, FlagsFooEnum::new()))
    }
}

impl FeedbackCellRef {
    /// Convenience wrappers around {value()}:
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<FeedbackVectorRef> {
        let contents = Self::value(this, broker);
        if !ObjectRef::is_feedback_vector(&raw const contents) {
            return OptionalRef::new();
        }
        OptionalRef::<FeedbackVectorRef>::from_ref_feedback_vector_ref(ObjectRef::as_feedback_vector(
            &raw const contents,
        ))
    }

    pub unsafe fn shared_function_info(
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) -> OptionalRef<SharedFunctionInfoRef> {
        let vector = Self::feedback_vector(this, broker);
        if !vector.has_value() {
            return OptionalRef::new();
        }
        OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
            FeedbackVectorRef::shared_function_info(
                ArrowOperatorHelper::<FeedbackVectorRef>::arrow(&mut vector.arrow()),
                broker,
            ),
        )
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        FeedbackCell::dispatch_handle(Self::object(this).arrow().arrow())
    }
}

impl FeedbackVectorRef {
    pub unsafe fn shared_function_info(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        // Immutable after initialization.
        make_ref_assume_memory_fence::<Tagged<SharedFunctionInfo>, SharedFunctionInfoRef, SharedFunctionInfo>(
            broker,
            FeedbackVector::shared_function_info(Self::object(this).arrow().arrow()),
        )
    }
}

impl NameRef {
    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other cases.
    pub unsafe fn unpack_if_thin(this: *mut Self, broker: *mut JSHeapBroker) -> Self {
        if ObjectRef::is_string(&raw const (*this).base.base) {
            return StringRef::unpack_if_thin(&mut ObjectRef::as_string(&raw const (*this).base.base), broker).base;
        }
        *this
    }

    pub unsafe fn is_unique_name(this: *const Self) -> bool {
        // Must match Name::is_unique_name.
        ObjectRef::is_internalized_string(&raw const (*this).base.base)
            || ObjectRef::is_symbol(&raw const (*this).base.base)
    }
}

impl ObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<Object> { (*(*this).data).object() }
}

impl AccessorInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<AccessorInfo> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl AllocationSiteRef {
    pub unsafe fn object(this: *const Self) -> Handle<AllocationSite> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<ArrayBoilerplateDescription> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl BigIntRef {
    pub unsafe fn object(this: *const Self) -> Handle<BigInt> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<BytecodeArray> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl CellRef {
    pub unsafe fn object(this: *const Self) -> Handle<Cell> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl CodeRef {
    pub unsafe fn object(this: *const Self) -> Handle<Code> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ContextCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<ContextCell> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ContextRef {
    pub unsafe fn object(this: *const Self) -> Handle<Context> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl DataHandlerRef {
    pub unsafe fn object(this: *const Self) -> Handle<DataHandler> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl DescriptorArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<DescriptorArray> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl FeedbackCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<FeedbackCell> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl FeedbackVectorRef {
    pub unsafe fn object(this: *const Self) -> Handle<FeedbackVector> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedArrayBase> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl FixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedArray> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl FixedDoubleArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedDoubleArray> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<FunctionTemplateInfo> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl HeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle<HeapNumber> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl HeapObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<HeapObject> {
        Handle::with_location((*(*this).base.data).object().base.address() as *mut usize)
    }
}

impl InternalizedStringRef {
    pub unsafe fn object(this: *const Self) -> Handle<InternalizedString> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSArray> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSBoundFunction> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSDataViewRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSDataView> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunction> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSFunctionWithPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunctionWithPrototype> {
        Handle::with_location((*(*this).base.base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSFunctionWithoutPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunctionWithoutPrototype> {
        Handle::with_location((*(*this).base.base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSGlobalObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSGlobalObject> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSGlobalProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSGlobalProxy> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSObject> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSPrimitiveWrapper> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSProxy> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl JSReceiverRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSReceiver> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl JSTypedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSTypedArray> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl MapRef {
    pub unsafe fn object(this: *const Self) -> Handle<Map> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl NameRef {
    pub unsafe fn object(this: *const Self) -> Handle<Name> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl NativeContextRef {
    pub unsafe fn object(this: *const Self) -> Handle<NativeContext> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<ObjectBoilerplateDescription> {
        Handle::with_location((*(*this).base.base.base.base.data).object().base.address() as *mut usize)
    }
}

impl PropertyCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<PropertyCell> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<RegExpBoilerplateDescription> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ScopeInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<ScopeInfo> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ScriptContextTableRef {
    pub unsafe fn object(this: *const Self) -> Handle<ScriptContextTable> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<SharedFunctionInfo> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl SourceTextModuleRef {
    pub unsafe fn object(this: *const Self) -> Handle<SourceTextModule> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl StringRef {
    pub unsafe fn object(this: *const Self) -> Handle<String> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl SymbolRef {
    pub unsafe fn object(this: *const Self) -> Handle<Symbol> {
        Handle::with_location((*(*this).base.base.base.data).object().base.address() as *mut usize)
    }
}

impl TemplateObjectDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<TemplateObjectDescription> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl Tuple2Ref {
    pub unsafe fn object(this: *const Self) -> Handle<Tuple2> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl UninitializedHeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle<UninitializedHeapNumber> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<WeakHomomorphicFixedArray> {
        Handle::with_location((*(*this).base.base.data).object().base.address() as *mut usize)
    }
}

impl ObjectRef {
    pub unsafe fn data(this: *const Self) -> *mut ObjectData { (*this).data }
}

impl JSFunctionRef {
    pub unsafe fn has_initial_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return JSFunction::has_initial_map(Self::object(this).arrow().arrow());
        }
        let result = JSFunctionData::has_initial_map(ObjectData::as_js_function(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == true {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *this,
                ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::HAS_INITIAL_MAP,
            );
        }
        result
    }

    pub unsafe fn has_instance_prototype(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return JSFunction::has_instance_prototype(Self::object(this).arrow().arrow());
        }
        let result = JSFunctionData::has_instance_prototype(ObjectData::as_js_function(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == true {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *this,
                ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::HAS_INSTANCE_PROTOTYPE,
            );
        }
        result
    }

    pub unsafe fn prototype_requires_runtime_lookup(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return JSFunction::prototype_requires_runtime_lookup(Self::object(this).arrow().arrow());
        }
        let result = JSFunctionData::prototype_requires_runtime_lookup(ObjectData::as_js_function(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == false {
            record_consistent_js_function_view_dependency_if_needed(
                broker,
                *this,
                ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::PROTOTYPE_REQUIRES_RUNTIME_LOOKUP,
            );
        }
        result
    }

    pub unsafe fn initial_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return make_ref::<Tagged<Map>, MapRef, Map>(
                broker,
                cast::<Tagged<Map>, Tagged<Map>, Map, Map>(JSFunction::initial_map(Self::object(this).arrow().arrow())),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *this,
            ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::INITIAL_MAP,
        );
        {
            rt::local!(
                v = MapRef::construct(
                    JSFunctionData::initial_map(ObjectData::as_js_function(ObjectRef::data(
                        &raw const (*this).base.base.base.base
                    ))) as *mut ObjectData,
                    true
                )
            );
            *v
        }
    }

    pub unsafe fn instance_prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return make_ref::<TaggedHeapObject, HeapObjectRef, HeapObject>(
                broker,
                cast::<Tagged<JSReceiver>, TaggedHeapObject, HeapObject, JSReceiver>(JSFunction::instance_prototype(
                    Self::object(this).arrow().arrow(),
                )),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *this,
            ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::INSTANCE_PROTOTYPE,
        );
        {
            rt::local!(
                v = HeapObjectRef::construct(
                    JSFunctionData::instance_prototype(ObjectData::as_js_function(ObjectRef::data(
                        &raw const (*this).base.base.base.base
                    ))),
                    true
                )
            );
            *v
        }
    }

    pub unsafe fn raw_feedback_cell(this: *const Self, broker: *mut JSHeapBroker) -> FeedbackCellRef {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return make_ref::<Tagged<FeedbackCell>, FeedbackCellRef, FeedbackCell>(
                broker,
                cast::<Tagged<FeedbackCell>, Tagged<FeedbackCell>, FeedbackCell, FeedbackCell>(
                    JSFunction::raw_feedback_cell(Self::object(this).arrow().arrow()),
                ),
            );
        }
        record_consistent_js_function_view_dependency_if_needed(
            broker,
            *this,
            ObjectData::as_js_function(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::FEEDBACK_CELL,
        );
        {
            rt::local!(
                v = FeedbackCellRef::construct(
                    JSFunctionData::raw_feedback_cell(ObjectData::as_js_function(ObjectRef::data(
                        &raw const (*this).base.base.base.base
                    ))),
                    true
                )
            );
            *v
        }
    }

    pub unsafe fn context(this: *const Self, broker: *mut JSHeapBroker) -> ContextRef {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return make_ref::<Tagged<Context>, ContextRef, Context>(
                broker,
                cast::<Tagged<Context>, Tagged<Context>, Context, Context>(JSFunction::context(
                    Self::object(this).arrow().arrow(),
                )),
            );
        }
        {
            rt::local!(
                v = ContextRef::construct(
                    JSFunctionData::context(ObjectData::as_js_function(ObjectRef::data(
                        &raw const (*this).base.base.base.base
                    ))),
                    true
                )
            );
            *v
        }
    }

    pub unsafe fn shared(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        if (*(*this).base.base.base.base.data).should_access_heap() {
            return make_ref::<Tagged<SharedFunctionInfo>, SharedFunctionInfoRef, SharedFunctionInfo>(
                broker,
                cast::<Tagged<SharedFunctionInfo>, Tagged<SharedFunctionInfo>, SharedFunctionInfo, SharedFunctionInfo>(
                    JSFunction::shared(Self::object(this).arrow().arrow()),
                ),
            );
        }
        {
            rt::local!(
                v = SharedFunctionInfoRef::construct(
                    JSFunctionData::shared(ObjectData::as_js_function(ObjectRef::data(
                        &raw const (*this).base.base.base.base
                    ))),
                    true
                )
            );
            *v
        }
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSFunction::dispatch_handle(Self::object(this).arrow().arrow())
    }

    pub unsafe fn code(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<CodeRef> {
        try_make_ref::<Code, CodeRef>(
            broker,
            JSFunction::code(
                Self::object(this).arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(JSHeapBroker::isolate(broker)),
            ),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        make_ref_assume_memory_fence::<Tagged<NativeContext>, NativeContextRef, NativeContext>(
            broker,
            Context::native_context(ContextRef::object(&Self::context(this, broker)).arrow().arrow()),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn function_template_info(
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) -> OptionalRef<FunctionTemplateInfoRef> {
        if !SharedFunctionInfo::is_api_function(Self::object(this).arrow().arrow()) {
            return OptionalRef::new();
        }
        try_make_ref::<FunctionTemplateInfo, FunctionTemplateInfoRef>(
            broker,
            SharedFunctionInfo::api_func_data(Self::object(this).arrow().arrow()),
            FlagsFooEnum::new(),
        )
    }

    pub unsafe fn context_header_size(this: *const Self) -> i32 {
        ScopeInfo::context_header_length(SharedFunctionInfo::scope_info(Self::object(this).arrow().arrow()).arrow())
    }

    pub unsafe fn context_parameters_start(this: *const Self) -> i32 {
        ScopeInfo::parameters_start_index(SharedFunctionInfo::scope_info(Self::object(this).arrow().arrow()).arrow())
    }

    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        make_ref_assume_memory_fence::<Tagged<ScopeInfo>, ScopeInfoRef, ScopeInfo>(
            broker,
            SharedFunctionInfo::scope_info_with_tag(Self::object(this).arrow().arrow(), ACQUIRE_LOAD),
        )
    }

    /// TODO(370343328): The compiler should not rely on the parameter count
    /// stored on the SFI but instead use the parameter count from the
    /// BytecodeArray or JSDispatchTable. Once remaining uses of the field are
    /// gone, these accessors should probably be removed.
    pub unsafe fn internal_formal_parameter_count_with_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_with_receiver(Self::object(this).arrow().arrow()) as i32
    }

    pub unsafe fn internal_formal_parameter_count_without_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_without_receiver(Self::object(this).arrow().arrow()) as i32
    }
}

impl JSObjectRef {
    pub unsafe fn get_object_create_map(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<MapRef> {
        let map_ref = HeapObjectRef::map(&raw const (*this).base.base, broker);
        // Note: implemented as an acquire-load.
        if !MapRef::is_prototype_map(&raw const map_ref) {
            return OptionalRef::new();
        }
        let native_context = JSHeapBroker::target_native_context(broker);
        if !MapRef::belongs_to_same_native_context_as(&raw const map_ref, broker, native_context.base) {
            return OptionalRef::new();
        }
        let maybe_proto_info =
            DirectHandle::<Object>::from_handle_smi_union_4(JSHeapBroker::canonical_persistent_handle_union_2::<
                UnionPrototypeInfoSmi,
            >(
                broker,
                Map::prototype_info_with_acquire_load_tag(
                    MapRef::object(&raw const map_ref).arrow().arrow(),
                    ACQUIRE_LOAD,
                ),
            ));
        if !is_prototype_info(maybe_proto_info.deref_object()) {
            return OptionalRef::new();
        }
        let maybe_object_create_map = PrototypeInfo::object_create_map_acquire_load_tag(
            cast::<DirectHandle<Object>, DirectHandle<PrototypeInfo>, PrototypeInfo, Object>(maybe_proto_info)
                .arrow()
                .arrow()
                .arrow(),
            ACQUIRE_LOAD,
        );
        if !maybe_object_create_map.base.is_weak() {
            return OptionalRef::new();
        }
        rt::local!(
            object_create_map = MapRef::construct(
                JSHeapBroker::get_or_create_data::<TaggedHeapObject, HeapObject>(
                    broker,
                    maybe_object_create_map.base.get_heap_object_assume_weak(),
                    FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE)
                ),
                true
            )
        );
        // A JSGlobalProxy might have navigated concurrently on the main thread and
        // populated PrototypeInfo with a map from a different native context.
        if !MapRef::belongs_to_same_native_context_as(object_create_map, broker, native_context.base) {
            return OptionalRef::new();
        }
        if MapRef::is_js_global_proxy_map(&raw const map_ref) {
            // Subscribe to map changes on the global proxy so that if it detaches or
            // navigates to another context, the optimized code is deoptimized and stops
            // using the pre-navigation object_create_map.
            if !MapRef::is_stable(&raw const map_ref) {
                return OptionalRef::new();
            }
            CompilationDependencies::depend_on_stable_map(JSHeapBroker::dependencies(broker), map_ref);
        }
        OptionalRef::from_ref_map_ref(*object_create_map)
    }

    /// Check if this object is its creation context's %ArrayPrototype% or
    /// %ObjectPrototype%.
    pub unsafe fn is_array_or_object_prototype(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let map = HeapObjectRef::map(&raw const (*this).base.base, broker);
        if MapRef::instance_type(&raw const map) == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        // Keep in sync with Isolate::is_in_creation_context:
        let metamap = HeapObjectRef::map(&raw const map.base, broker);
        // Filter out native-context independent objects.
        if MapRef::object(&raw const metamap).deref().base.base.eq(get_read_only_roots().meta_map().base.base.base) {
            return false;
        }
        let native_context = OptionalRef::<NativeContextRef>::from_ref_native_context_ref(MapRef::native_context(
            &raw const metamap,
            broker,
        ));
        if !native_context.has_value() {
            return false;
        }
        ObjectRef::equals(
            &NativeContextRef::initial_array_prototype(
                ArrowOperatorHelper::<NativeContextRef>::arrow(&mut native_context.arrow()),
                broker,
            )
            .base
            .base
            .base,
            (*this).base.base.base,
        )
    }
}

impl PropertyCellRef {
    pub unsafe fn cache(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.data).should_access_heap() {
            return true;
        }
        check!(
            matches!(JSHeapBroker::mode(broker), BrokerMode::Serializing)
                || matches!(JSHeapBroker::mode(broker), BrokerMode::Serialized),
            c"broker->mode() == JSHeapBroker::kSerializing || broker->mode() == JSHeapBroker::kSerialized"
        );
        PropertyCellData::cache(ObjectData::as_property_cell(ObjectRef::data(&raw const (*this).base.base)), broker)
    }
}

impl NativeContextRef {
    pub unsafe fn global_is_detached(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let proxy_proto = MapRef::prototype(
            &HeapObjectRef::map(&Self::global_proxy_object(this, broker).base.base.base, broker),
            broker,
        )
        .base;
        !ObjectRef::equals(&raw const proxy_proto, Self::global_object(this, broker).base.base.base.base)
    }
}

impl JSGlobalObjectRef {
    /// Can be called even when there is no property cell for the given name.
    pub unsafe fn get_property_cell(
        this: *const Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        access_mode: AccessMode,
    ) -> OptionalRef<PropertyCellRef> {
        let mut maybe_cell = ConcurrentLookupIterator::try_get_property_cell(
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate_or_isolate(broker),
            DirectHandle::<JSGlobalObject>::from_handle(Self::object(&NativeContextRef::global_object(
                &JSHeapBroker::target_native_context(broker),
                broker,
            ))),
            DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
            if matches!(access_mode, AccessMode::Load) { SearchCachedProperty::Yes } else { SearchCachedProperty::No },
        );
        if !maybe_cell.base.base.base.base.base.has_value() {
            return OptionalRef::new();
        }
        try_make_ref::<PropertyCell, PropertyCellRef>(
            broker,
            *optional::<Tagged<PropertyCell>>::deref_mut(&raw mut maybe_cell),
            FlagsFooEnum::new(),
        )
    }
}

pub unsafe fn print_object_ref(os: *mut basic_ostream, ref_: ObjectRef) -> *mut basic_ostream {
    if !(*V8_FLAGS.p()).concurrent_recompilation.to_bool() {
        // We cannot be in a background thread so it's safe to read the heap.
        print_str(
            print_object(
                print_str(
                    basic_ostream::shl_void(os, ObjectRef::data(&raw const ref_) as *const rt::c_void),
                    c" {".as_ptr(),
                ),
                ObjectRef::object(&raw const ref_),
            ),
            c"}".as_ptr(),
        )
    } else if (*ref_.data).should_access_heap() {
        print_str(
            print_object(
                print_str(
                    basic_ostream::shl_void(os, ObjectRef::data(&raw const ref_) as *const rt::c_void),
                    c" {".as_ptr(),
                ),
                ObjectRef::object(&raw const ref_),
            ),
            c"}".as_ptr(),
        )
    } else {
        basic_ostream::shl_void(os, ObjectRef::data(&raw const ref_) as *const rt::c_void)
    }
}

impl CodeRef {
    pub unsafe fn get_inlined_bytecode_size(this: *const Self) -> u32 {
        let code = Self::object(this).deref();
        let value = Code::inlined_bytecode_size(code.arrow());
        if value != 0 && Code::marked_for_deoptimization(code.arrow()) {
            // Don't report inlined bytecode size if the code object was already
            // deoptimized.
            return 0;
        }
        value
    }
}

impl DataHandlerRef {
    pub unsafe fn data_field_count(this: *const Self) -> i32 {
        DataHandler::data_field_count(Self::object(this).arrow().arrow())
    }

    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalRef<ObjectRef> {
        let array_index = index.wrapping_sub(1);
        let data_val = <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (DataHandler::data(Self::object(this).arrow().arrow()) as *mut TaggedMember<UnionHeapObject>)
                .offset(array_index as isize),
        );
        if data_val.base.is_smi() {
            return OptionalRef::<ObjectRef>::from_ref_object_ref(make_ref_assume_memory_fence_2::<TaggedSmi, Smi>(
                broker,
                cast::<TaggedMaybeObject, TaggedSmi, Smi, UnionHeapObject>(data_val),
            ));
        }
        let mut heap_object = TaggedHeapObject::new();
        if data_val.base.get_heap_object_with_result(&raw mut heap_object) {
            return try_make_ref_object(
                broker,
                TaggedObject::from_tagged_impl(heap_object.base),
                FlagsFooEnum::from_flag(ASSUME_MEMORY_FENCE),
            );
        }
        OptionalRef::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn is_fast_proxy_handler(this: *const Self) -> bool {
        let smi_handler = DataHandler::smi_handler(Self::object(this).arrow().arrow());
        if !smi_handler.base.base.is_smi() {
            return false;
        }
        if !matches!(
            BitFieldLoadHandlerKind::decode_load_handler_kind(
                cast::<TaggedSmiUnionCode, TaggedSmi, Smi, Union<Smi, Code>>(smi_handler).value() as u32
            ),
            LoadHandlerKind::Proxy
        ) {
            return false;
        }
        Self::data_field_count(this) == LoadHandler::PROXY_DATA_FIELD_COUNT
    }
}
