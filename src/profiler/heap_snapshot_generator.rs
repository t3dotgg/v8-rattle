// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-snapshot-generator.cc, src/profiler/heap-snapshot-generator.h

use crate::imports::strcmp;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{
    kAnyForeignExternalPointerTagRange, kAnyManagedExternalPointerTagRange, kNullAddress, kNullAddress_,
    managed_type_id,
};
use crate::include::v8_local_handle::{Local_Data, Local_Value};
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::include::v8_primitive::{
    String__ExternalStringResourceBase, String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    String__ExternalStringResourceBase_vtable,
};
use crate::include::v8_profiler::{
    ActivityControl, ActivityControl_vtable, EmbedderGraph, EmbedderGraph_Node, EmbedderGraph_Node_Detachedness,
    EmbedderGraph_Node_vtable, HeapGraphNode, HeapProfiler_ContextNameResolver,
    HeapProfiler_ContextNameResolver_vtable, OutputStream, OutputStream_WriteResult, OutputStream_vtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_8bdc;
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::span::span_i8;
use crate::lib::string::{strchr_i8_ptr_i32_83a14, string};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::ast::ast::{FunctionLiteral, VariableProxy};
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_i32_3_29, BitField_u32_0_4, BitField_u32_4_28, BitField_u8_48_8_usize, BitField_usize_0_48_usize,
    base_BitField_Type_0_3_7df2b,
};
use crate::src::base::enum_set::EnumSet_SkipRoot;
use crate::src::base::hashmap::{
    CustomMatcherHashMap, DefaultAllocationPolicy, HashMap, TemplateHashMapImpl_void_ptr_97a1,
    TemplateHashMapImpl_void_ptr_9936,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::saturated_cast_i32_1c89;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector_i32_32;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::{
    JSDispatchHandle, ReportStatisticsMode, SafeHeapObjectSize, op_eq_JSDispatchHandle_ref,
};
use crate::src::base::threaded_list::{
    ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_, UnresolvedList,
    UnresolvedList_Iterator_,
};
use crate::src::base::unique_array::UniqueArray_const_u8_ptr;
use crate::src::base::vector::ArrayVector_i8_32;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase_RelocInfo};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    GarbageCollector, HeapObjectReferenceType, PtrComprCageBase, TrustedPointerMode, garbage_collection_reason,
    heap_object_reference_type, kAcquireLoad, kNullJSDispatchHandle, kRelaxedLoad, kStartAtPrototype, kTaggedSize,
};
use crate::src::copies::base::flags::GCFlags;
use crate::src::copies::base::logging::{CmpEQImpl_i32_u32, CmpLEImpl_90f3};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_15083;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_HeapGraphEdge_ptr_ptr, __wrap_iter_const_EntryInfo_ptr, op_eq___wrap_iter_HeapGraphEdge_ptr_ptr_ref,
    op_sub_HeapGraphEdge_ptr_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_HeapEntriesAllocator, unique_ptr_Node};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Type_c62f1, optional_Tagged_NativeContext, optional_bool,
};
use crate::src::copies::lib::__utility::pair::__Cr_pair_const_void_ptr_usize_3db30;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Edge_16433, __Cr_vector_Variable_ptr_71979, vector_AllocationTraceNode_ptr, vector_EntryInfo,
    vector_EntrySourceLocation, vector_FunctionInfo_ptr, vector_Handle_Script, vector_HeapGraphEdge_ptr,
    vector_HeapStatsUpdate, vector_SourceScopeInfo, vector_SourceScopeUse, vector_TimeInterval, vector_const_i8_ptr,
    vector_pair_Global_Context_const_i8_ptr, vector_unique_ptr_Node,
};
use crate::src::copies::lib::array::{array_const_i8_ptr_13, array_const_i8_ptr_8, array_i8_64, array_u16_13, array_u16_8};
use crate::src::copies::lib::deque::{
    __deque_iterator_HeapEntry_f72d, __deque_iterator_HeapEntry_feb1, __deque_iterator_HeapGraphEdge_2df6,
    deque_HeapEntry, deque_HeapGraphEdge, op_eq___deque_iterator_HeapEntry_f72d_ref,
    op_eq___deque_iterator_HeapEntry_feb1_ref, op_eq___deque_iterator_HeapGraphEdge_2df6_ref,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_2f3f, op_eq___hash_map_iterator_2b09_ref, op_eq___hash_map_iterator_2f3f_ref,
    op_eq___hash_map_iterator_d206_ref, op_eq___hash_map_iterator_f710_ref, unordered_map_31e9, unordered_map_bb03,
    unordered_map_i32_SmallVector_i32_32, unordered_map_usize_void_ptr, unordered_map_void_ptr_usize,
};
use crate::src::copies::lib::unordered_set::unordered_set_Tagged_NativeContext_Hasher;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_34be, raw_hash_map_e786,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_746d2, container_internal_op_ne_iterator_ref_iterator_ref_c89f2,
    raw_hash_set_2ab8, raw_hash_set_3816, raw_hash_set_3816_iterator, raw_hash_set_84ce, raw_hash_set_84ce_iterator,
    raw_hash_set_9600,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_JSReceiver, DirectHandle_NativeContext, DirectHandle_Script, HandleScope, direct_handle_JSObject,
    direct_handle_JSReceiver, handle_NativeContext, handle_Script,
};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilder;
use crate::src::heap::heap::{
    EmbedderStackStateScope, Heap, HeapObjectIterator, complete_sweeping_reason, embedder_stack_state_origin, gc_flag,
    heap_iterate_roots_mode,
};
use crate::src::heap::heap_layout::{HeapLayout, TrustedHeapLayout};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::safepoint::{SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::visit_object::VisitObject;
use crate::src::numbers::conversions::{DoubleToStringView, IntToStringView};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_068c, Cast_08a9, Cast_2259, Cast_22b1, Cast_38eb, Cast_605f, Cast_65ef, Cast_9390,
    Cast_AccessorInfo_HeapObject_Tagged, Cast_AccessorPair_HeapObject_Tagged, Cast_AccessorPair_Object_Tagged,
    Cast_AllocationSite_HeapObject_Tagged, Cast_Cell_HeapObject_Tagged, Cast_ConsString_String__Tagged,
    Cast_Context_HeapObject_Tagged, Cast_CppGCManagedBase_6f1c, Cast_DescriptorArray_69b7,
    Cast_EnumCache_HeapObject_Tagged, Cast_ExternalString_HeapObject_Tagged, Cast_ExternalString_String__Tagged,
    Cast_FeedbackCell_HeapObject_Tagged, Cast_FeedbackVector_HeapObject_Tagged, Cast_FixedArray_FixedArrayBase_Tagged,
    Cast_FixedArray_HeapObject_Tagged, Cast_FixedArray_Object_Tagged, Cast_Foreign_HeapObject_Tagged,
    Cast_HeapNumber_Object_Tagged, Cast_HeapObject_HeapObject_Tagged, Cast_HeapObject_NativeContext_Tagged,
    Cast_HeapObject_Object_Tagged, Cast_JSArrayBuffer_HeapObject_Tagged, Cast_JSArray_JSObject_Tagged,
    Cast_JSBoundFunction_0737, Cast_JSFunction_HeapObject_Tagged, Cast_JSFunction_JSObject_Tagged,
    Cast_JSGlobalObject_HeapObject_Tagged, Cast_JSGlobalObject_JSObject_Tagged, Cast_JSGlobalProxy_HeapObject_Tagged,
    Cast_JSMap_HeapObject_Tagged, Cast_JSObject_HeapObject_Tagged, Cast_JSPromise_HeapObject_Tagged,
    Cast_JSRegExp_HeapObject_Tagged, Cast_JSSet_HeapObject_Tagged, Cast_JSWeakMap_HeapObject_Tagged,
    Cast_JSWeakRef_HeapObject_Tagged, Cast_JSWeakSet_HeapObject_Tagged, Cast_Map_HeapObject_Tagged,
    Cast_Name_Object_Tagged, Cast_NativeContext_Object_Handle, Cast_NativeContext_Object_Tagged,
    Cast_Number_Object_Tagged, Cast_Object_Object_Tagged, Cast_Oddball_HeapObject_Tagged,
    Cast_PropertyCell_HeapObject_Tagged, Cast_PrototypeInfo_HeapObject_Tagged, Cast_ScopeInfo_HeapObject_Tagged,
    Cast_ScopeInfo_Object_Tagged, Cast_Script_HeapObject_Tagged, Cast_SlicedString_String__Tagged,
    Cast_Smi_Object_Tagged, Cast_String__HeapObject_Tagged, Cast_String__Name_Tagged, Cast_String__Object_Tagged,
    Cast_String__Union_Smi_String__Tagged, Cast_String__c240, Cast_Symbol_HeapObject_Tagged,
    Cast_ThinString_String__Tagged, Cast_TransitionArray_76be, Cast_Tuple2_HeapObject_Tagged,
    Cast_WasmArray_HeapObject_Tagged, Cast_WasmCustomMap_HeapObject_Tagged, Cast_WasmModuleObject_51c7,
    Cast_WasmStruct_HeapObject_Tagged, Cast_WeakArrayList_HeapObject_Tagged, Cast_WeakCell_HeapObject_Tagged,
    Cast_WeakFixedArray_HeapObject_Tagged, Cast_b98b, Cast_d483, Cast_de33, Cast_e211, CheckedCast_Code_Object_Tagged,
    Is_2fe1, Is_BytecodeArray_HeapObject, Is_Code_HeapObject, Is_InstructionStream_HeapObject,
    Is_TrustedFixedArray_Object, TrustedCast_BytecodeArray_HeapObject_Tagged, TrustedCast_Code_HeapObject_Tagged,
    TrustedCast_TrustedFixedArray_Object_Tagged, TrustedCast_d4f4, TrustedCast_e47e,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKindToString, code_kind};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapObjectSlot,
    ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{Dictionary_NameDictionary_67b6, Dictionary_NumberDictionary_34b2, GlobalDictionary};
use crate::src::objects::elements_kind::ElementsKindToString;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakArrayList_c721, TaggedArrayBase_WeakFixedArray_MaybeObject,
    TaggedArrayBase_bb52, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_0777, HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9,
    HashTable_NumberDictionary_b611, ObjectHashTableBase_9f5f,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsAccessorPair, IsAccessorPair_Tagged_HeapObject,
    IsAllocationSite_Tagged_HeapObject, IsArrayBoilerplateDescription_Tagged_HeapObject, IsCell_Tagged_HeapObject,
    IsCode_Tagged_HeapObject, IsConsString, IsContext, IsContext_Tagged_HeapObject,
    IsCppGCManagedBase_Tagged_HeapObject, IsCppHeapExternalObject_Tagged_HeapObject,
    IsDescriptorArray_Tagged_HeapObject, IsEnumCache, IsEphemeronHashTable, IsExternalOneByteString_Tagged_HeapObject,
    IsExternalString_Tagged_HeapObject, IsFeedbackCell_Tagged_HeapObject, IsFeedbackVector_Tagged_HeapObject,
    IsFixedArrayExact, IsFixedArrayExact_Tagged_HeapObject, IsFixedArray_Tagged_HeapObject, IsFunctionTemplateInfo,
    IsHeapNumber_Tagged_HeapObject, IsInstructionStream, IsJSApiWrapperObject, IsJSArrayBufferView_Tagged_HeapObject,
    IsJSArrayBuffer_Tagged_HeapObject, IsJSArray_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSDisposableStackBase, IsJSFinalizationRegistry, IsJSFunction_Tagged_HeapObject,
    IsJSGeneratorObject_Tagged_HeapObject, IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy_Tagged_HeapObject,
    IsJSMap_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSPromise_Tagged_HeapObject,
    IsJSReceiver_Tagged_HeapObject, IsJSSet_Tagged_HeapObject, IsJSWeakMap_Tagged_HeapObject,
    IsJSWeakRef_Tagged_HeapObject, IsJSWeakSet_Tagged_HeapObject, IsMap, IsMap_Tagged_HeapObject, IsNameDictionary,
    IsNativeContext, IsNativeContext_Tagged_HeapObject, IsNumberDictionary, IsOddball,
    IsPropertyCell_Tagged_HeapObject, IsPrototypeInfo_Tagged_HeapObject,
    IsRegExpBoilerplateDescription_Tagged_HeapObject, IsScopeInfo, IsScopeInfo_Tagged_HeapObject,
    IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject, IsString,
    IsString_Tagged_HeapObject, IsSymbol_Tagged_HeapObject, IsThinString_Tagged_HeapObject, IsTransitionArray,
    IsTuple2_Tagged_HeapObject, IsWasmArray_Tagged_HeapObject, IsWasmCustomMap_Tagged_HeapObject,
    IsWasmInstanceObject_Tagged_HeapObject, IsWasmModuleObject_Tagged_HeapObject, IsWasmStruct_Tagged_HeapObject,
    IsWasmTypeInfo, IsWeakArrayList_Tagged_HeapObject, IsWeakCell, IsWeakFixedArray_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    ACCESSOR_INFO_TYPE, ACCESSOR_PAIR_TYPE, ACCESS_CHECK_INFO_TYPE, ALIASED_ARGUMENTS_ENTRY_TYPE, ALLOCATION_SITE_TYPE,
    ARRAY_BOILERPLATE_DESCRIPTION_TYPE, ARRAY_LIST_TYPE, ASYNC_GENERATOR_REQUEST_TYPE, ASYNC_RESUME_TASK_TYPE,
    ATOM_REG_EXP_DATA_TYPE, AWAIT_CONTEXT_TYPE, BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, BIG_INT_BASE_TYPE, BLOCK_CONTEXT_TYPE, BREAK_POINT_INFO_TYPE,
    BREAK_POINT_TYPE, BYTECODE_ARRAY_TYPE, BYTECODE_WRAPPER_TYPE, BYTE_ARRAY_TYPE, CALLABLE_TASK_TYPE,
    CALLBACK_TASK_TYPE, CALL_SITE_INFO_TYPE, CATCH_CONTEXT_TYPE, CELL_TYPE, CLASS_BOILERPLATE_TYPE,
    CLASS_POSITIONS_TYPE, CLOSURE_FEEDBACK_CELL_ARRAY_TYPE, CODE_TYPE, CODE_WRAPPER_TYPE, CONS_ONE_BYTE_STRING_TYPE,
    CONS_TWO_BYTE_STRING_TYPE, CONTEXT_CELL_TYPE, COVERAGE_INFO_TYPE, CPP_GCMANAGED_BASE_TYPE,
    CPP_HEAP_EXTERNAL_OBJECT_TYPE, DEBUG_EVALUATE_CONTEXT_TYPE, DEBUG_INFO_TYPE, DEBUG_SCRIPT_SCOPE_INFO_TYPE,
    DESCRIPTOR_ARRAY_TYPE, DICTIONARY_TEMPLATE_INFO_TYPE, DOUBLE_STRING_CACHE_TYPE, EMBEDDER_DATA_ARRAY_TYPE,
    ENUM_CACHE_TYPE, EPHEMERON_HASH_TABLE_TYPE, ERROR_STACK_DATA_TYPE, EVAL_CONTEXT_TYPE,
    EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE, EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
    EXTERNAL_ONE_BYTE_STRING_TYPE, EXTERNAL_TWO_BYTE_STRING_TYPE, FEEDBACK_CELL_TYPE, FEEDBACK_METADATA_TYPE,
    FEEDBACK_VECTOR_TYPE, FILLER_TYPE, FIXED_ARRAY_TYPE, FIXED_DOUBLE_ARRAY_TYPE, FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, FOREIGN_TYPE,
    FOR_IN_ENUMERATOR_HOLDER_TYPE, FREE_SPACE_TYPE, FUNCTION_CONTEXT_TYPE, FUNCTION_TEMPLATE_INFO_TYPE,
    FUNCTION_TEMPLATE_RARE_DATA_TYPE, GLOBAL_DICTIONARY_TYPE, HASH_SEED_WRAPPER_TYPE, HASH_TABLE_TYPE,
    HEAP_NUMBER_TYPE, HOLE_TYPE, INSTRUCTION_STREAM_TYPE, INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, INTERCEPTOR_INFO_TYPE,
    INTERNALIZED_ONE_BYTE_STRING_TYPE, INTERNALIZED_TWO_BYTE_STRING_TYPE, INTERPRETER_DATA_TYPE, IR_REG_EXP_DATA_TYPE,
    IsAllocationSite_InstanceType, IsAnyWasmObjectMap, IsArrayBoilerplateDescription_InstanceType,
    IsBigInt_InstanceType, IsByteArray_InstanceType, IsBytecodeArray_InstanceType, IsBytecodeWrapper_InstanceType,
    IsClosureFeedbackCellArray_InstanceType, IsCodeWrapper_InstanceType, IsCode_InstanceType, IsContextMap,
    IsContext_InstanceType, IsCppGCManagedBase_InstanceType, IsCppHeapExternalObject_InstanceType,
    IsDescriptorArray_InstanceType, IsEnumCache_InstanceType, IsFeedbackCell_InstanceType,
    IsFeedbackMetadata_InstanceType, IsFeedbackVector_InstanceType, IsFixedArray_InstanceType,
    IsFixedDoubleArray_InstanceType, IsForeign_InstanceType, IsHeapNumber_InstanceType,
    IsInstructionStream_InstanceType, IsInterpreterData_InstanceType, IsJSBoundFunction_InstanceType,
    IsJSFunction_InstanceType, IsJSGlobalObject_InstanceType, IsJSGlobalProxy_InstanceType, IsJSObjectMap,
    IsJSObject_InstanceType, IsJSRegExp_InstanceType, IsLoadHandler_InstanceType, IsMap_InstanceType,
    IsNativeContext_InstanceType, IsObjectBoilerplateDescription_InstanceType, IsOddball_InstanceType,
    IsPreparseData_InstanceType, IsPrototypeInfo_InstanceType, IsRegExpBoilerplateDescription_InstanceType,
    IsScopeInfo_InstanceType, IsScript_InstanceType, IsSharedFunctionInfo_InstanceType, IsStoreHandler_InstanceType,
    IsString_InstanceType, IsSymbol_InstanceType, IsTemplateObjectDescription_InstanceType,
    IsTransitionArray_InstanceType, IsTurbofanType_InstanceType, IsUncompiledData_InstanceType,
    IsWasmObject_InstanceType, JS_API_OBJECT_TYPE, JS_ARGUMENTS_OBJECT_TYPE, JS_ARRAY_BUFFER_TYPE,
    JS_ARRAY_CONSTRUCTOR_TYPE, JS_ARRAY_ITERATOR_PROTOTYPE_TYPE, JS_ARRAY_ITERATOR_TYPE, JS_ARRAY_TYPE,
    JS_ASYNC_DISPOSABLE_STACK_TYPE, JS_ASYNC_FROM_SYNC_ITERATOR_TYPE, JS_ASYNC_FUNCTION_OBJECT_TYPE,
    JS_ASYNC_GENERATOR_OBJECT_TYPE, JS_BOUND_FUNCTION_TYPE, JS_CLASS_CONSTRUCTOR_TYPE, JS_COLLATOR_TYPE,
    JS_CONTEXT_EXTENSION_OBJECT_TYPE, JS_DATA_VIEW_TYPE, JS_DATE_TIME_FORMAT_TYPE, JS_DATE_TYPE,
    JS_DEFERRED_MODULE_NAMESPACE_TYPE, JS_DETACHED_TYPED_ARRAY_TYPE, JS_DISPLAY_NAMES_TYPE,
    JS_DISPOSABLE_STACK_BASE_TYPE, JS_DURATION_FORMAT_TYPE, JS_ERROR_TYPE, JS_EXTERNAL_OBJECT_TYPE,
    JS_FINALIZATION_REGISTRY_TYPE, JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE, JS_FUNCTION_WITH_PROTOTYPE_TYPE,
    JS_GENERATOR_OBJECT_TYPE, JS_GLOBAL_OBJECT_TYPE, JS_GLOBAL_PROXY_TYPE, JS_ITERATOR_CONCAT_HELPER_TYPE,
    JS_ITERATOR_DROP_HELPER_TYPE, JS_ITERATOR_FILTER_HELPER_TYPE, JS_ITERATOR_FLAT_MAP_HELPER_TYPE,
    JS_ITERATOR_MAP_HELPER_TYPE, JS_ITERATOR_PROTOTYPE_TYPE, JS_ITERATOR_TAKE_HELPER_TYPE, JS_ITERATOR_ZIP_HELPER_TYPE,
    JS_ITERATOR_ZIP_KEYED_HELPER_TYPE, JS_LAST_DUMMY_API_OBJECT_TYPE, JS_LIST_FORMAT_TYPE, JS_LOCALE_TYPE,
    JS_MAP_ITERATOR_PROTOTYPE_TYPE, JS_MAP_KEY_ITERATOR_TYPE, JS_MAP_KEY_VALUE_ITERATOR_TYPE, JS_MAP_TYPE,
    JS_MAP_VALUE_ITERATOR_TYPE, JS_MESSAGE_OBJECT_TYPE, JS_MODULE_NAMESPACE_TYPE, JS_NUMBER_FORMAT_TYPE,
    JS_OBJECT_PROTOTYPE_TYPE, JS_OBJECT_TYPE, JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE, JS_PLURAL_RULES_TYPE,
    JS_PRIMITIVE_WRAPPER_TYPE, JS_PROMISE_CONSTRUCTOR_TYPE, JS_PROMISE_PROTOTYPE_TYPE, JS_PROMISE_TYPE, JS_PROXY_TYPE,
    JS_RAB_GSAB_DATA_VIEW_TYPE, JS_RAW_JSON_TYPE, JS_REG_EXP_CONSTRUCTOR_TYPE, JS_REG_EXP_PROTOTYPE_TYPE,
    JS_REG_EXP_STRING_ITERATOR_TYPE, JS_REG_EXP_TYPE, JS_RELATIVE_TIME_FORMAT_TYPE, JS_SEGMENTER_TYPE,
    JS_SEGMENTS_TYPE, JS_SEGMENT_ITERATOR_TYPE, JS_SET_ITERATOR_PROTOTYPE_TYPE, JS_SET_KEY_VALUE_ITERATOR_TYPE,
    JS_SET_PROTOTYPE_TYPE, JS_SET_TYPE, JS_SET_VALUE_ITERATOR_TYPE, JS_SHADOW_REALM_TYPE, JS_SPECIAL_API_OBJECT_TYPE,
    JS_STRING_ITERATOR_PROTOTYPE_TYPE, JS_STRING_ITERATOR_TYPE, JS_SYNC_DISPOSABLE_STACK_TYPE,
    JS_TEMPORAL_DURATION_TYPE, JS_TEMPORAL_INSTANT_TYPE, JS_TEMPORAL_PLAIN_DATE_TIME_TYPE, JS_TEMPORAL_PLAIN_DATE_TYPE,
    JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE, JS_TEMPORAL_PLAIN_TIME_TYPE, JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE,
    JS_TEMPORAL_ZONED_DATE_TIME_TYPE, JS_TYPED_ARRAY_PROTOTYPE_TYPE, JS_TYPED_ARRAY_TYPE, JS_V8_BREAK_ITERATOR_TYPE,
    JS_VALID_ITERATOR_WRAPPER_TYPE, JS_WEAK_MAP_TYPE, JS_WEAK_REF_TYPE, JS_WEAK_SET_TYPE, JS_WRAPPED_FUNCTION_TYPE,
    LOAD_HANDLER_TYPE, MAP_TYPE, MEGA_DOM_HANDLER_TYPE, MODULE_CONTEXT_TYPE, MODULE_REQUEST_TYPE, NAME_DICTIONARY_TYPE,
    NAME_TO_INDEX_HASH_TABLE_TYPE, NATIVE_CONTEXT_TYPE, NUMBER_DICTIONARY_TYPE, OBJECT_BOILERPLATE_DESCRIPTION_TYPE,
    OBJECT_TEMPLATE_INFO_TYPE, ODDBALL_TYPE, ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE, ORDERED_HASH_MAP_TYPE,
    ORDERED_HASH_SET_TYPE, ORDERED_NAME_DICTIONARY_TYPE, PREPARSE_DATA_TYPE, PROMISE_CAPABILITY_TYPE,
    PROMISE_FULFILL_REACTION_JOB_TASK_TYPE, PROMISE_REACTION_TYPE, PROMISE_REJECT_REACTION_JOB_TASK_TYPE,
    PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE, PROPERTY_ARRAY_TYPE, PROPERTY_CELL_TYPE, PROPERTY_DESCRIPTOR_OBJECT_TYPE,
    PROTECTED_FIXED_ARRAY_TYPE, PROTECTED_WEAK_FIXED_ARRAY_TYPE, PROTOTYPE_INFO_TYPE,
    PROTOTYPE_SHARED_CLOSURE_INFO_TYPE, REGISTERED_SYMBOL_TABLE_TYPE, REG_EXP_BOILERPLATE_DESCRIPTION_TYPE,
    REG_EXP_DATA_TYPE, REG_EXP_DATA_WRAPPER_TYPE, REG_EXP_MATCH_INFO_TYPE, SCOPE_INFO_TYPE, SCRIPT_CONTEXT_TABLE_TYPE,
    SCRIPT_CONTEXT_TYPE, SCRIPT_OR_MODULE_TYPE, SCRIPT_TYPE, SEQ_ONE_BYTE_STRING_TYPE, SEQ_TWO_BYTE_STRING_TYPE,
    SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE, SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE, SHARED_FUNCTION_INFO_TYPE,
    SHARED_FUNCTION_INFO_WRAPPER_TYPE, SHARED_SEQ_ONE_BYTE_STRING_TYPE, SHARED_SEQ_TWO_BYTE_STRING_TYPE,
    SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE, SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
    SIMPLE_NAME_DICTIONARY_TYPE, SIMPLE_NUMBER_DICTIONARY_TYPE, SLICED_ONE_BYTE_STRING_TYPE,
    SLICED_TWO_BYTE_STRING_TYPE, SLOPPY_ARGUMENTS_ELEMENTS_TYPE, SMALL_ORDERED_HASH_MAP_TYPE,
    SMALL_ORDERED_HASH_SET_TYPE, SMALL_ORDERED_NAME_DICTIONARY_TYPE, SORT_STATE_TYPE,
    SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE, SOURCE_TEXT_MODULE_TYPE, STACK_FRAME_INFO_TYPE, STACK_TRACE_INFO_TYPE,
    STORE_HANDLER_TYPE, SWISS_NAME_DICTIONARY_TYPE, SYMBOL_TYPE, SYNTHETIC_MODULE_TYPE,
    TEMPLATE_OBJECT_DESCRIPTION_TYPE, THIN_ONE_BYTE_STRING_TYPE, THIN_TWO_BYTE_STRING_TYPE, TRANSITION_ARRAY_TYPE,
    TRUSTED_BYTE_ARRAY_TYPE, TRUSTED_FIXED_ARRAY_TYPE, TRUSTED_FOREIGN_TYPE, TRUSTED_WEAK_FIXED_ARRAY_TYPE,
    TUPLE2_TYPE, TURBOFAN_BITSET_TYPE_TYPE, TURBOFAN_HEAP_CONSTANT_TYPE_TYPE, TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE,
    TURBOFAN_RANGE_TYPE_TYPE, TURBOFAN_UNION_TYPE_TYPE, TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE,
    TURBOSHAFT_FLOAT64_SET_TYPE_TYPE, TURBOSHAFT_WORD32_RANGE_TYPE_TYPE, TURBOSHAFT_WORD32_SET_TYPE_TYPE,
    TURBOSHAFT_WORD64_RANGE_TYPE_TYPE, TURBOSHAFT_WORD64_SET_TYPE_TYPE, UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
    UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE, UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
    UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE, UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
    UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE, UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
    UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE, UNINITIALIZED_HEAP_NUMBER_TYPE, WASM_ARRAY_TYPE,
    WASM_CAPI_FUNCTION_DATA_TYPE, WASM_CONTINUATION_OBJECT_TYPE, WASM_CUSTOM_MAP_TYPE, WASM_CUSTOM_MAP_WRAPPER_TYPE,
    WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE, WASM_DISPATCH_TABLE_TYPE, WASM_EXCEPTION_PACKAGE_TYPE,
    WASM_EXCEPTION_TAG_TYPE, WASM_EXPORTED_FUNCTION_DATA_TYPE, WASM_FAST_API_CALL_DATA_TYPE, WASM_FUNCTION_DATA_TYPE,
    WASM_FUNC_REF_TYPE, WASM_GLOBAL_OBJECT_TYPE, WASM_IMPORT_DATA_TYPE, WASM_INSTANCE_OBJECT_TYPE,
    WASM_INTERNAL_FUNCTION_TYPE, WASM_MEMORY_OBJECT_TYPE, WASM_MODULE_OBJECT_TYPE, WASM_NULL_TYPE,
    WASM_RESUME_DATA_TYPE, WASM_STACK_OBJECT_TYPE, WASM_STRING_VIEW_ITER_TYPE, WASM_STRUCT_TYPE,
    WASM_SUSPENDER_OBJECT_TYPE, WASM_SUSPENDING_OBJECT_TYPE, WASM_TABLE_OBJECT_TYPE, WASM_TAG_OBJECT_TYPE,
    WASM_TRUSTED_INSTANCE_DATA_TYPE, WASM_TYPE_INFO_TYPE, WASM_VALUE_OBJECT_TYPE, WEAK_ARRAY_LIST_TYPE, WEAK_CELL_TYPE,
    WEAK_FIXED_ARRAY_TYPE, WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, WITH_CONTEXT_TYPE,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView};
use crate::src::objects::js_collection::{JSCollection, JSWeakCollection};
use crate::src::objects::js_disposable_stack::JSDisposableStackBase;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, RegExpBoilerplateDescription};
use crate::src::objects::managed::{CppGCManagedBase, CppGCManagedWrapper, CppGCManaged_NativeModule};
use crate::src::objects::managed_type_id::ToString;
use crate::src::objects::map::{IsMetaMap, Map};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::objects_body_descriptors::InstructionStream_BodyDescriptor;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::oddball_predicates::{
    IsAnyHole, IsInaccessible, IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsWasmNull_Tagged_HeapObject,
};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyKind, property_kind, property_location};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange_Tagged_ScopeInfo, ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_,
    internal_op_ne_Iterator__ref_Iterator__ref_7dee6,
};
use crate::src::objects::script::{
    Script, Script_Iterator_, Script_PositionInfo, ToString_CompilationKind, ToString_CompilationState,
    script_offset_flag, script_type,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullObjectSlot, SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4,
    SlotBase_FullObjectSlot_usize_8, SlotBase_InstructionStreamSlot_u32_4, SlotBase_OffHeapObjectSlot_u32_4,
    SlotBase_ProtectedMaybeObjectSlot_u32_4, SlotBase_ProtectedPointerSlot_u32_4, SlotBase_TrustedPointerSlot_u32_4,
    TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, SlicedString, String_, ThinString,
};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_AccessorInfo, Tagged_AccessorPair, Tagged_AllocationSite, Tagged_ArrayBoilerplateDescription,
    Tagged_BytecodeArray, Tagged_Cell, Tagged_Code, Tagged_Context, Tagged_CppGCManagedBase,
    Tagged_CppHeapExternalObject, Tagged_DescriptorArray, Tagged_EnumCache, Tagged_EphemeronHashTable,
    Tagged_ExternalString, Tagged_FeedbackCell, Tagged_FeedbackVector, Tagged_FixedArray, Tagged_HeapObject,
    Tagged_InstructionStream, Tagged_JSArrayBuffer, Tagged_JSCollection, Tagged_JSDisposableStackBase,
    Tagged_JSFunction, Tagged_JSGeneratorObject, Tagged_JSGlobalProxy, Tagged_JSObject, Tagged_JSPromise,
    Tagged_JSReceiver, Tagged_JSWeakCollection, Tagged_JSWeakRef, Tagged_Map, Tagged_MaybeObject, Tagged_Name,
    Tagged_Object, Tagged_PropertyCell, Tagged_PrototypeInfo, Tagged_RegExpBoilerplateDescription, Tagged_ScopeInfo,
    Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_, Tagged_Symbol, Tagged_TransitionArray,
    Tagged_TrustedObject, Tagged_WasmArray, Tagged_WasmCustomMap, Tagged_WasmInstanceObject, Tagged_WasmModuleObject,
    Tagged_WasmStruct, Tagged_WasmTrustedInstanceData, Tagged_WeakArrayList, Tagged_WeakCell, Tagged_WeakFixedArray,
};
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::objects::tagged_impl::TaggedImpl_0_usize;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::{
    ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor, VisitorSynchronization_SyncTag, root,
};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseProgram;
use crate::src::profiler::allocation_tracker::{
    AddressToTraceMap, AllocationTraceNode, AllocationTraceTree, AllocationTracker,
};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable, op_inc, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::utils::{ComputeAddressHash, ComputePointerHash, PrintF};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::names_provider::{CanonicalTypeNamesProvider, NamesProvider};
use crate::src::wasm::string_builder::{StringBuilder, op_shl, op_shl_i8_ptr};
use crate::src::wasm::struct_types::{CanonicalStructType, StructTypeBase};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::GetCanonicalTypeNamesProvider;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmInstanceObject, WasmModuleObject, WasmStruct,
    WasmTrustedInstanceData_kProtectedFieldNames, WasmTrustedInstanceData_kProtectedFieldOffsets,
    WasmTrustedInstanceData_kTaggedFieldNames, WasmTrustedInstanceData_kTaggedFieldOffsets, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_i32_d8ae, flat_hash_map_string_8493, flat_hash_map_u32_6e5c,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    flat_hash_set_3723, flat_hash_set_Tagged_String__fe0a,
};
use std::mem::offset_of;

pub unsafe fn CollectScopeTree(
    scope: *mut Scope,
    depth: i32,
    script_entry: *mut HeapEntry,
    names: *mut StringsStorage,
    snapshot: *mut HeapSnapshot,
) {
    let mut info = rt::room!(SourceScopeInfo);
    info.script_entry = script_entry;
    info.scope_id = Scope::UniqueIdInScript(scope);
    // We use the depth here to encode the tree hierarchy. The more natural way
    // would be to use the scope id of the parent scope. However, the scope id can
    // be negative (currently -1 or -2) or zero, the values we would usually as
    // "no parent" marker for the root scope. Using depth avois defining such a
    // magic marker as e.g. -3 or kMaxInt.
    info.depth = depth;
    let mut context_vars = __Cr_vector_Variable_ptr_71979::new();
    let _context_vars = rt::guard(&raw mut context_vars);
    if !Scope::is_script_scope(scope) {
        if !Scope::is_class_scope(scope) {
            if !Scope::inner_scope_calls_eval(scope) {
                // In all other cases record the context-allocated variables.
                let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
                let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
                let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
                while !begin_1.op_eq(end_1) {
                    let mut var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                    if Variable::IsContextSlot(var) {
                        __Cr_vector_Variable_ptr_71979::push_back(&raw mut context_vars, &raw const var);
                    }
                    ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
                }
                sort_8bdc(
                    __Cr_vector_Variable_ptr_71979::begin(&raw mut context_vars),
                    __Cr_vector_Variable_ptr_71979::end(&raw mut context_vars),
                    CollectScopeTree_Lambda { _empty: 0 },
                );
            }
        }
    }
    info.scope_context_vars_count = __Cr_vector_Variable_ptr_71979::size(&raw const context_vars) as u32;
    for var in rt::values(
        __Cr_vector_Variable_ptr_71979::begin(&raw mut context_vars).__i_,
        __Cr_vector_Variable_ptr_71979::end(&raw mut context_vars).__i_,
    ) {
        HeapSnapshot::AddSourceScopeContextVar(
            snapshot,
            StringsStorage::GetCopy_AstRawString_ptr(names, Variable::raw_name(var)),
        );
    }
    // Collect all uses of context variables in this scope. Each use is a pair of
    // declaring scope id and context slot index.
    let uses_start = vector_SourceScopeUse::size(HeapSnapshot::source_scope_uses(snapshot));
    // `this` references are tracked on DeclarationScope via has_this_reference()
    // rather than remaining in unresolved_list(). If this declaration scope
    // accesses `this` and it was allocated to a context slot by the receiver
    // scope, record it as a context variable use.
    if Scope::is_declaration_scope(scope) && DeclarationScope::has_this_reference(Scope::AsDeclarationScope(scope)) {
        let receiver_scope = Scope::GetReceiverScope(Scope::AsDeclarationScope(scope) as *mut Scope);
        let receiver_var = DeclarationScope::receiver(receiver_scope);
        if !receiver_var.is_null() && Variable::IsContextSlot(receiver_var) && !Variable::scope(receiver_var).is_null()
        {
            let decl_scope = Variable::scope(receiver_var);
            let slot_index: i32 = Variable::index(receiver_var).wrapping_sub(Scope::ContextHeaderLength(decl_scope));
            HeapSnapshot::AddSourceScopeUse(
                snapshot,
                &SourceScopeUse { declaring_scope_id: Scope::UniqueIdInScript(decl_scope), slot_index },
            );
        }
    }
    let range_3: *mut UnresolvedList = Scope::unresolved_list(scope);
    let mut begin_3 = UnresolvedList::begin(range_3);
    let end_3 = UnresolvedList::end(range_3);
    while !begin_3.op_eq(end_3) {
        'next: {
            let proxy = *UnresolvedList_Iterator_::op_deref(&raw mut begin_3);
            if VariableProxy::is_removed_from_unresolved(proxy) {
                break 'next;
            }
            if VariableProxy::is_resolved(proxy) && !VariableProxy::var(proxy).is_null() {
                let mut var = VariableProxy::var(proxy);
                // Lookups passing through an intervening scope (e.g. a `with` scope)
                // are resolved dynamically, but track the outer local variable via
                // local_if_not_shadowed(). Use the underlying local variable to record
                // the context use.
                if Variable::is_dynamic(var) && Variable::has_local_if_not_shadowed(var) {
                    var = Variable::local_if_not_shadowed(var);
                }
                if Variable::IsContextSlot(var) && !Variable::scope(var).is_null() {
                    let decl_scope = Variable::scope(var);
                    let slot_index: i32 = Variable::index(var).wrapping_sub(Scope::ContextHeaderLength(decl_scope));
                    HeapSnapshot::AddSourceScopeUse(
                        snapshot,
                        &SourceScopeUse { declaring_scope_id: Scope::UniqueIdInScript(decl_scope), slot_index },
                    );
                }
            }
        }
        UnresolvedList_Iterator_::op_inc(&raw mut begin_3);
    }
    info.scope_uses_count =
        vector_SourceScopeUse::size(HeapSnapshot::source_scope_uses(snapshot)).wrapping_sub(uses_start) as u32;
    HeapSnapshot::AddSourceScope(snapshot, &raw const info);
    // Recurse children
    let mut child = Scope::inner_scope(scope);
    while !child.is_null() {
        CollectScopeTree(child, depth.wrapping_add(1), script_entry, names, snapshot);
        child = Scope::sibling(child);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectScopeTree_Lambda {
    pub _empty: u8,
}

impl CollectScopeTree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut Variable, b: *mut Variable) -> bool {
        Variable::index(a) < Variable::index(b)
    }
}

impl HeapGraphEdge {
    pub unsafe fn ctor_i8_ptr(
        this: *mut Self,
        type_: HeapGraphEdge_Type,
        name: *const i8,
        from: *mut HeapEntry,
        to: *mut HeapEntry,
    ) {
        (*this).bit_field_ =
            base_BitField_Type_0_3_7df2b::encode(type_) | BitField_i32_3_29::encode(HeapEntry::index(from));
        (*this).to_entry_ = to;
        (*this).name_ = name;
    }

    pub unsafe fn ctor(
        this: *mut Self,
        type_: HeapGraphEdge_Type,
        index: i32,
        from: *mut HeapEntry,
        to: *mut HeapEntry,
    ) {
        (*this).bit_field_ =
            base_BitField_Type_0_3_7df2b::encode(type_) | BitField_i32_3_29::encode(HeapEntry::index(from));
        (*this).to_entry_ = to;
        *(*this).index_() = index;
    }

    pub unsafe fn from(this: *const Self) -> *mut HeapEntry {
        deque_HeapEntry::op_index(HeapSnapshot::entries(Self::snapshot(this)), Self::from_index(this) as usize)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { HeapEntry::isolate((*this).to_entry_) }

    pub unsafe fn snapshot(this: *const Self) -> *mut HeapSnapshot { HeapEntry::snapshot((*this).to_entry_) }
}

impl HeapEntry {
    pub unsafe fn ctor(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        index: i32,
        type_: HeapEntry_Type,
        name: *const i8,
        id: u32,
        self_size: usize,
        trace_node_id: u32,
    ) {
        (*this).type_and_index_ = BitField_u32_0_4::encode(type_) | BitField_u32_4_28::encode(index as u32);
        (*this).children_count_ = 0;
        (*this).self_size_and_detachedness_ = BitField_usize_0_48_usize::encode(self_size);
        (*this).snapshot_ = snapshot;
        (*this).name_ = name;
        (*this).id_ = id;
        (*this).trace_node_id_ = trace_node_id;
    }

    pub unsafe fn set_children_index(this: *mut Self, index: i32) -> i32 {
        // Note: children_count_ and children_end_index_ are parts of a union.
        let next_index = (index as u32).wrapping_add((*this).children_count_) as i32;
        *(*this).children_end_index_() = index as u32;
        next_index
    }

    pub unsafe fn add_child(this: *mut Self, edge: *mut HeapGraphEdge) {
        *vector_HeapGraphEdge_ptr::op_index(HeapSnapshot::children((*this).snapshot_), {
            let p_1 = (*this).children_end_index_();
            let v_2 = *p_1;
            *p_1 = v_2.wrapping_add(1);
            v_2
        } as usize) = edge;
    }

    pub unsafe fn child(this: *mut Self, i: i32) -> *mut HeapGraphEdge {
        *Self::children_begin(this).op_index(i as isize)
    }

    pub unsafe fn child_const(this: *const Self, i: i32) -> *const HeapGraphEdge {
        *Self::children_begin(this).op_index(i as isize)
    }

    pub unsafe fn children_begin(this: *const Self) -> __wrap_iter_HeapGraphEdge_ptr_ptr {
        if Self::index(this) == 0 {
            vector_HeapGraphEdge_ptr::begin(HeapSnapshot::children((*this).snapshot_))
        } else {
            Self::children_end(deque_HeapEntry::op_index(
                HeapSnapshot::entries((*this).snapshot_),
                Self::index(this).wrapping_sub(1) as usize,
            ))
        }
    }

    pub unsafe fn children_end(this: *const Self) -> __wrap_iter_HeapGraphEdge_ptr_ptr {
        vector_HeapGraphEdge_ptr::begin(HeapSnapshot::children((*this).snapshot_))
            .op_add(*(*this).children_end_index_() as isize)
    }

    pub unsafe fn children_count(this: *const Self) -> i32 {
        op_sub_HeapGraphEdge_ptr_ptr(Self::children_end(this), Self::children_begin(this)) as i32
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        HeapProfiler::isolate(HeapSnapshot::profiler((*this).snapshot_))
    }

    pub unsafe fn VerifyReference(
        this: *mut Self,
        type_: HeapGraphEdge_Type,
        entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: HeapEntry_ReferenceVerification,
    ) {
    }

    pub unsafe fn SetNamedReference(
        this: *mut Self,
        mut type_: HeapGraphEdge_Type,
        mut name: *const i8,
        mut entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: HeapEntry_ReferenceVerification,
    ) {
        (*this).children_count_ = (*this).children_count_.wrapping_add(1);
        deque_HeapGraphEdge::emplace_back_Type_ref_cefc(
            HeapSnapshot::edges((*this).snapshot_),
            &raw mut type_,
            &raw mut name,
            &mut { this },
            &raw mut entry,
        );
        Self::VerifyReference(this, type_, entry, generator, verification);
    }

    pub unsafe fn SetIndexedReference(
        this: *mut Self,
        mut type_: HeapGraphEdge_Type,
        mut index: i32,
        mut entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: HeapEntry_ReferenceVerification,
    ) {
        (*this).children_count_ = (*this).children_count_.wrapping_add(1);
        deque_HeapGraphEdge::emplace_back_Type_ref_i32_ref_85ef(
            HeapSnapshot::edges((*this).snapshot_),
            &raw mut type_,
            &raw mut index,
            &mut { this },
            &raw mut entry,
        );
        Self::VerifyReference(this, type_, entry, generator, verification);
    }

    pub unsafe fn SetNamedAutoIndexReference(
        this: *mut Self,
        type_: HeapGraphEdge_Type,
        description: *const i8,
        child: *mut Self,
        names: *mut StringsStorage,
        generator: *mut HeapSnapshotGenerator,
        verification: HeapEntry_ReferenceVerification,
    ) {
        let index = (*this).children_count_.wrapping_add(1) as i32;
        let name: *const i8 = if !description.is_null() {
            StringsStorage::GetFormatted(names, c"%d / %s".as_ptr(), rt::va!(index, description))
        } else {
            StringsStorage::GetName(names, index)
        };
        Self::SetNamedReference(this, type_, name, child, generator, verification);
    }

    pub unsafe fn Print(
        this: *const Self,
        prefix: *const i8,
        mut edge_name: *const i8,
        mut max_depth: i32,
        indent: i32,
    ) {
        OS::Print(
            c"%6zu @%6u %*c %s%s: ".as_ptr(),
            rt::va!(Self::self_size(this), Self::id(this), indent, b' ' as i32, prefix, edge_name),
        );
        if Self::type_(this) as i32 != Self::kString as i32 {
            OS::Print(c"%s %.40s\n".as_ptr(), rt::va!(Self::TypeAsString(this), (*this).name_));
        } else {
            OS::Print(c"\"".as_ptr(), rt::va!());
            let mut c = (*this).name_;
            while *c != 0 && rt::ptr_diff(c, (*this).name_) <= 40 {
                if *c as u8 != b'\n' {
                    OS::Print(c"%c".as_ptr(), rt::va!(*c as i32));
                } else {
                    OS::Print(c"\\n".as_ptr(), rt::va!());
                }
                c = c.add(1);
            }
            OS::Print(c"\"\n".as_ptr(), rt::va!());
        }
        max_depth = max_depth.wrapping_sub(1);
        if max_depth == 0 {
            return;
        }
        let mut i = Self::children_begin(this);
        while !{
            let a_2 = Self::children_end(this);
            op_eq___wrap_iter_HeapGraphEdge_ptr_ptr_ref(i, a_2)
        } {
            {
                let edge: *mut HeapGraphEdge = *i.op_deref();
                let mut edge_prefix: *const i8 = rt::EMPTY.as_ptr();
                rt::large!(index, array_i8_64);
                edge_name = array_i8_64::data(index);
                match HeapGraphEdge::type_(edge) {
                    HeapGraphEdge::kContextVariable => {
                        edge_prefix = c"#".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdge::kElement => {
                        SNPrintF(span_i8::new_i8_64(index), c"%d".as_ptr(), rt::va!(HeapGraphEdge::index(edge)));
                    }
                    HeapGraphEdge::kInternal => {
                        edge_prefix = c"$".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdge::kProperty => {
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdge::kHidden => {
                        edge_prefix = c"$".as_ptr();
                        SNPrintF(span_i8::new_i8_64(index), c"%d".as_ptr(), rt::va!(HeapGraphEdge::index(edge)));
                    }
                    HeapGraphEdge::kShortcut => {
                        edge_prefix = c"^".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdge::kWeak => {
                        edge_prefix = c"w".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    _ => {
                        SNPrintF(
                            span_i8::new_i8_64(index),
                            c"!!! unknown edge type: %d ".as_ptr(),
                            rt::va!(HeapGraphEdge::type_(edge) as i32),
                        );
                    }
                }
                Self::Print(HeapGraphEdge::to(edge), edge_prefix, edge_name, max_depth, indent.wrapping_add(2));
            }
            __wrap_iter_HeapGraphEdge_ptr_ptr::op_inc(&raw mut i);
        }
    }

    pub unsafe fn TypeAsString(this: *const Self) -> *const i8 {
        match Self::type_(this) {
            Self::kHidden => c"/hidden/".as_ptr(),
            Self::kObject => c"/object/".as_ptr(),
            Self::kClosure => c"/closure/".as_ptr(),
            Self::kString => c"/string/".as_ptr(),
            Self::kCode => c"/code/".as_ptr(),
            Self::kArray => c"/array/".as_ptr(),
            Self::kRegExp => c"/regexp/".as_ptr(),
            Self::kHeapNumber => c"/number/".as_ptr(),
            Self::kNative => c"/native/".as_ptr(),
            Self::kSynthetic => c"/synthetic/".as_ptr(),
            Self::kConsString => c"/concatenated string/".as_ptr(),
            Self::kSlicedString => c"/sliced string/".as_ptr(),
            Self::kSymbol => c"/symbol/".as_ptr(),
            Self::kBigInt => c"/bigint/".as_ptr(),
            Self::kObjectShape => c"/object shape/".as_ptr(),
            _ => c"???".as_ptr(),
        }
    }
}

impl HeapSnapshot {
    pub unsafe fn ctor(this: *mut Self, profiler: *mut HeapProfiler) {
        (*this).profiler_ = profiler;
        (*this).root_entry_ = std::ptr::null_mut::<HeapEntry>();
        (*this).gc_roots_entry_ = std::ptr::null_mut::<HeapEntry>();
        (*this).entries_ = deque_HeapEntry::new();
        (*this).edges_ = deque_HeapGraphEdge::new();
        (*this).children_ = vector_HeapGraphEdge_ptr::new();
        (*this).entries_by_id_cache_ = flat_hash_map_u32_6e5c::new();
        (*this).locations_ = vector_EntrySourceLocation::new();
        (*this).max_snapshot_js_object_id_ = u32::MAX;
        (*this).extra_native_bytes_ = 0;
        (*this).scripts_line_ends_map_ = unordered_map_i32_SmallVector_i32_32::new();
        (*this).source_scopes_ = vector_SourceScopeInfo::new();
        (*this).source_scope_context_vars_ = vector_const_i8_ptr::new();
        (*this).source_scope_uses_ = vector_SourceScopeUse::new();
        // It is very important to keep objects that form a heap snapshot
        // as small as possible. Check assumptions about data structure sizes.
        rt::memset_inline(
            &raw mut (*this).gc_subroot_entries_ as *mut rt::c_void,
            0i32,
            size_of::<[*mut HeapEntry; 27]>(),
        );
    }

    pub unsafe fn Delete(this: *mut Self) { HeapProfiler::RemoveSnapshot((*this).profiler_, this); }

    pub unsafe fn RememberLastJSObjectId(this: *mut Self) {
        (*this).max_snapshot_js_object_id_ =
            HeapObjectsMap::last_assigned_id(HeapProfiler::heap_object_map((*this).profiler_));
    }

    pub unsafe fn AddSyntheticRootEntries(this: *mut Self) {
        Self::AddRootEntry(this);
        Self::AddGcRootsEntry(this);
        let mut id = *HeapObjectsMap_kGcRootsFirstSubrootId.p();
        for root in 0..root::kNumberOfRoots {
            Self::AddGcSubrootEntry(this, root, id);
            id = id.wrapping_add(HeapObjectsMap::kObjectIdStep as u32);
        }
    }

    pub unsafe fn AddRootEntry(this: *mut Self) {
        (*this).root_entry_ = Self::AddEntry(
            this,
            HeapEntry::kSynthetic,
            rt::EMPTY.as_ptr(),
            *HeapObjectsMap_kInternalRootObjectId.p(),
            0,
            0,
        );
    }

    pub unsafe fn AddGcRootsEntry(this: *mut Self) {
        (*this).gc_roots_entry_ = Self::AddEntry(
            this,
            HeapEntry::kSynthetic,
            c"(GC roots)".as_ptr(),
            *HeapObjectsMap_kGcRootsObjectId.p(),
            0,
            0,
        );
    }

    pub unsafe fn AddGcSubrootEntry(this: *mut Self, root: Root, id: u32) {
        *(&raw mut (*this).gc_subroot_entries_ as *mut *mut HeapEntry).offset(root as isize) =
            Self::AddEntry(this, HeapEntry::kSynthetic, RootVisitor::RootName(root), id, 0, 0);
    }

    pub unsafe fn AddLocation(
        this: *mut Self,
        entry: *mut HeapEntry,
        script_entry: *mut HeapEntry,
        mut script_id: i32,
        mut line: i32,
        mut col: i32,
    ) {
        vector_EntrySourceLocation::emplace_back_i32_i32_i32_ref_i32_ref_i32_ref(
            &raw mut (*this).locations_,
            &mut HeapEntry::index(entry),
            &mut HeapEntry::index(script_entry),
            &raw mut script_id,
            &raw mut line,
            &raw mut col,
        );
    }

    pub unsafe fn AddEntry(
        this: *mut Self,
        mut type_: HeapEntry_Type,
        mut name: *const i8,
        mut id: u32,
        mut size: usize,
        mut trace_node_id: u32,
    ) -> *mut HeapEntry {
        deque_HeapEntry::emplace_back_HeapSnapshot_ptr_00c9(
            &raw mut (*this).entries_,
            &mut { this },
            &mut (deque_HeapEntry::size(&raw const (*this).entries_) as i32),
            &raw mut type_,
            &raw mut name,
            &raw mut id,
            &raw mut size,
            &raw mut trace_node_id,
        );
        deque_HeapEntry::back(&raw mut (*this).entries_)
    }

    pub unsafe fn AddScriptLineEnds(this: *mut Self, mut script_id: i32, line_ends: *mut SmallVector_i32_32) {
        unordered_map_i32_SmallVector_i32_32::emplace_i32_ref_SmallVector_i32_32(
            &raw mut (*this).scripts_line_ends_map_,
            &raw mut script_id,
            line_ends,
        );
    }

    pub unsafe fn GetScriptLineEnds(this: *mut Self, script_id: i32) -> *mut SmallVector_i32_32 {
        unordered_map_i32_SmallVector_i32_32::op_index(&raw mut (*this).scripts_line_ends_map_, &raw const script_id)
    }

    pub unsafe fn FillChildren(this: *mut Self) {
        let mut children_index: i32 = 0;
        let range_1: *mut deque_HeapEntry = Self::entries(this);
        let mut begin_1 = deque_HeapEntry::begin(range_1);
        let end_1 = deque_HeapEntry::end(range_1);
        while !op_eq___deque_iterator_HeapEntry_f72d_ref(begin_1, end_1) {
            let entry: *mut HeapEntry = begin_1.op_deref();
            children_index = HeapEntry::set_children_index(entry, children_index);
            __deque_iterator_HeapEntry_f72d::op_inc(&raw mut begin_1);
        }
        vector_HeapGraphEdge_ptr::resize(Self::children(this), deque_HeapGraphEdge::size(Self::edges(this)));
        let range_2: *mut deque_HeapGraphEdge = Self::edges(this);
        let mut begin_2 = deque_HeapGraphEdge::begin(range_2);
        let end_2 = deque_HeapGraphEdge::end(range_2);
        while !op_eq___deque_iterator_HeapGraphEdge_2df6_ref(begin_2, end_2) {
            let edge: *mut HeapGraphEdge = begin_2.op_deref();
            HeapEntry::add_child(HeapGraphEdge::from(edge), edge);
            __deque_iterator_HeapGraphEdge_2df6::op_inc(&raw mut begin_2);
        }
    }

    pub unsafe fn GetEntryById_const(this: *const Self, id: u32) -> *const HeapEntry {
        if raw_hash_set_84ce::empty(&raw const (*(this as *mut Self)).entries_by_id_cache_.base.base) {
            rt::check!(Self::is_complete(this), V8_Fatal, c"is_complete()");
            raw_hash_set_84ce::reserve(
                &raw mut (*(this as *mut Self)).entries_by_id_cache_.base.base,
                deque_HeapEntry::size(&raw const (*this).entries_),
            );
            let mut begin_1 = deque_HeapEntry::begin_const(&raw const (*this).entries_);
            let end_1 = deque_HeapEntry::end_const(&raw const (*this).entries_);
            while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
                let entry: *const HeapEntry = begin_1.op_deref();
                raw_hash_set_84ce::emplace_u32_HeapEntry_ptr_0(
                    &raw mut (*(this as *mut Self)).entries_by_id_cache_.base.base,
                    &mut HeapEntry::id(entry),
                    &mut (entry as *mut HeapEntry),
                );
                __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
            }
        }
        let it =
            raw_hash_set_84ce::find_u32(&raw mut (*(this as *mut Self)).entries_by_id_cache_.base.base, &raw const id);
        if container_internal_op_ne_iterator_ref_iterator_ref_c89f2(
            &raw const it,
            &raw_hash_set_84ce::end(&raw mut (*(this as *mut Self)).entries_by_id_cache_.base.base),
        ) {
            (*raw_hash_set_84ce_iterator::op_arrow(&raw const it)).second
        } else {
            std::ptr::null_mut::<HeapEntry>()
        }
    }

    pub unsafe fn GetEntryById(this: *mut Self, id: u32) -> *mut HeapEntry {
        Self::GetEntryById_const(this, id) as *mut HeapEntry
    }

    pub unsafe fn Print(this: *mut Self, max_depth: i32) {
        HeapEntry::Print(Self::root(this), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr(), max_depth, 0);
    }
}

// We split IDs on evens for embedder objects (see
// HeapObjectsMap::GenerateId) and odds for native objects.
pub static HeapObjectsMap_kInternalRootObjectId: rt::Const<u32> = rt::Const::new(1);

pub static HeapObjectsMap_kGcRootsObjectId: rt::Const<u32> = rt::Const::new(3);

pub static HeapObjectsMap_kGcRootsFirstSubrootId: rt::Const<u32> = rt::Const::new(5);

pub static HeapObjectsMap_kFirstAvailableObjectId: rt::Const<u32> = rt::Const::new(59);

pub static HeapObjectsMap_kFirstAvailableNativeId: rt::Const<u32> = rt::Const::new(2);

pub unsafe fn GetExternalStringResource(object: Tagged_ExternalString) -> *const String__ExternalStringResourceBase {
    if IsExternalOneByteString_Tagged_HeapObject(object.base) {
        return ExternalOneByteString::resource(Cast_2259(object, SourceLocation::CurrentIfDebug()).op_arrow())
            as *const String__ExternalStringResourceBase;
    }
    ExternalTwoByteString::resource(Cast_de33(object, SourceLocation::CurrentIfDebug()).op_arrow())
        as *const String__ExternalStringResourceBase
}

pub unsafe fn ExternalStringSizeForSnapshot(object: Tagged_ExternalString) -> i32 {
    let resource = GetExternalStringResource(object);
    let external_string_size: usize = if !resource.is_null() {
        ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).EstimateMemoryUsage)(resource)
    } else {
        0
    };
    if external_string_size == String__ExternalStringResourceBase::kDefaultMemoryEstimate {
        return ExternalString::ExternalPayloadSize(object.op_arrow());
    }
    saturated_cast_i32_1c89(external_string_size)
}

pub unsafe fn SizeForSnapshot(object: Tagged_HeapObject) -> i32 {
    // Since read-only space can be shared among Isolates, and JS developers have
    // no control over the size of read-only space, we represent read-only objects
    // as having zero size.
    if HeapLayout::InReadOnlySpace(object) {
        return 0;
    }
    let mut size = HeapObject::Size(object.op_arrow());
    if IsExternalString_Tagged_HeapObject(object) {
        size = size.wrapping_add(ExternalStringSizeForSnapshot(Cast_ExternalString_HeapObject_Tagged(
            object,
            SourceLocation::CurrentIfDebug(),
        )));
    }
    size
}

impl HeapObjectsMap {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).next_id_ = *HeapObjectsMap_kFirstAvailableObjectId.p();
        (*this).next_native_id_ = *HeapObjectsMap_kFirstAvailableNativeId.p();
        HashMap::ctor(
            &raw mut (*this).entries_map_,
            TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).entries_ = vector_EntryInfo::new();
        (*this).time_intervals_ = vector_TimeInterval::new();
        (*this).merged_native_entries_map_ = unordered_map_void_ptr_usize::new();
        (*this).heap_ = heap;
        // The dummy element at zero index is needed as entries_map_ cannot hold
        // an entry with zero value. Otherwise it's impossible to tell if
        // LookupOrInsert has added a new item or just returning exisiting one
        // having the value of zero.
        vector_EntryInfo::emplace_back_i32_usize_ref_i32_bool(
            &raw mut (*this).entries_,
            &mut 0,
            kNullAddress_.p(),
            &mut 0,
            &mut true,
        );
    }

    pub unsafe fn ContainsEntryWithIdForTesting(this: *const Self, id: u32) -> bool {
        for entry in rt::each(
            vector_EntryInfo::begin_const(&raw const (*this).entries_).__i_,
            vector_EntryInfo::end_const(&raw const (*this).entries_).__i_,
        ) {
            if (*entry).id == id {
                return true;
            }
        }
        false
    }

    pub unsafe fn MoveObject(this: *mut Self, from: usize, to: usize, object_size: i32) -> bool {
        if from == to {
            return false;
        }
        let from_value = TemplateHashMapImpl_void_ptr_9936::Remove_void_ptr_ref(
            &raw mut (*this).entries_map_.base,
            &(from as *mut rt::c_void),
            ComputeAddressHash(from),
        );
        if from_value.is_null() {
            // It may occur that some untracked object moves to an address X and there
            // is a tracked object at that address. In this case we should remove the
            // entry as we know that the object has died.
            let to_value = TemplateHashMapImpl_void_ptr_9936::Remove_void_ptr_ref(
                &raw mut (*this).entries_map_.base,
                &(to as *mut rt::c_void),
                ComputeAddressHash(to),
            );
            if !to_value.is_null() {
                let to_entry_info_index = to_value as usize as i32;
                (*vector_EntryInfo::at(&raw mut (*this).entries_, to_entry_info_index as usize)).addr = kNullAddress;
            }
        } else {
            let to_entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
                &raw mut (*this).entries_map_.base,
                &(to as *mut rt::c_void),
                ComputeAddressHash(to),
            );
            if !(*to_entry).value.is_null() {
                // We found the existing entry with to address for an old object.
                // Without this operation we will have two EntryInfo's with the same
                // value in addr field. It is bad because later at RemoveDeadEntries
                // one of this entry will be removed with the corresponding entries_map_
                // entry.
                let to_entry_info_index = (*to_entry).value as usize as i32;
                (*vector_EntryInfo::at(&raw mut (*this).entries_, to_entry_info_index as usize)).addr = kNullAddress;
            }
            let from_entry_info_index = from_value as usize as i32;
            (*vector_EntryInfo::at(&raw mut (*this).entries_, from_entry_info_index as usize)).addr = to;
            // Size of an object can change during its life, so to keep information
            // about the object in entries_ consistent, we have to adjust size when the
            // object is migrated.
            if (*v8_flags.p()).heap_profiler_trace_objects.to_bool() {
                PrintF(
                    c"Move object from %p to %p old size %6d new size %6d\n".as_ptr(),
                    rt::va!(
                        from as *mut rt::c_void,
                        to as *mut rt::c_void,
                        (*vector_EntryInfo::at(&raw mut (*this).entries_, from_entry_info_index as usize)).size,
                        object_size
                    ),
                );
            }
            (*vector_EntryInfo::at(&raw mut (*this).entries_, from_entry_info_index as usize)).size =
                object_size as u32;
            (*to_entry).value = from_value;
        }
        !from_value.is_null()
    }

    pub unsafe fn UpdateObjectSize(this: *mut Self, addr: usize, size: i32) {
        Self::FindOrAddEntry(
            this,
            addr,
            size as u32,
            heap_objects_map_mark_entry_accessed::kNo,
            heap_objects_map_is_native_object::kNo,
        );
    }

    pub unsafe fn FindEntry(this: *mut Self, addr: usize) -> u32 {
        let entry = TemplateHashMapImpl_void_ptr_9936::Lookup(
            &raw const (*this).entries_map_.base,
            &(addr as *mut rt::c_void),
            ComputeAddressHash(addr),
        );
        if entry.is_null() {
            return crate::include::v8_profiler::HeapProfiler::kUnknownObjectId;
        }
        let entry_index = (*entry).value as usize as i32;
        let entry_info: *mut HeapObjectsMap_EntryInfo =
            vector_EntryInfo::at(&raw mut (*this).entries_, entry_index as usize);
        (*entry_info).id
    }

    pub unsafe fn FindOrAddEntry(
        this: *mut Self,
        addr: usize,
        size: u32,
        accessed: HeapObjectsMap_MarkEntryAccessed,
        is_native_object: HeapObjectsMap_IsNativeObject,
    ) -> u32 {
        let accessed_bool: bool = accessed == heap_objects_map_mark_entry_accessed::kYes;
        let is_native_object_bool: bool = is_native_object == heap_objects_map_is_native_object::kYes;
        let entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
            &raw mut (*this).entries_map_.base,
            &(addr as *mut rt::c_void),
            ComputeAddressHash(addr),
        );
        if !(*entry).value.is_null() {
            let entry_index = (*entry).value as usize as i32;
            let entry_info: *mut HeapObjectsMap_EntryInfo =
                vector_EntryInfo::at(&raw mut (*this).entries_, entry_index as usize);
            (*entry_info).accessed = accessed_bool;
            if (*v8_flags.p()).heap_profiler_trace_objects.to_bool() {
                PrintF(
                    c"Update object size : %p with old size %d and new size %d\n".as_ptr(),
                    rt::va!(addr as *mut rt::c_void, (*entry_info).size, size),
                );
            }
            (*entry_info).size = size;
            return (*entry_info).id;
        }
        (*entry).value = vector_EntryInfo::size(&raw const (*this).entries_) as *mut rt::c_void;
        let id: u32 = if is_native_object_bool { Self::get_next_native_id(this) } else { Self::get_next_id(this) };
        vector_EntryInfo::push_back(
            &raw mut (*this).entries_,
            &mut HeapObjectsMap_EntryInfo::new(id, addr, size, accessed_bool),
        );
        id
    }

    pub unsafe fn FindMergedNativeEntry(this: *mut Self, addr: *mut rt::c_void) -> u32 {
        let it = unordered_map_void_ptr_usize::find(&raw mut (*this).merged_native_entries_map_, &raw const addr);
        if op_eq___hash_map_iterator_2f3f_ref(
            it,
            unordered_map_void_ptr_usize::end(&raw mut (*this).merged_native_entries_map_),
        ) {
            return crate::include::v8_profiler::HeapProfiler::kUnknownObjectId;
        }
        (*vector_EntryInfo::op_index(&raw mut (*this).entries_, (*it.op_arrow()).second)).id
    }

    pub unsafe fn AddMergedNativeEntry(this: *mut Self, addr: *mut rt::c_void, canonical_addr: usize) {
        let entry = TemplateHashMapImpl_void_ptr_9936::Lookup(
            &raw const (*this).entries_map_.base,
            &(canonical_addr as *mut rt::c_void),
            ComputeAddressHash(canonical_addr),
        );
        let result = unordered_map_void_ptr_usize::insert(
            &raw mut (*this).merged_native_entries_map_,
            &mut __Cr_pair_const_void_ptr_usize_3db30::new_void_ptr_ref_usize_0(addr, (*entry).value as usize),
        );
    }

    pub unsafe fn ClearMergedNativeEntries(this: *mut Self) {
        unordered_map_void_ptr_usize::clear(&raw mut (*this).merged_native_entries_map_);
    }

    pub unsafe fn StopHeapObjectsTracking(this: *mut Self) {
        vector_TimeInterval::clear(&raw mut (*this).time_intervals_);
    }

    pub unsafe fn UpdateHeapObjectsMap(this: *mut Self) {
        if (*v8_flags.p()).heap_profiler_trace_objects.to_bool() {
            PrintF(
                c"Begin HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".as_ptr(),
                rt::va!(TemplateHashMapImpl_void_ptr_9936::occupancy(&raw const (*this).entries_map_.base)),
            );
        }
        Heap::PreciseCollectAllGarbage(
            (*this).heap_,
            GCFlags::new_GCFlag(gc_flag::kNoFlags),
            garbage_collection_reason::kHeapProfiler,
            kNoGCCallbackFlags,
        );
        let mut iterator = rt::room!(CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(&raw mut iterator, (*this).heap_, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(&raw mut iterator);
        let mut obj = CombinedHeapObjectIterator::Next(&raw mut iterator);
        while !obj.is_null() {
            'next: {
                Self::FindOrAddEntry(
                    this,
                    obj.address(),
                    SizeForSnapshot(obj) as u32,
                    heap_objects_map_mark_entry_accessed::kYes,
                    heap_objects_map_is_native_object::kNo,
                );
                if (*v8_flags.p()).heap_profiler_trace_objects.to_bool() {
                    if IsInaccessible(obj) {
                        break 'next;
                    }
                    let object_size = HeapObject::Size(obj.op_arrow());
                    PrintF(
                        c"Update object      : %p %6d. Next address is %p\n".as_ptr(),
                        rt::va!(
                            obj.address() as *mut rt::c_void,
                            object_size,
                            obj.address().wrapping_add(object_size as usize) as *mut rt::c_void
                        ),
                    );
                }
            }
            obj = CombinedHeapObjectIterator::Next(&raw mut iterator);
        }
        Self::RemoveDeadEntries(this);
        if (*v8_flags.p()).heap_profiler_trace_objects.to_bool() {
            PrintF(
                c"End HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".as_ptr(),
                rt::va!(TemplateHashMapImpl_void_ptr_9936::occupancy(&raw const (*this).entries_map_.base)),
            );
        }
    }

    pub unsafe fn PushHeapObjectsStats(this: *mut Self, stream: *mut OutputStream, timestamp_us: *mut isize) -> u32 {
        Self::UpdateHeapObjectsMap(this);
        vector_TimeInterval::emplace_back_u32_ref(&raw mut (*this).time_intervals_, &raw mut (*this).next_id_);
        let prefered_chunk_size: i32 = ((**(stream as *const *const OutputStream_vtable)).GetChunkSize)(stream);
        let mut stats_buffer = vector_HeapStatsUpdate::new();
        let _stats_buffer = rt::guard(&raw mut stats_buffer);
        let mut entry_info = vector_EntryInfo::front(&raw mut (*this).entries_);
        let end_entry_info: *mut HeapObjectsMap_EntryInfo = vector_EntryInfo::back(&raw mut (*this).entries_).add(1);
        let mut time_interval_index: usize = 0;
        while time_interval_index < vector_TimeInterval::size(&raw const (*this).time_intervals_) {
            let time_interval: *mut HeapObjectsMap_TimeInterval =
                vector_TimeInterval::op_index(&raw mut (*this).time_intervals_, time_interval_index);
            let time_interval_id = (*time_interval).id;
            let mut entries_size: u32 = 0;
            let start_entry_info = entry_info;
            while entry_info < end_entry_info && (*entry_info).id < time_interval_id {
                entries_size = entries_size.wrapping_add((*entry_info).size);
                entry_info = entry_info.add(1);
            }
            let entries_count = rt::ptr_diff(entry_info, start_entry_info) as u32;
            if (*time_interval).count != entries_count || (*time_interval).size != entries_size {
                vector_HeapStatsUpdate::emplace_back_u32_u32_ref_u32_ref(
                    &raw mut stats_buffer,
                    &mut (time_interval_index as u32),
                    {
                        (*time_interval).count = entries_count;
                        &raw mut (*time_interval).count
                    },
                    {
                        (*time_interval).size = entries_size;
                        &raw mut (*time_interval).size
                    },
                );
                if vector_HeapStatsUpdate::size(&raw const stats_buffer) as i32 >= prefered_chunk_size {
                    let result: OutputStream_WriteResult = ((**(stream as *const *const OutputStream_vtable))
                        .WriteHeapStatsChunk)(
                        stream,
                        vector_HeapStatsUpdate::front(&raw mut stats_buffer),
                        vector_HeapStatsUpdate::size(&raw const stats_buffer) as i32,
                    );
                    if result as i32 == OutputStream::kAbort as i32 {
                        return Self::last_assigned_id(this);
                    }
                    vector_HeapStatsUpdate::clear(&raw mut stats_buffer);
                }
            }
            time_interval_index = time_interval_index.wrapping_add(1);
        }
        if !vector_HeapStatsUpdate::empty(&raw const stats_buffer) {
            let result: OutputStream_WriteResult = ((**(stream as *const *const OutputStream_vtable))
                .WriteHeapStatsChunk)(
                stream,
                vector_HeapStatsUpdate::front(&raw mut stats_buffer),
                vector_HeapStatsUpdate::size(&raw const stats_buffer) as i32,
            );
            if result as i32 == OutputStream::kAbort as i32 {
                return Self::last_assigned_id(this);
            }
        }
        ((**(stream as *const *const OutputStream_vtable)).EndOfStream)(stream);
        if !timestamp_us.is_null() {
            let this_1 = &raw const (*vector_TimeInterval::back(&raw mut (*this).time_intervals_)).timestamp.base;
            *timestamp_us = TimeDelta::InMicroseconds(
                &(*this_1).op_sub_TimeTicks((*vector_TimeInterval::front(&raw mut (*this).time_intervals_)).timestamp),
            );
        }
        Self::last_assigned_id(this)
    }

    pub unsafe fn RemoveDeadEntries(this: *mut Self) {
        // Build up temporary reverse map.
        let mut reverse_merged_native_entries_map = unordered_map_usize_void_ptr::new();
        let _reverse_merged_native_entries_map = rt::guard(&raw mut reverse_merged_native_entries_map);
        let mut begin_1 = unordered_map_void_ptr_usize::begin(&raw mut (*this).merged_native_entries_map_);
        let end_1 = unordered_map_void_ptr_usize::end(&raw mut (*this).merged_native_entries_map_);
        while !op_eq___hash_map_iterator_2f3f_ref(begin_1, end_1) {
            let it: *const __Cr_pair_const_void_ptr_usize_3db30 = begin_1.op_deref();
            let result = unordered_map_usize_void_ptr::emplace_usize_ref_void_ptr_ref(
                &raw mut reverse_merged_native_entries_map,
                &raw const (*it).second,
                &raw const (*it).first,
            );
            __hash_map_iterator_2f3f::op_inc(&raw mut begin_1);
        }
        let mut first_free_entry: usize = 1;
        let mut i: usize = 1;
        while i < vector_EntryInfo::size(&raw const (*this).entries_) {
            let entry_info: *mut HeapObjectsMap_EntryInfo = vector_EntryInfo::at(&raw mut (*this).entries_, i);
            let merged_reverse_it =
                unordered_map_usize_void_ptr::find(&raw mut reverse_merged_native_entries_map, &raw const i);
            if (*entry_info).accessed {
                if first_free_entry != i {
                    HeapObjectsMap_EntryInfo::op_assign(
                        vector_EntryInfo::at(&raw mut (*this).entries_, first_free_entry),
                        entry_info,
                    );
                }
                (*vector_EntryInfo::at(&raw mut (*this).entries_, first_free_entry)).accessed = false;
                let entry = TemplateHashMapImpl_void_ptr_9936::Lookup(
                    &raw const (*this).entries_map_.base,
                    &((*entry_info).addr as *mut rt::c_void),
                    ComputeAddressHash((*entry_info).addr),
                );
                (*entry).value = first_free_entry as *mut rt::c_void;
                if !op_eq___hash_map_iterator_d206_ref(
                    merged_reverse_it,
                    unordered_map_usize_void_ptr::end(&raw mut reverse_merged_native_entries_map),
                ) {
                    let it = unordered_map_void_ptr_usize::find(
                        &raw mut (*this).merged_native_entries_map_,
                        &raw const (*merged_reverse_it.op_arrow()).second,
                    );
                    (*it.op_arrow()).second = first_free_entry;
                }
                first_free_entry = first_free_entry.wrapping_add(1);
            } else if (*entry_info).addr != 0 {
                TemplateHashMapImpl_void_ptr_9936::Remove_void_ptr_ref(
                    &raw mut (*this).entries_map_.base,
                    &((*entry_info).addr as *mut rt::c_void),
                    ComputeAddressHash((*entry_info).addr),
                );
                if !op_eq___hash_map_iterator_d206_ref(
                    merged_reverse_it,
                    unordered_map_usize_void_ptr::end(&raw mut reverse_merged_native_entries_map),
                ) {
                    unordered_map_void_ptr_usize::erase(
                        &raw mut (*this).merged_native_entries_map_,
                        &raw const (*merged_reverse_it.op_arrow()).second,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        vector_EntryInfo::erase(
            &raw mut (*this).entries_,
            __wrap_iter_const_EntryInfo_ptr::new_EntryInfo_ptr_0(
                vector_EntryInfo::begin(&raw mut (*this).entries_).op_add(first_free_entry as isize),
            ),
            __wrap_iter_const_EntryInfo_ptr::new_EntryInfo_ptr_0(vector_EntryInfo::end(&raw mut (*this).entries_)),
        );
    }
}

impl V8HeapExplorer {
    pub unsafe fn ctor(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        progress: *mut SnapshottingProgressReportingInterface,
        resolver: *mut HeapProfiler_ContextNameResolver,
    ) {
        *(this as *mut HeapEntriesAllocator) = HeapEntriesAllocator::new();
        (*this).base.vptr = &raw const V8HeapExplorer_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = HeapObjectsMap::heap(HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot)));
        (*this).snapshot_ = snapshot;
        (*this).names_ = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot_));
        (*this).heap_object_map_ = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot_));
        (*this).progress_ = progress;
        (*this).generator_ = std::ptr::null_mut::<HeapSnapshotGenerator>();
        (*this).native_context_tag_map_ = unordered_map_31e9::new();
        (*this).strong_gc_subroot_names_ = unordered_map_bb03::new();
        (*this).user_roots_ = unordered_set_Tagged_NativeContext_Hasher::new();
        (*this).script_sources_ = flat_hash_set_Tagged_String__fe0a::new();
        (*this).native_context_name_resolver_ = resolver;
        (*this).visited_fields_ = vector_bool::new();
    }

    pub unsafe fn AllocateEntry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        Self::AddEntry(
            this,
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(ptr as usize), SourceLocation::CurrentIfDebug()),
        )
    }

    pub unsafe fn AllocateEntry_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut HeapEntry {
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map_);
        let entry = HeapSnapshot::AddEntry((*this).snapshot_, HeapEntry::kHeapNumber, c"smi number".as_ptr(), id, 0, 0);
        // XXX: Smis do not appear in CombinedHeapObjectIterator, so we need to
        // extract the references here
        Self::ExtractNumberReference(this, entry, Tagged_Object::new_TaggedImpl_1_usize(smi.base));
        entry
    }

    pub unsafe fn GetLocationFunction(this: *mut Self, object: Tagged_HeapObject) -> Tagged_JSFunction {
        if IsJSFunction_Tagged_HeapObject(object) {
            return Cast_JSFunction_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
        } else if IsJSGeneratorObject_Tagged_HeapObject(object) {
            let gen_ = Cast_65ef(object, SourceLocation::CurrentIfDebug());
            return JSGeneratorObject::function(gen_.op_arrow());
        } else if IsJSObject_Tagged_HeapObject(object) {
            let obj = Cast_JSObject_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            let maybe_constructor =
                Self::GetConstructor(Heap::isolate((*this).heap_), Tagged_JSReceiver::new_JSObject(obj));
            return maybe_constructor;
        }
        Tagged_JSFunction::new()
    }

    pub unsafe fn ExtractLocation(this: *mut Self, entry: *mut HeapEntry, object: Tagged_HeapObject) {
        let func = Self::GetLocationFunction(this, object);
        if !func.base.is_null() {
            Self::ExtractLocationForJSFunction(this, entry, func);
        }
    }

    pub unsafe fn ExtractLocationForJSFunction(this: *mut Self, entry: *mut HeapEntry, func: Tagged_JSFunction) {
        if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(JSFunction::shared(func.op_arrow()).op_arrow())) {
            return;
        }
        let script = Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(JSFunction::shared(func.op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let script_id = Script::id(script.op_arrow());
        let start = SharedFunctionInfo::StartPosition(JSFunction::shared(func.op_arrow()).op_arrow());
        let mut info = Script_PositionInfo::new();
        if Script::has_line_ends(script.op_arrow()) {
            Script::GetPositionInfo(script.op_arrow(), start, &raw mut info, script_offset_flag::kWithOffset);
        } else {
            Script::GetPositionInfoWithLineEnds(
                script.op_arrow(),
                start,
                &raw mut info,
                HeapSnapshot::GetScriptLineEnds((*this).snapshot_, Script::id(script.op_arrow())),
                script_offset_flag::kWithOffset,
            );
        }
        let script_entry = Self::GetEntry(this, Tagged_Object::new_TaggedImpl_1_usize(script.base.base));
        HeapSnapshot::AddLocation((*this).snapshot_, entry, script_entry, script_id, info.line, info.column);
    }

    pub unsafe fn AddEntry(this: *mut Self, object: Tagged_HeapObject) -> *mut HeapEntry {
        if IsWasmNull_Tagged_HeapObject(object) {
            return Self::AddEntry_Type(this, object, HeapEntry::kNative, c"null (wasm)".as_ptr());
        }
        let instance_type = Map::instance_type(HeapObject::map(object.op_arrow()).op_arrow());
        if IsJSObject_InstanceType(instance_type) {
            if IsJSFunction_InstanceType(instance_type) {
                let func = Cast_JSFunction_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
                let shared = JSFunction::shared(func.op_arrow());
                let mut name = StringsStorage::GetName_Tagged_Name(
                    (*this).names_,
                    Tagged_Name::new_String_(SharedFunctionInfo::Name(shared.op_arrow())),
                );
                return Self::AddEntry_Type(this, object, HeapEntry::kClosure, name);
            } else if IsJSBoundFunction_InstanceType(instance_type) {
                return Self::AddEntry_Type(this, object, HeapEntry::kClosure, c"native_bind".as_ptr());
            }
            if IsJSRegExp_InstanceType(instance_type) {
                let re = Cast_JSRegExp_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
                let mut name: *const i8 = if JSRegExp::has_data(re.op_arrow()) {
                    StringsStorage::GetName_Tagged_Name(
                        (*this).names_,
                        Tagged_Name::new_String_(JSRegExp::source(
                            re.op_arrow(),
                            IsolateForSandbox::new_Isolate(Self::isolate(this)),
                        )),
                    )
                } else {
                    c"JSRegExp (uninitialized)".as_ptr()
                };
                return Self::AddEntry_Type(this, object, HeapEntry::kRegExp, name);
            }
            // TODO(v8:12674) Fix and run full gcmole.
            let mut name = StringsStorage::GetName_Tagged_Name(
                (*this).names_,
                Tagged_Name::new_String_(Self::GetConstructorName(
                    Heap::isolate((*this).heap_),
                    Cast_JSObject_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()),
                )),
            );
            if IsJSGlobalObject_InstanceType(instance_type) {
                let mut maybe_context = JSReceiver::GetCreationContext(
                    &raw const (*Cast_JSGlobalObject_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug())
                        .op_arrow())
                    .base
                    .base
                    .base
                    .base,
                );
                rt::check!(maybe_context.base.base.base.base.base.has_value(), V8_Fatal, c"maybe_context.has_value()");
                let it = unordered_map_31e9::find(
                    &raw mut (*this).native_context_tag_map_,
                    &Cast_HeapObject_NativeContext_Tagged(
                        *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                if !op_eq___hash_map_iterator_f710_ref(
                    it,
                    unordered_map_31e9::end(&raw mut (*this).native_context_tag_map_),
                ) && !(*it.op_arrow()).second.tag.is_null()
                {
                    name = StringsStorage::GetFormatted(
                        (*this).names_,
                        c"%s [JSGlobalObject] / %s".as_ptr(),
                        rt::va!(name, (*it.op_arrow()).second.tag),
                    );
                } else {
                    name = StringsStorage::GetFormatted((*this).names_, c"%s [JSGlobalObject]".as_ptr(), rt::va!(name));
                }
            } else if IsJSGlobalProxy_InstanceType(instance_type) {
                let mut maybe_context = JSReceiver::GetCreationContext(
                    &raw const (*Cast_JSGlobalProxy_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug())
                        .op_arrow())
                    .base
                    .base
                    .base
                    .base,
                );
                if maybe_context.base.base.base.base.base.has_value() {
                    let it = unordered_map_31e9::find(
                        &raw mut (*this).native_context_tag_map_,
                        &Cast_HeapObject_NativeContext_Tagged(
                            *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    if !op_eq___hash_map_iterator_f710_ref(
                        it,
                        unordered_map_31e9::end(&raw mut (*this).native_context_tag_map_),
                    ) && !(*it.op_arrow()).second.tag.is_null()
                    {
                        name = StringsStorage::GetFormatted(
                            (*this).names_,
                            c"%s [JSGlobalProxy] / %s".as_ptr(),
                            rt::va!(name, (*it.op_arrow()).second.tag),
                        );
                    } else {
                        name =
                            StringsStorage::GetFormatted((*this).names_, c"%s [JSGlobalProxy]".as_ptr(), rt::va!(name));
                    }
                } else {
                    name = StringsStorage::GetFormatted(
                        (*this).names_,
                        c"%s [JSGlobalProxy] / <detached>".as_ptr(),
                        rt::va!(name),
                    );
                }
            }
            let it = unordered_map_31e9::find(
                &raw mut (*this).native_context_tag_map_,
                &Cast_HeapObject_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()),
            );
            if !op_eq___hash_map_iterator_f710_ref(
                it,
                unordered_map_31e9::end(&raw mut (*this).native_context_tag_map_),
            ) {
                if !(*it.op_arrow()).second.tag.is_null() {
                    name = StringsStorage::GetFormatted(
                        (*this).names_,
                        c"%s (%s) / %s".as_ptr(),
                        rt::va!(name, (*it.op_arrow()).second.postfix, (*it.op_arrow()).second.tag),
                    );
                } else {
                    name = StringsStorage::GetFormatted(
                        (*this).names_,
                        c"%s (%s)".as_ptr(),
                        rt::va!(name, (*it.op_arrow()).second.postfix),
                    );
                }
            }
            return Self::AddEntry_Type(this, object, HeapEntry::kObject, name);
        } else if IsString_InstanceType(instance_type) {
            let string = Cast_String__HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            if IsConsString(string.base) {
                return Self::AddEntry_Type(this, object, HeapEntry::kConsString, c"(concatenated string)".as_ptr());
            } else if IsSlicedString_Tagged_HeapObject(string.base) {
                return Self::AddEntry_Type(this, object, HeapEntry::kSlicedString, c"(sliced string)".as_ptr());
            } else {
                let mut name: *const i8 = if Self::IsScriptSource(this, string) {
                    StringsStorage::GetUntruncated((*this).names_, string)
                } else {
                    StringsStorage::GetName_Tagged_Name((*this).names_, Tagged_Name::new_String_(string))
                };
                return Self::AddEntry_Type(this, object, HeapEntry::kString, name);
            }
        } else if IsSymbol_InstanceType(instance_type) {
            if Symbol::is_any_private(
                Cast_Symbol_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) {
                return Self::AddEntry_Type(this, object, HeapEntry::kSymbol, c"private symbol".as_ptr());
            } else {
                return Self::AddEntry_Type(this, object, HeapEntry::kSymbol, c"symbol".as_ptr());
            }
        } else if IsBigInt_InstanceType(instance_type) {
            return Self::AddEntry_Type(this, object, HeapEntry::kBigInt, c"bigint".as_ptr());
        } else if IsInstructionStream_InstanceType(instance_type) {
            return Self::AddEntry_Type(this, object, HeapEntry::kCode, c"system / InstructionStream".as_ptr());
        } else if IsCode_InstanceType(instance_type) {
            return Self::AddEntry_Type(this, object, HeapEntry::kCode, c"system / Code".as_ptr());
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let mut name: *const i8 = c"system / SharedFunctionInfo".as_ptr();
            let shared_name = SharedFunctionInfo::Name(Cast_d483(object, SourceLocation::CurrentIfDebug()).op_arrow());
            if String_::length(shared_name.op_arrow()) > 0 {
                name = StringsStorage::GetFormatted(
                    (*this).names_,
                    c"%s / %s".as_ptr(),
                    rt::va!(
                        name,
                        StringsStorage::GetName_Tagged_Name((*this).names_, Tagged_Name::new_String_(shared_name))
                    ),
                );
            }
            return Self::AddEntry_Type(this, object, HeapEntry::kCode, name);
        } else if IsScript_InstanceType(instance_type) {
            let name_obj =
                Script::name(Cast_Script_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow());
            let mut name: *const i8 = c"system / Script".as_ptr();
            if IsString(name_obj) {
                name = StringsStorage::GetFormatted(
                    (*this).names_,
                    c"%s / %s".as_ptr(),
                    rt::va!(
                        name,
                        StringsStorage::GetName_Tagged_Name(
                            (*this).names_,
                            Tagged_Name::new_String_(Cast_String__Object_Tagged(
                                name_obj,
                                SourceLocation::CurrentIfDebug()
                            ))
                        )
                    ),
                );
            }
            return Self::AddEntry_Type(this, object, HeapEntry::kCode, name);
        } else if IsNativeContext_InstanceType(instance_type) {
            let mut name: *const i8 = c"system / NativeContext".as_ptr();
            let it = unordered_map_31e9::find(
                &raw mut (*this).native_context_tag_map_,
                &Cast_HeapObject_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()),
            );
            if !op_eq___hash_map_iterator_f710_ref(
                it,
                unordered_map_31e9::end(&raw mut (*this).native_context_tag_map_),
            ) && !(*it.op_arrow()).second.tag.is_null()
            {
                name = StringsStorage::GetFormatted(
                    (*this).names_,
                    c"%s / %s".as_ptr(),
                    rt::va!(name, (*it.op_arrow()).second.tag),
                );
            }
            return Self::AddEntry_Type(this, object, HeapEntry::kNative, name);
        } else if IsContext_InstanceType(instance_type) {
            let context = Cast_Context_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            let scope_info = Cast_ScopeInfo_Object_Tagged(
                Context::get_RelaxedLoadTag(context.op_arrow(), Context::SCOPE_INFO_INDEX as i32, kRelaxedLoad),
                SourceLocation::CurrentIfDebug(),
            );
            let scope_info_id = HeapObjectsMap::FindOrAddEntry(
                (*this).heap_object_map_,
                scope_info.base.address(),
                SizeForSnapshot(scope_info.base) as u32,
                heap_objects_map_mark_entry_accessed::kYes,
                heap_objects_map_is_native_object::kNo,
            );
            return Self::AddEntry_Type(
                this,
                object,
                HeapEntry::kObject,
                StringsStorage::GetFormatted(
                    (*this).names_,
                    c"system / Context / scope @%u".as_ptr(),
                    rt::va!(scope_info_id),
                ),
            );
        } else if IsHeapNumber_InstanceType(instance_type) {
            return Self::AddEntry_Type(this, object, HeapEntry::kHeapNumber, c"heap number".as_ptr());
        } else if IsOddball_InstanceType(instance_type) {
            let mut name =
                Oddball::to_string(Cast_Oddball_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow());
            return Self::AddEntry_Type(
                this,
                object,
                HeapEntry::kNative,
                StringsStorage::GetName_Tagged_Name((*this).names_, Tagged_Name::new_String_(name)),
            );
        } else if IsCppHeapExternalObject_InstanceType(instance_type) {
            return Self::AddEntry_Type(this, object, HeapEntry::kObject, c"system / CppHeapExternal".as_ptr());
        }
        if IsWasmObject_InstanceType(instance_type) {
            let info = Map::wasm_type_info(HeapObject::map(object.op_arrow()).op_arrow());
            rt::large!(sb, StringBuilder);
            StringBuilder::ctor(sb);
            let _sb = rt::guard(sb);
            CanonicalTypeNamesProvider::PrintTypeName(
                GetCanonicalTypeNamesProvider(),
                sb,
                WasmTypeInfo::type_index(info.op_arrow()),
                NamesProvider::kDontPrintIndex,
            );
            op_shl(op_shl_i8_ptr(sb, c" (wasm)".as_ptr()), 0);
            let mut name = StringsStorage::GetCopy((*this).names_, StringBuilder::start(sb));
            return Self::AddEntry_Type(this, object, HeapEntry::kObject, name);
        }
        if IsCppGCManagedBase_InstanceType(instance_type) {
            let mut size = SizeForSnapshot(object) as usize;
            let managed = Cast_CppGCManagedBase_6f1c(object, SourceLocation::CurrentIfDebug());
            let tag_name = ToString(CppGCManagedWrapper::type_id(CppGCManagedBase::GetWrapper(managed.op_arrow())));
            let mut name =
                StringsStorage::GetFormatted((*this).names_, c"system / CppGCManaged (%s)".as_ptr(), rt::va!(tag_name));
            if CppGCManagedWrapper::type_id(CppGCManagedBase::GetWrapper(managed.op_arrow()))
                == managed_type_id::kWasmNativeModule
            {
                let no_gc = DisallowGarbageCollection::new();
                size = NativeModule::EstimateCurrentMemoryConsumption(CppGCManaged_NativeModule::raw(
                    Cast_38eb(managed, SourceLocation::CurrentIfDebug()).op_arrow(),
                    no_gc,
                ));
            }
            return Self::AddEntry_usize(this, object.address(), HeapEntry::kNative, name, size);
        }
        if IsForeign_InstanceType(instance_type) {
            let foreign = Cast_Foreign_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            let tag = Foreign::GetTag(foreign.op_arrow());
            let mut size = SizeForSnapshot(object) as usize;
            let mut name: *const i8 = c"system / Foreign".as_ptr();
            if kAnyManagedExternalPointerTagRange.Contains(tag) {
                let tag_name = crate::include::v8_internal::ToString(tag);
                name =
                    StringsStorage::GetFormatted((*this).names_, c"system / Managed (%s)".as_ptr(), rt::va!(tag_name));
            } else if kAnyForeignExternalPointerTagRange.Contains(tag) {
                // Only pointer-compression configurations set tags properly, so we cannot
                // CHECK here but merely improve the tag if present.
                let tag_name = crate::include::v8_internal::ToString(tag);
                name =
                    StringsStorage::GetFormatted((*this).names_, c"system / Foreign (%s)".as_ptr(), rt::va!(tag_name));
            }
            return Self::AddEntry_usize(this, object.address(), HeapEntry::kNative, name, size);
        }
        Self::AddEntry_Type(
            this,
            object,
            Self::GetSystemEntryType(this, object),
            Self::GetSystemEntryName(this, object),
        )
    }

    pub unsafe fn AddEntry_Type(
        this: *mut Self,
        object: Tagged_HeapObject,
        type_: HeapEntry_Type,
        name: *const i8,
    ) -> *mut HeapEntry {
        Self::AddEntry_usize(this, object.address(), type_, name, SizeForSnapshot(object) as usize)
    }

    pub unsafe fn AddEntry_usize(
        this: *mut Self,
        address: usize,
        type_: HeapEntry_Type,
        name: *const i8,
        size: usize,
    ) -> *mut HeapEntry {
        let object_id = HeapObjectsMap::FindOrAddEntry(
            (*this).heap_object_map_,
            address,
            size as u32,
            heap_objects_map_mark_entry_accessed::kYes,
            heap_objects_map_is_native_object::kNo,
        );
        let mut trace_node_id: u32 = 0;
        let allocation_tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot_));
        if !allocation_tracker.is_null() {
            trace_node_id =
                AddressToTraceMap::GetTraceNodeId(AllocationTracker::address_to_trace(allocation_tracker), address);
        }
        HeapSnapshot::AddEntry((*this).snapshot_, type_, name, object_id, size, trace_node_id)
    }

    pub unsafe fn GetSystemEntryName(this: *mut Self, object: Tagged_HeapObject) -> *const i8 {
        if IsMap_Tagged_HeapObject(object) {
            match Map::instance_type(Cast_Map_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()) as i32 {
                96 /* SHARED_SEQ_TWO_BYTE_STRING_TYPE */ => return c"system / Map (SharedSeqTwoByteString)".as_ptr(),
                104 /* SHARED_SEQ_ONE_BYTE_STRING_TYPE */ => return c"system / Map (SharedSeqOneByteString)".as_ptr(),
                64 /* SEQ_TWO_BYTE_STRING_TYPE */ => return c"system / Map (SeqTwoByteString)".as_ptr(),
                72 /* SEQ_ONE_BYTE_STRING_TYPE */ => return c"system / Map (SeqOneByteString)".as_ptr(),
                0 /* INTERNALIZED_TWO_BYTE_STRING_TYPE */ => return c"system / Map (InternalizedTwoByteString)".as_ptr(),
                8 /* INTERNALIZED_ONE_BYTE_STRING_TYPE */ => return c"system / Map (InternalizedOneByteString)".as_ptr(),
                2 /* EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => return c"system / Map (ExternalInternalizedTwoByteString)".as_ptr(),
                10 /* EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => return c"system / Map (ExternalInternalizedOneByteString)".as_ptr(),
                18 /* UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE */ => return c"system / Map (UncachedExternalInternalizedTwoByteString)".as_ptr(),
                26 /* UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE */ => return c"system / Map (UncachedExternalInternalizedOneByteString)".as_ptr(),
                82 /* UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => return c"system / Map (UncachedExternalTwoByteString)".as_ptr(),
                90 /* UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => return c"system / Map (UncachedExternalOneByteString)".as_ptr(),
                114 /* SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => return c"system / Map (SharedUncachedExternalTwoByteString)".as_ptr(),
                122 /* SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => return c"system / Map (SharedUncachedExternalOneByteString)".as_ptr(),
                98 /* SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE */ => return c"system / Map (SharedExternalTwoByteString)".as_ptr(),
                106 /* SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE */ => return c"system / Map (SharedExternalOneByteString)".as_ptr(),
                66 /* EXTERNAL_TWO_BYTE_STRING_TYPE */ => return c"system / Map (ExternalTwoByteString)".as_ptr(),
                74 /* EXTERNAL_ONE_BYTE_STRING_TYPE */ => return c"system / Map (ExternalOneByteString)".as_ptr(),
                65 /* CONS_TWO_BYTE_STRING_TYPE */ => return c"system / Map (ConsTwoByteString)".as_ptr(),
                73 /* CONS_ONE_BYTE_STRING_TYPE */ => return c"system / Map (ConsOneByteString)".as_ptr(),
                67 /* SLICED_TWO_BYTE_STRING_TYPE */ => return c"system / Map (SlicedTwoByteString)".as_ptr(),
                75 /* SLICED_ONE_BYTE_STRING_TYPE */ => return c"system / Map (SlicedOneByteString)".as_ptr(),
                69 /* THIN_TWO_BYTE_STRING_TYPE */ => return c"system / Map (ThinTwoByteString)".as_ptr(),
                77 /* THIN_ONE_BYTE_STRING_TYPE */ => return c"system / Map (ThinOneByteString)".as_ptr(),
                _ => return c"system / Map".as_ptr(),
            }
        }
        let type_ = Map::instance_type(HeapObject::map(object.op_arrow()).op_arrow());
        // Empty string names are special: TagObject can overwrite them, and devtools
        // will report them as "(internal array)".
        if IsFixedArray_InstanceType(type_) || IsFixedDoubleArray_InstanceType(type_) || IsByteArray_InstanceType(type_)
        {
            return rt::EMPTY.as_ptr();
        }
        match type_ {
            SYMBOL_TYPE => return c"system / Symbol".as_ptr(),
            BIG_INT_BASE_TYPE => return c"system / BigIntBase".as_ptr(),
            HEAP_NUMBER_TYPE => return c"system / HeapNumber".as_ptr(),
            ODDBALL_TYPE => return c"system / Oddball".as_ptr(),
            PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => return c"system / PromiseFulfillReactionJobTask".as_ptr(),
            PROMISE_REJECT_REACTION_JOB_TASK_TYPE => return c"system / PromiseRejectReactionJobTask".as_ptr(),
            ASYNC_RESUME_TASK_TYPE => return c"system / AsyncResumeTask".as_ptr(),
            CALLABLE_TASK_TYPE => return c"system / CallableTask".as_ptr(),
            CALLBACK_TASK_TYPE => return c"system / CallbackTask".as_ptr(),
            PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => return c"system / PromiseResolveThenableJobTask".as_ptr(),
            LOAD_HANDLER_TYPE => return c"system / LoadHandler".as_ptr(),
            STORE_HANDLER_TYPE => return c"system / StoreHandler".as_ptr(),
            ACCESS_CHECK_INFO_TYPE => return c"system / AccessCheckInfo".as_ptr(),
            ACCESSOR_PAIR_TYPE => return c"system / AccessorPair".as_ptr(),
            ALIASED_ARGUMENTS_ENTRY_TYPE => return c"system / AliasedArgumentsEntry".as_ptr(),
            ARRAY_BOILERPLATE_DESCRIPTION_TYPE => return c"system / ArrayBoilerplateDescription".as_ptr(),
            ASYNC_GENERATOR_REQUEST_TYPE => return c"system / AsyncGeneratorRequest".as_ptr(),
            BREAK_POINT_TYPE => return c"system / BreakPoint".as_ptr(),
            BREAK_POINT_INFO_TYPE => return c"system / BreakPointInfo".as_ptr(),
            BYTECODE_WRAPPER_TYPE => return c"system / BytecodeWrapper".as_ptr(),
            CALL_SITE_INFO_TYPE => return c"system / CallSiteInfo".as_ptr(),
            CLASS_BOILERPLATE_TYPE => return c"system / ClassBoilerplate".as_ptr(),
            CLASS_POSITIONS_TYPE => return c"system / ClassPositions".as_ptr(),
            CODE_WRAPPER_TYPE => return c"system / CodeWrapper".as_ptr(),
            DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"system / DebugScriptScopeInfo".as_ptr(),
            ENUM_CACHE_TYPE => return c"system / EnumCache".as_ptr(),
            ERROR_STACK_DATA_TYPE => return c"system / ErrorStackData".as_ptr(),
            FEEDBACK_CELL_TYPE => return c"system / FeedbackCell".as_ptr(),
            FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"system / ForInEnumeratorHolder".as_ptr(),
            FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"system / FunctionTemplateRareData".as_ptr(),
            MODULE_REQUEST_TYPE => return c"system / ModuleRequest".as_ptr(),
            PROMISE_CAPABILITY_TYPE => return c"system / PromiseCapability".as_ptr(),
            PROMISE_REACTION_TYPE => return c"system / PromiseReaction".as_ptr(),
            PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"system / PropertyDescriptorObject".as_ptr(),
            PROTOTYPE_INFO_TYPE => return c"system / PrototypeInfo".as_ptr(),
            PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return c"system / PrototypeSharedClosureInfo".as_ptr(),
            REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => return c"system / RegExpBoilerplateDescription".as_ptr(),
            REG_EXP_DATA_WRAPPER_TYPE => return c"system / RegExpDataWrapper".as_ptr(),
            SCRIPT_TYPE => return c"system / Script".as_ptr(),
            SCRIPT_OR_MODULE_TYPE => return c"system / ScriptOrModule".as_ptr(),
            SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => return c"system / SourceTextModuleInfoEntry".as_ptr(),
            STACK_FRAME_INFO_TYPE => return c"system / StackFrameInfo".as_ptr(),
            STACK_TRACE_INFO_TYPE => return c"system / StackTraceInfo".as_ptr(),
            TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"system / TemplateObjectDescription".as_ptr(),
            TUPLE2_TYPE => return c"system / Tuple2".as_ptr(),
            WASM_EXCEPTION_TAG_TYPE => return c"system / WasmExceptionTag".as_ptr(),
            UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
                return c"system / UncompiledDataWithPreparseDataAndJob".as_ptr();
            }
            UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
                return c"system / UncompiledDataWithoutPreparseDataWithJob".as_ptr();
            }
            ATOM_REG_EXP_DATA_TYPE => return c"system / AtomRegExpData".as_ptr(),
            IR_REG_EXP_DATA_TYPE => return c"system / IrRegExpData".as_ptr(),
            WASM_CAPI_FUNCTION_DATA_TYPE => return c"system / WasmCapiFunctionData".as_ptr(),
            WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"system / WasmExportedFunctionData".as_ptr(),
            BYTECODE_ARRAY_TYPE => return c"system / BytecodeArray".as_ptr(),
            CODE_TYPE => return c"system / Code".as_ptr(),
            DEBUG_INFO_TYPE => return c"system / DebugInfo".as_ptr(),
            INTERPRETER_DATA_TYPE => return c"system / InterpreterData".as_ptr(),
            WASM_DISPATCH_TABLE_TYPE => return c"system / WasmDispatchTable".as_ptr(),
            WASM_INTERNAL_FUNCTION_TYPE => return c"system / WasmInternalFunction".as_ptr(),
            WASM_SUSPENDER_OBJECT_TYPE => return c"system / WasmSuspenderObject".as_ptr(),
            WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"system / WasmTrustedInstanceData".as_ptr(),
            PROTECTED_FIXED_ARRAY_TYPE => return c"system / ProtectedFixedArray".as_ptr(),
            PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"system / ProtectedWeakFixedArray".as_ptr(),
            TRUSTED_BYTE_ARRAY_TYPE => return c"system / TrustedByteArray".as_ptr(),
            TRUSTED_FIXED_ARRAY_TYPE => return c"system / TrustedFixedArray".as_ptr(),
            TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"system / TrustedWeakFixedArray".as_ptr(),
            INSTRUCTION_STREAM_TYPE => return c"system / InstructionStream".as_ptr(),
            SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"system / SharedFunctionInfoWrapper".as_ptr(),
            TRUSTED_FOREIGN_TYPE => return c"system / TrustedForeign".as_ptr(),
            WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return c"system / WasmDispatchTableForImports".as_ptr(),
            WASM_IMPORT_DATA_TYPE => return c"system / WasmImportData".as_ptr(),
            WASM_CUSTOM_MAP_TYPE => return c"system / WasmCustomMap".as_ptr(),
            FOREIGN_TYPE => return c"system / Foreign".as_ptr(),
            EPHEMERON_HASH_TABLE_TYPE => return c"system / EphemeronHashTable".as_ptr(),
            GLOBAL_DICTIONARY_TYPE => return c"system / GlobalDictionary".as_ptr(),
            NAME_DICTIONARY_TYPE => return c"system / NameDictionary".as_ptr(),
            NAME_TO_INDEX_HASH_TABLE_TYPE => return c"system / NameToIndexHashTable".as_ptr(),
            NUMBER_DICTIONARY_TYPE => return c"system / NumberDictionary".as_ptr(),
            REGISTERED_SYMBOL_TABLE_TYPE => return c"system / RegisteredSymbolTable".as_ptr(),
            SIMPLE_NAME_DICTIONARY_TYPE => return c"system / SimpleNameDictionary".as_ptr(),
            SIMPLE_NUMBER_DICTIONARY_TYPE => return c"system / SimpleNumberDictionary".as_ptr(),
            ORDERED_HASH_MAP_TYPE => return c"system / OrderedHashMap".as_ptr(),
            ORDERED_HASH_SET_TYPE => return c"system / OrderedHashSet".as_ptr(),
            ORDERED_NAME_DICTIONARY_TYPE => return c"system / OrderedNameDictionary".as_ptr(),
            TRANSITION_ARRAY_TYPE => return c"system / TransitionArray".as_ptr(),
            BYTE_ARRAY_TYPE => return c"system / ByteArray".as_ptr(),
            CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"system / ClosureFeedbackCellArray".as_ptr(),
            FIXED_DOUBLE_ARRAY_TYPE => return c"system / FixedDoubleArray".as_ptr(),
            OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return c"system / ObjectBoilerplateDescription".as_ptr(),
            REG_EXP_MATCH_INFO_TYPE => return c"system / RegExpMatchInfo".as_ptr(),
            SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"system / SloppyArgumentsElements".as_ptr(),
            WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"system / WeakHomomorphicFixedArray".as_ptr(),
            AWAIT_CONTEXT_TYPE => return c"system / AwaitContext".as_ptr(),
            BLOCK_CONTEXT_TYPE => return c"system / BlockContext".as_ptr(),
            CATCH_CONTEXT_TYPE => return c"system / CatchContext".as_ptr(),
            DEBUG_EVALUATE_CONTEXT_TYPE => return c"system / DebugEvaluateContext".as_ptr(),
            EVAL_CONTEXT_TYPE => return c"system / EvalContext".as_ptr(),
            FUNCTION_CONTEXT_TYPE => return c"system / FunctionContext".as_ptr(),
            MODULE_CONTEXT_TYPE => return c"system / ModuleContext".as_ptr(),
            NATIVE_CONTEXT_TYPE => return c"system / NativeContext".as_ptr(),
            SCRIPT_CONTEXT_TYPE => return c"system / ScriptContext".as_ptr(),
            WITH_CONTEXT_TYPE => return c"system / WithContext".as_ptr(),
            TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return c"system / TurboshaftFloat64RangeType".as_ptr(),
            TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"system / TurboshaftFloat64SetType".as_ptr(),
            TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"system / TurboshaftWord32RangeType".as_ptr(),
            TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"system / TurboshaftWord32SetType".as_ptr(),
            TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"system / TurboshaftWord64RangeType".as_ptr(),
            TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"system / TurboshaftWord64SetType".as_ptr(),
            TURBOFAN_BITSET_TYPE_TYPE => return c"system / TurbofanBitsetType".as_ptr(),
            TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"system / TurbofanHeapConstantType".as_ptr(),
            TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => return c"system / TurbofanOtherNumberConstantType".as_ptr(),
            TURBOFAN_RANGE_TYPE_TYPE => return c"system / TurbofanRangeType".as_ptr(),
            TURBOFAN_UNION_TYPE_TYPE => return c"system / TurbofanUnionType".as_ptr(),
            SMALL_ORDERED_HASH_MAP_TYPE => return c"system / SmallOrderedHashMap".as_ptr(),
            SMALL_ORDERED_HASH_SET_TYPE => return c"system / SmallOrderedHashSet".as_ptr(),
            SMALL_ORDERED_NAME_DICTIONARY_TYPE => return c"system / SmallOrderedNameDictionary".as_ptr(),
            FUNCTION_TEMPLATE_INFO_TYPE => return c"system / FunctionTemplateInfo".as_ptr(),
            OBJECT_TEMPLATE_INFO_TYPE => return c"system / ObjectTemplateInfo".as_ptr(),
            DICTIONARY_TEMPLATE_INFO_TYPE => return c"system / DictionaryTemplateInfo".as_ptr(),
            SOURCE_TEXT_MODULE_TYPE => return c"system / SourceTextModule".as_ptr(),
            SYNTHETIC_MODULE_TYPE => return c"system / SyntheticModule".as_ptr(),
            ACCESSOR_INFO_TYPE => return c"system / AccessorInfo".as_ptr(),
            ALLOCATION_SITE_TYPE => return c"system / AllocationSite".as_ptr(),
            ARRAY_LIST_TYPE => return c"system / ArrayList".as_ptr(),
            CELL_TYPE => return c"system / Cell".as_ptr(),
            CONTEXT_CELL_TYPE => return c"system / ContextCell".as_ptr(),
            COVERAGE_INFO_TYPE => return c"system / CoverageInfo".as_ptr(),
            CPP_GCMANAGED_BASE_TYPE => return c"system / CppGCManagedBase".as_ptr(),
            CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"system / CppHeapExternalObject".as_ptr(),
            DESCRIPTOR_ARRAY_TYPE => return c"system / DescriptorArray".as_ptr(),
            DOUBLE_STRING_CACHE_TYPE => return c"system / DoubleStringCache".as_ptr(),
            EMBEDDER_DATA_ARRAY_TYPE => return c"system / EmbedderDataArray".as_ptr(),
            FEEDBACK_METADATA_TYPE => return c"system / FeedbackMetadata".as_ptr(),
            FEEDBACK_VECTOR_TYPE => return c"system / FeedbackVector".as_ptr(),
            FILLER_TYPE => return c"system / Filler".as_ptr(),
            FREE_SPACE_TYPE => return c"system / FreeSpace".as_ptr(),
            HASH_SEED_WRAPPER_TYPE => return c"system / HashSeedWrapper".as_ptr(),
            HOLE_TYPE => return c"system / Hole".as_ptr(),
            INTERCEPTOR_INFO_TYPE => return c"system / InterceptorInfo".as_ptr(),
            MEGA_DOM_HANDLER_TYPE => return c"system / MegaDomHandler".as_ptr(),
            ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => return c"system / OnHeapBasicBlockProfilerData".as_ptr(),
            PREPARSE_DATA_TYPE => return c"system / PreparseData".as_ptr(),
            PROPERTY_ARRAY_TYPE => return c"system / PropertyArray".as_ptr(),
            PROPERTY_CELL_TYPE => return c"system / PropertyCell".as_ptr(),
            SCOPE_INFO_TYPE => return c"system / ScopeInfo".as_ptr(),
            SCRIPT_CONTEXT_TABLE_TYPE => return c"system / ScriptContextTable".as_ptr(),
            SHARED_FUNCTION_INFO_TYPE => return c"system / SharedFunctionInfo".as_ptr(),
            SORT_STATE_TYPE => return c"system / SortState".as_ptr(),
            SWISS_NAME_DICTIONARY_TYPE => return c"system / SwissNameDictionary".as_ptr(),
            UNINITIALIZED_HEAP_NUMBER_TYPE => return c"system / UninitializedHeapNumber".as_ptr(),
            WASM_CONTINUATION_OBJECT_TYPE => return c"system / WasmContinuationObject".as_ptr(),
            WASM_FAST_API_CALL_DATA_TYPE => return c"system / WasmFastApiCallData".as_ptr(),
            WASM_FUNC_REF_TYPE => return c"system / WasmFuncRef".as_ptr(),
            WASM_RESUME_DATA_TYPE => return c"system / WasmResumeData".as_ptr(),
            WASM_STACK_OBJECT_TYPE => return c"system / WasmStackObject".as_ptr(),
            WASM_STRING_VIEW_ITER_TYPE => return c"system / WasmStringViewIter".as_ptr(),
            WASM_TYPE_INFO_TYPE => return c"system / WasmTypeInfo".as_ptr(),
            WEAK_ARRAY_LIST_TYPE => return c"system / WeakArrayList".as_ptr(),
            WEAK_CELL_TYPE => return c"system / WeakCell".as_ptr(),
            WASM_ARRAY_TYPE => return c"system / WasmArray".as_ptr(),
            WASM_STRUCT_TYPE => return c"system / WasmStruct".as_ptr(),
            JS_PROXY_TYPE => return c"system / JSProxy".as_ptr(),
            JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"system / JSDeferredModuleNamespace".as_ptr(),
            JS_GLOBAL_OBJECT_TYPE => return c"system / JSGlobalObject".as_ptr(),
            JS_GLOBAL_PROXY_TYPE => return c"system / JSGlobalProxy".as_ptr(),
            JS_SPECIAL_API_OBJECT_TYPE => return c"system / JSSpecialApiObject".as_ptr(),
            JS_PRIMITIVE_WRAPPER_TYPE => return c"system / JSPrimitiveWrapper".as_ptr(),
            JS_LAST_DUMMY_API_OBJECT_TYPE => return c"system / JSLastDummyApiObject".as_ptr(),
            JS_DATA_VIEW_TYPE => return c"system / JSDataView".as_ptr(),
            JS_RAB_GSAB_DATA_VIEW_TYPE => return c"system / JSRabGsabDataView".as_ptr(),
            JS_DETACHED_TYPED_ARRAY_TYPE => return c"system / JSDetachedTypedArray".as_ptr(),
            JS_ARRAY_BUFFER_TYPE => return c"system / JSArrayBuffer".as_ptr(),
            JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => return c"system / JSFunctionWithoutPrototype".as_ptr(),
            BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Bigint64TypedArrayConstructor".as_ptr(),
            BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Biguint64TypedArrayConstructor".as_ptr(),
            FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Float16TypedArrayConstructor".as_ptr(),
            FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Float32TypedArrayConstructor".as_ptr(),
            FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Float64TypedArrayConstructor".as_ptr(),
            INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int16TypedArrayConstructor".as_ptr(),
            INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int32TypedArrayConstructor".as_ptr(),
            INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int8TypedArrayConstructor".as_ptr(),
            UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint16TypedArrayConstructor".as_ptr(),
            UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint32TypedArrayConstructor".as_ptr(),
            UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint8ClampedTypedArrayConstructor".as_ptr();
            }
            UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint8TypedArrayConstructor".as_ptr(),
            JS_ARRAY_CONSTRUCTOR_TYPE => return c"system / JSArrayConstructor".as_ptr(),
            JS_PROMISE_CONSTRUCTOR_TYPE => return c"system / JSPromiseConstructor".as_ptr(),
            JS_REG_EXP_CONSTRUCTOR_TYPE => return c"system / JSRegExpConstructor".as_ptr(),
            JS_CLASS_CONSTRUCTOR_TYPE => return c"system / JSClassConstructor".as_ptr(),
            JS_BOUND_FUNCTION_TYPE => return c"system / JSBoundFunction".as_ptr(),
            JS_WRAPPED_FUNCTION_TYPE => return c"system / JSWrappedFunction".as_ptr(),
            JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"system / JSArrayIteratorPrototype".as_ptr(),
            JS_ITERATOR_PROTOTYPE_TYPE => return c"system / JSIteratorPrototype".as_ptr(),
            JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"system / JSMapIteratorPrototype".as_ptr(),
            JS_OBJECT_PROTOTYPE_TYPE => return c"system / JSObjectPrototype".as_ptr(),
            JS_PROMISE_PROTOTYPE_TYPE => return c"system / JSPromisePrototype".as_ptr(),
            JS_REG_EXP_PROTOTYPE_TYPE => return c"system / JSRegExpPrototype".as_ptr(),
            JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"system / JSSetIteratorPrototype".as_ptr(),
            JS_SET_PROTOTYPE_TYPE => return c"system / JSSetPrototype".as_ptr(),
            JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"system / JSStringIteratorPrototype".as_ptr(),
            JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"system / JSTypedArrayPrototype".as_ptr(),
            JS_ITERATOR_CONCAT_HELPER_TYPE => return c"system / JSIteratorConcatHelper".as_ptr(),
            JS_ITERATOR_DROP_HELPER_TYPE => return c"system / JSIteratorDropHelper".as_ptr(),
            JS_ITERATOR_FILTER_HELPER_TYPE => return c"system / JSIteratorFilterHelper".as_ptr(),
            JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"system / JSIteratorFlatMapHelper".as_ptr(),
            JS_ITERATOR_MAP_HELPER_TYPE => return c"system / JSIteratorMapHelper".as_ptr(),
            JS_ITERATOR_TAKE_HELPER_TYPE => return c"system / JSIteratorTakeHelper".as_ptr(),
            JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"system / JSIteratorZipKeyedHelper".as_ptr(),
            JS_MAP_KEY_ITERATOR_TYPE => return c"system / JSMapKeyIterator".as_ptr(),
            JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"system / JSMapKeyValueIterator".as_ptr(),
            JS_MAP_VALUE_ITERATOR_TYPE => return c"system / JSMapValueIterator".as_ptr(),
            JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"system / JSSetKeyValueIterator".as_ptr(),
            JS_SET_VALUE_ITERATOR_TYPE => return c"system / JSSetValueIterator".as_ptr(),
            JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"system / JSAsyncDisposableStack".as_ptr(),
            JS_SYNC_DISPOSABLE_STACK_TYPE => return c"system / JSSyncDisposableStack".as_ptr(),
            JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"system / JSAsyncFunctionObject".as_ptr(),
            JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"system / JSAsyncGeneratorObject".as_ptr(),
            JS_MAP_TYPE => return c"system / JSMap".as_ptr(),
            JS_SET_TYPE => return c"system / JSSet".as_ptr(),
            JS_PROMISE_TYPE => return c"system / JSPromise".as_ptr(),
            JS_WEAK_MAP_TYPE => return c"system / JSWeakMap".as_ptr(),
            JS_WEAK_SET_TYPE => return c"system / JSWeakSet".as_ptr(),
            JS_ARGUMENTS_OBJECT_TYPE => return c"system / JSArgumentsObject".as_ptr(),
            JS_ARRAY_TYPE => return c"system / JSArray".as_ptr(),
            JS_ARRAY_ITERATOR_TYPE => return c"system / JSArrayIterator".as_ptr(),
            JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"system / JSAsyncFromSyncIterator".as_ptr(),
            JS_COLLATOR_TYPE => return c"system / JSCollator".as_ptr(),
            JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"system / JSContextExtensionObject".as_ptr(),
            JS_DATE_TYPE => return c"system / JSDate".as_ptr(),
            JS_DATE_TIME_FORMAT_TYPE => return c"system / JSDateTimeFormat".as_ptr(),
            JS_DISPLAY_NAMES_TYPE => return c"system / JSDisplayNames".as_ptr(),
            JS_DURATION_FORMAT_TYPE => return c"system / JSDurationFormat".as_ptr(),
            JS_ERROR_TYPE => return c"system / JSError".as_ptr(),
            JS_EXTERNAL_OBJECT_TYPE => return c"system / JSExternalObject".as_ptr(),
            JS_FINALIZATION_REGISTRY_TYPE => return c"system / JSFinalizationRegistry".as_ptr(),
            JS_LIST_FORMAT_TYPE => return c"system / JSListFormat".as_ptr(),
            JS_LOCALE_TYPE => return c"system / JSLocale".as_ptr(),
            JS_MESSAGE_OBJECT_TYPE => return c"system / JSMessageObject".as_ptr(),
            JS_NUMBER_FORMAT_TYPE => return c"system / JSNumberFormat".as_ptr(),
            JS_PLURAL_RULES_TYPE => return c"system / JSPluralRules".as_ptr(),
            JS_RAW_JSON_TYPE => return c"system / JSRawJson".as_ptr(),
            JS_REG_EXP_TYPE => return c"system / JSRegExp".as_ptr(),
            JS_REG_EXP_STRING_ITERATOR_TYPE => return c"system / JSRegExpStringIterator".as_ptr(),
            JS_RELATIVE_TIME_FORMAT_TYPE => return c"system / JSRelativeTimeFormat".as_ptr(),
            JS_SEGMENT_ITERATOR_TYPE => return c"system / JSSegmentIterator".as_ptr(),
            JS_SEGMENTER_TYPE => return c"system / JSSegmenter".as_ptr(),
            JS_SEGMENTS_TYPE => return c"system / JSSegments".as_ptr(),
            JS_SHADOW_REALM_TYPE => return c"system / JSShadowRealm".as_ptr(),
            JS_STRING_ITERATOR_TYPE => return c"system / JSStringIterator".as_ptr(),
            JS_TEMPORAL_DURATION_TYPE => return c"system / JSTemporalDuration".as_ptr(),
            JS_TEMPORAL_INSTANT_TYPE => return c"system / JSTemporalInstant".as_ptr(),
            JS_TEMPORAL_PLAIN_DATE_TYPE => return c"system / JSTemporalPlainDate".as_ptr(),
            JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"system / JSTemporalPlainDateTime".as_ptr(),
            JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"system / JSTemporalPlainMonthDay".as_ptr(),
            JS_TEMPORAL_PLAIN_TIME_TYPE => return c"system / JSTemporalPlainTime".as_ptr(),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"system / JSTemporalPlainYearMonth".as_ptr(),
            JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"system / JSTemporalZonedDateTime".as_ptr(),
            JS_V8_BREAK_ITERATOR_TYPE => return c"system / JSV8BreakIterator".as_ptr(),
            JS_VALID_ITERATOR_WRAPPER_TYPE => return c"system / JSValidIteratorWrapper".as_ptr(),
            JS_WEAK_REF_TYPE => return c"system / JSWeakRef".as_ptr(),
            WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"system / WasmCustomMapWrapper".as_ptr(),
            WASM_EXCEPTION_PACKAGE_TYPE => return c"system / WasmExceptionPackage".as_ptr(),
            WASM_GLOBAL_OBJECT_TYPE => return c"system / WasmGlobalObject".as_ptr(),
            WASM_INSTANCE_OBJECT_TYPE => return c"system / WasmInstanceObject".as_ptr(),
            WASM_MEMORY_OBJECT_TYPE => return c"system / WasmMemoryObject".as_ptr(),
            WASM_MODULE_OBJECT_TYPE => return c"system / WasmModuleObject".as_ptr(),
            WASM_SUSPENDING_OBJECT_TYPE => return c"system / WasmSuspendingObject".as_ptr(),
            WASM_TABLE_OBJECT_TYPE => return c"system / WasmTableObject".as_ptr(),
            WASM_TAG_OBJECT_TYPE => return c"system / WasmTagObject".as_ptr(),
            WASM_VALUE_OBJECT_TYPE => return c"system / WasmValueObject".as_ptr(),
            UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => return c"system / UncompiledDataWithPreparseData".as_ptr(),
            UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                return c"system / UncompiledDataWithoutPreparseData".as_ptr();
            }
            REG_EXP_DATA_TYPE => return c"system / RegExpData".as_ptr(),
            WASM_FUNCTION_DATA_TYPE => return c"system / WasmFunctionData".as_ptr(),
            MAP_TYPE => return c"system / Map".as_ptr(),
            FIXED_ARRAY_TYPE => return c"system / FixedArray".as_ptr(),
            HASH_TABLE_TYPE => return c"system / HashTable".as_ptr(),
            WEAK_FIXED_ARRAY_TYPE => return c"system / WeakFixedArray".as_ptr(),
            JS_OBJECT_TYPE => return c"system / JSObject".as_ptr(),
            JS_MODULE_NAMESPACE_TYPE => return c"system / JSModuleNamespace".as_ptr(),
            JS_API_OBJECT_TYPE => return c"system / JSApiObject".as_ptr(),
            JS_TYPED_ARRAY_TYPE => return c"system / JSTypedArray".as_ptr(),
            JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"system / JSFunctionWithPrototype".as_ptr(),
            JS_ITERATOR_ZIP_HELPER_TYPE => return c"system / JSIteratorZipHelper".as_ptr(),
            JS_DISPOSABLE_STACK_BASE_TYPE => return c"system / JSDisposableStackBase".as_ptr(),
            JS_GENERATOR_OBJECT_TYPE => return c"system / JSGeneratorObject".as_ptr(),
            JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => return c"system / JSObjectWithEmbedderSlots".as_ptr(),
            SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SEQ_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SEQ_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            CONS_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            CONS_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SLICED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SLICED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            THIN_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            THIN_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            WASM_NULL_TYPE => return c"system / WasmNull".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetSystemEntryType(this: *mut Self, object: Tagged_HeapObject) -> HeapEntry_Type {
        let type_ = Map::instance_type(HeapObject::map(object.op_arrow()).op_arrow());
        if IsAllocationSite_InstanceType(type_)
            || IsArrayBoilerplateDescription_InstanceType(type_)
            || IsBytecodeArray_InstanceType(type_)
            || IsBytecodeWrapper_InstanceType(type_)
            || IsClosureFeedbackCellArray_InstanceType(type_)
            || IsCode_InstanceType(type_)
            || IsCodeWrapper_InstanceType(type_)
            || IsFeedbackCell_InstanceType(type_)
            || IsFeedbackMetadata_InstanceType(type_)
            || IsFeedbackVector_InstanceType(type_)
            || IsInstructionStream_InstanceType(type_)
            || IsInterpreterData_InstanceType(type_)
            || IsLoadHandler_InstanceType(type_)
            || IsObjectBoilerplateDescription_InstanceType(type_)
            || IsPreparseData_InstanceType(type_)
            || IsRegExpBoilerplateDescription_InstanceType(type_)
            || IsScopeInfo_InstanceType(type_)
            || IsStoreHandler_InstanceType(type_)
            || IsTemplateObjectDescription_InstanceType(type_)
            || IsTurbofanType_InstanceType(type_)
            || IsUncompiledData_InstanceType(type_)
        {
            return HeapEntry::kCode;
        }
        // This check must come second, because some subtypes of FixedArray are
        // determined above to represent code content.
        if IsFixedArray_InstanceType(type_) || IsFixedDoubleArray_InstanceType(type_) || IsByteArray_InstanceType(type_)
        {
            return HeapEntry::kArray;
        }
        // Maps in read-only space are for internal V8 data, not user-defined object
        // shapes.
        if (IsMap_InstanceType(type_) && !MemoryChunk::InReadOnlySpace(MemoryChunk::FromHeapObject_HeapObject(object)))
            || IsDescriptorArray_InstanceType(type_)
            || IsTransitionArray_InstanceType(type_)
            || IsPrototypeInfo_InstanceType(type_)
            || IsEnumCache_InstanceType(type_)
        {
            return HeapEntry::kObjectShape;
        }
        HeapEntry::kNative
    }

    pub unsafe fn PopulateLineEnds(this: *mut Self) {
        let mut scripts = vector_Handle_Script::new();
        let _scripts = rt::guard(&raw mut scripts);
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        {
            rt::large!(iterator, Script_Iterator_);
            Script_Iterator_::ctor(iterator, Self::isolate(this));
            let mut script = Script_Iterator_::Next(iterator);
            while !script.base.is_null() {
                if !Script::has_line_ends(script.op_arrow()) {
                    vector_Handle_Script::push_back(&raw mut scripts, &mut handle_Script(script, Self::isolate(this)));
                }
                script = Script_Iterator_::Next(iterator);
            }
        }
        for script in rt::each(
            vector_Handle_Script::begin(&raw mut scripts).__i_,
            vector_Handle_Script::end(&raw mut scripts).__i_,
        ) {
            let no_gc = DisallowGarbageCollection::new();
            {
                rt::large_temp!(t_1, SmallVector_i32_32);
                HeapSnapshot::AddScriptLineEnds((*this).snapshot_, Script::id((*script).op_arrow().op_arrow()), {
                    Script::GetLineEnds(t_1.p(), (*script).op_arrow().op_arrow(), &raw const no_gc);
                    t_1.live()
                });
            }
        }
    }

    pub unsafe fn RecordScriptSources(this: *mut Self) {
        rt::large!(iterator, Script_Iterator_);
        Script_Iterator_::ctor(iterator, Self::isolate(this));
        let mut script = Script_Iterator_::Next(iterator);
        while !script.base.is_null() {
            'next: {
                let source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base);
                if !IsString(source) {
                    break 'next;
                }
                // While script sources are flattened, the source isn't guaranteed to be a
                // sequential string. A ConsString for example flattens to
                // ConsString(<flattened>, "").
                let mut current = Cast_String__Object_Tagged(source, SourceLocation::CurrentIfDebug());
                while raw_hash_set_2ab8::insert(&raw mut (*this).script_sources_.base, current).second {
                    if IsConsString(current.base) {
                        current = ConsString::first(
                            Cast_ConsString_String__Tagged(current, SourceLocation::CurrentIfDebug()).op_arrow(),
                        );
                    } else if IsSlicedString_Tagged_HeapObject(current.base) {
                        current = SlicedString::parent(
                            Cast_SlicedString_String__Tagged(current, SourceLocation::CurrentIfDebug()).op_arrow(),
                        );
                    } else if IsThinString_Tagged_HeapObject(current.base) {
                        Tagged_String_::op_assign_InternalizedString(
                            &raw mut current,
                            ThinString::actual(
                                Cast_ThinString_String__Tagged(current, SourceLocation::CurrentIfDebug()).op_arrow(),
                            ),
                        );
                    } else {
                        break;
                    }
                }
            }
            script = Script_Iterator_::Next(iterator);
        }
    }

    pub unsafe fn EstimateObjectsCount(this: *mut Self) -> u32 {
        let mut it = rt::room!(CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(&raw mut it, (*this).heap_, HeapObjectIterator::kNoFiltering);
        let _it = rt::guard(&raw mut it);
        let mut objects_count: u32 = 0;
        // Avoid overflowing the objects count. In worst case, we will show the same
        // progress for a longer period of time, but we do not expect to have that
        // many objects.
        while !CombinedHeapObjectIterator::Next(&raw mut it).is_null() && objects_count != u32::MAX {
            objects_count = objects_count.wrapping_add(1);
        }
        objects_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedReferencesExtractor {
    pub base: ObjectVisitorWithCageBases,
    pub generator_: *mut V8HeapExplorer,
    pub parent_obj_: Tagged_HeapObject,
    pub parent_start_: CompressedMaybeObjectSlot,
    pub parent_end_: CompressedMaybeObjectSlot,
    pub parent_: *mut HeapEntry,
    pub next_index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedReferencesExtractor_vtable {
    pub destroy: unsafe fn(*mut IndexedReferencesExtractor),
    pub delete: unsafe fn(*mut IndexedReferencesExtractor),
    pub VisitPointers: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut IndexedReferencesExtractor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut IndexedReferencesExtractor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut IndexedReferencesExtractor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut IndexedReferencesExtractor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut IndexedReferencesExtractor, usize),
}

pub static IndexedReferencesExtractor_VTABLE: rt::Const<(rt::VTable<IndexedReferencesExtractor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IndexedReferencesExtractor_vtable {
            destroy: IndexedReferencesExtractor::dtor,
            delete: |p0| unsafe {
                IndexedReferencesExtractor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCodeTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitEmbeddedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::VisitJSDispatchTableEntry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { IndexedReferencesExtractor::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl IndexedReferencesExtractor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases); }

    #[inline]
    pub unsafe fn new(generator: *mut V8HeapExplorer, parent_obj: Tagged_HeapObject, parent: *mut HeapEntry) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::new_Isolate_ptr(V8HeapExplorer::isolate(generator)),
            generator_: generator,
            parent_obj_: parent_obj,
            parent_start_: rt::room!(CompressedMaybeObjectSlot),
            parent_end_: rt::room!(CompressedMaybeObjectSlot),
            parent_: std::ptr::null_mut::<HeapEntry>(),
            next_index_: 0,
        };
        this.base.base.vptr = &raw const IndexedReferencesExtractor_VTABLE.0.0.slots as *const rt::Table;
        this.parent_start_ = HeapObject::RawMaybeWeakField(this.parent_obj_.op_arrow(), 0);
        this.parent_end_ =
            HeapObject::RawMaybeWeakField(this.parent_obj_.op_arrow(), HeapObject::Size(this.parent_obj_.op_arrow()));
        this.parent_ = parent;
        this.next_index_ = 0;
        this
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            host,
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(start.base),
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(end.base),
        );
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, object: Tagged_HeapObject) {
        Self::VisitSlotImpl_PtrComprCageBase_d39d(
            this,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            HeapObject::map_slot(object.op_arrow()),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let _cmp = CmpLEImpl_90f3((*this).parent_start_, start);
        rt::check!(_cmp, V8_Fatal, c"parent_start_ <= start");
        let _cmp = CmpLEImpl_90f3(end, (*this).parent_end_);
        rt::check!(_cmp, V8_Fatal, c"end <= parent_end_");
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::VisitSlotImpl_PtrComprCageBase_ee8f(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                slot,
            );
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        Self::VisitSlotImpl_PtrComprCageBase_298b(
            this,
            ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases),
            slot,
        );
    }

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        Self::VisitSlotImpl_Isolate_ptr_TrustedPointerSlot(this, V8HeapExplorer::isolate((*this).generator_), slot);
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer(this: *mut Self, host: Tagged_TrustedObject, slot: ProtectedPointerSlot) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(kNullAddress);
        Self::VisitSlotImpl_PtrComprCageBase_bdbb(this, unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_TrustedObject,
        slot: ProtectedMaybeObjectSlot,
    ) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(kNullAddress);
        Self::VisitSlotImpl_PtrComprCageBase_3439(this, unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry(this: *mut Self, host: Tagged_HeapObject, handle: JSDispatchHandle) {
        // TODO(saelo): implement proper support for these fields here, similar to
        // how we handle indirect pointer or protected pointer fields.
        // Currently we only expect to see FeedbackCells or JSFunctions here.
        if IsJSFunction_Tagged_HeapObject(host) {
            let field_index = (offset_of!(JSFunction, dispatch_handle_) / kTaggedSize as usize) as i32;
            rt::check!(
                vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool(),
                V8_Fatal,
                c"generator_->visited_fields_[field_index]"
            );
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else if !(IsCode_Tagged_HeapObject(host)
            || IsFeedbackCell_Tagged_HeapObject(host)
            || IsInstructionStream(host))
        {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_Isolate_ptr_TrustedPointerSlot(
        this: *mut Self,
        isolate_or_cage_base: *mut Isolate,
        slot: TrustedPointerSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_TrustedPointerSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value =
                TrustedPointerSlot::load(&raw const slot, IsolateForSandbox::new_Isolate(isolate_or_cage_base));
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_PtrComprCageBase_ee8f(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedMaybeObjectSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_CompressedMaybeObjectSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value: Tagged_MaybeObject = slot.load_PtrComprCageBase(isolate_or_cage_base);
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_PtrComprCageBase_d39d(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedObjectSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_CompressedObjectSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value: Tagged_Object = slot.load_PtrComprCageBase(isolate_or_cage_base);
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_PtrComprCageBase_3439(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: ProtectedMaybeObjectSlot,
    ) {
        let field_index = (slot.base.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_ProtectedMaybeObjectSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value: Tagged_MaybeObject = slot.base.load_PtrComprCageBase(isolate_or_cage_base);
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_PtrComprCageBase_298b(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: InstructionStreamSlot,
    ) {
        let field_index = (slot.base.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_InstructionStreamSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value: Tagged_Object = slot.base.load(isolate_or_cage_base);
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitSlotImpl_PtrComprCageBase_bdbb(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: ProtectedPointerSlot,
    ) {
        let field_index = (slot.base.base.address().wrapping_sub((*this).parent_start_.base.address()) as i32 as usize
            / SlotBase_ProtectedPointerSlot_u32_4::kSlotDataSize) as i32;
        if vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize).to_bool() {
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index(&raw mut (*(*this).generator_).visited_fields_, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = Tagged_HeapObject::new();
            let loaded_value: Tagged_Object = slot.base.load_PtrComprCageBase(isolate_or_cage_base);
            if loaded_value.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::VisitHeapObjectImpl(this, heap_object, field_index);
            } else if loaded_value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                V8HeapExplorer::SetWeakReference(
                    (*this).generator_,
                    (*this).parent_,
                    {
                        let v_1 = (*this).next_index_;
                        (*this).next_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_c1160(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn VisitHeapObjectImpl(this: *mut Self, heap_object: Tagged_HeapObject, field_index: i32) {
        // The last parameter {field_offset} is only used to check some well-known
        // skipped references, so passing -1 * kTaggedSize for objects embedded
        // into code is fine.
        V8HeapExplorer::SetHiddenReference(
            (*this).generator_,
            (*this).parent_obj_,
            (*this).parent_,
            {
                let v_1 = (*this).next_index_;
                (*this).next_index_ = v_1.wrapping_add(1);
                v_1
            },
            Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
            field_index.wrapping_mul(kTaggedSize),
        );
    }
}

impl V8HeapExplorer {
    pub unsafe fn ExtractReferences(this: *mut Self, entry: *mut HeapEntry, obj: Tagged_HeapObject) {
        if IsJSGlobalProxy_Tagged_HeapObject(obj) {
            Self::ExtractJSGlobalProxyReferences(
                this,
                entry,
                Cast_JSGlobalProxy_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsJSArrayBuffer_Tagged_HeapObject(obj) {
            Self::ExtractJSArrayBufferReferences(
                this,
                entry,
                Cast_JSArrayBuffer_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsJSObject_Tagged_HeapObject(obj) {
            if IsJSWeakSet_Tagged_HeapObject(obj) {
                Self::ExtractJSWeakCollectionReferences(
                    this,
                    entry,
                    Tagged_JSWeakCollection::new_JSWeakSet(Cast_JSWeakSet_HeapObject_Tagged(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            } else if IsJSWeakMap_Tagged_HeapObject(obj) {
                Self::ExtractJSWeakCollectionReferences(
                    this,
                    entry,
                    Tagged_JSWeakCollection::new_JSWeakMap(Cast_JSWeakMap_HeapObject_Tagged(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            } else if IsJSSet_Tagged_HeapObject(obj) {
                Self::ExtractJSCollectionReferences(
                    this,
                    entry,
                    Tagged_JSCollection::new_JSSet(Cast_JSSet_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug())),
                );
            } else if IsJSMap_Tagged_HeapObject(obj) {
                Self::ExtractJSCollectionReferences(
                    this,
                    entry,
                    Tagged_JSCollection::new_JSMap(Cast_JSMap_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug())),
                );
            } else if IsJSPromise_Tagged_HeapObject(obj) {
                Self::ExtractJSPromiseReferences(
                    this,
                    entry,
                    Cast_JSPromise_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                );
            } else if IsJSGeneratorObject_Tagged_HeapObject(obj) {
                Self::ExtractJSGeneratorObjectReferences(this, entry, Cast_65ef(obj, SourceLocation::CurrentIfDebug()));
            } else if IsJSWeakRef_Tagged_HeapObject(obj) {
                Self::ExtractJSWeakRefReferences(
                    this,
                    entry,
                    Cast_JSWeakRef_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                );
            } else if IsJSDisposableStackBase(obj) {
                Self::ExtractJSDisposableStackReferences(this, entry, Cast_9390(obj, SourceLocation::CurrentIfDebug()));
            } else if IsWasmInstanceObject_Tagged_HeapObject(obj) {
                Self::ExtractWasmInstanceObjectReferences(
                    this,
                    Cast_08a9(obj, SourceLocation::CurrentIfDebug()),
                    entry,
                );
            } else if IsWasmModuleObject_Tagged_HeapObject(obj) {
                Self::ExtractWasmModuleObjectReferences(
                    this,
                    Cast_WasmModuleObject_51c7(obj, SourceLocation::CurrentIfDebug()),
                    entry,
                );
            }
            Self::ExtractJSObjectReferences(
                this,
                entry,
                Cast_JSObject_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsString_Tagged_HeapObject(obj) {
            Self::ExtractStringReferences(
                this,
                entry,
                Cast_String__HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsSymbol_Tagged_HeapObject(obj) {
            Self::ExtractSymbolReferences(
                this,
                entry,
                Cast_Symbol_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWasmCustomMap_Tagged_HeapObject(obj) {
            // Must check this before {IsMap} below due to instance type ranges.
            Self::ExtractWasmCustomMapReferences(
                this,
                Cast_WasmCustomMap_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                entry,
            );
        } else if IsMap_Tagged_HeapObject(obj) {
            Self::ExtractMapReferences(this, entry, Cast_Map_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()));
        } else if IsSharedFunctionInfo_Tagged_HeapObject(obj) {
            Self::ExtractSharedFunctionInfoReferences(this, entry, Cast_d483(obj, SourceLocation::CurrentIfDebug()));
        } else if IsScript_Tagged_HeapObject(obj) {
            Self::ExtractScriptReferences(
                this,
                entry,
                Cast_Script_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsAccessorInfo_Tagged_HeapObject(obj) {
            Self::ExtractAccessorInfoReferences(
                this,
                entry,
                Cast_AccessorInfo_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsAccessorPair_Tagged_HeapObject(obj) {
            Self::ExtractAccessorPairReferences(
                this,
                entry,
                Cast_AccessorPair_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if Is_Code_HeapObject(obj) {
            Self::ExtractCodeReferences(
                this,
                entry,
                TrustedCast_Code_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if Is_InstructionStream_HeapObject(obj) {
            Self::ExtractInstructionStreamReferences(
                this,
                entry,
                TrustedCast_d4f4(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsCell_Tagged_HeapObject(obj) {
            Self::ExtractCellReferences(
                this,
                entry,
                Cast_Cell_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsFeedbackCell_Tagged_HeapObject(obj) {
            Self::ExtractFeedbackCellReferences(
                this,
                entry,
                Cast_FeedbackCell_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsPropertyCell_Tagged_HeapObject(obj) {
            Self::ExtractPropertyCellReferences(
                this,
                entry,
                Cast_PropertyCell_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsPrototypeInfo_Tagged_HeapObject(obj) {
            Self::ExtractPrototypeInfoReferences(
                this,
                entry,
                Cast_PrototypeInfo_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsAllocationSite_Tagged_HeapObject(obj) {
            Self::ExtractAllocationSiteReferences(
                this,
                entry,
                Cast_AllocationSite_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsArrayBoilerplateDescription_Tagged_HeapObject(obj) {
            Self::ExtractArrayBoilerplateDescriptionReferences(
                this,
                entry,
                Cast_068c(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsRegExpBoilerplateDescription_Tagged_HeapObject(obj) {
            Self::ExtractRegExpBoilerplateDescriptionReferences(
                this,
                entry,
                Cast_22b1(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsFeedbackVector_Tagged_HeapObject(obj) {
            Self::ExtractFeedbackVectorReferences(
                this,
                entry,
                Cast_FeedbackVector_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsDescriptorArray_Tagged_HeapObject(obj) {
            Self::ExtractDescriptorArrayReferences(
                this,
                entry,
                Cast_DescriptorArray_69b7(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsEnumCache(obj) {
            Self::ExtractEnumCacheReferences(
                this,
                entry,
                Cast_EnumCache_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsTransitionArray(obj) {
            Self::ExtractTransitionArrayReferences(
                this,
                entry,
                Cast_TransitionArray_76be(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWeakFixedArray_Tagged_HeapObject(obj) {
            Self::ExtractWeakArrayReferences_WeakFixedArray(
                this,
                WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
                entry,
                Cast_WeakFixedArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWeakArrayList_Tagged_HeapObject(obj) {
            Self::ExtractWeakArrayReferences_WeakArrayList(
                this,
                WeakArrayList::kHeaderSize as i32,
                entry,
                Cast_WeakArrayList_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsContext_Tagged_HeapObject(obj) {
            Self::ExtractContextReferences(
                this,
                entry,
                Cast_Context_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsEphemeronHashTable(obj) {
            Self::ExtractEphemeronHashTableReferences(this, entry, Cast_605f(obj, SourceLocation::CurrentIfDebug()));
        } else if IsFixedArray_Tagged_HeapObject(obj) {
            Self::ExtractFixedArrayReferences(
                this,
                entry,
                Cast_FixedArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWeakCell(obj) {
            Self::ExtractWeakCellReferences(
                this,
                entry,
                Cast_WeakCell_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsHeapNumber_Tagged_HeapObject(obj) {
            Self::ExtractNumberReference(this, entry, Tagged_Object::new_TaggedImpl_1_usize(obj.base));
        } else if Is_BytecodeArray_HeapObject(obj) {
            Self::ExtractBytecodeArrayReferences(
                this,
                entry,
                TrustedCast_BytecodeArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsScopeInfo_Tagged_HeapObject(obj) {
            Self::ExtractScopeInfoReferences(
                this,
                entry,
                Cast_ScopeInfo_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsCppHeapExternalObject_Tagged_HeapObject(obj) {
            Self::ExtractCppHeapExternalReferences(this, entry, Cast_e211(obj, SourceLocation::CurrentIfDebug()));
        } else if IsCppGCManagedBase_Tagged_HeapObject(obj) {
            Self::ExtractCppGCManagedBaseReferences(
                this,
                entry,
                Cast_CppGCManagedBase_6f1c(obj, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWasmStruct_Tagged_HeapObject(obj) {
            Self::ExtractWasmStructReferences(
                this,
                Cast_WasmStruct_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                entry,
            );
        } else if IsWasmArray_Tagged_HeapObject(obj) {
            Self::ExtractWasmArrayReferences(
                this,
                Cast_WasmArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                entry,
            );
        } else if Is_2fe1(obj) {
            Self::ExtractWasmTrustedInstanceDataReferences(
                this,
                TrustedCast_e47e(obj, SourceLocation::CurrentIfDebug()),
                entry,
            );
        }
    }

    pub unsafe fn ExtractJSGlobalProxyReferences(this: *mut Self, entry: *mut HeapEntry, proxy: Tagged_JSGlobalProxy) {
        let mut maybe_context = JSReceiver::GetCreationContext(&raw const (*proxy.op_arrow()).base.base.base.base);
        if !maybe_context.base.base.base.base.base.has_value() {
            return;
        }
        let native_context = *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context);
        Self::SetShortcutReference(
            this,
            entry,
            c"native_context".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(native_context.base.base),
        );
        Self::SetShortcutReference(
            this,
            entry,
            c"global_object".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(NativeContext::global_object(native_context.op_arrow()).base.base),
        );
    }

    pub unsafe fn ExtractJSObjectReferences(this: *mut Self, entry: *mut HeapEntry, js_obj: Tagged_JSObject) {
        let obj = js_obj.base;
        Self::ExtractPropertyReferences(this, js_obj, entry);
        Self::ExtractElementReferences(this, js_obj, entry);
        Self::ExtractInternalReferences(this, js_obj, entry);
        let isolate = Isolate::FromHeap((*this).heap_);
        let mut iter = rt::room!(PrototypeIterator);
        PrototypeIterator::ctor(
            &raw mut iter,
            isolate,
            Tagged_JSReceiver::new_JSObject(js_obj),
            kStartAtPrototype,
            PrototypeIterator::END_AT_NULL,
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::SetPropertyReference(
            this,
            entry,
            Tagged_Name::new_ReadOnly_InternalizedString(roots.proto_string()),
            Tagged_Object::new_TaggedImpl_1_usize(PrototypeIterator::GetCurrent_JSPrototype(&raw const iter).base.base),
            std::ptr::null::<i8>(),
            -1,
        );
        if IsJSBoundFunction_Tagged_HeapObject(obj) {
            let js_fun = Cast_JSBoundFunction_0737(obj, SourceLocation::CurrentIfDebug());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(JSBoundFunction::bound_arguments(js_fun.op_arrow()).base.base),
                c"(bound arguments)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"bindings".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(JSBoundFunction::bound_arguments(js_fun.op_arrow()).base.base),
                offset_of!(JSBoundFunction, bound_arguments_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"bound_this".as_ptr(),
                JSBoundFunction::bound_this(js_fun.op_arrow()).base,
                offset_of!(JSBoundFunction, bound_this_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"bound_function".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSBoundFunction::bound_target_function(js_fun.op_arrow()).base.base,
                ),
                offset_of!(JSBoundFunction, bound_target_function_) as i32,
            );
            let bindings = JSBoundFunction::bound_arguments(js_fun.op_arrow());
            let bindings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*bindings.op_arrow()).base.base,
            ));
            for i in 0..bindings_len {
                let reference_name =
                    StringsStorage::GetFormatted((*this).names_, c"bound_argument_%d".as_ptr(), rt::va!(i));
                Self::SetShortcutReference(
                    this,
                    entry,
                    reference_name,
                    TaggedArrayBase_FixedArray_Object::get(
                        bindings.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                );
            }
        } else if IsJSFunction_Tagged_HeapObject(obj) {
            let js_fun = Cast_JSFunction_JSObject_Tagged(js_obj, SourceLocation::CurrentIfDebug());
            if JSFunction::has_prototype_slot(js_fun.op_arrow()) {
                let proto_or_map = JSFunction::prototype_or_initial_map(js_fun.op_arrow(), kAcquireLoad).base;
                if IsJSReceiver_Tagged_HeapObject(proto_or_map) {
                    // The field contains the "prototype" property value.
                    Self::SetPropertyReference(
                        this,
                        entry,
                        Tagged_Name::new_ReadOnly_InternalizedString(roots.prototype_string()),
                        JSFunction::prototype(js_fun.op_arrow()).base,
                        std::ptr::null::<i8>(),
                        offset_of!(JSFunctionWithPrototype, prototype_or_initial_map_) as i32,
                    );
                } else if !IsTheHole_Tagged_HeapObject(proto_or_map) {
                    // The function's "prototype" property value is stored indirectly
                    // (either in initial map or in Tuple2).
                    Self::SetPropertyReference(
                        this,
                        entry,
                        Tagged_Name::new_ReadOnly_InternalizedString(roots.prototype_string()),
                        JSFunction::prototype(js_fun.op_arrow()).base,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                    if IsTuple2_Tagged_HeapObject(proto_or_map) {
                        let tuple = Cast_Tuple2_HeapObject_Tagged(proto_or_map, SourceLocation::CurrentIfDebug());
                        Self::TagObject(
                            this,
                            Tagged_Object::new_TaggedImpl_1_usize(tuple.base.base),
                            c"(non-instance prototype tuple)".as_ptr(),
                            __Cr_optional_Type_c62f1::new(),
                            false,
                        );
                        Self::SetInternalReference_i8_ptr(
                            this,
                            entry,
                            c"non_instance_prototype_tuple".as_ptr(),
                            Tagged_Object::new_TaggedImpl_1_usize(tuple.base.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map_) as i32,
                        );
                    } else {
                        Self::SetInternalReference_i8_ptr(
                            this,
                            entry,
                            c"initial_map".as_ptr(),
                            Tagged_Object::new_TaggedImpl_1_usize(proto_or_map.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map_) as i32,
                        );
                    }
                }
            }
            let shared_info = JSFunction::shared(js_fun.op_arrow());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(JSFunction::raw_feedback_cell(js_fun.op_arrow()).base.base),
                c"(function feedback cell)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"feedback_cell".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(JSFunction::raw_feedback_cell(js_fun.op_arrow()).base.base),
                offset_of!(JSFunction, feedback_cell_) as i32,
            );
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(shared_info.base.base),
                c"(shared function info)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"shared".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(shared_info.base.base),
                offset_of!(JSFunction, shared_function_info_) as i32,
            );
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(JSFunction::context(js_fun.op_arrow()).base.base),
                c"(context)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"context".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(JSFunction::context(js_fun.op_arrow()).base.base),
                offset_of!(JSFunction, context_) as i32,
            );
            let handle = JSFunction::dispatch_handle(js_fun.op_arrow());
            if !op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"code".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        JSFunction::code(js_fun.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).base.base,
                    ),
                    offset_of!(JSFunction, dispatch_handle_) as i32,
                );
            } else {
                Self::MarkVisitedField(this, offset_of!(JSFunction, dispatch_handle_) as i32);
            }
        } else if IsJSGlobalObject_Tagged_HeapObject(obj) {
            let global_obj = Cast_JSGlobalObject_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug());
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"global_proxy".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(JSGlobalObject::raw_global_proxy(global_obj.op_arrow()).base),
                offset_of!(JSGlobalObject, global_proxy_) as i32,
            );
        } else if IsJSArrayBufferView_Tagged_HeapObject(obj) {
            let view = Cast_b98b(obj, SourceLocation::CurrentIfDebug());
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"buffer".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(JSArrayBufferView::buffer(view.op_arrow()).base.base),
                offset_of!(JSArrayBufferView, buffer_) as i32,
            );
        }
        Self::TagObject(
            this,
            JSReceiver::raw_properties_or_hash(js_obj.op_arrow() as *const JSReceiver).base,
            c"(object properties)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"properties".as_ptr(),
            JSReceiver::raw_properties_or_hash(js_obj.op_arrow() as *const JSReceiver).base,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(JSObject::elements(js_obj.op_arrow()).base.base),
            c"(object elements)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"elements".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(JSObject::elements(js_obj.op_arrow()).base.base),
            offset_of!(JSObject, elements_) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataEntryAllocator {
    pub base: HeapEntriesAllocator,
    pub size_: usize,
    pub explorer_: *mut V8HeapExplorer,
    pub name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataEntryAllocator_vtable {
    pub destroy: unsafe fn(*mut ExternalDataEntryAllocator),
    pub delete: unsafe fn(*mut ExternalDataEntryAllocator),
    pub AllocateEntry: unsafe fn(*mut ExternalDataEntryAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub AllocateEntry_2: unsafe fn(*mut ExternalDataEntryAllocator, usize) -> *mut HeapEntry,
}

pub static ExternalDataEntryAllocator_VTABLE: rt::Const<(rt::VTable<ExternalDataEntryAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalDataEntryAllocator_vtable {
            destroy: ExternalDataEntryAllocator::dtor,
            delete: |p0| unsafe {
                ExternalDataEntryAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocateEntry: ExternalDataEntryAllocator::AllocateEntry,
            AllocateEntry_2: |p0, p1| unsafe {
                ExternalDataEntryAllocator::AllocateEntry_Tagged_Smi(p0, rt::same_bytes(p1))
            },
        },
    },));

impl ExternalDataEntryAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapEntriesAllocator::dtor(this as *mut HeapEntriesAllocator); }

    #[inline]
    pub unsafe fn new(size: usize, explorer: *mut V8HeapExplorer, name: *const i8) -> Self {
        let mut this = Self { base: HeapEntriesAllocator::new(), size_: size, explorer_: explorer, name_: name };
        this.base.vptr = &raw const ExternalDataEntryAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AllocateEntry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        V8HeapExplorer::AddEntry_usize(
            (*this).explorer_,
            ptr as usize,
            HeapEntry::kNative,
            (*this).name_,
            (*this).size_,
        )
    }

    #[inline]
    pub unsafe fn AllocateEntry_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut HeapEntry {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorder_vtable {
    pub RecordSharedMemoryUsage: unsafe fn(*mut ExternalStringRecorder, *const rt::c_void, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorder {
    pub base: String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    pub entry_: *mut HeapEntry,
    pub explorer_: *mut V8HeapExplorer,
    pub generator_: *mut HeapSnapshotGenerator,
    pub names_: *mut StringsStorage,
    pub next_index_: i32,
}

pub static ExternalStringRecorder_VTABLE: rt::Const<(rt::VTable<ExternalStringRecorder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringRecorder_vtable {
            RecordSharedMemoryUsage: ExternalStringRecorder::RecordSharedMemoryUsage,
        },
    },));

impl ExternalStringRecorder {
    #[inline]
    pub unsafe fn new(
        entry: *mut HeapEntry,
        explorer: *mut V8HeapExplorer,
        generator: *mut HeapSnapshotGenerator,
        names: *mut StringsStorage,
    ) -> Self {
        let mut this = Self {
            base: String__ExternalStringResourceBase_SharedMemoryUsageRecorder::new(),
            entry_: entry,
            explorer_: explorer,
            generator_: generator,
            names_: names,
            next_index_: 1,
        };
        this.base.vptr = &raw const ExternalStringRecorder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RecordSharedMemoryUsage(this: *mut Self, location: *const rt::c_void, size: usize) {
        let mut allocator =
            ExternalDataEntryAllocator::new(size, (*this).explorer_, c"system / ExternalStringData".as_ptr());
        let data_entry = HeapSnapshotGenerator::FindOrAddEntry(
            (*this).generator_,
            location as *mut rt::c_void,
            &raw mut allocator as *mut HeapEntriesAllocator,
        );
        let name = StringsStorage::GetFormatted(
            (*this).names_,
            c"%d / backing_store".as_ptr(),
            rt::va!({
                let v_1 = (*this).next_index_;
                (*this).next_index_ = v_1.wrapping_add(1);
                v_1
            }),
        );
        HeapEntry::SetNamedReference(
            (*this).entry_,
            HeapGraphEdge::kInternal,
            name,
            data_entry,
            (*this).generator_,
            HeapEntry::kOffHeapPointer,
        );
    }
}

impl V8HeapExplorer {
    pub unsafe fn ExtractStringReferences(this: *mut Self, entry: *mut HeapEntry, string: Tagged_String_) {
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"length".as_ptr(),
            String_::length(string.op_arrow()) as i32,
        );
        if StringsStorage::NeedsTruncation((*this).names_, String_::length(string.op_arrow()))
            && !Self::IsScriptSource(this, string)
        {
            Self::AddBoolEdge(this, entry, HeapGraphEdge::kInternal, c"truncated".as_ptr(), true);
            Self::AddIntEdge(
                this,
                entry,
                HeapGraphEdge::kInternal,
                c"hash".as_ptr(),
                Name::EnsureHash(string.op_arrow() as *mut Name) as i32,
            );
        }
        if !String_::IsOneByteRepresentation(string.op_arrow()) {
            Self::AddBoolEdge(this, entry, HeapGraphEdge::kInternal, c"two_byte_representation".as_ptr(), true);
        }
        if IsConsString(string.base) {
            let cs = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"first".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(ConsString::first(cs.op_arrow()).base.base),
                offset_of!(ConsString, first_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"second".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(ConsString::second(cs.op_arrow()).base.base),
                offset_of!(ConsString, second_) as i32,
            );
        } else if IsSlicedString_Tagged_HeapObject(string.base) {
            let ss = Cast_SlicedString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"parent".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(SlicedString::parent(ss.op_arrow()).base.base),
                offset_of!(SlicedString, parent_) as i32,
            );
            Self::AddIntEdge(
                this,
                entry,
                HeapGraphEdge::kInternal,
                c"offset".as_ptr(),
                SlicedString::offset(ss.op_arrow()),
            );
        } else if IsThinString_Tagged_HeapObject(string.base) {
            let ts = Cast_ThinString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"actual".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(ThinString::actual(ts.op_arrow()).base.base),
                offset_of!(ThinString, actual_) as i32,
            );
        } else if IsExternalString_Tagged_HeapObject(string.base) {
            let es = Cast_ExternalString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            raw_hash_set_9600::insert_Tagged_ExternalString_0(
                HeapSnapshotGenerator::GetCppHeapWrappers((*this).generator_) as *mut raw_hash_set_9600,
                &raw const es,
            );
            let resource = GetExternalStringResource(es);
            if !resource.is_null() {
                let mut recorder = ExternalStringRecorder::new(entry, this, (*this).generator_, (*this).names_);
                ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).EstimateSharedMemoryUsage)(
                    resource,
                    &raw mut recorder as *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
                );
            }
        }
    }

    pub unsafe fn ExtractSymbolReferences(this: *mut Self, entry: *mut HeapEntry, symbol: Tagged_Symbol) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"name".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Symbol::description(symbol.op_arrow()).base.base),
            offset_of!(Symbol, description_) as i32,
        );
    }

    pub unsafe fn ExtractJSCollectionReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        collection: Tagged_JSCollection,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"table".as_ptr(),
            JSCollection::table(collection.op_arrow()),
            offset_of!(JSCollection, table_) as i32,
        );
    }

    pub unsafe fn ExtractJSWeakCollectionReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged_JSWeakCollection,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"table".as_ptr(),
            JSWeakCollection::table(obj.op_arrow()),
            offset_of!(JSWeakCollection, table_) as i32,
        );
    }

    pub unsafe fn ExtractEphemeronHashTableReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        table: Tagged_EphemeronHashTable,
    ) {
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index: i32 = HashTable_0777::EntryToIndex(i).wrapping_add(HashTable_0777::kEntryKeyIndex);
            let value_index = ObjectHashTableBase_9f5f::EntryToValueIndex(i);
            let key = TaggedArrayBase_FixedArray_Object::get(
                &raw const (*table.op_arrow()).base.base.base.base.base,
                key_index as u32,
            );
            let value = TaggedArrayBase_FixedArray_Object::get(
                &raw const (*table.op_arrow()).base.base.base.base.base,
                value_index as u32,
            );
            // This stops auto-generating edges for the key and value from the table.
            // All edges are create by CreateEphmeronEdges() below.
            Self::MarkVisitedField(this, TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(key_index));
            Self::MarkVisitedField(this, TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(value_index));
            let key_entry = Self::GetEntry(this, key);
            let value_entry = Self::GetEntry(this, value);
            let table_entry = Self::GetEntry(this, Tagged_Object::new_TaggedImpl_1_usize(table.base.base));
            if !key_entry.is_null() && !IsUndefined(key) {
                if !value_entry.is_null() {
                    HeapSnapshotGenerator::CreateEphemeronEdges(
                        (*this).generator_,
                        table_entry,
                        key_entry,
                        value_entry,
                    );
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ExtractJSDisposableStackReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        disposable_stack: Tagged_JSDisposableStackBase,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"stack".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(JSDisposableStackBase::stack(disposable_stack.op_arrow()).base.base),
            offset_of!(JSDisposableStackBase, stack_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"error".as_ptr(),
            JSDisposableStackBase::error(disposable_stack.op_arrow()).base,
            offset_of!(JSDisposableStackBase, error_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"error_message".as_ptr(),
            JSDisposableStackBase::error_message(disposable_stack.op_arrow()).base,
            offset_of!(JSDisposableStackBase, error_message_) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub index: i32,
    pub name: *const i8,
}

// These static arrays are used to prevent excessive code-size in
// ExtractContextReferences below, which would happen if we called
// SetInternalReference for every native context field in a macro.
pub static native_context_names: rt::Const<[Struct; 299]> = rt::Const::new([
    Struct { index: Context::GLOBAL_PROXY_INDEX as i32, name: c"global_proxy_object".as_ptr() },
    Struct { index: Context::EMBEDDER_DATA_INDEX as i32, name: c"embedder_data".as_ptr() },
    Struct {
        index: Context::CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX as i32,
        name: c"continuation_preserved_embedder_data".as_ptr(),
    },
    Struct { index: Context::GENERATOR_NEXT_INTERNAL as i32, name: c"generator_next_internal".as_ptr() },
    Struct { index: Context::ASYNC_MODULE_EVALUATE_INTERNAL as i32, name: c"async_module_evaluate_internal".as_ptr() },
    Struct { index: Context::REFLECT_APPLY_INDEX as i32, name: c"reflect_apply".as_ptr() },
    Struct { index: Context::REFLECT_CONSTRUCT_INDEX as i32, name: c"reflect_construct".as_ptr() },
    Struct { index: Context::PERFORM_PROMISE_THEN_INDEX as i32, name: c"perform_promise_then".as_ptr() },
    Struct { index: Context::PROMISE_THEN_INDEX as i32, name: c"promise_then".as_ptr() },
    Struct { index: Context::PROMISE_RESOLVE_INDEX as i32, name: c"promise_resolve".as_ptr() },
    Struct { index: Context::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, name: c"function_prototype_apply".as_ptr() },
    Struct { index: Context::UINT8_ARRAY_FUN_INDEX as i32, name: c"uint8_array_fun".as_ptr() },
    Struct { index: Context::INT8_ARRAY_FUN_INDEX as i32, name: c"int8_array_fun".as_ptr() },
    Struct { index: Context::UINT16_ARRAY_FUN_INDEX as i32, name: c"uint16_array_fun".as_ptr() },
    Struct { index: Context::INT16_ARRAY_FUN_INDEX as i32, name: c"int16_array_fun".as_ptr() },
    Struct { index: Context::UINT32_ARRAY_FUN_INDEX as i32, name: c"uint32_array_fun".as_ptr() },
    Struct { index: Context::INT32_ARRAY_FUN_INDEX as i32, name: c"int32_array_fun".as_ptr() },
    Struct { index: Context::BIGUINT64_ARRAY_FUN_INDEX as i32, name: c"biguint64_array_fun".as_ptr() },
    Struct { index: Context::BIGINT64_ARRAY_FUN_INDEX as i32, name: c"bigint64_array_fun".as_ptr() },
    Struct { index: Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32, name: c"uint8_clamped_array_fun".as_ptr() },
    Struct { index: Context::FLOAT32_ARRAY_FUN_INDEX as i32, name: c"float32_array_fun".as_ptr() },
    Struct { index: Context::FLOAT64_ARRAY_FUN_INDEX as i32, name: c"float64_array_fun".as_ptr() },
    Struct { index: Context::FLOAT16_ARRAY_FUN_INDEX as i32, name: c"float16_array_fun".as_ptr() },
    Struct { index: Context::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint8_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int8_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint16_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int16_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint32_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int32_array_map".as_ptr() },
    Struct {
        index: Context::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_biguint64_array_map".as_ptr(),
    },
    Struct { index: Context::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_bigint64_array_map".as_ptr() },
    Struct {
        index: Context::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_uint8_clamped_array_map".as_ptr(),
    },
    Struct { index: Context::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_float32_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_float64_array_map".as_ptr() },
    Struct { index: Context::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_float16_array_map".as_ptr() },
    Struct {
        index: Context::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32,
        name: c"abstract_module_source_function".as_ptr(),
    },
    Struct {
        index: Context::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32,
        name: c"abstract_module_source_prototype".as_ptr(),
    },
    Struct {
        index: Context::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: c"accessor_property_descriptor_map".as_ptr(),
    },
    Struct { index: Context::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32, name: c"allow_code_gen_from_strings".as_ptr() },
    Struct { index: Context::ARRAY_BUFFER_FUN_INDEX as i32, name: c"array_buffer_fun".as_ptr() },
    Struct { index: Context::ARRAY_BUFFER_MAP_INDEX as i32, name: c"array_buffer_map".as_ptr() },
    Struct { index: Context::ARRAY_BUFFER_NOINIT_FUN_INDEX as i32, name: c"array_buffer_noinit_fun".as_ptr() },
    Struct { index: Context::ARRAY_FUNCTION_INDEX as i32, name: c"array_function".as_ptr() },
    Struct { index: Context::ARRAY_JOIN_STACK_INDEX as i32, name: c"array_join_stack".as_ptr() },
    Struct { index: Context::ARRAY_FROM_ASYNC_INDEX as i32, name: c"from_async".as_ptr() },
    Struct {
        index: Context::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32,
        name: c"async_from_sync_iterator_map".as_ptr(),
    },
    Struct { index: Context::ASYNC_FUNCTION_FUNCTION_INDEX as i32, name: c"async_function_constructor".as_ptr() },
    Struct { index: Context::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32, name: c"async_function_object_map".as_ptr() },
    Struct {
        index: Context::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        name: c"async_generator_function_function".as_ptr(),
    },
    Struct { index: Context::BIGINT_FUNCTION_INDEX as i32, name: c"bigint_function".as_ptr() },
    Struct { index: Context::BOOLEAN_FUNCTION_INDEX as i32, name: c"boolean_function".as_ptr() },
    Struct {
        index: Context::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32,
        name: c"bound_function_with_constructor_map".as_ptr(),
    },
    Struct {
        index: Context::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32,
        name: c"bound_function_without_constructor_map".as_ptr(),
    },
    Struct {
        index: Context::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32,
        name: c"call_as_constructor_delegate".as_ptr(),
    },
    Struct { index: Context::CALL_AS_FUNCTION_DELEGATE_INDEX as i32, name: c"call_as_function_delegate".as_ptr() },
    Struct { index: Context::CALLSITE_FUNCTION_INDEX as i32, name: c"callsite_function".as_ptr() },
    Struct { index: Context::CONTEXT_EXTENSION_FUNCTION_INDEX as i32, name: c"context_extension_function".as_ptr() },
    Struct {
        index: Context::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: c"data_property_descriptor_map".as_ptr(),
    },
    Struct { index: Context::DATA_VIEW_FUN_INDEX as i32, name: c"data_view_fun".as_ptr() },
    Struct { index: Context::DATE_FUNCTION_INDEX as i32, name: c"date_function".as_ptr() },
    Struct { index: Context::DEBUG_CONTEXT_ID_INDEX as i32, name: c"debug_context_id".as_ptr() },
    Struct { index: Context::EMPTY_FUNCTION_INDEX as i32, name: c"empty_function".as_ptr() },
    Struct {
        index: Context::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32,
        name: c"error_message_for_code_gen_from_strings".as_ptr(),
    },
    Struct {
        index: Context::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32,
        name: c"error_message_for_wasm_code_gen".as_ptr(),
    },
    Struct { index: Context::ERRORS_THROWN_INDEX as i32, name: c"errors_thrown".as_ptr() },
    Struct { index: Context::EXTRAS_BINDING_OBJECT_INDEX as i32, name: c"extras_binding_object".as_ptr() },
    Struct { index: Context::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32, name: c"fast_aliased_arguments_map".as_ptr() },
    Struct {
        index: Context::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: c"fast_template_instantiations_cache".as_ptr(),
    },
    Struct { index: Context::FUNCTION_FUNCTION_INDEX as i32, name: c"function_function".as_ptr() },
    Struct { index: Context::FUNCTION_PROTOTYPE_INDEX as i32, name: c"function_prototype".as_ptr() },
    Struct { index: Context::GENERATOR_FUNCTION_FUNCTION_INDEX as i32, name: c"generator_function_function".as_ptr() },
    Struct {
        index: Context::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: c"generator_object_prototype_map".as_ptr(),
    },
    Struct {
        index: Context::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: c"async_generator_object_prototype_map".as_ptr(),
    },
    Struct { index: Context::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32, name: c"initial_array_iterator_map".as_ptr() },
    Struct {
        index: Context::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_array_iterator_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, name: c"initial_array_prototype".as_ptr() },
    Struct { index: Context::INITIAL_ERROR_PROTOTYPE_INDEX as i32, name: c"initial_error_prototype".as_ptr() },
    Struct { index: Context::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32, name: c"initial_generator_prototype".as_ptr() },
    Struct {
        index: Context::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_async_iterator_prototype".as_ptr(),
    },
    Struct {
        index: Context::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_async_generator_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_ITERATOR_FUNCTION_INDEX as i32, name: c"initial_iterator_function".as_ptr() },
    Struct {
        index: Context::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32,
        name: c"initial_iterator_helper_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32, name: c"initial_iterator_prototype".as_ptr() },
    Struct {
        index: Context::INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX as i32,
        name: c"initial_disposable_stack_prototype".as_ptr(),
    },
    Struct {
        index: Context::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_map_iterator_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32, name: c"initial_map_prototype_map".as_ptr() },
    Struct { index: Context::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, name: c"initial_object_prototype".as_ptr() },
    Struct {
        index: Context::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_set_iterator_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_SET_PROTOTYPE_INDEX as i32, name: c"initial_set_prototype".as_ptr() },
    Struct { index: Context::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32, name: c"initial_set_prototype_map".as_ptr() },
    Struct { index: Context::INITIAL_STRING_ITERATOR_MAP_INDEX as i32, name: c"initial_string_iterator_map".as_ptr() },
    Struct {
        index: Context::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_string_iterator_prototype".as_ptr(),
    },
    Struct { index: Context::INITIAL_STRING_PROTOTYPE_INDEX as i32, name: c"initial_string_prototype".as_ptr() },
    Struct {
        index: Context::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_weakmap_prototype_map".as_ptr(),
    },
    Struct {
        index: Context::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_weakset_prototype_map".as_ptr(),
    },
    Struct { index: Context::INTL_COLLATOR_FUNCTION_INDEX as i32, name: c"intl_collator_function".as_ptr() },
    Struct {
        index: Context::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_date_time_format_function".as_ptr(),
    },
    Struct { index: Context::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32, name: c"intl_display_names_function".as_ptr() },
    Struct {
        index: Context::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_duration_format_function".as_ptr(),
    },
    Struct { index: Context::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32, name: c"intl_number_format_function".as_ptr() },
    Struct { index: Context::INTL_LOCALE_FUNCTION_INDEX as i32, name: c"intl_locale_function".as_ptr() },
    Struct { index: Context::INTL_LIST_FORMAT_FUNCTION_INDEX as i32, name: c"intl_list_format_function".as_ptr() },
    Struct { index: Context::INTL_PLURAL_RULES_FUNCTION_INDEX as i32, name: c"intl_plural_rules_function".as_ptr() },
    Struct {
        index: Context::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_relative_time_format_function".as_ptr(),
    },
    Struct { index: Context::INTL_SEGMENTER_FUNCTION_INDEX as i32, name: c"intl_segmenter_function".as_ptr() },
    Struct { index: Context::INTL_SEGMENTS_MAP_INDEX as i32, name: c"intl_segments_map".as_ptr() },
    Struct {
        index: Context::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32,
        name: c"intl_segment_data_object_map".as_ptr(),
    },
    Struct {
        index: Context::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32,
        name: c"intl_segment_data_object_wordlike_map".as_ptr(),
    },
    Struct { index: Context::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32, name: c"intl_segment_iterator_map".as_ptr() },
    Struct { index: Context::ITERATOR_FILTER_HELPER_MAP_INDEX as i32, name: c"iterator_filter_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_MAP_HELPER_MAP_INDEX as i32, name: c"iterator_map_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_TAKE_HELPER_MAP_INDEX as i32, name: c"iterator_take_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_DROP_HELPER_MAP_INDEX as i32, name: c"iterator_drop_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX as i32, name: c"iterator_flatMap_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_CONCAT_HELPER_MAP_INDEX as i32, name: c"iterator_concat_helper_map".as_ptr() },
    Struct { index: Context::ITERATOR_ZIP_HELPER_MAP_INDEX as i32, name: c"iterator_zip_helper_map".as_ptr() },
    Struct {
        index: Context::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX as i32,
        name: c"iterator_zip_keyed_helper_map".as_ptr(),
    },
    Struct { index: Context::ITERATOR_FUNCTION_INDEX as i32, name: c"iterator_function".as_ptr() },
    Struct { index: Context::VALID_ITERATOR_WRAPPER_MAP_INDEX as i32, name: c"valid_iterator_wrapper_map".as_ptr() },
    Struct { index: Context::ITERATOR_RESULT_MAP_INDEX as i32, name: c"iterator_result_map".as_ptr() },
    Struct {
        index: Context::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_smi_elements_map".as_ptr(),
    },
    Struct {
        index: Context::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_holey_smi_elements_map".as_ptr(),
    },
    Struct {
        index: Context::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_elements_map".as_ptr(),
    },
    Struct { index: Context::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX as i32, name: c"js_array_holey_elements_map".as_ptr() },
    Struct {
        index: Context::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_double_elements_map".as_ptr(),
    },
    Struct {
        index: Context::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_holey_double_elements_map".as_ptr(),
    },
    Struct {
        index: Context::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32,
        name: c"js_array_template_literal_object_map".as_ptr(),
    },
    Struct {
        index: Context::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: c"js_disposable_stack_function".as_ptr(),
    },
    Struct {
        index: Context::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: c"js_async_disposable_stack_function".as_ptr(),
    },
    Struct { index: Context::JS_DISPOSABLE_STACK_MAP_INDEX as i32, name: c"js_disposable_stack_map".as_ptr() },
    Struct { index: Context::JS_MAP_FUN_INDEX as i32, name: c"js_map_fun".as_ptr() },
    Struct { index: Context::JS_MAP_MAP_INDEX as i32, name: c"js_map_map".as_ptr() },
    Struct { index: Context::JS_MODULE_NAMESPACE_MAP as i32, name: c"js_module_namespace_map".as_ptr() },
    Struct {
        index: Context::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32,
        name: c"js_deferred_module_namespace_map".as_ptr(),
    },
    Struct { index: Context::JS_RAW_JSON_MAP as i32, name: c"js_raw_json_map".as_ptr() },
    Struct { index: Context::JS_SET_FUN_INDEX as i32, name: c"js_set_fun".as_ptr() },
    Struct { index: Context::JS_SET_MAP_INDEX as i32, name: c"js_set_map".as_ptr() },
    Struct { index: Context::JS_WEAK_MAP_FUN_INDEX as i32, name: c"js_weak_map_fun".as_ptr() },
    Struct { index: Context::JS_WEAK_SET_FUN_INDEX as i32, name: c"js_weak_set_fun".as_ptr() },
    Struct { index: Context::JS_WEAK_REF_FUNCTION_INDEX as i32, name: c"js_weak_ref_fun".as_ptr() },
    Struct {
        index: Context::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        name: c"js_finalization_registry_fun".as_ptr(),
    },
    Struct { index: Context::JSON_OBJECT as i32, name: c"json_object".as_ptr() },
    Struct {
        index: Context::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX as i32,
        name: c"promise_withresolvers_result_map".as_ptr(),
    },
    Struct { index: Context::META_MAP_INDEX as i32, name: c"meta_map".as_ptr() },
    Struct { index: Context::FUNCTION_CONTEXT_MAP_INDEX as i32, name: c"function_context_map".as_ptr() },
    Struct { index: Context::MODULE_CONTEXT_MAP_INDEX as i32, name: c"module_context_map".as_ptr() },
    Struct { index: Context::EVAL_CONTEXT_MAP_INDEX as i32, name: c"eval_context_map".as_ptr() },
    Struct { index: Context::SCRIPT_CONTEXT_MAP_INDEX as i32, name: c"script_context_map".as_ptr() },
    Struct { index: Context::AWAIT_CONTEXT_MAP_INDEX as i32, name: c"await_context_map".as_ptr() },
    Struct { index: Context::BLOCK_CONTEXT_MAP_INDEX as i32, name: c"block_context_map".as_ptr() },
    Struct { index: Context::CATCH_CONTEXT_MAP_INDEX as i32, name: c"catch_context_map".as_ptr() },
    Struct { index: Context::WITH_CONTEXT_MAP_INDEX as i32, name: c"with_context_map".as_ptr() },
    Struct { index: Context::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32, name: c"debug_evaluate_context_map".as_ptr() },
    Struct { index: Context::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32, name: c"js_rab_gsab_data_view_map".as_ptr() },
    Struct { index: Context::MAP_CACHE_INDEX as i32, name: c"map_cache".as_ptr() },
    Struct { index: Context::MAP_KEY_ITERATOR_MAP_INDEX as i32, name: c"map_key_iterator_map".as_ptr() },
    Struct { index: Context::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32, name: c"map_key_value_iterator_map".as_ptr() },
    Struct { index: Context::MAP_VALUE_ITERATOR_MAP_INDEX as i32, name: c"map_value_iterator_map".as_ptr() },
    Struct { index: Context::MATH_RANDOM_INDEX_INDEX as i32, name: c"math_random_index".as_ptr() },
    Struct { index: Context::MATH_RANDOM_STATE_INDEX as i32, name: c"math_random_state".as_ptr() },
    Struct { index: Context::MATH_RANDOM_CACHE_INDEX as i32, name: c"math_random_cache".as_ptr() },
    Struct { index: Context::NORMALIZED_MAP_CACHE_INDEX as i32, name: c"normalized_map_cache".as_ptr() },
    Struct { index: Context::NUMBER_FUNCTION_INDEX as i32, name: c"number_function".as_ptr() },
    Struct { index: Context::OBJECT_FUNCTION_INDEX as i32, name: c"object_function".as_ptr() },
    Struct { index: Context::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32, name: c"object_function_prototype".as_ptr() },
    Struct {
        index: Context::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: c"object_function_prototype_map".as_ptr(),
    },
    Struct { index: Context::PROMISE_HOOK_INIT_FUNCTION_INDEX as i32, name: c"promise_hook_init_function".as_ptr() },
    Struct {
        index: Context::PROMISE_HOOK_BEFORE_FUNCTION_INDEX as i32,
        name: c"promise_hook_before_function".as_ptr(),
    },
    Struct { index: Context::PROMISE_HOOK_AFTER_FUNCTION_INDEX as i32, name: c"promise_hook_after_function".as_ptr() },
    Struct {
        index: Context::PROMISE_HOOK_RESOLVE_FUNCTION_INDEX as i32,
        name: c"promise_hook_resolve_function".as_ptr(),
    },
    Struct { index: Context::PROXY_CALLABLE_MAP_INDEX as i32, name: c"proxy_callable_map".as_ptr() },
    Struct { index: Context::PROXY_CONSTRUCTOR_MAP_INDEX as i32, name: c"proxy_constructor_map".as_ptr() },
    Struct { index: Context::PROXY_FUNCTION_INDEX as i32, name: c"proxy_function".as_ptr() },
    Struct { index: Context::PROXY_MAP_INDEX as i32, name: c"proxy_map".as_ptr() },
    Struct { index: Context::PROXY_REVOCABLE_RESULT_MAP_INDEX as i32, name: c"proxy_revocable_result_map".as_ptr() },
    Struct { index: Context::PROMISE_PROTOTYPE_INDEX as i32, name: c"promise_prototype".as_ptr() },
    Struct { index: Context::RECORDER_CONTEXT_ID as i32, name: c"recorder_context_id".as_ptr() },
    Struct { index: Context::REGEXP_EXEC_FUNCTION_INDEX as i32, name: c"regexp_exec_function".as_ptr() },
    Struct { index: Context::REGEXP_FUNCTION_INDEX as i32, name: c"regexp_function".as_ptr() },
    Struct { index: Context::REGEXP_LAST_MATCH_INFO_INDEX as i32, name: c"regexp_last_match_info".as_ptr() },
    Struct { index: Context::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32, name: c"regexp_match_all_function".as_ptr() },
    Struct { index: Context::REGEXP_MATCH_FUNCTION_INDEX as i32, name: c"regexp_match_function".as_ptr() },
    Struct { index: Context::REGEXP_PROTOTYPE_INDEX as i32, name: c"regexp_prototype".as_ptr() },
    Struct { index: Context::REGEXP_PROTOTYPE_MAP_INDEX as i32, name: c"regexp_prototype_map".as_ptr() },
    Struct { index: Context::REGEXP_REPLACE_FUNCTION_INDEX as i32, name: c"regexp_replace_function".as_ptr() },
    Struct { index: Context::REGEXP_RESULT_MAP_INDEX as i32, name: c"regexp_result_map".as_ptr() },
    Struct {
        index: Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        name: c"regexp_result_with_indices_map".as_ptr(),
    },
    Struct { index: Context::REGEXP_RESULT_INDICES_MAP_INDEX as i32, name: c"regexp_result_indices_map".as_ptr() },
    Struct { index: Context::REGEXP_SEARCH_FUNCTION_INDEX as i32, name: c"regexp_search_function".as_ptr() },
    Struct { index: Context::REGEXP_SPLIT_FUNCTION_INDEX as i32, name: c"regexp_split_function".as_ptr() },
    Struct {
        index: Context::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_regexp_string_iterator_prototype_map".as_ptr(),
    },
    Struct { index: Context::SCRIPT_CONTEXT_TABLE_INDEX as i32, name: c"script_context_table".as_ptr() },
    Struct { index: Context::SCRIPT_EXECUTION_CALLBACK_INDEX as i32, name: c"script_execution_callback".as_ptr() },
    Struct {
        index: Context::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32,
        name: c"temporal_get_epoch_nanoseconds_callback".as_ptr(),
    },
    Struct { index: Context::SECURITY_TOKEN_INDEX as i32, name: c"security_token".as_ptr() },
    Struct { index: Context::SERIALIZED_OBJECTS as i32, name: c"serialized_objects".as_ptr() },
    Struct { index: Context::SET_VALUE_ITERATOR_MAP_INDEX as i32, name: c"set_value_iterator_map".as_ptr() },
    Struct { index: Context::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32, name: c"set_key_value_iterator_map".as_ptr() },
    Struct { index: Context::SHARED_ARRAY_BUFFER_FUN_INDEX as i32, name: c"shared_array_buffer_fun".as_ptr() },
    Struct { index: Context::SLOPPY_ARGUMENTS_MAP_INDEX as i32, name: c"sloppy_arguments_map".as_ptr() },
    Struct { index: Context::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32, name: c"slow_aliased_arguments_map".as_ptr() },
    Struct { index: Context::STRICT_ARGUMENTS_MAP_INDEX as i32, name: c"strict_arguments_map".as_ptr() },
    Struct {
        index: Context::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32,
        name: c"slow_object_with_null_prototype_map".as_ptr(),
    },
    Struct {
        index: Context::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
        name: c"slow_object_with_object_prototype_map".as_ptr(),
    },
    Struct {
        index: Context::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: c"slow_template_instantiations_cache".as_ptr(),
    },
    Struct { index: Context::ATOMICS_WAITASYNC_PROMISES as i32, name: c"atomics_waitasync_promises".as_ptr() },
    Struct { index: Context::SET_UINT8_ARRAY_RESULT_MAP as i32, name: c"set_unit8_array_result_map".as_ptr() },
    Struct { index: Context::WASM_DEBUG_MAPS as i32, name: c"wasm_debug_maps".as_ptr() },
    Struct {
        index: Context::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX as i32,
        name: c"initial_array_prototype_validity_cell".as_ptr(),
    },
    Struct { index: Context::FUNCTION_MAP_INDEX as i32, name: c"function_map".as_ptr() },
    Struct { index: Context::FUNCTION_WITH_NAME_MAP_INDEX as i32, name: c"function_with_name_map".as_ptr() },
    Struct {
        index: Context::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        name: c"function_without_prototype_map".as_ptr(),
    },
    Struct { index: Context::METHOD_WITH_NAME_MAP_INDEX as i32, name: c"method_with_name_map".as_ptr() },
    Struct {
        index: Context::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32,
        name: c"function_with_readonly_prototype_map".as_ptr(),
    },
    Struct { index: Context::ASYNC_FUNCTION_MAP_INDEX as i32, name: c"async_function_map".as_ptr() },
    Struct {
        index: Context::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"async_function_with_name_map".as_ptr(),
    },
    Struct { index: Context::GENERATOR_FUNCTION_MAP_INDEX as i32, name: c"generator_function_map".as_ptr() },
    Struct {
        index: Context::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"generator_function_with_name_map".as_ptr(),
    },
    Struct {
        index: Context::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32,
        name: c"async_generator_function_map".as_ptr(),
    },
    Struct {
        index: Context::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"async_generator_function_with_name_map".as_ptr(),
    },
    Struct { index: Context::CLASS_FUNCTION_MAP_INDEX as i32, name: c"class_function_map".as_ptr() },
    Struct { index: Context::STRING_FUNCTION_INDEX as i32, name: c"string_function".as_ptr() },
    Struct {
        index: Context::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: c"string_function_prototype_map".as_ptr(),
    },
    Struct { index: Context::SYMBOL_FUNCTION_INDEX as i32, name: c"symbol_function".as_ptr() },
    Struct { index: Context::IS_WASM_JS_INSTALLED_INDEX as i32, name: c"is_wasm_js_installed".as_ptr() },
    Struct { index: Context::IS_WASM_JSPI_INSTALLED_INDEX as i32, name: c"is_wasm_jspi_installed".as_ptr() },
    Struct { index: Context::WASM_WEBASSEMBLY_OBJECT_INDEX as i32, name: c"wasm_webassembly_object".as_ptr() },
    Struct { index: Context::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32, name: c"wasm_exported_function_map".as_ptr() },
    Struct { index: Context::WASM_TAG_CONSTRUCTOR_INDEX as i32, name: c"wasm_tag_constructor".as_ptr() },
    Struct { index: Context::WASM_EXCEPTION_CONSTRUCTOR_INDEX as i32, name: c"wasm_exception_constructor".as_ptr() },
    Struct { index: Context::WASM_GLOBAL_CONSTRUCTOR_INDEX as i32, name: c"wasm_global_constructor".as_ptr() },
    Struct { index: Context::WASM_INSTANCE_CONSTRUCTOR_INDEX as i32, name: c"wasm_instance_constructor".as_ptr() },
    Struct { index: Context::WASM_JS_TAG_INDEX as i32, name: c"wasm_js_tag".as_ptr() },
    Struct { index: Context::WASM_MEMORY_CONSTRUCTOR_INDEX as i32, name: c"wasm_memory_constructor".as_ptr() },
    Struct { index: Context::WASM_MODULE_CONSTRUCTOR_INDEX as i32, name: c"wasm_module_constructor".as_ptr() },
    Struct { index: Context::WASM_TABLE_CONSTRUCTOR_INDEX as i32, name: c"wasm_table_constructor".as_ptr() },
    Struct { index: Context::WASM_SUSPENDING_CONSTRUCTOR_INDEX as i32, name: c"wasm_suspending_constructor".as_ptr() },
    Struct { index: Context::WASM_SUSPENDER_CONSTRUCTOR_INDEX as i32, name: c"wasm_suspender_constructor".as_ptr() },
    Struct { index: Context::WASM_SUSPENDING_MAP as i32, name: c"wasm_suspending_map".as_ptr() },
    Struct { index: Context::WASM_SUSPENDING_PROTOTYPE as i32, name: c"wasm_suspending_prototype".as_ptr() },
    Struct {
        index: Context::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32,
        name: c"wasm_memory_map_descriptor_template".as_ptr(),
    },
    Struct {
        index: Context::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX as i32,
        name: c"wasm_memory_map_descriptor_constructor".as_ptr(),
    },
    Struct { index: Context::TEMPLATE_WEAKMAP_INDEX as i32, name: c"template_weakmap".as_ptr() },
    Struct { index: Context::TYPED_ARRAY_FUN_INDEX as i32, name: c"typed_array_function".as_ptr() },
    Struct { index: Context::TYPED_ARRAY_PROTOTYPE_INDEX as i32, name: c"typed_array_prototype".as_ptr() },
    Struct { index: Context::ARRAY_ENTRIES_ITERATOR_INDEX as i32, name: c"array_entries_iterator".as_ptr() },
    Struct { index: Context::ARRAY_FOR_EACH_ITERATOR_INDEX as i32, name: c"array_for_each_iterator".as_ptr() },
    Struct { index: Context::ARRAY_KEYS_ITERATOR_INDEX as i32, name: c"array_keys_iterator".as_ptr() },
    Struct { index: Context::ARRAY_VALUES_ITERATOR_INDEX as i32, name: c"array_values_iterator".as_ptr() },
    Struct { index: Context::ERROR_FUNCTION_INDEX as i32, name: c"error_function".as_ptr() },
    Struct { index: Context::ERROR_TO_STRING as i32, name: c"error_to_string".as_ptr() },
    Struct { index: Context::EVAL_ERROR_FUNCTION_INDEX as i32, name: c"eval_error_function".as_ptr() },
    Struct { index: Context::AGGREGATE_ERROR_FUNCTION_INDEX as i32, name: c"aggregate_error_function".as_ptr() },
    Struct { index: Context::GLOBAL_EVAL_FUN_INDEX as i32, name: c"global_eval_fun".as_ptr() },
    Struct { index: Context::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32, name: c"global_parse_float_fun".as_ptr() },
    Struct { index: Context::GLOBAL_PARSE_INT_FUN_INDEX as i32, name: c"global_parse_int_fun".as_ptr() },
    Struct { index: Context::GLOBAL_PROXY_FUNCTION_INDEX as i32, name: c"global_proxy_function".as_ptr() },
    Struct { index: Context::MAP_DELETE_INDEX as i32, name: c"map_delete".as_ptr() },
    Struct { index: Context::MAP_GET_INDEX as i32, name: c"map_get".as_ptr() },
    Struct { index: Context::MAP_HAS_INDEX as i32, name: c"map_has".as_ptr() },
    Struct { index: Context::MAP_SET_INDEX as i32, name: c"map_set".as_ptr() },
    Struct { index: Context::FUNCTION_HAS_INSTANCE_INDEX as i32, name: c"function_has_instance".as_ptr() },
    Struct { index: Context::FUNCTION_TO_STRING_INDEX as i32, name: c"function_to_string".as_ptr() },
    Struct { index: Context::OBJECT_TO_STRING as i32, name: c"object_to_string".as_ptr() },
    Struct { index: Context::OBJECT_VALUE_OF_FUNCTION_INDEX as i32, name: c"object_value_of_function".as_ptr() },
    Struct { index: Context::PROMISE_ALL_INDEX as i32, name: c"promise_all".as_ptr() },
    Struct { index: Context::PROMISE_ALL_SETTLED_INDEX as i32, name: c"promise_all_settled".as_ptr() },
    Struct { index: Context::PROMISE_ANY_INDEX as i32, name: c"promise_any".as_ptr() },
    Struct { index: Context::PROMISE_FUNCTION_INDEX as i32, name: c"promise_function".as_ptr() },
    Struct { index: Context::RANGE_ERROR_FUNCTION_INDEX as i32, name: c"range_error_function".as_ptr() },
    Struct { index: Context::REFERENCE_ERROR_FUNCTION_INDEX as i32, name: c"reference_error_function".as_ptr() },
    Struct { index: Context::SET_ADD_INDEX as i32, name: c"set_add".as_ptr() },
    Struct { index: Context::SET_DELETE_INDEX as i32, name: c"set_delete".as_ptr() },
    Struct { index: Context::SET_HAS_INDEX as i32, name: c"set_has".as_ptr() },
    Struct {
        index: Context::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
        name: c"shadow_realm_import_value_rejected".as_ptr(),
    },
    Struct { index: Context::SUPPRESSED_ERROR_FUNCTION_INDEX as i32, name: c"suppressed_error_function".as_ptr() },
    Struct { index: Context::SYNTAX_ERROR_FUNCTION_INDEX as i32, name: c"syntax_error_function".as_ptr() },
    Struct { index: Context::TYPE_ERROR_FUNCTION_INDEX as i32, name: c"type_error_function".as_ptr() },
    Struct { index: Context::URI_ERROR_FUNCTION_INDEX as i32, name: c"uri_error_function".as_ptr() },
    Struct { index: Context::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32, name: c"wasm_compile_error_function".as_ptr() },
    Struct { index: Context::WASM_LINK_ERROR_FUNCTION_INDEX as i32, name: c"wasm_link_error_function".as_ptr() },
    Struct { index: Context::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32, name: c"wasm_suspend_error_function".as_ptr() },
    Struct { index: Context::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32, name: c"wasm_runtime_error_function".as_ptr() },
    Struct { index: Context::WEAKMAP_SET_INDEX as i32, name: c"weakmap_set".as_ptr() },
    Struct { index: Context::WEAKMAP_GET_INDEX as i32, name: c"weakmap_get".as_ptr() },
    Struct { index: Context::WEAKMAP_DELETE_INDEX as i32, name: c"weakmap_delete".as_ptr() },
    Struct { index: Context::WEAKSET_ADD_INDEX as i32, name: c"weakset_add".as_ptr() },
    Struct { index: Context::WRAPPED_FUNCTION_MAP_INDEX as i32, name: c"wrapped_function_map".as_ptr() },
    Struct { index: Context::RETAINED_MAPS as i32, name: c"retained_maps".as_ptr() },
    Struct { index: Context::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32, name: c"temporal_duration_function".as_ptr() },
    Struct { index: Context::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32, name: c"temporal_instant_function".as_ptr() },
    Struct {
        index: Context::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32,
        name: c"temporal_plain_date_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_plain_date_time_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32,
        name: c"temporal_plain_month_day_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_plain_time_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32,
        name: c"temporal_plain_year_month_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX as i32,
        name: c"temporal_time_zone_function".as_ptr(),
    },
    Struct {
        index: Context::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_zoned_date_time_function".as_ptr(),
    },
    Struct { index: Context::TEMPORAL_OBJECT_INDEX as i32, name: c"temporal_object".as_ptr() },
]);

impl V8HeapExplorer {
    pub unsafe fn ExtractContextReferences(this: *mut Self, entry: *mut HeapEntry, context: Tagged_Context) {
        let no_gc = DisallowGarbageCollection::new();
        if !IsNativeContext_Tagged_HeapObject(context.base) {
            let scope_info = Context::scope_info(context.op_arrow());
            // Add context allocated locals.
            let range_1 = ScopeInfo::IterateLocalNames_Tagged_ScopeInfo(scope_info, no_gc);
            let mut begin_1 = ScopeInfo_LocalNamesRange_Tagged_ScopeInfo::begin(&raw const range_1);
            let end_1 = ScopeInfo_LocalNamesRange_Tagged_ScopeInfo::end(&raw const range_1);
            while internal_op_ne_Iterator__ref_Iterator__ref_7dee6(begin_1, end_1) {
                let it = ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::op_deref(&raw const begin_1);
                let idx: i32 = ScopeInfo::ContextHeaderLength(scope_info.op_arrow())
                    .wrapping_add(ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::index(it));
                Self::SetContextReference(
                    this,
                    entry,
                    ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::name(it),
                    Context::get_RelaxedLoadTag(context.op_arrow(), idx, kRelaxedLoad),
                    Context::OffsetOfElementAt(idx),
                );
                ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::op_inc(&raw mut begin_1);
            }
            if ScopeInfo::HasContextAllocatedFunctionName(scope_info.op_arrow()) {
                let name = Cast_String__Union_Smi_String__Tagged(
                    ScopeInfo::FunctionName(scope_info.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let idx = ScopeInfo::FunctionContextSlotIndex_Tagged_String_(scope_info.op_arrow(), name);
                if idx >= 0 {
                    Self::SetContextReference(
                        this,
                        entry,
                        name,
                        Context::get_RelaxedLoadTag(context.op_arrow(), idx, kRelaxedLoad),
                        Context::OffsetOfElementAt(idx),
                    );
                }
            }
        }
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"scope_info".as_ptr(),
            Context::get_RelaxedLoadTag(context.op_arrow(), Context::SCOPE_INFO_INDEX as i32, kRelaxedLoad),
            Context::OffsetOfElementAt(Context::SCOPE_INFO_INDEX as i32),
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"previous".as_ptr(),
            Context::get_RelaxedLoadTag(context.op_arrow(), Context::PREVIOUS_INDEX as i32, kRelaxedLoad),
            Context::OffsetOfElementAt(Context::PREVIOUS_INDEX as i32),
        );
        if IsNativeContext_Tagged_HeapObject(context.base) {
            Self::TagObject(
                this,
                Context::normalized_map_cache(context.op_arrow()),
                c"(context norm. map cache)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Context::embedder_data(context.op_arrow()).base),
                c"(context data)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"global_object".as_ptr(),
                Context::get_RelaxedLoadTag(context.op_arrow(), Context::EXTENSION_INDEX as i32, kRelaxedLoad),
                Context::OffsetOfElementAt(Context::EXTENSION_INDEX as i32),
            );
            let mut i: usize = 0;
            while i < size_of::<[i8; 299]>() {
                let index = (*(native_context_names.p() as *const Struct).add(i)).index;
                let name = (*(native_context_names.p() as *const Struct).add(i)).name;
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    name,
                    Context::get_RelaxedLoadTag(context.op_arrow(), index, kRelaxedLoad),
                    Context::OffsetOfElementAt(index),
                );
                i = i.wrapping_add(1);
            }
        } else if Context::has_extension(context.op_arrow()) {
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"extension".as_ptr(),
                Context::get_RelaxedLoadTag(context.op_arrow(), Context::EXTENSION_INDEX as i32, kRelaxedLoad),
                Context::OffsetOfElementAt(Context::EXTENSION_INDEX as i32),
            );
        }
    }

    pub unsafe fn ExtractMapReferences(this: *mut Self, entry: *mut HeapEntry, map: Tagged_Map) {
        let maybe_raw_transitions_or_prototype_info =
            Tagged_MaybeObject::new_d23e(Map::raw_transitions(map.op_arrow()));
        let mut raw_transitions_or_prototype_info = Tagged_HeapObject::new();
        if maybe_raw_transitions_or_prototype_info.base.GetHeapObjectIfWeak(&raw mut raw_transitions_or_prototype_info)
        {
            Self::SetWeakReference_i8_ptr(
                this,
                entry,
                c"transition".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(raw_transitions_or_prototype_info.base),
                offset_of!(Map, transitions_or_prototype_info_) as i32,
                HeapEntry::kVerify,
            );
        } else if maybe_raw_transitions_or_prototype_info
            .base
            .GetHeapObjectIfStrong(&raw mut raw_transitions_or_prototype_info)
        {
            if IsTransitionArray(raw_transitions_or_prototype_info) {
                let transitions =
                    Cast_TransitionArray_76be(raw_transitions_or_prototype_info, SourceLocation::CurrentIfDebug());
                if Map::CanTransition(map.op_arrow())
                    && TransitionArray::HasPrototypeTransitions(transitions.op_arrow())
                {
                    Self::TagObject(
                        this,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            TransitionArray::GetPrototypeTransitions(transitions.op_arrow()).base.base,
                        ),
                        c"(prototype transitions)".as_ptr(),
                        __Cr_optional_Type_c62f1::new(),
                        false,
                    );
                }
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(transitions.base.base),
                    c"(transition array)".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"transitions".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(transitions.base.base),
                    offset_of!(Map, transitions_or_prototype_info_) as i32,
                );
            } else if IsFixedArray_Tagged_HeapObject(raw_transitions_or_prototype_info) {
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(raw_transitions_or_prototype_info.base),
                    c"(transition)".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"transition".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info_) as i32,
                );
            } else if Map::is_prototype_map(map.op_arrow()) {
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(raw_transitions_or_prototype_info.base),
                    c"prototype_info".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"prototype_info".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info_) as i32,
                );
            }
        }
        if IsJSObjectMap(map) {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(descriptors.base.base),
                c"(map descriptors)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"descriptors".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(descriptors.base.base),
                offset_of!(Map, instance_descriptors_) as i32,
            );
        }
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"prototype".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Map::prototype(map.op_arrow()).base.base),
            offset_of!(Map, prototype_) as i32,
        );
        if IsContextMap(map) || IsMetaMap(map) {
            let native_context = Map::native_context_or_null(map.op_arrow());
            Self::TagObject(this, native_context, c"(native context)".as_ptr(), __Cr_optional_Type_c62f1::new(), false);
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"native_context".as_ptr(),
                native_context,
                offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
            );
        } else {
            let constructor_or_back_pointer = Map::constructor_or_back_pointer(map.op_arrow());
            if IsMap(constructor_or_back_pointer) {
                Self::TagObject(
                    this,
                    constructor_or_back_pointer,
                    c"(back pointer)".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"back_pointer".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
                );
            } else if IsFunctionTemplateInfo(constructor_or_back_pointer) {
                Self::TagObject(
                    this,
                    constructor_or_back_pointer,
                    c"(constructor function data)".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"constructor_function_data".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
                );
            } else if IsWasmTypeInfo(constructor_or_back_pointer) {
                Self::TagObject(
                    this,
                    constructor_or_back_pointer,
                    c"(wasm type info)".as_ptr(),
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"wasm_type_info".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
                );
            } else {
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"constructor".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
                );
            }
        }
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(Map::dependent_code(map.op_arrow()).base.base),
            c"(dependent code)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"dependent_code".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Map::dependent_code(map.op_arrow()).base.base),
            offset_of!(Map, dependent_code_) as i32,
        );
        // Wasm object maps overload the dependent_code field to store the
        // immediate supertype map. Emit without field offset to avoid
        // double-marking the slot.
        if IsAnyWasmObjectMap(map) && Map::has_immediate_supertype_map(map.op_arrow()) {
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Map::immediate_supertype_map(map.op_arrow()).base.base),
                c"(immediate supertype map)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"immediate_supertype_map".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Map::immediate_supertype_map(map.op_arrow()).base.base),
                -1,
            );
        }
        Self::TagObject(
            this,
            Map::prototype_validity_cell(map.op_arrow(), kRelaxedLoad).base,
            c"(prototype validity cell)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
            false,
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"instance_type".as_ptr(),
            Map::instance_type(map.op_arrow()) as i32,
        );
        {
            rt::temp!(t_1, string);
            Self::AddStringEdge(
                this,
                entry,
                HeapGraphEdge::kInternal,
                c"instance_type_name".as_ptr(),
                string::c_str({
                    crate::src::objects::objects::ToString(t_1.p(), Map::instance_type(map.op_arrow()));
                    t_1.live()
                }),
            );
        }
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"instance_size".as_ptr(),
            Map::instance_size(map.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"visitor_id".as_ptr(),
            Map::visitor_id(map.op_arrow()) as i32,
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"visitor_name".as_ptr(),
            crate::src::objects::map::ToString(Map::visitor_id(map.op_arrow())),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"elements_kind".as_ptr(),
            Map::elements_kind(map.op_arrow()) as i32,
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"elements_kind_name".as_ptr(),
            ElementsKindToString(Map::elements_kind(map.op_arrow())),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"enum_length".as_ptr(),
            Map::EnumLength(map.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"number_of_own_descriptors".as_ptr(),
            Map::NumberOfOwnDescriptors(map.op_arrow()),
        );
    }

    pub unsafe fn ExtractSharedFunctionInfoReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        shared: Tagged_SharedFunctionInfo,
    ) {
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(shared.base.base),
            c"(shared function info)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        // Wasm functions store their wrapper Code on the JSFunction's
        // JSDispatchTable entry rather than on the SharedFunctionInfo, so
        // SharedFunctionInfo::GetCode is not applicable to WasmFunctionData.
        if !SharedFunctionInfo::HasWasmFunctionData(
            shared.op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
        ) {
            let mut name = SharedFunctionInfo::DebugNameCStr(shared.op_arrow());
            let _name = rt::guard(&raw mut name);
            let code = SharedFunctionInfo::GetCode(shared.op_arrow(), Self::isolate(this));
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(code.base.base),
                if *name.op_index(0) != 0 {
                    StringsStorage::GetFormatted((*this).names_, c"(code for %s)".as_ptr(), rt::va!(name.get()))
                } else {
                    StringsStorage::GetFormatted(
                        (*this).names_,
                        c"(%s code)".as_ptr(),
                        rt::va!(CodeKindToString(Code::kind(code.op_arrow()))),
                    )
                },
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            if Code::has_instruction_stream(code.op_arrow()) {
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(Code::instruction_stream(code.op_arrow()).base.base),
                    if *name.op_index(0) != 0 {
                        StringsStorage::GetFormatted(
                            (*this).names_,
                            c"(instruction stream for %s)".as_ptr(),
                            rt::va!(name.get()),
                        )
                    } else {
                        StringsStorage::GetFormatted(
                            (*this).names_,
                            c"(%s instruction stream)".as_ptr(),
                            rt::va!(CodeKindToString(Code::kind(code.op_arrow()))),
                        )
                    },
                    __Cr_optional_Type_c62f1::new(),
                    false,
                );
            }
        }
        let name_or_scope_info = SharedFunctionInfo::name_or_scope_info(shared.op_arrow(), kAcquireLoad).base;
        if IsScopeInfo(name_or_scope_info) {
            Self::TagObject(
                this,
                name_or_scope_info,
                c"(function scope info)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
        }
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"name_or_scope_info".as_ptr(),
            name_or_scope_info,
            offset_of!(SharedFunctionInfo, name_or_scope_info_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"script".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script_AcquireLoadTag(shared.op_arrow(), kAcquireLoad).base,
            ),
            offset_of!(SharedFunctionInfo, script_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"trusted_function_data".as_ptr(),
            SharedFunctionInfo::GetTrustedData(shared.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)))
                .base,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"untrusted_function_data".as_ptr(),
            SharedFunctionInfo::GetUntrustedData(shared.op_arrow()),
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"raw_outer_scope_info_or_feedback_metadata".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::raw_outer_scope_info_or_feedback_metadata(shared.op_arrow()).base.base,
            ),
            offset_of!(SharedFunctionInfo, outer_scope_info_or_feedback_metadata_) as i32,
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"start_position".as_ptr(),
            SharedFunctionInfo::StartPosition(shared.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"end_position".as_ptr(),
            SharedFunctionInfo::EndPosition(shared.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"function_literal_id".as_ptr(),
            SharedFunctionInfo::function_literal_id(shared.op_arrow(), kRelaxedLoad),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"scope_id".as_ptr(),
            SharedFunctionInfo::UniqueIdInScript(shared.op_arrow()),
        );
        if SharedFunctionInfo::HasBuiltinId(shared.op_arrow()) {
            Self::AddIntEdge(
                this,
                entry,
                HeapGraphEdge::kInternal,
                c"builtin_id".as_ptr(),
                SharedFunctionInfo::builtin_id(shared.op_arrow()),
            );
            Self::AddStringEdge(
                this,
                entry,
                HeapGraphEdge::kInternal,
                c"builtin_name".as_ptr(),
                Builtins::name(SharedFunctionInfo::builtin_id(shared.op_arrow())),
            );
        }
    }

    pub unsafe fn ParseScriptScopes(this: *mut Self, entry: *mut HeapEntry, script: Tagged_Script) {
        if Script::type_(script.op_arrow()) == script_type::kWasm {
            return;
        }
        if !IsString_Tagged_HeapObject(Script::source(script.op_arrow()).base) {
            return;
        }
        let source_str = Cast_String__c240(Script::source(script.op_arrow()), SourceLocation::CurrentIfDebug());
        if String_::length(source_str.op_arrow()) == 0 {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let script_handle = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(script, Self::isolate(this));
        let mut flags = UnoptimizedCompileFlags::ForScriptCompile(Self::isolate(this), script_handle.op_deref());
        UnoptimizedCompileFlags::set_allow_lazy_parsing(&raw mut flags, false);
        UnoptimizedCompileFlags::set_is_eager(&raw mut flags, true);
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        UnoptimizedCompileFlags::set_allow_heap_allocation(&raw mut flags, false);
        let mut compile_state = UnoptimizedCompileState::new();
        let _compile_state = rt::guard(&raw mut compile_state);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, Self::isolate(this));
        let _reusable_state = rt::guard(reusable_state);
        rt::large!(info, ParseInfo);
        ParseInfo::ctor(info, Self::isolate(this), flags, &raw mut compile_state, reusable_state);
        let _info = rt::guard(info);
        if ParseProgram(info, script_handle, Self::isolate(this), ReportStatisticsMode::new(false)) {
            if !ParseInfo::literal(info).is_null() && !FunctionLiteral::scope(ParseInfo::literal(info)).is_null() {
                CollectScopeTree(
                    FunctionLiteral::scope(ParseInfo::literal(info)) as *mut Scope,
                    0,
                    entry,
                    (*this).names_,
                    (*this).snapshot_,
                );
            }
        }
    }

    pub unsafe fn ExtractScriptReferences(this: *mut Self, entry: *mut HeapEntry, script: Tagged_Script) {
        // Parse the script and add its scopes to the heap snapshot.
        Self::ParseScriptScopes(this, entry, script);
        Self::AddIntEdge(this, entry, HeapGraphEdge::kInternal, c"id".as_ptr(), Script::id(script.op_arrow()));
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"line_offset".as_ptr(),
            Script::line_offset(script.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"column_offset".as_ptr(),
            Script::column_offset(script.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"script_type".as_ptr(),
            Script::type_(script.op_arrow()),
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"script_type_name".as_ptr(),
            crate::src::objects::script::ToString(Script::type_(script.op_arrow())),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"compilation_kind".as_ptr(),
            Script::compilation_kind(script.op_arrow()),
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"compilation_kind_name".as_ptr(),
            ToString_CompilationKind(Script::compilation_kind(script.op_arrow())),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"compilation_state".as_ptr(),
            Script::compilation_state(script.op_arrow()),
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"compilation_state_name".as_ptr(),
            ToString_CompilationState(Script::compilation_state(script.op_arrow())),
        );
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"is_repl_mode".as_ptr(),
            Script::is_repl_mode(script.op_arrow()),
        );
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"break_on_entry".as_ptr(),
            Script::break_on_entry(script.op_arrow()),
        );
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"produce_compile_hints".as_ptr(),
            Script::produce_compile_hints(script.op_arrow()),
        );
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"deserialized".as_ptr(),
            Script::deserialized(script.op_arrow()),
        );
        let origin_options = Script::origin_options(script.op_arrow());
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"origin_is_shared_cross_origin".as_ptr(),
            origin_options.IsSharedCrossOrigin(),
        );
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"origin_is_opaque".as_ptr(),
            origin_options.IsOpaque(),
        );
        Self::AddBoolEdge(this, entry, HeapGraphEdge::kInternal, c"origin_is_wasm".as_ptr(), origin_options.IsWasm());
        Self::AddBoolEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"origin_is_module".as_ptr(),
            origin_options.IsModule(),
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"source".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base),
            offset_of!(Script, source_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"name".as_ptr(),
            Script::name(script.op_arrow()),
            offset_of!(Script, name_) as i32,
        );
        Self::TagObject(
            this,
            Script::line_ends(script.op_arrow()).base,
            c"(script line ends)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"line_ends".as_ptr(),
            Script::line_ends(script.op_arrow()).base,
            offset_of!(Script, line_ends_) as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(Script::infos(script.op_arrow()).base.base),
            c"(infos)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(Script::host_defined_options(script.op_arrow()).base.base),
            c"(host-defined options)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        if Script::type_(script.op_arrow()) == script_type::kWasm {
            // Wasm reuses some otherwise unused fields for wasm-specific information.
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"wasm_breakpoint_infos".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Script::wasm_breakpoint_infos(script.op_arrow()).base.base),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"wasm_managed_native_module".as_ptr(),
                Script::wasm_managed_native_module(script.op_arrow()),
                offset_of!(Script, eval_from_position_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"wasm_weak_instance_list".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Script::wasm_weak_instance_list(script.op_arrow()).base.base),
                offset_of!(Script, infos_) as i32,
            );
        } else {
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"eval_from_shared_or_wrapped_arguments".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    Script::eval_from_shared_or_wrapped_arguments(script.op_arrow()).base.base,
                ),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments_) as i32,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"infos".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Script::infos(script.op_arrow()).base.base),
                offset_of!(Script, infos_) as i32,
            );
        }
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"eval_from_scope_info".as_ptr(),
            Script::eval_from_scope_info(script.op_arrow()),
            offset_of!(Script, eval_from_scope_info_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"compiled_lazy_function_positions".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Script::compiled_lazy_function_positions(script.op_arrow()).base.base,
            ),
            offset_of!(Script, compiled_lazy_function_positions_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"source_url".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Script::source_url(script.op_arrow()).base.base),
            offset_of!(Script, source_url_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"source_mapping_url".as_ptr(),
            Script::source_mapping_url(script.op_arrow()),
            offset_of!(Script, source_mapping_url_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"debug_id".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Script::debug_id(script.op_arrow()).base.base),
            offset_of!(Script, debug_id_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"host_defined_options".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Script::host_defined_options(script.op_arrow()).base.base),
            offset_of!(Script, host_defined_options_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"source_hash".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Script::source_hash(script.op_arrow()).base.base),
            offset_of!(Script, source_hash_) as i32,
        );
    }

    pub unsafe fn ExtractAccessorInfoReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        accessor_info: Tagged_AccessorInfo,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"name".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(AccessorInfo::name(accessor_info.op_arrow()).base.base),
            offset_of!(AccessorInfo, name_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"data".as_ptr(),
            AccessorInfo::data(accessor_info.op_arrow()),
            offset_of!(AccessorInfo, data_) as i32,
        );
    }

    pub unsafe fn ExtractAccessorPairReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        accessors: Tagged_AccessorPair,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"getter".as_ptr(),
            AccessorPair::getter(accessors.op_arrow()),
            offset_of!(AccessorPair, getter_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"setter".as_ptr(),
            AccessorPair::setter(accessors.op_arrow()),
            offset_of!(AccessorPair, setter_) as i32,
        );
    }

    pub unsafe fn ExtractJSWeakRefReferences(this: *mut Self, entry: *mut HeapEntry, js_weak_ref: Tagged_JSWeakRef) {
        Self::SetWeakReference_i8_ptr(
            this,
            entry,
            c"target".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(JSWeakRef::target(js_weak_ref.op_arrow()).base.base),
            offset_of!(JSWeakRef, target_) as i32,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn ExtractWeakCellReferences(this: *mut Self, entry: *mut HeapEntry, weak_cell: Tagged_WeakCell) {
        Self::SetWeakReference_i8_ptr(
            this,
            entry,
            c"target".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(WeakCell::target(weak_cell.op_arrow()).base.base),
            offset_of!(WeakCell, target_) as i32,
            HeapEntry::kVerify,
        );
        Self::SetWeakReference_i8_ptr(
            this,
            entry,
            c"unregister_token".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(WeakCell::unregister_token(weak_cell.op_arrow()).base.base),
            offset_of!(WeakCell, unregister_token_) as i32,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn TagBuiltinCodeObject(this: *mut Self, code: Tagged_Code, name: *const i8) {
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(code.base.base),
            StringsStorage::GetFormatted((*this).names_, c"system / Code / %s (builtin)".as_ptr(), rt::va!(name)),
            __Cr_optional_Type_c62f1::new(),
            true,
        );
        if Code::has_instruction_stream(code.op_arrow()) {
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Code::instruction_stream(code.op_arrow()).base.base),
                StringsStorage::GetFormatted(
                    (*this).names_,
                    c"system / InstructionStream / %s (builtin)".as_ptr(),
                    rt::va!(name),
                ),
                __Cr_optional_Type_c62f1::new(),
                true,
            );
        }
    }

    pub unsafe fn ExtractCodeReferences(this: *mut Self, entry: *mut HeapEntry, code: Tagged_Code) {
        if !Code::has_instruction_stream(code.op_arrow()) {
            return;
        }
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"instruction_stream".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(Code::instruction_stream(code.op_arrow()).base.base),
            Code::kInstructionStreamOffset as i32,
        );
        if Code::kind(code.op_arrow()) == code_kind::BASELINE {
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Code::bytecode_or_interpreter_data(code.op_arrow()).base.base),
                c"(interpreter data)".as_ptr(),
                __Cr_optional_Type_c62f1::new(),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"interpreter_data".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Code::bytecode_or_interpreter_data(code.op_arrow()).base.base),
                Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            );
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Code::bytecode_offset_table(code.op_arrow()).base.base),
                c"(bytecode offset table)".as_ptr(),
                __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"bytecode_offset_table".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Code::bytecode_offset_table(code.op_arrow()).base.base),
                Code::kPositionTableOffset as i32,
            );
        } else if Code::uses_deoptimization_data(code.op_arrow()) {
            let deoptimization_data = Code::deoptimization_data(code.op_arrow());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(deoptimization_data.base.base),
                c"(code deopt data)".as_ptr(),
                __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"deoptimization_data".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(deoptimization_data.base.base),
                Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            );
            if *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*deoptimization_data.op_arrow()).base.base.base,
            )) > 0
            {
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        DeoptimizationData::FrameTranslation(deoptimization_data.op_arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                    false,
                );
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        DeoptimizationData::LiteralArray(deoptimization_data.op_arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                    false,
                );
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        DeoptimizationData::InliningPositions(deoptimization_data.op_arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                    false,
                );
            }
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(Code::source_position_table(code.op_arrow()).base.base),
                c"(source position table)".as_ptr(),
                __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                false,
            );
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"source_position_table".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(Code::source_position_table(code.op_arrow()).base.base),
                Code::kPositionTableOffset as i32,
            );
        }
    }

    pub unsafe fn ExtractInstructionStreamReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        istream: Tagged_InstructionStream,
    ) {
        let mut code = Tagged_Code::new();
        if !InstructionStream::TryGetCode(istream.op_arrow(), &raw mut code, kAcquireLoad) {
            return;
        }
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(code.base.base),
            c"(code)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"code".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(code.base.base),
            InstructionStream::kCodeOffset as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(InstructionStream::relocation_info(istream.op_arrow()).base.base),
            c"(code relocation info)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"relocation_info".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(InstructionStream::relocation_info(istream.op_arrow()).base.base),
            InstructionStream::kRelocationInfoOffset as i32,
        );
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            let mut reloc_index: i32 = 0;
            {
                let mut it = rt::room!(RelocIterator);
                RelocIterator::ctor_Tagged_InstructionStream(
                    &raw mut it,
                    istream,
                    InstructionStream_BodyDescriptor::kRelocModeMask,
                );
                while !RelocIteratorBase_RelocInfo::done(&raw const it.base) {
                    let rinfo = RelocIteratorBase_RelocInfo::rinfo(&raw mut it.base);
                    if RelocInfo::IsCodeTargetMode(RelocInfo::rmode(rinfo)) {
                        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
                        Self::SetHiddenReference(
                            this,
                            istream.base,
                            entry,
                            reloc_index,
                            Tagged_Object::new_TaggedImpl_1_usize(target.base.base),
                            -1 * kTaggedSize,
                        );
                        reloc_index = reloc_index.wrapping_add(1);
                    } else if RelocInfo::IsEmbeddedObjectMode(RelocInfo::rmode(rinfo)) {
                        let object = RelocInfo::target_object(rinfo);
                        if Code::IsWeakObject(code.op_arrow(), object) {
                            Self::SetWeakReference(
                                this,
                                entry,
                                reloc_index,
                                Tagged_Object::new_TaggedImpl_1_usize(object.base),
                                optional_i32::__Cr_new_c1160(),
                            );
                            reloc_index = reloc_index.wrapping_add(1);
                        } else {
                            Self::SetHiddenReference(
                                this,
                                istream.base,
                                entry,
                                reloc_index,
                                Tagged_Object::new_TaggedImpl_1_usize(object.base),
                                -1 * kTaggedSize,
                            );
                            reloc_index = reloc_index.wrapping_add(1);
                        }
                    }
                    RelocIteratorBase_RelocInfo::next(&raw mut it.base);
                }
            }
        }
    }

    pub unsafe fn ExtractCellReferences(this: *mut Self, entry: *mut HeapEntry, cell: Tagged_Cell) {
        let maybe_value = Cell::maybe_value(cell.op_arrow());
        let mut heap_object = Tagged_HeapObject::new();
        let mut reference_type: HeapObjectReferenceType = 0;
        if TaggedImpl_0_usize::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p(
            &raw const maybe_value.base,
            &raw mut heap_object,
            &raw mut reference_type,
        ) {
            if reference_type == heap_object_reference_type::WEAK {
                Self::SetWeakReference_i8_ptr(
                    this,
                    entry,
                    c"value".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    offset_of!(Cell, maybe_value_) as i32,
                    HeapEntry::kVerify,
                );
            } else {
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"value".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    offset_of!(Cell, maybe_value_) as i32,
                );
            }
        }
    }

    pub unsafe fn ExtractFeedbackCellReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        feedback_cell: Tagged_FeedbackCell,
    ) {
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(feedback_cell.base.base),
            c"(feedback cell)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"value".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(FeedbackCell::value(feedback_cell.op_arrow()).base.base),
            offset_of!(FeedbackCell, value_) as i32,
        );
    }

    pub unsafe fn ExtractPropertyCellReferences(this: *mut Self, entry: *mut HeapEntry, cell: Tagged_PropertyCell) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"value".as_ptr(),
            PropertyCell::value(cell.op_arrow()),
            offset_of!(PropertyCell, value_) as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(PropertyCell::dependent_code(cell.op_arrow()).base.base),
            c"(dependent code)".as_ptr(),
            __Cr_optional_Type_c62f1::new(),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"dependent_code".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(PropertyCell::dependent_code(cell.op_arrow()).base.base),
            offset_of!(PropertyCell, dependent_code_) as i32,
        );
    }

    pub unsafe fn ExtractPrototypeInfoReferences(this: *mut Self, entry: *mut HeapEntry, info: Tagged_PrototypeInfo) {
        Self::TagObject(
            this,
            PrototypeInfo::prototype_chain_enum_cache(info.op_arrow()).base,
            c"(prototype chain enum cache)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
            false,
        );
        Self::TagObject(
            this,
            PrototypeInfo::prototype_users(info.op_arrow()).base,
            c"(prototype users)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
            false,
        );
    }

    pub unsafe fn ExtractAllocationSiteReferences(this: *mut Self, entry: *mut HeapEntry, site: Tagged_AllocationSite) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"transition_info".as_ptr(),
            AllocationSite::transition_info_or_boilerplate(site.op_arrow()).base,
            offset_of!(AllocationSite, transition_info_or_boilerplate_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"nested_site".as_ptr(),
            AllocationSite::nested_site(site.op_arrow()).base,
            offset_of!(AllocationSite, nested_site_) as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(AllocationSite::dependent_code(site.op_arrow()).base.base),
            c"(dependent code)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"dependent_code".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(AllocationSite::dependent_code(site.op_arrow()).base.base),
            offset_of!(AllocationSite, dependent_code_) as i32,
        );
    }

    pub unsafe fn ExtractArrayBoilerplateDescriptionReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        value: Tagged_ArrayBoilerplateDescription,
    ) {
        let constant_elements = ArrayBoilerplateDescription::constant_elements(value.op_arrow());
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"constant_elements".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(constant_elements.base.base),
            offset_of!(ArrayBoilerplateDescription, constant_elements_) as i32,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(constant_elements.base.base),
            c"(constant elements)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
    }

    pub unsafe fn ExtractRegExpBoilerplateDescriptionReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        value: Tagged_RegExpBoilerplateDescription,
    ) {
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpBoilerplateDescription::data(
                    value.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::isolate(this)),
                )
                .base
                .base,
            ),
            c"(RegExpData)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
    }

    pub unsafe fn ExtractJSArrayBufferReferences(this: *mut Self, entry: *mut HeapEntry, buffer: Tagged_JSArrayBuffer) {
        // Setup a reference to a native memory backing_store object.
        if JSArrayBuffer::backing_store(buffer.op_arrow()).is_null() {
            return;
        }
        let data_size = JSArrayBuffer::GetByteLength(buffer.op_arrow());
        let mut allocator = ExternalDataEntryAllocator::new(data_size, this, c"system / JSArrayBufferData".as_ptr());
        let data_entry = HeapSnapshotGenerator::FindOrAddEntry(
            (*this).generator_,
            JSArrayBuffer::backing_store(buffer.op_arrow()),
            &raw mut allocator as *mut HeapEntriesAllocator,
        );
        HeapEntry::SetNamedReference(
            entry,
            HeapGraphEdge::kInternal,
            c"backing_store".as_ptr(),
            data_entry,
            (*this).generator_,
            HeapEntry::kOffHeapPointer,
        );
    }

    pub unsafe fn ExtractJSPromiseReferences(this: *mut Self, entry: *mut HeapEntry, promise: Tagged_JSPromise) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"reactions_or_result".as_ptr(),
            JSPromise::reactions_or_result(promise.op_arrow()).base,
            offset_of!(JSPromise, reactions_or_result_) as i32,
        );
    }

    pub unsafe fn ExtractJSGeneratorObjectReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        generator: Tagged_JSGeneratorObject,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"function".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(JSGeneratorObject::function(generator.op_arrow()).base.base),
            offset_of!(JSGeneratorObject, function_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"context".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(JSGeneratorObject::context(generator.op_arrow()).base.base),
            offset_of!(JSGeneratorObject, context_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"receiver".as_ptr(),
            JSGeneratorObject::receiver(generator.op_arrow()).base,
            offset_of!(JSGeneratorObject, receiver_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"parameters_and_registers".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                JSGeneratorObject::parameters_and_registers(generator.op_arrow()).base.base,
            ),
            offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"continuation".as_ptr(),
            JSGeneratorObject::continuation(generator.op_arrow()),
        );
    }

    pub unsafe fn ExtractFixedArrayReferences(this: *mut Self, entry: *mut HeapEntry, array: Tagged_FixedArray) {
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow()).base.base,
        ));
        let mut i: u32 = 0;
        let l = array_len;
        while i < l {
            Self::SetInternalReference(
                this,
                entry,
                i as i32,
                TaggedArrayBase_FixedArray_Object::get(array.op_arrow() as *const TaggedArrayBase_FixedArray_Object, i),
                TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(i as i32),
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractNumberReference(this: *mut Self, entry: *mut HeapEntry, number: Tagged_Object) {
        // Must be large enough to fit any double, int, or size_t.
        rt::large!(arr, [i8; 32]);
        let buffer = ArrayVector_i8_32(arr);
        let mut string = string_view::__Cr_new_41bb1();
        if IsSmi_Tagged_Object(number) {
            let int_value = Smi::ToInt(number);
            string = IntToStringView(int_value, buffer);
        } else {
            let double_value =
                HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow());
            string = DoubleToStringView(double_value, buffer);
        }
        // GetCopy() requires a null-terminated C-String, as the underlying hash map
        // uses strcmp.
        let name: *const i8 = {
            rt::temp!(t_1, string);
            StringsStorage::GetCopy(
                (*this).names_,
                string::c_str({
                    string::ctor_string_view_0(t_1.p(), string, rt::zeroed!(allocator_i8));
                    t_1.live()
                }),
            )
        };
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map_);
        let child_entry = HeapSnapshot::AddEntry((*this).snapshot_, HeapEntry::kString, name, id, 0, 0);
        HeapEntry::SetNamedReference(
            entry,
            HeapGraphEdge::kInternal,
            c"value".as_ptr(),
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn ExtractBytecodeArrayReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        bytecode: Tagged_BytecodeArray,
    ) {
        Self::RecursivelyTagConstantPool(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(BytecodeArray::constant_pool(bytecode.op_arrow()).base.base),
            c"(constant pool)".as_ptr(),
            HeapEntry::kCode,
            3,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(BytecodeArray::handler_table(bytecode.op_arrow()).base.base),
            c"(handler table)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
        Self::TagObject(
            this,
            BytecodeArray::raw_source_position_table(bytecode.op_arrow(), kAcquireLoad).base,
            c"(source position table)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
            false,
        );
    }

    pub unsafe fn ExtractScopeInfoReferences(this: *mut Self, entry: *mut HeapEntry, info: Tagged_ScopeInfo) {
        // Empty ScopeInfo is used for builtins and NativeContexts and does not have
        // any of the following fields.
        if ScopeInfo::IsEmpty(info.op_arrow()) {
            return;
        }
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"scope_type".as_ptr(),
            ScopeInfo::scope_type(info.op_arrow()) as i32,
        );
        Self::AddStringEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"scope_type_name".as_ptr(),
            crate::src::objects::scope_info::ToString(ScopeInfo::scope_type(info.op_arrow())),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"scope_id".as_ptr(),
            ScopeInfo::UniqueIdInScript(info.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"context_local_count".as_ptr(),
            ScopeInfo::ContextLocalCount(info.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"parameter_count".as_ptr(),
            ScopeInfo::ParameterCount(info.op_arrow()),
        );
        if ScopeInfo::HasOuterScopeInfo(info.op_arrow()) {
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                c"outer_scope_info".as_ptr(),
                Tagged_Object::new_TaggedImpl_1_usize(ScopeInfo::OuterScopeInfo(info.op_arrow()).base.base),
                ScopeInfo::OuterScopeInfoOffset(info.op_arrow()),
            );
        }
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"start_position".as_ptr(),
            ScopeInfo::StartPosition(info.op_arrow()),
        );
        Self::AddIntEdge(
            this,
            entry,
            HeapGraphEdge::kInternal,
            c"end_position".as_ptr(),
            ScopeInfo::EndPosition(info.op_arrow()),
        );
        if !ScopeInfo::HasInlinedLocalNames(info.op_arrow()) {
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ScopeInfo::context_local_names_hashtable(info.op_arrow()).base.base,
                ),
                c"(context local names)".as_ptr(),
                __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                false,
            );
        }
    }

    pub unsafe fn ExtractFeedbackVectorReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        feedback_vector: Tagged_FeedbackVector,
    ) {
        let mut i: u32 = 0;
        while i < *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(feedback_vector.op_arrow())) {
            let maybe_entry: Tagged_MaybeObject =
                FeedbackVector::slots_start(feedback_vector.op_arrow()).base.op_add(i).op_deref();
            let mut entry_obj = Tagged_HeapObject::new();
            if maybe_entry.base.GetHeapObjectIfStrong(&raw mut entry_obj)
                && (Map::instance_type(HeapObject::map(entry_obj.op_arrow()).op_arrow()) == WEAK_FIXED_ARRAY_TYPE
                    || IsFixedArrayExact_Tagged_HeapObject(entry_obj))
            {
                Self::TagObject(
                    this,
                    Tagged_Object::new_TaggedImpl_1_usize(entry_obj.base),
                    c"(feedback)".as_ptr(),
                    __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kCode),
                    false,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractDescriptorArrayReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        array: Tagged_DescriptorArray,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"enum_cache".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(DescriptorArray::enum_cache(array.op_arrow()).base.base),
            offset_of!(DescriptorArray, enum_cache_) as i32,
        );
        let start = CompressedMaybeObjectSlot::new_CompressedObjectSlot(
            DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0).base,
        );
        let end = CompressedMaybeObjectSlot::new_CompressedObjectSlot(
            DescriptorArray::GetDescriptorSlot(
                array.op_arrow(),
                DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32,
            )
            .base,
        );
        let mut i: i32 = 0;
        while start.base.op_add(i as u32).base.op_lt(end.base) {
            let slot: CompressedMaybeObjectSlot = start.base.op_add(i as u32);
            let offset = slot.base.address().wrapping_sub(array.base.address()) as i32;
            let object: Tagged_MaybeObject = slot.op_deref();
            let mut heap_object = Tagged_HeapObject::new();
            if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                Self::SetWeakReference(
                    this,
                    entry,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(offset),
                );
            } else if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::SetInternalReference(
                    this,
                    entry,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    offset,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractEnumCacheReferences(this: *mut Self, entry: *mut HeapEntry, cache: Tagged_EnumCache) {
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(EnumCache::keys(cache.op_arrow()).base.base),
            c"(enum cache)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
            false,
        );
        Self::TagObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(EnumCache::indices(cache.op_arrow()).base.base),
            c"(enum cache)".as_ptr(),
            __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
            false,
        );
    }

    pub unsafe fn ExtractTransitionArrayReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        transitions: Tagged_TransitionArray,
    ) {
        if TransitionArray::HasPrototypeTransitions(transitions.op_arrow()) {
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    TransitionArray::GetPrototypeTransitions(transitions.op_arrow()).base.base,
                ),
                c"(prototype transitions)".as_ptr(),
                __Cr_optional_Type_c62f1::new_Type_0(HeapEntry::kObjectShape),
                false,
            );
        }
    }

    pub unsafe fn ExtractWeakArrayReferences_WeakArrayList(
        this: *mut Self,
        header_size: i32,
        entry: *mut HeapEntry,
        array: Tagged_WeakArrayList,
    ) {
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::ulength(array.op_arrow()));
        for i in 0..array_len {
            let object = TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                i,
            );
            let mut heap_object = Tagged_HeapObject::new();
            if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                Self::SetWeakReference(
                    this,
                    entry,
                    i as i32,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::new_u32_0((header_size as u32).wrapping_add(i.wrapping_mul(kTaggedSize as u32))),
                );
            } else if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::SetInternalReference(
                    this,
                    entry,
                    i as i32,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    (header_size as u32).wrapping_add(i.wrapping_mul(kTaggedSize as u32)) as i32,
                );
            }
        }
    }

    pub unsafe fn ExtractWeakArrayReferences_WeakFixedArray(
        this: *mut Self,
        header_size: i32,
        entry: *mut HeapEntry,
        array: Tagged_WeakFixedArray,
    ) {
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow()).base.base,
        ));
        for i in 0..array_len {
            let object = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            );
            let mut heap_object = Tagged_HeapObject::new();
            if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                Self::SetWeakReference(
                    this,
                    entry,
                    i as i32,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    optional_i32::new_u32_0((header_size as u32).wrapping_add(i.wrapping_mul(kTaggedSize as u32))),
                );
            } else if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                Self::SetInternalReference(
                    this,
                    entry,
                    i as i32,
                    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                    (header_size as u32).wrapping_add(i.wrapping_mul(kTaggedSize as u32)) as i32,
                );
            }
        }
    }

    pub unsafe fn ExtractPropertyReferences(this: *mut Self, js_obj: Tagged_JSObject, entry: *mut HeapEntry) {
        let isolate = Isolate::Current();
        if JSReceiver::HasFastProperties(js_obj.op_arrow() as *const JSReceiver) {
            let descs =
                Map::instance_descriptors(HeapObject::map(&raw const (*js_obj.op_arrow()).base.base).op_arrow());
            let mut range_1 =
                Map::IterateOwnDescriptors(HeapObject::map(&raw const (*js_obj.op_arrow()).base.base).op_arrow());
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descs.op_arrow(), i);
                match details.location() {
                    property_location::kField => {
                        let k = DescriptorArray::GetKey(descs.op_arrow(), i);
                        let field_index =
                            FieldIndex::ForDetails(HeapObject::map(&raw const (*js_obj.op_arrow()).base.base), details);
                        let value = JSObject::RawFastPropertyAt(js_obj.op_arrow(), field_index).base;
                        let field_offset: i32 = if field_index.is_inobject() { field_index.offset() } else { -1 };
                        Self::SetDataOrAccessorPropertyReference(
                            this,
                            details.kind(),
                            entry,
                            k,
                            value,
                            std::ptr::null::<i8>(),
                            field_offset,
                        );
                    }
                    property_location::kDescriptor => {
                        Self::SetDataOrAccessorPropertyReference(
                            this,
                            details.kind(),
                            entry,
                            DescriptorArray::GetKey(descs.op_arrow(), i),
                            DescriptorArray::GetStrongValue(descs.op_arrow(), i),
                            std::ptr::null::<i8>(),
                            -1,
                        );
                    }
                    _ => {}
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        } else if IsJSGlobalObject_Tagged_HeapObject(js_obj.base) {
            // We assume that global objects can only have slow properties.
            let dictionary = JSGlobalObject::global_dictionary(
                Cast_JSGlobalObject_JSObject_Tagged(js_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                kAcquireLoad,
            );
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut range_2 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base.base);
            let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
            let end_2 = InternalIndex_Range::end(&raw mut range_2);
            while begin_2.op_ne(end_2) {
                'next: {
                    let i = InternalIndex::op_deref(&raw mut begin_2);
                    if !HashTable_GlobalDictionary_a754::IsKey(
                        roots,
                        HashTable_GlobalDictionary_a754::KeyAt(&raw mut (*dictionary.op_arrow()).base.base.base, i),
                    ) {
                        break 'next;
                    }
                    let cell = GlobalDictionary::CellAt(dictionary.op_arrow(), i);
                    let name = PropertyCell::name(cell.op_arrow());
                    let value = PropertyCell::value(cell.op_arrow());
                    let details = PropertyCell::property_details(cell.op_arrow());
                    Self::SetDataOrAccessorPropertyReference(
                        this,
                        details.kind(),
                        entry,
                        name,
                        value,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                }
                InternalIndex::op_inc(&raw mut begin_2);
            }
        } else {
            let dictionary = JSReceiver::property_dictionary(js_obj.op_arrow() as *const JSReceiver);
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut range_3 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base.base);
            let mut begin_3 = InternalIndex_Range::begin(&raw mut range_3);
            let end_3 = InternalIndex_Range::end(&raw mut range_3);
            while begin_3.op_ne(end_3) {
                'next: {
                    let i = InternalIndex::op_deref(&raw mut begin_3);
                    let k = HashTable_NameDictionary_bcd9::KeyAt(&raw mut (*dictionary.op_arrow()).base.base.base, i);
                    if !HashTable_NameDictionary_bcd9::IsKey(roots, k) {
                        break 'next;
                    }
                    let value = Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow()).base.base, i);
                    let details =
                        Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow()).base.base, i);
                    Self::SetDataOrAccessorPropertyReference(
                        this,
                        details.kind(),
                        entry,
                        Cast_Name_Object_Tagged(k, SourceLocation::CurrentIfDebug()),
                        value,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                }
                InternalIndex::op_inc(&raw mut begin_3);
            }
        }
    }

    pub unsafe fn ExtractAccessorPairProperty(
        this: *mut Self,
        entry: *mut HeapEntry,
        key: Tagged_Name,
        callback_obj: Tagged_Object,
        field_offset: i32,
    ) {
        if !IsAccessorPair(callback_obj) {
            return;
        }
        let accessors = Cast_AccessorPair_Object_Tagged(callback_obj, SourceLocation::CurrentIfDebug());
        Self::SetPropertyReference(
            this,
            entry,
            key,
            Tagged_Object::new_TaggedImpl_1_usize(accessors.base.base),
            std::ptr::null::<i8>(),
            field_offset,
        );
        let getter = AccessorPair::getter(accessors.op_arrow());
        if !IsOddball(getter) {
            Self::SetPropertyReference(this, entry, key, getter, c"get %s".as_ptr(), -1);
        }
        let setter = AccessorPair::setter(accessors.op_arrow());
        if !IsOddball(setter) {
            Self::SetPropertyReference(this, entry, key, setter, c"set %s".as_ptr(), -1);
        }
    }

    pub unsafe fn ExtractElementReferences(this: *mut Self, js_obj: Tagged_JSObject, entry: *mut HeapEntry) {
        let roots = GetReadOnlyRoots();
        if JSObject::HasObjectElements(js_obj.op_arrow()) {
            let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                JSObject::elements(js_obj.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let length: u32 = if IsJSArray_Tagged_HeapObject(js_obj.base) {
                Smi::ToUInt(
                    JSArray::length(Cast_JSArray_JSObject_Tagged(js_obj, SourceLocation::CurrentIfDebug()).op_arrow())
                        .base,
                )
            } else {
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*elements.op_arrow()).base.base,
                ))
            };
            for i in 0..length {
                if !IsTheHole(TaggedArrayBase_FixedArray_Object::get(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )) {
                    Self::SetElementReference(
                        this,
                        entry,
                        i as i32,
                        TaggedArrayBase_FixedArray_Object::get(
                            elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                    );
                }
            }
        } else if JSObject::HasDictionaryElements(js_obj.op_arrow()) {
            let dictionary = JSObject::element_dictionary(js_obj.op_arrow());
            let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base);
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                'next: {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let k = HashTable_NumberDictionary_b611::KeyAt(&raw mut (*dictionary.op_arrow()).base.base, i);
                    if !HashTable_NumberDictionary_b611::IsKey(roots, k) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
                        k,
                        SourceLocation::CurrentIfDebug(),
                    )));
                    Self::SetElementReference(
                        this,
                        entry,
                        index as i32,
                        Dictionary_NumberDictionary_34b2::ValueAt(
                            dictionary.op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                            i,
                        ),
                    );
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
    }

    pub unsafe fn ExtractInternalReferences(this: *mut Self, js_obj: Tagged_JSObject, entry: *mut HeapEntry) {
        let length = JSObject::GetEmbedderFieldCount(js_obj.op_arrow());
        for i in 0..length {
            let o = JSObject::GetEmbedderField(js_obj.op_arrow(), i);
            Self::SetInternalReference(this, entry, i, o, JSObject::GetEmbedderFieldOffset(js_obj.op_arrow(), i));
        }
        if IsJSApiWrapperObject(js_obj.base) {
            raw_hash_set_9600::insert_Tagged_JSObject_0(
                HeapSnapshotGenerator::GetCppHeapWrappers((*this).generator_) as *mut raw_hash_set_9600,
                &raw const js_obj,
            );
        }
    }

    pub unsafe fn ExtractCppHeapExternalReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged_CppHeapExternalObject,
    ) {
        raw_hash_set_9600::insert_Tagged_CppHeapExternalObject_0(
            HeapSnapshotGenerator::GetCppHeapWrappers((*this).generator_) as *mut raw_hash_set_9600,
            &raw const obj,
        );
    }

    pub unsafe fn ExtractCppGCManagedBaseReferences(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged_CppGCManagedBase,
    ) {
        raw_hash_set_9600::insert_Tagged_CppGCManagedBase_0(
            HeapSnapshotGenerator::GetCppHeapWrappers((*this).generator_) as *mut raw_hash_set_9600,
            &raw const obj,
        );
    }

    pub unsafe fn ExtractWasmStructReferences(this: *mut Self, obj: Tagged_WasmStruct, entry: *mut HeapEntry) {
        let info = Map::wasm_type_info(HeapObject::map(&raw const (*obj.op_arrow()).base.base.base).op_arrow());
        let type_ = TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), WasmTypeInfo::type_index(info.op_arrow()));
        let names = GetCanonicalTypeNamesProvider();
        let isolate = Heap::isolate((*this).heap_);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                rt::large!(sb, StringBuilder);
                StringBuilder::ctor(sb);
                let _sb = rt::guard(sb);
                CanonicalTypeNamesProvider::PrintFieldName(names, sb, WasmTypeInfo::type_index(info.op_arrow()), i);
                op_shl(sb, 0);
                let field_name = StringsStorage::GetCopy((*this).names_, StringBuilder::start(sb));
                match CanonicalStructType::field(type_, i).base.kind() as i32 {
                    6 /* kI8 */ | 7 /* kI16 */ | 1 /* kI32 */ | 2 /* kI64 */ | 8 /* kF16 */ | 3 /* kF32 */ | 4 /* kF64 */ | 5 /* kS128 */ => {
                        let mut value_string = rt::room!(string);
                        WasmValue::to_string(&raw mut value_string, &WasmStruct::GetFieldValue(obj.op_arrow(), i));
                        let _value_string = rt::guard(&raw mut value_string);
                        let value_name = StringsStorage::GetCopy((*this).names_, string::c_str(&raw const value_string));
                        let id = HeapObjectsMap::get_next_id((*this).heap_object_map_);
                        let child_entry = HeapSnapshot::AddEntry((*this).snapshot_, HeapEntry::kString, value_name, id, 0, 0);
                        HeapEntry::SetNamedReference(entry, HeapGraphEdge::kInternal, field_name, child_entry, (*this).generator_, HeapEntry::kVerify);
                    }
                    9 /* kRef */ | 10 /* kRefNull */ => {
                        let field_offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                        let value: Tagged_Object = WasmStruct::RawField(obj.op_arrow(), field_offset).load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = Self::GetEntry(this, value);
                        HeapEntry::SetNamedReference(entry, HeapGraphEdge::kProperty, field_name, value_entry, (*this).generator_, HeapEntry::kVerify);
                        Self::MarkVisitedField(this, WasmStruct::kHeaderSize.wrapping_add(field_offset));
                    }
                    0 /* kVoid */ | 11 /* kTop */ | 12 /* kBottom */ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractWasmCustomMapReferences(this: *mut Self, obj: Tagged_WasmCustomMap, entry: *mut HeapEntry) {
        // Inherited from ExtractMapReferences:
        Self::ExtractMapReferences(this, entry, Tagged_Map::new_WasmCustomMap(obj));
        // Inherited from ExtractWasmStructReferences:
        // TODO(jkummerow): Deduplicate.
        let info = Map::wasm_type_info(HeapObject::map(&raw const (*obj.op_arrow()).base.base).op_arrow());
        let type_ = TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), WasmTypeInfo::type_index(info.op_arrow()));
        let names = GetCanonicalTypeNamesProvider();
        let isolate = Heap::isolate((*this).heap_);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                rt::large!(sb, StringBuilder);
                StringBuilder::ctor(sb);
                let _sb = rt::guard(sb);
                CanonicalTypeNamesProvider::PrintFieldName(names, sb, WasmTypeInfo::type_index(info.op_arrow()), i);
                op_shl(sb, 0);
                let field_name = StringsStorage::GetCopy((*this).names_, StringBuilder::start(sb));
                match CanonicalStructType::field(type_, i).base.kind() as i32 {
                    6 /* kI8 */ | 7 /* kI16 */ | 1 /* kI32 */ | 2 /* kI64 */ | 8 /* kF16 */ | 3 /* kF32 */ | 4 /* kF64 */ | 5 /* kS128 */ => {
                        let mut value_string = rt::room!(string);
                        WasmValue::to_string(&raw mut value_string, &WasmCustomMap::GetFieldValue(obj.op_arrow(), i));
                        let _value_string = rt::guard(&raw mut value_string);
                        let value_name = StringsStorage::GetCopy((*this).names_, string::c_str(&raw const value_string));
                        let id = HeapObjectsMap::get_next_id((*this).heap_object_map_);
                        let child_entry = HeapSnapshot::AddEntry((*this).snapshot_, HeapEntry::kString, value_name, id, 0, 0);
                        HeapEntry::SetNamedReference(entry, HeapGraphEdge::kInternal, field_name, child_entry, (*this).generator_, HeapEntry::kVerify);
                    }
                    9 /* kRef */ | 10 /* kRefNull */ => {
                        let field_offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                        let value: Tagged_Object = WasmCustomMap::RawField(obj.op_arrow(), field_offset).load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = Self::GetEntry(this, value);
                        HeapEntry::SetNamedReference(entry, HeapGraphEdge::kProperty, field_name, value_entry, (*this).generator_, HeapEntry::kVerify);
                        Self::MarkVisitedField(this, WasmCustomMap::kHeaderSize.wrapping_add(field_offset));
                    }
                    0 /* kVoid */ | 11 /* kTop */ | 12 /* kBottom */ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractWasmArrayReferences(this: *mut Self, obj: Tagged_WasmArray, entry: *mut HeapEntry) {
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(HeapObject::map(&raw const (*obj.op_arrow()).base.base.base).op_arrow()).op_arrow(),
        );
        if !element_type.base.is_ref() {
            return;
        }
        let isolate = Heap::isolate((*this).heap_);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut i: u32 = 0;
        while i < WasmArray::length(obj.op_arrow()) {
            let value: Tagged_Object = WasmArray::ElementSlot(obj.op_arrow(), i)
                .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(isolate));
            Self::SetElementReference(this, entry, i as i32, value);
            Self::MarkVisitedField(this, WasmArray::element_offset(obj.op_arrow(), i) as i32);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ExtractWasmTrustedInstanceDataReferences(
        this: *mut Self,
        trusted_data: Tagged_WasmTrustedInstanceData,
        entry: *mut HeapEntry,
    ) {
        for i in 0..13usize {
            let offset = *array_u16_13::op_index(WasmTrustedInstanceData_kTaggedFieldOffsets.p(), i);
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                *array_const_i8_ptr_13::op_index(WasmTrustedInstanceData_kTaggedFieldNames.p(), i),
                TaggedField_Object::load(trusted_data.base, offset as i32),
                offset as i32,
            );
        }
        for i in 0..8usize {
            let offset = *array_u16_8::op_index(WasmTrustedInstanceData_kProtectedFieldOffsets.p(), i);
            Self::SetInternalReference_i8_ptr(
                this,
                entry,
                *array_const_i8_ptr_8::op_index(WasmTrustedInstanceData_kProtectedFieldNames.p(), i),
                TrustedObject::RawProtectedPointerField(&raw const (*trusted_data.op_arrow()).base.base, offset as i32)
                    .base
                    .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_))),
                offset as i32,
            );
        }
    }

    pub unsafe fn ExtractWasmInstanceObjectReferences(
        this: *mut Self,
        instance_object: Tagged_WasmInstanceObject,
        entry: *mut HeapEntry,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"trusted_data".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmInstanceObject::trusted_data_allow_unpublished(
                    instance_object.op_arrow(),
                    IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
                )
                .base
                .base,
            ),
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"module_object".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmInstanceObject::module_object(instance_object.op_arrow()).base.base,
            ),
            offset_of!(WasmInstanceObject, module_object_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"exports".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmInstanceObject::exports_object(instance_object.op_arrow()).base.base,
            ),
            offset_of!(WasmInstanceObject, exports_object_) as i32,
        );
    }

    pub unsafe fn ExtractWasmModuleObjectReferences(
        this: *mut Self,
        module_object: Tagged_WasmModuleObject,
        entry: *mut HeapEntry,
    ) {
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"managed_native_module".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(
                WasmModuleObject::managed_native_module(module_object.op_arrow()).base.base,
            ),
            offset_of!(WasmModuleObject, managed_native_module_) as i32,
        );
        Self::SetInternalReference_i8_ptr(
            this,
            entry,
            c"script".as_ptr(),
            Tagged_Object::new_TaggedImpl_1_usize(WasmModuleObject::script(module_object.op_arrow()).base.base),
            offset_of!(WasmModuleObject, script_) as i32,
        );
    }

    pub unsafe fn GetConstructor(isolate: *mut Isolate, receiver: Tagged_JSReceiver) -> Tagged_JSFunction {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_constructor = JSReceiver::GetConstructor(isolate, direct_handle_JSReceiver(receiver, isolate));
        if maybe_constructor.is_null() {
            return Tagged_JSFunction::new();
        }
        maybe_constructor.ToHandleChecked().op_deref()
    }

    pub unsafe fn GetConstructorName(isolate: *mut Isolate, object: Tagged_JSObject) -> Tagged_String_ {
        let _scope = rt::scoped(HandleScope::new(isolate));
        JSReceiver::GetConstructorName(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(direct_handle_JSObject(object, isolate)),
        )
        .op_deref()
    }

    pub unsafe fn GetEntry(this: *mut Self, obj: Tagged_Object) -> *mut HeapEntry {
        if IsHeapObject(obj) {
            return HeapSnapshotGenerator::FindOrAddEntry(
                (*this).generator_,
                obj.base.ptr() as *mut rt::c_void,
                this as *mut HeapEntriesAllocator,
            );
        }
        HeapSnapshotGenerator::FindOrAddEntry_Tagged_Smi(
            (*this).generator_,
            Cast_Smi_Object_Tagged(obj, SourceLocation::CurrentIfDebug()),
            this as *mut HeapEntriesAllocator,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsReferencesExtractor {
    pub base: RootVisitor,
    pub explorer_: *mut V8HeapExplorer,
    pub visiting_weak_roots_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsReferencesExtractor_vtable {
    pub destroy: unsafe fn(*mut RootsReferencesExtractor),
    pub delete: unsafe fn(*mut RootsReferencesExtractor),
    pub VisitRootPointers: unsafe fn(*mut RootsReferencesExtractor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootsReferencesExtractor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootsReferencesExtractor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootsReferencesExtractor, usize, usize),
    pub Synchronize: unsafe fn(*mut RootsReferencesExtractor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootsReferencesExtractor) -> GarbageCollector,
}

pub static RootsReferencesExtractor_VTABLE: rt::Const<(rt::VTable<RootsReferencesExtractor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootsReferencesExtractor_vtable {
            destroy: RootsReferencesExtractor::dtor,
            delete: |p0| unsafe {
                RootsReferencesExtractor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootsReferencesExtractor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootsReferencesExtractor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootsReferencesExtractor::VisitCompressedRootPointers(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootsReferencesExtractor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl RootsReferencesExtractor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(explorer: *mut V8HeapExplorer) -> Self {
        let mut this = Self { base: RootVisitor::new(), explorer_: explorer, visiting_weak_roots_: false };
        this.base.vptr = &raw const RootsReferencesExtractor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn SetVisitingWeakRoots(this: *mut Self) { (*this).visiting_weak_roots_ = true; }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        if root == root::kBuiltins {
            V8HeapExplorer::TagBuiltinCodeObject(
                (*this).explorer_,
                CheckedCast_Code_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
                description,
            );
        }
        V8HeapExplorer::SetGcSubrootReference(
            (*this).explorer_,
            root,
            description,
            (*this).visiting_weak_roots_,
            object,
        );
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::VisitRootPointer(this, root, description, p);
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*(*this).explorer_).heap_));
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            V8HeapExplorer::SetGcSubrootReference(
                (*this).explorer_,
                root,
                description,
                (*this).visiting_weak_roots_,
                p.base.load(cage_base),
            );
            SlotBase_OffHeapObjectSlot_u32_4::op_inc(&raw mut p.base.base);
        }
    }

    // Keep this synced with
    // MarkCompactCollector::RootMarkingVisitor::VisitRunningCode.
    #[inline]
    pub unsafe fn VisitRunningCode(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        let istream_or_smi_zero: Tagged_Object = istream_or_smi_zero_slot.op_deref();
        if istream_or_smi_zero.base.op_ne_1_usize(Smi::zero().base) {
            let code = CheckedCast_Code_Object_Tagged(code_slot.op_deref(), SourceLocation::CurrentIfDebug());
            Code::IterateDeoptimizationLiterals(code.op_arrow(), this as *mut RootVisitor);
            Self::VisitRootPointer(this, root::kStackRoots, std::ptr::null::<i8>(), istream_or_smi_zero_slot);
        }
        Self::VisitRootPointer(this, root::kStackRoots, std::ptr::null::<i8>(), code_slot);
    }
}

impl V8HeapExplorer {
    pub unsafe fn IterateAndExtractReferences(this: *mut Self, generator: *mut HeapSnapshotGenerator) -> bool {
        (*this).generator_ = generator;
        // Create references to the synthetic roots.
        Self::SetRootGcRootsReference(this);
        for root in 0..root::kNumberOfRoots {
            Self::SetGcRootsReference(this, root);
        }
        // Make sure builtin code objects get their builtin tags
        // first. Otherwise a particular JSFunction object could set
        // its custom name to a generic builtin.
        let mut extractor = RootsReferencesExtractor::new(this);
        ReadOnlyRoots::Iterate(&mut ReadOnlyRoots::new((*this).heap_), &raw mut extractor as *mut RootVisitor);
        Heap::IterateRoots(
            (*this).heap_,
            &raw mut extractor as *mut RootVisitor,
            EnumSet_SkipRoot { bits_: 132 },
            heap_iterate_roots_mode::kMainIsolate,
        );
        RootsReferencesExtractor::SetVisitingWeakRoots(&raw mut extractor);
        Heap::IterateWeakRoots((*this).heap_, &raw mut extractor as *mut RootVisitor, EnumSet_SkipRoot::new());
        GlobalHandles::IterateWeakRoots(
            Isolate::global_handles(Heap::isolate((*this).heap_)),
            &raw mut extractor as *mut RootVisitor,
        );
        let mut interrupted: bool = false;
        let mut iterator = rt::room!(CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(&raw mut iterator, (*this).heap_, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(&raw mut iterator);
        // Heap iteration need not be finished but progress reporting may depend on
        // it being finished.
        let mut obj = CombinedHeapObjectIterator::Next(&raw mut iterator);
        while !obj.is_null() {
            'next: {
                if interrupted {
                    break 'next;
                }
                // There's nothing interesting to see for inaccessible objects anyway.
                if IsInaccessible(obj) {
                    break 'next;
                }
                (*this).max_pointers_ = (HeapObject::Size(obj.op_arrow()) / kTaggedSize) as usize;
                if (*this).max_pointers_ > vector_bool::size(&raw const (*this).visited_fields_) {
                    // Reallocate to right size.
                    vector_bool::resize(&raw mut (*this).visited_fields_, (*this).max_pointers_, false);
                }
                let entry = Self::GetEntry(this, Tagged_Object::new_TaggedImpl_1_usize(obj.base));
                Self::ExtractReferences(this, entry, obj);
                Self::SetInternalReference_i8_ptr(
                    this,
                    entry,
                    c"map".as_ptr(),
                    Tagged_Object::new_TaggedImpl_1_usize(HeapObject::map(obj.op_arrow()).base.base),
                    offset_of!(HeapObject, map_) as i32,
                );
                // Extract unvisited fields as hidden references and restore tags
                // of visited fields.
                let mut refs_extractor = IndexedReferencesExtractor::new(this, obj, entry);
                VisitObject(Heap::isolate((*this).heap_), obj, &raw mut refs_extractor as *mut ObjectVisitor);
                // Extract location for specific object types
                Self::ExtractLocation(this, entry, obj);
                if !HeapSnapshotGenerator::ProgressReport((*this).progress_ as *mut HeapSnapshotGenerator, false) {
                    interrupted = true;
                }
            }
            obj = CombinedHeapObjectIterator::Next(&raw mut iterator);
            HeapSnapshotGenerator::ProgressStep((*this).progress_ as *mut HeapSnapshotGenerator);
        }
        (*this).generator_ = std::ptr::null_mut::<HeapSnapshotGenerator>();
        if interrupted {
            false
        } else {
            HeapSnapshotGenerator::ProgressReport((*this).progress_ as *mut HeapSnapshotGenerator, true)
        }
    }

    pub unsafe fn IsEssentialObject(this: *mut Self, object: Tagged_Object) -> bool {
        if !IsHeapObject(object) {
            return false;
        }
        // Avoid comparing objects in other pointer compression cages to objects
        // inside the main cage as the comparison may only look at the lower 32 bits.
        if TrustedHeapLayout::InCodeSpace(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()))
            || TrustedHeapLayout::InTrustedSpace(Cast_HeapObject_Object_Tagged(
                object,
                SourceLocation::CurrentIfDebug(),
            ))
        {
            return true;
        }
        let isolate = Heap::isolate((*this).heap_);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        !IsInaccessible(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()))
            && !IsAnyHole(object)
            && !IsOddball(object)
            && object.base.op_ne_1_usize(roots.empty_byte_array().base.base.base)
            && object.base.op_ne_1_usize(roots.empty_fixed_array().base.base.base)
            && object.base.op_ne_1_usize(roots.empty_weak_fixed_array().base.base.base)
            && object.base.op_ne_1_usize(roots.empty_descriptor_array().base.base.base)
            && object.base.op_ne_1_usize(roots.fixed_array_map().base.base.base)
            && object.base.op_ne_1_usize(roots.cell_map().base.base.base)
            && object.base.op_ne_1_usize(roots.global_property_cell_map().base.base.base)
            && object.base.op_ne_1_usize(roots.shared_function_info_map().base.base.base)
            && object.base.op_ne_1_usize(roots.free_space_map().base.base.base)
            && object.base.op_ne_1_usize(roots.one_pointer_filler_map().base.base.base)
            && object.base.op_ne_1_usize(roots.two_pointer_filler_map().base.base.base)
    }

    pub unsafe fn IsEssentialHiddenReference(this: *mut Self, parent: Tagged_Object, field_offset: i32) -> bool {
        if IsContext(parent) && field_offset == Context::OffsetOfElementAt(Context::NEXT_CONTEXT_LINK as i32) {
            return false;
        }
        if IsJSFinalizationRegistry(parent) && field_offset as usize == offset_of!(JSFinalizationRegistry, next_dirty_)
        {
            return false;
        }
        true
    }

    pub unsafe fn SetContextReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged_String_,
        child_obj: Tagged_Object,
        field_offset: i32,
    ) {
        let child_entry = Self::GetEntry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kContextVariable,
            StringsStorage::GetName_Tagged_Name((*this).names_, Tagged_Name::new_String_(reference_name)),
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
        Self::MarkVisitedField(this, field_offset);
    }

    pub unsafe fn MarkVisitedField(this: *mut Self, offset: i32) {
        if offset < 0 {
            return;
        }
        let index: i32 = offset / kTaggedSize;
        __bit_reference_vector_bool_1::op_assign(
            &mut vector_bool::op_index(&raw mut (*this).visited_fields_, index as usize),
            true,
        );
    }

    pub unsafe fn SetShortcutReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: Tagged_Object,
    ) {
        let child_entry = Self::GetEntry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kShortcut,
            reference_name,
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn SetElementReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: Tagged_Object,
    ) {
        let child_entry = Self::GetEntry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::SetIndexedReference(
            parent_entry,
            HeapGraphEdge::kElement,
            index,
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn AddIntEdge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdge_Type,
        reference_name: *const i8,
        value: i32,
    ) {
        HeapEntry::SetNamedReference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::FindOrCreateIntEntry((*this).generator_, value),
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn AddBoolEdge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdge_Type,
        reference_name: *const i8,
        value: bool,
    ) {
        HeapEntry::SetNamedReference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::FindOrCreateBoolEntry((*this).generator_, value),
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn AddStringEdge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdge_Type,
        reference_name: *const i8,
        value: *const i8,
    ) {
        HeapEntry::SetNamedReference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::FindOrCreateStringEntry((*this).generator_, value),
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn SetInternalReference_i8_ptr(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: Tagged_Object,
        field_offset: i32,
    ) {
        if !Self::IsEssentialObject(this, child_obj) {
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kInternal,
            reference_name,
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
        Self::MarkVisitedField(this, field_offset);
    }

    pub unsafe fn SetInternalReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: Tagged_Object,
        field_offset: i32,
    ) {
        if !Self::IsEssentialObject(this, child_obj) {
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kInternal,
            StringsStorage::GetName((*this).names_, index),
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
        Self::MarkVisitedField(this, field_offset);
    }

    pub unsafe fn SetHiddenReference(
        this: *mut Self,
        parent_obj: Tagged_HeapObject,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: Tagged_Object,
        field_offset: i32,
    ) {
        if !Self::IsEssentialObject(this, child_obj) {
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        if Self::IsEssentialHiddenReference(this, Tagged_Object::new_TaggedImpl_1_usize(parent_obj.base), field_offset)
        {
            HeapEntry::SetIndexedReference(
                parent_entry,
                HeapGraphEdge::kHidden,
                index,
                child_entry,
                (*this).generator_,
                HeapEntry::kVerify,
            );
        }
    }

    pub unsafe fn SetWeakReference_i8_ptr(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: Tagged_Object,
        field_offset: i32,
        verification: HeapEntry_ReferenceVerification,
    ) {
        if !Self::IsEssentialObject(this, child_obj) {
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kWeak,
            reference_name,
            child_entry,
            (*this).generator_,
            verification,
        );
        Self::MarkVisitedField(this, field_offset);
    }

    pub unsafe fn SetWeakReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: Tagged_Object,
        mut field_offset: optional_i32,
    ) {
        if !Self::IsEssentialObject(this, child_obj) {
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        HeapEntry::SetNamedReference(
            parent_entry,
            HeapGraphEdge::kWeak,
            StringsStorage::GetFormatted((*this).names_, c"%d".as_ptr(), rt::va!(index)),
            child_entry,
            (*this).generator_,
            HeapEntry::kVerify,
        );
        if field_offset.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            Self::MarkVisitedField(this, *optional_i32::__Cr_op_deref_ddeea(&raw mut field_offset));
        }
    }

    pub unsafe fn SetDataOrAccessorPropertyReference(
        this: *mut Self,
        kind: PropertyKind,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged_Name,
        child_obj: Tagged_Object,
        name_format_string: *const i8,
        field_offset: i32,
    ) {
        if kind == property_kind::kAccessor {
            Self::ExtractAccessorPairProperty(this, parent_entry, reference_name, child_obj, field_offset);
        } else {
            Self::SetPropertyReference(this, parent_entry, reference_name, child_obj, name_format_string, field_offset);
        }
    }

    pub unsafe fn SetPropertyReference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged_Name,
        child_obj: Tagged_Object,
        name_format_string: *const i8,
        field_offset: i32,
    ) {
        let child_entry = Self::GetEntry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        let type_: HeapGraphEdge_Type = if IsSymbol_Tagged_HeapObject(reference_name.base)
            || String_::length(Cast_String__Name_Tagged(reference_name, SourceLocation::CurrentIfDebug()).op_arrow())
                > 0
        {
            HeapGraphEdge::kProperty
        } else {
            HeapGraphEdge::kInternal
        };
        let name: *const i8 = if !name_format_string.is_null() && IsString_Tagged_HeapObject(reference_name.base) {
            StringsStorage::GetFormatted(
                (*this).names_,
                name_format_string,
                rt::va!(
                    rt::scoped(String_::ToCString(
                        Cast_String__Name_Tagged(reference_name, SourceLocation::CurrentIfDebug()).op_arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            )
        } else {
            StringsStorage::GetName_Tagged_Name((*this).names_, reference_name)
        };
        HeapEntry::SetNamedReference(parent_entry, type_, name, child_entry, (*this).generator_, HeapEntry::kVerify);
        Self::MarkVisitedField(this, field_offset);
    }

    pub unsafe fn SetRootGcRootsReference(this: *mut Self) {
        HeapEntry::SetIndexedAutoIndexReference(
            HeapSnapshot::root((*this).snapshot_),
            HeapGraphEdge::kElement,
            HeapSnapshot::gc_roots((*this).snapshot_),
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn SetGcRootsReference(this: *mut Self, root: Root) {
        HeapEntry::SetIndexedAutoIndexReference(
            HeapSnapshot::gc_roots((*this).snapshot_),
            HeapGraphEdge::kElement,
            HeapSnapshot::gc_subroot((*this).snapshot_, root),
            (*this).generator_,
            HeapEntry::kVerify,
        );
    }

    pub unsafe fn SetGcSubrootReference(
        this: *mut Self,
        root: Root,
        description: *const i8,
        is_weak: bool,
        child_obj: Tagged_Object,
    ) {
        if IsSmi_Tagged_Object(child_obj) {
            // TODO(arenevier): if we handle smis here, the snapshot gets 2 to 3 times
            // slower on large heaps. According to perf, The bulk of the extra works
            // happens in TemplateHashMapImpl::Probe method, when tyring to get
            // names->GetFormatted("%d / %s", index, description)
            return;
        }
        let child_entry = Self::GetEntry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        let child_heap_obj = Cast_HeapObject_Object_Tagged(child_obj, SourceLocation::CurrentIfDebug());
        let name = Self::GetStrongGcSubrootName(this, child_heap_obj);
        let edge_type: HeapGraphEdge_Type = if is_weak { HeapGraphEdge::kWeak } else { HeapGraphEdge::kInternal };
        if !name.is_null() {
            HeapEntry::SetNamedReference(
                HeapSnapshot::gc_subroot((*this).snapshot_, root),
                edge_type,
                name,
                child_entry,
                (*this).generator_,
                HeapEntry::kVerify,
            );
        } else {
            HeapEntry::SetNamedAutoIndexReference(
                HeapSnapshot::gc_subroot((*this).snapshot_, root),
                edge_type,
                description,
                child_entry,
                (*this).names_,
                (*this).generator_,
                HeapEntry::kVerify,
            );
        }
    }

    pub unsafe fn GetStrongGcSubrootName(this: *mut Self, object: Tagged_HeapObject) -> *const i8 {
        if unordered_map_bb03::empty(&raw const (*this).strong_gc_subroot_names_) {
            let isolate = Isolate::FromHeap((*this).heap_);
            let mut root_index: RootIndex = root_index::kFirstStrongOrReadOnlyRoot;
            while root_index <= root_index::kLastStrongOrReadOnlyRoot {
                let mut name = RootsTable::name(root_index);
                let root = Isolate::root(isolate, root_index);
                rt::check!(!IsSmi_Tagged_Object(root), V8_Fatal, c"!IsSmi(root)");
                unordered_map_bb03::emplace_Tagged_HeapObject_i8_ptr_ref(
                    &raw mut (*this).strong_gc_subroot_names_,
                    &mut Cast_HeapObject_Object_Tagged(root, SourceLocation::CurrentIfDebug()),
                    &raw mut name,
                );
                op_inc(&raw mut root_index);
            }
            rt::check!(
                !unordered_map_bb03::empty(&raw const (*this).strong_gc_subroot_names_),
                V8_Fatal,
                c"!strong_gc_subroot_names_.empty()"
            );
        }
        let it = unordered_map_bb03::find(&raw mut (*this).strong_gc_subroot_names_, &raw const object);
        if !op_eq___hash_map_iterator_2b09_ref(it, unordered_map_bb03::end(&raw mut (*this).strong_gc_subroot_names_)) {
            (*it.op_arrow()).second
        } else {
            std::ptr::null::<i8>()
        }
    }

    pub unsafe fn TagObject(
        this: *mut Self,
        obj: Tagged_Object,
        tag: *const i8,
        mut type_: __Cr_optional_Type_c62f1,
        overwrite_existing_name: bool,
    ) {
        if Self::IsEssentialObject(this, obj) {
            let entry = Self::GetEntry(this, obj);
            if overwrite_existing_name || *HeapEntry::name(entry).add(0) == 0 {
                HeapEntry::set_name(entry, tag);
            }
            if type_.base.base.base.base.base.has_value() {
                HeapEntry::set_type(entry, *__Cr_optional_Type_c62f1::op_deref(&raw mut type_));
            }
        }
    }

    pub unsafe fn RecursivelyTagConstantPool(
        this: *mut Self,
        obj: Tagged_Object,
        tag: *const i8,
        type_: HeapEntry_Type,
        mut recursion_limit: i32,
    ) {
        recursion_limit = recursion_limit.wrapping_sub(1);
        if IsFixedArrayExact(obj) {
            let arr = Cast_FixedArray_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(arr.base.base),
                tag,
                __Cr_optional_Type_c62f1::new_Type_ref_0(type_),
                false,
            );
            if recursion_limit <= 0 {
                return;
            }
            let arr_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*arr.op_arrow()).base.base,
            ));
            for i in 0..arr_len {
                Self::RecursivelyTagConstantPool(
                    this,
                    TaggedArrayBase_FixedArray_Object::get(
                        arr.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    tag,
                    type_,
                    recursion_limit,
                );
            }
        } else if Is_TrustedFixedArray_Object(obj) {
            let arr = TrustedCast_TrustedFixedArray_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            Self::TagObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(arr.base.base),
                tag,
                __Cr_optional_Type_c62f1::new_Type_ref_0(type_),
                true,
            );
            if recursion_limit <= 0 {
                return;
            }
            let arr_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*arr.op_arrow()).base.base,
            ));
            for i in 0..arr_len {
                Self::RecursivelyTagConstantPool(
                    this,
                    TaggedArrayBase_bb52::get(arr.op_arrow() as *const TaggedArrayBase_bb52, i),
                    tag,
                    type_,
                    recursion_limit,
                );
            }
        } else if IsNameDictionary(obj) || IsNumberDictionary(obj) {
            Self::TagObject(this, obj, tag, __Cr_optional_Type_c62f1::new_Type_ref_0(type_), false);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumerator {
    pub base: RootVisitor,
    pub isolate_: *mut Isolate,
    pub handler_: __Cr_function_fn_15083,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumerator_vtable {
    pub destroy: unsafe fn(*mut NativeContextEnumerator),
    pub delete: unsafe fn(*mut NativeContextEnumerator),
    pub VisitRootPointers: unsafe fn(*mut NativeContextEnumerator, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut NativeContextEnumerator, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut NativeContextEnumerator, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut NativeContextEnumerator, usize, usize),
    pub Synchronize: unsafe fn(*mut NativeContextEnumerator, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const NativeContextEnumerator) -> GarbageCollector,
}

impl rt::Destroy for NativeContextEnumerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeContextEnumerator) { NativeContextEnumerator::dtor(this) }
}

pub static NativeContextEnumerator_VTABLE: rt::Const<(rt::VTable<NativeContextEnumerator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NativeContextEnumerator_vtable {
            destroy: NativeContextEnumerator::dtor,
            delete: |p0| unsafe {
                NativeContextEnumerator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                NativeContextEnumerator::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                NativeContextEnumerator::VisitCompressedRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl NativeContextEnumerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const NativeContextEnumerator_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_15083::dtor(&raw mut (*this).handler_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, handler: *mut __Cr_function_fn_15083) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), isolate_: isolate, handler_: __Cr_function_fn_15083::new(handler) };
        this.base.vptr = &raw const NativeContextEnumerator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::VisitRootPointersImpl_FullObjectSlot(this, root, description, start, end);
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        Self::VisitRootPointersImpl_OffHeapObjectSlot(this, root, description, start, end);
    }

    #[inline]
    pub unsafe fn VisitRootPointersImpl_FullObjectSlot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            'next: {
                let o: Tagged_Object = p.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
                if !IsNativeContext(o) {
                    break 'next;
                }
                __Cr_function_fn_15083::call(
                    &raw const (*this).handler_,
                    handle_NativeContext(
                        Cast_NativeContext_Object_Tagged(o, SourceLocation::CurrentIfDebug()),
                        (*this).isolate_,
                    ),
                );
            }
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitRootPointersImpl_OffHeapObjectSlot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            'next: {
                let o: Tagged_Object = p.base.load(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
                if !IsNativeContext(o) {
                    break 'next;
                }
                __Cr_function_fn_15083::call(
                    &raw const (*this).handler_,
                    handle_NativeContext(
                        Cast_NativeContext_Object_Tagged(o, SourceLocation::CurrentIfDebug()),
                        (*this).isolate_,
                    ),
                );
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_inc(&raw mut p.base.base);
        }
    }
}

impl V8HeapExplorer {
    pub unsafe fn CollectTemporaryNativeContextTags(
        ret: *mut vector_pair_Global_Context_const_i8_ptr,
        this: *mut Self,
    ) {
        if (*this).native_context_name_resolver_.is_null() {
            *ret = vector_pair_Global_Context_const_i8_ptr::new();
            return;
        }
        let isolate = Heap::isolate((*this).heap_);
        *ret = vector_pair_Global_Context_const_i8_ptr::new();
        let _native_context_tags = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut enumerator: NativeContextEnumerator = {
            rt::large_temp!(t_1, __Cr_function_fn_15083);
            __Cr_function_fn_15083::ctor_Lambda_void(
                t_1.p(),
                V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda {
                    this_: this,
                    isolate,
                    native_context_tags: ret,
                },
            );
            NativeContextEnumerator::new(isolate, t_1.live())
        };
        let _enumerator = rt::guard(&raw mut enumerator);
        GlobalHandles::IterateAllRoots(Isolate::global_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        TracedHandles::Iterate(Isolate::traced_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        _native_context_tags.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda {
    pub this_: *mut V8HeapExplorer,
    pub isolate: *mut Isolate,
    pub native_context_tags: *mut vector_pair_Global_Context_const_i8_ptr,
}

impl V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: DirectHandle_NativeContext) {
        let context = Utils::ToLocal_DirectHandle_NativeContext(native_context);
        let mut tag: *const i8 =
            ((**((*(*this).this_).native_context_name_resolver_
                as *const *const HeapProfiler_ContextNameResolver_vtable))
                .GetName)((*(*this).this_).native_context_name_resolver_, rt::same_bytes(context));
        vector_pair_Global_Context_const_i8_ptr::emplace_back_Global_Context_i8_ptr_ref(
            (*this).native_context_tags,
            &mut rt::scoped(Global_Context::new_Context(
                (*this).isolate as *mut crate::include::v8_isolate::Isolate,
                context,
            ))
            .0,
            &raw mut tag,
        );
        PersistentBase_Context::SetWeak(
            &raw mut (*vector_pair_Global_Context_const_i8_ptr::back((*this).native_context_tags)).first.base,
        );
    }
}

impl V8HeapExplorer {
    pub unsafe fn MakeNativeContextTagMap(
        this: *mut Self,
        native_context_tags: *mut vector_pair_Global_Context_const_i8_ptr,
    ) {
        let _scope = rt::scoped(HandleScope::new(Heap::isolate((*this).heap_)));
        for pair in rt::each(
            vector_pair_Global_Context_const_i8_ptr::begin(native_context_tags).__i_,
            vector_pair_Global_Context_const_i8_ptr::end(native_context_tags).__i_,
        ) {
            if !(*pair).first.base.base.IsEmpty() {
                // Temporary local.
                let native_context = Cast_NativeContext_Object_Handle(
                    Utils::OpenPersistent_Context(&raw const (*pair).first.base),
                    SourceLocation::CurrentIfDebug(),
                );
                unordered_map_31e9::emplace_4f47(
                    &raw mut (*this).native_context_tag_map_,
                    &mut Cast_HeapObject_NativeContext_Tagged(
                        native_context.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    &mut V8HeapExplorer_NativeContextTagInfo { tag: (*pair).second, postfix: rt::EMPTY.as_ptr() },
                );
                let mut cache =
                    Context::fast_template_instantiations_cache(native_context.op_arrow().op_arrow() as *const Context);
                let mut cache_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*cache.op_arrow()).base.base,
                ));
                for i in 0..cache_len {
                    let element = TaggedArrayBase_FixedArray_Object::get(
                        cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    );
                    if IsHeapObject(element) && !IsAnyHole(element) {
                        let mut heap_object = Cast_HeapObject_Object_Tagged(element, SourceLocation::CurrentIfDebug());
                        unordered_map_31e9::emplace_627d(
                            &raw mut (*this).native_context_tag_map_,
                            &raw mut heap_object,
                            &mut V8HeapExplorer_NativeContextTagInfo {
                                tag: (*pair).second,
                                postfix: c"internal cache".as_ptr(),
                            },
                        );
                        unordered_map_31e9::emplace_9fa3(
                            &raw mut (*this).native_context_tag_map_,
                            &mut Map::prototype(HeapObject::map(heap_object.op_arrow()).op_arrow()),
                            &mut V8HeapExplorer_NativeContextTagInfo {
                                tag: (*pair).second,
                                postfix: c"prototype".as_ptr(),
                            },
                        );
                    }
                }
                Tagged_FixedArray::op_assign_EphemeronHashTable(
                    &raw mut cache,
                    Context::slow_template_instantiations_cache(native_context.op_arrow().op_arrow() as *const Context),
                );
                cache_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*cache.op_arrow()).base.base,
                ));
                for i in 0..cache_len {
                    let element = TaggedArrayBase_FixedArray_Object::get(
                        cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    );
                    if IsHeapObject(element) && !IsAnyHole(element) {
                        let mut heap_object = Cast_HeapObject_Object_Tagged(element, SourceLocation::CurrentIfDebug());
                        unordered_map_31e9::emplace_627d(
                            &raw mut (*this).native_context_tag_map_,
                            &raw mut heap_object,
                            &mut V8HeapExplorer_NativeContextTagInfo {
                                tag: (*pair).second,
                                postfix: c"internal cache".as_ptr(),
                            },
                        );
                        unordered_map_31e9::emplace_9fa3(
                            &raw mut (*this).native_context_tag_map_,
                            &mut Map::prototype(HeapObject::map(heap_object.op_arrow()).op_arrow()),
                            &mut V8HeapExplorer_NativeContextTagInfo {
                                tag: (*pair).second,
                                postfix: c"prototype".as_ptr(),
                            },
                        );
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl_vtable {
    pub V8Node: unsafe fn(*mut EmbedderGraphImpl, *const Local_Value) -> *mut EmbedderGraph_Node,
    pub V8Node_2: unsafe fn(*mut EmbedderGraphImpl, *const Local_Data) -> *mut EmbedderGraph_Node,
    pub AddNode: unsafe fn(*mut EmbedderGraphImpl, usize) -> *mut EmbedderGraph_Node,
    pub AddEdge: unsafe fn(*mut EmbedderGraphImpl, *mut EmbedderGraph_Node, *mut EmbedderGraph_Node, *const i8),
    pub AddWeakEdge: unsafe fn(*mut EmbedderGraphImpl, *mut EmbedderGraph_Node, *mut EmbedderGraph_Node, *const i8),
    pub AddNativeSize: unsafe fn(*mut EmbedderGraphImpl, usize),
    pub destroy: unsafe fn(*mut EmbedderGraphImpl),
    pub delete: unsafe fn(*mut EmbedderGraphImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl {
    pub base: EmbedderGraph,
    pub nodes_: vector_unique_ptr_Node,
    pub edges_: __Cr_vector_Edge_16433,
    pub native_size_: usize,
}

impl rt::Destroy for EmbedderGraphImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderGraphImpl) { EmbedderGraphImpl::dtor(this) }
}

pub static EmbedderGraphImpl_VTABLE: rt::Const<(rt::VTable<EmbedderGraphImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphImpl_vtable {
            V8Node: EmbedderGraphImpl::V8Node_Local_Value_ref,
            V8Node_2: EmbedderGraphImpl::V8Node,
            AddNode: |p0, p1| unsafe { EmbedderGraphImpl::AddNode(p0, rt::same_bytes(p1)) },
            AddEdge: EmbedderGraphImpl::AddEdge,
            AddWeakEdge: EmbedderGraphImpl::AddWeakEdge,
            AddNativeSize: EmbedderGraphImpl::AddNativeSize,
            destroy: EmbedderGraphImpl::dtor,
            delete: |p0| unsafe {
                EmbedderGraphImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: EmbedderGraph::new(),
            nodes_: vector_unique_ptr_Node::new(),
            edges_: __Cr_vector_Edge_16433::new(),
            native_size_: 0,
        };
        this.base.vptr = &raw const EmbedderGraphImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const EmbedderGraphImpl_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_Edge_16433::dtor(&raw mut (*this).edges_);
        vector_unique_ptr_Node::dtor(&raw mut (*this).nodes_);
        EmbedderGraph::dtor(this as *mut EmbedderGraph);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl_Edge {
    pub from: *mut EmbedderGraph_Node,
    pub to: *mut EmbedderGraph_Node,
    pub name: *const i8,
    pub is_weak: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl_V8NodeImpl {
    pub base: EmbedderGraph_Node,
    pub object_: Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl_V8NodeImpl_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl),
    pub delete: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl),
    pub Name: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraphImpl_V8NodeImpl) -> *const rt::c_void,
}

pub static EmbedderGraphImpl_V8NodeImpl_VTABLE: rt::Const<(rt::VTable<EmbedderGraphImpl_V8NodeImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphImpl_V8NodeImpl_vtable {
            destroy: EmbedderGraphImpl_V8NodeImpl::dtor,
            delete: |p0| unsafe {
                EmbedderGraphImpl_V8NodeImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Name: EmbedderGraphImpl_V8NodeImpl::Name,
            SizeInBytes: EmbedderGraphImpl_V8NodeImpl::SizeInBytes,
            WrapperNode: |p0| unsafe { EmbedderGraph_Node::WrapperNode(p0 as *mut EmbedderGraph_Node) },
            IsRootNode: |p0| unsafe { EmbedderGraph_Node::IsRootNode(p0 as *mut EmbedderGraph_Node) },
            IsEmbedderNode: EmbedderGraphImpl_V8NodeImpl::IsEmbedderNode,
            NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
            GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
            GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
            GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
        },
    },));

impl EmbedderGraphImpl_V8NodeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraph_Node::dtor(this as *mut EmbedderGraph_Node); }

    #[inline]
    pub unsafe fn new(object: Tagged_Object) -> Self {
        let mut this = Self { base: EmbedderGraph_Node::new(), object_: object };
        this.base.vptr = &raw const EmbedderGraphImpl_V8NodeImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetObject(this: *mut Self) -> Tagged_Object { (*this).object_ }

    // Node overrides.
    #[inline]
    pub unsafe fn IsEmbedderNode(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn Name(this: *mut Self) -> *const i8 { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn SizeInBytes(this: *mut Self) -> usize { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn V8Node_Local_Value_ref(this: *mut Self, value: *const Local_Value) -> *mut EmbedderGraph_Node {
        let data = Local_Data::new_Value(*value);
        Self::V8Node(this, &raw const data)
    }

    #[inline]
    pub unsafe fn V8Node(this: *mut Self, data: *const Local_Data) -> *mut EmbedderGraph_Node {
        let object = Utils::OpenDirectHandle_Data_ptr(Local_Data::op_deref(data), false);
        Self::AddNode(
            this,
            unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
                rt::operator_new(size_of::<EmbedderGraphImpl_V8NodeImpl>()) as *mut EmbedderGraphImpl_V8NodeImpl,
                EmbedderGraphImpl_V8NodeImpl::new(object.op_deref()),
            ) as *mut EmbedderGraph_Node),
        )
    }

    #[inline]
    pub unsafe fn AddNode(this: *mut Self, mut node: unique_ptr_Node) -> *mut EmbedderGraph_Node {
        let _node = rt::guard(&raw mut node);
        let result: *mut EmbedderGraph_Node = node.get();
        vector_unique_ptr_Node::push_back(&raw mut (*this).nodes_, &raw mut node);
        result
    }

    #[inline]
    pub unsafe fn AddEdge(
        this: *mut Self,
        from: *mut EmbedderGraph_Node,
        to: *mut EmbedderGraph_Node,
        name: *const i8,
    ) {
        __Cr_vector_Edge_16433::push_back(
            &raw mut (*this).edges_,
            &mut EmbedderGraphImpl_Edge { from, to, name, is_weak: false },
        );
    }

    #[inline]
    pub unsafe fn AddWeakEdge(
        this: *mut Self,
        from: *mut EmbedderGraph_Node,
        to: *mut EmbedderGraph_Node,
        name: *const i8,
    ) {
        __Cr_vector_Edge_16433::push_back(
            &raw mut (*this).edges_,
            &mut EmbedderGraphImpl_Edge { from, to, name, is_weak: true },
        );
    }

    #[inline]
    pub unsafe fn AddNativeSize(this: *mut Self, size: usize) {
        (*this).native_size_ = (*this).native_size_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn native_size(this: *const Self) -> usize { (*this).native_size_ }

    #[inline]
    pub unsafe fn nodes(this: *mut Self) -> *const vector_unique_ptr_Node { &raw const (*this).nodes_ }

    #[inline]
    pub unsafe fn edges(this: *mut Self) -> *const __Cr_vector_Edge_16433 { &raw const (*this).edges_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphEntriesAllocator {
    pub base: HeapEntriesAllocator,
    pub snapshot_: *mut HeapSnapshot,
    pub names_: *mut StringsStorage,
    pub heap_object_map_: *mut HeapObjectsMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphEntriesAllocator_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphEntriesAllocator),
    pub delete: unsafe fn(*mut EmbedderGraphEntriesAllocator),
    pub AllocateEntry: unsafe fn(*mut EmbedderGraphEntriesAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub AllocateEntry_2: unsafe fn(*mut EmbedderGraphEntriesAllocator, usize) -> *mut HeapEntry,
}

pub static EmbedderGraphEntriesAllocator_VTABLE: rt::Const<(rt::VTable<EmbedderGraphEntriesAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphEntriesAllocator_vtable {
            destroy: EmbedderGraphEntriesAllocator::dtor,
            delete: |p0| unsafe {
                EmbedderGraphEntriesAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocateEntry: EmbedderGraphEntriesAllocator::AllocateEntry,
            AllocateEntry_2: |p0, p1| unsafe {
                EmbedderGraphEntriesAllocator::AllocateEntry_Tagged_Smi(p0, rt::same_bytes(p1))
            },
        },
    },));

impl EmbedderGraphEntriesAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapEntriesAllocator::dtor(this as *mut HeapEntriesAllocator); }

    #[inline]
    pub unsafe fn new(snapshot: *mut HeapSnapshot) -> Self {
        let mut this = Self {
            base: HeapEntriesAllocator::new(),
            snapshot_: snapshot,
            names_: std::ptr::null_mut::<StringsStorage>(),
            heap_object_map_: std::ptr::null_mut::<HeapObjectsMap>(),
        };
        this.base.vptr = &raw const EmbedderGraphEntriesAllocator_VTABLE.0.0.slots as *const rt::Table;
        this.names_ = HeapProfiler::names(HeapSnapshot::profiler(this.snapshot_));
        this.heap_object_map_ = HeapProfiler::heap_object_map(HeapSnapshot::profiler(this.snapshot_));
        this
    }
}

pub unsafe fn EmbedderGraphNodeName(names: *mut StringsStorage, node: *mut EmbedderGraph_Node) -> *const i8 {
    let prefix: *const i8 = ((**(node as *const *const EmbedderGraph_Node_vtable)).NamePrefix)(node);
    if !prefix.is_null() {
        StringsStorage::GetFormatted(
            names,
            c"%s %s".as_ptr(),
            rt::va!(prefix, ((**(node as *const *const EmbedderGraph_Node_vtable)).Name)(node)),
        )
    } else {
        StringsStorage::GetCopy(names, ((**(node as *const *const EmbedderGraph_Node_vtable)).Name)(node))
    }
}

pub unsafe fn EmbedderGraphNodeType(node: *mut EmbedderGraph_Node) -> HeapEntry_Type {
    if ((**(node as *const *const EmbedderGraph_Node_vtable)).IsRootNode)(node) {
        HeapEntry::kSynthetic
    } else {
        HeapEntry::kNative
    }
}

impl HeapSnapshotGenerator {
    // static
    // Merges the names of an embedder node and its wrapper node.
    // If the wrapper node name contains a tag suffix (part after '/') then the
    // result is the embedder node name concatenated with the tag suffix.
    // Otherwise, the result is the embedder node name.
    pub unsafe fn MergeNames(
        names: *mut StringsStorage,
        embedder_name: *const i8,
        wrapper_name: *const i8,
    ) -> *const i8 {
        let suffix = strchr_i8_ptr_i32_83a14(wrapper_name, b'/' as i32);
        if !suffix.is_null() {
            StringsStorage::GetFormatted(names, c"%s %s".as_ptr(), rt::va!(embedder_name, suffix))
        } else {
            embedder_name
        }
    }

    pub unsafe fn CreateEphemeronEdges(
        this: *mut Self,
        table_entry: *mut HeapEntry,
        key_entry: *mut HeapEntry,
        value_entry: *mut HeapEntry,
    ) {
        let edge_name = StringsStorage::GetFormatted(
            (*this).names_,
            c"part of key (%s @%u) -> value (%s @%u) pair in WeakMap (table @%u)".as_ptr(),
            rt::va!(
                HeapEntry::name(key_entry),
                HeapEntry::id(key_entry),
                HeapEntry::name(value_entry),
                HeapEntry::id(value_entry),
                HeapEntry::id(table_entry)
            ),
        );
        HeapEntry::SetNamedAutoIndexReference(
            key_entry,
            HeapGraphEdge::kInternal,
            edge_name,
            value_entry,
            (*this).names_,
            this,
            HeapEntry::kEphemeron,
        );
        HeapEntry::SetNamedAutoIndexReference(
            table_entry,
            HeapGraphEdge::kInternal,
            edge_name,
            value_entry,
            (*this).names_,
            this,
            HeapEntry::kEphemeron,
        );
    }
}

impl EmbedderGraphEntriesAllocator {
    pub unsafe fn AllocateEntry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        let node = ptr as *mut EmbedderGraph_Node;
        let size: usize = ((**(node as *const *const EmbedderGraph_Node_vtable)).SizeInBytes)(node);
        let mut lookup_address = ((**(node as *const *const EmbedderGraph_Node_vtable)).GetNativeObject)(node) as usize;
        let mut accessed: HeapObjectsMap_MarkEntryAccessed = heap_objects_map_mark_entry_accessed::kYes;
        let mut is_native_object: HeapObjectsMap_IsNativeObject = heap_objects_map_is_native_object::kNo;
        if lookup_address == 0 {
            // If there is not a native object associated with this embedder object,
            // then request the address of the embedder object.
            lookup_address = EmbedderGraph_Node::GetAddress(node) as usize;
            is_native_object = heap_objects_map_is_native_object::kYes;
        }
        if lookup_address == 0 {
            // If the Node implementation did not provide either a native address or an
            // embedder address, then use the address of the Node itself for the lookup.
            // In this case, we'll set the "accessed" flag on the newly created
            // HeapEntry to false, to indicate that this entry should not persist for
            // future snapshots.
            lookup_address = node as usize;
            accessed = heap_objects_map_mark_entry_accessed::kNo;
        }
        let id =
            HeapObjectsMap::FindOrAddEntry((*this).heap_object_map_, lookup_address, 0, accessed, is_native_object);
        let mut name = EmbedderGraphNodeName((*this).names_, node);
        if strcmp(name, c"Window".as_ptr()) == 0 {
            // The name "Window" is confusing in the heap snapshot, as many JS objects
            // also have this name. To clearly mark the oilpan object, we append "
            // (cppgc)" to the name.
            // Note that the string "Window" that arrives here originates from generated
            // bindings code, so even though it is not nice to change the name here,
            // changing the name somewhere else is more complex.
            name = c"Window (cppgc)".as_ptr();
        }
        let heap_entry =
            HeapSnapshot::AddEntry((*this).snapshot_, EmbedderGraphNodeType(node), name, id, size as i32 as usize, 0);
        HeapEntry::set_detachedness(heap_entry, EmbedderGraph_Node::GetDetachedness(node));
        heap_entry
    }

    pub unsafe fn AllocateEntry_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut HeapEntry {
        std::ptr::null_mut::<HeapEntry>()
    }
}

impl NativeObjectsExplorer {
    pub unsafe fn ctor(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        progress: *mut SnapshottingProgressReportingInterface,
    ) {
        (*this).isolate_ =
            Isolate::FromHeap(HeapObjectsMap::heap(HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot))));
        (*this).snapshot_ = snapshot;
        (*this).names_ = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot_));
        (*this).heap_object_map_ = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot_));
        (*this).embedder_graph_entries_allocator_ = unique_ptr_HeapEntriesAllocator::new_5050(rt::new_at(
            rt::operator_new(size_of::<EmbedderGraphEntriesAllocator>()) as *mut EmbedderGraphEntriesAllocator,
            EmbedderGraphEntriesAllocator::new(snapshot),
        )
            as *mut HeapEntriesAllocator);
        (*this).generator_ = std::ptr::null_mut::<HeapSnapshotGenerator>();
    }

    pub unsafe fn MergeNodeIntoEntry(
        this: *mut Self,
        entry: *mut HeapEntry,
        original_node: *mut EmbedderGraph_Node,
        wrapper_node: *mut EmbedderGraph_Node,
    ) {
        // The wrapper node may be an embedder node (for testing purposes) or a V8
        // node (production code).
        if !((**(wrapper_node as *const *const EmbedderGraph_Node_vtable)).IsEmbedderNode)(wrapper_node) {
            // For V8 nodes only we can add a lookup.
            let v8_node = wrapper_node as *mut EmbedderGraphImpl_V8NodeImpl;
            let object = EmbedderGraphImpl_V8NodeImpl::GetObject(v8_node);
            if !((**(original_node as *const *const EmbedderGraph_Node_vtable)).GetNativeObject)(original_node)
                .is_null()
            {
                let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
                HeapObjectsMap::AddMergedNativeEntry(
                    (*this).heap_object_map_,
                    ((**(original_node as *const *const EmbedderGraph_Node_vtable)).GetNativeObject)(original_node),
                    heap_object.address(),
                );
            }
        }
        HeapEntry::set_detachedness(entry, EmbedderGraph_Node::GetDetachedness(original_node));
        HeapEntry::set_name(
            entry,
            HeapSnapshotGenerator::MergeNames(
                (*this).names_,
                EmbedderGraphNodeName((*this).names_, original_node),
                HeapEntry::name(entry),
            ),
        );
        HeapEntry::set_type(entry, EmbedderGraphNodeType(original_node));
        HeapEntry::add_self_size(
            entry,
            ((**(original_node as *const *const EmbedderGraph_Node_vtable)).SizeInBytes)(original_node),
        );
    }

    pub unsafe fn EntryForEmbedderGraphNode(this: *mut Self, mut node: *mut EmbedderGraph_Node) -> *mut HeapEntry {
        // Return the entry for the wrapper node if present.
        if !((**(node as *const *const EmbedderGraph_Node_vtable)).WrapperNode)(node).is_null() {
            node = ((**(node as *const *const EmbedderGraph_Node_vtable)).WrapperNode)(node);
        }
        // Node is EmbedderNode.
        if ((**(node as *const *const EmbedderGraph_Node_vtable)).IsEmbedderNode)(node) {
            return HeapSnapshotGenerator::FindOrAddEntry(
                (*this).generator_,
                node as *mut rt::c_void,
                (*this).embedder_graph_entries_allocator_.get(),
            );
        }
        // Node is V8NodeImpl.
        let object = EmbedderGraphImpl_V8NodeImpl::GetObject(node as *mut EmbedderGraphImpl_V8NodeImpl);
        if IsSmi_Tagged_Object(object) {
            return std::ptr::null_mut::<HeapEntry>();
        }
        let entry = HeapSnapshotGenerator::FindEntry(
            (*this).generator_,
            Cast_Object_Object_Tagged(object, SourceLocation::CurrentIfDebug()).base.ptr() as *mut rt::c_void,
        );
        entry
    }

    pub unsafe fn IterateAndExtractReferences(this: *mut Self, generator: *mut HeapSnapshotGenerator) -> bool {
        (*this).generator_ = generator;
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // Native objects can be replaced while their JS wrapper survives.
        // Rebuild these associations each snapshot instead of retaining
        // stale native addresses for live wrapper entries.
        HeapObjectsMap::ClearMergedNativeEntries((*this).heap_object_map_);
        {
            rt::temp!(t_1, flat_hash_set_3723);
            CppGraphBuilder::Run(CppHeap::From(Heap::cpp_heap(Isolate::heap((*this).isolate_))), (*this).generator_, {
                HeapSnapshotGenerator::TakeCppHeapWrappers(t_1.p(), (*this).generator_);
                t_1.live()
            });
        }
        if (*v8_flags.p()).heap_profiler_use_embedder_graph.to_bool()
            && HeapProfiler::HasBuildEmbedderGraphCallback(HeapSnapshot::profiler((*this).snapshot_))
        {
            let mut graph = EmbedderGraphImpl::new();
            let _graph = rt::guard(&raw mut graph);
            HeapProfiler::BuildEmbedderGraph(
                HeapSnapshot::profiler((*this).snapshot_),
                (*this).isolate_,
                &raw mut graph as *mut EmbedderGraph,
            );
            let range_1: *const vector_unique_ptr_Node = EmbedderGraphImpl::nodes(&raw mut graph);
            for node in
                rt::each(vector_unique_ptr_Node::begin(range_1).__i_, vector_unique_ptr_Node::end_const(range_1).__i_)
            {
                // Only add embedder nodes as V8 nodes have been added already by the
                // V8HeapExplorer.
                let this_2 = (*node).op_arrow();
                if !((**(this_2 as *const *const EmbedderGraph_Node_vtable)).IsEmbedderNode)(this_2) {
                    continue;
                }
                let entry = Self::EntryForEmbedderGraphNode(this, (*node).get());
                if !entry.is_null() {
                    let this_3 = (*node).op_arrow();
                    if ((**(this_3 as *const *const EmbedderGraph_Node_vtable)).IsRootNode)(this_3) {
                        HeapEntry::SetIndexedAutoIndexReference(
                            HeapSnapshot::gc_roots((*this).snapshot_),
                            HeapGraphEdge::kElement,
                            entry,
                            (*this).generator_,
                            HeapEntry::kOffHeapPointer,
                        );
                    }
                    let this_4 = (*node).op_arrow();
                    if !((**(this_4 as *const *const EmbedderGraph_Node_vtable)).WrapperNode)(this_4).is_null() {
                        Self::MergeNodeIntoEntry(this, entry, (*node).get(), {
                            let this_5 = (*node).op_arrow();
                            ((**(this_5 as *const *const EmbedderGraph_Node_vtable)).WrapperNode)(this_5)
                        });
                    }
                }
            }
            // Fill edges of the graph.
            let range_2: *const __Cr_vector_Edge_16433 = EmbedderGraphImpl::edges(&raw mut graph);
            for edge in
                rt::each(__Cr_vector_Edge_16433::begin(range_2).__i_, __Cr_vector_Edge_16433::end_const(range_2).__i_)
            {
                // |from| and |to| can be nullptr if the corresponding node is a V8 node
                // pointing to a Smi.
                let from = Self::EntryForEmbedderGraphNode(this, (*edge).from);
                if from.is_null() {
                    continue;
                }
                let to = Self::EntryForEmbedderGraphNode(this, (*edge).to);
                if to.is_null() {
                    continue;
                }
                if (*edge).is_weak {
                    if (*edge).name.is_null() {
                        // Unlike kElement the edge type kWeak requires a name, so we use
                        // SetNamedAutoIndexReference here to create a name for the index.
                        HeapEntry::SetNamedAutoIndexReference(
                            from,
                            HeapGraphEdge::kWeak,
                            std::ptr::null::<i8>(),
                            to,
                            (*this).names_,
                            (*this).generator_,
                            HeapEntry::kOffHeapPointer,
                        );
                    } else {
                        HeapEntry::SetNamedReference(
                            from,
                            HeapGraphEdge::kWeak,
                            StringsStorage::GetCopy((*this).names_, (*edge).name),
                            to,
                            (*this).generator_,
                            HeapEntry::kOffHeapPointer,
                        );
                    }
                } else if (*edge).name.is_null() {
                    HeapEntry::SetIndexedAutoIndexReference(
                        from,
                        HeapGraphEdge::kElement,
                        to,
                        (*this).generator_,
                        HeapEntry::kOffHeapPointer,
                    );
                } else {
                    HeapEntry::SetNamedReference(
                        from,
                        HeapGraphEdge::kInternal,
                        StringsStorage::GetCopy((*this).names_, (*edge).name),
                        to,
                        (*this).generator_,
                        HeapEntry::kOffHeapPointer,
                    );
                }
            }
            HeapSnapshot::set_extra_native_bytes((*this).snapshot_, EmbedderGraphImpl::native_size(&raw const graph));
        }
        (*this).generator_ = std::ptr::null_mut::<HeapSnapshotGenerator>();
        true
    }
}

impl HeapSnapshotGenerator {
    pub unsafe fn ctor(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        control: *mut ActivityControl,
        resolver: *mut HeapProfiler_ContextNameResolver,
        heap: *mut Heap,
        stack_state: EmbedderStackState,
    ) {
        *(this as *mut SnapshottingProgressReportingInterface) = SnapshottingProgressReportingInterface::new();
        (*this).base.vptr = &raw const HeapSnapshotGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).snapshot_ = snapshot;
        (*this).heap_object_map_ = HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot));
        (*this).names_ = HeapProfiler::names(HeapSnapshot::profiler(snapshot));
        (*this).control_ = control;
        V8HeapExplorer::ctor(
            &raw mut (*this).v8_heap_explorer_,
            (*this).snapshot_,
            this as *mut SnapshottingProgressReportingInterface,
            resolver,
        );
        NativeObjectsExplorer::ctor(
            &raw mut (*this).dom_explorer_,
            (*this).snapshot_,
            this as *mut SnapshottingProgressReportingInterface,
        );
        HashMap::ctor(
            &raw mut (*this).entries_map_,
            TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).smis_map_ = flat_hash_map_i32_d8ae::new();
        (*this).int_entries_ = flat_hash_map_i32_d8ae::new();
        (*this).bool_entries_ = [std::ptr::null_mut::<HeapEntry>(), std::ptr::null_mut::<HeapEntry>()];
        (*this).string_entries_ = flat_hash_map_string_8493::new();
        (*this).heap_ = heap;
        (*this).stack_state_ = stack_state;
        (*this).cpp_heap_wrappers_ = flat_hash_set_3723::new();
    }

    pub unsafe fn FindOrCreateIntEntry(this: *mut Self, value: i32) -> *mut HeapEntry {
        let entry: *mut *mut HeapEntry =
            raw_hash_map_34be::op_index_i32_a538(&raw mut (*this).int_entries_.base, &raw const value);
        if (*entry).is_null() {
            let value_entry = HeapSnapshot::AddEntry(
                (*this).snapshot_,
                HeapEntry::kString,
                StringsStorage::GetFormatted((*this).names_, c"%d".as_ptr(), rt::va!(value)),
                HeapObjectsMap::get_next_id((*this).heap_object_map_),
                0,
                0,
            );
            *entry = HeapSnapshot::AddEntry(
                (*this).snapshot_,
                HeapEntry::kHeapNumber,
                c"int".as_ptr(),
                HeapObjectsMap::get_next_id((*this).heap_object_map_),
                0,
                0,
            );
            HeapEntry::SetNamedReference(
                *entry,
                HeapGraphEdge::kInternal,
                c"value".as_ptr(),
                value_entry,
                this,
                HeapEntry::kVerify,
            );
        }
        *entry
    }

    pub unsafe fn FindOrCreateBoolEntry(this: *mut Self, value: bool) -> *mut HeapEntry {
        let entry: *mut *mut HeapEntry =
            (&raw mut (*this).bool_entries_ as *mut *mut HeapEntry).offset(if value { 1i32 } else { 0i32 } as isize);
        if (*entry).is_null() {
            let value_entry = HeapSnapshot::AddEntry(
                (*this).snapshot_,
                HeapEntry::kString,
                if value { c"true".as_ptr() } else { c"false".as_ptr() },
                HeapObjectsMap::get_next_id((*this).heap_object_map_),
                0,
                0,
            );
            *entry = HeapSnapshot::AddEntry(
                (*this).snapshot_,
                HeapEntry::kHeapNumber,
                c"bool".as_ptr(),
                HeapObjectsMap::get_next_id((*this).heap_object_map_),
                0,
                0,
            );
            HeapEntry::SetNamedReference(
                *entry,
                HeapGraphEdge::kInternal,
                c"value".as_ptr(),
                value_entry,
                this,
                HeapEntry::kVerify,
            );
        }
        *entry
    }

    pub unsafe fn FindOrCreateStringEntry(this: *mut Self, string: *const i8) -> *mut HeapEntry {
        let entry: *mut *mut HeapEntry =
            raw_hash_map_e786::op_index_const_i8_ptr_f9cf(&raw mut (*this).string_entries_.base, &raw const string);
        if (*entry).is_null() {
            *entry = HeapSnapshot::AddEntry(
                (*this).snapshot_,
                HeapEntry::kString,
                StringsStorage::GetCopy((*this).names_, string),
                HeapObjectsMap::get_next_id((*this).heap_object_map_),
                0,
                0,
            );
        }
        *entry
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullContextForSnapshotScope {
    pub isolate_: *mut Isolate,
    pub prev_: Tagged_Context,
}

impl rt::Destroy for NullContextForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextForSnapshotScope) { NullContextForSnapshotScope::dtor(this) }
}

impl NullContextForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate, prev_: Isolate::context(isolate) };
        Isolate::set_context(this.isolate_, Tagged_Context::new());
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::set_context((*this).isolate_, (*this).prev_); }
}

impl HeapSnapshotGenerator {
    pub unsafe fn GenerateSnapshot(this: *mut Self) -> bool {
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        let isolate = Heap::isolate((*this).heap_);
        let mut scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut scope,
            isolate,
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _scope = rt::guard(&raw mut scope);
        let mut temporary_native_context_tags = rt::room!(vector_pair_Global_Context_const_i8_ptr);
        V8HeapExplorer::CollectTemporaryNativeContextTags(
            &raw mut temporary_native_context_tags,
            &raw mut (*this).v8_heap_explorer_,
        );
        let _temporary_native_context_tags = rt::guard(&raw mut temporary_native_context_tags);
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            (*this).heap_,
            embedder_stack_state_origin::kImplicitThroughTask,
            (*this).stack_state_,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        Heap::CollectAllAvailableGarbage((*this).heap_, garbage_collection_reason::kHeapProfiler);
        Heap::CompleteSweepingFull((*this).heap_, complete_sweeping_reason::kHeapSnapshot);
        // No allocation that could trigger GC from here onwards. We cannot use a
        // DisallowGarbageCollection scope as the HeapObjectIterator used during
        // snapshot creation enters a safepoint as well. However, in practice we
        // already enter a safepoint above so that should never trigger a GC.
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(isolate));
        V8HeapExplorer::MakeNativeContextTagMap(
            &raw mut (*this).v8_heap_explorer_,
            &raw mut temporary_native_context_tags,
        );
        Self::InitProgressCounter(this);
        HeapSnapshot::AddSyntheticRootEntries((*this).snapshot_);
        V8HeapExplorer::PopulateLineEnds(&raw mut (*this).v8_heap_explorer_);
        V8HeapExplorer::RecordScriptSources(&raw mut (*this).v8_heap_explorer_);
        if !Self::FillReferences(this) {
            return false;
        }
        HeapSnapshot::FillChildren((*this).snapshot_);
        HeapSnapshot::RememberLastJSObjectId((*this).snapshot_);
        (*this).progress_counter_ = (*this).progress_total_;
        if (*v8_flags.p()).profile_heap_snapshot.to_bool() {
            OS::PrintError(
                c"[Heap snapshot took %0.3f ms]\n".as_ptr(),
                rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
            );
        }
        ElapsedTimer::Stop(&raw mut timer);
        if !Self::ProgressReport(this, true) {
            return false;
        }
        true
    }

    pub unsafe fn GenerateSnapshotAfterGC(this: *mut Self) -> bool {
        // Same as above, but no allocations, no GC run, and no progress report.
        let mut scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut scope,
            Heap::isolate((*this).heap_),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _scope = rt::guard(&raw mut scope);
        // There is short gap between leaving the GC's safepoint and entering the
        // snapshot's safepoint above. It is necessary to not only complete sweeping,
        // but also ensure that linear allocation areas are iterable.
        Heap::MakeHeapIterable((*this).heap_, complete_sweeping_reason::kHeapSnapshot);
        let mut temporary_native_context_tags = rt::room!(vector_pair_Global_Context_const_i8_ptr);
        V8HeapExplorer::CollectTemporaryNativeContextTags(
            &raw mut temporary_native_context_tags,
            &raw mut (*this).v8_heap_explorer_,
        );
        let _temporary_native_context_tags = rt::guard(&raw mut temporary_native_context_tags);
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(Heap::isolate((*this).heap_)));
        V8HeapExplorer::MakeNativeContextTagMap(
            &raw mut (*this).v8_heap_explorer_,
            &raw mut temporary_native_context_tags,
        );
        HeapSnapshot::AddSyntheticRootEntries((*this).snapshot_);
        V8HeapExplorer::PopulateLineEnds(&raw mut (*this).v8_heap_explorer_);
        V8HeapExplorer::RecordScriptSources(&raw mut (*this).v8_heap_explorer_);
        if !Self::FillReferences(this) {
            return false;
        }
        HeapSnapshot::FillChildren((*this).snapshot_);
        HeapSnapshot::RememberLastJSObjectId((*this).snapshot_);
        true
    }

    pub unsafe fn ProgressStep(this: *mut Self) {
        // Only increment the progress_counter_ until
        // equal to progress_total -1 == progress_counter.
        // This ensures that intermediate ProgressReport calls will never signal
        // that the work is finished (i.e. progress_counter_ == progress_total_).
        // Only the forced ProgressReport() at the end of GenerateSnapshot() should,
        // after setting progress_counter_ = progress_total_, signal that the
        // work is finished because signalling finished twice
        // breaks the DevTools frontend.
        if !(*this).control_.is_null() && (*this).progress_total_ > (*this).progress_counter_.wrapping_add(1) {
            (*this).progress_counter_ = (*this).progress_counter_.wrapping_add(1);
        }
    }

    pub unsafe fn ProgressReport(this: *mut Self, force: bool) -> bool {
        let kProgressReportGranularity: i32 = 10000;
        if !(*this).control_.is_null() && (force || (*this).progress_counter_ % kProgressReportGranularity as u32 == 0)
        {
            return ((**((*this).control_ as *const *const ActivityControl_vtable)).ReportProgressValue)(
                (*this).control_,
                (*this).progress_counter_,
                (*this).progress_total_,
            ) as i32
                == ActivityControl::kContinue as i32;
        }
        true
    }

    pub unsafe fn InitProgressCounter(this: *mut Self) {
        if (*this).control_.is_null() {
            return;
        }
        (*this).progress_total_ = V8HeapExplorer::EstimateObjectsCount(&raw mut (*this).v8_heap_explorer_);
        (*this).progress_counter_ = 0;
    }

    pub unsafe fn FillReferences(this: *mut Self) -> bool {
        V8HeapExplorer::IterateAndExtractReferences(&raw mut (*this).v8_heap_explorer_, this)
            && NativeObjectsExplorer::IterateAndExtractReferences(&raw mut (*this).dom_explorer_, this)
    }
}

impl HeapSnapshotJSONSerializer {
    pub unsafe fn StringHash(string: *const rt::c_void) -> u32 {
        let s = string as *const i8;
        let len = rt::strlen(s) as i32;
        StringHasher::HashSequentialString_i8(
            s,
            len as u32,
            HashSeed::Default_(),
            std::ptr::null_mut::<optional_bool>(),
        )
    }

    pub unsafe fn to_node_index_HeapEntry_ptr(this: *mut Self, e: *const HeapEntry) -> i32 {
        Self::to_node_index(this, HeapEntry::index(e))
    }

    pub unsafe fn to_node_index(this: *mut Self, entry_index: i32) -> i32 {
        entry_index.wrapping_mul(if (*this).trace_function_count_ != 0 {
            *HeapSnapshotJSONSerializer_kNodeFieldsCountWithTraceNodeId.p()
        } else {
            *HeapSnapshotJSONSerializer_kNodeFieldsCountWithoutTraceNodeId.p()
        })
    }
}

// type, name, id, self_size, edge_count, trace_node_id, detachedness.
pub static HeapSnapshotJSONSerializer_kNodeFieldsCountWithTraceNodeId: rt::Const<i32> = rt::Const::new(7);

pub static HeapSnapshotJSONSerializer_kNodeFieldsCountWithoutTraceNodeId: rt::Const<i32> = rt::Const::new(6);

impl HeapSnapshotJSONSerializer {
    pub unsafe fn Serialize(this: *mut Self, stream: *mut OutputStream) {
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        (*this).writer_ = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()) as *mut OutputStreamWriter,
            OutputStreamWriter::new(stream),
        );
        (*this).trace_function_count_ = 0;
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot_));
        if !tracker.is_null() {
            (*this).trace_function_count_ =
                vector_FunctionInfo_ptr::size(AllocationTracker::function_info_list(tracker)) as u32;
        }
        Self::SerializeImpl(this);
        if !(*this).writer_.is_null() {
            OutputStreamWriter::dtor((*this).writer_);
            rt::operator_delete((*this).writer_ as *mut rt::c_void);
        }
        (*this).writer_ = std::ptr::null_mut::<OutputStreamWriter>();
        if (*v8_flags.p()).profile_heap_snapshot.to_bool() {
            OS::PrintError(
                c"[Serialization of heap snapshot took %0.3f ms]\n".as_ptr(),
                rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
            );
        }
        ElapsedTimer::Stop(&raw mut timer);
    }

    pub unsafe fn SerializeImpl(this: *mut Self) {
        OutputStreamWriter::AddCharacter((*this).writer_, b'{' as i8);
        OutputStreamWriter::AddString((*this).writer_, c"\"snapshot\":{".as_ptr());
        Self::SerializeSnapshot(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"},\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"nodes\":[".as_ptr());
        Self::SerializeNodes(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"edges\":[".as_ptr());
        Self::SerializeEdges(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"trace_function_infos\":[".as_ptr());
        Self::SerializeTraceNodeInfos(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"trace_tree\":[".as_ptr());
        Self::SerializeTraceTree(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"samples\":[".as_ptr());
        Self::SerializeSamples(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"locations\":[".as_ptr());
        Self::SerializeLocations(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"scopes\":[".as_ptr());
        Self::SerializeScopes(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"scope_context_vars\":[".as_ptr());
        Self::SerializeScopeContextVars(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"scope_uses\":[".as_ptr());
        Self::SerializeScopeUses(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"],\n".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c"\"strings\":[".as_ptr());
        Self::SerializeStrings(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddCharacter((*this).writer_, b']' as i8);
        OutputStreamWriter::AddCharacter((*this).writer_, b'}' as i8);
        OutputStreamWriter::Finalize((*this).writer_);
    }

    pub unsafe fn GetStringId(this: *mut Self, s: *const i8) -> i32 {
        let cache_entry = TemplateHashMapImpl_void_ptr_97a1::LookupOrInsert(
            &raw mut (*this).strings_.base,
            &(s as *mut rt::c_void),
            Self::StringHash(s as *const rt::c_void),
        );
        if (*cache_entry).value.is_null() {
            let v_1 = (*this).next_string_id_;
            (*this).next_string_id_ = v_1.wrapping_add(1);
            (*cache_entry).value = v_1 as usize as *mut rt::c_void;
        }
        (*cache_entry).value as usize as i32
    }

    pub unsafe fn SerializeEdge(this: *mut Self, edge: *mut HeapGraphEdge, first_edge: bool) {
        let edge_name_or_index: i32 = if HeapGraphEdge::type_(edge) as i32 == HeapGraphEdge::kElement as i32
            || HeapGraphEdge::type_(edge) as i32 == HeapGraphEdge::kHidden as i32
        {
            HeapGraphEdge::index(edge)
        } else {
            Self::GetStringId(this, HeapGraphEdge::name(edge))
        };
        if !first_edge {
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        }
        OutputStreamWriter::AddNumber_i32((*this).writer_, HeapGraphEdge::type_(edge) as i32);
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, edge_name_or_index);
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32(
            (*this).writer_,
            Self::to_node_index_HeapEntry_ptr(this, HeapGraphEdge::to(edge)),
        );
    }

    pub unsafe fn SerializeEdges(this: *mut Self) {
        let edges: *const vector_HeapGraphEdge_ptr = HeapSnapshot::children((*this).snapshot_);
        let mut i: usize = 0;
        while i < vector_HeapGraphEdge_ptr::size(edges) {
            Self::SerializeEdge(this, *vector_HeapGraphEdge_ptr::op_index_const(edges, i), i == 0);
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeNode(this: *mut Self, entry: *const HeapEntry) {
        if Self::to_node_index_HeapEntry_ptr(this, entry) != 0 {
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        }
        OutputStreamWriter::AddNumber_i32((*this).writer_, HeapEntry::type_(entry) as i32);
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, Self::GetStringId(this, HeapEntry::name(entry)));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_u32((*this).writer_, HeapEntry::id(entry));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_usize((*this).writer_, HeapEntry::self_size(entry));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, HeapEntry::children_count(entry));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        if (*this).trace_function_count_ != 0 {
            OutputStreamWriter::AddNumber_u32((*this).writer_, HeapEntry::trace_node_id(entry));
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        } else {
            let _cmp = CmpEQImpl_i32_u32(0, HeapEntry::trace_node_id(entry));
            rt::check!(_cmp, V8_Fatal, c"0 == entry->trace_node_id()");
        }
        OutputStreamWriter::AddNumber_u8((*this).writer_, HeapEntry::detachedness(entry));
    }

    pub unsafe fn SerializeNodes(this: *mut Self) {
        let entries: *const deque_HeapEntry = HeapSnapshot::entries((*this).snapshot_);
        let mut begin_1 = deque_HeapEntry::begin_const(entries);
        let end_1 = deque_HeapEntry::end_const(entries);
        while !op_eq___deque_iterator_HeapEntry_feb1_ref(begin_1, end_1) {
            let entry: *const HeapEntry = begin_1.op_deref();
            Self::SerializeNode(this, entry);
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            __deque_iterator_HeapEntry_feb1::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn SerializeSnapshot(this: *mut Self) {
        OutputStreamWriter::AddString((*this).writer_, c"\"meta\":".as_ptr());
        OutputStreamWriter::AddString(
            (*this).writer_,
            c"{\"node_fields\":[\"type\",\"name\",\"id\",\"self_size\",\"edge_count\",".as_ptr(),
        );
        if (*this).trace_function_count_ != 0 {
            OutputStreamWriter::AddString((*this).writer_, c"\"trace_node_id\",".as_ptr());
        }
        OutputStreamWriter::AddString((*this).writer_, c"\"detachedness\"],\"node_types\":[[\"hidden\",\"array\",\"string\",\"object\",\"code\",\"closure\",\"regexp\",\"number\",\"native\",\"synthetic\",\"concatenated string\",\"sliced string\",\"symbol\",\"bigint\",\"object shape\"],\"string\",".as_ptr());
        if (*this).trace_function_count_ != 0 {
            OutputStreamWriter::AddString((*this).writer_, c"\"number\",".as_ptr());
        }
        OutputStreamWriter::AddString((*this).writer_, c"\"number\",\"number\",\"number\",\"number\"],\"edge_fields\":[\"type\",\"name_or_index\",\"to_node\"],\"edge_types\":[[\"context\",\"element\",\"property\",\"internal\",\"hidden\",\"shortcut\",\"weak\"],\"string_or_number\",\"node\"],\"trace_function_info_fields\":[\"function_id\",\"name\",\"script_name\",\"script_id\",\"line\",\"column\"],\"trace_node_fields\":[\"id\",\"function_info_index\",\"count\",\"size\",\"children\"],\"sample_fields\":[\"timestamp_us\",\"last_assigned_id\"],\"location_fields\":[\"object_index\",\"script_id\",\"script_object_index\",\"line\",\"column\"],\"scope_fields\":[\"script_node_index\",\"scope_id\",\"depth\",\"scope_context_vars_count\",\"scope_uses_count\"],\"scope_context_var_fields\":[\"name\"],\"scope_use_fields\":[\"declaring_scope_id\",\"slot_index\"]}".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c",\"node_count\":".as_ptr());
        OutputStreamWriter::AddNumber_usize(
            (*this).writer_,
            deque_HeapEntry::size(HeapSnapshot::entries((*this).snapshot_)),
        );
        OutputStreamWriter::AddString((*this).writer_, c",\"edge_count\":".as_ptr());
        OutputStreamWriter::AddNumber_usize(
            (*this).writer_,
            deque_HeapGraphEdge::size(HeapSnapshot::edges((*this).snapshot_)),
        );
        OutputStreamWriter::AddString((*this).writer_, c",\"trace_function_count\":".as_ptr());
        OutputStreamWriter::AddNumber_u32((*this).writer_, (*this).trace_function_count_);
        OutputStreamWriter::AddString((*this).writer_, c",\"extra_native_bytes\":".as_ptr());
        OutputStreamWriter::AddNumber_usize((*this).writer_, HeapSnapshot::extra_native_bytes((*this).snapshot_));
    }

    pub unsafe fn SerializeTraceTree(this: *mut Self) {
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot_));
        if tracker.is_null() {
            return;
        }
        let traces = AllocationTracker::trace_tree(tracker);
        Self::SerializeTraceNode(this, AllocationTraceTree::root(traces));
    }

    pub unsafe fn SerializeTraceNode(this: *mut Self, node: *mut AllocationTraceNode) {
        OutputStreamWriter::AddNumber_u32((*this).writer_, AllocationTraceNode::id(node));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_u32((*this).writer_, AllocationTraceNode::function_info_index(node));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_u32((*this).writer_, AllocationTraceNode::allocation_count(node));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_u32((*this).writer_, AllocationTraceNode::allocation_size(node));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddCharacter((*this).writer_, b'[' as i8);
        let mut i: i32 = 0;
        let range_1: *const vector_AllocationTraceNode_ptr = AllocationTraceNode::children(node);
        for child in rt::values(
            vector_AllocationTraceNode_ptr::begin_const(range_1).__i_,
            vector_AllocationTraceNode_ptr::end_const(range_1).__i_,
        ) {
            let is_1 = i > 0;
            i = i.wrapping_add(1);
            if is_1 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            Self::SerializeTraceNode(this, child);
        }
        OutputStreamWriter::AddCharacter((*this).writer_, b']' as i8);
    }

    pub unsafe fn SerializeTraceNodeInfos(this: *mut Self) {
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot_));
        if tracker.is_null() {
            return;
        }
        let mut i: i32 = 0;
        let range_1: *const vector_FunctionInfo_ptr = AllocationTracker::function_info_list(tracker);
        for info in rt::values(
            vector_FunctionInfo_ptr::begin_const(range_1).__i_,
            vector_FunctionInfo_ptr::end_const(range_1).__i_,
        ) {
            let is_1 = i > 0;
            i = i.wrapping_add(1);
            if is_1 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            OutputStreamWriter::AddNumber_u32((*this).writer_, (*info).function_id);
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, Self::GetStringId(this, (*info).name));
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, Self::GetStringId(this, (*info).script_name));
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*info).script_id);
            // 0-based positions are converted to 1-based during serialization.
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*info).line.wrapping_add(1));
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*info).column.wrapping_add(1));
        }
    }

    pub unsafe fn SerializeSamples(this: *mut Self) {
        let samples: *const vector_TimeInterval =
            HeapObjectsMap::samples(HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot_)));
        if vector_TimeInterval::empty(samples) {
            return;
        }
        let start_time = (*vector_TimeInterval::op_index_const(samples, 0)).timestamp;
        let mut i: i32 = 0;
        for sample in rt::each(vector_TimeInterval::begin(samples).__i_, vector_TimeInterval::end_const(samples).__i_) {
            let is_1 = i > 0;
            i = i.wrapping_add(1);
            if is_1 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            let time_delta: TimeDelta = (*sample).timestamp.base.op_sub_TimeTicks(start_time);
            OutputStreamWriter::AddNumber_isize((*this).writer_, TimeDelta::InMicroseconds(&raw const time_delta));
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_u32((*this).writer_, HeapObjectsMap_TimeInterval::last_assigned_id(sample));
        }
    }

    pub unsafe fn SerializeStrings(this: *mut Self) {
        let mut sorted_strings = rt::room!(UniqueArray_const_u8_ptr);
        UniqueArray_const_u8_ptr::NewForOverwrite(
            &raw mut sorted_strings,
            TemplateHashMapImpl_void_ptr_97a1::occupancy(&raw const (*this).strings_.base).wrapping_add(1) as usize,
        );
        let _sorted_strings = rt::guard(&raw mut sorted_strings);
        let mut entry = TemplateHashMapImpl_void_ptr_97a1::Start(&raw const (*this).strings_.base);
        while !entry.is_null() {
            let index = (*entry).value as usize as i32;
            *UniqueArray_const_u8_ptr::op_index(&raw const sorted_strings, index as usize) = (*entry).key as *const u8;
            entry = TemplateHashMapImpl_void_ptr_97a1::Next(&raw const (*this).strings_.base, entry);
        }
        OutputStreamWriter::AddString((*this).writer_, c"\"<dummy>\"".as_ptr());
        let mut i: usize = 1;
        while i < UniqueArray_const_u8_ptr::size(&raw const sorted_strings) {
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddJsonEscapedString(
                (*this).writer_,
                *UniqueArray_const_u8_ptr::op_index(&raw const sorted_strings, i),
            );
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeLocation(this: *mut Self, location: *const EntrySourceLocation) {
        OutputStreamWriter::AddNumber_i32((*this).writer_, Self::to_node_index(this, (*location).entry_index));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, (*location).script_id);
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, Self::to_node_index(this, (*location).script_entry_index));
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, (*location).line);
        OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
        OutputStreamWriter::AddNumber_i32((*this).writer_, (*location).col);
    }

    pub unsafe fn SerializeLocations(this: *mut Self) {
        let locations: *const vector_EntrySourceLocation = HeapSnapshot::locations((*this).snapshot_);
        let mut i: usize = 0;
        while i < vector_EntrySourceLocation::size(locations) {
            if i > 0 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            Self::SerializeLocation(this, vector_EntrySourceLocation::op_index(locations, i));
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeScopes(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_SourceScopeInfo::size(HeapSnapshot::source_scopes((*this).snapshot_)) {
            if i > 0 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            let scope: *const SourceScopeInfo =
                vector_SourceScopeInfo::op_index(HeapSnapshot::source_scopes((*this).snapshot_), i);
            OutputStreamWriter::AddNumber_i32(
                (*this).writer_,
                Self::to_node_index_HeapEntry_ptr(this, (*scope).script_entry),
            );
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*scope).scope_id);
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*scope).depth);
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_u32((*this).writer_, (*scope).scope_context_vars_count);
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_u32((*this).writer_, (*scope).scope_uses_count);
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeScopeContextVars(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_const_i8_ptr::size(HeapSnapshot::source_scope_context_vars((*this).snapshot_)) {
            if i > 0 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            OutputStreamWriter::AddNumber_i32(
                (*this).writer_,
                Self::GetStringId(
                    this,
                    *vector_const_i8_ptr::op_index_const(HeapSnapshot::source_scope_context_vars((*this).snapshot_), i),
                ),
            );
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeScopeUses(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_SourceScopeUse::size(HeapSnapshot::source_scope_uses((*this).snapshot_)) {
            if i > 0 {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            let use_: *const SourceScopeUse =
                vector_SourceScopeUse::op_index(HeapSnapshot::source_scope_uses((*this).snapshot_), i);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*use_).declaring_scope_id);
            OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            OutputStreamWriter::AddNumber_i32((*this).writer_, (*use_).slot_index);
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntrySourceLocation {
    pub entry_index: i32,
    pub script_entry_index: i32,
    pub script_id: i32,
    pub line: i32,
    pub col: i32,
}

impl EntrySourceLocation {
    #[inline]
    pub unsafe fn new(entry_index: i32, script_entry_index: i32, script_id: i32, line: i32, col: i32) -> Self {
        Self { entry_index, script_entry_index, script_id, line, col }
    }
}

// Describes one scope of the scope tree of a script. Scopes are stored in one
// flat vector in the snapshot, in pre-order of the scope tree. The tree
// hierarchy is encoded through the depth of each scope.
//
// The context variables declared by the scope and the uses of context
// variables within the scope are stored in separate flat vectors in the
// snapshot. Each scope owns the next scope_context_vars_count respectively
// scope_uses_count entries of those vectors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceScopeInfo {
    // The snapshot entry of the script this scope belongs to.
    pub script_entry: *mut HeapEntry,
    // Scope id, unique within the script. Can be negative or zero.
    pub scope_id: i32,
    // Depth within the scope tree of the script, the root scope has depth 0.
    pub depth: i32,
    pub scope_context_vars_count: u32,
    pub scope_uses_count: u32,
}

// A use of a context-allocated variable: the variable is identified by the
// scope that declares it together with its index in that scope's context.
// Uses are collected per scope and stored in one flat vector in the snapshot,
// see SourceScopeInfo::scope_uses_count.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceScopeUse {
    pub declaring_scope_id: i32,
    pub slot_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphEdge {
    pub bit_field_: u32,
    pub to_entry_: *mut HeapEntry,
    pub name_: *const i8,
}

impl HeapGraphEdge {
    #[inline(always)]
    pub unsafe fn index_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(16) as *mut i32 }
}

pub type HeapGraphEdge_Type = u32;
impl HeapGraphEdge {
    pub const kContextVariable: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kContextVariable;
    pub const kElement: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kElement;
    pub const kProperty: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kProperty;
    pub const kInternal: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kInternal;
    pub const kHidden: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kHidden;
    pub const kShortcut: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kShortcut;
    pub const kWeak: HeapGraphEdge_Type = crate::include::v8_profiler::HeapGraphEdge::kWeak;

    #[inline]
    pub unsafe fn type_(this: *const Self) -> HeapGraphEdge_Type {
        base_BitField_Type_0_3_7df2b::decode((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { *(*this).index_() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn to(this: *const Self) -> *mut HeapEntry { (*this).to_entry_ }

    #[inline]
    pub unsafe fn from_index(this: *const Self) -> i32 { BitField_i32_3_29::decode((*this).bit_field_) }
}

// HeapEntry instances represent an entity from the heap (or a special
// virtual node, e.g. root).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntry {
    pub type_and_index_: u32,
    // The count is used during the snapshot build phase,
    // then it gets converted into the index by the |FillChildren| function.
    pub children_count_: u32,
    pub self_size_and_detachedness_: usize,
    pub snapshot_: *mut HeapSnapshot,
    pub name_: *const i8,
    pub id_: u32,
    // id of allocation stack trace top node
    pub trace_node_id_: u32,
}

impl HeapEntry {
    #[inline(always)]
    pub unsafe fn children_end_index_(&self) -> *mut u32 { (&raw const *self as *mut u8).add(4) as *mut u32 }
}

pub type HeapEntry_Type = u32;
impl HeapEntry {
    pub const kHidden: HeapEntry_Type = HeapGraphNode::kHidden;
    pub const kArray: HeapEntry_Type = HeapGraphNode::kArray;
    pub const kString: HeapEntry_Type = HeapGraphNode::kString;
    pub const kObject: HeapEntry_Type = HeapGraphNode::kObject;
    pub const kCode: HeapEntry_Type = HeapGraphNode::kCode;
    pub const kClosure: HeapEntry_Type = HeapGraphNode::kClosure;
    pub const kRegExp: HeapEntry_Type = HeapGraphNode::kRegExp;
    pub const kHeapNumber: HeapEntry_Type = HeapGraphNode::kHeapNumber;
    pub const kNative: HeapEntry_Type = HeapGraphNode::kNative;
    pub const kSynthetic: HeapEntry_Type = HeapGraphNode::kSynthetic;
    pub const kConsString: HeapEntry_Type = HeapGraphNode::kConsString;
    pub const kSlicedString: HeapEntry_Type = HeapGraphNode::kSlicedString;
    pub const kSymbol: HeapEntry_Type = HeapGraphNode::kSymbol;
    pub const kBigInt: HeapEntry_Type = HeapGraphNode::kBigInt;
    pub const kObjectShape: HeapEntry_Type = HeapGraphNode::kObjectShape;
    pub const kNumTypes: HeapEntry_Type = 15;

    #[inline]
    pub unsafe fn snapshot(this: *mut Self) -> *mut HeapSnapshot { (*this).snapshot_ }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> HeapEntry_Type { BitField_u32_0_4::decode((*this).type_and_index_) }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: HeapEntry_Type) {
        (*this).type_and_index_ = BitField_u32_0_4::update((*this).type_and_index_, type_);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const i8) { (*this).name_ = name; }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn self_size(this: *const Self) -> usize {
        BitField_usize_0_48_usize::decode((*this).self_size_and_detachedness_)
    }

    #[inline]
    pub unsafe fn add_self_size(this: *mut Self, size: usize) {
        (*this).self_size_and_detachedness_ = BitField_usize_0_48_usize::update(
            (*this).self_size_and_detachedness_,
            Self::self_size(this).wrapping_add(size),
        );
    }

    #[inline]
    pub unsafe fn trace_node_id(this: *const Self) -> u32 { (*this).trace_node_id_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { BitField_u32_4_28::decode((*this).type_and_index_) as i32 }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, value: EmbedderGraph_Node_Detachedness) {
        (*this).self_size_and_detachedness_ =
            BitField_u8_48_8_usize::update((*this).self_size_and_detachedness_, value);
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> u8 {
        BitField_u8_48_8_usize::decode((*this).self_size_and_detachedness_)
    }
}

pub type HeapEntry_ReferenceVerification = u32;
impl HeapEntry {
    pub const kVerify: HeapEntry_ReferenceVerification = 0;
    pub const kEphemeron: HeapEntry_ReferenceVerification = 1;
    pub const kOffHeapPointer: HeapEntry_ReferenceVerification = 2;
    pub const kCustomWeakPointer: HeapEntry_ReferenceVerification = 3;

    #[inline]
    pub unsafe fn SetIndexedAutoIndexReference(
        this: *mut Self,
        type_: HeapGraphEdge_Type,
        child: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: HeapEntry_ReferenceVerification,
    ) {
        Self::SetIndexedReference(
            this,
            type_,
            (*this).children_count_.wrapping_add(1) as i32,
            child,
            generator,
            verification,
        );
    }
}

// HeapSnapshot represents a single heap snapshot. It is stored in
// HeapProfiler, which is also a factory for
// HeapSnapshots. All HeapSnapshots share strings copied from JS heap
// to be able to return them even if they were collected.
// HeapSnapshotGenerator fills in a HeapSnapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshot {
    pub profiler_: *mut HeapProfiler,
    pub root_entry_: *mut HeapEntry,
    pub gc_roots_entry_: *mut HeapEntry,
    pub gc_subroot_entries_: [*mut HeapEntry; 27],
    // For |entries_| we rely on the deque property, that it never reallocates
    // backing storage, thus all entry pointers remain valid for the duration
    // of snapshotting.
    pub entries_: deque_HeapEntry,
    pub edges_: deque_HeapGraphEdge,
    pub children_: vector_HeapGraphEdge_ptr,
    // Lookup cache that is lazily initialized on first use.
    pub entries_by_id_cache_: flat_hash_map_u32_6e5c,
    pub locations_: vector_EntrySourceLocation,
    pub max_snapshot_js_object_id_: u32,
    pub extra_native_bytes_: usize,
    pub scripts_line_ends_map_: unordered_map_i32_SmallVector_i32_32,
    pub source_scopes_: vector_SourceScopeInfo,
    pub source_scope_context_vars_: vector_const_i8_ptr,
    pub source_scope_uses_: vector_SourceScopeUse,
}

impl HeapSnapshot {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SourceScopeUse::dtor(&raw mut (*this).source_scope_uses_);
        vector_const_i8_ptr::dtor(&raw mut (*this).source_scope_context_vars_);
        vector_SourceScopeInfo::dtor(&raw mut (*this).source_scopes_);
        unordered_map_i32_SmallVector_i32_32::dtor(&raw mut (*this).scripts_line_ends_map_);
        vector_EntrySourceLocation::dtor(&raw mut (*this).locations_);
        flat_hash_map_u32_6e5c::dtor(&raw mut (*this).entries_by_id_cache_);
        vector_HeapGraphEdge_ptr::dtor(&raw mut (*this).children_);
        deque_HeapGraphEdge::dtor(&raw mut (*this).edges_);
        deque_HeapEntry::dtor(&raw mut (*this).entries_);
    }

    #[inline]
    pub unsafe fn profiler(this: *const Self) -> *mut HeapProfiler { (*this).profiler_ }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut HeapEntry { (*this).root_entry_ }

    #[inline]
    pub unsafe fn gc_roots(this: *const Self) -> *mut HeapEntry { (*this).gc_roots_entry_ }

    #[inline]
    pub unsafe fn gc_subroot(this: *const Self, root: Root) -> *mut HeapEntry {
        *(&raw const (*this).gc_subroot_entries_ as *const *mut HeapEntry).offset(root as isize)
    }

    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut deque_HeapEntry { &raw mut (*this).entries_ }

    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const deque_HeapEntry { &raw const (*this).entries_ }

    #[inline]
    pub unsafe fn edges(this: *mut Self) -> *mut deque_HeapGraphEdge { &raw mut (*this).edges_ }

    #[inline]
    pub unsafe fn edges_const(this: *const Self) -> *const deque_HeapGraphEdge { &raw const (*this).edges_ }

    #[inline]
    pub unsafe fn children(this: *mut Self) -> *mut vector_HeapGraphEdge_ptr { &raw mut (*this).children_ }

    #[inline]
    pub unsafe fn locations(this: *const Self) -> *const vector_EntrySourceLocation { &raw const (*this).locations_ }

    #[inline]
    pub unsafe fn max_snapshot_js_object_id(this: *const Self) -> u32 { (*this).max_snapshot_js_object_id_ }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool {
        !vector_HeapGraphEdge_ptr::empty(&raw const (*this).children_)
    }

    #[inline]
    pub unsafe fn extra_native_bytes(this: *const Self) -> usize { (*this).extra_native_bytes_ }

    #[inline]
    pub unsafe fn set_extra_native_bytes(this: *mut Self, bytes: usize) { (*this).extra_native_bytes_ = bytes; }

    #[inline]
    pub unsafe fn AddSourceScope(this: *mut Self, info: *const SourceScopeInfo) {
        vector_SourceScopeInfo::push_back(&raw mut (*this).source_scopes_, info);
    }

    #[inline]
    pub unsafe fn AddSourceScopeContextVar(this: *mut Self, name: *const i8) {
        vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_6571c(
            &raw mut (*this).source_scope_context_vars_,
            &raw const name,
        );
    }

    #[inline]
    pub unsafe fn AddSourceScopeUse(this: *mut Self, use_: *const SourceScopeUse) {
        vector_SourceScopeUse::push_back(&raw mut (*this).source_scope_uses_, use_);
    }

    #[inline]
    pub unsafe fn source_scopes(this: *const Self) -> *const vector_SourceScopeInfo {
        &raw const (*this).source_scopes_
    }

    #[inline]
    pub unsafe fn source_scope_context_vars(this: *const Self) -> *const vector_const_i8_ptr {
        &raw const (*this).source_scope_context_vars_
    }

    #[inline]
    pub unsafe fn source_scope_uses(this: *const Self) -> *const vector_SourceScopeUse {
        &raw const (*this).source_scope_uses_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsMap {
    pub next_id_: u32,
    pub next_native_id_: u32,
    // TODO(jkummerow): Use a map that uses {Address} as the key type.
    pub entries_map_: HashMap,
    pub entries_: vector_EntryInfo,
    pub time_intervals_: vector_TimeInterval,
    // Map from NativeObject to EntryInfo index in entries_.
    pub merged_native_entries_map_: unordered_map_void_ptr_usize,
    pub heap_: *mut Heap,
}

impl HeapObjectsMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_void_ptr_usize::dtor(&raw mut (*this).merged_native_entries_map_);
        vector_TimeInterval::dtor(&raw mut (*this).time_intervals_);
        vector_EntryInfo::dtor(&raw mut (*this).entries_);
        HashMap::dtor(&raw mut (*this).entries_map_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsMap_TimeInterval {
    pub id: u32,
    pub size: u32,
    pub count: u32,
    pub timestamp: TimeTicks,
}

impl HeapObjectsMap_TimeInterval {
    #[inline]
    pub unsafe fn new(id: u32) -> Self { Self { id, size: 0, count: 0, timestamp: TimeTicks::Now() } }

    #[inline]
    pub unsafe fn last_assigned_id(this: *const Self) -> u32 {
        (*this).id.wrapping_sub(HeapObjectsMap::kObjectIdStep as u32)
    }
}

pub type HeapObjectsMap_MarkEntryAccessed = i32;
pub mod heap_objects_map_mark_entry_accessed {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

pub type HeapObjectsMap_IsNativeObject = i32;
pub mod heap_objects_map_is_native_object {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

impl HeapObjectsMap {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    #[inline]
    pub unsafe fn last_assigned_id(this: *const Self) -> u32 {
        (*this).next_id_.wrapping_sub(Self::kObjectIdStep as u32)
    }

    #[inline]
    pub unsafe fn get_next_id(this: *mut Self) -> u32 {
        (*this).next_id_ = (*this).next_id_.wrapping_add(Self::kObjectIdStep as u32);
        (*this).next_id_.wrapping_sub(Self::kObjectIdStep as u32)
    }

    #[inline]
    pub unsafe fn get_next_native_id(this: *mut Self) -> u32 {
        (*this).next_native_id_ = (*this).next_native_id_.wrapping_add(Self::kObjectIdStep as u32);
        (*this).next_native_id_.wrapping_sub(Self::kObjectIdStep as u32)
    }

    #[inline]
    pub unsafe fn samples(this: *const Self) -> *const vector_TimeInterval { &raw const (*this).time_intervals_ }

    pub const kObjectIdStep: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsMap_EntryInfo {
    pub id: u32,
    pub addr: usize,
    pub size: u32,
    pub accessed: bool,
}

impl HeapObjectsMap_EntryInfo {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).id = (*p1).id;
        (*this).addr = (*p1).addr;
        (*this).size = (*p1).size;
        (*this).accessed = (*p1).accessed;
        this
    }

    #[inline]
    pub unsafe fn new(id: u32, addr: usize, size: u32, accessed: bool) -> Self { Self { id, addr, size, accessed } }
}

// An interface that creates HeapEntries by HeapThings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntriesAllocator_vtable {
    pub destroy: unsafe fn(*mut HeapEntriesAllocator),
    pub delete: unsafe fn(*mut HeapEntriesAllocator),
    pub AllocateEntry: unsafe fn(*mut HeapEntriesAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub AllocateEntry_2: unsafe fn(*mut HeapEntriesAllocator, usize) -> *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntriesAllocator {
    pub vptr: *const rt::Table,
}

pub static HeapEntriesAllocator_VTABLE: rt::Const<(rt::VTable<HeapEntriesAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapEntriesAllocator_vtable {
            destroy: HeapEntriesAllocator::dtor,
            delete: |p0| unsafe {
                HeapEntriesAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocateEntry: |p0, p1| rt::pure_virtual(),
            AllocateEntry_2: |p0, p1| rt::pure_virtual(),
        },
    },));

impl HeapEntriesAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HeapEntriesAllocator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshottingProgressReportingInterface_vtable {
    pub destroy: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub delete: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub ProgressStep: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub ProgressReport: unsafe fn(*mut SnapshottingProgressReportingInterface, bool) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshottingProgressReportingInterface {
    pub vptr: *const rt::Table,
}

pub static SnapshottingProgressReportingInterface_VTABLE: rt::Const<(
    rt::VTable<SnapshottingProgressReportingInterface_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshottingProgressReportingInterface_vtable {
        destroy: SnapshottingProgressReportingInterface::dtor,
        delete: |p0| unsafe {
            SnapshottingProgressReportingInterface::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ProgressStep: |p0| rt::pure_virtual(),
        ProgressReport: |p0, p1| rt::pure_virtual(),
    },
},));

impl SnapshottingProgressReportingInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const SnapshottingProgressReportingInterface_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// An implementation of V8 heap graph extractor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorer {
    pub base: HeapEntriesAllocator,
    pub heap_: *mut Heap,
    pub snapshot_: *mut HeapSnapshot,
    pub names_: *mut StringsStorage,
    pub heap_object_map_: *mut HeapObjectsMap,
    pub progress_: *mut SnapshottingProgressReportingInterface,
    pub generator_: *mut HeapSnapshotGenerator,
    pub native_context_tag_map_: unordered_map_31e9,
    pub strong_gc_subroot_names_: unordered_map_bb03,
    pub user_roots_: unordered_set_Tagged_NativeContext_Hasher,
    pub script_sources_: flat_hash_set_Tagged_String__fe0a,
    pub native_context_name_resolver_: *mut HeapProfiler_ContextNameResolver,
    pub visited_fields_: vector_bool,
    pub max_pointers_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorer_vtable {
    pub destroy: unsafe fn(*mut V8HeapExplorer),
    pub delete: unsafe fn(*mut V8HeapExplorer),
    pub AllocateEntry: unsafe fn(*mut V8HeapExplorer, *mut rt::c_void) -> *mut HeapEntry,
    pub AllocateEntry_2: unsafe fn(*mut V8HeapExplorer, usize) -> *mut HeapEntry,
}

pub static V8HeapExplorer_VTABLE: rt::Const<(rt::VTable<V8HeapExplorer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8HeapExplorer_vtable {
        destroy: V8HeapExplorer::dtor,
        delete: |p0| unsafe {
            V8HeapExplorer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AllocateEntry: V8HeapExplorer::AllocateEntry,
        AllocateEntry_2: |p0, p1| unsafe { V8HeapExplorer::AllocateEntry_Tagged_Smi(p0, rt::same_bytes(p1)) },
    },
},));

impl V8HeapExplorer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8HeapExplorer_VTABLE.0.0.slots as *const rt::Table;
        vector_bool::dtor(&raw mut (*this).visited_fields_);
        flat_hash_set_Tagged_String__fe0a::dtor(&raw mut (*this).script_sources_);
        unordered_set_Tagged_NativeContext_Hasher::dtor(&raw mut (*this).user_roots_);
        unordered_map_bb03::dtor(&raw mut (*this).strong_gc_subroot_names_);
        unordered_map_31e9::dtor(&raw mut (*this).native_context_tag_map_);
        HeapEntriesAllocator::dtor(this as *mut HeapEntriesAllocator);
    }

    #[inline(always)]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Isolate::FromHeap((*this).heap_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorer_NativeContextTagInfo {
    // The tag is an addition provided by the embedder to identify the context.
    // Typically it's the URL of the iframe or the main thread.
    pub tag: *const i8,
    // The postfix gives additional internal information about the object, e.g.
    // that this object is a prototype ("prototype"), or this object is not yet
    // used but already exists in an internal cache ("internal cache").
    pub postfix: *const i8,
}

impl V8HeapExplorer {
    #[inline]
    pub unsafe fn IsScriptSource(this: *const Self, string: Tagged_String_) -> bool {
        raw_hash_set_2ab8::contains_Tagged_String_(&raw const (*this).script_sources_.base, &raw const string)
    }
}

// An implementation of retained native objects extractor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeObjectsExplorer {
    pub isolate_: *mut Isolate,
    pub snapshot_: *mut HeapSnapshot,
    pub names_: *mut StringsStorage,
    pub heap_object_map_: *mut HeapObjectsMap,
    pub embedder_graph_entries_allocator_: unique_ptr_HeapEntriesAllocator,
    // Used during references extraction.
    pub generator_: *mut HeapSnapshotGenerator,
}

impl NativeObjectsExplorer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_HeapEntriesAllocator::dtor(&raw mut (*this).embedder_graph_entries_allocator_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotGenerator {
    pub base: SnapshottingProgressReportingInterface,
    pub snapshot_: *mut HeapSnapshot,
    pub heap_object_map_: *mut HeapObjectsMap,
    pub names_: *mut StringsStorage,
    pub control_: *mut ActivityControl,
    pub v8_heap_explorer_: V8HeapExplorer,
    pub dom_explorer_: NativeObjectsExplorer,
    // Mapping from HeapThing pointers to HeapEntry indices.
    pub entries_map_: HashMap,
    pub smis_map_: flat_hash_map_i32_d8ae,
    pub int_entries_: flat_hash_map_i32_d8ae,
    pub bool_entries_: [*mut HeapEntry; 2],
    pub string_entries_: flat_hash_map_string_8493,
    // Used during snapshot generation.
    pub progress_counter_: u32,
    pub progress_total_: u32,
    pub heap_: *mut Heap,
    pub stack_state_: EmbedderStackState,
    pub cpp_heap_wrappers_: flat_hash_set_3723,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotGenerator_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotGenerator),
    pub delete: unsafe fn(*mut HeapSnapshotGenerator),
    pub ProgressStep: unsafe fn(*mut HeapSnapshotGenerator),
    pub ProgressReport: unsafe fn(*mut HeapSnapshotGenerator, bool) -> bool,
}

impl rt::Destroy for HeapSnapshotGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapSnapshotGenerator) { HeapSnapshotGenerator::dtor(this) }
}

pub static HeapSnapshotGenerator_VTABLE: rt::Const<(rt::VTable<HeapSnapshotGenerator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotGenerator_vtable {
            destroy: HeapSnapshotGenerator::dtor,
            delete: |p0| unsafe {
                HeapSnapshotGenerator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ProgressStep: HeapSnapshotGenerator::ProgressStep,
            ProgressReport: HeapSnapshotGenerator::ProgressReport,
        },
    },));

impl HeapSnapshotGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const HeapSnapshotGenerator_VTABLE.0.0.slots as *const rt::Table;
        flat_hash_set_3723::dtor(&raw mut (*this).cpp_heap_wrappers_);
        flat_hash_map_string_8493::dtor(&raw mut (*this).string_entries_);
        flat_hash_map_i32_d8ae::dtor(&raw mut (*this).int_entries_);
        flat_hash_map_i32_d8ae::dtor(&raw mut (*this).smis_map_);
        HashMap::dtor(&raw mut (*this).entries_map_);
        NativeObjectsExplorer::dtor(&raw mut (*this).dom_explorer_);
        V8HeapExplorer::dtor(&raw mut (*this).v8_heap_explorer_);
        SnapshottingProgressReportingInterface::dtor(this as *mut SnapshottingProgressReportingInterface);
    }

    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        let entry = TemplateHashMapImpl_void_ptr_9936::Lookup(
            &raw const (*this).entries_map_.base,
            &raw const ptr,
            ComputePointerHash(ptr),
        );
        if !entry.is_null() { (*entry).value as *mut HeapEntry } else { std::ptr::null_mut::<HeapEntry>() }
    }

    #[inline]
    pub unsafe fn FindEntry_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut HeapEntry {
        let it = raw_hash_set_3816::find_i32(&raw mut (*this).smis_map_.base.base, &smi.value());
        if container_internal_op_ne_iterator_ref_iterator_ref_746d2(
            &raw const it,
            &raw_hash_set_3816::end(&raw mut (*this).smis_map_.base.base),
        ) {
            (*raw_hash_set_3816_iterator::op_arrow(&raw const it)).second
        } else {
            std::ptr::null_mut::<HeapEntry>()
        }
    }

    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> *mut HeapSnapshot { (*this).snapshot_ }

    #[inline]
    pub unsafe fn AddEntry(this: *mut Self, smi: Tagged_Smi, allocator: *mut HeapEntriesAllocator) -> *mut HeapEntry {
        (*raw_hash_set_3816_iterator::op_arrow(
            &raw_hash_set_3816::emplace_i32_HeapEntry_ptr_0(
                &raw mut (*this).smis_map_.base.base,
                &mut smi.value(),
                &mut ((**(allocator as *const *const HeapEntriesAllocator_vtable)).AllocateEntry_2)(
                    allocator,
                    rt::same_bytes(smi),
                ),
            )
            .first,
        ))
        .second
    }

    #[inline]
    pub unsafe fn FindOrAddEntry(
        this: *mut Self,
        ptr: *mut rt::c_void,
        allocator: *mut HeapEntriesAllocator,
    ) -> *mut HeapEntry {
        let entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
            &raw mut (*this).entries_map_.base,
            &raw const ptr,
            ComputePointerHash(ptr),
        );
        if !(*entry).value.is_null() {
            return (*entry).value as *mut HeapEntry;
        }
        let result: *mut HeapEntry =
            ((**(allocator as *const *const HeapEntriesAllocator_vtable)).AllocateEntry)(allocator, ptr);
        (*entry).value = result as *mut rt::c_void;
        result
    }

    #[inline]
    pub unsafe fn FindOrAddEntry_Tagged_Smi(
        this: *mut Self,
        smi: Tagged_Smi,
        allocator: *mut HeapEntriesAllocator,
    ) -> *mut HeapEntry {
        let entry = Self::FindEntry_Tagged_Smi(this, smi);
        if !entry.is_null() { entry } else { Self::AddEntry(this, smi, allocator) }
    }

    #[inline]
    pub unsafe fn GetCppHeapWrappers(this: *mut Self) -> *mut flat_hash_set_3723 { &raw mut (*this).cpp_heap_wrappers_ }

    #[inline]
    pub unsafe fn TakeCppHeapWrappers(ret: *mut flat_hash_set_3723, this: *mut Self) {
        *ret = flat_hash_set_3723::new_flat_hash_set_3723_ref(&raw mut (*this).cpp_heap_wrappers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotJSONSerializer {
    pub snapshot_: *mut HeapSnapshot,
    pub strings_: CustomMatcherHashMap,
    pub next_node_id_: i32,
    pub next_string_id_: i32,
    pub writer_: *mut OutputStreamWriter,
    pub trace_function_count_: u32,
}

impl rt::Destroy for HeapSnapshotJSONSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapSnapshotJSONSerializer) { HeapSnapshotJSONSerializer::dtor(this) }
}

impl HeapSnapshotJSONSerializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomMatcherHashMap::dtor(&raw mut (*this).strings_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, snapshot: *mut HeapSnapshot) {
        (*this).snapshot_ = snapshot;
        CustomMatcherHashMap::ctor(
            &raw mut (*this).strings_,
            Some(Self::StringsMatch),
            TemplateHashMapImpl_void_ptr_97a1::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).next_node_id_ = 1;
        (*this).next_string_id_ = 1;
        (*this).writer_ = std::ptr::null_mut::<OutputStreamWriter>();
        (*this).trace_function_count_ = 0;
    }

    #[inline(always)]
    pub unsafe fn StringsMatch(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        strcmp(key1 as *const i8, key2 as *const i8) == 0
    }
}
