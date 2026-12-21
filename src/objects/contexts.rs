// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/contexts-inl.h, src/objects/contexts.cc, src/objects/contexts.h

use crate::instance_types;
use crate::imports::stdout;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals};
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicContextCellState, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl,
};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, CPP_HEAP_POINTER_SLOT_SIZE, InitializationFlag,
    LanguageMode, MaybeAssignedFlag, MinimumCapacity, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag,
    RelaxedStoreTag, ReleaseStoreTag, TAGGED_SIZE, VariableMode, is_immutable_lexical_or_private_variable_mode,
    is_sloppy,
};
use crate::src::copies::lib::math::signbit_f64;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_5};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle, is_direct_handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    CastTraitsImpl, CastTraitsSmi, cast, is, is_heap_object, is_union_tagged, unchecked_cast,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{ElementsKind, is_fast_elements_kind};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::function_kind::{
    FunctionKind, is_async_function, is_class_constructor, is_function_without_prototype, is_generator_function,
    is_module_with_top_level_await,
};
use crate::src::objects::hash_table::{EphemeronHashTable, HashTable, NameToIndexHashTable, NameToIndexShape};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraitsHeapNumber, HeapObject, eq, is_context, is_ephemeron_hash_table, is_heap_number,
    is_js_context_extension_object_heap_object, is_js_receiver, is_native_context_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsContextCell, CastTraitsNativeContext, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_tdz_hole_object, is_the_hole_tagged, is_undefined, is_undefined_context_cell, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_details::{ABSENT, NONE, PropertyAttributes, READ_ONLY};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult, ne};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::templates::ObjectTemplateInfo;
use crate::src::objects::union::{JSAny, Union};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::cppheap_pointer_tag::MICROTASK_QUEUE_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::utils::printf;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_serializable_variable_mode, src::objects::instance_type::is_js_typed_array_map_,
    src::objects::oddball_predicates::is_the_hole_object,
};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextLookupFlags {
    FOLLOW_CONTEXT_CHAIN = 1 << 0,
    FOLLOW_PROTOTYPE_CHAIN = 1 << 1,
    DONT_FOLLOW_CHAINS = 0,
    FOLLOW_CHAINS = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub base: HeapObject,
    pub length: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(Context, base: HeapObject);

/// TODO(ishell): eventually migrate to the offset based access instead of
/// index-based.
/// The default context slot layout; indices are FixedArray slot indices.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextField {
    /// TODO(shell): use offset-based approach for accessing common values.
    /// These slots are in all contexts.
    SCOPE_INFO_INDEX,
    PREVIOUS_INDEX,
    /// This slot only exists if ScopeInfo::has_context_extension_slot returns true.
    EXTENSION_INDEX,
    // These slots are only in native contexts.
    GLOBAL_PROXY_INDEX,
    // These slots are only in native contexts.
    EMBEDDER_DATA_INDEX,
    // These slots are only in native contexts.
    CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX,
    // These slots are only in native contexts.
    GENERATOR_NEXT_INTERNAL,
    // These slots are only in native contexts.
    ASYNC_MODULE_EVALUATE_INTERNAL,
    // These slots are only in native contexts.
    REFLECT_APPLY_INDEX,
    // These slots are only in native contexts.
    REFLECT_CONSTRUCT_INDEX,
    // These slots are only in native contexts.
    PERFORM_PROMISE_THEN_INDEX,
    // These slots are only in native contexts.
    PROMISE_THEN_INDEX,
    // These slots are only in native contexts.
    PROMISE_RESOLVE_INDEX,
    // These slots are only in native contexts.
    FUNCTION_PROTOTYPE_APPLY_INDEX,
    // These slots are only in native contexts.
    UINT8_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    INT8_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    UINT16_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    INT16_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    UINT32_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    INT32_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    BIGUINT64_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    BIGINT64_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    UINT8_CLAMPED_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    FLOAT32_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    FLOAT64_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    FLOAT16_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_UINT8_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_INT8_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_UINT16_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_INT16_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_UINT32_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_INT32_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX,
    // These slots are only in native contexts.
    ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX,
    // These slots are only in native contexts.
    ALLOW_CODE_GEN_FROM_STRINGS_INDEX,
    // These slots are only in native contexts.
    ARRAY_BUFFER_FUN_INDEX,
    // These slots are only in native contexts.
    ARRAY_BUFFER_MAP_INDEX,
    // These slots are only in native contexts.
    ARRAY_BUFFER_NOINIT_FUN_INDEX,
    // These slots are only in native contexts.
    ARRAY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    ARRAY_JOIN_STACK_INDEX,
    // These slots are only in native contexts.
    ARRAY_FROM_ASYNC_INDEX,
    // These slots are only in native contexts.
    ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_FUNCTION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    ASYNC_FUNCTION_OBJECT_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    BIGINT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    BOOLEAN_FUNCTION_INDEX,
    // These slots are only in native contexts.
    BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX,
    // These slots are only in native contexts.
    BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX,
    // These slots are only in native contexts.
    CALL_AS_CONSTRUCTOR_DELEGATE_INDEX,
    // These slots are only in native contexts.
    CALL_AS_FUNCTION_DELEGATE_INDEX,
    // These slots are only in native contexts.
    CALLSITE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    CONTEXT_EXTENSION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    DATA_PROPERTY_DESCRIPTOR_MAP_INDEX,
    // These slots are only in native contexts.
    DATA_VIEW_FUN_INDEX,
    // These slots are only in native contexts.
    DATE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    DEBUG_CONTEXT_ID_INDEX,
    // These slots are only in native contexts.
    EMPTY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX,
    // These slots are only in native contexts.
    ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX,
    // These slots are only in native contexts.
    ERRORS_THROWN_INDEX,
    // These slots are only in native contexts.
    EXTRAS_BINDING_OBJECT_INDEX,
    // These slots are only in native contexts.
    FAST_ALIASED_ARGUMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX,
    // These slots are only in native contexts.
    FUNCTION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    FUNCTION_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    GENERATOR_FUNCTION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_ARRAY_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ARRAY_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ERROR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_GENERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ITERATOR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_MAP_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_OBJECT_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_SET_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_SET_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_SET_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_STRING_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_STRING_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    INTL_COLLATOR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_DATE_TIME_FORMAT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_DISPLAY_NAMES_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_DURATION_FORMAT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_NUMBER_FORMAT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_LOCALE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_LIST_FORMAT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_PLURAL_RULES_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_SEGMENTER_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INTL_SEGMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    INTL_SEGMENT_DATA_OBJECT_MAP_INDEX,
    // These slots are only in native contexts.
    INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX,
    // These slots are only in native contexts.
    INTL_SEGMENT_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_FILTER_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_MAP_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_TAKE_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_DROP_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_FLAT_MAP_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_CONCAT_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_ZIP_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    VALID_ITERATOR_WRAPPER_MAP_INDEX,
    // These slots are only in native contexts.
    ITERATOR_RESULT_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP,
    // These slots are only in native contexts.
    JS_DISPOSABLE_STACK_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_DISPOSABLE_STACK_MAP_INDEX,
    // These slots are only in native contexts.
    JS_MAP_FUN_INDEX,
    // These slots are only in native contexts.
    JS_MAP_MAP_INDEX,
    // These slots are only in native contexts.
    JS_MODULE_NAMESPACE_MAP,
    // These slots are only in native contexts.
    JS_DEFERRED_MODULE_NAMESPACE_MAP,
    // These slots are only in native contexts.
    JS_RAW_JSON_MAP,
    // These slots are only in native contexts.
    JS_SET_FUN_INDEX,
    // These slots are only in native contexts.
    JS_SET_MAP_INDEX,
    // These slots are only in native contexts.
    JS_WEAK_MAP_FUN_INDEX,
    // These slots are only in native contexts.
    JS_WEAK_SET_FUN_INDEX,
    // These slots are only in native contexts.
    JS_WEAK_REF_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_FINALIZATION_REGISTRY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JSON_OBJECT,
    // These slots are only in native contexts.
    PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX,
    // These slots are only in native contexts.
    META_MAP_INDEX,
    // These slots are only in native contexts.
    FUNCTION_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    MODULE_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    EVAL_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    SCRIPT_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    AWAIT_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    BLOCK_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    CATCH_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    WITH_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    DEBUG_EVALUATE_CONTEXT_MAP_INDEX,
    // These slots are only in native contexts.
    JS_RAB_GSAB_DATA_VIEW_MAP_INDEX,
    // These slots are only in native contexts.
    JSON_MAP_CACHE_INDEX,
    // These slots are only in native contexts.
    MAP_CACHE_INDEX,
    // These slots are only in native contexts.
    MAP_KEY_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    MAP_KEY_VALUE_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    MAP_VALUE_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    MATH_RANDOM_INDEX_INDEX,
    // These slots are only in native contexts.
    MATH_RANDOM_STATE_INDEX,
    // These slots are only in native contexts.
    MATH_RANDOM_CACHE_INDEX,
    // These slots are only in native contexts.
    NORMALIZED_MAP_CACHE_INDEX,
    // These slots are only in native contexts.
    NUMBER_FUNCTION_INDEX,
    // These slots are only in native contexts.
    OBJECT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    OBJECT_FUNCTION_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    PROMISE_HOOK_INIT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROMISE_HOOK_BEFORE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROMISE_HOOK_AFTER_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROMISE_HOOK_RESOLVE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROXY_CALLABLE_MAP_INDEX,
    // These slots are only in native contexts.
    PROXY_CONSTRUCTOR_MAP_INDEX,
    // These slots are only in native contexts.
    PROXY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROXY_MAP_INDEX,
    // These slots are only in native contexts.
    PROXY_REVOCABLE_RESULT_MAP_INDEX,
    // These slots are only in native contexts.
    PROMISE_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    RECORDER_CONTEXT_ID,
    // These slots are only in native contexts.
    REGEXP_EXEC_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_LAST_MATCH_INFO_INDEX,
    // These slots are only in native contexts.
    REGEXP_MATCH_ALL_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_MATCH_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    REGEXP_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    REGEXP_REPLACE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_RESULT_MAP_INDEX,
    // These slots are only in native contexts.
    REGEXP_RESULT_WITH_INDICES_MAP_INDEX,
    // These slots are only in native contexts.
    REGEXP_RESULT_INDICES_MAP_INDEX,
    // These slots are only in native contexts.
    REGEXP_SEARCH_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REGEXP_SPLIT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    SCRIPT_CONTEXT_TABLE_INDEX,
    // These slots are only in native contexts.
    SCRIPT_EXECUTION_CALLBACK_INDEX,
    // These slots are only in native contexts.
    TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX,
    // These slots are only in native contexts.
    SECURITY_TOKEN_INDEX,
    // These slots are only in native contexts.
    SERIALIZED_OBJECTS,
    // These slots are only in native contexts.
    SET_VALUE_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    SET_KEY_VALUE_ITERATOR_MAP_INDEX,
    // These slots are only in native contexts.
    SHARED_ARRAY_BUFFER_FUN_INDEX,
    // These slots are only in native contexts.
    SLOPPY_ARGUMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    SLOW_ALIASED_ARGUMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    STRICT_ARGUMENTS_MAP_INDEX,
    // These slots are only in native contexts.
    SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP,
    // These slots are only in native contexts.
    SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP,
    // These slots are only in native contexts.
    SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX,
    // These slots are only in native contexts.
    ATOMICS_WAITASYNC_PROMISES,
    // These slots are only in native contexts.
    SET_UINT8_ARRAY_RESULT_MAP,
    // These slots are only in native contexts.
    WASM_DEBUG_MAPS,
    // These slots are only in native contexts.
    INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX,
    // These slots are only in native contexts.
    FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    FUNCTION_WITH_NAME_MAP_INDEX,
    // These slots are only in native contexts.
    FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    METHOD_WITH_NAME_MAP_INDEX,
    // These slots are only in native contexts.
    FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_FUNCTION_WITH_NAME_MAP_INDEX,
    // These slots are only in native contexts.
    GENERATOR_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_GENERATOR_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX,
    // These slots are only in native contexts.
    CLASS_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    STRING_FUNCTION_INDEX,
    // These slots are only in native contexts.
    STRING_FUNCTION_PROTOTYPE_MAP_INDEX,
    // These slots are only in native contexts.
    SYMBOL_FUNCTION_INDEX,
    // These slots are only in native contexts.
    IS_WASM_JS_INSTALLED_INDEX,
    // These slots are only in native contexts.
    IS_WASM_JSPI_INSTALLED_INDEX,
    // These slots are only in native contexts.
    WASM_WEBASSEMBLY_OBJECT_INDEX,
    // These slots are only in native contexts.
    WASM_EXPORTED_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    WASM_TAG_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_EXCEPTION_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_GLOBAL_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_INSTANCE_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_JS_TAG_INDEX,
    // These slots are only in native contexts.
    WASM_MEMORY_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_MODULE_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_TABLE_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_SUSPENDING_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_SUSPENDER_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    WASM_SUSPENDING_MAP,
    // These slots are only in native contexts.
    WASM_SUSPENDING_PROTOTYPE,
    // These slots are only in native contexts.
    WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX,
    // These slots are only in native contexts.
    WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX,
    // These slots are only in native contexts.
    TEMPLATE_WEAKMAP_INDEX,
    // These slots are only in native contexts.
    TYPED_ARRAY_FUN_INDEX,
    // These slots are only in native contexts.
    TYPED_ARRAY_PROTOTYPE_INDEX,
    // These slots are only in native contexts.
    ARRAY_ENTRIES_ITERATOR_INDEX,
    // These slots are only in native contexts.
    ARRAY_FOR_EACH_ITERATOR_INDEX,
    // These slots are only in native contexts.
    ARRAY_KEYS_ITERATOR_INDEX,
    // These slots are only in native contexts.
    ARRAY_VALUES_ITERATOR_INDEX,
    // These slots are only in native contexts.
    ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    ERROR_TO_STRING,
    // These slots are only in native contexts.
    EVAL_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    AGGREGATE_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    GLOBAL_EVAL_FUN_INDEX,
    // These slots are only in native contexts.
    GLOBAL_PARSE_FLOAT_FUN_INDEX,
    // These slots are only in native contexts.
    GLOBAL_PARSE_INT_FUN_INDEX,
    // These slots are only in native contexts.
    GLOBAL_PROXY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    MAP_DELETE_INDEX,
    // These slots are only in native contexts.
    MAP_GET_INDEX,
    // These slots are only in native contexts.
    MAP_HAS_INDEX,
    // These slots are only in native contexts.
    MAP_SET_INDEX,
    // These slots are only in native contexts.
    FUNCTION_HAS_INSTANCE_INDEX,
    // These slots are only in native contexts.
    FUNCTION_TO_STRING_INDEX,
    // These slots are only in native contexts.
    OBJECT_TO_STRING,
    // These slots are only in native contexts.
    OBJECT_VALUE_OF_FUNCTION_INDEX,
    // These slots are only in native contexts.
    PROMISE_ALL_INDEX,
    // These slots are only in native contexts.
    PROMISE_ALL_SETTLED_INDEX,
    // These slots are only in native contexts.
    PROMISE_ANY_INDEX,
    // These slots are only in native contexts.
    PROMISE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    RANGE_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    REFERENCE_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    SET_ADD_INDEX,
    // These slots are only in native contexts.
    SET_DELETE_INDEX,
    // These slots are only in native contexts.
    SET_HAS_INDEX,
    // These slots are only in native contexts.
    SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX,
    // These slots are only in native contexts.
    SUPPRESSED_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    SYNTAX_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    TYPE_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    URI_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    WASM_COMPILE_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    WASM_LINK_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    WASM_SUSPEND_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    WASM_RUNTIME_ERROR_FUNCTION_INDEX,
    // These slots are only in native contexts.
    WEAKMAP_SET_INDEX,
    // These slots are only in native contexts.
    WEAKMAP_GET_INDEX,
    // These slots are only in native contexts.
    WEAKMAP_DELETE_INDEX,
    // These slots are only in native contexts.
    WEAKSET_ADD_INDEX,
    // These slots are only in native contexts.
    WRAPPED_FUNCTION_MAP_INDEX,
    // These slots are only in native contexts.
    RETAINED_MAPS,
    // These slots are only in native contexts.
    JS_TEMPORAL_DURATION_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_INSTANT_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX,
    // These slots are only in native contexts.
    JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX,
    // These slots are only in native contexts.
    TEMPORAL_OBJECT_INDEX,
    /// Properties from here are treated as weak references by the full GC.
    /// Scavenge treats them as strong references.
    /// Weak.
    NEXT_CONTEXT_LINK,
    /// Total number of slots.
    NATIVE_CONTEXT_SLOTS,
}

impl ContextField {
    pub const FIRST_WEAK_SLOT: Self = Self::NEXT_CONTEXT_LINK;

    pub const FIRST_JS_ARRAY_MAP_SLOT: Self = Self::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX;

    /// TODO(shell): Remove, once it becomes zero
    pub const MIN_CONTEXT_SLOTS: Self = Self::EXTENSION_INDEX;

    pub const MIN_CONTEXT_EXTENDED_SLOTS: Self = Self::GLOBAL_PROXY_INDEX;

    /// This slot holds the thrown value in catch contexts.
    pub const THROWN_OBJECT_INDEX: Self = Self::EXTENSION_INDEX;

    /// These slots hold values in debug evaluate contexts.
    pub const WRAPPED_CONTEXT_INDEX: Self = Self::GLOBAL_PROXY_INDEX;
}

impl ContextField {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: u32) -> Option<Self> {
        if number > Self::NATIVE_CONTEXT_SLOTS as u32 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }

    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NATIVE_CONTEXT_SLOTS as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Context {
    /// A region of native context entries containing maps for functions created
    /// by Builtin::kFastNewClosure.
    pub const FIRST_FUNCTION_MAP_INDEX: i32 = ContextField::FUNCTION_MAP_INDEX as i32;

    pub const FIRST_FIXED_TYPED_ARRAY_FUN_INDEX: i32 = ContextField::UINT8_ARRAY_FUN_INDEX as i32;

    pub const FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX: i32 = ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32;

    pub const NO_CONTEXT: i32 = 0;

    #[inline]
    // DCHECK(IsFastElementsKind(elements_kind));
    pub unsafe fn array_map_index(elements_kind: ElementsKind) -> i32 {
        (elements_kind as i32).wrapping_add(ContextField::FIRST_JS_ARRAY_MAP_SLOT as i32)
    }

    pub const NOT_FOUND: i32 = -1;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn elements_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    pub const ELEMENTS_OFFSET: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    pub const HEADER_SIZE: i32 = Self::ELEMENTS_OFFSET;

    pub const SCOPE_INFO_OFFSET: i32 = Self::ELEMENTS_OFFSET;

    pub const PREVIOUS_OFFSET: i32 = Self::SCOPE_INFO_OFFSET + TAGGED_SIZE;

    pub const TODO_HEADER_SIZE: i32 = Self::PREVIOUS_OFFSET + TAGGED_SIZE;

    pub const EXTENSION_OFFSET: i32 = Self::TODO_HEADER_SIZE;

    pub const EXTENSION_SIZE: i32 =
        (ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 - ContextField::MIN_CONTEXT_SLOTS as i32) * TAGGED_SIZE;

    pub const EXTENDED_HEADER_SIZE: i32 = Self::TODO_HEADER_SIZE + Self::EXTENSION_SIZE;

    /// Garbage collection support.
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { Self::ELEMENTS_OFFSET.wrapping_add(length.wrapping_mul(TAGGED_SIZE)) }

    /// Code Generation support.
    /// Offset of the element from the beginning of object.
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 { Self::size_for(index) }

    /// Offset of the element from the heap object pointer.
    #[inline]
    pub unsafe fn slot_offset(index: i32) -> i32 { Self::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitContext {
    pub base: Context,
}

rt::derives!(AwaitContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockContext {
    pub base: Context,
}

rt::derives!(BlockContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchContext {
    pub base: Context,
}

rt::derives!(CatchContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluateContext {
    pub base: Context,
}

rt::derives!(DebugEvaluateContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalContext {
    pub base: Context,
}

rt::derives!(EvalContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleContext {
    pub base: Context,
}

rt::derives!(ModuleContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContext {
    pub base: Context,
}

rt::derives!(ScriptContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContext {
    pub base: Context,
}

rt::derives!(WithContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionContext {
    pub base: Context,
}

rt::derives!(FunctionContext, base: Context);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContext {
    pub base: Context,
}

rt::derives!(NativeContext, base: Context);
// TODO(ishell): define fields using TaggedMember<T> and CppHeapMember<T>
// once the latter is available.
// TaggedMember<Object> elements[Context::NATIVE_CONTEXT_SLOTS];
// CppHeapMember<MicrotaskQueue> microtask_queue;
const _: () = assert!(
    Context::ELEMENTS_OFFSET + ContextField::EMBEDDER_DATA_INDEX as i32 * TAGGED_SIZE
        == Internals::NATIVE_CONTEXT_EMBEDDER_DATA_OFFSET
);

pub type NativeContextEnum = u32;
impl NativeContext {
    pub const NATIVE_CONTEXT_FIELDS_DEF_START_OFFSET: NativeContextEnum = (Context::EXTENDED_HEADER_SIZE - 1) as u32;
    pub const START_OF_NATIVE_CONTEXT_FIELDS_OFFSET: NativeContextEnum =
        Self::NATIVE_CONTEXT_FIELDS_DEF_START_OFFSET + 1;
    pub const START_OF_NATIVE_CONTEXT_FIELDS_OFFSET_END: NativeContextEnum =
        Self::START_OF_NATIVE_CONTEXT_FIELDS_OFFSET
            .wrapping_add(
                (ContextField::FIRST_WEAK_SLOT as u32)
                    .wrapping_sub(ContextField::MIN_CONTEXT_EXTENDED_SLOTS as u32)
                    .wrapping_mul(TAGGED_SIZE as u32),
            )
            .wrapping_sub(1);
    pub const END_OF_STRONG_FIELDS_OFFSET: NativeContextEnum = Self::START_OF_NATIVE_CONTEXT_FIELDS_OFFSET_END + 1;
    pub const END_OF_STRONG_FIELDS_OFFSET_END: NativeContextEnum =
        Self::END_OF_STRONG_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const START_OF_WEAK_FIELDS_OFFSET: NativeContextEnum = Self::END_OF_STRONG_FIELDS_OFFSET_END + 1;
    pub const START_OF_WEAK_FIELDS_OFFSET_END: NativeContextEnum = Self::START_OF_WEAK_FIELDS_OFFSET
        .wrapping_add(
            (ContextField::NATIVE_CONTEXT_SLOTS as u32)
                .wrapping_sub(ContextField::FIRST_WEAK_SLOT as u32)
                .wrapping_mul(TAGGED_SIZE as u32),
        )
        .wrapping_sub(1);
    pub const END_OF_WEAK_FIELDS_OFFSET: NativeContextEnum = Self::START_OF_WEAK_FIELDS_OFFSET_END + 1;
    pub const END_OF_WEAK_FIELDS_OFFSET_END: NativeContextEnum =
        Self::END_OF_WEAK_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const END_OF_NATIVE_CONTEXT_FIELDS_OFFSET: NativeContextEnum = Self::END_OF_WEAK_FIELDS_OFFSET_END + 1;
    pub const END_OF_NATIVE_CONTEXT_FIELDS_OFFSET_END: NativeContextEnum =
        Self::END_OF_NATIVE_CONTEXT_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const END_OF_TAGGED_FIELDS_OFFSET: NativeContextEnum = Self::END_OF_NATIVE_CONTEXT_FIELDS_OFFSET_END + 1;
    pub const END_OF_TAGGED_FIELDS_OFFSET_END: NativeContextEnum =
        Self::END_OF_TAGGED_FIELDS_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const MICROTASK_QUEUE_OFFSET: NativeContextEnum = Self::END_OF_TAGGED_FIELDS_OFFSET_END + 1;
    pub const MICROTASK_QUEUE_OFFSET_END: NativeContextEnum =
        Self::MICROTASK_QUEUE_OFFSET.wrapping_add(Self::MICROTASK_QUEUE_SLOT_SIZE as u32).wrapping_sub(1);
    pub const SIZE: NativeContextEnum = Self::MICROTASK_QUEUE_OFFSET_END + 1;
    pub const SIZE_END: NativeContextEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);

    /// [microtask_queue]: pointer to the MicrotaskQueue object.
    pub const MICROTASK_QUEUE_SLOT_SIZE: i32 = CPP_HEAP_POINTER_SLOT_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTable {
    pub base: TaggedArrayBase<ScriptContextTable, Context, HeapObject>,
    pub capacity: u32,
    pub length: u32,
    pub names_to_context_index: TaggedMember<NameToIndexHashTable>,
    pub flexible_array_member_data: [TaggedMember<Context>; 0],
}

rt::derives!(ScriptContextTable, base: TaggedArrayBase<ScriptContextTable, Context, HeapObject>);

impl ScriptContextTable {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ScriptContextTableMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Context>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Context>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ScriptContextTable as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCell {
    pub base: HeapObject,
    pub tagged_value: TaggedMember<JSAny>,
    pub dependent_code: TaggedMember<DependentCode>,
    pub state: AtomicContextCellState,
    pub double_value: UnalignedDoubleMember,
}

rt::derives!(ContextCell, base: HeapObject);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextCellState {
    Const = 0,
    Smi = 1,
    Int32 = 2,
    Float64 = 3,
    /// The context cell is not attached to a context anymore.
    Detached = 4,
}

impl ScriptContextTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(&self, p1: AcquireLoadTag) -> SafeHeapObjectSize {
        SafeHeapObjectSize::new(AsAtomic32::acquire_load_const(self.length.p()))
    }

    #[inline]
    pub unsafe fn set_length(&self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.length.p(), value);
    }

    #[inline]
    pub unsafe fn names_to_context_index(&self) -> Tagged<NameToIndexHashTable> { self.names_to_context_index.load() }

    #[inline]
    pub unsafe fn set_names_to_context_index(&self, value: Tagged<NameToIndexHashTable>, mode: WriteBarrierMode) {
        self.names_to_context_index.store(self.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK_LT(i, length(ACQUIRE_LOAD).value());
    pub unsafe fn get(&self, i: u32) -> Tagged<Context> { TaggedArrayBase::<Self, Context, HeapObject>::get(self, i) }

    #[inline]
    // DCHECK_LT(i, length(tag).value());
    pub unsafe fn get_with_tag(&self, i: u32, tag: AcquireLoadTag) -> Tagged<Context> {
        TaggedArrayBase::<Self, Context, HeapObject>::get_with_acquire_load_tag(self, i, tag)
    }
}

impl Context {
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 { Self::size_for(self.length_with_relaxed_load_tag(RELAXED_LOAD)) }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length.load_smi().value() }

    #[inline]
    pub unsafe fn set_length(&self, value: i32) { self.length.store_no_write_barrier(Smi::from_int(value)); }

    #[inline]
    pub unsafe fn length_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> i32 {
        self.length.relaxed_load_smi().value()
    }

    #[inline(always)]
    pub unsafe fn is_element_tdz_hole(&self, index: i32) -> bool {
        let value = self.get(index, RELAXED_LOAD);
        rt::dcheck!(!is_the_hole_object(value));
        is_tdz_hole_object(value)
    }

    #[inline(always)]
    pub unsafe fn get_no_cell_with_tag<MemoryTag: Copy>(&self, index: i32, tag: MemoryTag) -> TaggedObject
    where
        Self: Get<MemoryTag>,
    {
        let value = <Self as Get<MemoryTag>>::get(self, index, tag);
        // DCHECK(!Is<ContextCell>(value));
        // DCHECK(!is_the_hole(value));
        value
    }

    #[inline(always)]
    pub unsafe fn set_no_cell_tag<MemoryTag: Copy>(
        &self,
        index: i32,
        value: TaggedObject,
        tag: MemoryTag,
        mode: WriteBarrierMode,
    ) where
        Self: Set<MemoryTag>,
    {
        // DCHECK(!Is<ContextCell>(get(index, RELAXED_LOAD)));
        // DCHECK(!is_the_hole(value));
        <Self as Set<MemoryTag>>::set(self, index, value, mode, tag);
    }
}

pub trait Get<T>: Sized {
    unsafe fn get(&self, index: i32, p2: T) -> TaggedObject;
}

impl Context {
    #[inline(always)]
    pub unsafe fn get_no_cell(&self, index: i32) -> TaggedObject { self.get_no_cell_with_tag(index, RELAXED_LOAD) }
}

pub trait Set<T>: Sized {
    unsafe fn set(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode, p4: T);
}

impl Context {
    #[inline(always)]
    pub unsafe fn set_no_cell(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        self.set_no_cell_tag(index, value, RELAXED_STORE, mode);
    }

    /// Setter and getter for elements (relaxed / acquire-release variants).
    #[inline(always)]
    // DCHECK_LT(static_cast<unsigned int>(index), static_cast<unsigned int>(length(RELAXED_LOAD)));
    pub unsafe fn get(&self, index: i32, p2: RelaxedLoadTag) -> TaggedObject {
        self.elements().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }
}

rt::forward!(Context as Get<RelaxedLoadTag>: get(&self, index: i32, p2: RelaxedLoadTag) -> TaggedObject = Self::get);

impl Context {
    #[inline(always)]
    // DCHECK_LT(static_cast<unsigned int>(index), static_cast<unsigned int>(length(RELAXED_LOAD)));
    pub unsafe fn get_acquire_load_tag(&self, index: i32, p2: AcquireLoadTag) -> TaggedObject {
        self.elements().cast::<TaggedMember<Object>>().offset(index as isize).acquire_load::<TaggedObject>()
    }
}

rt::forward!(Context as Get<AcquireLoadTag>: get(&self, index: i32, p2: AcquireLoadTag) -> TaggedObject = Self::get_acquire_load_tag);

impl Context {
    #[inline(always)]
    pub unsafe fn set(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        self.set_with_relaxed_store_tag(index, value, mode, RELAXED_STORE);
    }

    #[inline(always)]
    pub unsafe fn set_with_relaxed_store_tag(
        &self,
        index: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
        p4: RelaxedStoreTag,
    ) {
        rt::dcheck!((index as u32) < self.length_with_relaxed_load_tag(RELAXED_LOAD) as u32);
        self.elements_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.p().cast(),
            value,
            mode,
        );
    }
}

rt::forward!(Context as Set<RelaxedStoreTag>: set(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode, p4: RelaxedStoreTag) = Self::set_with_relaxed_store_tag);

impl Context {
    #[inline(always)]
    pub unsafe fn set_with_release_store_tag(
        &self,
        index: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
        p4: ReleaseStoreTag,
    ) {
        rt::dcheck!((index as u32) < self.length_with_relaxed_load_tag(RELAXED_LOAD) as u32);
        self.elements_mut().cast::<TaggedMember<Object>>().offset(index as isize).release_store(
            self.p().cast(),
            value,
            mode,
        );
    }
}

rt::forward!(Context as Set<ReleaseStoreTag>: set(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode, p4: ReleaseStoreTag) = Self::set_with_release_store_tag);

impl NativeContext {
    #[inline(always)]
    pub unsafe fn set(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode, tag: ReleaseStoreTag) {
        Context::set_with_release_store_tag(self, index, value, mode, tag);
    }
}

impl Context {
    /// Direct slot access.
    #[inline]
    pub unsafe fn scope_info(&self) -> Tagged<ScopeInfo> {
        cast::<ScopeInfo, Object, _, _>(
            self.elements()
                .cast::<TaggedMember<Object>>()
                .offset(ContextField::SCOPE_INFO_INDEX as isize)
                .load_object(),
        )
    }

    /// Direct slot access.
    #[inline]
    pub unsafe fn set_scope_info(&self, value: Tagged<ScopeInfo>, mode: WriteBarrierMode) {
        self.elements_mut()
            .cast::<TaggedMember<Object>>()
            .offset(ContextField::SCOPE_INFO_INDEX as isize)
            .store_object(self.p().cast(), TaggedObject::from_tagged_impl(value.base.base), mode);
    }

    #[inline]
    pub unsafe fn unchecked_previous(&self) -> TaggedObject {
        self.get(ContextField::PREVIOUS_INDEX as i32, RELAXED_LOAD)
    }

    #[inline]
    pub unsafe fn previous(&self) -> Tagged<Self> {
        let result = self.get(ContextField::PREVIOUS_INDEX as i32, RELAXED_LOAD);
        // DCHECK(IsBootstrappingOrValidParentContext(result, this));
        unchecked_cast(result)
    }

    #[inline]
    pub unsafe fn set_previous(&self, context: Tagged<Self>, mode: WriteBarrierMode) {
        self.set(ContextField::PREVIOUS_INDEX as i32, TaggedObject::from_tagged_impl(context.base.base), mode);
    }

    #[inline]
    pub unsafe fn next_context_link(&self) -> TaggedObject {
        self.get(ContextField::NEXT_CONTEXT_LINK as i32, RELAXED_LOAD)
    }

    #[inline]
    pub unsafe fn set_next_context_link(&self, object: TaggedObject, mode: WriteBarrierMode) {
        self.set(ContextField::NEXT_CONTEXT_LINK as i32, object, mode);
    }

    #[inline]
    pub unsafe fn has_extension(&self) -> bool {
        self.scope_info().has_context_extension_slot() && !is_undefined(self.extension())
    }

    #[inline]
    // DCHECK(scope_info()->has_context_extension_slot());
    pub unsafe fn extension(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(self.get(ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD))
    }

    /// Compute the native context.
    #[inline]
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> { self.map().native_context() }

    #[inline]
    pub unsafe fn global_object(&self) -> Tagged<JSGlobalObject> { self.native_context().global_object() }

    #[inline]
    pub unsafe fn global_proxy(&self) -> Tagged<JSGlobalProxy> { self.native_context().global_proxy() }

    /// Predicates for context types.  IsNativeContext is already defined on
    /// Object.
    #[inline]
    pub unsafe fn is_function_context(&self) -> bool {
        self.map().instance_type() == instance_types::FUNCTION_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn is_catch_context(&self) -> bool { self.map().instance_type() == instance_types::CATCH_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn is_with_context(&self) -> bool { self.map().instance_type() == instance_types::WITH_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn is_debug_evaluate_context(&self) -> bool {
        self.map().instance_type() == instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn is_block_context(&self) -> bool { self.map().instance_type() == instance_types::BLOCK_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn is_module_context(&self) -> bool { self.map().instance_type() == instance_types::MODULE_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn is_eval_context(&self) -> bool { self.map().instance_type() == instance_types::EVAL_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn is_script_context(&self) -> bool { self.map().instance_type() == instance_types::SCRIPT_CONTEXT_TYPE }

    #[inline]
    pub unsafe fn has_context_cells(&self) -> bool { self.scope_info().has_context_cells() }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn abstract_module_source_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn abstract_module_source_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn accessor_property_descriptor_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn aggregate_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::AGGREGATE_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn allow_code_gen_from_strings(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_buffer_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_BUFFER_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_entries_iterator(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_ENTRIES_ITERATOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_for_each_iterator(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_FOR_EACH_ITERATOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::ARRAY_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_keys_iterator(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_KEYS_ITERATOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn array_values_iterator(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ARRAY_VALUES_ITERATOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_from_sync_iterator_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ASYNC_FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_function_object_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_function_with_name_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_generator_function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_generator_function_with_name_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_generator_object_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn async_module_evaluate_internal(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ASYNC_MODULE_EVALUATE_INTERNAL as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn atomics_waitasync_promises(&self) -> Tagged<OrderedHashSet> {
        cast::<OrderedHashSet, Object, _, _>(self.get(ContextField::ATOMICS_WAITASYNC_PROMISES as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bigint_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::BIGINT_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bigint_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::BIGINT_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn block_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::BLOCK_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn block_context_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::BLOCK_CONTEXT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn boolean_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::BOOLEAN_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn boolean_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::BOOLEAN_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bound_function_with_constructor_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bound_function_with_constructor_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bound_function_without_constructor_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn bound_function_without_constructor_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn callsite_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::CALLSITE_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn catch_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::CATCH_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn catch_context_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::CATCH_CONTEXT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn class_function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::CLASS_FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn context_extension_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::CONTEXT_EXTENSION_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn data_property_descriptor_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn data_view_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::DATA_VIEW_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn date_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::DATE_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn debug_context_id(&self) -> TaggedUnion<Union<Smi, Undefined>, TaggedObject> {
        cast::<Union<Smi, Undefined>, Object, _, _>(self.get(ContextField::DEBUG_CONTEXT_ID_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn debug_evaluate_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn embedder_data(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(self.get(ContextField::EMBEDDER_DATA_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn empty_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::EMPTY_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn error_message_for_code_gen_from_strings(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(
            self.get(ContextField::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn error_message_for_wasm_code_gen(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn error_to_string(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::ERROR_TO_STRING as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn errors_thrown(&self) -> TaggedSmi {
        cast::<Smi, Object, _, _>(self.get(ContextField::ERRORS_THROWN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn eval_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::EVAL_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn eval_context_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::EVAL_CONTEXT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn eval_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::EVAL_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn extras_binding_object(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::EXTRAS_BINDING_OBJECT_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn fast_aliased_arguments_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn fast_aliased_arguments_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn fast_template_instantiations_cache(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(
            self.get(ContextField::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::FUNCTION_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_context_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::FUNCTION_CONTEXT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::FUNCTION_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::FUNCTION_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_prototype_apply(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_prototype_apply_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get_acquire_load_tag(ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_to_string(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::FUNCTION_TO_STRING_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_with_name_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::FUNCTION_WITH_NAME_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_with_readonly_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn function_without_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn generator_function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::GENERATOR_FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn generator_function_with_name_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn generator_next_internal(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::GENERATOR_NEXT_INTERNAL as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn generator_object_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_eval_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::GLOBAL_EVAL_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_parse_float_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_parse_int_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::GLOBAL_PARSE_INT_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_proxy_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::GLOBAL_PROXY_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_proxy_object(&self) -> Tagged<JSGlobalProxy> {
        cast::<JSGlobalProxy, Object, _, _>(self.get(ContextField::GLOBAL_PROXY_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn global_proxy_object_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSGlobalProxy> {
        cast::<JSGlobalProxy, Object, _, _>(self.get_acquire_load_tag(ContextField::GLOBAL_PROXY_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_array_iterator_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_array_iterator_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_array_iterator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_array_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_array_prototype_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get_acquire_load_tag(ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_async_generator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_async_iterator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_error_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_ERROR_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_generator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_iterator_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::INITIAL_ITERATOR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_iterator_helper_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_iterator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_map_iterator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_object_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_object_prototype_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get_acquire_load_tag(ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, tag),
        )
    }

    pub unsafe fn initial_object_prototype_raw(p0: *const Self) -> Tagged<JSObject> { (*p0).initial_object_prototype() }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_set_iterator_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.get(ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_string_iterator_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_string_iterator_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn initial_string_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::INITIAL_STRING_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_collator_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::INTL_COLLATOR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_date_time_format_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_duration_format_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_locale_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::INTL_LOCALE_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_number_format_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_segment_data_object_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_segment_data_object_wordlike_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get(ContextField::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_segment_iterator_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn intl_segments_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::INTL_SEGMENTS_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn is_initial_array_prototype(&self, value: Tagged<JSObject>) -> bool {
        cast::<JSObject, Object, _, Tagged<JSObject>>(
            self.get(ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, RELAXED_LOAD),
        )
        .base
        .base
        .eq(value.base.base)
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn is_js_array_template_literal_object_map(&self, value: Tagged<Map>) -> bool {
        cast::<Map, Object, _, Tagged<Map>>(
            self.get(ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32, RELAXED_LOAD),
        )
        .base
        .base
        .eq(value.base.base)
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn is_wasm_js_installed(&self) -> TaggedSmi {
        cast::<Smi, Object, _, _>(self.get(ContextField::IS_WASM_JS_INSTALLED_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn is_wasm_jspi_installed(&self) -> TaggedSmi {
        cast::<Smi, Object, _, _>(self.get(ContextField::IS_WASM_JSPI_INSTALLED_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn iterator_result_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::ITERATOR_RESULT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn iterator_result_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::ITERATOR_RESULT_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_holey_double_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_holey_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_holey_smi_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_packed_double_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_packed_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_packed_smi_elements_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_array_template_literal_object_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_deferred_module_namespace_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_disposable_stack_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_DISPOSABLE_STACK_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_map_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_MAP_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_module_namespace_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_MODULE_NAMESPACE_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_rab_gsab_data_view_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_raw_json_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_RAW_JSON_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_set_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::JS_SET_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn js_weak_map_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::JS_WEAK_MAP_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn json_map_cache(&self) -> Tagged<WeakFixedArray> {
        cast::<WeakFixedArray, Object, _, _>(self.get(ContextField::JSON_MAP_CACHE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_cache(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::MAP_CACHE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_delete(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::MAP_DELETE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_get(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::MAP_GET_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_has(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::MAP_HAS_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_key_iterator_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_key_value_iterator_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_set(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::MAP_SET_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn map_value_iterator_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn math_random_cache(&self) -> TaggedUnion<Union<Undefined, FixedDoubleArray>> {
        cast::<Union<Undefined, FixedDoubleArray>, Object, _, _>(
            self.get(ContextField::MATH_RANDOM_CACHE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn math_random_state(&self) -> Tagged<ByteArray> {
        cast::<ByteArray, Object, _, _>(self.get(ContextField::MATH_RANDOM_STATE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn meta_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::META_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn meta_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::META_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn module_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::MODULE_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn normalized_map_cache(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::NORMALIZED_MAP_CACHE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn number_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::NUMBER_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn number_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::NUMBER_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::OBJECT_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::OBJECT_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_function_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_function_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD))
    }

    pub unsafe fn object_function_prototype_map_raw(p0: *const Self) -> Tagged<Map> {
        (*p0).object_function_prototype_map()
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_to_string(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::OBJECT_TO_STRING as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn object_value_of_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::OBJECT_VALUE_OF_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn perform_promise_then(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PERFORM_PROMISE_THEN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_all(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_ALL_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_all_settled(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_ALL_SETTLED_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_any(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_ANY_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::PROMISE_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_prototype(&self, tag: AcquireLoadTag) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get_acquire_load_tag(ContextField::PROMISE_PROTOTYPE_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_resolve(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_RESOLVE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_then(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::PROMISE_THEN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn promise_then_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::PROMISE_THEN_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn proxy_callable_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::PROXY_CALLABLE_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn proxy_constructor_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn proxy_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::PROXY_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn range_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::RANGE_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn recorder_context_id(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::RECORDER_CONTEXT_ID as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn reference_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::REFERENCE_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_exec_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_exec_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get_acquire_load_tag(ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::REGEXP_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::REGEXP_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_last_match_info(&self) -> Tagged<RegExpMatchInfo> {
        cast::<RegExpMatchInfo, Object, _, _>(self.get(ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn regexp_result_indices_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::REGEXP_RESULT_INDICES_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn retained_maps(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::RETAINED_MAPS as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn script_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SCRIPT_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn script_context_table(&self) -> Tagged<ScriptContextTable> {
        cast::<ScriptContextTable, Object, _, _>(
            self.get(ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn script_context_table_with_tag(&self, tag: AcquireLoadTag) -> Tagged<ScriptContextTable> {
        cast::<ScriptContextTable, Object, _, _>(
            self.get_acquire_load_tag(ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn script_execution_callback(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::SCRIPT_EXECUTION_CALLBACK_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn security_token(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(self.get(ContextField::SECURITY_TOKEN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn serialized_objects(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(self.get(ContextField::SERIALIZED_OBJECTS as i32, RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_abstract_module_source_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_abstract_module_source_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_property_descriptor_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_add(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SET_ADD_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_allow_code_gen_from_strings(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_buffer_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_BUFFER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_buffer_noinit_fun(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_BUFFER_NOINIT_FUN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_entries_iterator(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_ENTRIES_ITERATOR_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_for_each_iterator(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_FOR_EACH_ITERATOR_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_join_stack(&self, value: TaggedHeapObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_JOIN_STACK_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_keys_iterator(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_KEYS_ITERATOR_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_array_values_iterator(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ARRAY_VALUES_ITERATOR_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_from_sync_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_constructor(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_object_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_with_name_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_function_with_name_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_object_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_async_module_evaluate_internal(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ASYNC_MODULE_EVALUATE_INTERNAL as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_atomics_waitasync_promises(&self, value: Tagged<OrderedHashSet>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ATOMICS_WAITASYNC_PROMISES as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_await_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::AWAIT_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_block_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::BLOCK_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_bound_function_with_constructor_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_bound_function_without_constructor_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_call_as_constructor_delegate(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_call_as_function_delegate(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_callsite_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CALLSITE_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_catch_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CATCH_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_class_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CLASS_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_context_extension_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::CONTEXT_EXTENSION_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_data_property_descriptor_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_debug_context_id(&self, value: TaggedUnion<Union<Smi, Undefined>, TaggedObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::DEBUG_CONTEXT_ID_INDEX as i32,
            value.base,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_debug_evaluate_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_delete(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SET_DELETE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_embedder_data(&self, value: TaggedHeapObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::EMBEDDER_DATA_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_empty_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::EMPTY_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_error_message_for_code_gen_from_strings(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_error_message_for_wasm_code_gen(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_error_to_string(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ERROR_TO_STRING as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_errors_thrown(&self, value: TaggedSmi) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ERRORS_THROWN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_eval_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::EVAL_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_extras_binding_object(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::EXTRAS_BINDING_OBJECT_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_fast_aliased_arguments_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_fast_template_instantiations_cache(&self, value: Tagged<FixedArray>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_has_instance(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_HAS_INSTANCE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_prototype_apply(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_to_string(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_TO_STRING_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_with_name_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_WITH_NAME_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_with_readonly_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_function_without_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_generator_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GENERATOR_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_generator_function_with_name_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_generator_next_internal(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GENERATOR_NEXT_INTERNAL as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_generator_object_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_global_eval_fun(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GLOBAL_EVAL_FUN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_global_parse_float_fun(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_global_parse_int_fun(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GLOBAL_PARSE_INT_FUN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_global_proxy_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GLOBAL_PROXY_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_global_proxy_object(&self, value: Tagged<JSGlobalProxy>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::GLOBAL_PROXY_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_has(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SET_HAS_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_initial_array_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_prototype_validity_cell(&self, value: Tagged<Cell>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_async_generator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_async_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_error_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ERROR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_generator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ITERATOR_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_helper_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_map_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_map_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_object_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_regexp_string_iterator_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_SET_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_iterator_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_STRING_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_weakmap_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_initial_weakset_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_data_object_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_data_object_wordlike_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segments_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::INTL_SEGMENTS_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_is_wasm_js_installed(&self, value: TaggedSmi) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::IS_WASM_JS_INSTALLED_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_is_wasm_jspi_installed(&self, value: TaggedSmi) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::IS_WASM_JSPI_INSTALLED_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_concat_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_CONCAT_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_drop_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_DROP_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_filter_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_FILTER_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_flat_map_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_map_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_MAP_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_result_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_take_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_TAKE_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_zip_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_ZIP_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_zip_keyed_helper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_array_template_literal_object_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_deferred_module_namespace_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_disposable_stack_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_DISPOSABLE_STACK_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_map_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_MAP_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_module_namespace_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_MODULE_NAMESPACE_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_rab_gsab_data_view_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_raw_json_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_RAW_JSON_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_js_set_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JS_SET_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_json_map_cache(&self, value: Tagged<WeakFixedArray>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JSON_MAP_CACHE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_json_object(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::JSON_OBJECT as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_key_value_iterator_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    pub unsafe fn set_map_cache(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_CACHE_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_delete(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_DELETE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_get(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_GET_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_has(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_HAS_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_key_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_key_value_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_set(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_SET_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_map_value_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_cache(&self, value: TaggedUnion<Union<Undefined, FixedDoubleArray>>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MATH_RANDOM_CACHE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_index(&self, value: TaggedSmi) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MATH_RANDOM_INDEX_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_state(&self, value: Tagged<ByteArray>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MATH_RANDOM_STATE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_meta_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::META_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_method_with_name_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::METHOD_WITH_NAME_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_module_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::MODULE_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_normalized_map_cache(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::NORMALIZED_MAP_CACHE_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_object_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::OBJECT_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_object_function_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_object_function_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_object_to_string(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::OBJECT_TO_STRING as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_object_value_of_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::OBJECT_VALUE_OF_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_perform_promise_then(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PERFORM_PROMISE_THEN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_all(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_ALL_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_all_settled(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_ALL_SETTLED_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_any(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_ANY_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_resolve(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_RESOLVE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_then(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_THEN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_promise_withresolvers_result_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_callable_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROXY_CALLABLE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_constructor_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROXY_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROXY_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_revocable_result_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::PROXY_REVOCABLE_RESULT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_recorder_context_id(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::RECORDER_CONTEXT_ID as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_reflect_apply(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REFLECT_APPLY_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_reflect_construct(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REFLECT_CONSTRUCT_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_exec_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_last_match_info(&self, value: Tagged<RegExpMatchInfo>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_match_all_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_match_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_MATCH_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_replace_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_REPLACE_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_indices_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_RESULT_INDICES_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_RESULT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_with_indices_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_search_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_SEARCH_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_split_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::REGEXP_SPLIT_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_retained_maps(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::RETAINED_MAPS as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_script_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SCRIPT_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_script_context_table(&self, value: Tagged<ScriptContextTable>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_script_execution_callback(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SCRIPT_EXECUTION_CALLBACK_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_security_token(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SECURITY_TOKEN_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_serialized_objects(&self, value: TaggedHeapObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SERIALIZED_OBJECTS as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_add(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_ADD_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_delete(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_DELETE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_has(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_HAS_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_key_value_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_unit8_array_result_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_UINT8_ARRAY_RESULT_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_set_value_iterator_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_shadow_realm_import_value_rejected(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_sloppy_arguments_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_slow_aliased_arguments_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_slow_object_with_null_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_slow_object_with_object_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_slow_template_instantiations_cache(&self, value: Tagged<EphemeronHashTable>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_strict_arguments_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_string_function_prototype_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_symbol_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::SYMBOL_FUNCTION_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_template_weakmap(&self, value: TaggedHeapObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::TEMPLATE_WEAKMAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_temporal_get_epoch_nanoseconds_callback(&self, value: TaggedObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_temporal_object(&self, value: TaggedHeapObject) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::TEMPORAL_OBJECT_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_typed_array_function(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::TYPED_ARRAY_FUN_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_typed_array_prototype(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::TYPED_ARRAY_PROTOTYPE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_unit8_array_result_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SET_UINT8_ARRAY_RESULT_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    pub unsafe fn set_valid_iterator_wrapper_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::VALID_ITERATOR_WRAPPER_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn set_value_iterator_map(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32, tag))
    }

    #[inline]
    pub unsafe fn set_wasm_debug_maps(&self, value: Tagged<FixedArray>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_DEBUG_MAPS as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_exported_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_js_tag(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_JS_TAG_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_memory_map_descriptor_constructor(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_memory_map_descriptor_template(&self, value: Tagged<ObjectTemplateInfo>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_webassembly_object(&self, value: Tagged<JSObject>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_delete(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WEAKMAP_DELETE_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_get(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WEAKMAP_GET_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_set(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WEAKMAP_SET_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_weakset_add(&self, value: Tagged<JSFunction>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WEAKSET_ADD_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_with_context_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WITH_CONTEXT_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn set_wrapped_function_map(&self, value: Tagged<Map>) {
        // DCHECK(Is<NativeContext>(this));
        self.set_with_release_store_tag(
            ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32,
            TaggedObject::from_tagged_impl(value.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn shared_array_buffer_fun(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn sloppy_arguments_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn sloppy_arguments_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn slow_aliased_arguments_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn slow_object_with_null_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn slow_object_with_null_prototype_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(
            self.get_acquire_load_tag(ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32, tag),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn slow_object_with_object_prototype_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn slow_template_instantiations_cache(&self) -> Tagged<EphemeronHashTable> {
        cast::<EphemeronHashTable, Object, _, _>(
            self.get(ContextField::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn strict_arguments_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn strict_arguments_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn string_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::STRING_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn string_function_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::STRING_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn suppressed_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn symbol_function(&self, tag: AcquireLoadTag) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get_acquire_load_tag(ContextField::SYMBOL_FUNCTION_INDEX as i32, tag))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn syntax_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::SYNTAX_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn template_weakmap(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(self.get(ContextField::TEMPLATE_WEAKMAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_duration_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_get_epoch_nanoseconds_callback(&self) -> TaggedObject {
        cast::<Object, Object, _, _>(
            self.get(ContextField::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_instant_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_object(&self) -> TaggedHeapObject {
        cast::<HeapObject, Object, _, _>(self.get(ContextField::TEMPORAL_OBJECT_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_plain_date_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_plain_date_time_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_plain_month_day_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_plain_time_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_plain_year_month_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn temporal_zoned_date_time_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.get(ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn type_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::TYPE_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn typed_array_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::TYPED_ARRAY_FUN_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn typed_array_prototype(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::TYPED_ARRAY_PROTOTYPE_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn uri_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::URI_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_compile_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_debug_maps(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(ContextField::WASM_DEBUG_MAPS as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_exception_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_exported_function_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_global_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_instance_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_js_tag(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::WASM_JS_TAG_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_link_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_LINK_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_memory_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_memory_map_descriptor_template(&self) -> Tagged<ObjectTemplateInfo> {
        cast::<ObjectTemplateInfo, Object, _, _>(
            self.get(ContextField::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32, RELAXED_LOAD),
        )
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_module_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_MODULE_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_runtime_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_suspend_error_function(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_suspending_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_table_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_TABLE_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_tag_constructor(&self) -> Tagged<JSFunction> {
        cast::<JSFunction, Object, _, _>(self.get(ContextField::WASM_TAG_CONSTRUCTOR_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn wasm_webassembly_object(&self) -> Tagged<JSObject> {
        cast::<JSObject, Object, _, _>(self.get(ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn with_context_map(&self) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get(ContextField::WITH_CONTEXT_MAP_INDEX as i32, RELAXED_LOAD))
    }

    #[inline]
    // DCHECK(Is<NativeContext>(this));
    pub unsafe fn with_context_map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        cast::<Map, Object, _, _>(self.get_acquire_load_tag(ContextField::WITH_CONTEXT_MAP_INDEX as i32, tag))
    }

    #[inline]
    pub unsafe fn get_initial_js_array_map(&self, kind: ElementsKind) -> Tagged<Map> {
        // DCHECK(Is<NativeContext>(this));
        if !is_fast_elements_kind(kind) {
            return Tagged::new();
        }
        let initial_js_array_map = self.get(Self::array_map_index(kind), RELAXED_LOAD);
        rt::dcheck!(!is_undefined_object(initial_js_array_map));
        cast::<Map, Object, _, _>(initial_js_array_map)
    }
}

impl NativeContext {
    #[inline]
    pub unsafe fn microtask_queue(&self) -> Ptr<MicrotaskQueue> {
        let isolate = IsolateForPointerCompression::new(Isolate::Current());
        self.microtask_queue_with_isolate(isolate)
    }

    #[inline]
    pub unsafe fn microtask_queue_with_isolate(&self, isolate: IsolateForPointerCompression) -> Ptr<MicrotaskQueue> {
        Ptr::new(self.read_cpp_heap_pointer_field(Self::MICROTASK_QUEUE_OFFSET as usize, isolate) as *mut MicrotaskQueue)
    }

    #[inline]
    pub unsafe fn set_microtask_queue(&self, isolate: IsolateForPointerCompression, queue: Ptr<MicrotaskQueue>) {
        self.write_lazily_initialized_cpp_heap_pointer_field(
            Self::MICROTASK_QUEUE_OFFSET as usize,
            isolate,
            queue.raw() as usize,
            MICROTASK_QUEUE_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
            self.raw_cpp_heap_pointer_field(Self::MICROTASK_QUEUE_OFFSET as i32),
            queue.cast(),
        );
    }

    #[inline]
    pub unsafe fn init_microtask_queue(&self, isolate: IsolateForPointerCompression, queue: Ptr<MicrotaskQueue>) {
        self.setup_lazily_initialized_cpp_heap_pointer_field(Self::MICROTASK_QUEUE_OFFSET as usize);
        if !queue.is_null() {
            self.set_microtask_queue(isolate, queue);
        }
    }

    // TODO(neis): Move some stuff from Context here.

    #[inline]
    pub unsafe fn has_same_security_token_as(&self, that: Tagged<Self>) -> bool {
        eq(self.base.base.p(), that.base.base) || self.security_token().eq(that.security_token().base)
    }

    #[inline]
    pub unsafe fn global_proxy(&self) -> Tagged<JSGlobalProxy> { self.global_proxy_object() }

    /// Returns whether the context is detached or not.
    #[inline]
    pub unsafe fn is_detached(&self) -> bool { self.global_object().is_detached() }

    #[inline]
    pub unsafe fn global_object(&self) -> Tagged<JSGlobalObject> {
        cast::<JSGlobalObject, HeapObject, _, _>(self.extension())
    }

    /// Caution, hack: this getter ignores the AcquireLoadTag. The global_object
    /// slot is safe to read concurrently since it is immutable after
    /// initialization.  This function should *not* be used from anywhere other
    /// than heap-refs.cc.
    /// TODO(jgruber): Remove this function after NativeContextRef is actually
    /// never serialized and BROKER_NATIVE_CONTEXT_FIELDS is removed.
    #[inline]
    pub unsafe fn global_object_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<JSGlobalObject> {
        self.global_object()
    }

    #[inline]
    pub unsafe fn synchronized_set_script_context_table(&self, script_context_table: Tagged<ScriptContextTable>) {
        self.set(
            ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32,
            TaggedObject::from_tagged_impl(script_context_table.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
    }

    #[inline]
    pub unsafe fn synchronized_script_context_table(&self) -> Tagged<ScriptContextTable> {
        cast::<ScriptContextTable, Object, _, _>(
            self.get_acquire_load_tag(ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32, ACQUIRE_LOAD),
        )
    }

    #[inline]
    pub unsafe fn typed_array_elements_kind_to_ctor_map(&self, element_kind: ElementsKind) -> Tagged<Map> {
        let ctor_index = Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX + element_kind as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32;
        let map = cast::<Map, Map, _, Tagged<Map>>(
            cast::<JSFunction, Object, _, Tagged<JSFunction>>(self.get(ctor_index, RELAXED_LOAD)).initial_map(),
        );
        // DCHECK_EQ(map->elements_kind(), element_kind);
        rt::dcheck!(is_js_typed_array_map_(map));
        map
    }

    #[inline]
    pub unsafe fn typed_array_elements_kind_to_rab_gsab_ctor_map(&self, element_kind: ElementsKind) -> Tagged<Map> {
        let ctor_index = Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX + element_kind as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32;
        let map = cast::<Map, Object, _, Tagged<Map>>(self.get(ctor_index, RELAXED_LOAD));
        // DCHECK_EQ(map->elements_kind(), get_corresponding_rab_gsab_elements_kind(element_kind));
        rt::dcheck!(is_js_typed_array_map_(map));
        map
    }
}

#[inline]
pub unsafe fn print_context_cell_state(os: Ptr<ostream>, state: ContextCellState) -> Ptr<ostream> {
    match state {
        ContextCellState::Const => {
            print_str(os, c"const".p());
        }
        ContextCellState::Smi => {
            print_str(os, c"smi".p());
        }
        ContextCellState::Int32 => {
            print_str(os, c"int32".p());
        }
        ContextCellState::Float64 => {
            print_str(os, c"float64".p());
        }
        ContextCellState::Detached => {
            print_str(os, c"detached".p());
        }
    }
    os
}

impl ContextCell {
    #[inline]
    pub unsafe fn state(&self) -> ContextCellState {
        AtomicBaseFalse::<ContextCellState, __cxx_atomic_base_impl<ContextCellState>>::load(
            &self.state,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    #[inline]
    pub unsafe fn set_state(&self, state: ContextCellState) {
        AtomicBaseFalse::<ContextCellState, __cxx_atomic_base_impl<ContextCellState>>::store(
            &self.state,
            state,
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn dependent_code(&self) -> Tagged<DependentCode> { self.dependent_code.load() }

    #[inline]
    pub unsafe fn set_dependent_code(&self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        self.dependent_code.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn tagged_value(&self) -> TaggedUnion<JSAny, TaggedObject> {
        self.tagged_value.relaxed_load::<TaggedUnion<JSAny, TaggedObject>>()
    }

    #[inline]
    pub unsafe fn set_tagged_value(&self, value: TaggedUnion<JSAny, TaggedObject>, mode: WriteBarrierMode) {
        self.tagged_value.relaxed_store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn set_smi_value(&self, value: TaggedSmi) {
        self.tagged_value.relaxed_store(
            self.p().cast(),
            TaggedUnion::<JSAny, TaggedObject>::from_tagged_smi(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn clear_tagged_value(&self) {
        self.set_tagged_value(TaggedUnion::from_tagged_smi(Smi::from_int(0)), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    // DCHECK_EQ(state(), kFloat64);
    pub unsafe fn float64_value(&self) -> f64 { self.double_value.value() }

    #[inline]
    pub unsafe fn set_float64_value(&self, value: f64) { self.double_value.set_value(value); }

    #[inline]
    // DCHECK_EQ(state(), kInt32);
    pub unsafe fn int32_value(&self) -> i32 { *self.double_value.p().cast::<i32>() }

    #[inline]
    pub unsafe fn set_int32_value(&self, value: i32) { *self.double_value.p().cast::<i32>().m() = value; }
}

impl ScriptContextTable {
    pub unsafe fn make(isolate: Ptr<Isolate>, capacity: u32, allocation: AllocationType) -> Handle_2<Self> {
        // DCHECK_LE(capacity, kMaxCapacity);
        let names = HashTable::<NameToIndexHashTable, NameToIndexShape>::make(
            isolate,
            16,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = TaggedArrayBase::<Self, Context, HeapObject>::allocate::<{ Self::MAP_ROOT_INDEX as u16 }>(
            isolate,
            capacity,
            no_gc.p(),
            allocation,
            AllocationHint::new(),
        );
        result.set_length(0, RELEASE_STORE);
        result.set_names_to_context_index(names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

/// Adds local names from `script_context` to the hash table.
pub unsafe fn add_local_names_from_context(
    isolate: Ptr<Isolate>,
    mut names_table: Handle_2<NameToIndexHashTable>,
    script_context: DirectHandle<Context>,
    ignore_duplicates: bool,
    script_context_index: i32,
) -> Handle_2<NameToIndexHashTable> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let scope_info = <DirectHandle<ScopeInfo>>::with_object(script_context.scope_info(), isolate);
    let local_count = scope_info.context_local_count();
    names_table = HashTable::<NameToIndexHashTable, NameToIndexShape>::ensure_capacity::<_, 0>(
        isolate,
        names_table,
        local_count,
        AllocationType::Young,
    );
    let range = ScopeInfo::iterate_local_names(scope_info);
    let begin = range.begin();
    let end = range.end();
    while ne(begin, end) {
        'next: {
            let it = begin.deref();
            let name = <DirectHandle<Name>>::with_object(<Tagged<Name>>::from_tagged(it.name()), isolate);
            if ignore_duplicates {
                let hash = NameToIndexShape::hash(roots, name.deref()) as i32;
                if names_table.find_entry_read_only_roots::<Tagged<Name>, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }, { NameToIndexShape::MATCH_NEEDS_HOLE_CHECK }, NameToIndexShape>(roots, name.deref(), hash).is_found() {
                    break 'next;
                }
            }
            names_table = NameToIndexHashTable::add::<_, 0>(isolate, names_table, name, script_context_index);
        }
        begin.inc();
    }
    names_table
}

impl ScriptContextTable {
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        table: Handle_2<Self>,
        script_context: DirectHandle<Context>,
        ignore_duplicates: bool,
    ) -> Handle_2<Self> {
        // DCHECK(script_context->is_script_context());
        let old_length = *Ptr::to(&mut table.length(ACQUIRE_LOAD)).value_move();
        let new_length = old_length.wrapping_add(1);
        let mut result = table;
        let old_capacity = *Ptr::to(&mut table.capacity()).value_move();
        rt::dcheck!(old_length <= old_capacity);
        if old_length == old_capacity {
            let new_capacity =
                TaggedArrayBase::<Self, Context, HeapObject>::new_capacity_for_index(old_length, old_capacity);
            let new_table = Self::make(isolate, new_capacity, AllocationType::Young);
            new_table.set_length(old_length, RELEASE_STORE);
            new_table
                .set_names_to_context_index(table.names_to_context_index(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            TaggedArrayBase::<Self, Context, HeapObject>::copy_elements(
                isolate,
                new_table.deref(),
                0,
                table.deref(),
                0,
                old_length,
                DEFAULT_MODE,
            );
            result = new_table;
        }
        let mut names_table = Handle_2::with_object(result.names_to_context_index(), isolate);
        names_table =
            add_local_names_from_context(isolate, names_table, script_context, ignore_duplicates, old_length as i32);
        result.set_names_to_context_index(names_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_value_release_store_tag(old_length, script_context.deref(), RELEASE_STORE, DEFAULT_MODE);
        result.set_length(new_length, RELEASE_STORE);
        result
    }
}

impl Context {
    pub unsafe fn function_map_index(kind: FunctionKind, has_shared_name: bool) -> i32 {
        if is_class_constructor(kind) {
            // Like the function map, but with no 'name' accessor. 'name'
            // needs to be the last property and it is added during instantiation,
            // in case a static property with the same name exists"
            return ContextField::CLASS_FUNCTION_MAP_INDEX as i32;
        }
        let base: i32 = if is_generator_function(kind) {
            const {
                assert!(
                    ContextField::GENERATOR_FUNCTION_MAP_INDEX as i32 + 1
                        == ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32
                )
            };
            const {
                assert!(
                    ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32 + 1
                        == ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32
                )
            };
            (if is_async_function(kind) {
                ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX
            } else {
                ContextField::GENERATOR_FUNCTION_MAP_INDEX
            }) as i32
        } else if is_async_function(kind) || is_module_with_top_level_await(kind) {
            const {
                assert!(
                    ContextField::ASYNC_FUNCTION_MAP_INDEX as i32 + 1
                        == ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32
                )
            };
            ContextField::ASYNC_FUNCTION_MAP_INDEX as i32
        } else if is_function_without_prototype(kind) {
            const {
                assert!(
                    ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32 + 1
                        == ContextField::METHOD_WITH_NAME_MAP_INDEX as i32
                )
            };
            ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32
        } else {
            const {
                assert!(
                    ContextField::FUNCTION_MAP_INDEX as i32 + 1 == ContextField::FUNCTION_WITH_NAME_MAP_INDEX as i32
                )
            };
            ContextField::FUNCTION_MAP_INDEX as i32
        };
        let offset = !has_shared_name as i32;
        rt::dcheck!(0 == (offset & !1));
        base.wrapping_add(offset)
    }

    /// Initializes the variable slots of the context. Lexical variables that need
    /// initialization are filled with the hole.
    pub unsafe fn initialize(&self, isolate: Ptr<Isolate>) {
        let scope_info = self.scope_info();
        let header = scope_info.context_header_length();
        let mut var: i32 = 0;
        while var < scope_info.context_local_count() {
            if matches!(scope_info.context_local_init_flag(var), InitializationFlag::NeedsInitialization) {
                self.set(
                    header.wrapping_add(var),
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).tdz_hole_value().base.base.base,
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            var += 1;
        }
    }
}

impl ScriptContextTable {
    /// Lookup a variable `name` in a ScriptContextTable.
    /// If it returns true, the variable is found and `result` contains
    /// valid information about its location.
    /// If it returns false, `result` is untouched.
    pub unsafe fn lookup(&self, name: DirectHandle<String>, result: Ptr<VariableLookupResult>) -> bool {
        let int_index = self.names_to_context_index().lookup(Tagged::from_tagged(name.deref()));
        if int_index == -1 {
            return false;
        }
        rt::dcheck!(0 <= int_index);
        let index = int_index as u32;
        // DCHECK_LT(index, length(ACQUIRE_LOAD).value());
        let context = self.get(index);
        // DCHECK(context->is_script_context());
        let slot_index = context.scope_info().context_slot_index_with_lookup_result(name.deref(), result);
        if slot_index < 0 {
            return false;
        }
        result.m().context_index = index;
        result.m().slot_index = slot_index;
        true
    }
}

impl Context {
    pub unsafe fn is_declaration_context(&self) -> bool {
        if self.is_function_context()
            || is_heap_object::<NativeContext, CastTraitsNativeContext>(self.p().cast())
            || self.is_script_context()
            || self.is_module_context()
        {
            return true;
        }
        if self.is_eval_context() {
            return matches!(self.scope_info().language_mode(), LanguageMode::Strict);
        }
        if !self.is_block_context() {
            return false;
        }
        self.scope_info().is_declaration_scope()
    }

    /// Get the context where var declarations will be hoisted to, which
    /// may be the context itself.
    pub unsafe fn declaration_context(&self) -> Tagged<Self> {
        let mut current = Tagged::from_ptr(self.p());
        while !current.is_declaration_context() {
            current = current.previous();
        }
        current
    }

    /// Get the next closure's context on the context chain.
    pub unsafe fn closure_context(&self) -> Tagged<Self> {
        let mut current = Tagged::from_ptr(self.p());
        while !current.is_function_context()
            && !current.is_script_context()
            && !current.is_module_context()
            && !is_native_context_heap_object(current.base)
            && !current.is_eval_context()
        {
            current = current.previous();
        }
        current
    }

    pub unsafe fn extension_object(&self) -> Tagged<JSObject> {
        // DCHECK(Is<NativeContext>(this) || is_function_context() || is_block_context() || is_eval_context() ||
        //     is_catch_context());
        let object = self.extension();
        if is_undefined(object) {
            return Tagged::new();
        }
        // DCHECK(is_js_context_extension_object(object) || (Is<NativeContext>(this) && is_js_global_object(object)));
        cast::<JSObject, HeapObject, _, _>(object)
    }

    pub unsafe fn extension_receiver(&self) -> Tagged<JSReceiver> {
        // DCHECK(Is<NativeContext>(this) || is_with_context() || is_eval_context() || is_function_context() ||
        //     is_block_context());
        if self.is_with_context() {
            cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(self.extension())
        } else {
            <Tagged<JSReceiver>>::from_tagged(self.extension_object())
        }
    }

    /// Find the module context (assuming there is one) and return the associated
    /// module object.
    pub unsafe fn module(&self) -> Tagged<SourceTextModule> {
        let mut current = Tagged::from_ptr(self.p());
        while !current.is_module_context() {
            current = current.previous();
        }
        cast::<SourceTextModule, HeapObject, _, _>(current.extension())
    }

    /// Get the script context by traversing the context chain.
    pub unsafe fn script_context(&self) -> Tagged<Self> {
        let mut current = Tagged::from_ptr(self.p());
        while !current.is_script_context() {
            current = current.previous();
        }
        current
    }
}

/// Lookups a property in an object environment, taking the unscopables into
/// account. This is used For HasBinding spec algorithms for ObjectEnvironment.
pub unsafe fn unscopable_lookup(it: Ptr<LookupIterator>, is_with_context: bool) -> Maybe<bool> {
    let isolate = it.isolate();
    let found = JSReceiver::has_property(it);
    if !is_with_context || found.is_nothing() || !found.from_just() {
        return found;
    }
    let mut unscopables = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        unscopables.p(),
        JSReceiver::get_property(
            isolate,
            cast::<JSReceiver, JSAny, _, _>(it.get_receiver()),
            DirectHandle::from_handle_symbol(isolate.factory().unscopables_symbol())
        )
    );
    if !is_js_receiver(unscopables.deref_object()) {
        return just(true);
    }
    let mut blocklist = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        blocklist.p(),
        JSReceiver::get_property(isolate, cast::<JSReceiver, Object, _, _>(unscopables), it.name())
    );
    just(!Object::boolean_value(blocklist.deref_object(), isolate))
}

pub unsafe fn get_attributes_for_mode(mode: VariableMode) -> PropertyAttributes {
    rt::dcheck!(is_serializable_variable_mode(mode));
    if is_immutable_lexical_or_private_variable_mode(mode) { READ_ONLY } else { NONE }
}

impl Context {
    /// Lookup the slot called name, starting with the current context.
    /// There are three possibilities:
    ///
    /// 1) result->IsContext():
    ///    The binding was found in a context.  *index is always the
    ///    non-negative slot index.  *attributes is NONE for var and let
    ///    declarations, READ_ONLY for const declarations (never ABSENT).
    ///
    /// 2) result->is_js_object():
    ///    The binding was found as a named property in a context extension
    ///    object (i.e., was introduced via eval), as a property on the subject
    ///    of with, or as a property of the global object.  *index is -1 and
    ///    *attributes is not ABSENT.
    ///
    /// 3) result->is_module():
    ///    The binding was found in module imports or exports.
    ///     *attributes is never ABSENT. imports are READ_ONLY.
    ///
    /// 4) result.is_null():
    ///    There was no binding found, *index is always -1 and *attributes is
    ///    always ABSENT.
    pub unsafe fn lookup(
        mut context: Handle_2<Self>,
        name: Handle_2<String>,
        flags: ContextLookupFlags,
        index: Ptr<i32>,
        attributes: Ptr<PropertyAttributes>,
        init_flag: Ptr<InitializationFlag>,
        variable_mode: Ptr<VariableMode>,
        is_sloppy_function_name: Ptr<bool>,
    ) -> Handle<Object> {
        let isolate = Isolate::Current();
        let follow_context_chain = (flags as i32 & ContextLookupFlags::FOLLOW_CONTEXT_CHAIN as i32) != 0;
        let mut has_seen_debug_evaluate_context = false;
        *index.m() = Self::NOT_FOUND;
        *attributes.m() = ABSENT;
        *init_flag.m() = InitializationFlag::CreatedInitialized;
        *variable_mode.m() = VariableMode::Var;
        if !is_sloppy_function_name.is_null() {
            *is_sloppy_function_name.m() = false;
        }
        if FlagValues::TRACE_CONTEXTS.to_value() {
            printf(c"Context::Lookup(".p(), rt::va!());
            short_print(name.deref().base.base, *stdout.p());
            printf(c")\n".p(), rt::va!());
        }
        'outer: loop {
            'next: {
                if FlagValues::TRACE_CONTEXTS.to_value() {
                    printf(c" - looking in context %p".p(), rt::va!(Ptr::new(context.ptr() as *mut rt::c_void)));
                    if context.is_script_context() {
                        printf(c" (script context)".p(), rt::va!());
                    }
                    if is_native_context_heap_object(context.deref().base) {
                        printf(c" (native context)".p(), rt::va!());
                    }
                    if context.is_debug_evaluate_context() {
                        printf(c" (debug context)".p(), rt::va!());
                    }
                    printf(c"\n".p(), rt::va!());
                }
                // 1. Check global objects, subjects of with, and extension objects.
                // DCHECK_IMPLIES(context->is_eval_context() && context->has_extension(), is_the_hole(context->extension()));
                if (is_native_context_heap_object(context.deref().base)
                    || context.is_with_context()
                    || context.is_function_context()
                    || context.is_block_context())
                    && context.has_extension()
                    && !context.extension_receiver().base.is_null()
                {
                    let object = Handle_2::with_object(context.extension_receiver(), isolate);
                    if is_native_context_heap_object(context.deref().base) {
                        if FlagValues::TRACE_CONTEXTS.to_value() {
                            printf(c" - trying other script contexts\n".p(), rt::va!());
                        }
                        // Try other script contexts.
                        let script_contexts = context.native_context().script_context_table();
                        let mut r = rt::room!(VariableLookupResult);
                        if script_contexts.lookup(DirectHandle::from_handle(name), r.p()) {
                            let script_context = script_contexts.get(r.context_index);
                            if FlagValues::TRACE_CONTEXTS.to_value() {
                                printf(
                                    c"=> found property in script context %d: %p\n".p(),
                                    rt::va!(
                                        r.context_index,
                                        Ptr::new(script_context.base.base.ptr() as *mut rt::c_void)
                                    ),
                                );
                            }
                            *index.m() = r.slot_index;
                            *variable_mode.m() = r.mode;
                            *init_flag.m() = r.init_flag;
                            *attributes.m() = get_attributes_for_mode(r.mode);
                            return Handle::from_handle(handle::<_, Handle_2<Self>>(script_context, isolate));
                        }
                    }
                    // Context extension objects needs to behave as if they have no
                    // prototype.  So even if we want to follow prototype chains, we need
                    // to only do a local lookup for context extension objects.
                    let maybe: Maybe<u32> = if (flags as i32 & ContextLookupFlags::FOLLOW_PROTOTYPE_CHAIN as i32) == 0
                        || is_js_context_extension_object_heap_object(object.deref().base)
                    {
                        JSReceiver::get_own_property_attributes(
                            isolate,
                            DirectHandle::from_handle(object),
                            DirectHandle::from_handle_string(name),
                        )
                    } else {
                        // A with context will never bind "this", but debug-eval may look into
                        // a with context when resolving "this". Other synthetic variables such
                        // as new.target may be resolved as VariableMode::DynamicLocal due to
                        // bug v8:5405 , skipping them here serves as a workaround until a more
                        // thorough fix can be applied.
                        // TODO(v8:5405): Replace this check with a DCHECK when resolution of
                        // of synthetic variables does not go through this code path.
                        if ScopeInfo::variable_is_synthetic(name.deref()) {
                            just(ABSENT)
                        } else {
                            rt::local!(
                                it = LookupIterator::construct_with_lookup_start_object(
                                    isolate,
                                    DirectHandle::from_handle_js_receiver(object),
                                    DirectHandle::from_handle_string(name),
                                    DirectHandle::from_handle_js_receiver(object),
                                    LookupIteratorConfiguration::DEFAULT
                                )
                            );
                            let found = unscopable_lookup(it, context.is_with_context());
                            if found.is_nothing() {
                                nothing::<PropertyAttributes>()
                            } else {
                                // Luckily, consumers of |maybe| only care whether the property
                                // was absent or not, so we can return a dummy |NONE| value
                                // for its attributes when it was present.
                                just::<PropertyAttributes>(if found.from_just() { NONE } else { ABSENT })
                            }
                        }
                    };
                    if maybe.is_nothing() {
                        return Handle::new();
                    }
                    rt::dcheck!(!isolate.has_exception());
                    *attributes.m() = maybe.from_just();
                    if maybe.from_just() != ABSENT {
                        if FlagValues::TRACE_CONTEXTS.to_value() {
                            printf(
                                c"=> found property in context object %p\n".p(),
                                rt::va!(Ptr::new(object.ptr() as *mut rt::c_void)),
                            );
                        }
                        return Handle::from_handle(object);
                    }
                }
                // 2. Check the context proper if it has slots.
                if context.is_function_context()
                    || context.is_block_context()
                    || context.is_script_context()
                    || context.is_eval_context()
                    || context.is_module_context()
                    || context.is_catch_context()
                {
                    // Use serialized scope information of functions and blocks to search
                    // for the context index.
                    let scope_info = context.scope_info();
                    let mut lookup_result = rt::room!(VariableLookupResult);
                    let slot_index = scope_info.context_slot_index_with_lookup_result(name.deref(), lookup_result.p());
                    rt::dcheck!(slot_index < 0 || slot_index >= ContextField::MIN_CONTEXT_SLOTS as i32);
                    if slot_index >= 0 {
                        // Re-direct lookup to the ScriptContextTable in case we find a hole in
                        // a REPL script context. REPL scripts allow re-declaration of
                        // script-level let bindings. The value itself is stored in the script
                        // context of the first script that declared a variable, all other
                        // script contexts will contain 'the hole' for that particular name.
                        if scope_info.is_repl_mode_scope() && context.is_element_tdz_hole(slot_index) {
                            context = Handle_2::with_object(context.previous(), isolate);
                            break 'next;
                        }
                        if FlagValues::TRACE_CONTEXTS.to_value() {
                            printf(
                                c"=> found local in context slot %d (mode = %hhu)\n".p(),
                                rt::va!(slot_index, lookup_result.mode as i32),
                            );
                        }
                        *index.m() = slot_index;
                        *variable_mode.m() = lookup_result.mode;
                        *init_flag.m() = lookup_result.init_flag;
                        *attributes.m() = get_attributes_for_mode(lookup_result.mode);
                        return Handle::from_handle(context);
                    }
                    // Check the slot corresponding to the intermediate context holding
                    // only the function name variable. It's conceptually (and spec-wise)
                    // in an outer scope of the function's declaration scope.
                    if follow_context_chain && context.is_function_context() {
                        let function_index = scope_info.function_context_slot_index_with_name(name.deref());
                        if function_index >= 0 {
                            if FlagValues::TRACE_CONTEXTS.to_value() {
                                printf(
                                    c"=> found intermediate function in context slot %d\n".p(),
                                    rt::va!(function_index),
                                );
                            }
                            *index.m() = function_index;
                            *attributes.m() = READ_ONLY;
                            *init_flag.m() = InitializationFlag::CreatedInitialized;
                            *variable_mode.m() = VariableMode::Const;
                            if !is_sloppy_function_name.is_null() && is_sloppy(scope_info.language_mode()) {
                                *is_sloppy_function_name.m() = true;
                            }
                            return Handle::from_handle(context);
                        }
                    }
                    // Lookup variable in module imports and exports.
                    if context.is_module_context() {
                        let mut mode = VariableMode::Let;
                        let mut flag = InitializationFlag::NeedsInitialization;
                        let mut maybe_assigned_flag = MaybeAssignedFlag::NotAssigned;
                        let cell_index = scope_info.module_index(
                            name.deref(),
                            mode.p(),
                            flag.p(),
                            maybe_assigned_flag.p(),
                            Ptr::null(),
                        );
                        if cell_index != 0 {
                            if FlagValues::TRACE_CONTEXTS.to_value() {
                                printf(c"=> found in module imports or exports\n".p(), rt::va!());
                            }
                            *index.m() = cell_index;
                            *variable_mode.m() = mode;
                            *init_flag.m() = flag;
                            *attributes.m() = if matches!(
                                SourceTextModuleDescriptor::get_cell_index_kind(cell_index),
                                CellIndexKind::Export
                            ) {
                                get_attributes_for_mode(mode)
                            } else {
                                READ_ONLY
                            };
                            return Handle::from_handle(handle::<_, Handle_2<SourceTextModule>>(
                                context.module(),
                                isolate,
                            ));
                        }
                    }
                } else if context.is_debug_evaluate_context() {
                    has_seen_debug_evaluate_context = true;
                    // Check materialized locals.
                    let ext = context.get(ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD);
                    if is_js_receiver(ext) {
                        let extension =
                            Handle_2::with_object(cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(ext), isolate);
                        rt::local!(
                            it = LookupIterator::construct_with_lookup_start_object(
                                isolate,
                                DirectHandle::from_handle_js_receiver(extension),
                                DirectHandle::from_handle_string(name),
                                DirectHandle::from_handle_js_receiver(extension),
                                LookupIteratorConfiguration::DEFAULT
                            )
                        );
                        let found = JSReceiver::has_property(it);
                        if found.is_nothing() {
                            return Handle::new();
                        }
                        if found.from_just() {
                            *attributes.m() = NONE;
                            return Handle::from_handle(extension);
                        }
                    }
                    // Check the original context, but do not follow its context chain.
                    let obj = context.get(ContextField::WRAPPED_CONTEXT_INDEX as i32, RELAXED_LOAD);
                    if is_context(obj) {
                        let wrapped_context =
                            Handle_2::with_object(cast::<Self, Object, _, Tagged<Self>>(obj), isolate);
                        let result = Self::lookup(
                            wrapped_context,
                            name,
                            ContextLookupFlags::DONT_FOLLOW_CHAINS,
                            index,
                            attributes,
                            init_flag,
                            variable_mode,
                            is_sloppy_function_name,
                        );
                        if !result.is_null() {
                            return result;
                        }
                        // The lookup in the wrapped context can throw, e.g. when the subject
                        // of a with statement is a proxy or a deferred module namespace. Stop
                        // walking the context chain instead of continuing with an exception
                        // pending.
                        if isolate.has_exception() {
                            if FlagValues::TRACE_CONTEXTS.to_value() {
                                printf(c" - name lookup causes exception. Aborting.\n".p(), rt::va!());
                            }
                            return Handle::new();
                        }
                        if follow_context_chain && wrapped_context.is_function_context() {
                            let function_index =
                                wrapped_context.scope_info().function_context_slot_index_with_name(name.deref());
                            if function_index >= 0 {
                                if FlagValues::TRACE_CONTEXTS.to_value() {
                                    printf(
                                        c"=> found intermediate function in context slot %d\n".p(),
                                        rt::va!(function_index),
                                    );
                                }
                                *index.m() = function_index;
                                *attributes.m() = READ_ONLY;
                                *init_flag.m() = InitializationFlag::CreatedInitialized;
                                *variable_mode.m() = VariableMode::Const;
                                if !is_sloppy_function_name.is_null()
                                    && is_sloppy(wrapped_context.scope_info().language_mode())
                                {
                                    *is_sloppy_function_name.m() = true;
                                }
                                return Handle::from_handle(wrapped_context);
                            }
                        }
                    }
                }
                // 3. Prepare to continue with the previous (next outermost) context.
                if is_native_context_heap_object(context.deref().base) {
                    break 'outer;
                }
                // In case we saw any DebugEvaluateContext, we'll need to check the block
                // list before we can advance to properly "shadow" stack-allocated
                // variables.
                // Note that this implicitly skips the block list check for the
                // "wrapped" context lookup for DebugEvaluateContexts. In that case
                // `has_seen_debug_evaluate_context` will always be false.
                if has_seen_debug_evaluate_context
                    && is_ephemeron_hash_table(isolate.heap_mut().locals_block_list_cache())
                {
                    let scope_info =
                        direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(context.scope_info(), isolate);
                    let maybe_outer_block_list = isolate.locals_block_list_cache_get(scope_info);
                    if !is_the_hole_tagged(maybe_outer_block_list.base)
                        && cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_outer_block_list)
                            .has(isolate, DirectHandle::from_handle(name))
                    {
                        if FlagValues::TRACE_CONTEXTS.to_value() {
                            printf(c" - name is blocklisted. Aborting.\n".p(), rt::va!());
                        }
                        break 'outer;
                    }
                }
                context = Handle_2::with_object(context.previous(), isolate);
            }
            if !follow_context_chain {
                break;
            }
        }
        if FlagValues::TRACE_CONTEXTS.to_value() {
            printf(c"=> no property/slot found\n".p(), rt::va!());
        }
        Handle::null()
    }
}

pub unsafe fn double_fits_in_int32(value: f64) -> optional_2<i32> {
    let int32_min: f64 = -2147483648.0;
    let int32_max: f64 = 2147483647.0;
    // Check -0.0 first.
    if value == 0.0 && signbit_f64(value) {
        return optional_2::new();
    }
    let trunc_value: f64 = rt::math::trunc(value);
    if int32_min <= value && value <= int32_max && value == trunc_value {
        return optional_2::from_value(rt::f64_to_i32(trunc_value));
    }
    optional_2::new()
}

#[inline(always)]
pub unsafe fn is_empty_dependent_code(value: Tagged<DependentCode>, isolate: Ptr<Isolate>) -> bool {
    value
        .base
        .base
        .eq(DependentCode::empty_dependent_code(Ptr::to(&mut ReadOnlyRoots::from_isolate(isolate))).base.base)
}

#[inline(always)]
pub unsafe fn notify_context_cell_state_will_change(cell: DirectHandle<ContextCell>, isolate: Ptr<Isolate>) {
    if !is_empty_dependent_code(cell.dependent_code(), isolate) {
        DependentCode::deoptimize_dependency_groups_tagged_context_cell(
            isolate,
            cell.deref(),
            Flags::from_flag(DependentCode::CONTEXT_CELL_CHANGED_GROUP),
        );
    }
}

#[inline(always)]
pub unsafe fn transition_context_cell_to_untagged(number: Tagged<HeapNumber>, cell: DirectHandle<ContextCell>) {
    let double_value = number.value();
    let int32_value = double_fits_in_int32(double_value);
    if int32_value.to_bool() {
        cell.set_int32_value(*int32_value.deref_mut());
        cell.set_state(ContextCellState::Int32);
    } else {
        cell.set_float64_value(double_value);
        cell.set_state(ContextCellState::Float64);
    }
}

impl Context {
    pub unsafe fn get_context(
        context: DirectHandle<Self>,
        index: i32,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(handle::<_, Handle<Object>>(
            context.get(index, RELAXED_LOAD),
            isolate,
        ));
        rt::dcheck!(!is_the_hole_object(value.deref_object()));
        if is_tdz_hole_object(value.deref_object())
            || !is_direct_handle::<
                _,
                _,
                TaggedObject,
                CastTraitsImpl<ContextCell>,
                CastTraitsContextCell,
                CastTraitsContextCell,
                (),
                _,
                _,
            >(value)
        {
            return value;
        }
        // DCHECK(context->has_context_cells());
        let cell = cast::<ContextCell, Object, _, DirectHandle<ContextCell>>(value);
        match cell.state() {
            ContextCellState::Const | ContextCellState::Smi => {
                DirectHandle::<Object, Handle<Object>>::from_handle_js_any(handle(cell.tagged_value(), isolate))
            }
            ContextCellState::Int32 => {
                if Smi::is_valid(cell.int32_value()) {
                    return DirectHandle::from_handle_smi(handle(Smi::from_int(cell.int32_value()), isolate));
                }
                DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                    isolate.factory().new_heap_number_young(cell.int32_value() as f64),
                )
            }
            ContextCellState::Float64 => DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                isolate.factory().new_heap_number_young(cell.float64_value()),
            ),
            ContextCellState::Detached => unreachable!(),
        }
    }

    pub unsafe fn set_context(
        context: DirectHandle<Self>,
        index: i32,
        new_value: DirectHandle<Object, Handle<Object>>,
        isolate: Ptr<Isolate>,
    ) {
        let old_value =
            DirectHandle::<Object, Handle<Object>>::with_object_object(context.get(index, RELAXED_LOAD), isolate);
        rt::dcheck!(!is_the_hole_object(old_value.deref_object()));
        rt::dcheck!(!is_the_hole_object(new_value.deref_object()));
        if !context.has_context_cells() {
            context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        }
        if is_tdz_hole_object(old_value.deref_object()) {
            // Setting the initial value.
            let cell =
                isolate.factory().new_context_cell(cast::<JSAny, Object, _, _>(new_value), AllocationType::Young);
            context.set(
                index,
                TaggedObject::from_tagged_impl(cell.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        if !is_direct_handle::<
            _,
            _,
            TaggedObject,
            CastTraitsImpl<ContextCell>,
            CastTraitsContextCell,
            CastTraitsContextCell,
            (),
            _,
            _,
        >(old_value)
        {
            context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        }
        if is_undefined_context_cell(old_value.deref_object()) {
            if is_undefined_object(new_value.deref_object()) {
                return;
            }
            if is_tdz_hole_object(new_value.deref_object()) {
                // This can happened in let-variable in function contexts.
                context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                return;
            }
            let cell =
                isolate.factory().new_context_cell(cast::<JSAny, Object, _, _>(new_value), AllocationType::Young);
            context.set(
                index,
                TaggedObject::from_tagged_impl(cell.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let cell = cast::<ContextCell, Object, _, DirectHandle<ContextCell>>(old_value);
        match cell.state() {
            ContextCellState::Const => {
                // If we are assigning the same value, the property won't change.
                if cell.tagged_value().eq(new_value.deref_object().base) {
                    return;
                }
                // If both values are HeapNumbers with the same double value, the property
                // won't change either.
                if is_union_tagged::<HeapNumber, _, _, CastTraitsHeapNumber, _>(cell.tagged_value())
                    && is::<
                        Object,
                        _,
                        CastTraitsImpl<HeapNumber>,
                        CastTraitsHeapNumber,
                        (),
                        _,
                        CastTraitsHeapNumber,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(new_value.deref_object())
                {
                    let old_number = cast::<HeapNumber, JSAny, _, Tagged<HeapNumber>>(cell.tagged_value()).value();
                    let new_number =
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(new_value.deref_object()).value();
                    if old_number == new_number && old_number != 0.0 {
                        return;
                    }
                }
                notify_context_cell_state_will_change(cell, isolate);
                if is::<Object, _, CastTraitsImpl<Smi>, CastTraitsSmi, (), _, CastTraitsSmi, (), _, _, _, _>(
                    new_value.deref_object(),
                ) {
                    cell.set_smi_value(cast::<Smi, Object, _, _>(new_value.deref_object()));
                    cell.set_state(ContextCellState::Smi);
                } else if is_heap_number(new_value.deref_object()) {
                    transition_context_cell_to_untagged(
                        cast::<HeapNumber, Object, _, _>(new_value.deref_object()),
                        cell,
                    );
                    cell.clear_tagged_value();
                } else {
                    context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    cell.clear_tagged_value();
                    cell.set_state(ContextCellState::Detached);
                }
            }
            ContextCellState::Smi => {
                if HeapObject::is_smi_object(new_value.deref_object()) {
                    cell.set_smi_value(cast::<Smi, Object, _, _>(new_value.deref_object()));
                    cell.set_state(ContextCellState::Smi);
                } else {
                    notify_context_cell_state_will_change(cell, isolate);
                    if is_heap_number(new_value.deref_object()) {
                        transition_context_cell_to_untagged(
                            cast::<HeapNumber, Object, _, _>(new_value.deref_object()),
                            cell,
                        );
                    } else {
                        context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                        cell.set_state(ContextCellState::Detached);
                    }
                    cell.clear_tagged_value();
                }
            }
            ContextCellState::Int32 => {
                if HeapObject::is_smi_object(new_value.deref_object()) {
                    cell.set_int32_value(cast::<Smi, Object, _, TaggedSmi>(new_value.deref_object()).value());
                    cell.set_state(ContextCellState::Int32);
                } else if is_heap_number(new_value.deref_object()) {
                    let double_value =
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(new_value.deref_object()).value();
                    let int32_value = double_fits_in_int32(double_value);
                    if int32_value.to_bool() {
                        cell.set_int32_value(*int32_value.deref_mut());
                        cell.set_state(ContextCellState::Int32);
                    } else {
                        notify_context_cell_state_will_change(cell, isolate);
                        cell.set_float64_value(double_value);
                        cell.set_state(ContextCellState::Float64);
                    }
                } else {
                    notify_context_cell_state_will_change(cell, isolate);
                    context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    cell.set_state(ContextCellState::Detached);
                }
            }
            ContextCellState::Float64 => {
                if HeapObject::is_smi_object(new_value.deref_object()) {
                    cell.set_float64_value(cast::<Smi, Object, _, TaggedSmi>(new_value.deref_object()).value() as f64);
                    cell.set_state(ContextCellState::Float64);
                } else if is_heap_number(new_value.deref_object()) {
                    cell.set_float64_value(
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(new_value.deref_object()).value(),
                    );
                    cell.set_state(ContextCellState::Float64);
                } else {
                    notify_context_cell_state_will_change(cell, isolate);
                    context.set(index, new_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    cell.set_state(ContextCellState::Detached);
                }
            }
            ContextCellState::Detached => {
                unreachable!();
            }
        }
    }
}

impl NativeContext {
    pub unsafe fn has_template_literal_object(&self, array: Tagged<JSArray>) -> bool {
        array.map().base.base.eq(self.js_array_template_literal_object_map().base.base)
    }
}

impl Context {
    pub unsafe fn error_message_for_code_generation_from_strings(&self) -> Handle<Object> {
        let isolate = Isolate::Current();
        let result = Handle::<Object>::with_object_object(self.error_message_for_code_gen_from_strings(), isolate);
        if !is_undefined_object(result.deref_object()) {
            return result;
        }
        Handle::from_handle(isolate.factory().new_string_from_static_chars::<57>(
            Ptr::new(rt::literal(b"Code generation from strings disallowed for this context\0")),
            AllocationType::Young,
        ))
    }

    pub unsafe fn error_message_for_wasm_code_generation(&self) -> DirectHandle<Object, Handle<Object>> {
        let isolate = Isolate::Current();
        let result =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self.error_message_for_wasm_code_gen(), isolate);
        if !is_undefined_object(result.deref_object()) {
            return result;
        }
        DirectHandle::from_handle_string(isolate.factory().new_string_from_static_chars::<44>(
            Ptr::new(rt::literal(b"Wasm code generation disallowed by embedder\0")),
            AllocationType::Young,
        ))
    }

    pub unsafe fn set_extension(&self, object: TaggedHeapObject, mode: WriteBarrierMode) {
        // DCHECK(scope_info()->has_context_extension_slot());
        self.set(ContextField::EXTENSION_INDEX as i32, TaggedObject::from_tagged_impl(object.base), mode);
    }
}

impl NativeContext {
    pub unsafe fn reset_errors_thrown(&self) { self.set_errors_thrown(Smi::from_int(0)); }

    pub unsafe fn increment_errors_thrown(&self) {
        let previous_value = self.errors_thrown().value();
        self.set_errors_thrown(Smi::from_int(previous_value.wrapping_add(1)));
    }

    pub unsafe fn get_errors_thrown(&self) -> i32 { self.errors_thrown().value() }
}

const _: () = assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2);

const _: () = assert!(ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 == 3);

const _: () = assert!(
    Context::SCOPE_INFO_OFFSET == Context::ELEMENTS_OFFSET + ContextField::SCOPE_INFO_INDEX as i32 * TAGGED_SIZE
);

const _: () =
    assert!(Context::PREVIOUS_OFFSET == Context::ELEMENTS_OFFSET + ContextField::PREVIOUS_INDEX as i32 * TAGGED_SIZE);

const _: () =
    assert!(Context::EXTENSION_OFFSET == Context::ELEMENTS_OFFSET + ContextField::EXTENSION_INDEX as i32 * TAGGED_SIZE);

const _: () = assert!(
    NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32
        == Context::ELEMENTS_OFFSET + ContextField::FIRST_WEAK_SLOT as i32 * TAGGED_SIZE
);

const _: () = assert!(
    NativeContext::MICROTASK_QUEUE_OFFSET as i32
        == Context::ELEMENTS_OFFSET + ContextField::NATIVE_CONTEXT_SLOTS as i32 * TAGGED_SIZE
);

const _: () = assert!(
    NativeContext::SIZE as i32
        == Context::ELEMENTS_OFFSET
            + ContextField::NATIVE_CONTEXT_SLOTS as i32 * TAGGED_SIZE
            + NativeContext::MICROTASK_QUEUE_SLOT_SIZE
);
