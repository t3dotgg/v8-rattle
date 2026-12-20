// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-objects-inl.h, src/objects/js-objects.cc, src/objects/js-objects.h

use crate::imports::stdout;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{ExternalPointerTag, kFirstExternalTypeTag, kHeapObjectTag};
use crate::include::v8_maybe::{
    Just_InterceptorResult, Just_PropertyAttributes, Just_ShouldThrow, Just_ShouldThrow_148, Just_bool_148,
    Maybe_InterceptorResult, Maybe_PropertyAttributes, Maybe_ShouldThrow, Maybe_bool, Nothing_PropertyAttributes,
    Nothing_ShouldThrow, Nothing_bool, kNullMaybe,
};
use crate::include::v8_message::Message;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::Intercepted;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::Relaxed_Store_i32;
use crate::src::base::bit_field::BitField_i32_10_20;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::strong_alias::{
    AllowAllocation, ClearRecordedSlots, CreateSourcePositions, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::vector::{Vector_DirectHandle_Object, Vector_const_DirectHandle_Object};
use crate::src::common::assert_scope::{
    AllowJSObjectModification, AllowSideEffectsInInterruptHandler, DisallowDeoptimization, DisallowJavascriptExecution,
};
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, InterceptorResult, LanguageMode, NewJSObjectType, OrdinaryToPrimitiveHint,
    PropertiesEnumerationMode, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, ShouldThrow, StoreOrigin,
    ToPrimitiveHint, WhereToStart, allocation_type, concurrency_mode, interceptor_result, is_sloppy, kAcquireLoad,
    kCppHeapPointerSlotSize, kDontThrow, kEmbedderDataSlotSize, kEmbedderDataSlotSizeInTaggedSlots, kEnumerationOrder,
    kMaxUInt32, kRelaxedLoad, kRelaxedStore, kReleaseStore, kStartAtPrototype, kStartAtReceiver, kTaggedSize,
    kTaggedSizeLog2, kThrowOnError, new_js_object_type, ordinary_to_primitive_hint, store_origin, to_primitive_hint,
};
use crate::src::common::message_template::{MessageTemplate, MessageTemplateFromInt, message_template};
use crate::src::copies::base::logging::{
    CmpEQImpl_PropertyLocation_6aea, CmpNEImpl_State_State, base_CmpEQImpl_State_State_State_State_424_ec6b3,
};
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_PropertyDescriptor_e0e2f;
use crate::src::copies::lib::__optional::optional::{optional_Tagged_NativeContext, optional_Tagged_Object};
use crate::src::copies::lib::__utility::pair::{make_pair_3b93, make_pair_57ef, make_pair_9e6e, pair_8f24};
use crate::src::copies::lib::__vector::vector::vector_PropertyDescriptor;
use crate::src::date::date::DateCache;
use crate::src::execution::arguments::JavaScriptArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::static_roots::StaticReadOnlyRoot;
use crate::src::handles::handles::{
    DirectHandle_AccessorInfo, DirectHandle_AllocationSite, DirectHandle_DescriptorArray, DirectHandle_FixedArray,
    DirectHandle_FixedArrayBase, DirectHandle_GlobalDictionary, DirectHandle_HeapObject, DirectHandle_InterceptorInfo,
    DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSDate, DirectHandle_JSFunction,
    DirectHandle_JSGlobalObject, DirectHandle_JSGlobalProxy, DirectHandle_JSMessageObject, DirectHandle_JSObject,
    DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_NativeContext, DirectHandle_Number, DirectHandle_NumberDictionary,
    DirectHandle_Object, DirectHandle_PropertyArray, DirectHandle_PropertyCell, DirectHandle_PrototypeInfo,
    DirectHandle_PrototypeSharedClosureInfo, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, DirectHandle_SwissNameDictionary, DirectHandle_Symbol,
    DirectHandle_Union_FunctionTemplateInfo_Null, DirectHandle_WeakArrayList, DirectHandle_e0a8, HandleScope,
    Handle_FixedArray, Handle_JSAny, Handle_JSReceiver, Handle_Map, Handle_Object, Handle_SharedFunctionInfo,
    Handle_String_, Handle_WeakArrayList, Handle_fe3d, direct_handle_AllocationSite, direct_handle_GlobalDictionary,
    direct_handle_JSAny, direct_handle_JSCallable, direct_handle_Map, direct_handle_NameDictionary,
    direct_handle_NativeContext, direct_handle_NumberDictionary, direct_handle_Object,
    direct_handle_PrototypeSharedClosureInfo_Tagged_PrototypeSharedClosureInfo,
    direct_handle_Script_Tagged_Script_Isolate_ptr_140,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, handle_JSAny, handle_NativeContext,
    handle_Object, handle_ReadOnly_WeakArrayList, handle_String_, indirect_handle_JSFunction_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_FixedArray, MaybeDirectHandle_JSDate,
    MaybeDirectHandle_JSFunction, MaybeDirectHandle_JSObject, MaybeDirectHandle_JSPrototype, MaybeDirectHandle_Map,
    MaybeDirectHandle_Name, MaybeDirectHandle_NativeContext, MaybeDirectHandle_Object, MaybeHandle_JSAny,
    MaybeHandle_JSFunction, MaybeHandle_JSObject, MaybeHandle_NativeContext, MaybeHandle_Object,
    MaybeObjectDirectHandle, kNullMaybeHandle_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_1058, Cast_5106, Cast_66af, Cast_6962, Cast_6f04, Cast_9c00, Cast_AccessorInfo_Object_DirectHandle,
    Cast_AccessorPair_Object_DirectHandle, Cast_Cell_Object_Tagged, Cast_FixedArrayBase_21e7,
    Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedArray_ec10, Cast_FixedDoubleArray_e8c4,
    Cast_FixedDoubleArray_f578, Cast_GlobalDictionary_5f84, Cast_GlobalDictionary_c581, Cast_GlobalDictionary_d454,
    Cast_HeapNumber_Object_DirectHandle, Cast_HeapNumber_Object_Tagged, Cast_HeapNumber_b604, Cast_HeapObject_43a7,
    Cast_HeapObject_JSGlobalProxy_Tagged, Cast_HeapObject_JSPrototype_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSAny_Object_DirectHandle, Cast_JSAny_Object_Handle, Cast_JSAny_Object_MaybeHandle, Cast_JSAny_Object_Tagged,
    Cast_JSAny_ac83, Cast_JSArrayBuffer_JSReceiver, Cast_JSArray_JSObject, Cast_JSArray_JSObject_DirectHandle,
    Cast_JSArray_JSObject_Tagged, Cast_JSArray_JSReceiver_DirectHandle, Cast_JSBoundFunction_0686,
    Cast_JSBoundFunction_JSObject, Cast_JSBoundFunction_be18, Cast_JSDate_JSObject_MaybeHandle,
    Cast_JSDate_Object_Tagged, Cast_JSFunction_JSObject, Cast_JSFunction_JSReceiver_Tagged,
    Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Handle, Cast_JSFunction_Object_Tagged,
    Cast_JSFunction_d281, Cast_JSGlobalObject_459d, Cast_JSGlobalObject_JSObject, Cast_JSGlobalObject_JSObject_Tagged,
    Cast_JSGlobalObject_JSReceiver_Tagged, Cast_JSObject_HeapObject_Tagged, Cast_JSObject_JSAny_DirectHandle,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSObject_JSReceiver_Tagged, Cast_JSObject_Object_DirectHandle,
    Cast_JSObject_Object_Tagged, Cast_JSPrimitiveWrapper_JSObject, Cast_JSPrimitiveWrapper_JSReceiver,
    Cast_JSPrototype_Object_DirectHandle, Cast_JSProxy_JSReceiver_DirectHandle, Cast_JSProxy_JSReceiver_Tagged,
    Cast_JSReceiver_JSAny_DirectHandle, Cast_JSReceiver_JSObject_DirectHandle, Cast_JSReceiver_JSPrototype_Tagged,
    Cast_JSReceiver_JSReceiver_Tagged, Cast_JSReceiver_Object_DirectHandle, Cast_JSReceiver_Object_Tagged,
    Cast_JSRegExp_JSObject, Cast_JSTypedArray_JSObject_Tagged, Cast_JSTypedArray_a076, Cast_Map_HeapObject_Tagged,
    Cast_NameDictionary_89d9, Cast_NameDictionary_9df1, Cast_NameDictionary_HeapObject_Tagged, Cast_Name_Object_Tagged,
    Cast_NativeContext_Object_Tagged, Cast_NumberDictionary_16ea, Cast_Number_Object_Tagged,
    Cast_ObjectTemplateInfo_Object_Tagged, Cast_Object_Null_Handle, Cast_Object_Undefined_Handle,
    Cast_PropertyArray_53d6, Cast_PropertyArray_9e4e, Cast_PropertyArray_HeapObject_Tagged, Cast_PrototypeInfo_7e68,
    Cast_PrototypeInfo_Object_Tagged, Cast_SharedFunctionInfo_Object_Tagged, Cast_String__JSAny_Tagged,
    Cast_String__Name_Tagged, Cast_String__Object_Handle, Cast_String__Object_Tagged, Cast_String__String__Tagged,
    Cast_String__c240, Cast_Symbol_Name_DirectHandle, Cast_Symbol_Name_Tagged, Cast_WasmCustomMap_Map_Tagged,
    Cast_WeakArrayList_113e, Cast_WeakArrayList_Object_Handle, Cast_ba99, Cast_d283, Cast_e807, Cast_e94f, Cast_fe82,
    Is_JSArgumentsObject, Is_JSArray, Is_JSArrayBuffer, Is_JSArrayIterator, Is_JSDate, Is_JSGeneratorObject,
    Is_JSGlobalObject, Is_JSGlobalProxy, Is_JSMap, Is_JSMapIterator, Is_JSPrimitiveWrapper, Is_JSProxy, Is_JSRegExp,
    Is_JSSet, Is_JSSetIterator, Is_JSTypedArray, Is_JSWeakMap, Is_JSWeakSet, Is_WasmObject, Is_d493,
    TryCast_JSPrototype_Object_DirectHandle, TryCast_JSReceiver_JSPrototype_Tagged, TryCast_PrototypeInfo_7a39,
    TryCast_Script_HeapObject_Tagged, TryCast_String__Object_Tagged, UncheckedCast_JSAny_Object,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary_GlobalDictionary_1cb1, BaseNameDictionary_NameDictionary_b017, Dictionary_GlobalDictionary_84a6,
    Dictionary_NameDictionary_67b6, Dictionary_NumberDictionary_34b2, GlobalDictionary, NameDictionary,
    NumberDictionary,
};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, ElementsKindToString,
    FAST_SLOPPY_ARGUMENTS_ELEMENTS, FAST_STRING_WRAPPER_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    GetHoleyElementsKind, GetMoreGeneralElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS,
    HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS,
    INT8_ELEMENTS, IsDictionaryElementsKind, IsDoubleElementsKind, IsFastElementsKind, IsFrozenElementsKind,
    IsHoleyElementsKind, IsNonextensibleElementsKind, IsObjectElementsKind, IsSealedElementsKind,
    IsSloppyArgumentsElementsKind, IsSlowArgumentsElementsKind, IsSmiElementsKind, IsSmiOrObjectElementsKind,
    IsStringWrapperElementsKind, IsTransitionableFastElementsKind, IsTypedArrayOrRabGsabTypedArrayElementsKind,
    NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS,
    PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
    WASM_ARRAY_ELEMENTS,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, WeakArrayList};
use crate::src::objects::fixed_array_base::{FixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9, HashTable_NumberDictionary_b611,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo, IsAccessorPair, IsBigInt, IsFunctionTemplateInfo, IsGlobalDictionary,
    IsJSArgumentsObject_Tagged_HeapObject, IsJSArray_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSError_HeapObject_ptr, IsJSFunction,
    IsJSFunction_Tagged_HeapObject, IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy_Tagged_HeapObject,
    IsJSModuleNamespace, IsJSModuleNamespace_Tagged_HeapObject, IsJSObjectPrototype, IsJSObject_Tagged_HeapObject,
    IsJSProxy, IsJSProxy_Tagged_HeapObject, IsJSReceiver, IsJSTypedArray_Tagged_HeapObject, IsMap_Tagged_HeapObject,
    IsNumberDictionary_Tagged_HeapObject, IsPropertyArray_Tagged_HeapObject, IsPropertyDictionary,
    IsPropertyDictionary_Tagged_HeapObject, IsScript, IsSharedFunctionInfo, IsString, IsString_Tagged_HeapObject,
    IsSymbol, IsSymbol_Tagged_HeapObject, IsUninitializedHeapNumber, IsUninitializedHeapNumber_Tagged_HeapObject,
    IsWasmObject, IsWasmObject_Tagged_HeapObject, IsWeakArrayList,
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
    InstanceType, IsJSAPIObjectWithEmbedderSlots_InstanceType, IsJSApiObject_InstanceType,
    IsJSBoundFunction_InstanceType, IsJSFunction_InstanceType, IsJSGlobalProxy_InstanceType, IsJSObject, IsJSObjectMap,
    IsJSObjectWithEmbedderSlots_InstanceType, IsJSObject_InstanceType, IsJSProxy_InstanceType,
    IsJSSpecialApiObject_InstanceType, IsJSSpecialObject_InstanceType, IsJSWrappedFunction_InstanceType,
    JS_API_OBJECT_TYPE, JS_ARGUMENTS_OBJECT_TYPE, JS_ARRAY_BUFFER_TYPE, JS_ARRAY_CONSTRUCTOR_TYPE,
    JS_ARRAY_ITERATOR_PROTOTYPE_TYPE, JS_ARRAY_ITERATOR_TYPE, JS_ARRAY_TYPE, JS_ASYNC_DISPOSABLE_STACK_TYPE,
    JS_ASYNC_FROM_SYNC_ITERATOR_TYPE, JS_ASYNC_FUNCTION_OBJECT_TYPE, JS_ASYNC_GENERATOR_OBJECT_TYPE,
    JS_BOUND_FUNCTION_TYPE, JS_CLASS_CONSTRUCTOR_TYPE, JS_COLLATOR_TYPE, JS_CONTEXT_EXTENSION_OBJECT_TYPE,
    JS_DATA_VIEW_TYPE, JS_DATE_TIME_FORMAT_TYPE, JS_DATE_TYPE, JS_DEFERRED_MODULE_NAMESPACE_TYPE,
    JS_DETACHED_TYPED_ARRAY_TYPE, JS_DISPLAY_NAMES_TYPE, JS_DISPOSABLE_STACK_BASE_TYPE, JS_DURATION_FORMAT_TYPE,
    JS_ERROR_TYPE, JS_EXTERNAL_OBJECT_TYPE, JS_FINALIZATION_REGISTRY_TYPE, JS_FUNCTION_TYPE,
    JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE, JS_FUNCTION_WITH_PROTOTYPE_TYPE, JS_GENERATOR_OBJECT_TYPE,
    JS_GLOBAL_OBJECT_TYPE, JS_GLOBAL_PROXY_TYPE, JS_ITERATOR_CONCAT_HELPER_TYPE, JS_ITERATOR_DROP_HELPER_TYPE,
    JS_ITERATOR_FILTER_HELPER_TYPE, JS_ITERATOR_FLAT_MAP_HELPER_TYPE, JS_ITERATOR_MAP_HELPER_TYPE,
    JS_ITERATOR_PROTOTYPE_TYPE, JS_ITERATOR_TAKE_HELPER_TYPE, JS_ITERATOR_ZIP_HELPER_TYPE,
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
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakMap, JSWeakSet};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_iterator_helpers::{
    JSIteratorConcatHelper, JSIteratorDropHelper, JSIteratorFilterHelper, JSIteratorFlatMapHelper, JSIteratorMapHelper,
    JSIteratorTakeHelper, JSIteratorZipHelper, JSIteratorZipKeyedHelper,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::JSSegmentIterator;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, LookupIterator_Configuration, PropertyKey};
use crate::src::objects::map::{IsMetaMap, IsPrimitive, Map};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{IsUniqueName, Name, Symbol};
use crate::src::objects::object_predicates::{
    IsAnyObjectThatCanBeTrackedAsPrototype, IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject,
    IsJSObjectThatCanBeTrackedAsPrototype, IsNumber, IsShared, IsSmi_Tagged_Object,
};
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, ALLOW_CONVERTED_DOUBLE_ELEMENTS, ALLOW_COPIED_DOUBLE_ELEMENTS,
    CLEAR_INOBJECT_PROPERTIES, DONT_ALLOW_DOUBLE_ELEMENTS, EnforceDefineSemantics, EnsureElementsMode, GetShouldThrow,
    IsAccessCheckNeeded_Tagged_HeapObject, IsCallable, IsCustomElementsReceiverMap, IsSpecialReceiverMap,
    KEEP_INOBJECT_PROPERTIES, MakeEntryPair_DirectHandle_Object, Object, PropertyNormalizationMode, SKIP_WRITE_BARRIER,
    SPECIAL_TRANSITION, ShortPrint_StringStream_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode, enforce_define_semantics,
    kVariableSizeSentinel,
};
use crate::src::objects::objects_body_descriptors::JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor;
use crate::src::objects::oddball::IsBoolean;
use crate::src::objects::oddball_predicates::{
    IsNull, IsNullOrUndefined, IsNull_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
    IsUninitializedHole,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, FROZEN, FieldStorageLocation, NONE,
    ONLY_ENUMERABLE, PropertyAttributes, PropertyAttributesFromInt, PropertyCellType, PropertyConstness,
    PropertyDetails, PropertyFilter, PropertyKind, READ_ONLY, Representation, SEALED,
    kFirstInobjectPropertyOffsetBitCount, kMaxNumberOfDescriptors, property_cell_type, property_constness,
    property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::{PrototypeInfo, PrototypeUsers};
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::{FullObjectSlot, SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_3308, Tagged_803d, Tagged_AllocationSite, Tagged_FixedArray, Tagged_FixedArrayBase,
    Tagged_FixedDoubleArray, Tagged_GlobalDictionary, Tagged_HeapNumber, Tagged_HeapObject, Tagged_InterceptorInfo,
    Tagged_JSAny, Tagged_JSGlobalObject, Tagged_JSGlobalProxy, Tagged_JSObject, Tagged_JSReceiver, Tagged_Map,
    Tagged_MaybeObject, Tagged_Name, Tagged_NameDictionary, Tagged_NativeContext, Tagged_Number,
    Tagged_NumberDictionary, Tagged_Object, Tagged_PropertyArray, Tagged_PrototypeInfo,
    Tagged_PrototypeSharedClosureInfo, Tagged_Script, Tagged_Smi, Tagged_String_,
    Tagged_Union_Smi_FixedArray_Undefined, Tagged_Union_Smi_LoadHandler, Tagged_Union_Smi_WeakArrayList,
    Tagged_Union_StackTraceInfo_TheHole, Tagged_b0e7, Tagged_faf3,
};
use crate::src::objects::tagged_field::{
    TaggedField_JSAny, TaggedField_Object, TaggedField_Object_12, TaggedField_Object_16, TaggedMember_9463,
    TaggedMember_FixedArrayBase, TaggedMember_JSAny, TaggedMember_JSGlobalProxy, TaggedMember_JSReceiver,
    TaggedMember_Number, TaggedMember_Object, TaggedMember_Script, TaggedMember_Smi, TaggedMember_String_,
    TaggedMember_Union_Smi_SharedFunctionInfo, TaggedMember_Union_StackTraceInfo_TheHole, UnalignedDoubleMember,
};
use crate::src::objects::tagged_impl::ShortPrint_1_usize__IO_FILE_ptr;
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{
    ExternalPointerMember_18_57, InitExternalPointerField, ReadExternalPointerField,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{PrintF, PrintF__IO_FILE_ptr};
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmStackObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
};
use std::mem::offset_of;

impl JSObject {
    #[inline]
    pub unsafe fn elements(this: *const Self) -> Tagged_FixedArrayBase { (*this).elements_.load() }

    #[inline]
    pub unsafe fn elements_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_FixedArrayBase {
        TaggedMember_FixedArrayBase::Relaxed_Load(&raw const (*this).elements_)
    }

    #[inline]
    pub unsafe fn set_elements(this: *mut Self, value: Tagged_FixedArrayBase, mode: WriteBarrierMode) {
        TaggedMember_FixedArrayBase::Relaxed_Store(&raw mut (*this).elements_, &raw mut (*this).base.base, value, mode);
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn GetProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
    ) -> MaybeHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            name,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(&raw const it) {
            return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(LookupIterator::factory(
                &raw const it,
            )
                as *mut FactoryBase_Factory));
        }
        Object::GetProperty(&raw mut it, false)
    }

    #[inline]
    pub unsafe fn GetElement(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        index: u32,
    ) -> MaybeHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            index as usize,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(&raw const it) {
            return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(LookupIterator::factory(
                &raw const it,
            )
                as *mut FactoryBase_Factory));
        }
        Object::GetProperty(&raw mut it, false)
    }

    #[inline]
    pub unsafe fn GetDataProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
        allow_allocation: AllowAllocation,
    ) -> Handle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            name,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
        );
        if !LookupIterator::IsFound(&raw const it) {
            return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(LookupIterator::factory(
                &raw const it,
            )
                as *mut FactoryBase_Factory));
        }
        Self::GetDataProperty(&raw mut it, allow_allocation)
    }

    #[inline]
    pub unsafe fn GetPrototype(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_JSPrototype {
        let mut iter = rt::room!(PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            &raw mut iter,
            isolate,
            receiver,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NON_HIDDEN,
        );
        loop {
            if !PrototypeIterator::AdvanceFollowingProxies(&raw mut iter) {
                return MaybeDirectHandle_JSPrototype::new();
            }
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                break;
            }
        }
        MaybeDirectHandle_JSPrototype::new_JSPrototype(PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(
            &raw const iter,
        ))
    }

    #[inline]
    pub unsafe fn GetProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        name: *const i8,
    ) -> MaybeHandle_Object {
        let str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view::__Cr_new_i8_ptr_1bb49(name),
        ));
        Self::GetProperty_DirectHandle_Name(
            isolate,
            receiver,
            DirectHandle_Name::new_String__DirectHandle_String_(str_),
        )
    }

    #[inline]
    pub unsafe fn OwnPropertyKeys(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_FixedArray {
        MaybeDirectHandle_FixedArray::new_FixedArray_MaybeHandle_FixedArray(KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            object,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kConvertToString,
            false,
            false,
        ))
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn PrototypeHasNoElements(isolate: *mut Isolate, object: Tagged_JSObject) -> bool {
        let mut prototype = Cast_HeapObject_JSPrototype_Tagged(
            Map::prototype(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let null = roots.null_value().base.base;
        let empty_fixed_array = Tagged_FixedArrayBase::new_ReadOnly_FixedArray(roots.empty_fixed_array());
        let empty_slow_element_dictionary =
            Tagged_FixedArrayBase::new_ReadOnly_NumberDictionary(roots.empty_slow_element_dictionary());
        while prototype.base.op_ne_1_usize(null.base) {
            let map = HeapObject::map(prototype.op_arrow());
            if IsCustomElementsReceiverMap(map) {
                return false;
            }
            let elements =
                Self::elements(Cast_JSObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug()).op_arrow());
            if elements.base.base.op_ne_1_usize(empty_fixed_array.base.base)
                && elements.base.base.op_ne_1_usize(empty_slow_element_dictionary.base.base)
            {
                return false;
            }
            prototype =
                Cast_HeapObject_JSPrototype_Tagged(Map::prototype(map.op_arrow()), SourceLocation::CurrentIfDebug());
        }
        true
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn raw_properties_or_hash(this: *const Self) -> Tagged_1f9b { (*this).properties_or_hash_.load() }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash(this: *mut Self, value: Tagged_1f9b, mode: WriteBarrierMode) {
        TaggedMember_9463::store(&raw mut (*this).properties_or_hash_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn raw_properties_or_hash_RelaxedLoadTag(this: *const Self, tag: RelaxedLoadTag) -> Tagged_1f9b {
        TaggedMember_9463::Relaxed_Load(&raw const (*this).properties_or_hash_)
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash_RelaxedStoreTag(
        this: *mut Self,
        value: Tagged_1f9b,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9463::Relaxed_Store(&raw mut (*this).properties_or_hash_, this as *mut HeapObject, value, mode);
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn GetTransitionedElementsKind_CompressedObjectSlot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if current_kind == HOLEY_ELEMENTS {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = IsHoleyElementsKind(current_kind);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let end: CompressedObjectSlot = elements.base.op_add(count);
        while elements.base.op_lt(end.base) {
            let current: Tagged_Object = elements.op_deref();
            if current.base.op_eq_1_usize(the_hole.base) {
                is_holey = true;
                target_kind = GetHoleyElementsKind(target_kind);
            } else if IsUndefined(current) {
                if mode as i32 == ALLOW_CONVERTED_DOUBLE_ELEMENTS as i32 {
                    if IsSmiElementsKind(target_kind) {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    } else if target_kind == PACKED_DOUBLE_ELEMENTS {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if IsSmiElementsKind(target_kind) {
                        return HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            } else if !HeapObject::IsSmi_Object(current) {
                if mode as i32 == ALLOW_CONVERTED_DOUBLE_ELEMENTS as i32 && IsNumber(current) {
                    if IsSmiElementsKind(target_kind) {
                        if is_holey {
                            target_kind = HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return HOLEY_ELEMENTS;
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut elements.base);
        }
        target_kind
    }

    #[inline]
    pub unsafe fn GetTransitionedElementsKind_FullObjectSlot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if current_kind == HOLEY_ELEMENTS {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = IsHoleyElementsKind(current_kind);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let end: FullObjectSlot = elements.base.op_add(count);
        while elements.base.op_lt(end.base) {
            let current: Tagged_Object = elements.op_deref();
            if current.base.op_eq_1_usize(the_hole.base) {
                is_holey = true;
                target_kind = GetHoleyElementsKind(target_kind);
            } else if IsUndefined(current) {
                if mode as i32 == ALLOW_CONVERTED_DOUBLE_ELEMENTS as i32 {
                    if IsSmiElementsKind(target_kind) {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    } else if target_kind == PACKED_DOUBLE_ELEMENTS {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if IsSmiElementsKind(target_kind) {
                        return HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            } else if !HeapObject::IsSmi_Object(current) {
                if mode as i32 == ALLOW_CONVERTED_DOUBLE_ELEMENTS as i32 && IsNumber(current) {
                    if IsSmiElementsKind(target_kind) {
                        if is_holey {
                            target_kind = HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return HOLEY_ELEMENTS;
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            }
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut elements.base);
        }
        target_kind
    }

    #[inline]
    pub unsafe fn EnsureCanContainElements_CompressedObjectSlot(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        objects: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) {
        let current_kind = Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
        let target_kind =
            Self::GetTransitionedElementsKind_CompressedObjectSlot(isolate, current_kind, objects, count, mode);
        if target_kind != current_kind {
            Self::TransitionElementsKind(isolate, object, target_kind);
        }
    }

    #[inline]
    pub unsafe fn EnsureCanContainElements_FullObjectSlot(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        objects: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) {
        let current_kind = Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
        let target_kind = Self::GetTransitionedElementsKind_FullObjectSlot(isolate, current_kind, objects, count, mode);
        if target_kind != current_kind {
            Self::TransitionElementsKind(isolate, object, target_kind);
        }
    }

    #[inline]
    pub unsafe fn EnsureCanContainElements_DirectHandle_FixedArrayBase(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        elements: DirectHandle_FixedArrayBase,
        length: u32,
        mut mode: EnsureElementsMode,
    ) {
        let roots = GetReadOnlyRoots();
        if HeapObject::map(elements.op_arrow().op_arrow().op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne_1_usize(roots.fixed_double_array_map().base.base.base)
        {
            if mode as i32 == ALLOW_COPIED_DOUBLE_ELEMENTS as i32 {
                mode = DONT_ALLOW_DOUBLE_ELEMENTS;
            }
            let objects = TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
            );
            Self::EnsureCanContainElements_CompressedObjectSlot(isolate, object, objects, length, mode);
            return;
        }
        if Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow()) == HOLEY_SMI_ELEMENTS {
            Self::TransitionElementsKind(isolate, object, HOLEY_DOUBLE_ELEMENTS);
        } else if Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow()) == PACKED_SMI_ELEMENTS {
            let double_array = Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
            for i in 0..length {
                if FixedDoubleArray::is_the_hole(double_array.op_arrow().op_arrow().op_arrow(), i) {
                    Self::TransitionElementsKind(isolate, object, HOLEY_DOUBLE_ELEMENTS);
                    return;
                }
            }
            Self::TransitionElementsKind(isolate, object, PACKED_DOUBLE_ELEMENTS);
        }
    }

    #[inline]
    pub unsafe fn SetMapAndElements(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        new_map: DirectHandle_Map,
        value: DirectHandle_FixedArrayBase,
    ) {
        Self::MigrateToMap(isolate, object, new_map, 0);
        Self::set_elements(object.op_arrow().op_arrow().op_arrow(), value.op_deref(), UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn initialize_elements(this: *mut Self) {
        let elements = Map::GetInitialElements(HeapObject::map(&raw const (*this).base.base).op_arrow());
        Self::set_elements(this, elements, SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn GetIndexedInterceptor(this: *const Self) -> Tagged_InterceptorInfo {
        Map::GetIndexedInterceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn GetNamedInterceptor(this: *const Self) -> Tagged_InterceptorInfo {
        Map::GetNamedInterceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    // static
    #[inline]
    pub unsafe fn GetHeaderSize(map: Tagged_Map) -> i32 {
        // Check for the most common kind of JavaScript object before
        // falling into the generic switch. This speeds up the internal
        // field operations considerably on average.
        let instance_type = Map::instance_type(map.op_arrow());
        if instance_type == JS_OBJECT_TYPE {
            Self::kHeaderSize
        } else {
            Self::GetHeaderSize_InstanceType(instance_type)
        }
    }

    // static
    #[inline]
    pub unsafe fn GetEmbedderFieldsStartOffset_Tagged_Map(map: Tagged_Map) -> i32 {
        // Embedder fields are located after the object header.
        Self::GetHeaderSize(map)
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldsStartOffset(this: *mut Self) -> i32 {
        Self::GetEmbedderFieldsStartOffset_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    // static
    #[inline]
    pub unsafe fn MayHaveEmbedderFields_Tagged_Map(map: Tagged_Map) -> bool {
        let instance_type = Map::instance_type(map.op_arrow());
        // TODO(v8) It'd be nice if all objects with embedder data slots inherited
        // from JSObjectJSAPIObjectWithEmbedderSlotsWithEmbedderSlots, but this is
        // currently not possible due to instance_type constraints.
        IsJSObjectWithEmbedderSlots_InstanceType(instance_type)
            || IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type)
            || IsJSSpecialObject_InstanceType(instance_type)
    }

    #[inline]
    pub unsafe fn MayHaveEmbedderFields(this: *const Self) -> bool {
        Self::MayHaveEmbedderFields_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    // static
    #[inline]
    pub unsafe fn GetEmbedderFieldCount_Tagged_Map(map: Tagged_Map) -> i32 {
        // We inline some code from Map::instance_size and Map::GetInObjectProperties
        // here, to avoid reading the map's instance size field twice.
        // See https://crbug.com/355120682.
        let instance_size_in_words = Map::instance_size_in_words(map.op_arrow());
        let instance_size: i32 = instance_size_in_words.wrapping_shl(kTaggedSizeLog2 as u32);
        if instance_size == kVariableSizeSentinel {
            return 0;
        }
        // Embedder fields are located after the object header, whereas in-object
        // properties are located at the end of the object. We don't have to round up
        // the header size here because division by kEmbedderDataSlotSizeInTaggedSlots
        // will swallow potential padding in case of (kTaggedSize !=
        // kSystemPointerSize) anyway.
        let in_object_properties: i32 =
            instance_size_in_words.wrapping_sub(Map::GetInObjectPropertiesStartInWords(map.op_arrow()) as i32);
        instance_size
            .wrapping_sub(Self::GetEmbedderFieldsStartOffset_Tagged_Map(map))
            .wrapping_shr(kTaggedSizeLog2 as u32)
            .wrapping_sub(in_object_properties)
            / kEmbedderDataSlotSizeInTaggedSlots
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldCount(this: *const Self) -> i32 {
        Self::GetEmbedderFieldCount_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldOffset(this: *mut Self, index: i32) -> i32 {
        Self::GetEmbedderFieldsStartOffset(this).wrapping_add(kEmbedderDataSlotSize.wrapping_mul(index))
    }

    #[inline]
    pub unsafe fn GetEmbedderField(this: *mut Self, index: i32) -> Tagged_Object {
        EmbedderDataSlot::new(Tagged_JSObject::new_JSObject_ptr(this), index).load_tagged()
    }

    #[inline]
    pub unsafe fn SetEmbedderField_Tagged_Object(this: *mut Self, index: i32, value: Tagged_Object) {
        EmbedderDataSlot::store_tagged(Tagged_JSObject::new_JSObject_ptr(this), index, value);
    }

    #[inline]
    pub unsafe fn SetEmbedderField(this: *mut Self, index: i32, value: Tagged_Smi) {
        EmbedderDataSlot::store_smi(&mut EmbedderDataSlot::new(Tagged_JSObject::new_JSObject_ptr(this), index), value);
    }

    // static
    #[inline]
    pub unsafe fn IsDroppableApiObject(map: Tagged_Map) -> bool {
        let instance_type = Map::instance_type(map.op_arrow());
        IsJSApiObject_InstanceType(instance_type) || instance_type == JS_SPECIAL_API_OBJECT_TYPE
    }

    // Type system violation: the declared return type Tagged<JSAny> is incorrect.
    // Property slots can also hold non-JSAny values such as the Hole sentinel
    // (`uninitialized_value` during MigrateFastToFast) and class metadata Structs
    // (e.g. ClassPositions, AccessorPair, AccessorInfo). The legacy code
    // reinterpret-loaded the slot as JSAny without validation; callers dispatch
    // on the descriptor's PropertyKind to know what they actually got.
    // TODO(jgruber): Change this to return
    // Tagged<UnionOf<JSAny, Hole, ClassPositions, AccessorPair, AccessorInfo>>
    // (or Tagged<Object>) and update the ~50 callers to Cast<JSAny> (or
    // whatever narrower type they actually expect) at the use site.
    #[inline]
    pub unsafe fn RawFastPropertyAt(this: *const Self, index: FieldIndex) -> Tagged_JSAny {
        if index.is_inobject() {
            TaggedField_JSAny::Relaxed_Load(
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
                index.offset(),
            )
        } else {
            UncheckedCast_JSAny_Object(PropertyArray::get(
                JSReceiver::property_array(this as *const JSReceiver).op_arrow(),
                index.outobject_array_index(),
            ))
        }
    }

    #[inline]
    pub unsafe fn RawInobjectPropertyAt(
        this: *const Self,
        original_map: Tagged_Map,
        index: FieldIndex,
    ) -> optional_Tagged_Object {
        rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        // However, there is an additional danger. Sweeper threads may discover the
        // filler words and offer that space to the main thread for allocation. Should
        // a HeapNumber be allocated into that space while we're reading a property at
        // that location (from our out-of-date information), we risk interpreting a
        // double value as a pointer. This must be prevented.
        //
        // We do this by:
        //
        // a) Reading the map first
        // b) Reading the property with acquire semantics (but do not inspect it!)
        // c) Re-read the map with acquire semantics.
        //
        // Only if the maps match can the property be inspected. It may have a "wrong"
        // value, but it will be within the bounds of the objects instance size as
        // given by the map and it will be a valid Smi or object pointer.
        let maybe_tagged_object = TaggedField_Object::Acquire_Load(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            index.offset(),
        );
        if original_map
            .base
            .base
            .op_ne_1_usize(HeapObject::map_AcquireLoadTag(&raw const (*this).base.base, kAcquireLoad).base.base)
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(maybe_tagged_object)
    }

    #[inline]
    pub unsafe fn RawFastInobjectPropertyAtPut(
        this: *mut Self,
        index: FieldIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        let offset: i32 = index.offset();
        TaggedField_Object::Relaxed_Store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base, offset),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn FastPropertyAtPut(this: *mut Self, index: FieldIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        if index.is_inobject() {
            Self::RawFastInobjectPropertyAtPut(this, index, value, mode);
        } else {
            PropertyArray::set(
                JSReceiver::property_array(this as *const JSReceiver).op_arrow(),
                index.outobject_array_index(),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn WriteToField(
        this: *mut Self,
        descriptor: InternalIndex,
        details: PropertyDetails,
        value: Tagged_Object,
    ) {
        let index = FieldIndex::ForDetails(HeapObject::map(&raw const (*this).base.base), details);
        if details.representation().IsDouble() {
            let box_ = Cast_6962(Self::RawFastPropertyAt(this, index), SourceLocation::CurrentIfDebug());
            if IsUninitializedHole(value) {
                return;
            }
            // Manipulating the signaling NaN used for the hole and uninitialized
            // double field sentinel in C++, e.g. with base::bit_cast or
            // value()/set_value(), will change its value on ia32 (the x87 stack is used
            // to return values and stores to the stack silently clear the signalling
            // bit).
            let mut bits: usize = 0;
            if HeapObject::IsSmi_Object(value) {
                bits = bit_cast_usize_f64(&(Smi::ToInt(value) as f64));
            } else {
                bits = HeapNumber::value_as_bits(
                    Cast_HeapNumber_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
                );
            }
            if IsUninitializedHeapNumber_Tagged_HeapObject(box_.base) {
                UninitializedHeapNumber::set_value_as_bits(
                    Cast_e94f(box_, SourceLocation::CurrentIfDebug()).op_arrow(),
                    bits,
                );
                let isolate = Isolate::Current();
                HeapObject::set_map_safe_transition_no_write_barrier(
                    box_.base.op_arrow(),
                    isolate,
                    Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).heap_number_map()),
                    kRelaxedStore,
                );
            } else {
                HeapNumber::set_value_as_bits(
                    Cast_HeapNumber_b604(box_, SourceLocation::CurrentIfDebug()).op_arrow(),
                    bits,
                );
            }
        } else {
            Self::FastPropertyAtPut(this, index, value, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn GetInObjectPropertyOffset(this: *mut Self, index: i32) -> i32 {
        Map::GetInObjectPropertyOffset(HeapObject::map(&raw const (*this).base.base).op_arrow(), index)
    }

    #[inline]
    pub unsafe fn InObjectPropertyAtOffset(this: *mut Self, offset: i32) -> Tagged_Object {
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), offset)
    }

    #[inline]
    pub unsafe fn InObjectPropertyPutAtIndex(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) -> Tagged_Object {
        // Adjust for the number of properties stored in the object.
        Self::InObjectPropertyPutAtOffset(this, Self::GetInObjectPropertyOffset(this, index), value, mode)
    }

    #[inline]
    pub unsafe fn InObjectPropertyPutAtOffset(
        this: *mut Self,
        offset: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) -> Tagged_Object {
        TaggedField_Object::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), offset, value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base, offset),
            value,
            mode,
        );
        value
    }

    #[inline]
    pub unsafe fn InitializeBody(
        this: *mut Self,
        map: Tagged_Map,
        start_offset: i32,
        is_slack_tracking_in_progress: bool,
        new_js_object_type: NewJSObjectType,
    ) {
        let size = Map::instance_size(map.op_arrow()) as u32;
        let mut current_offset = start_offset as u32;
        let undefined_filler: u32 = StaticReadOnlyRoot::kUndefinedValue;
        let filler_map: u32 = StaticReadOnlyRoot::kOnePointerFillerMap;
        // Fills memory at current offset and moves forward the offset.
        let FillMemoryTaggedUntil =
            JSObject_InitializeBody_Lambda { this_: this, current_offset: &raw mut current_offset, size };
        if new_js_object_type != new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper
            && Self::MayHaveEmbedderFields_Tagged_Map(map)
        {
            let embedder_field_start = Self::GetEmbedderFieldsStartOffset_Tagged_Map(map) as u32;
            // Fill start with references to the undefined value object.
            JSObject_InitializeBody_Lambda::call(
                &raw const FillMemoryTaggedUntil,
                embedder_field_start,
                undefined_filler,
            );
            let mut i: i32 = 0;
            while i < Self::GetEmbedderFieldCount_Tagged_Map(map) {
                // TODO(v8): consider initializing embedded data slots with Smi::zero().
                EmbedderDataSlot::Initialize(
                    &mut EmbedderDataSlot::new(Tagged_JSObject::new_JSObject_ptr(this), i),
                    Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base),
                );
                current_offset = current_offset.wrapping_add(kEmbedderDataSlotSize as u32);
                i = i.wrapping_add(1);
            }
        }
        if is_slack_tracking_in_progress {
            let end_of_pre_allocated_offset: u32 =
                size.wrapping_sub(Map::UnusedPropertyFields(map.op_arrow()).wrapping_mul(kTaggedSize) as u32);
            // Fill pre allocated slots with references to the undefined value object.
            JSObject_InitializeBody_Lambda::call(
                &raw const FillMemoryTaggedUntil,
                end_of_pre_allocated_offset,
                undefined_filler,
            );
            // Fill the remainder with one word filler objects (ie just a map word)
            JSObject_InitializeBody_Lambda::call(&raw const FillMemoryTaggedUntil, size, filler_map);
        } else {
            JSObject_InitializeBody_Lambda::call(&raw const FillMemoryTaggedUntil, size, undefined_filler);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject_InitializeBody_Lambda {
    pub this_: *mut JSObject,
    pub current_offset: *mut u32,
    pub size: u32,
}

impl JSObject_InitializeBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, end_offset: u32, filler: u32) {
        // TODO(442989225): This loop should ideally be just a MemsetTagged().
        // Unfortunately, this currently results in performance regressions.
        while *(*this).current_offset < end_offset {
            Relaxed_Store_i32(
                HeapObject::ptr(&raw const (*(*this).this_).base.base)
                    .wrapping_add(*(*this).current_offset as usize)
                    .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
                filler as i32,
            );
            *(*this).current_offset = (*(*this).current_offset).wrapping_add(kTaggedSize as u32);
        }
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle_Object {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            value,
            attributes,
            Just_ShouldThrow_148(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle_Object::new(),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_Object_Handle(
        it: *mut LookupIterator,
        value: Handle_Object,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeHandle_Object {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            DirectHandle_Object::new_Object(value),
            attributes,
            Just_ShouldThrow_148(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle_Object::new(),
        )
        .IsEmpty()
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_Object::new_Object(value)
    }

    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_String__DirectHandle(
        it: *mut LookupIterator,
        value: DirectHandle_String_,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle_Object {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            attributes,
            Just_ShouldThrow_148(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle_Object::new(),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_String__DirectHandle_String_(value)
    }
}

impl JSExternalObject {
    #[inline]
    pub unsafe fn value(
        this: *const Self,
        isolate: IsolateForSandbox,
        tag_range: ExternalPointerTagRange,
    ) -> *mut rt::c_void {
        // Accessors take a runtime tag / tag_range (callers pick it dynamically
        // based on v8::External tag values); ExternalPointerMember's template
        // member variants require compile-time tags, so route through the
        // field_address-based free functions instead.
        let result = ReadExternalPointerField(
            ExternalPointerMember_18_57::storage_address(&raw const (*this).value_),
            isolate,
            tag_range,
        );
        result as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn init_value(
        this: *mut Self,
        isolate: IsolateForSandbox,
        tag: ExternalPointerTag,
        initial_value: *mut rt::c_void,
    ) {
        InitExternalPointerField(
            this as usize,
            ExternalPointerMember_18_57::storage_address(&raw const (*this).value_),
            isolate,
            tag,
            initial_value as usize,
        );
    }
}

impl JSStringIterator {
    #[inline]
    pub unsafe fn set_string(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).string_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).index_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn set_sync_iterator(this: *mut Self, value: Tagged_JSReceiver, mode: WriteBarrierMode) {
        TaggedMember_JSReceiver::store(&raw mut (*this).sync_iterator_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).next_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_JSAny { (*this).value_.load() }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_JSAny, mode: WriteBarrierMode) {
        TaggedMember_JSAny::store(&raw mut (*this).value_, &raw mut (*this).base.base.base.base, value, mode);
    }
}

impl JSDate {
    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 { UnalignedDoubleMember::value(&raw const (*this).value_) }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, v: f64) { UnalignedDoubleMember::set_value(&raw mut (*this).value_, v); }

    #[inline]
    pub unsafe fn set_year(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).year_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> Tagged_Number { (*this).year_.load() }

    #[inline]
    pub unsafe fn month(this: *const Self) -> Tagged_Number { (*this).month_.load() }

    #[inline]
    pub unsafe fn set_month(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).month_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> Tagged_Number { (*this).day_.load() }

    #[inline]
    pub unsafe fn set_day(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).day_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_weekday(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).weekday_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn weekday(this: *const Self) -> Tagged_Number { (*this).weekday_.load() }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> Tagged_Number { (*this).hour_.load() }

    #[inline]
    pub unsafe fn set_hour(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).hour_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn min(this: *const Self) -> Tagged_Number { (*this).min_.load() }

    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).min_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn sec(this: *const Self) -> Tagged_Number { (*this).sec_.load() }

    #[inline]
    pub unsafe fn set_sec(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).sec_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn cache_stamp(this: *const Self) -> Tagged_Number { (*this).cache_stamp_.load() }

    #[inline]
    pub unsafe fn set_cache_stamp(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).cache_stamp_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSMessageObject {
    #[inline]
    pub unsafe fn DidEnsureSourcePositionsAvailable(this: *const Self) -> bool {
        Self::shared_info(this).base.op_eq_1_usize(Smi::zero().base)
    }

    // static
    #[inline]
    pub unsafe fn EnsureSourcePositionsAvailable(isolate: *mut Isolate, message: DirectHandle_JSMessageObject) {
        if !Self::DidEnsureSourcePositionsAvailable(message.op_arrow().op_arrow().op_arrow()) {
            Self::InitializeSourcePositions(isolate, message);
        }
    }

    #[inline]
    pub unsafe fn GetStartPosition(this: *const Self) -> i32 { Self::start_position(this) }

    #[inline]
    pub unsafe fn GetEndPosition(this: *const Self) -> i32 { Self::end_position(this) }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> MessageTemplate { MessageTemplateFromInt(Self::raw_type(this)) }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: MessageTemplate) { Self::set_raw_type(this, value); }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Tagged_Object { (*this).shared_info_.load().base }

    #[inline]
    pub unsafe fn set_shared_info(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_SharedFunctionInfo::store(
            &raw mut (*this).shared_info_,
            &raw mut (*this).base.base.base,
            Cast_e807(value, SourceLocation::CurrentIfDebug()),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> Tagged_Smi { (*this).bytecode_offset_.load() }

    #[inline]
    pub unsafe fn set_bytecode_offset(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_Smi::store(
            &raw mut (*this).bytecode_offset_,
            &raw mut (*this).base.base.base,
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position_.load().value() }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).start_position_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_.load().value() }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).end_position_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn error_level(this: *const Self) -> i32 { (*this).error_level_.load().value() }

    #[inline]
    pub unsafe fn set_error_level(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).error_level_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).message_type_.load().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).message_type_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn argument(this: *const Self) -> Tagged_Object { (*this).argument_.load() }

    #[inline]
    pub unsafe fn set_argument(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).argument_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged_Script { (*this).script_.load() }

    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged_Script, mode: WriteBarrierMode) {
        TaggedMember_Script::store(&raw mut (*this).script_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> Tagged_Union_StackTraceInfo_TheHole { (*this).stack_trace_.load() }

    #[inline]
    pub unsafe fn set_stack_trace(this: *mut Self, value: Tagged_Union_StackTraceInfo_TheHole, mode: WriteBarrierMode) {
        TaggedMember_Union_StackTraceInfo_TheHole::store(
            &raw mut (*this).stack_trace_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        let kind = Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow());
        kind
    }

    #[inline]
    pub unsafe fn GetElementsAccessor(this: *const Self) -> *mut ElementsAccessor {
        ElementsAccessor::ForKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasObjectElements(this: *const Self) -> bool { IsObjectElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasSmiElements(this: *const Self) -> bool { IsSmiElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasSmiOrObjectElements(this: *const Self) -> bool {
        IsSmiOrObjectElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasDoubleElements(this: *const Self) -> bool { IsDoubleElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasHoleyElements(this: *const Self) -> bool { IsHoleyElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasFastElements(this: *const Self) -> bool { IsFastElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasDictionaryElements(this: *const Self) -> bool {
        IsDictionaryElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasPackedElements(this: *const Self) -> bool { Self::GetElementsKind(this) == PACKED_ELEMENTS }

    #[inline]
    pub unsafe fn HasSlowArgumentsElements(this: *const Self) -> bool {
        IsSlowArgumentsElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasSloppyArgumentsElements(this: *const Self) -> bool {
        IsSloppyArgumentsElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasStringWrapperElements(this: *const Self) -> bool {
        IsStringWrapperElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasFastStringWrapperElements(this: *const Self) -> bool {
        Self::GetElementsKind(this) == FAST_STRING_WRAPPER_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasSlowStringWrapperElements(this: *const Self) -> bool {
        Self::GetElementsKind(this) == SLOW_STRING_WRAPPER_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasTypedArrayOrRabGsabTypedArrayElements(this: *const Self) -> bool {
        Map::has_typed_array_or_rab_gsab_typed_array_elements(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn HasFixedBigInt64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == BIGINT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedBigUint64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == BIGUINT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt8Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT8_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint8ClampedElements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT8_CLAMPED_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint8Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT8_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasNamedInterceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn HasIndexedInterceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn global_proxy(this: *const Self) -> Tagged_JSGlobalProxy { (*this).global_proxy_.load() }

    #[inline]
    pub unsafe fn set_global_proxy(this: *mut Self, value: Tagged_JSGlobalProxy, mode: WriteBarrierMode) {
        TaggedMember_JSGlobalProxy::store(
            &raw mut (*this).global_proxy_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_proxy_for_api(this: *const Self) -> Tagged_JSGlobalProxy {
        (*this).global_proxy_for_api_.load()
    }

    #[inline]
    pub unsafe fn set_global_proxy_for_api(this: *mut Self, value: Tagged_JSGlobalProxy, mode: WriteBarrierMode) {
        TaggedMember_JSGlobalProxy::store(
            &raw mut (*this).global_proxy_for_api_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_dictionary(this: *const Self, p1: AcquireLoadTag) -> Tagged_GlobalDictionary {
        Cast_GlobalDictionary_d454(
            TaggedMember_9463::Acquire_Load(&raw const (*this).base.base.base.base.properties_or_hash_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_global_dictionary(
        this: *mut Self,
        value: Tagged_GlobalDictionary,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9463::Release_Store(
            &raw mut (*this).base.base.base.base.properties_or_hash_,
            &raw mut (*this).base.base.base.base.base,
            Tagged_1f9b::new_FixedArrayBase(Cast_FixedArrayBase_21e7(value, SourceLocation::CurrentIfDebug())),
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_global_proxy(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_JSGlobalProxy_Tagged((*this).global_proxy_.load(), SourceLocation::CurrentIfDebug())
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn element_dictionary(this: *const Self) -> Tagged_NumberDictionary {
        Cast_NumberDictionary_16ea(Self::elements(this), SourceLocation::CurrentIfDebug())
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn initialize_properties(this: *mut Self, isolate: *mut Isolate) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).op_arrow()) {
            TaggedMember_9463::store_no_write_barrier(
                &raw mut (*this).properties_or_hash_,
                Tagged_1f9b::new_ReadOnly_NameDictionary(roots.empty_property_dictionary()),
            );
        } else {
            TaggedMember_9463::store_no_write_barrier(
                &raw mut (*this).properties_or_hash_,
                Tagged_1f9b::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
            );
        }
    }

    #[inline]
    pub unsafe fn HasFastProperties(this: *const Self) -> bool {
        let properties_or_hash_obj = Self::raw_properties_or_hash_RelaxedLoadTag(this, kRelaxedLoad);
        !Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).op_arrow())
    }

    #[inline]
    pub unsafe fn property_dictionary(this: *const Self) -> Tagged_NameDictionary {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::IsSmi_92a9(prop) {
            return Tagged_NameDictionary::new_ReadOnly_NameDictionary(GetReadOnlyRoots().empty_property_dictionary());
        }
        Cast_NameDictionary_9df1(prop, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn property_array(this: *const Self) -> Tagged_PropertyArray {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::IsSmi_92a9(prop)
            || prop.base.base.op_eq_1_usize(GetReadOnlyRoots().empty_fixed_array().base.base.base)
        {
            return Tagged_PropertyArray::new_ReadOnly_PropertyArray(GetReadOnlyRoots().empty_property_array());
        }
        Cast_PropertyArray_9e4e(prop, SourceLocation::CurrentIfDebug())
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn EnsureWritableFastElements(isolate: *mut Isolate, object: DirectHandle_JSObject) {
        let raw_elems = Cast_FixedArray_FixedArrayBase_Tagged(
            Self::elements(object.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        if HeapObject::map(&raw const (*raw_elems.op_arrow()).base.base.base)
            .base
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
        {
            Self::MakeElementsWritable(isolate, object);
        }
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn GetCreationContext(this: *const Self) -> optional_Tagged_NativeContext {
        let meta_map = HeapObject::map(HeapObject::map(this as *const HeapObject).op_arrow() as *const HeapObject);
        if !IsMetaMap(meta_map) {
            return optional_Tagged_NativeContext::new_Tagged_NativeContext_0(Self::GetCreationContext_Slow(
                HeapObject::map(this as *const HeapObject),
            ));
        }
        let maybe_native_context = Map::native_context_or_null(meta_map.op_arrow());
        if IsNull(maybe_native_context) {
            return optional_Tagged_NativeContext::new();
        }
        optional_Tagged_NativeContext::new_Tagged_NativeContext_0(Cast_NativeContext_Object_Tagged(
            maybe_native_context,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetCreationContext_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle_NativeContext {
        let mut maybe_context = Self::GetCreationContext(this);
        if !maybe_context.base.base.base.base.base.has_value() {
            return MaybeDirectHandle_NativeContext::new();
        }
        MaybeDirectHandle_NativeContext::new_NativeContext_DirectHandle_NativeContext(direct_handle_NativeContext(
            *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn HasProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
    ) -> Maybe_bool {
        Self::HasPropertyOrElement(isolate, object, {
            let mut v_1 = rt::room!(PropertyKey);
            PropertyKey::ctor_DirectHandle(&raw mut v_1, isolate, name);
            v_1
        })
    }

    #[inline]
    pub unsafe fn HasElement(isolate: *mut Isolate, object: DirectHandle_JSReceiver, index: u32) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            index as usize,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::DEFAULT,
        );
        Self::HasProperty(&raw mut it)
    }

    #[inline]
    pub unsafe fn HasPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        key: PropertyKey,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            key,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::DEFAULT,
        );
        Self::HasProperty(&raw mut it)
    }

    #[inline]
    pub unsafe fn HasOwnProperty(isolate: *mut Isolate, object: DirectHandle_JSReceiver, index: usize) -> Maybe_bool {
        if IsJSObject_Tagged_HeapObject(object.op_deref().base) {
            let mut it = rt::room!(LookupIterator);
            LookupIterator::ctor_DirectHandle_JSAny(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
                index,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
                LookupIterator::OWN,
            );
            return Self::HasProperty(&raw mut it);
        }
        let attributes = Self::GetOwnPropertyAttributes(isolate, object, index);
        if attributes.IsEmpty() {
            return Nothing_bool();
        }
        Just_bool_148(Maybe_PropertyAttributes::FromJust(&raw const attributes) as i32 != ABSENT as i32)
    }

    #[inline]
    pub unsafe fn GetPropertyAttributes_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
    ) -> Maybe_PropertyAttributes {
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            key,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::DEFAULT,
        );
        Self::GetPropertyAttributes(&raw mut it)
    }

    #[inline]
    pub unsafe fn GetOwnPropertyAttributes_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
    ) -> Maybe_PropertyAttributes {
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            key,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::OWN,
        );
        Self::GetPropertyAttributes(&raw mut it)
    }

    #[inline]
    pub unsafe fn GetOwnPropertyAttributes(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        index: usize,
    ) -> Maybe_PropertyAttributes {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            index,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::OWN,
        );
        Self::GetPropertyAttributes(&raw mut it)
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Tagged_NativeContext {
        *optional_Tagged_NativeContext::__Cr_op_deref_69cb1(&mut JSReceiver::GetCreationContext(
            &raw const (*this).base.base.base.base,
        ))
    }

    #[inline]
    pub unsafe fn IsDetached(this: *mut Self) -> bool {
        JSGlobalProxy::IsDetachedFrom(
            Self::global_proxy(this).op_arrow(),
            Tagged_JSGlobalObject::new_JSGlobalObject_ptr(this),
        )
    }
}

impl JSGlobalProxy {
    #[inline]
    pub unsafe fn IsDetachedFrom(this: *const Self, global: Tagged_JSGlobalObject) -> bool {
        Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow())
            .base
            .base
            .op_ne_1_usize(global.base.base)
    }

    #[inline]
    pub unsafe fn IsDetached(this: *const Self) -> bool {
        // Currently we expect a non-detached global proxy to have a non-null
        // hidden prototype.
        let is_detached = IsNull_Tagged_HeapObject(
            Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow()).base,
        );
        is_detached
    }

    #[inline]
    pub unsafe fn SizeWithEmbedderFields(embedder_field_count: i32) -> i32 {
        Self::kHeaderSize.wrapping_add(embedder_field_count.wrapping_mul(kEmbedderDataSlotSize))
    }
}

impl JSIteratorResult {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_12::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kValueOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_Object {
        let value =
            TaggedField_Object_12::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0);
        value
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> Tagged_Object {
        let value =
            TaggedField_Object_16::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0);
        value
    }

    #[inline]
    pub unsafe fn set_done(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_16::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kDoneOffset as i32),
            value,
            mode,
        );
    }
}

impl JSUint8ArraySetFromResult {
    #[inline]
    pub unsafe fn set_read(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_12::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kReadOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_written(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_16::store(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kWrittenOffset as i32),
            value,
            mode,
        );
    }
}

// If the fast-case backing storage takes up much more memory than a dictionary
// backing storage would, the object should have slow elements.
// static
#[inline]
pub unsafe fn ShouldConvertToSlowElements(used_elements: u32, new_capacity: u32) -> bool {
    let size_threshold: u32 = NumberDictionary::kPreferFastElementsSizeFactor
        .wrapping_mul(HashTableBase::ComputeCapacity(used_elements))
        .wrapping_mul(HashTable_NumberDictionary_b611::kEntrySize as u32);
    size_threshold <= new_capacity
}

#[inline]
pub unsafe fn ShouldConvertToSlowElements_Tagged_JSObject(
    object: Tagged_JSObject,
    capacity: u32,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    if index < capacity {
        *new_capacity = capacity;
        return false;
    }
    if index.wrapping_sub(capacity) >= JSObject::kMaxGap {
        return true;
    }
    *new_capacity = JSObject::NewElementsCapacity(index.wrapping_add(1));
    if *new_capacity <= JSObject::kMaxUncheckedOldFastElementsLength as u32
        || (*new_capacity <= JSObject::kMaxUncheckedFastElementsLength as u32
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(object.base))
    {
        return false;
    }
    ShouldConvertToSlowElements(JSObject::GetFastElementsUsage(object.op_arrow()), *new_capacity)
}

impl JSReceiver {
    // static
    pub unsafe fn HasProperty(it: *mut LookupIterator) -> Maybe_bool {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::JSPROXY => {
                        return JSProxy::HasProperty(
                            LookupIterator::isolate(it),
                            LookupIterator::GetHolder_JSProxy(it),
                            LookupIterator::GetName(it),
                        );
                    }
                    LookupIterator::WASM_OBJECT => break 'next,
                    LookupIterator::INTERCEPTOR => {
                        let result = JSObject::GetPropertyAttributesWithInterceptor(it);
                        if result.IsNothing() {
                            return Nothing_bool();
                        }
                        if Maybe_PropertyAttributes::FromJust(&raw const result) as i32 != ABSENT as i32 {
                            return Just_bool_148(true);
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        let result = JSObject::GetPropertyAttributesWithFailedAccessCheck(it);
                        if result.IsNothing() {
                            return Nothing_bool();
                        }
                        return Just_bool_148(
                            Maybe_PropertyAttributes::FromJust(&raw const result) as i32 != ABSENT as i32,
                        );
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        // TypedArray out-of-bounds access.
                        return Just_bool_148(false);
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder_JSDeferredModuleNamespace(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate__ = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate__) {
                                return Maybe_bool::new_NullMaybeType(kNullMaybe);
                            }
                        }
                        JSModuleNamespace::MaybeCountMissingDefaultWithStarExport(it);
                        break 'next;
                    }
                    LookupIterator::ACCESSOR | LookupIterator::DATA => return Just_bool_148(true),
                    LookupIterator::NOT_FOUND => return Just_bool_148(false),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    // static
    pub unsafe fn HasOwnProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
    ) -> Maybe_bool {
        if IsJSModuleNamespace_Tagged_HeapObject(object.op_deref().base) {
            let mut desc = PropertyDescriptor::new();
            return Self::GetOwnPropertyDescriptor_Isolate_ptr(
                isolate,
                object,
                DirectHandle_Object::new_Name_DirectHandle_Name(name),
                &raw mut desc,
            );
        }
        if IsJSObject_Tagged_HeapObject(object.op_deref().base) {
            let mut key = rt::room!(PropertyKey);
            PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
                key,
                LookupIterator::OWN,
            );
            return Self::HasProperty(&raw mut it);
        }
        let attributes = Self::GetOwnPropertyAttributes_DirectHandle_Name(isolate, object, name);
        if attributes.IsEmpty() {
            return Nothing_bool();
        }
        Just_bool_148(Maybe_PropertyAttributes::FromJust(&raw const attributes) as i32 != ABSENT as i32)
    }

    pub unsafe fn GetDataProperty(it: *mut LookupIterator, allow_allocation: AllowAllocation) -> Handle_Object {
        loop {
            'next: {
                let on_1 = LookupIterator::state(it);
                match on_1 {
                    LookupIterator::INTERCEPTOR
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK | LookupIterator::JSPROXY => {
                        if on_1 == LookupIterator::ACCESS_CHECK {
                            // Support calling this method without an active context, but refuse
                            // access to access-checked objects in that case.
                            if !Isolate::context(LookupIterator::isolate(it)).base.is_null()
                                && LookupIterator::HasAccess(it)
                            {
                                break 'next;
                            }
                        }
                        LookupIterator::NotFound(it);
                        return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            LookupIterator::isolate(it),
                        )
                            as *mut FactoryBase_Factory));
                    }
                    LookupIterator::WASM_OBJECT => break 'next,
                    LookupIterator::ACCESSOR => {
                        let accessors = LookupIterator::GetAccessors(it);
                        // Special handling for AccessorInfo, which behaves like a data
                        // property. Skip it when interrupt-handler side effects are disallowed
                        // (during non-kAnyEffect interrupts, where optimized code assumes no
                        // heap writes): even kHasNoSideEffect getters (JS-observable
                        // side-effect free) can mutate V8-internal object/map state — such as
                        // lazy FunctionPrototypeGetter, replace_on_access reconfiguring the
                        // holder, or error construction migrating slow Error prototypes when a
                        // getter throws (e.g. TDZ ModuleNamespaceEntryGetter).
                        if *AllowAllocation::to_bool_ref(&raw const allow_allocation)
                            && AllowSideEffectsInInterruptHandler::IsAllowed(LookupIterator::isolate(it))
                            && IsAccessorInfo(accessors.op_deref())
                        {
                            let info =
                                Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                            if AccessorInfo::getter_side_effect_type(info.op_arrow().op_arrow().op_arrow())
                                == side_effect_type::kHasNoSideEffect
                            {
                                let mut try_catch = rt::room!(TryCatch);
                                TryCatch::ctor(
                                    &raw mut try_catch,
                                    LookupIterator::isolate(it) as *mut crate::include::v8_isolate::Isolate,
                                );
                                let _try_catch = rt::guard(&raw mut try_catch);
                                TryCatch::SetVerbose(&raw mut try_catch, false);
                                TryCatch::SetCaptureMessage(&raw mut try_catch, false);
                                let mut result = Handle_Object::new();
                                if Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(it, info)
                                    .ToHandle_Object(&raw mut result)
                                {
                                    return result;
                                }
                            }
                        }
                        LookupIterator::NotFound(it);
                        return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            LookupIterator::isolate(it),
                        )
                            as *mut FactoryBase_Factory));
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            LookupIterator::isolate(it),
                        )
                            as *mut FactoryBase_Factory));
                    }
                    LookupIterator::DATA => return LookupIterator::GetDataValue(it, allow_allocation),
                    LookupIterator::NOT_FOUND => {
                        return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                            LookupIterator::isolate(it),
                        )
                            as *mut FactoryBase_Factory));
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        let ns = LookupIterator::GetHolder_JSModuleNamespace(it);
                        if IsJSDeferredModuleNamespace_Tagged_HeapObject(ns.op_deref().base)
                            && JSDeferredModuleNamespace::TriggersEvaluation(it)
                        {
                            LookupIterator::NotFound(it);
                            return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                                Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase_Factory,
                            ));
                        }
                        break 'next;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    // static
    pub unsafe fn TryGetDataProperty(it: *mut LookupIterator) -> MaybeHandle_Object {
        let isolate = LookupIterator::isolate(it);
        let allow_side_effects = AllowSideEffectsInInterruptHandler::IsAllowed(isolate);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        return MaybeHandle_Object::new();
                    }
                    LookupIterator::INTERCEPTOR | LookupIterator::JSPROXY => return MaybeHandle_Object::new(),
                    LookupIterator::WASM_OBJECT => break 'next,
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            return MaybeHandle_Object::new();
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESSOR => {
                        if !allow_side_effects {
                            return MaybeHandle_Object::new();
                        }
                        // Only AccessorInfos can behave like data properties. Getters of
                        // AccessorPairs are never called, not even API functions declared
                        // side-effect free, as script can install them on arbitrary objects.
                        let accessors = LookupIterator::GetAccessors(it);
                        if !IsAccessorInfo(accessors.op_deref()) {
                            return MaybeHandle_Object::new();
                        }
                        let info = Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                        if AccessorInfo::getter_side_effect_type(info.op_arrow().op_arrow().op_arrow())
                            != side_effect_type::kHasNoSideEffect
                        {
                            return MaybeHandle_Object::new();
                        }
                        let mut try_catch = rt::room!(TryCatch);
                        TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                        let _try_catch = rt::guard(&raw mut try_catch);
                        TryCatch::SetVerbose(&raw mut try_catch, false);
                        TryCatch::SetCaptureMessage(&raw mut try_catch, false);
                        let mut result = Handle_Object::new();
                        if !Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(it, info)
                            .ToHandle_Object(&raw mut result)
                        {
                            return MaybeHandle_Object::new();
                        }
                        return MaybeHandle_Object::new_Object(result);
                    }
                    LookupIterator::DATA => {
                        if !allow_side_effects {
                            let value = LookupIterator::GetDataValue(it, AllowAllocation::new(true));
                            if IsSharedFunctionInfo(value.op_deref()) {
                                return MaybeHandle_Object::new();
                            }
                            return MaybeHandle_Object::new_Object(value);
                        }
                        // Unlike GetDataValue(), this also instantiates lazy closures.
                        return Object::GetProperty(it, false);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIterator::NOT_FOUND => {
                        return MaybeHandle_Object::new();
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    // static
    pub unsafe fn HasInPrototypeChain(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        proto: DirectHandle_Object,
    ) -> Maybe_bool {
        let mut iter = rt::room!(PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            &raw mut iter,
            isolate,
            object,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NULL,
        );
        loop {
            if !PrototypeIterator::AdvanceFollowingProxies(&raw mut iter) {
                return Nothing_bool();
            }
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return Just_bool_148(false);
            }
            if PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(&raw const iter)
                .is_identical_to_Object(proto)
            {
                return Just_bool_148(true);
            }
        }
    }
}

pub unsafe fn CheckIsExtensibleWithPrivate(it: *mut LookupIterator, should_throw: Maybe_ShouldThrow) -> Maybe_bool {
    let receiver = LookupIterator::GetStoreTarget_JSReceiver(it);
    let isolate = LookupIterator::isolate(it);
    let disallowed_message: MessageTemplate =
        if Name::IsPrivateBrand(LookupIterator::GetName(it).op_arrow().op_arrow().op_arrow()) {
            message_template::kDefineDisallowedPrivateMethod
        } else {
            message_template::kDefineDisallowed
        };
    if IsJSProxy_Tagged_HeapObject(receiver.op_deref().base) {
        let proxy = Cast_JSProxy_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        if !JSProxy::IsRevoked(proxy.op_arrow().op_arrow().op_arrow()) {
            let handler = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
                Cast_JSReceiver_JSPrototype_Tagged(
                    JSProxy::handler(proxy.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let trap = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                handler,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::isExtensible_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                AllowAllocation::new(false),
            ));
            if !IsNullOrUndefined(trap.op_deref()) {
                Isolate::CountUsage(
                    isolate,
                    crate::include::v8_isolate::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap,
                );
            }
        }
        if (*v8_flags.p()).js_nonextensible_applies_to_private.to_bool() {
            // PrivateFieldAdd / InitializeInstanceElements:
            // If ? IsExtensible(O) is false, throw a TypeError exception.
            let is_extensible = JSProxy::IsExtensible(proxy);
            if is_extensible.IsEmpty() {
                return Nothing_bool();
            }
            if !Maybe_bool::FromJust_const(&raw const is_extensible) {
                if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                    return Just_bool_148(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Name(
                                Isolate::factory(isolate),
                                disallowed_message,
                                LookupIterator::GetName(it),
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Nothing_bool();
                }
            }
            // Calling JSProxy::IsExtensible invokes user JavaScript (the
            // isExtensible trap), which can re-entrantly install private fields
            // or mutate the proxy. Restart the iterator to verify that the
            // private field was not added during the trap.
            LookupIterator::Restart(it);
        }
        return Just_bool_148(true);
    }
    let receiver_map = HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject);
    if Map::is_extensible(receiver_map.op_arrow()) {
        return Just_bool_148(true);
    }
    if LookupIterator::state(it) as i32 == LookupIterator::NOT_FOUND as i32 {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kExtendingNonExtensibleWithPrivate);
    }
    if (*v8_flags.p()).js_nonextensible_applies_to_private.to_bool() {
        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
            return Just_bool_148(false);
        } else {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Name(
                        Isolate::factory(isolate),
                        disallowed_message,
                        LookupIterator::GetName(it),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Nothing_bool();
        }
    }
    Just_bool_148(true)
}

impl JSReceiver {
    // static
    pub unsafe fn CheckPrivateNameStore(it: *mut LookupIterator, is_define: bool) -> Maybe_bool {
        let isolate = LookupIterator::isolate(it);
        let name_string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__c240(
                Symbol::description(
                    Cast_Symbol_Name_DirectHandle(LookupIterator::GetName(it), SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::MODULE_NAMESPACE
                    | LookupIterator::TRANSITION
                    | LookupIterator::INTERCEPTOR
                    | LookupIterator::JSPROXY
                    | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIterator::ACCESSOR
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            if Isolate::ReportFailedAccessCheck(
                                isolate,
                                Cast_JSObject_JSAny_DirectHandle(
                                    LookupIterator::GetReceiver(it),
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            )
                            .IsEmpty()
                            {
                                return Nothing_bool();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    LookupIterator::DATA | LookupIterator::NOT_FOUND => {
                        if is_define {
                            if CheckIsExtensibleWithPrivate(it, Nothing_ShouldThrow()).IsEmpty() {
                                return Nothing_bool();
                            }
                            if LookupIterator::state(it) as i32 == LookupIterator::DATA as i32 {
                                let reinit_message: MessageTemplate = if Name::IsPrivateBrand(
                                    LookupIterator::GetName(it).op_arrow().op_arrow().op_arrow(),
                                ) {
                                    message_template::kInvalidPrivateBrandReinitialization
                                } else {
                                    message_template::kInvalidPrivateFieldReinitialization
                                };
                                if GetShouldThrow(isolate, Nothing_ShouldThrow()) as i32 == kDontThrow as i32 {
                                    return Just_bool_148(false);
                                } else {
                                    Isolate::Throw(
                                        isolate,
                                        Tagged_Object::new_TaggedImpl_1_usize(
                                            Factory::NewTypeError_DirectHandle_Name(
                                                Isolate::factory(isolate),
                                                reinit_message,
                                                LookupIterator::GetName(it),
                                            )
                                            .op_deref()
                                            .base
                                            .base,
                                        ),
                                        std::ptr::null_mut::<MessageLocation>(),
                                        false,
                                    );
                                    return Nothing_bool();
                                }
                            }
                            return Just_bool_148(true);
                        }
                        if LookupIterator::state(it) as i32 == LookupIterator::DATA as i32 {
                            return Just_bool_148(true);
                        }
                        if GetShouldThrow(isolate, Nothing_ShouldThrow()) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kInvalidPrivateMemberWrite,
                                        name_string,
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }
}

pub unsafe fn HasExcludedProperty(
    excluded_properties: Vector_DirectHandle_Object,
    search_element: DirectHandle_Object,
) -> bool {
    // TODO(gsathya): Change this to be a hashtable.
    for object in rt::values(excluded_properties.begin(), excluded_properties.end()) {
        if Object::SameValue(search_element.op_deref(), object.op_deref()) {
            return true;
        }
    }
    false
}

pub unsafe fn FastAssign(
    isolate: *mut Isolate,
    target: DirectHandle_JSReceiver,
    source: DirectHandle_Object,
    mode: PropertiesEnumerationMode,
    excluded_properties: Vector_DirectHandle_Object,
    use_set: bool,
) -> Maybe_bool {
    // Non-empty strings are the only non-JSReceivers that need to be handled
    // explicitly by Object.assign.
    if !IsJSReceiver(source.op_deref()) {
        return Just_bool_148(
            !IsString(source.op_deref())
                || String_::length(
                    Cast_String__Object_Tagged(source.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ) == 0,
        );
    }
    // If the target is deprecated, the object will be updated on first store. If
    // the source for that store equals the target, this will invalidate the
    // cached representation of the source. Preventively upgrade the target.
    // Do this on each iteration since any property load could cause deprecation.
    if Map::is_deprecated(HeapObject::map(target.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow()) {
        JSObject::MigrateInstance(
            isolate,
            Cast_JSObject_JSReceiver_DirectHandle(target, SourceLocation::CurrentIfDebug()),
        );
    }
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(Cast_JSReceiver_Object_Tagged(source.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
            as *const HeapObject),
        isolate,
    );
    if !IsJSObjectMap(map.op_deref()) {
        return Just_bool_148(false);
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
        return Just_bool_148(false);
    }
    let from = Cast_JSObject_Object_DirectHandle(source, SourceLocation::CurrentIfDebug());
    if JSObject::elements(from.op_arrow().op_arrow().op_arrow())
        .base
        .base
        .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        return Just_bool_148(false);
    }
    rt::check!(
        use_set || !target.is_identical_to_JSObject_DirectHandle_JSObject(from),
        V8_Fatal,
        c"!use_set implies !target.is_identical_to(from)"
    );
    let mut stable: bool = true;
    // Process symbols last and only do that if we found symbols.
    let mut has_symbol: bool = false;
    let mut process_symbol_only: bool = false;
    loop {
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let _inner_scope = rt::scoped(HandleScope::new(isolate));
                // The descriptor array is not cached on purpose since it has to stay in
                // sync with map->instance_descriptors to avoid it from being pruned.
                let next_key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        i,
                    ),
                    isolate,
                );
                if mode as i32 == kEnumerationOrder as i32 {
                    if IsSymbol_Tagged_HeapObject(next_key.op_deref().base) {
                        has_symbol = true;
                        if !process_symbol_only {
                            break 'next;
                        }
                    } else if process_symbol_only {
                        break 'next;
                    }
                }
                let mut prop_value = DirectHandle_Object::new();
                // Directly decode from the descriptor array if |from| did not change
                // shape.
                if stable {
                    let details = DescriptorArray::GetDetails(
                        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        i,
                    );
                    if !details.IsEnumerable() {
                        break 'next;
                    }
                    if details.kind() == property_kind::kData {
                        let _cmp = CmpEQImpl_PropertyLocation_6aea(details.location(), property_location::kField);
                        rt::check!(_cmp, V8_Fatal, c"details.location() == PropertyLocation::kField");
                        let representation: Representation = details.representation();
                        let index = FieldIndex::ForDetails(map.op_deref(), details);
                        prop_value = DirectHandle_Object::new_JSAny(JSObject::FastPropertyAt(
                            isolate,
                            from,
                            representation,
                            index,
                        ));
                    } else {
                        let mut it = rt::room!(LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                            &raw mut it,
                            isolate,
                            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(from),
                            next_key,
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        if !Object::GetProperty(&raw mut it, false)
                            .To_Object_DirectHandle_Object_ptr(&raw mut prop_value)
                        {
                            return Maybe_bool::new_NullMaybeType(kNullMaybe);
                        }
                        stable = HeapObject::map(&raw const (*from.op_arrow().op_arrow().op_arrow()).base.base)
                            .base
                            .base
                            .op_eq_1_usize(map.op_deref().base.base);
                    }
                } else {
                    // If the map did change, do a slower lookup. We are still guaranteed
                    // that the object has a simple shape, and that the key is a name.
                    let mut it = rt::room!(LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                        &raw mut it,
                        isolate,
                        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(from),
                        next_key,
                        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(from),
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    if !LookupIterator::IsFound(&raw const it) {
                        break 'next;
                    }
                    if !LookupIterator::IsEnumerable(&raw const it) {
                        break 'next;
                    }
                    if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut prop_value) {
                        return Maybe_bool::new_NullMaybeType(kNullMaybe);
                    }
                }
                if use_set {
                    // The lookup will walk the prototype chain, so we have to be careful
                    // to treat any key correctly for any receiver/holder.
                    let mut key = rt::room!(PropertyKey);
                    PropertyKey::ctor_DirectHandle(&raw mut key, isolate, next_key);
                    let mut it = rt::room!(LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                        &raw mut it,
                        isolate,
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
                        key,
                        LookupIterator::DEFAULT,
                    );
                    let result = Object::SetProperty(
                        &raw mut it,
                        prop_value,
                        store_origin::kNamed,
                        Just_ShouldThrow_148(kThrowOnError),
                    );
                    if result.IsNothing() {
                        return result;
                    }
                    if stable {
                        stable = HeapObject::map(&raw const (*from.op_arrow().op_arrow().op_arrow()).base.base)
                            .base
                            .base
                            .op_eq_1_usize(map.op_deref().base.base);
                    }
                } else {
                    // No element indexes should get here or the exclusion check may
                    // yield false negatives for type mismatch.
                    if !excluded_properties.empty()
                        && HasExcludedProperty(
                            excluded_properties,
                            DirectHandle_Object::new_Name_DirectHandle_Name(next_key),
                        )
                    {
                        break 'next;
                    }
                    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, target, next_key, prop_value, Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, target, next_key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if mode as i32 == kEnumerationOrder as i32 {
            if process_symbol_only || !has_symbol {
                return Just_bool_148(true);
            }
            if has_symbol {
                process_symbol_only = true;
            }
        } else {
            return Just_bool_148(true);
        }
    }
}

impl JSReceiver {
    // static
    pub unsafe fn SetOrCopyDataProperties(
        isolate: *mut Isolate,
        target: DirectHandle_JSReceiver,
        source: DirectHandle_Object,
        mode: PropertiesEnumerationMode,
        excluded_properties: Vector_DirectHandle_Object,
        use_set: bool,
    ) -> Maybe_bool {
        let fast_assign = FastAssign(isolate, target, source, mode, excluded_properties, use_set);
        if fast_assign.IsNothing() {
            return Nothing_bool();
        }
        if Maybe_bool::FromJust_const(&raw const fast_assign) {
            return Just_bool_148(true);
        }
        let from: DirectHandle_JSReceiver =
            Object::ToObject_Object_DirectHandle(isolate, source, std::ptr::null::<i8>()).ToHandleChecked();
        // 3b. Let keys be ? from.[[OwnPropertyKeys]]().
        let mut keys = DirectHandle_FixedArray::new();
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            from,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kKeepNumbers,
            false,
            false,
        )
        .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if !Self::HasFastProperties(from.op_arrow().op_arrow().op_arrow())
            && Self::HasFastProperties(target.op_arrow().op_arrow().op_arrow())
        {
            let target_instance_type = Map::instance_type(
                HeapObject::map(target.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            );
            if IsJSObject_InstanceType(target_instance_type)
                && !IsJSGlobalProxy_InstanceType(target_instance_type)
                && !(IsJSSpecialApiObject_InstanceType(target_instance_type)
                    && !Self::GetCreationContext(target.op_arrow().op_arrow().op_arrow())
                        .base
                        .base
                        .base
                        .base
                        .base
                        .has_value())
            {
                // Convert to slow properties if we're guaranteed to overflow the number
                // of descriptors.
                let mut source_length: i32 = 0;
                if IsJSGlobalObject_Tagged_HeapObject(from.op_deref().base) {
                    source_length = Dictionary_GlobalDictionary_84a6::NumberOfEnumerableProperties(
                        &raw mut (*JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSReceiver_Tagged(from.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            kAcquireLoad,
                        )
                        .op_arrow())
                        .base
                        .base,
                    );
                } else {
                    source_length = Dictionary_NameDictionary_67b6::NumberOfEnumerableProperties(
                        &raw mut (*Self::property_dictionary(from.op_arrow().op_arrow().op_arrow()).op_arrow())
                            .base
                            .base,
                    );
                }
                if source_length > kMaxNumberOfDescriptors {
                    JSObject::NormalizeProperties(
                        isolate,
                        Cast_JSObject_JSReceiver_DirectHandle(target, SourceLocation::CurrentIfDebug()),
                        CLEAR_INOBJECT_PROPERTIES,
                        source_length,
                        c"Copying data properties".as_ptr(),
                    );
                }
            }
        }
        // 4. Repeat for each element nextKey of keys in List order,
        let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..keys_len {
            let next_key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                isolate,
            );
            if !excluded_properties.empty() && HasExcludedProperty(excluded_properties, next_key) {
                continue;
            }
            // 4a i. Let desc be ? from.[[GetOwnProperty]](nextKey).
            let mut desc = PropertyDescriptor::new();
            let found = Self::GetOwnPropertyDescriptor_Isolate_ptr(isolate, from, next_key, &raw mut desc);
            if found.IsNothing() {
                return Nothing_bool();
            }
            // 4a ii. If desc is not undefined and desc.[[Enumerable]] is true, then
            if Maybe_bool::FromJust_const(&raw const found) && PropertyDescriptor::enumerable(&raw const desc) {
                // 4a ii 1. Let propValue be ? Get(from, nextKey).
                let mut prop_value = DirectHandle_Object::new();
                if !Runtime::GetObjectProperty(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(from),
                    next_key,
                    DirectHandle_JSAny::new(),
                    std::ptr::null_mut::<bool>(),
                )
                .To_Object(&raw mut prop_value)
                {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
                if use_set {
                    // 4c ii 2. Let status be ? Set(to, nextKey, propValue, true).
                    let mut status = DirectHandle_Object::new();
                    if !Runtime::SetObjectProperty(
                        isolate,
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(target),
                        next_key,
                        prop_value,
                        store_origin::kMaybeKeyed,
                        Just_ShouldThrow_148(kThrowOnError),
                    )
                    .To_Object(&raw mut status)
                    {
                        return Maybe_bool::new_NullMaybeType(kNullMaybe);
                    }
                } else {
                    // 4a ii 2. Perform ! CreateDataProperty(target, nextKey, propValue).
                    let mut key = rt::room!(PropertyKey);
                    PropertyKey::ctor_Object_DirectHandle(&raw mut key, isolate, next_key);
                    rt::check!(Maybe_bool::FromJust(&mut Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(isolate, target, key, prop_value, Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, target, key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn class_name(this: *mut Self) -> Tagged_String_ {
        let roots = GetReadOnlyRoots();
        if Is_d493(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Function_string());
        }
        if Is_JSArgumentsObject(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Arguments_string());
        }
        if Is_JSArray(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Array_string());
        }
        if Is_JSArrayBuffer(this as *const HeapObject) {
            if *SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(
                Cast_JSArrayBuffer_JSReceiver(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.SharedArrayBuffer_string());
            }
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.ArrayBuffer_string());
        }
        if Is_JSArrayIterator(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.ArrayIterator_string());
        }
        if Is_JSDate(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Date_string());
        }
        if IsJSError_HeapObject_ptr(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Error_string());
        }
        if Is_JSGeneratorObject(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Generator_string());
        }
        if Is_JSMap(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Map_string());
        }
        if Is_JSMapIterator(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.MapIterator_string());
        }
        if Is_JSProxy(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                if Map::is_callable(HeapObject::map(this as *const HeapObject).op_arrow()) {
                    roots.Function_string()
                } else {
                    roots.Object_string()
                },
            );
        }
        if Is_JSRegExp(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.RegExp_string());
        }
        if Is_JSSet(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.Set_string());
        }
        if Is_JSSetIterator(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.SetIterator_string());
        }
        if Is_JSTypedArray(this as *const HeapObject) {
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT8_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Uint8Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT8_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Int8Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT16_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Uint16Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT16_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Int16Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT32_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Uint32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT32_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Int32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == BIGUINT64_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.BigUint64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == BIGINT64_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.BigInt64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT8_CLAMPED_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Uint8ClampedArray_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT32_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Float32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT64_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Float64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT16_ELEMENTS {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Float16Array_string());
            }
        }
        if Is_JSPrimitiveWrapper(this as *const HeapObject) {
            let value = JSPrimitiveWrapper::value(
                Cast_JSPrimitiveWrapper_JSReceiver(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base;
            if IsBoolean(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Boolean_string());
            }
            if IsString(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.String_string());
            }
            if IsNumber(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Number_string());
            }
            if IsBigInt(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.BigInt_string());
            }
            if IsSymbol(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Symbol_string());
            }
            if IsScript(value) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Script_string());
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if Is_JSWeakMap(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.WeakMap_string());
        }
        if Is_JSWeakSet(this as *const HeapObject) {
            return Tagged_String_::new_ReadOnly_InternalizedString(roots.WeakSet_string());
        }
        if IsShared(Tagged_Object::new_HeapObject_ptr(this as *const HeapObject)) {
            if Is_WasmObject(this as *const HeapObject) {
                return Tagged_String_::new_ReadOnly_InternalizedString(roots.Object_string());
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Tagged_String_::new_ReadOnly_InternalizedString(roots.Object_string())
    }
}

pub unsafe fn GetConstructorHelper(isolate: *mut Isolate, receiver: DirectHandle_JSReceiver) -> pair_8f24 {
    // If the object was instantiated simply with base == new.target, the
    // constructor on the map provides the most accurate name.
    // Don't provide the info for prototypes, since their constructors are
    // reclaimed and replaced by Object in OptimizeAsPrototype.
    if !IsJSProxy_Tagged_HeapObject(receiver.op_deref().base)
        && Map::new_target_is_base(
            HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        )
        && !Map::is_prototype_map(
            HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        )
    {
        let maybe_constructor = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Map::GetConstructor(
                HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            ),
            isolate,
        );
        if IsJSFunction(maybe_constructor.op_deref()) {
            let constructor = Cast_JSFunction_Object_DirectHandle(maybe_constructor, SourceLocation::CurrentIfDebug());
            let name = JSFunction::GetDebugName(isolate, constructor, AllowAllocation::new(false));
            if String_::length(name.op_arrow().op_arrow().op_arrow()) != 0
                && !String_::Equals(
                    name.op_arrow().op_arrow().op_arrow(),
                    Tagged_String_::new_ReadOnly_InternalizedString(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).Object_string(),
                    ),
                )
            {
                return pair_8f24::new_235d(make_pair_3b93(
                    indirect_handle_JSFunction_Isolate_ptr(constructor, isolate),
                    name,
                ));
            }
        } else if IsFunctionTemplateInfo(maybe_constructor.op_deref()) {
            let function_template = Cast_fe82(maybe_constructor, SourceLocation::CurrentIfDebug());
            if !IsUndefined_Tagged_HeapObject(
                FunctionTemplateInfo::class_name(function_template.op_arrow().op_arrow().op_arrow()).base,
            ) {
                return pair_8f24::new_c70d(make_pair_9e6e(
                    MaybeHandle_JSFunction::new(),
                    handle_String_(
                        Cast_String__c240(
                            FunctionTemplateInfo::class_name(function_template.op_arrow().op_arrow().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ),
                ));
            }
        }
    }
    let mut is_hidden_prototype: bool = false;
    {
        let mut it = rt::room!(PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            &raw mut it,
            isolate,
            receiver,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NULL,
        );
        while !PrototypeIterator::IsAtEnd(&raw const it) {
            {
                let current = PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const it);
                let mut it_to_string_tag = rt::room!(LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                    &raw mut it_to_string_tag,
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    DirectHandle_Name::new_Symbol(FactoryBase_Factory::to_string_tag_symbol(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(current),
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                let maybe_to_string_tag =
                    JSReceiver::GetDataProperty(&raw mut it_to_string_tag, AllowAllocation::new(false));
                if IsString(maybe_to_string_tag.op_deref()) {
                    return pair_8f24::new_c70d(make_pair_9e6e(
                        MaybeHandle_JSFunction::new(),
                        Cast_String__Object_Handle(maybe_to_string_tag, SourceLocation::CurrentIfDebug()),
                    ));
                }
                // If current object is a hidden prototype then the most accurate name
                // is the class name of its constructor's template.
                if is_hidden_prototype {
                    let maybe_constructor = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                        Map::GetConstructor(
                            HeapObject::map(current.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
                        ),
                        isolate,
                    );
                    if IsFunctionTemplateInfo(maybe_constructor.op_deref()) {
                        let function_template = Cast_fe82(maybe_constructor, SourceLocation::CurrentIfDebug());
                        if !IsUndefined_Tagged_HeapObject(
                            FunctionTemplateInfo::class_name(function_template.op_arrow().op_arrow().op_arrow()).base,
                        ) {
                            return pair_8f24::new_c70d(make_pair_9e6e(
                                MaybeHandle_JSFunction::new(),
                                handle_String_(
                                    Cast_String__c240(
                                        FunctionTemplateInfo::class_name(
                                            function_template.op_arrow().op_arrow().op_arrow(),
                                        ),
                                        SourceLocation::CurrentIfDebug(),
                                    ),
                                    isolate,
                                ),
                            ));
                        }
                    }
                }
                // Consider the following example:
                //
                //   function A() {}
                //   function B() {}
                //   B.prototype = new A();
                //   B.prototype.constructor = B;
                //
                // The constructor name for `B.prototype` must yield "A", so we don't take
                // "constructor" into account for the receiver itself, but only starting
                // on the prototype chain.
                if !receiver.is_identical_to_JSReceiver(current) {
                    let mut it_constructor = rt::room!(LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                        &raw mut it_constructor,
                        isolate,
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(current),
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    let maybe_constructor =
                        JSReceiver::GetDataProperty(&raw mut it_constructor, AllowAllocation::new(false));
                    if IsJSFunction(maybe_constructor.op_deref()) {
                        let constructor =
                            Cast_JSFunction_Object_Handle(maybe_constructor, SourceLocation::CurrentIfDebug());
                        let name = SharedFunctionInfo::DebugName(
                            isolate,
                            direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                                JSFunction::shared(constructor.op_arrow().op_arrow()),
                                isolate,
                            ),
                            AllowAllocation::new(false),
                        );
                        if String_::length(name.op_arrow().op_arrow()) != 0
                            && !String_::Equals(
                                name.op_arrow().op_arrow(),
                                Tagged_String_::new_ReadOnly_InternalizedString(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate).Object_string(),
                                ),
                            )
                        {
                            return pair_8f24::new_3378(make_pair_57ef(constructor, name));
                        }
                    }
                }
                is_hidden_prototype = IsJSGlobalProxy_Tagged_HeapObject(current.op_deref().base);
            }
            PrototypeIterator::AdvanceIgnoringProxies(&raw mut it);
        }
    }
    pair_8f24::new_c70d(make_pair_9e6e(
        MaybeHandle_JSFunction::new(),
        handle_String_(JSReceiver::class_name(receiver.op_arrow().op_arrow().op_arrow()), isolate),
    ))
}

impl JSReceiver {
    // static
    pub unsafe fn GetConstructor(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_JSFunction {
        GetConstructorHelper(isolate, receiver).first
    }

    // static
    pub unsafe fn GetConstructorName(isolate: *mut Isolate, receiver: DirectHandle_JSReceiver) -> DirectHandle_String_ {
        GetConstructorHelper(isolate, receiver).second
    }

    // static
    pub unsafe fn GetCreationContext_Slow(map: Tagged_Map) -> Tagged_NativeContext {
        WasmCustomMap::native_context_for_wrapper(
            Cast_WasmCustomMap_Map_Tagged(map, SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }

    // static
    pub unsafe fn GetFunctionRealm(receiver: DirectHandle_JSReceiver) -> MaybeDirectHandle_NativeContext {
        let isolate = Isolate::Current();
        // This is implemented as a loop because it's possible to construct very
        // long chains of bound functions or proxies where a recursive implementation
        // would run out of stack space.
        let mut current: Tagged_JSReceiver = receiver.op_deref();
        loop {
            'next: {
                let instance_type =
                    Map::instance_type(HeapObject::map(current.op_arrow() as *const HeapObject).op_arrow());
                if IsJSProxy_InstanceType(instance_type) {
                    let proxy = Cast_JSProxy_JSReceiver_Tagged(current, SourceLocation::CurrentIfDebug());
                    if JSProxy::IsRevoked(proxy.op_arrow()) {
                        let isolate__ = isolate;
                        Isolate::Throw(
                            isolate__,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_Handle_String_(
                                    Isolate::factory(isolate__),
                                    message_template::kProxyRevoked,
                                    FactoryBase_Factory::NewStringFromAsciiChecked(
                                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                        c"GetFunctionRealm".as_ptr(),
                                        allocation_type::kYoung,
                                    ),
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle_NativeContext::new_NullMaybeType(kNullMaybe);
                    }
                    current = Cast_JSReceiver_JSPrototype_Tagged(
                        JSProxy::target(proxy.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    break 'next;
                }
                if IsJSFunction_InstanceType(instance_type) {
                    let function = Cast_JSFunction_JSReceiver_Tagged(current, SourceLocation::CurrentIfDebug());
                    return MaybeDirectHandle_NativeContext::new_NativeContext_DirectHandle_NativeContext(
                        direct_handle_NativeContext(JSFunction::native_context(function.op_arrow()), isolate),
                    );
                }
                if IsJSBoundFunction_InstanceType(instance_type) {
                    let function = Cast_JSBoundFunction_0686(current, SourceLocation::CurrentIfDebug());
                    Tagged_JSReceiver::op_assign_JSCallable(
                        &raw mut current,
                        JSBoundFunction::bound_target_function(function.op_arrow()),
                    );
                    break 'next;
                }
                if IsJSWrappedFunction_InstanceType(instance_type) {
                    let function = Cast_6f04(current, SourceLocation::CurrentIfDebug());
                    Tagged_JSReceiver::op_assign_JSCallable(
                        &raw mut current,
                        JSWrappedFunction::wrapped_target_function(function.op_arrow()),
                    );
                    break 'next;
                }
                let object = Cast_JSObject_JSReceiver_Tagged(current, SourceLocation::CurrentIfDebug());
                return Self::GetCreationContext_Isolate_ptr(object.op_arrow() as *const Self, isolate);
            }
        }
    }

    // static
    pub unsafe fn GetContextForMicrotask(mut receiver: DirectHandle_JSReceiver) -> MaybeHandle_NativeContext {
        let isolate = Isolate::Current();
        while IsJSBoundFunction_Tagged_HeapObject(receiver.op_deref().base)
            || IsJSProxy_Tagged_HeapObject(receiver.op_deref().base)
        {
            if IsJSBoundFunction_Tagged_HeapObject(receiver.op_deref().base) {
                receiver = DirectHandle_JSReceiver::new_JSCallable(direct_handle_JSCallable(
                    JSBoundFunction::bound_target_function(
                        Cast_JSBoundFunction_be18(receiver, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    ),
                    isolate,
                ));
            } else if IsJSProxy_Tagged_HeapObject(receiver.op_deref().base) {
                let target = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_TaggedImpl_1_usize(
                        JSProxy::target(
                            Cast_JSProxy_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug())
                                .op_arrow()
                                .op_arrow()
                                .op_arrow(),
                        )
                        .base
                        .base,
                    ),
                    isolate,
                );
                if !IsJSReceiver(target.op_deref()) {
                    return MaybeHandle_NativeContext::new();
                }
                receiver = Cast_JSReceiver_Object_DirectHandle(target, SourceLocation::CurrentIfDebug());
            } else {
                return MaybeHandle_NativeContext::new_NativeContext(handle_NativeContext(
                    Context::native_context(
                        JSGeneratorObject::context(
                            Cast_66af(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                        )
                        .op_arrow(),
                    ),
                    isolate,
                ));
            }
        }
        if !IsJSFunction_Tagged_HeapObject(receiver.op_deref().base) {
            return MaybeHandle_NativeContext::new();
        }
        MaybeHandle_NativeContext::new_NativeContext(handle_NativeContext(
            JSFunction::native_context(
                Cast_JSFunction_d281(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        ))
    }

    pub unsafe fn GetPropertyAttributes(it: *mut LookupIterator) -> Maybe_PropertyAttributes {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::JSPROXY => return JSProxy::GetPropertyAttributes(it),
                    LookupIterator::WASM_OBJECT => return Just_PropertyAttributes(ABSENT),
                    LookupIterator::INTERCEPTOR => {
                        let result = JSObject::GetPropertyAttributesWithInterceptor(it);
                        if result.IsNothing() {
                            return result;
                        }
                        if Maybe_PropertyAttributes::FromJust(&raw const result) as i32 != ABSENT as i32 {
                            return result;
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        return JSObject::GetPropertyAttributesWithFailedAccessCheck(it);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => return Just_PropertyAttributes(ABSENT),
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder_JSDeferredModuleNamespace(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate__ = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate__) {
                                return Maybe_PropertyAttributes::new_NullMaybeType(kNullMaybe);
                            }
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESSOR => {
                        if IsJSModuleNamespace(LookupIterator::GetHolder_Object(it).op_deref()) {
                            return JSModuleNamespace::GetPropertyAttributes(it);
                        } else {
                            return Just_PropertyAttributes(LookupIterator::property_attributes(it));
                        }
                    }
                    LookupIterator::DATA => return Just_PropertyAttributes(LookupIterator::property_attributes(it)),
                    LookupIterator::NOT_FOUND => return Just_PropertyAttributes(ABSENT),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }
}

pub unsafe fn SetHashAndUpdateProperties(properties: Tagged_3308, hash: i32) -> Tagged_1f9b {
    let roots = GetReadOnlyRoots();
    if properties.base.base.op_eq_1_usize(roots.empty_fixed_array().base.base.base)
        || properties.base.base.op_eq_1_usize(roots.empty_property_array().base.base.base)
        || properties.base.base.op_eq_1_usize(roots.empty_property_dictionary().base.base.base)
        || properties.base.base.op_eq_1_usize(roots.empty_swiss_property_dictionary().base.base.base)
    {
        return Tagged_1f9b::new_Smi(Smi::FromInt(hash));
    }
    if IsPropertyArray_Tagged_HeapObject(properties.base) {
        PropertyArray::SetHash(Cast_PropertyArray_53d6(properties, SourceLocation::CurrentIfDebug()).op_arrow(), hash);
        return Tagged_1f9b::new_5fe9(properties);
    }
    if IsGlobalDictionary(properties.base) {
        BaseNameDictionary_GlobalDictionary_1cb1::SetHash(
            Cast_GlobalDictionary_c581(properties, SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut BaseNameDictionary_GlobalDictionary_1cb1,
            hash,
        );
        return Tagged_1f9b::new_5fe9(properties);
    }
    BaseNameDictionary_NameDictionary_b017::SetHash(
        Cast_NameDictionary_89d9(properties, SourceLocation::CurrentIfDebug()).op_arrow()
            as *mut BaseNameDictionary_NameDictionary_b017,
        hash,
    );
    Tagged_1f9b::new_5fe9(properties)
}

pub unsafe fn GetIdentityHashHelper(object: Tagged_JSReceiver) -> i32 {
    let properties = JSReceiver::raw_properties_or_hash(object.op_arrow());
    if IsSmi_Tagged_Object(properties.base) {
        return Smi::ToInt(properties.base);
    }
    let mut properties_object = Cast_HeapObject_43a7(properties, SourceLocation::CurrentIfDebug());
    let properties_object_map = HeapObject::map_word_RelaxedLoadTag(properties_object.op_arrow(), kRelaxedLoad);
    if properties_object_map.IsForwardingAddress() {
        properties_object = properties_object_map.ToForwardingAddress(properties_object);
    }
    if IsPropertyArray_Tagged_HeapObject(properties_object) {
        return PropertyArray::Hash(
            Cast_PropertyArray_HeapObject_Tagged(properties_object, SourceLocation::CurrentIfDebug()).op_arrow(),
        );
    }
    if IsPropertyDictionary_Tagged_HeapObject(properties_object) {
        return BaseNameDictionary_NameDictionary_b017::Hash(
            Cast_NameDictionary_HeapObject_Tagged(properties_object, SourceLocation::CurrentIfDebug()).op_arrow()
                as *const BaseNameDictionary_NameDictionary_b017,
        );
    }
    if IsGlobalDictionary(properties_object) {
        return BaseNameDictionary_GlobalDictionary_1cb1::Hash(
            Cast_GlobalDictionary_5f84(properties_object, SourceLocation::CurrentIfDebug()).op_arrow()
                as *const BaseNameDictionary_GlobalDictionary_1cb1,
        );
    }
    PropertyArray::kNoHashSentinel
}

impl JSReceiver {
    pub unsafe fn SetIdentityHash(this: *mut Self, hash: i32) {
        let existing_properties = Cast_9c00(Self::raw_properties_or_hash(this), SourceLocation::CurrentIfDebug());
        let new_properties = SetHashAndUpdateProperties(existing_properties, hash);
        Self::set_raw_properties_or_hash_RelaxedStoreTag(this, new_properties, kRelaxedStore, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SetProperties(this: *mut Self, properties: Tagged_3308) {
        let hash = GetIdentityHashHelper(Tagged_JSReceiver::new_JSReceiver_ptr(this));
        let mut new_properties = Tagged_1f9b::new_5fe9(properties);
        // TODO(cbruni): Make GetIdentityHashHelper return a bool so that we
        // don't have to manually compare against kNoHashSentinel.
        if hash != PropertyArray::kNoHashSentinel {
            new_properties = SetHashAndUpdateProperties(properties, hash);
        }
        Self::set_raw_properties_or_hash_RelaxedStoreTag(this, new_properties, kRelaxedStore, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn GetIdentityHash(this: *mut Self) -> Tagged_Object {
        let hash = GetIdentityHashHelper(Tagged_JSReceiver::new_JSReceiver_ptr(this));
        if hash == PropertyArray::kNoHashSentinel {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(hash).base)
    }

    // static
    pub unsafe fn CreateIdentityHash(isolate: *mut Isolate, key: Tagged_JSReceiver) -> Tagged_Smi {
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_i32_10_20::kMax);
        Self::SetIdentityHash(key.op_arrow(), hash);
        Smi::FromInt(hash)
    }

    pub unsafe fn GetOrCreateIdentityHash(this: *mut Self, isolate: *mut Isolate) -> Tagged_Smi {
        let hash = GetIdentityHashHelper(Tagged_JSReceiver::new_JSReceiver_ptr(this));
        if hash != PropertyArray::kNoHashSentinel {
            return Smi::FromInt(hash);
        }
        Self::CreateIdentityHash(isolate, Tagged_JSReceiver::new_JSReceiver_ptr(this))
    }

    pub unsafe fn DeleteNormalizedProperty(object: DirectHandle_JSReceiver, entry: InternalIndex) {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            // If we have a global object, invalidate the cell and remove it from the
            // global object's dictionary.
            let mut dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                JSGlobalObject::global_dictionary(
                    Cast_JSGlobalObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    kAcquireLoad,
                ),
                isolate,
            );
            let cell = DirectHandle_PropertyCell::new(
                GlobalDictionary::CellAt(dictionary.op_arrow().op_arrow().op_arrow(), entry),
                isolate,
            );
            let original_details = PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow());
            let original_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                PropertyCell::value(cell.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let new_dictionary = Dictionary_GlobalDictionary_84a6::DeleteEntry_DirectHandle(isolate, dictionary, entry);
            JSGlobalObject::set_global_dictionary(
                Cast_JSGlobalObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                new_dictionary.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            PropertyCell::ClearAndInvalidate(cell.op_arrow().op_arrow().op_arrow(), isolate);
            PropertyCell::InvalidateCachedPropertyIfNeeded(isolate, new_dictionary, original_details, original_value);
        } else {
            let mut dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                Self::property_dictionary(object.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            dictionary = Dictionary_NameDictionary_67b6::DeleteEntry_DirectHandle(isolate, dictionary, entry);
            Self::SetProperties(
                object.op_arrow().op_arrow().op_arrow(),
                Tagged_3308::new_NameDictionary(dictionary.op_deref()),
            );
        }
        if Map::is_prototype_map(
            HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        ) {
            // Invalidate prototype validity cell as this may invalidate transitioning
            // store IC handlers.
            JSObject::InvalidatePrototypeChains(HeapObject::map(
                object.op_arrow().op_arrow().op_arrow() as *const HeapObject
            ));
        }
    }

    pub unsafe fn DeleteProperty(it: *mut LookupIterator, language_mode: LanguageMode) -> Maybe_bool {
        LookupIterator::UpdateProtector(it, MaybeDirectHandle_Object::new(), MaybeDirectHandle_Object::new());
        let isolate = LookupIterator::isolate(it);
        if LookupIterator::state(it) as i32 == LookupIterator::JSPROXY as i32 {
            return JSProxy::DeletePropertyOrElement(
                LookupIterator::GetHolder_JSProxy(it),
                LookupIterator::GetName(it),
                language_mode,
            );
        }
        if IsJSProxy(LookupIterator::GetReceiver(it).op_deref().base) {
            if LookupIterator::state(it) as i32 != LookupIterator::NOT_FOUND as i32 {
                LookupIterator::Delete(it);
            }
            return Just_bool_148(true);
        }
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::JSPROXY
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder_JSObject(it)).IsEmpty() {
                            return Nothing_bool();
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::INTERCEPTOR => {
                        // TODO(https://crbug.com/348660658): replace language mode
                        // parameter with Maybe<ShouldThrow> and use GetShouldThrow() here.
                        let should_throw: ShouldThrow =
                            if is_sloppy(language_mode) { kDontThrow } else { kThrowOnError };
                        let mut result: InterceptorResult = 0;
                        if !Maybe_InterceptorResult::To(
                            &JSObject::DeletePropertyWithInterceptor(it, should_throw),
                            &raw mut result,
                        ) {
                            // An exception was thrown in the interceptor. Propagate.
                            return Nothing_bool();
                        }
                        match result {
                            interceptor_result::kFalse => {
                                if should_throw as i32 == kDontThrow as i32 {
                                    return Just_bool_148(false);
                                } else {
                                    Isolate::Throw(
                                        isolate,
                                        Tagged_Object::new_TaggedImpl_1_usize(
                                            Factory::NewTypeError_87de(
                                                Isolate::factory(isolate),
                                                message_template::kStrictCannotDeleteProperty,
                                                LookupIterator::GetName(it),
                                                LookupIterator::GetReceiver(it),
                                            )
                                            .op_deref()
                                            .base
                                            .base,
                                        ),
                                        std::ptr::null_mut::<MessageLocation>(),
                                        false,
                                    );
                                    return Nothing_bool();
                                }
                            }
                            interceptor_result::kTrue => return Just_bool_148(true),
                            interceptor_result::kNotIntercepted => {
                                // Proceed lookup.
                                break 'next;
                            }
                            _ => {}
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => return Just_bool_148(true),
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder_JSDeferredModuleNamespace(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate__ = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate__) {
                                return Maybe_bool::new_NullMaybeType(kNullMaybe);
                            }
                        }
                        break 'next;
                    }
                    LookupIterator::DATA | LookupIterator::ACCESSOR => {
                        let holder = LookupIterator::GetHolder_JSObject(it);
                        if !LookupIterator::IsConfigurable(it)
                            || (IsJSTypedArray_Tagged_HeapObject(holder.op_deref().base)
                                && LookupIterator::IsElement_Tagged_JSReceiver(
                                    it,
                                    Tagged_JSReceiver::new_JSObject(holder.op_deref()),
                                ))
                        {
                            // TODO(https://crbug.com/348660658): replace language mode
                            // parameter with Maybe<ShouldThrow> and use GetShouldThrow() here.
                            let should_throw: ShouldThrow =
                                if is_sloppy(language_mode) { kDontThrow } else { kThrowOnError };
                            if should_throw as i32 == kDontThrow as i32 {
                                return Just_bool_148(false);
                            } else {
                                Isolate::Throw(
                                    isolate,
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        Factory::NewTypeError_87de(
                                            Isolate::factory(isolate),
                                            message_template::kStrictCannotDeleteProperty,
                                            LookupIterator::GetName(it),
                                            LookupIterator::GetReceiver(it),
                                        )
                                        .op_deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return Nothing_bool();
                            }
                        }
                        LookupIterator::Delete(it);
                        return Just_bool_148(true);
                    }
                    LookupIterator::NOT_FOUND => return Just_bool_148(true),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn DeleteElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        index: u32,
        language_mode: LanguageMode,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            index as usize,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(&raw mut it, language_mode)
    }

    pub unsafe fn DeleteProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
        language_mode: LanguageMode,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            name,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(&raw mut it, language_mode)
    }

    pub unsafe fn DeletePropertyOrElement_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        name: DirectHandle_Name,
        language_mode: LanguageMode,
    ) -> Maybe_bool {
        Self::DeletePropertyOrElement(
            isolate,
            object,
            {
                let mut v_1 = rt::room!(PropertyKey);
                PropertyKey::ctor_DirectHandle(&raw mut v_1, isolate, name);
                v_1
            },
            language_mode,
        )
    }

    pub unsafe fn DeletePropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        key: PropertyKey,
        language_mode: LanguageMode,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            key,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(&raw mut it, language_mode)
    }

    // ES6 19.1.2.4
    // static
    pub unsafe fn DefineProperty(
        isolate: *mut Isolate,
        object: DirectHandle_Object,
        mut key: DirectHandle_Object,
        attributes: Handle_Object,
    ) -> Tagged_Object {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !IsJSReceiver(object.op_deref()) {
            let fun_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view { __data_: c"Object.defineProperty".as_ptr(), __size_: 21 },
            ));
            let isolate__ = isolate;
            return Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_String_(
                        Isolate::factory(isolate__),
                        message_template::kCalledOnNonObject,
                        fun_name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let isolate___2 = isolate;
        if !Object::ToPropertyKey_Object_DirectHandle(isolate, key).To_Object(&raw mut key) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        // 4. Let desc be ToPropertyDescriptor(Attributes).
        // 5. ReturnIfAbrupt(desc).
        let mut desc = PropertyDescriptor::new();
        if !PropertyDescriptor::ToPropertyDescriptor(
            isolate,
            Cast_JSAny_Object_Handle(attributes, SourceLocation::CurrentIfDebug()),
            &raw mut desc,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        // 6. Let success be DefinePropertyOrThrow(O,key, desc).
        let success = Self::DefineOwnProperty(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            key,
            &raw mut desc,
            Just_ShouldThrow_148(kThrowOnError),
        );
        if success.IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        rt::check!(Maybe_bool::FromJust_const(&raw const success), V8_Fatal, c"success.FromJust()");
        // 8. Return O.
        object.op_deref()
    }

    // ES6 19.1.2.3.1
    // static
    pub unsafe fn DefineProperties(
        isolate: *mut Isolate,
        object: DirectHandle_Object,
        properties: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !IsJSReceiver(object.op_deref()) {
            let fun_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view { __data_: c"Object.defineProperties".as_ptr(), __size_: 23 },
            ));
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_String_(
                        Isolate::factory(isolate__),
                        message_template::kCalledOnNonObject,
                        fun_name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // 2. Let props be ToObject(Properties).
        // 3. ReturnIfAbrupt(props).
        let mut props = DirectHandle_JSReceiver::new();
        if !Object::ToObject_Object_DirectHandle(isolate, properties, std::ptr::null::<i8>())
            .To_JSReceiver(&raw mut props)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let keys be props.[[OwnPropertyKeys]]().
        // 5. ReturnIfAbrupt(keys).
        let mut keys = DirectHandle_FixedArray::new();
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            props,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kKeepNumbers,
            false,
            false,
        )
        .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let descriptors be an empty List.s
        let capacity = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let mut descriptors = rt::room!(vector_PropertyDescriptor);
        vector_PropertyDescriptor::ctor(&raw mut descriptors, capacity as usize);
        let _descriptors = rt::guard(&raw mut descriptors);
        let mut descriptors_index: usize = 0;
        // 7. Repeat for each element nextKey of keys in List order,
        for i in 0..capacity {
            let next_key = DirectHandle_JSAny::new_Tagged_JSAny(
                Cast_JSAny_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // 7a. Let propDesc be props.[[GetOwnProperty]](nextKey).
            // 7b. ReturnIfAbrupt(propDesc).
            let mut key = rt::room!(PropertyKey);
            PropertyKey::ctor_JSAny_DirectHandle(&raw mut key, isolate, next_key);
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(props),
                key,
                LookupIterator::OWN,
            );
            let maybe = Self::GetPropertyAttributes(&raw mut it);
            if maybe.IsNothing() {
                return MaybeDirectHandle_Object::new();
            }
            let attrs = Maybe_PropertyAttributes::FromJust(&raw const maybe);
            // 7c. If propDesc is not undefined and propDesc.[[Enumerable]] is true:
            if attrs as i32 == ABSENT as i32 {
                continue;
            }
            if (attrs as i32 & DONT_ENUM as i32) != 0 {
                continue;
            }
            // 7c i. Let descObj be Get(props, nextKey).
            // 7c ii. ReturnIfAbrupt(descObj).
            let mut desc_obj = Handle_JSAny::new();
            if !Cast_JSAny_Object_MaybeHandle(Object::GetProperty(&raw mut it, false), SourceLocation::CurrentIfDebug())
                .To_JSAny(&raw mut desc_obj)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            // 7c iii. Let desc be ToPropertyDescriptor(descObj).
            let success = PropertyDescriptor::ToPropertyDescriptor(
                isolate,
                desc_obj,
                vector_PropertyDescriptor::op_index(&raw mut descriptors, descriptors_index),
            );
            // 7c iv. ReturnIfAbrupt(desc).
            if !success {
                return MaybeDirectHandle_Object::new();
            }
            // 7c v. Append the pair (a two element List) consisting of nextKey and
            //       desc to the end of descriptors.
            PropertyDescriptor::set_name(
                vector_PropertyDescriptor::op_index(&raw mut descriptors, descriptors_index),
                next_key,
            );
            descriptors_index = descriptors_index.wrapping_add(1);
        }
        // 8. For each pair from descriptors in list order,
        for i in 0..descriptors_index {
            let desc = vector_PropertyDescriptor::op_index(&raw mut descriptors, i);
            // 8a. Let P be the first element of pair.
            // 8b. Let desc be the second element of pair.
            // 8c. Let status be DefinePropertyOrThrow(O, P, desc).
            let status = Self::DefineOwnProperty(
                isolate,
                Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(PropertyDescriptor::name(desc)),
                desc,
                Just_ShouldThrow_148(kThrowOnError),
            );
            // 8d. ReturnIfAbrupt(status).
            if status.IsNothing() {
                return MaybeDirectHandle_Object::new();
            }
            rt::check!(Maybe_bool::FromJust_const(&raw const status), V8_Fatal, c"status.FromJust()");
        }
        // 9. Return o.
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(object)
    }

    // static
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        key: DirectHandle_Object,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        if IsJSArray_Tagged_HeapObject(object.op_deref().base) {
            return JSArray::DefineOwnProperty(
                isolate,
                Cast_JSArray_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSProxy_Tagged_HeapObject(object.op_deref().base) {
            return JSProxy::DefineOwnProperty(
                isolate,
                Cast_JSProxy_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSTypedArray_Tagged_HeapObject(object.op_deref().base) {
            return JSTypedArray::DefineOwnProperty(
                isolate,
                Cast_JSTypedArray_a076(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSModuleNamespace_Tagged_HeapObject(object.op_deref().base) {
            return JSModuleNamespace::DefineOwnProperty(
                isolate,
                Cast_5106(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsWasmObject_Tagged_HeapObject(object.op_deref().base) {
            if kThrowOnError as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        // OrdinaryDefineOwnProperty, by virtue of calling
        // DefineOwnPropertyIgnoreAttributes, can handle arguments
        // (https://tc39.es/ecma262/#sec-arguments-exotic-objects-defineownproperty-p-desc).
        Self::OrdinaryDefineOwnProperty_DirectHandle_Object(
            isolate,
            Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            key,
            desc,
            should_throw,
        )
    }

    // static
    pub unsafe fn OrdinaryDefineOwnProperty_DirectHandle_Object(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        key: DirectHandle_Object,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(&raw mut lookup_key, isolate, key);
        Self::OrdinaryDefineOwnProperty(isolate, object, &raw const lookup_key, desc, should_throw)
    }
}

pub unsafe fn GetPropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle_InterceptorInfo,
    done: *mut bool,
) -> MaybeHandle_JSAny {
    *done = false;
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_getter(interceptor.op_arrow().op_arrow().op_arrow()) {
        return MaybeHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    let holder = LookupIterator::GetHolder_JSObject(it);
    rt::large!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    let mut result = DirectHandle_JSAny::new();
    if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
        result =
            PropertyCallbackArguments::CallIndexedGetter(args, isolate, interceptor, LookupIterator::array_index(it));
    } else {
        result = PropertyCallbackArguments::CallNamedGetter(args, isolate, interceptor, LookupIterator::name(it));
    }
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return MaybeHandle_JSAny::new_NullMaybeHandleType(*kNullMaybeHandle_.p());
    }
    if result.is_null() {
        return MaybeHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    *done = true;
    // Rebox handle before return
    MaybeHandle_JSAny::new_JSAny(handle_JSAny(result.op_deref(), isolate))
}

pub unsafe fn GetPropertyAttributesWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle_InterceptorInfo,
) -> Maybe_PropertyAttributes {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing
    // callbacks or interceptor calls.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = LookupIterator::GetHolder_JSObject(it);
    rt::large!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    if InterceptorInfo::has_query(interceptor.op_arrow().op_arrow().op_arrow()) {
        let mut result = DirectHandle_Object::new();
        if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
            result = PropertyCallbackArguments::CallIndexedQuery(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
            );
        } else {
            result = PropertyCallbackArguments::CallNamedQuery(args, isolate, interceptor, LookupIterator::name(it));
        }
        let isolate__ = isolate;
        if Isolate::has_exception(isolate__) {
            return Nothing_PropertyAttributes();
        }
        if !result.is_null() {
            let mut value: i32 = 0;
            rt::check!(
                Object::ToInt32(result.op_deref(), &raw mut value),
                V8_Fatal,
                c"Object::ToInt32(*result, &value)"
            );
            // In case of absent property side effects are not allowed.
            // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
            // so it can't be officially returned. We should fix the tests instead.
            if value != ABSENT as i32 {}
            return Just_PropertyAttributes(value as PropertyAttributes);
        }
    } else if InterceptorInfo::has_getter(interceptor.op_arrow().op_arrow().op_arrow()) {
        // TODO(verwaest): Use GetPropertyWithInterceptor?
        let mut result = DirectHandle_Object::new();
        if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
            result = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(PropertyCallbackArguments::CallIndexedGetter(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
            ));
        } else {
            result = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(PropertyCallbackArguments::CallNamedGetter(
                args,
                isolate,
                interceptor,
                LookupIterator::name(it),
            ));
        }
        let isolate___2 = isolate;
        if Isolate::has_exception(isolate___2) {
            return Nothing_PropertyAttributes();
        }
        if !result.is_null() {
            return Just_PropertyAttributes(DONT_ENUM);
        }
    }
    Just_PropertyAttributes(ABSENT)
}

pub unsafe fn SetPropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle_InterceptorInfo,
    should_throw: Maybe_ShouldThrow,
    value: DirectHandle_Object,
) -> Maybe_InterceptorResult {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_setter(interceptor.op_arrow().op_arrow().op_arrow()) {
        return Just_InterceptorResult(interceptor_result::kNotIntercepted);
    }
    let holder = LookupIterator::GetHolder_JSObject(it);
    rt::large!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(args, isolate, LookupIterator::GetHolderForApi(it), should_throw);
    let _args = rt::guard(args);
    let intercepted: Intercepted =
        if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
            PropertyCallbackArguments::CallIndexedSetter(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
                value,
            )
        } else {
            PropertyCallbackArguments::CallNamedSetter(args, isolate, interceptor, LookupIterator::name(it), value)
        };
    PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Setter".as_ptr(), false)
}

pub unsafe fn DefinePropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle_InterceptorInfo,
    should_throw: Maybe_ShouldThrow,
    desc: *mut PropertyDescriptor,
) -> Maybe_InterceptorResult {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_definer(interceptor.op_arrow().op_arrow().op_arrow()) {
        return Just_InterceptorResult(interceptor_result::kNotIntercepted);
    }
    let holder = LookupIterator::GetHolder_JSObject(it);
    let p_1 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
        as *mut crate::include::v8_object::PropertyDescriptor;
    crate::include::v8_object::PropertyDescriptor::ctor(p_1);
    let mut descriptor = __Cr_unique_ptr_PropertyDescriptor_e0e2f::new_e946(p_1);
    let _descriptor = rt::guard(&raw mut descriptor);
    if PropertyDescriptor::IsAccessorDescriptor(desc) {
        let mut getter = DirectHandle_Object::new_7e4d(PropertyDescriptor::get(desc));
        if !getter.is_null() && IsFunctionTemplateInfo(getter.op_deref()) {
            if !ApiNatives::InstantiateFunction(
                isolate,
                Cast_fe82(getter, SourceLocation::CurrentIfDebug()),
                MaybeDirectHandle_Name::new(),
            )
            .To_Object(&raw mut getter)
            {
                return Maybe_InterceptorResult::new_NullMaybeType(kNullMaybe);
            }
        }
        let mut setter = DirectHandle_Object::new_7e4d(PropertyDescriptor::set(desc));
        if !setter.is_null() && IsFunctionTemplateInfo(setter.op_deref()) {
            if !ApiNatives::InstantiateFunction(
                isolate,
                Cast_fe82(setter, SourceLocation::CurrentIfDebug()),
                MaybeDirectHandle_Name::new(),
            )
            .To_Object(&raw mut setter)
            {
                return Maybe_InterceptorResult::new_NullMaybeType(kNullMaybe);
            }
        }
        let p_2 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
            as *mut crate::include::v8_object::PropertyDescriptor;
        crate::include::v8_object::PropertyDescriptor::ctor_Local_Value_Local_Value(
            p_2,
            Utils::ToLocal_DirectHandle_Object(getter),
            Utils::ToLocal_DirectHandle_Object(setter),
        );
        __Cr_unique_ptr_PropertyDescriptor_e0e2f::reset(&raw mut descriptor, p_2);
    } else if PropertyDescriptor::IsDataDescriptor(desc) {
        if PropertyDescriptor::has_writable(desc) {
            let p_3 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
                as *mut crate::include::v8_object::PropertyDescriptor;
            crate::include::v8_object::PropertyDescriptor::ctor_Local_Value_bool(
                p_3,
                Utils::ToLocal_Handle_JSAny(PropertyDescriptor::value(desc)),
                PropertyDescriptor::writable(desc),
            );
            __Cr_unique_ptr_PropertyDescriptor_e0e2f::reset(&raw mut descriptor, p_3);
        } else {
            let p_4 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
                as *mut crate::include::v8_object::PropertyDescriptor;
            crate::include::v8_object::PropertyDescriptor::ctor_Local_Value(
                p_4,
                Utils::ToLocal_Handle_JSAny(PropertyDescriptor::value(desc)),
            );
            __Cr_unique_ptr_PropertyDescriptor_e0e2f::reset(&raw mut descriptor, p_4);
        }
    }
    if PropertyDescriptor::has_enumerable(desc) {
        crate::include::v8_object::PropertyDescriptor::set_enumerable(
            descriptor.op_arrow(),
            PropertyDescriptor::enumerable(desc),
        );
    }
    if PropertyDescriptor::has_configurable(desc) {
        crate::include::v8_object::PropertyDescriptor::set_configurable(
            descriptor.op_arrow(),
            PropertyDescriptor::configurable(desc),
        );
    }
    rt::large!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(args, isolate, LookupIterator::GetHolderForApi(it), should_throw);
    let _args = rt::guard(args);
    let intercepted: Intercepted =
        if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
            PropertyCallbackArguments::CallIndexedDefiner(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
                descriptor.op_deref_PropertyDescriptor_ptr_0(),
            )
        } else {
            PropertyCallbackArguments::CallNamedDefiner(
                args,
                isolate,
                interceptor,
                LookupIterator::name(it),
                descriptor.op_deref_PropertyDescriptor_ptr_0(),
            )
        };
    PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Definer".as_ptr(), false)
}

pub unsafe fn PerformAccessCheck(it: *mut LookupIterator) -> Maybe_bool {
    let isolate = LookupIterator::isolate(it);
    while LookupIterator::state(it) as i32 == LookupIterator::ACCESS_CHECK as i32 {
        if !LookupIterator::HasAccess(it) {
            if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder_JSObject(it)).IsEmpty() {
                return Nothing_bool();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(it);
    }
    Just_bool_148(true)
}

impl JSReceiver {
    // ES6 9.1.6.1
    // static
    pub unsafe fn OrdinaryDefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        key: *const PropertyKey,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            *key,
            LookupIterator::OWN,
        );
        if PerformAccessCheck(&raw mut it).IsEmpty() {
            return Nothing_bool();
        }
        // 1. Let current be O.[[GetOwnProperty]](P).
        // 2. ReturnIfAbrupt(current).
        let mut current = PropertyDescriptor::new();
        if Self::GetOwnPropertyDescriptor(&raw mut it, &raw mut current).IsEmpty() {
            return Nothing_bool();
        }
        // TODO(jkummerow/verwaest): It would be nice if we didn't have to reset
        // the iterator every time. Currently, the reasons why we need it are because
        // GetOwnPropertyDescriptor can have side effects, namely:
        // - Interceptors
        // - Accessors (which might change the holder's map)
        LookupIterator::Restart(&raw mut it);
        // Skip over the access check after restarting -- we've already checked it.
        while LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESS_CHECK as i32 {
            LookupIterator::Next(&raw mut it);
        }
        // Handle interceptor.
        if LookupIterator::state(&raw const it) as i32 == LookupIterator::INTERCEPTOR as i32 {
            if LookupIterator::HolderIsReceiverOrHiddenPrototype(&raw const it) {
                let mut result: InterceptorResult = 0;
                if !Maybe_InterceptorResult::To(
                    &DefinePropertyWithInterceptorInternal(
                        &raw mut it,
                        LookupIterator::GetInterceptor(&raw const it),
                        should_throw,
                        desc,
                    ),
                    &raw mut result,
                ) {
                    // An exception was thrown in the interceptor. Propagate.
                    return Nothing_bool();
                }
                match result {
                    interceptor_result::kFalse => {
                        // Throw TypeError if necessary in case the callback failed
                        // to define the property.
                        return Object::CannotCreateProperty(
                            isolate,
                            LookupIterator::GetReceiver(&raw const it),
                            DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(&raw mut it)),
                            should_throw,
                        );
                    }
                    interceptor_result::kTrue => return Just_bool_148(true),
                    interceptor_result::kNotIntercepted => {
                        // Proceed lookup.
                    }
                    _ => {}
                }
                // We need to restart the lookup in case the interceptor ran with side
                // effects.
                LookupIterator::Restart(&raw mut it);
            }
        }
        // 3. Let extensible be the value of the [[Extensible]] internal slot of O.
        let extensible = JSObject::IsExtensible(isolate, object);
        Self::ValidateAndApplyPropertyDescriptor(
            isolate,
            &raw mut it,
            extensible,
            desc,
            &raw mut current,
            should_throw,
            DirectHandle_Name::new(),
        )
    }

    // ES6 9.1.6.2
    // static
    pub unsafe fn IsCompatiblePropertyDescriptor(
        isolate: *mut Isolate,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        property_name: DirectHandle_Name,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        // 1. Return ValidateAndApplyPropertyDescriptor(undefined, undefined,
        //    Extensible, Desc, Current).
        Self::ValidateAndApplyPropertyDescriptor(
            isolate,
            std::ptr::null_mut::<LookupIterator>(),
            extensible,
            desc,
            current,
            should_throw,
            property_name,
        )
    }

    // https://tc39.es/ecma262/#sec-validateandapplypropertydescriptor
    // static
    pub unsafe fn ValidateAndApplyPropertyDescriptor(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
        property_name: DirectHandle_Name,
    ) -> Maybe_bool {
        let desc_is_data_descriptor = PropertyDescriptor::IsDataDescriptor(desc);
        let desc_is_accessor_descriptor = PropertyDescriptor::IsAccessorDescriptor(desc);
        let desc_is_generic_descriptor = PropertyDescriptor::IsGenericDescriptor(desc);
        // 1. (Assert)
        // 2. If current is undefined, then
        if PropertyDescriptor::is_empty(current) {
            // 2a. If extensible is false, return false.
            if !extensible {
                if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                    return Just_bool_148(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Name(
                                Isolate::factory(isolate),
                                message_template::kDefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Nothing_bool();
                }
            }
            if !desc_is_accessor_descriptor {
                // 2c i. If O is not undefined, create an own data property named P of
                // object O whose [[Value]], [[Writable]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !PropertyDescriptor::has_writable(desc) {
                        PropertyDescriptor::set_writable(desc, false);
                    }
                    if !PropertyDescriptor::has_enumerable(desc) {
                        PropertyDescriptor::set_enumerable(desc, false);
                    }
                    if !PropertyDescriptor::has_configurable(desc) {
                        PropertyDescriptor::set_configurable(desc, false);
                    }
                    let value = DirectHandle_Object::new_Object(if PropertyDescriptor::has_value(desc) {
                        Handle_Object::new_JSAny(PropertyDescriptor::value(desc))
                    } else {
                        Cast_Object_Undefined_Handle(
                            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                            SourceLocation::CurrentIfDebug(),
                        )
                    });
                    let result = JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        it,
                        value,
                        PropertyDescriptor::ToAttributes(desc),
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    );
                    if result.is_null() {
                        return Nothing_bool();
                    }
                }
            } else {
                // 2d i. If O is not undefined, create an own accessor property named P
                // of object O whose [[Get]], [[Set]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !PropertyDescriptor::has_enumerable(desc) {
                        PropertyDescriptor::set_enumerable(desc, false);
                    }
                    if !PropertyDescriptor::has_configurable(desc) {
                        PropertyDescriptor::set_configurable(desc, false);
                    }
                    let getter = DirectHandle_Object::new_Object(if PropertyDescriptor::has_get(desc) {
                        Handle_Object::new_e63d(PropertyDescriptor::get(desc))
                    } else {
                        Cast_Object_Null_Handle(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                            SourceLocation::CurrentIfDebug(),
                        )
                    });
                    let setter = DirectHandle_Object::new_Object(if PropertyDescriptor::has_set(desc) {
                        Handle_Object::new_e63d(PropertyDescriptor::set(desc))
                    } else {
                        Cast_Object_Null_Handle(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                            SourceLocation::CurrentIfDebug(),
                        )
                    });
                    let result = JSObject::DefineOwnAccessorIgnoreAttributes(
                        it,
                        getter,
                        setter,
                        PropertyDescriptor::ToAttributes(desc),
                    );
                    if result.is_null() {
                        return Nothing_bool();
                    }
                }
            }
            // 2e. Return true.
            return Just_bool_148(true);
        }
        // 3. If every field in Desc is absent, return true. (This also has a shortcut
        // not in the spec: if every field value matches the current value, return.)
        if (!PropertyDescriptor::has_enumerable(desc)
            || PropertyDescriptor::enumerable(desc) == PropertyDescriptor::enumerable(current))
            && (!PropertyDescriptor::has_configurable(desc)
                || PropertyDescriptor::configurable(desc) == PropertyDescriptor::configurable(current))
            && !PropertyDescriptor::has_value(desc)
            && (!PropertyDescriptor::has_writable(desc)
                || (PropertyDescriptor::has_writable(current)
                    && PropertyDescriptor::writable(current) == PropertyDescriptor::writable(desc)))
            && (!PropertyDescriptor::has_get(desc)
                || (PropertyDescriptor::has_get(current)
                    && Object::SameValue(
                        PropertyDescriptor::get(current).op_deref().base,
                        PropertyDescriptor::get(desc).op_deref().base,
                    )))
            && (!PropertyDescriptor::has_set(desc)
                || (PropertyDescriptor::has_set(current)
                    && Object::SameValue(
                        PropertyDescriptor::set(current).op_deref().base,
                        PropertyDescriptor::set(desc).op_deref().base,
                    )))
        {
            return Just_bool_148(true);
        }
        // 4. If current.[[Configurable]] is false, then
        if !PropertyDescriptor::configurable(current) {
            // 4a. If Desc.[[Configurable]] is present and its value is true, return
            // false.
            if PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc) {
                if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                    return Just_bool_148(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Name(
                                Isolate::factory(isolate),
                                message_template::kRedefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Nothing_bool();
                }
            }
            // 4b. If Desc.[[Enumerable]] is present and
            // ! SameValue(Desc.[[Enumerable]], current.[[Enumerable]]) is false, return
            // false.
            if PropertyDescriptor::has_enumerable(desc)
                && PropertyDescriptor::enumerable(desc) != PropertyDescriptor::enumerable(current)
            {
                if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                    return Just_bool_148(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Name(
                                Isolate::factory(isolate),
                                message_template::kRedefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Nothing_bool();
                }
            }
        }
        let current_is_data_descriptor = PropertyDescriptor::IsDataDescriptor(current);
        // 5. If ! IsGenericDescriptor(Desc) is true, no further validation is
        // required.
        if !desc_is_generic_descriptor {
            if current_is_data_descriptor != desc_is_data_descriptor {
                // 6a. If current.[[Configurable]] is false, return false.
                if !PropertyDescriptor::configurable(current) {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Name(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                // 6b. If IsDataDescriptor(current) is true, then:
                if current_is_data_descriptor {}
            } else if current_is_data_descriptor && desc_is_data_descriptor {
                // 7a. If current.[[Configurable]] is false and current.[[Writable]] is
                // false, then
                if !PropertyDescriptor::configurable(current) && !PropertyDescriptor::writable(current) {
                    // 7a i. If Desc.[[Writable]] is present and Desc.[[Writable]] is true,
                    // return false.
                    if PropertyDescriptor::has_writable(desc) && PropertyDescriptor::writable(desc) {
                        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Name(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    // 7a ii. If Desc.[[Value]] is present and SameValue(Desc.[[Value]],
                    // current.[[Value]]) is false, return false.
                    if PropertyDescriptor::has_value(desc) {
                        // We'll succeed applying the property, but the value is already the
                        // same and the property is read-only, so skip actually writing the
                        // property. Otherwise we may try to e.g., write to frozen elements.
                        if Object::SameValue(
                            PropertyDescriptor::value(desc).op_deref().base,
                            PropertyDescriptor::value(current).op_deref().base,
                        ) {
                            return Just_bool_148(true);
                        }
                        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Name(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                }
            } else {
                // 8b. If current.[[Configurable]] is false, then:
                if !PropertyDescriptor::configurable(current) {
                    // 8a i. If Desc.[[Set]] is present and SameValue(Desc.[[Set]],
                    // current.[[Set]]) is false, return false.
                    if PropertyDescriptor::has_set(desc)
                        && !Object::SameValue(
                            PropertyDescriptor::set(desc).op_deref().base,
                            PropertyDescriptor::set(current).op_deref().base,
                        )
                    {
                        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Name(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    // 8a ii. If Desc.[[Get]] is present and SameValue(Desc.[[Get]],
                    // current.[[Get]]) is false, return false.
                    if PropertyDescriptor::has_get(desc)
                        && !Object::SameValue(
                            PropertyDescriptor::get(desc).op_deref().base,
                            PropertyDescriptor::get(current).op_deref().base,
                        )
                    {
                        if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_DirectHandle_Name(
                                        Isolate::factory(isolate),
                                        message_template::kRedefineDisallowed,
                                        if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                }
            }
        }
        // 9. If O is not undefined, then:
        if !it.is_null() {
            // 9a. For each field of Desc that is present, set the corresponding
            // attribute of the property named P of object O to the value of the field.
            let mut attrs: PropertyAttributes = NONE;
            if PropertyDescriptor::has_enumerable(desc) {
                attrs = (attrs as i32 | if PropertyDescriptor::enumerable(desc) { NONE } else { DONT_ENUM } as i32)
                    as PropertyAttributes;
            } else {
                attrs = (attrs as i32 | if PropertyDescriptor::enumerable(current) { NONE } else { DONT_ENUM } as i32)
                    as PropertyAttributes;
            }
            if PropertyDescriptor::has_configurable(desc) {
                attrs = (attrs as i32 | if PropertyDescriptor::configurable(desc) { NONE } else { DONT_DELETE } as i32)
                    as PropertyAttributes;
            } else {
                attrs = (attrs as i32
                    | if PropertyDescriptor::configurable(current) { NONE } else { DONT_DELETE } as i32)
                    as PropertyAttributes;
            }
            if desc_is_data_descriptor || (desc_is_generic_descriptor && current_is_data_descriptor) {
                if PropertyDescriptor::has_writable(desc) {
                    attrs = (attrs as i32 | if PropertyDescriptor::writable(desc) { NONE } else { READ_ONLY } as i32)
                        as PropertyAttributes;
                } else {
                    attrs = (attrs as i32 | if PropertyDescriptor::writable(current) { NONE } else { READ_ONLY } as i32)
                        as PropertyAttributes;
                }
                let value = DirectHandle_Object::new_Object(if PropertyDescriptor::has_value(desc) {
                    Handle_Object::new_JSAny(PropertyDescriptor::value(desc))
                } else if PropertyDescriptor::has_value(current) {
                    Handle_Object::new_JSAny(PropertyDescriptor::value(current))
                } else {
                    Cast_Object_Undefined_Handle(
                        FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                return JSObject::DefineOwnPropertyIgnoreAttributes(
                    it,
                    value,
                    attrs,
                    should_throw,
                    JSObject::DONT_FORCE_FIELD,
                    enforce_define_semantics::kSet,
                    store_origin::kNamed,
                    if PropertyDescriptor::has_value(current) {
                        MaybeDirectHandle_Object::new_JSAny(PropertyDescriptor::value(current))
                    } else {
                        MaybeDirectHandle_Object::new()
                    },
                );
            } else {
                let getter = DirectHandle_Object::new_Object(if PropertyDescriptor::has_get(desc) {
                    Handle_Object::new_e63d(PropertyDescriptor::get(desc))
                } else if PropertyDescriptor::has_get(current) {
                    Handle_Object::new_e63d(PropertyDescriptor::get(current))
                } else {
                    Cast_Object_Null_Handle(
                        FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                let setter = DirectHandle_Object::new_Object(if PropertyDescriptor::has_set(desc) {
                    Handle_Object::new_e63d(PropertyDescriptor::set(desc))
                } else if PropertyDescriptor::has_set(current) {
                    Handle_Object::new_e63d(PropertyDescriptor::set(current))
                } else {
                    Cast_Object_Null_Handle(
                        FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                let result = JSObject::DefineOwnAccessorIgnoreAttributes(it, getter, setter, attrs);
                if result.is_null() {
                    return Nothing_bool();
                }
            }
        }
        // 10. Return true.
        Just_bool_148(true)
    }

    // static
    pub unsafe fn CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
            isolate,
            object,
            {
                let mut v_1 = rt::room!(PropertyKey);
                PropertyKey::ctor_DirectHandle(&raw mut v_1, isolate, key);
                v_1
            },
            value,
            should_throw,
        )
    }

    // static
    pub unsafe fn CreateDataProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        mut key: PropertyKey,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        if !IsJSReceiver(object.op_deref().base) {
            return Object::CannotCreateProperty(
                isolate,
                object,
                DirectHandle_Object::new_Name_DirectHandle_Name(PropertyKey::GetName(&raw mut key, isolate)),
                should_throw,
            );
        }
        Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
            isolate,
            Cast_JSReceiver_JSAny_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            key,
            value,
            should_throw,
        )
    }

    // static
    pub unsafe fn CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        mut key: PropertyKey,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        if IsJSObject_Tagged_HeapObject(object.op_deref().base) {
            return JSObject::CreateDataProperty(
                isolate,
                Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                key,
                value,
                should_throw,
            );
        }
        let mut new_desc = PropertyDescriptor::new();
        PropertyDescriptor::set_value(
            &raw mut new_desc,
            Cast_JSAny_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
        );
        PropertyDescriptor::set_writable(&raw mut new_desc, true);
        PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
        PropertyDescriptor::set_configurable(&raw mut new_desc, true);
        Self::DefineOwnProperty(
            isolate,
            object,
            DirectHandle_Object::new_Name_DirectHandle_Name(PropertyKey::GetName(&raw mut key, isolate)),
            &raw mut new_desc,
            should_throw,
        )
    }

    // static
    pub unsafe fn AddPrivateField(
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        let isolate = LookupIterator::isolate(it);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    LookupIterator::JSPROXY
                    | LookupIterator::MODULE_NAMESPACE
                    | LookupIterator::DATA
                    | LookupIterator::INTERCEPTOR
                    | LookupIterator::ACCESSOR
                    | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            if Isolate::ReportFailedAccessCheck(
                                LookupIterator::isolate(it),
                                LookupIterator::GetHolder_JSObject(it),
                            )
                            .IsEmpty()
                            {
                                return Nothing_bool();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    LookupIterator::TRANSITION | LookupIterator::NOT_FOUND => {
                        return Object::TransitionAndWriteDataProperty(
                            it,
                            value,
                            NONE,
                            should_throw,
                            store_origin::kMaybeKeyed,
                        );
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    // static
    pub unsafe fn GetOwnPropertyDescriptor_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        key: DirectHandle_Object,
        desc: *mut PropertyDescriptor,
    ) -> Maybe_bool {
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(&raw mut lookup_key, isolate, key);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            lookup_key,
            LookupIterator::OWN,
        );
        Self::GetOwnPropertyDescriptor(&raw mut it, desc)
    }
}

pub unsafe fn GetPropertyDescriptorWithInterceptor(
    it: *mut LookupIterator,
    desc: *mut PropertyDescriptor,
) -> Maybe_bool {
    let mut interceptor = DirectHandle_InterceptorInfo::new();
    while LookupIterator::state(it) as i32 == LookupIterator::ACCESS_CHECK as i32 {
        if LookupIterator::HasAccess(it) {
            LookupIterator::Next(it);
        } else {
            interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
            if interceptor.is_null() {
                LookupIterator::Restart(it);
                return Just_bool_148(false);
            }
            rt::check!(!interceptor.is_null(), V8_Fatal, c"!interceptor.is_null()");
            break;
        }
    }
    if LookupIterator::state(it) as i32 == LookupIterator::INTERCEPTOR as i32 {
        interceptor = LookupIterator::GetInterceptor(it);
    }
    if interceptor.is_null() {
        return Just_bool_148(false);
    }
    let isolate = LookupIterator::isolate(it);
    if !InterceptorInfo::has_descriptor(interceptor.op_arrow().op_arrow().op_arrow()) {
        return Just_bool_148(false);
    }
    let mut result = Handle_JSAny::new();
    let holder = LookupIterator::GetHolder_JSObject(it);
    rt::large!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
        result = PropertyCallbackArguments::CallIndexedDescriptor(
            args,
            isolate,
            interceptor,
            LookupIterator::array_index(it),
        );
    } else {
        result = PropertyCallbackArguments::CallNamedDescriptor(args, isolate, interceptor, LookupIterator::name(it));
    }
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Nothing_bool();
    }
    if !result.base.is_null() {
        // Request was successfully intercepted, try to set the property
        // descriptor.
        let is_descriptor = PropertyDescriptor::ToPropertyDescriptor(isolate, result, desc);
        return if is_descriptor { Just_bool_148(true) } else { Nothing_bool() };
    }
    LookupIterator::Next(it);
    Just_bool_148(false)
}

impl JSReceiver {
    // ES6 9.1.5.1
    // Returns true on success, false if the property didn't exist, nothing if
    // an exception was thrown.
    // static
    pub unsafe fn GetOwnPropertyDescriptor(it: *mut LookupIterator, desc: *mut PropertyDescriptor) -> Maybe_bool {
        let isolate = LookupIterator::isolate(it);
        // "Virtual" dispatch.
        if LookupIterator::IsFound(it)
            && IsJSProxy_Tagged_HeapObject(LookupIterator::GetHolder_JSReceiver(it).op_deref().base)
        {
            return JSProxy::GetOwnPropertyDescriptor(
                isolate,
                LookupIterator::GetHolder_JSProxy(it),
                LookupIterator::GetName(it),
                desc,
            );
        }
        let intercepted = GetPropertyDescriptorWithInterceptor(it, desc);
        if intercepted.IsEmpty() {
            return Nothing_bool();
        }
        if Maybe_bool::FromJust_const(&raw const intercepted) {
            return Just_bool_148(true);
        }
        // Request was not intercepted, continue as normal.
        // 1. (Assert)
        // 2. If O does not have an own property with key P, return undefined.
        let maybe = Self::GetPropertyAttributes(it);
        if maybe.IsEmpty() {
            return Nothing_bool();
        }
        let attrs = Maybe_PropertyAttributes::FromJust(&raw const maybe);
        if attrs as i32 == ABSENT as i32 {
            return Just_bool_148(false);
        }
        // 4. Let X be O's own property whose key is P.
        let mut accessors = DirectHandle_Object::new();
        if LookupIterator::state(it) as i32 == LookupIterator::ACCESSOR as i32 {
            accessors = LookupIterator::GetAccessors(it);
        }
        // 5. If X is a data property, then
        if accessors.is_null() || !IsAccessorPair(accessors.op_deref()) {
            // 5a. Set D.[[Value]] to the value of X's [[Value]] attribute.
            let maybe_value: MaybeHandle_JSAny = if accessors.is_null() {
                Cast_JSAny_Object_MaybeHandle(Object::GetProperty(it, false), SourceLocation::CurrentIfDebug())
            } else {
                Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(
                    it,
                    Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug()),
                )
            };
            let mut value = DirectHandle_JSAny::new();
            if !maybe_value.ToHandle_JSAny_DirectHandle_JSAny_ptr(&raw mut value) {
                return Nothing_bool();
            }
            PropertyDescriptor::set_value(desc, value);
            // 5b. Set D.[[Writable]] to the value of X's [[Writable]] attribute
            PropertyDescriptor::set_writable(desc, (attrs as i32 & READ_ONLY as i32) == 0);
        } else {
            // 6. Else X is an accessor property, so
            let accessor_pair = Cast_AccessorPair_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
            let holder_realm = DirectHandle_NativeContext::new_Tagged_NativeContext(
                *optional_Tagged_NativeContext::__Cr_value_51438(&mut Self::GetCreationContext(
                    LookupIterator::GetHolder_JSReceiver(it).op_arrow().op_arrow().op_arrow(),
                )),
                isolate,
            );
            // 6a. Set D.[[Get]] to the value of X's [[Get]] attribute.
            PropertyDescriptor::set_get(
                desc,
                DirectHandle_e0a8::new_JSAny(AccessorPair::GetComponent(
                    isolate,
                    holder_realm,
                    accessor_pair,
                    ACCESSOR_GETTER,
                )),
            );
            // 6b. Set D.[[Set]] to the value of X's [[Set]] attribute.
            PropertyDescriptor::set_set(
                desc,
                DirectHandle_e0a8::new_JSAny(AccessorPair::GetComponent(
                    isolate,
                    holder_realm,
                    accessor_pair,
                    ACCESSOR_SETTER,
                )),
            );
        }
        // 7. Set D.[[Enumerable]] to the value of X's [[Enumerable]] attribute.
        PropertyDescriptor::set_enumerable(desc, (attrs as i32 & DONT_ENUM as i32) == 0);
        // 8. Set D.[[Configurable]] to the value of X's [[Configurable]] attribute.
        PropertyDescriptor::set_configurable(desc, (attrs as i32 & DONT_DELETE as i32) == 0);
        Just_bool_148(true)
    }

    pub unsafe fn SetIntegrityLevel(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        level_: PropertyAttributes,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsJSObject_Tagged_HeapObject(receiver.op_deref().base) {
            let object = Cast_JSObject_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
            if !JSObject::HasSloppyArgumentsElements(object.op_arrow().op_arrow().op_arrow())
                && !IsJSModuleNamespace_Tagged_HeapObject(object.op_deref().base)
            {
                // Prevent memory leaks by not adding unnecessary transitions.
                let test = JSObject::TestIntegrityLevel(isolate, object, level_);
                if test.IsEmpty() {
                    return Nothing_bool();
                }
                if Maybe_bool::FromJust_const(&raw const test) {
                    return test;
                }
                if level_ as i32 == SEALED as i32 {
                    return JSObject::PreventExtensionsWithTransition_4(isolate, object, should_throw);
                } else {
                    return JSObject::PreventExtensionsWithTransition_5(isolate, object, should_throw);
                }
            }
        }
        if Self::PreventExtensions(isolate, receiver, should_throw).IsEmpty() {
            return Nothing_bool();
        }
        let mut keys = DirectHandle_FixedArray::new();
        if !Self::OwnPropertyKeys(isolate, receiver).To_FixedArray(&raw mut keys) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        let mut no_conf = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf, false);
        let mut no_conf_no_write = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf_no_write, false);
        PropertyDescriptor::set_writable(&raw mut no_conf_no_write, false);
        let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        if level_ as i32 == SEALED as i32 {
            for i in 0..keys_len {
                let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::get(
                        keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    isolate,
                );
                if Self::DefineOwnProperty(
                    isolate,
                    receiver,
                    key,
                    &raw mut no_conf,
                    Just_ShouldThrow_148(kThrowOnError),
                )
                .IsEmpty()
                {
                    return Nothing_bool();
                }
            }
            return Just_bool_148(true);
        }
        for i in 0..keys_len {
            let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                isolate,
            );
            let mut current_desc = PropertyDescriptor::new();
            let owned = Self::GetOwnPropertyDescriptor_Isolate_ptr(isolate, receiver, key, &raw mut current_desc);
            if owned.IsEmpty() {
                return Nothing_bool();
            }
            if Maybe_bool::FromJust_const(&raw const owned) {
                let mut desc = *if PropertyDescriptor::IsAccessorDescriptor(&raw mut current_desc) {
                    &raw mut no_conf
                } else {
                    &raw mut no_conf_no_write
                };
                if Self::DefineOwnProperty(isolate, receiver, key, &raw mut desc, Just_ShouldThrow_148(kThrowOnError))
                    .IsEmpty()
                {
                    return Nothing_bool();
                }
            }
        }
        Just_bool_148(true)
    }
}

pub unsafe fn GenericTestIntegrityLevel(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    level_: PropertyAttributes,
) -> Maybe_bool {
    let extensible = JSReceiver::IsExtensible(isolate, receiver);
    if extensible.IsEmpty() {
        return Nothing_bool();
    }
    if Maybe_bool::FromJust_const(&raw const extensible) {
        return Just_bool_148(false);
    }
    let mut keys = DirectHandle_FixedArray::new();
    if !JSReceiver::OwnPropertyKeys(isolate, receiver).To_FixedArray(&raw mut keys) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let mut current_desc = PropertyDescriptor::new();
        let owned = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(isolate, receiver, key, &raw mut current_desc);
        if owned.IsEmpty() {
            return Nothing_bool();
        }
        if Maybe_bool::FromJust_const(&raw const owned) {
            if PropertyDescriptor::configurable(&raw const current_desc) {
                return Just_bool_148(false);
            }
            if level_ as i32 == FROZEN as i32
                && PropertyDescriptor::IsDataDescriptor(&raw mut current_desc)
                && PropertyDescriptor::writable(&raw const current_desc)
            {
                return Just_bool_148(false);
            }
        }
    }
    Just_bool_148(true)
}

impl JSReceiver {
    pub unsafe fn TestIntegrityLevel(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        level_: PropertyAttributes,
    ) -> Maybe_bool {
        if !IsCustomElementsReceiverMap(HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject))
        {
            return JSObject::TestIntegrityLevel(
                isolate,
                Cast_JSObject_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
                level_,
            );
        }
        GenericTestIntegrityLevel(isolate, receiver, level_)
    }

    pub unsafe fn PreventExtensions(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsJSProxy_Tagged_HeapObject(object.op_deref().base) {
            return JSProxy::PreventExtensions(
                Cast_JSProxy_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                should_throw,
            );
        }
        if IsWasmObject_Tagged_HeapObject(object.op_deref().base) {
            if kThrowOnError as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        JSObject::PreventExtensions(
            isolate,
            Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            should_throw,
        )
    }

    pub unsafe fn IsExtensible(isolate: *mut Isolate, object: DirectHandle_JSReceiver) -> Maybe_bool {
        if IsJSProxy_Tagged_HeapObject(object.op_deref().base) {
            return JSProxy::IsExtensible(Cast_JSProxy_JSReceiver_DirectHandle(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        if IsWasmObject_Tagged_HeapObject(object.op_deref().base) {
            return Just_bool_148(false);
        }
        Just_bool_148(JSObject::IsExtensible(
            isolate,
            Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
        ))
    }

    // static
    pub unsafe fn ToPrimitive_DirectHandle(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle_Object {
        let mut exotic_to_prim = DirectHandle_Object::new();
        if !Object::GetMethod(
            isolate,
            receiver,
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::to_primitive_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object(&raw mut exotic_to_prim)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !IsUndefined(exotic_to_prim.op_deref()) {
            let hint_string = DirectHandle_Object::new_String__DirectHandle_String_(Factory::ToPrimitiveHintString(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = DirectHandle_Object::new();
            if !Execution::Call(
                isolate,
                exotic_to_prim,
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(&raw const hint_string, 1),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut result)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if IsPrimitive(result.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result);
            }
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate__), message_template::kCannotConvertToPrimitive)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        Self::OrdinaryToPrimitive_DirectHandle(
            isolate,
            receiver,
            if hint == to_primitive_hint::kString {
                ordinary_to_primitive_hint::kString
            } else {
                ordinary_to_primitive_hint::kNumber
            },
        )
    }

    pub unsafe fn ToPrimitive_Handle(
        isolate: *mut Isolate,
        receiver: Handle_JSReceiver,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle_Object {
        let mut exotic_to_prim = DirectHandle_Object::new();
        if !Object::GetMethod(
            isolate,
            DirectHandle_JSReceiver::new_JSReceiver(receiver),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::to_primitive_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object(&raw mut exotic_to_prim)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !IsUndefined(exotic_to_prim.op_deref()) {
            let hint_string = DirectHandle_Object::new_String__DirectHandle_String_(Factory::ToPrimitiveHintString(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = Handle_Object::new();
            if !Execution::Call(
                isolate,
                exotic_to_prim,
                DirectHandle_Object::new_JSReceiver(receiver),
                Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(&raw const hint_string, 1),
            )
            .To_Object(&raw mut result)
            {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if IsPrimitive(result.op_deref()) {
                return MaybeHandle_Object::new_Object(result);
            }
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate__), message_template::kCannotConvertToPrimitive)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        Self::OrdinaryToPrimitive_Handle(
            isolate,
            DirectHandle_JSReceiver::new_JSReceiver(receiver),
            if hint == to_primitive_hint::kString {
                ordinary_to_primitive_hint::kString
            } else {
                ordinary_to_primitive_hint::kNumber
            },
        )
    }

    // static
    pub unsafe fn OrdinaryToPrimitive_DirectHandle(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeDirectHandle_Object {
        let mut method_names: [DirectHandle_String_; 2] = {
            let mut v_1 = rt::room!([DirectHandle_String_; 2]);
            rt::construct_array(&raw mut v_1 as *mut DirectHandle_String_, 2usize, |e_2| {
                *e_2 = DirectHandle_String_::new()
            });
            v_1
        };
        match hint {
            ordinary_to_primitive_hint::kNumber => {
                method_names[0] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::valueOf_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                method_names[1] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::toString_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            ordinary_to_primitive_hint::kString => {
                method_names[0] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::toString_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                method_names[1] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::valueOf_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle_Object::new();
            if !Self::GetProperty_DirectHandle_Name(
                isolate,
                receiver,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut method)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if IsCallable(method.op_deref()) {
                let mut result = DirectHandle_Object::new();
                if !Execution::Call(
                    isolate,
                    method,
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    Vector_const_DirectHandle_Object::new(),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut result)
                {
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if IsPrimitive(result.op_deref()) {
                    return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result);
                }
            }
        }
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kCannotConvertToPrimitive)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn OrdinaryToPrimitive_Handle(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeHandle_Object {
        let mut method_names: [DirectHandle_String_; 2] = {
            let mut v_1 = rt::room!([DirectHandle_String_; 2]);
            rt::construct_array(&raw mut v_1 as *mut DirectHandle_String_, 2usize, |e_2| {
                *e_2 = DirectHandle_String_::new()
            });
            v_1
        };
        match hint {
            ordinary_to_primitive_hint::kNumber => {
                method_names[0] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::valueOf_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                method_names[1] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::toString_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            ordinary_to_primitive_hint::kString => {
                method_names[0] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::toString_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                method_names[1] = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::valueOf_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle_Object::new();
            if !Self::GetProperty_DirectHandle_Name(
                isolate,
                receiver,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut method)
            {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if IsCallable(method.op_deref()) {
                let mut result = Handle_Object::new();
                if !Execution::Call(
                    isolate,
                    method,
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    Vector_const_DirectHandle_Object::new(),
                )
                .To_Object(&raw mut result)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if IsPrimitive(result.op_deref()) {
                    return MaybeHandle_Object::new_Object(result);
                }
            }
        }
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kCannotConvertToPrimitive)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeHandle_Object::new_NullMaybeType(kNullMaybe)
    }
}

pub unsafe fn FastGetOwnValuesOrEntries(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    get_entries: bool,
    result: *mut Handle_FixedArray,
) -> Maybe_bool {
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(
            Cast_JSReceiver_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                as *const HeapObject,
        ),
        isolate,
    );
    if !IsJSObjectMap(map.op_deref()) {
        return Just_bool_148(false);
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
        return Just_bool_148(false);
    }
    let object = DirectHandle_JSObject::new_Tagged_JSObject(
        Cast_JSObject_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let mut descriptors =
        DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
    let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()) as u32;
    let this_1 = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
    let number_of_own_elements: usize = ((**(this_1 as *const *const ElementsAccessor_vtable)).GetCapacity)(
        this_1,
        rt::same_bytes(object.op_deref()),
        rt::same_bytes(JSObject::elements(object.op_arrow().op_arrow().op_arrow())),
    );
    if number_of_own_elements.wrapping_add(number_of_own_descriptors as usize) > FixedArray::kMaxLength as usize {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArrayLength)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Nothing_bool();
    }
    // The static cast is safe after the range check right above.
    let values_or_entries = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        number_of_own_descriptors.wrapping_add(number_of_own_elements as u32),
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let mut count: u32 = 0;
    if JSObject::elements(object.op_arrow().op_arrow().op_arrow())
        .base
        .base
        .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        let this_2 = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        if ((**(this_2 as *const *const ElementsAccessor_vtable)).CollectValuesOrEntries)(
            this_2,
            isolate,
            rt::same_bytes(object),
            rt::same_bytes(DirectHandle_FixedArray::new_FixedArray(values_or_entries)),
            number_of_own_elements as u32,
            get_entries,
            &raw mut count,
            ENUMERABLE_STRINGS,
        )
        .IsEmpty()
        {
            return Nothing_bool();
        }
    }
    // We may have already lost stability, if CollectValuesOrEntries had
    // side-effects.
    let mut stable: bool = map
        .op_deref()
        .base
        .base
        .op_eq_1_usize(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).base.base);
    if stable {
        DirectHandle_DescriptorArray::SetValue(
            &raw mut descriptors,
            Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
        );
    }
    let mut range_1 = InternalIndex_Range::new(number_of_own_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let index = InternalIndex::op_deref(&raw mut begin_1);
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let next_key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                DescriptorArray::GetKey(descriptors.op_arrow().op_arrow().op_arrow(), index),
                isolate,
            );
            if !IsString_Tagged_HeapObject(next_key.op_deref().base) {
                break 'next;
            }
            let mut prop_value = DirectHandle_Object::new();
            // Directly decode from the descriptor array if |from| did not change shape.
            if stable {
                let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), index);
                if !details.IsEnumerable() {
                    break 'next;
                }
                if details.kind() == property_kind::kData {
                    if details.location() == property_location::kDescriptor {
                        prop_value = direct_handle_Object(
                            DescriptorArray::GetStrongValue(descriptors.op_arrow().op_arrow().op_arrow(), index),
                            isolate,
                        );
                    } else {
                        let representation: Representation = details.representation();
                        let field_index = FieldIndex::ForDetails(map.op_deref(), details);
                        prop_value = DirectHandle_Object::new_JSAny(JSObject::FastPropertyAt(
                            isolate,
                            object,
                            representation,
                            field_index,
                        ));
                    }
                } else {
                    let mut it = rt::room!(LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                        &raw mut it,
                        isolate,
                        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
                        next_key,
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut prop_value) {
                        return Maybe_bool::new_NullMaybeType(kNullMaybe);
                    }
                    stable = HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base)
                        .base
                        .base
                        .op_eq_1_usize(map.op_deref().base.base);
                    DirectHandle_DescriptorArray::SetValue(
                        &raw mut descriptors,
                        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
                    );
                }
            } else {
                // If the map did change, do a slower lookup. We are still guaranteed that
                // the object has a simple shape, and that the key is a name.
                let mut it = rt::room!(LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    &raw mut it,
                    isolate,
                    DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
                    next_key,
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                if !LookupIterator::IsFound(&raw const it) {
                    break 'next;
                }
                if !LookupIterator::IsEnumerable(&raw const it) {
                    break 'next;
                }
                if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut prop_value) {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
            }
            if get_entries {
                prop_value = MakeEntryPair_DirectHandle_Object(
                    isolate,
                    DirectHandle_Object::new_Name_DirectHandle_Name(next_key),
                    prop_value,
                );
            }
            TaggedArrayBase_FixedArray_Object::set(
                values_or_entries.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                count,
                prop_value.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            count = count.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    *result = FixedArray::RightTrimOrEmpty_Handle(isolate, values_or_entries, count);
    Just_bool_148(true)
}

pub unsafe fn GetOwnValuesOrEntries(
    isolate: *mut Isolate,
    object: DirectHandle_JSReceiver,
    filter: PropertyFilter,
    try_fast_path: bool,
    get_entries: bool,
) -> MaybeDirectHandle_FixedArray {
    let mut values_or_entries = Handle_FixedArray::new();
    if try_fast_path && filter as i32 == ENUMERABLE_STRINGS as i32 {
        let fast_values_or_entries =
            FastGetOwnValuesOrEntries(isolate, object, get_entries, &raw mut values_or_entries);
        if fast_values_or_entries.IsNothing() {
            return MaybeDirectHandle_FixedArray::new();
        }
        if Maybe_bool::FromJust_const(&raw const fast_values_or_entries) {
            return MaybeDirectHandle_FixedArray::new_FixedArray(values_or_entries);
        }
    }
    let key_filter = (filter as i32 & !(ONLY_ENUMERABLE as i32)) as PropertyFilter;
    let mut keys = DirectHandle_FixedArray::new();
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        object,
        key_collection_mode::kOwnOnly,
        key_filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return MaybeDirectHandle_FixedArray::new_NullMaybeType(kNullMaybe);
    }
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    values_or_entries = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        keys_len,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let mut length: u32 = 0;
    for i in 0..keys_len {
        let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            Cast_Name_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if (filter as i32 & ONLY_ENUMERABLE as i32) != 0 {
            let mut descriptor = PropertyDescriptor::new();
            let did_get_descriptor = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
                isolate,
                object,
                DirectHandle_Object::new_Name_DirectHandle_Name(key),
                &raw mut descriptor,
            );
            if did_get_descriptor.IsEmpty() {
                return MaybeDirectHandle_FixedArray::new();
            }
            if !Maybe_bool::FromJust_const(&raw const did_get_descriptor)
                || !PropertyDescriptor::enumerable(&raw const descriptor)
            {
                continue;
            }
        }
        let mut value = DirectHandle_Object::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            key,
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut value)
        {
            return MaybeDirectHandle_FixedArray::new_NullMaybeType(kNullMaybe);
        }
        if get_entries {
            let entry_storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                2,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set(
                entry_storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                entry_storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                1,
                value.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            value = DirectHandle_Object::new_JSArray(Factory::NewJSArrayWithElements_u32(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(entry_storage),
                PACKED_ELEMENTS,
                2,
                allocation_type::kYoung,
            ));
        }
        TaggedArrayBase_FixedArray_Object::set(
            values_or_entries.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            length,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        length = length.wrapping_add(1);
    }
    MaybeDirectHandle_FixedArray::new_FixedArray(FixedArray::RightTrimOrEmpty_Handle(
        isolate,
        values_or_entries,
        length,
    ))
}

impl JSReceiver {
    pub unsafe fn GetOwnValues(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle_FixedArray {
        GetOwnValuesOrEntries(isolate, object, filter, try_fast_path, false)
    }

    pub unsafe fn GetOwnEntries(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle_FixedArray {
        GetOwnValuesOrEntries(isolate, object, filter, try_fast_path, true)
    }

    pub unsafe fn SetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        value: DirectHandle_Object,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsWasmObject_Tagged_HeapObject(object.op_deref().base) {
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        if IsJSProxy_Tagged_HeapObject(object.op_deref().base) {
            if !IsJSReceiver(value.op_deref()) && !IsNull(value.op_deref()) {
                if should_throw as i32 == kDontThrow as i32 {
                    return Just_bool_148(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Object(
                                Isolate::factory(isolate),
                                message_template::kProtoObjectOrNull,
                                value,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Nothing_bool();
                }
            }
            return JSProxy::SetPrototype(
                isolate,
                Cast_JSProxy_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
                Cast_JSPrototype_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
                from_javascript,
                should_throw,
            );
        }
        JSObject::SetPrototype(
            isolate,
            Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            value,
            from_javascript,
            should_throw,
        )
    }

    pub unsafe fn HasProxyInPrototype(this: *mut Self, isolate: *mut Isolate) -> bool {
        {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor(
                &raw mut iter,
                isolate,
                Tagged_JSReceiver::new_JSReceiver_ptr(this),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                if IsJSProxy_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(&raw const iter).base) {
                    return true;
                }
                PrototypeIterator::AdvanceIgnoringProxies(&raw mut iter);
            }
        }
        false
    }

    pub unsafe fn IsCodeLike(this: *const Self, isolate: *mut Isolate) -> bool {
        let maybe_constructor = Map::GetConstructor(HeapObject::map(this as *const HeapObject).op_arrow());
        if !IsJSFunction(maybe_constructor) {
            return false;
        }
        if !SharedFunctionInfo::IsApiFunction(
            JSFunction::shared(
                Cast_JSFunction_Object_Tagged(maybe_constructor, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .op_arrow(),
        ) {
            return false;
        }
        let instance_template = Tagged_Object::new_TaggedImpl_1_usize(
            FunctionTemplateInfo::GetInstanceTemplate(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        Cast_JSFunction_Object_Tagged(maybe_constructor, SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            )
            .base
            .base,
        );
        if IsUndefined(instance_template) {
            return false;
        }
        ObjectTemplateInfo::code_like(
            Cast_ObjectTemplateInfo_Object_Tagged(instance_template, SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }
}

impl JSObject {
    // static
    pub unsafe fn New(
        constructor: DirectHandle_JSFunction,
        new_target: DirectHandle_JSReceiver,
        site: DirectHandle_AllocationSite,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeHandle_JSObject {
        // If called through new, new.target can be:
        // - a subclass of constructor,
        // - a proxy wrapper around constructor, or
        // - the constructor itself.
        // If called through Reflect.construct, it's guaranteed to be a constructor.
        let isolate = Isolate::Current();
        let mut initial_map = DirectHandle_Map::new();
        if !JSFunction::GetDerivedMap(isolate, constructor, new_target)
            .To_Map_DirectHandle_Map_ptr(&raw mut initial_map)
        {
            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        let result = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(site),
            new_js_object_type,
        );
        MaybeHandle_JSObject::new_JSObject(result)
    }

    // static
    pub unsafe fn NewWithMap(
        isolate: *mut Isolate,
        initial_map: DirectHandle_Map,
        site: DirectHandle_AllocationSite,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeDirectHandle_JSObject {
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(site),
            new_js_object_type,
        ));
        MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(result)
    }

    // 9.1.12 ObjectCreate ( proto [ , internalSlotsList ] )
    // Notice: This is NOT 19.1.2.2 Object.create ( O, Properties )
    pub unsafe fn ObjectCreate(
        isolate: *mut Isolate,
        prototype: DirectHandle_JSPrototype,
    ) -> MaybeDirectHandle_JSObject {
        // Generate the map with the specified {prototype} based on the Object
        // function's initial map from the current native context.
        let map = Map::GetObjectCreateMap(isolate, prototype);
        // Actually allocate the object.
        MaybeDirectHandle_JSObject::new_JSObject(Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map))
    }
}

impl JSArray {
    #[inline(never)]
    pub unsafe fn HasReadOnlyLengthSlowPath(array: DirectHandle_JSArray) -> bool {
        // Look at the object.
        let isolate = Isolate::Current();
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(array),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(array),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let _cmp = base_CmpEQImpl_State_State_State_State_424_ec6b3(
            LookupIterator::ACCESSOR,
            LookupIterator::state(&raw const it),
        );
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::IsReadOnly(&raw const it)
    }
}

impl JSObject {
    #[inline(never)]
    pub unsafe fn MakeElementsWritable(isolate: *mut Isolate, object: DirectHandle_JSObject) {
        let raw_elems = Cast_FixedArray_FixedArrayBase_Tagged(
            Self::elements(object.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let elems = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(raw_elems, isolate);
        let writable_elems = DirectHandle_FixedArray::new_FixedArray(Factory::CopyFixedArrayWithMap(
            Isolate::factory(isolate),
            elems,
            DirectHandle_Map::new_Map(FactoryBase_Factory::fixed_array_map(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            allocation_type::kYoung,
        ));
        Self::set_elements(
            object.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArrayBase::new_FixedArray(writable_elems.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
}

// For FATAL in JSObject::GetHeaderSize
pub unsafe fn NonAPIInstanceTypeToString(instance_type: InstanceType) -> *const i8 {
    match instance_type {
        INTERNALIZED_TWO_BYTE_STRING_TYPE => return c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
        EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => return c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
        INTERNALIZED_ONE_BYTE_STRING_TYPE => return c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
        EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => return c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
        UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        SEQ_TWO_BYTE_STRING_TYPE => return c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
        CONS_TWO_BYTE_STRING_TYPE => return c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
        EXTERNAL_TWO_BYTE_STRING_TYPE => return c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
        SLICED_TWO_BYTE_STRING_TYPE => return c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
        THIN_TWO_BYTE_STRING_TYPE => return c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
        SEQ_ONE_BYTE_STRING_TYPE => return c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
        CONS_ONE_BYTE_STRING_TYPE => return c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
        EXTERNAL_ONE_BYTE_STRING_TYPE => return c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
        SLICED_ONE_BYTE_STRING_TYPE => return c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
        THIN_ONE_BYTE_STRING_TYPE => return c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
        UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => return c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
        UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => return c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
        SHARED_SEQ_TWO_BYTE_STRING_TYPE => return c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
        SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => return c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
        SHARED_SEQ_ONE_BYTE_STRING_TYPE => return c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
        SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => return c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
        SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        SYMBOL_TYPE => return c"SYMBOL_TYPE".as_ptr(),
        BIG_INT_BASE_TYPE => return c"BIG_INT_BASE_TYPE".as_ptr(),
        HEAP_NUMBER_TYPE => return c"HEAP_NUMBER_TYPE".as_ptr(),
        ODDBALL_TYPE => return c"ODDBALL_TYPE".as_ptr(),
        PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => return c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
        PROMISE_REJECT_REACTION_JOB_TASK_TYPE => return c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
        ASYNC_RESUME_TASK_TYPE => return c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
        CALLABLE_TASK_TYPE => return c"CALLABLE_TASK_TYPE".as_ptr(),
        CALLBACK_TASK_TYPE => return c"CALLBACK_TASK_TYPE".as_ptr(),
        PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => return c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
        LOAD_HANDLER_TYPE => return c"LOAD_HANDLER_TYPE".as_ptr(),
        STORE_HANDLER_TYPE => return c"STORE_HANDLER_TYPE".as_ptr(),
        ACCESS_CHECK_INFO_TYPE => return c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
        ACCESSOR_PAIR_TYPE => return c"ACCESSOR_PAIR_TYPE".as_ptr(),
        ALIASED_ARGUMENTS_ENTRY_TYPE => return c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
        ARRAY_BOILERPLATE_DESCRIPTION_TYPE => return c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
        ASYNC_GENERATOR_REQUEST_TYPE => return c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
        BREAK_POINT_TYPE => return c"BREAK_POINT_TYPE".as_ptr(),
        BREAK_POINT_INFO_TYPE => return c"BREAK_POINT_INFO_TYPE".as_ptr(),
        BYTECODE_WRAPPER_TYPE => return c"BYTECODE_WRAPPER_TYPE".as_ptr(),
        CALL_SITE_INFO_TYPE => return c"CALL_SITE_INFO_TYPE".as_ptr(),
        CLASS_BOILERPLATE_TYPE => return c"CLASS_BOILERPLATE_TYPE".as_ptr(),
        CLASS_POSITIONS_TYPE => return c"CLASS_POSITIONS_TYPE".as_ptr(),
        CODE_WRAPPER_TYPE => return c"CODE_WRAPPER_TYPE".as_ptr(),
        DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
        ENUM_CACHE_TYPE => return c"ENUM_CACHE_TYPE".as_ptr(),
        ERROR_STACK_DATA_TYPE => return c"ERROR_STACK_DATA_TYPE".as_ptr(),
        FEEDBACK_CELL_TYPE => return c"FEEDBACK_CELL_TYPE".as_ptr(),
        FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
        FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
        MODULE_REQUEST_TYPE => return c"MODULE_REQUEST_TYPE".as_ptr(),
        PROMISE_CAPABILITY_TYPE => return c"PROMISE_CAPABILITY_TYPE".as_ptr(),
        PROMISE_REACTION_TYPE => return c"PROMISE_REACTION_TYPE".as_ptr(),
        PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
        PROTOTYPE_INFO_TYPE => return c"PROTOTYPE_INFO_TYPE".as_ptr(),
        PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
        REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => return c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
        REG_EXP_DATA_WRAPPER_TYPE => return c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
        SCRIPT_TYPE => return c"SCRIPT_TYPE".as_ptr(),
        SCRIPT_OR_MODULE_TYPE => return c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
        SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => return c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
        STACK_FRAME_INFO_TYPE => return c"STACK_FRAME_INFO_TYPE".as_ptr(),
        STACK_TRACE_INFO_TYPE => return c"STACK_TRACE_INFO_TYPE".as_ptr(),
        TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
        TUPLE2_TYPE => return c"TUPLE2_TYPE".as_ptr(),
        WASM_EXCEPTION_TAG_TYPE => return c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
        UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
        UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr();
        }
        UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
        UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr();
        }
        REG_EXP_DATA_TYPE => return c"REG_EXP_DATA_TYPE".as_ptr(),
        ATOM_REG_EXP_DATA_TYPE => return c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
        IR_REG_EXP_DATA_TYPE => return c"IR_REG_EXP_DATA_TYPE".as_ptr(),
        WASM_FUNCTION_DATA_TYPE => return c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
        WASM_CAPI_FUNCTION_DATA_TYPE => return c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
        WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
        BYTECODE_ARRAY_TYPE => return c"BYTECODE_ARRAY_TYPE".as_ptr(),
        CODE_TYPE => return c"CODE_TYPE".as_ptr(),
        DEBUG_INFO_TYPE => return c"DEBUG_INFO_TYPE".as_ptr(),
        INTERPRETER_DATA_TYPE => return c"INTERPRETER_DATA_TYPE".as_ptr(),
        WASM_DISPATCH_TABLE_TYPE => return c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
        WASM_INTERNAL_FUNCTION_TYPE => return c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
        WASM_SUSPENDER_OBJECT_TYPE => return c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
        WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
        PROTECTED_FIXED_ARRAY_TYPE => return c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
        PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        TRUSTED_BYTE_ARRAY_TYPE => return c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
        TRUSTED_FIXED_ARRAY_TYPE => return c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
        TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        INSTRUCTION_STREAM_TYPE => return c"INSTRUCTION_STREAM_TYPE".as_ptr(),
        SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
        TRUSTED_FOREIGN_TYPE => return c"TRUSTED_FOREIGN_TYPE".as_ptr(),
        WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
        WASM_IMPORT_DATA_TYPE => return c"WASM_IMPORT_DATA_TYPE".as_ptr(),
        MAP_TYPE => return c"MAP_TYPE".as_ptr(),
        WASM_CUSTOM_MAP_TYPE => return c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
        FOREIGN_TYPE => return c"FOREIGN_TYPE".as_ptr(),
        FIXED_ARRAY_TYPE => return c"FIXED_ARRAY_TYPE".as_ptr(),
        HASH_TABLE_TYPE => return c"HASH_TABLE_TYPE".as_ptr(),
        EPHEMERON_HASH_TABLE_TYPE => return c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
        GLOBAL_DICTIONARY_TYPE => return c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
        NAME_DICTIONARY_TYPE => return c"NAME_DICTIONARY_TYPE".as_ptr(),
        NAME_TO_INDEX_HASH_TABLE_TYPE => return c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
        NUMBER_DICTIONARY_TYPE => return c"NUMBER_DICTIONARY_TYPE".as_ptr(),
        REGISTERED_SYMBOL_TABLE_TYPE => return c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
        SIMPLE_NAME_DICTIONARY_TYPE => return c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
        SIMPLE_NUMBER_DICTIONARY_TYPE => return c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
        ORDERED_HASH_MAP_TYPE => return c"ORDERED_HASH_MAP_TYPE".as_ptr(),
        ORDERED_HASH_SET_TYPE => return c"ORDERED_HASH_SET_TYPE".as_ptr(),
        ORDERED_NAME_DICTIONARY_TYPE => return c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
        WEAK_FIXED_ARRAY_TYPE => return c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        TRANSITION_ARRAY_TYPE => return c"TRANSITION_ARRAY_TYPE".as_ptr(),
        BYTE_ARRAY_TYPE => return c"BYTE_ARRAY_TYPE".as_ptr(),
        CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
        FIXED_DOUBLE_ARRAY_TYPE => return c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
        OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
        REG_EXP_MATCH_INFO_TYPE => return c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
        SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
        WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
        AWAIT_CONTEXT_TYPE => return c"AWAIT_CONTEXT_TYPE".as_ptr(),
        BLOCK_CONTEXT_TYPE => return c"BLOCK_CONTEXT_TYPE".as_ptr(),
        CATCH_CONTEXT_TYPE => return c"CATCH_CONTEXT_TYPE".as_ptr(),
        DEBUG_EVALUATE_CONTEXT_TYPE => return c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
        EVAL_CONTEXT_TYPE => return c"EVAL_CONTEXT_TYPE".as_ptr(),
        FUNCTION_CONTEXT_TYPE => return c"FUNCTION_CONTEXT_TYPE".as_ptr(),
        MODULE_CONTEXT_TYPE => return c"MODULE_CONTEXT_TYPE".as_ptr(),
        NATIVE_CONTEXT_TYPE => return c"NATIVE_CONTEXT_TYPE".as_ptr(),
        SCRIPT_CONTEXT_TYPE => return c"SCRIPT_CONTEXT_TYPE".as_ptr(),
        WITH_CONTEXT_TYPE => return c"WITH_CONTEXT_TYPE".as_ptr(),
        TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
        TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
        TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
        TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
        TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
        TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
        TURBOFAN_BITSET_TYPE_TYPE => return c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
        TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
        TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => return c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
        TURBOFAN_RANGE_TYPE_TYPE => return c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
        TURBOFAN_UNION_TYPE_TYPE => return c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
        SMALL_ORDERED_HASH_MAP_TYPE => return c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
        SMALL_ORDERED_HASH_SET_TYPE => return c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
        SMALL_ORDERED_NAME_DICTIONARY_TYPE => return c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
        FUNCTION_TEMPLATE_INFO_TYPE => return c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
        OBJECT_TEMPLATE_INFO_TYPE => return c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
        DICTIONARY_TEMPLATE_INFO_TYPE => return c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
        SOURCE_TEXT_MODULE_TYPE => return c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
        SYNTHETIC_MODULE_TYPE => return c"SYNTHETIC_MODULE_TYPE".as_ptr(),
        ACCESSOR_INFO_TYPE => return c"ACCESSOR_INFO_TYPE".as_ptr(),
        ALLOCATION_SITE_TYPE => return c"ALLOCATION_SITE_TYPE".as_ptr(),
        ARRAY_LIST_TYPE => return c"ARRAY_LIST_TYPE".as_ptr(),
        CELL_TYPE => return c"CELL_TYPE".as_ptr(),
        CONTEXT_CELL_TYPE => return c"CONTEXT_CELL_TYPE".as_ptr(),
        COVERAGE_INFO_TYPE => return c"COVERAGE_INFO_TYPE".as_ptr(),
        CPP_GCMANAGED_BASE_TYPE => return c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
        CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
        DESCRIPTOR_ARRAY_TYPE => return c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
        DOUBLE_STRING_CACHE_TYPE => return c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
        EMBEDDER_DATA_ARRAY_TYPE => return c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
        FEEDBACK_METADATA_TYPE => return c"FEEDBACK_METADATA_TYPE".as_ptr(),
        FEEDBACK_VECTOR_TYPE => return c"FEEDBACK_VECTOR_TYPE".as_ptr(),
        FILLER_TYPE => return c"FILLER_TYPE".as_ptr(),
        FREE_SPACE_TYPE => return c"FREE_SPACE_TYPE".as_ptr(),
        HASH_SEED_WRAPPER_TYPE => return c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
        HOLE_TYPE => return c"HOLE_TYPE".as_ptr(),
        INTERCEPTOR_INFO_TYPE => return c"INTERCEPTOR_INFO_TYPE".as_ptr(),
        MEGA_DOM_HANDLER_TYPE => return c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
        ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => return c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
        PREPARSE_DATA_TYPE => return c"PREPARSE_DATA_TYPE".as_ptr(),
        PROPERTY_ARRAY_TYPE => return c"PROPERTY_ARRAY_TYPE".as_ptr(),
        PROPERTY_CELL_TYPE => return c"PROPERTY_CELL_TYPE".as_ptr(),
        SCOPE_INFO_TYPE => return c"SCOPE_INFO_TYPE".as_ptr(),
        SCRIPT_CONTEXT_TABLE_TYPE => return c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
        SHARED_FUNCTION_INFO_TYPE => return c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
        SORT_STATE_TYPE => return c"SORT_STATE_TYPE".as_ptr(),
        SWISS_NAME_DICTIONARY_TYPE => return c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
        UNINITIALIZED_HEAP_NUMBER_TYPE => return c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
        WASM_CONTINUATION_OBJECT_TYPE => return c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
        WASM_FAST_API_CALL_DATA_TYPE => return c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
        WASM_FUNC_REF_TYPE => return c"WASM_FUNC_REF_TYPE".as_ptr(),
        WASM_NULL_TYPE => return c"WASM_NULL_TYPE".as_ptr(),
        WASM_RESUME_DATA_TYPE => return c"WASM_RESUME_DATA_TYPE".as_ptr(),
        WASM_STACK_OBJECT_TYPE => return c"WASM_STACK_OBJECT_TYPE".as_ptr(),
        WASM_STRING_VIEW_ITER_TYPE => return c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
        WASM_TYPE_INFO_TYPE => return c"WASM_TYPE_INFO_TYPE".as_ptr(),
        WEAK_ARRAY_LIST_TYPE => return c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
        WEAK_CELL_TYPE => return c"WEAK_CELL_TYPE".as_ptr(),
        WASM_ARRAY_TYPE => return c"WASM_ARRAY_TYPE".as_ptr(),
        WASM_STRUCT_TYPE => return c"WASM_STRUCT_TYPE".as_ptr(),
        JS_PROXY_TYPE => return c"JS_PROXY_TYPE".as_ptr(),
        JS_OBJECT_TYPE => return c"JS_OBJECT_TYPE".as_ptr(),
        JS_MODULE_NAMESPACE_TYPE => return c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
        JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
        JS_GLOBAL_OBJECT_TYPE => return c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
        JS_GLOBAL_PROXY_TYPE => return c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
        JS_SPECIAL_API_OBJECT_TYPE => return c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
        JS_PRIMITIVE_WRAPPER_TYPE => return c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
        JS_API_OBJECT_TYPE => return c"JS_API_OBJECT_TYPE".as_ptr(),
        JS_LAST_DUMMY_API_OBJECT_TYPE => return c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
        JS_DATA_VIEW_TYPE => return c"JS_DATA_VIEW_TYPE".as_ptr(),
        JS_RAB_GSAB_DATA_VIEW_TYPE => return c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
        JS_TYPED_ARRAY_TYPE => return c"JS_TYPED_ARRAY_TYPE".as_ptr(),
        JS_DETACHED_TYPED_ARRAY_TYPE => return c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
        JS_ARRAY_BUFFER_TYPE => return c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
        JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
        JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
        BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        JS_ARRAY_CONSTRUCTOR_TYPE => return c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        JS_PROMISE_CONSTRUCTOR_TYPE => return c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
        JS_REG_EXP_CONSTRUCTOR_TYPE => return c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
        JS_CLASS_CONSTRUCTOR_TYPE => return c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
        JS_BOUND_FUNCTION_TYPE => return c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
        JS_WRAPPED_FUNCTION_TYPE => return c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
        JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        JS_ITERATOR_PROTOTYPE_TYPE => return c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        JS_OBJECT_PROTOTYPE_TYPE => return c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
        JS_PROMISE_PROTOTYPE_TYPE => return c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
        JS_REG_EXP_PROTOTYPE_TYPE => return c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
        JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        JS_SET_PROTOTYPE_TYPE => return c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
        JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
        JS_ITERATOR_CONCAT_HELPER_TYPE => return c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_DROP_HELPER_TYPE => return c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_FILTER_HELPER_TYPE => return c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_MAP_HELPER_TYPE => return c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_TAKE_HELPER_TYPE => return c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_ZIP_HELPER_TYPE => return c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
        JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
        JS_MAP_KEY_ITERATOR_TYPE => return c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
        JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
        JS_MAP_VALUE_ITERATOR_TYPE => return c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
        JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
        JS_SET_VALUE_ITERATOR_TYPE => return c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
        JS_DISPOSABLE_STACK_BASE_TYPE => return c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
        JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
        JS_SYNC_DISPOSABLE_STACK_TYPE => return c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
        JS_GENERATOR_OBJECT_TYPE => return c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
        JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
        JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
        JS_MAP_TYPE => return c"JS_MAP_TYPE".as_ptr(),
        JS_SET_TYPE => return c"JS_SET_TYPE".as_ptr(),
        JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => return c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
        JS_PROMISE_TYPE => return c"JS_PROMISE_TYPE".as_ptr(),
        JS_WEAK_MAP_TYPE => return c"JS_WEAK_MAP_TYPE".as_ptr(),
        JS_WEAK_SET_TYPE => return c"JS_WEAK_SET_TYPE".as_ptr(),
        JS_ARGUMENTS_OBJECT_TYPE => return c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
        JS_ARRAY_TYPE => return c"JS_ARRAY_TYPE".as_ptr(),
        JS_ARRAY_ITERATOR_TYPE => return c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
        JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
        JS_COLLATOR_TYPE => return c"JS_COLLATOR_TYPE".as_ptr(),
        JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
        JS_DATE_TYPE => return c"JS_DATE_TYPE".as_ptr(),
        JS_DATE_TIME_FORMAT_TYPE => return c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
        JS_DISPLAY_NAMES_TYPE => return c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
        JS_DURATION_FORMAT_TYPE => return c"JS_DURATION_FORMAT_TYPE".as_ptr(),
        JS_ERROR_TYPE => return c"JS_ERROR_TYPE".as_ptr(),
        JS_EXTERNAL_OBJECT_TYPE => return c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
        JS_FINALIZATION_REGISTRY_TYPE => return c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
        JS_LIST_FORMAT_TYPE => return c"JS_LIST_FORMAT_TYPE".as_ptr(),
        JS_LOCALE_TYPE => return c"JS_LOCALE_TYPE".as_ptr(),
        JS_MESSAGE_OBJECT_TYPE => return c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
        JS_NUMBER_FORMAT_TYPE => return c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
        JS_PLURAL_RULES_TYPE => return c"JS_PLURAL_RULES_TYPE".as_ptr(),
        JS_RAW_JSON_TYPE => return c"JS_RAW_JSON_TYPE".as_ptr(),
        JS_REG_EXP_TYPE => return c"JS_REG_EXP_TYPE".as_ptr(),
        JS_REG_EXP_STRING_ITERATOR_TYPE => return c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
        JS_RELATIVE_TIME_FORMAT_TYPE => return c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
        JS_SEGMENT_ITERATOR_TYPE => return c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
        JS_SEGMENTER_TYPE => return c"JS_SEGMENTER_TYPE".as_ptr(),
        JS_SEGMENTS_TYPE => return c"JS_SEGMENTS_TYPE".as_ptr(),
        JS_SHADOW_REALM_TYPE => return c"JS_SHADOW_REALM_TYPE".as_ptr(),
        JS_STRING_ITERATOR_TYPE => return c"JS_STRING_ITERATOR_TYPE".as_ptr(),
        JS_TEMPORAL_DURATION_TYPE => return c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
        JS_TEMPORAL_INSTANT_TYPE => return c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
        JS_TEMPORAL_PLAIN_DATE_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
        JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
        JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
        JS_TEMPORAL_PLAIN_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
        JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
        JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
        JS_V8_BREAK_ITERATOR_TYPE => return c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
        JS_VALID_ITERATOR_WRAPPER_TYPE => return c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
        JS_WEAK_REF_TYPE => return c"JS_WEAK_REF_TYPE".as_ptr(),
        WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
        WASM_EXCEPTION_PACKAGE_TYPE => return c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
        WASM_GLOBAL_OBJECT_TYPE => return c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
        WASM_INSTANCE_OBJECT_TYPE => return c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
        WASM_MEMORY_OBJECT_TYPE => return c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
        WASM_MODULE_OBJECT_TYPE => return c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
        WASM_SUSPENDING_OBJECT_TYPE => return c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
        WASM_TABLE_OBJECT_TYPE => return c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
        WASM_TAG_OBJECT_TYPE => return c"WASM_TAG_OBJECT_TYPE".as_ptr(),
        WASM_VALUE_OBJECT_TYPE => return c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSObject {
    // LINT.IfChange(get_header_size)
    pub unsafe fn GetHeaderSize_InstanceType(type_: InstanceType) -> i32 {
        match type_ {
            JS_SPECIAL_API_OBJECT_TYPE | JS_API_OBJECT_TYPE => {
                JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::kHeaderSize
            }
            JS_ITERATOR_PROTOTYPE_TYPE
            | JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | JS_OBJECT_PROTOTYPE_TYPE
            | JS_OBJECT_TYPE
            | JS_PROMISE_PROTOTYPE_TYPE
            | JS_REG_EXP_PROTOTYPE_TYPE
            | JS_SET_ITERATOR_PROTOTYPE_TYPE
            | JS_SET_PROTOTYPE_TYPE
            | JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | JS_TYPED_ARRAY_PROTOTYPE_TYPE
            | JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | JS_ARGUMENTS_OBJECT_TYPE
            | JS_ERROR_TYPE => Self::kHeaderSize,
            JS_GENERATOR_OBJECT_TYPE => size_of::<JSGeneratorObject>() as i32,
            JS_ASYNC_FUNCTION_OBJECT_TYPE => size_of::<JSAsyncFunctionObject>() as i32,
            JS_ASYNC_GENERATOR_OBJECT_TYPE => size_of::<JSAsyncGeneratorObject>() as i32,
            JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => size_of::<JSAsyncFromSyncIterator>() as i32,
            JS_GLOBAL_PROXY_TYPE => JSGlobalProxy::kHeaderSize,
            JS_GLOBAL_OBJECT_TYPE => JSGlobalObject::kHeaderSize,
            JS_BOUND_FUNCTION_TYPE => JSBoundFunction::kHeaderSize,
            JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => JSFunctionWithoutPrototype::kHeaderSize,
            JS_FUNCTION_TYPE
            | JS_CLASS_CONSTRUCTOR_TYPE
            | JS_PROMISE_CONSTRUCTOR_TYPE
            | JS_REG_EXP_CONSTRUCTOR_TYPE
            | JS_ARRAY_CONSTRUCTOR_TYPE
            | UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => JSFunctionWithPrototype::kHeaderSize,
            JS_PRIMITIVE_WRAPPER_TYPE => size_of::<JSPrimitiveWrapper>() as i32,
            JS_DATE_TYPE => size_of::<JSDate>() as i32,
            JS_DISPOSABLE_STACK_BASE_TYPE => size_of::<JSDisposableStackBase>() as i32,
            JS_ASYNC_DISPOSABLE_STACK_TYPE => size_of::<JSAsyncDisposableStack>() as i32,
            JS_SYNC_DISPOSABLE_STACK_TYPE => size_of::<JSSyncDisposableStack>() as i32,
            JS_ARRAY_TYPE => JSArray::kHeaderSize,
            JS_ARRAY_BUFFER_TYPE => JSArrayBuffer::kHeaderSize,
            JS_ARRAY_ITERATOR_TYPE => size_of::<JSArrayIterator>() as i32,
            JS_TYPED_ARRAY_TYPE => JSTypedArray::kHeaderSize,
            JS_DETACHED_TYPED_ARRAY_TYPE => JSTypedArray::kHeaderSize,
            JS_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::kHeaderSize,
            JS_RAB_GSAB_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::kHeaderSize,
            JS_SET_TYPE => size_of::<JSSet>() as i32,
            JS_MAP_TYPE => size_of::<JSMap>() as i32,
            JS_SET_KEY_VALUE_ITERATOR_TYPE | JS_SET_VALUE_ITERATOR_TYPE => JSCollectionIterator::kHeaderSize,
            JS_MAP_KEY_ITERATOR_TYPE | JS_MAP_KEY_VALUE_ITERATOR_TYPE | JS_MAP_VALUE_ITERATOR_TYPE => {
                JSCollectionIterator::kHeaderSize
            }
            JS_WEAK_REF_TYPE => size_of::<JSWeakRef>() as i32,
            JS_FINALIZATION_REGISTRY_TYPE => JSFinalizationRegistry::kHeaderSize,
            JS_WEAK_MAP_TYPE => size_of::<JSWeakMap>() as i32,
            JS_WEAK_SET_TYPE => size_of::<JSWeakSet>() as i32,
            JS_PROMISE_TYPE => size_of::<JSPromise>() as i32,
            JS_REG_EXP_TYPE => JSRegExp::kHeaderSize,
            JS_REG_EXP_STRING_ITERATOR_TYPE => size_of::<JSRegExpStringIterator>() as i32,
            JS_MESSAGE_OBJECT_TYPE => size_of::<JSMessageObject>() as i32,
            JS_EXTERNAL_OBJECT_TYPE => size_of::<JSExternalObject>() as i32,
            JS_SHADOW_REALM_TYPE => size_of::<JSShadowRealm>() as i32,
            JS_STRING_ITERATOR_TYPE => size_of::<JSStringIterator>() as i32,
            JS_ITERATOR_MAP_HELPER_TYPE => size_of::<JSIteratorMapHelper>() as i32,
            JS_ITERATOR_FILTER_HELPER_TYPE => size_of::<JSIteratorFilterHelper>() as i32,
            JS_ITERATOR_TAKE_HELPER_TYPE => size_of::<JSIteratorTakeHelper>() as i32,
            JS_ITERATOR_DROP_HELPER_TYPE => size_of::<JSIteratorDropHelper>() as i32,
            JS_ITERATOR_FLAT_MAP_HELPER_TYPE => size_of::<JSIteratorFlatMapHelper>() as i32,
            JS_ITERATOR_CONCAT_HELPER_TYPE => size_of::<JSIteratorConcatHelper>() as i32,
            JS_ITERATOR_ZIP_HELPER_TYPE => size_of::<JSIteratorZipHelper>() as i32,
            JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => size_of::<JSIteratorZipKeyedHelper>() as i32,
            JS_MODULE_NAMESPACE_TYPE => JSModuleNamespace::kHeaderSize,
            JS_DEFERRED_MODULE_NAMESPACE_TYPE => JSModuleNamespace::kHeaderSize,
            JS_TEMPORAL_DURATION_TYPE => size_of::<JSTemporalDuration>() as i32,
            JS_TEMPORAL_INSTANT_TYPE => size_of::<JSTemporalInstant>() as i32,
            JS_TEMPORAL_PLAIN_DATE_TYPE => size_of::<JSTemporalPlainDate>() as i32,
            JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => size_of::<JSTemporalPlainDateTime>() as i32,
            JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => size_of::<JSTemporalPlainMonthDay>() as i32,
            JS_TEMPORAL_PLAIN_TIME_TYPE => size_of::<JSTemporalPlainTime>() as i32,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => size_of::<JSTemporalPlainYearMonth>() as i32,
            JS_TEMPORAL_ZONED_DATE_TIME_TYPE => size_of::<JSTemporalZonedDateTime>() as i32,
            JS_VALID_ITERATOR_WRAPPER_TYPE => size_of::<JSValidIteratorWrapper>() as i32,
            JS_WRAPPED_FUNCTION_TYPE => JSWrappedFunction::kHeaderSize,
            JS_RAW_JSON_TYPE => Self::kHeaderSize,
            JS_V8_BREAK_ITERATOR_TYPE => JSV8BreakIterator::kHeaderSize,
            JS_COLLATOR_TYPE => JSCollator::kHeaderSize,
            JS_DATE_TIME_FORMAT_TYPE => JSDateTimeFormat::kHeaderSize,
            JS_DISPLAY_NAMES_TYPE => JSDisplayNames::kHeaderSize,
            JS_DURATION_FORMAT_TYPE => JSDurationFormat::kHeaderSize,
            JS_LIST_FORMAT_TYPE => JSListFormat::kHeaderSize,
            JS_LOCALE_TYPE => JSLocale::kHeaderSize,
            JS_NUMBER_FORMAT_TYPE => JSNumberFormat::kHeaderSize,
            JS_PLURAL_RULES_TYPE => JSPluralRules::kHeaderSize,
            JS_RELATIVE_TIME_FORMAT_TYPE => JSRelativeTimeFormat::kHeaderSize,
            JS_SEGMENT_ITERATOR_TYPE => JSSegmentIterator::kHeaderSize,
            JS_SEGMENTER_TYPE => JSSegmenter::kHeaderSize,
            JS_SEGMENTS_TYPE => JSSegments::kHeaderSize,
            WASM_CUSTOM_MAP_WRAPPER_TYPE => WasmCustomMapWrapper::kHeaderSize,
            WASM_GLOBAL_OBJECT_TYPE => WasmGlobalObject::kHeaderSize,
            WASM_INSTANCE_OBJECT_TYPE => WasmInstanceObject::kHeaderSize,
            WASM_MEMORY_OBJECT_TYPE => WasmMemoryObject::kHeaderSize,
            WASM_MODULE_OBJECT_TYPE => WasmModuleObject::kHeaderSize,
            WASM_TABLE_OBJECT_TYPE => WasmTableObject::kHeaderSize,
            WASM_VALUE_OBJECT_TYPE => Self::kHeaderSize,
            WASM_TAG_OBJECT_TYPE => WasmTagObject::kHeaderSize,
            WASM_EXCEPTION_PACKAGE_TYPE => Self::kHeaderSize,
            WASM_STACK_OBJECT_TYPE => WasmStackObject::kHeaderSize,
            WASM_SUSPENDING_OBJECT_TYPE => WasmSuspendingObject::kHeaderSize,
            _ => {
                // Special type check for API Objects because they are in a large variable
                // instance type range.
                if IsJSApiObject_InstanceType(type_) {
                    return JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::kHeaderSize;
                }
                V8_Fatal(c"unexpected instance type: %s\n".as_ptr(), rt::va!(NonAPIInstanceTypeToString(type_)))
            }
        }
    }

    pub unsafe fn GetPropertyWithFailedAccessCheck(it: *mut LookupIterator) -> MaybeHandle_JSAny {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder_JSObject(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let mut result = Handle_JSAny::new();
            let mut done = false;
            if !GetPropertyWithInterceptorInternal(it, interceptor, &raw mut done).To_JSAny(&raw mut result) {
                return MaybeHandle_JSAny::new_NullMaybeType(kNullMaybe);
            }
            if done {
                return MaybeHandle_JSAny::new_JSAny(result);
            }
        }
        // Cross-Origin [[Get]] of Well-Known Symbols does not throw, and returns
        // undefined.
        let name = LookupIterator::GetName(it);
        if IsSymbol_Tagged_HeapObject(name.op_deref().base)
            && Symbol::is_well_known_symbol(
                Cast_Symbol_Name_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        {
            return MaybeHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase_Factory
            ));
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return MaybeHandle_JSAny::new_NullMaybeType(kNullMaybe);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetPropertyAttributesWithFailedAccessCheck(it: *mut LookupIterator) -> Maybe_PropertyAttributes {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder_JSObject(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let result = GetPropertyAttributesWithInterceptorInternal(it, interceptor);
            if Isolate::has_exception(isolate) {
                return Nothing_PropertyAttributes();
            }
            if result.FromMaybe(&ABSENT) as i32 != ABSENT as i32 {
                return result;
            }
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return Nothing_PropertyAttributes();
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetPropertyWithFailedAccessCheck(
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder_JSObject(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let mut result: InterceptorResult = 0;
            if !Maybe_InterceptorResult::To(
                &SetPropertyWithInterceptorInternal(it, interceptor, should_throw, value),
                &raw mut result,
            ) {
                // An exception was thrown in the interceptor. Propagate.
                return Nothing_bool();
            }
            match result {
                interceptor_result::kFalse => {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_87de(
                                    Isolate::factory(isolate),
                                    message_template::kStrictCannotSetProperty,
                                    LookupIterator::GetName(it),
                                    LookupIterator::GetReceiver(it),
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                interceptor_result::kTrue => return Just_bool_148(true),
                interceptor_result::kNotIntercepted => {
                    // Fall through to report failed access check.
                }
                _ => {}
            }
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return Nothing_bool();
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetNormalizedProperty(
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        mut details: PropertyDetails,
    ) -> Maybe_bool {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let hash = Name::hash(name.op_arrow().op_arrow().op_arrow());
        if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            let global_obj = Cast_JSGlobalObject_459d(object, SourceLocation::CurrentIfDebug());
            let mut dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                JSGlobalObject::global_dictionary(global_obj.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
                isolate,
            );
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let entry = HashTable_GlobalDictionary_a754::FindEntry(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                roots,
                name,
                hash as i32,
            );
            if entry.is_not_found() {
                let cell_type: PropertyCellType = if IsUndefined(value.op_deref()) {
                    property_cell_type::kUndefined
                } else {
                    property_cell_type::kConstant
                };
                details = details.set_cell_type(cell_type);
                let cell =
                    Factory::NewPropertyCell(Isolate::factory(isolate), name, details, value, allocation_type::kOld);
                if !BaseNameDictionary_GlobalDictionary_1cb1::Add_DirectHandle(
                    isolate,
                    dictionary,
                    name,
                    DirectHandle_Object::new_PropertyCell(cell),
                    details,
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .To_GlobalDictionary(&raw mut dictionary)
                {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
                JSGlobalObject::set_global_dictionary(
                    global_obj.op_arrow().op_arrow().op_arrow(),
                    dictionary.op_deref(),
                    kReleaseStore,
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                PropertyCell::PrepareForAndSetValue(isolate, dictionary, entry, value, details);
            }
        } else {
            let mut dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                isolate,
            );
            let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                isolate,
                name,
            );
            if entry.is_not_found() {
                if !BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
                    isolate,
                    dictionary,
                    name,
                    value,
                    details,
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .To_NameDictionary(&raw mut dictionary)
                {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
                JSReceiver::SetProperties(
                    object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
                    Tagged_3308::new_NameDictionary(dictionary.op_deref()),
                );
            } else {
                let original_details = Dictionary_NameDictionary_67b6::DetailsAt(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    entry,
                );
                let enumeration_index: i32 = original_details.dictionary_index();
                details = details.set_index(enumeration_index);
                Dictionary_NameDictionary_67b6::SetEntry(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(name.op_deref().base.base),
                    value.op_deref(),
                    details,
                );
            }
            // TODO(pthier): Add flags to swiss dictionaries.
            if Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate) {
                NameDictionary::set_may_have_interesting_properties(dictionary.op_arrow().op_arrow().op_arrow(), true);
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn SetNormalizedElement(
        object: DirectHandle_JSObject,
        index: u32,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) {
        let isolate = Isolate::Current();
        let mut dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
            Cast_NumberDictionary_16ea(
                Self::elements(object.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        dictionary = NumberDictionary::Set_DirectHandle(isolate, dictionary, index, value, object, details);
        Self::set_elements(
            object.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArrayBase::new_NumberDictionary(dictionary.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn JSObjectShortPrint(this: *mut Self, accumulator: *mut StringStream) {
        match Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow()) as i32 {
            2120 /* JS_ARRAY_TYPE */ => {
                let length: f64 = if IsUndefined(JSArray::length(Cast_JSArray_JSObject(this, SourceLocation::CurrentIfDebug()).op_arrow()).base) { 0.0 } else { Object::NumberValue_Tagged_Number(JSArray::length(Cast_JSArray_JSObject(this, SourceLocation::CurrentIfDebug()).op_arrow())) };
                StringStream::Add_u32(accumulator, string_view { __data_: c"<JSArray[%u]>".as_ptr(), __size_: 13 }, rt::f64_to_u32(length));
            }
            2082 /* JS_BOUND_FUNCTION_TYPE */ => {
                let bound_function = Cast_JSBoundFunction_JSObject(this, SourceLocation::CurrentIfDebug());
                StringStream::Add(accumulator, string_view { __data_: c"<JSBoundFunction".as_ptr(), __size_: 16 });
                StringStream::Add_void_ptr(accumulator, string_view { __data_: c" (BoundTargetFunction %p)>".as_ptr(), __size_: 26 }, JSBoundFunction::bound_target_function(bound_function.op_arrow()).base.base.ptr() as *mut rt::c_void);
            }
            2117 /* JS_WEAK_MAP_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSWeakMap>".as_ptr(), __size_: 11 });
            }
            2118 /* JS_WEAK_SET_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSWeakSet>".as_ptr(), __size_: 11 });
            }
            2138 /* JS_REG_EXP_TYPE */ => {
                let isolate = Isolate::Current();
                StringStream::Add(accumulator, string_view { __data_: c"<JSRegExp".as_ptr(), __size_: 9 });
                let regexp = Cast_JSRegExp_JSObject(this, SourceLocation::CurrentIfDebug());
                StringStream::Add(accumulator, string_view { __data_: c" ".as_ptr(), __size_: 1 });
                String_::StringShortPrint(Cast_String__String__Tagged(JSRegExp::source(regexp.op_arrow(), IsolateForSandbox::new_Isolate(isolate)), SourceLocation::CurrentIfDebug()).op_arrow(), accumulator);
                StringStream::Add(accumulator, string_view { __data_: c">".as_ptr(), __size_: 1 });
            }
            2079 /* JS_PROMISE_CONSTRUCTOR_TYPE */ | 2080 /* JS_REG_EXP_CONSTRUCTOR_TYPE */ | 2078 /* JS_ARRAY_CONSTRUCTOR_TYPE */ | 2077 /* UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2073 /* INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2074 /* UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2071 /* INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2075 /* UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2072 /* INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2067 /* BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2066 /* BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2076 /* UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2069 /* FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2070 /* FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2068 /* FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE */ | 2081 /* JS_CLASS_CONSTRUCTOR_TYPE */ | 2064 /* JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE */ | 2065 /* JS_FUNCTION_TYPE */ => {
                let function = Cast_JSFunction_JSObject(this, SourceLocation::CurrentIfDebug());
                let mut fun_name = SharedFunctionInfo::DebugNameCStr(JSFunction::shared(function.op_arrow()).op_arrow());
                let _fun_name = rt::guard(&raw mut fun_name);
                if *fun_name.op_index(0) != 0 {
                    StringStream::Add(accumulator, string_view { __data_: c"<JSFunction ".as_ptr(), __size_: 12 });
                    StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(fun_name.get()));
                } else {
                    StringStream::Add(accumulator, string_view { __data_: c"<JSFunction".as_ptr(), __size_: 11 });
                }
                if (*v8_flags.p()).trace_file_names.to_bool() {
                    let mut script = Tagged_Script::new();
                    if TryCast_Script_HeapObject_Tagged(SharedFunctionInfo::script(JSFunction::shared(function.op_arrow()).op_arrow()), &raw mut script) {
                        let source_name = Script::name(script.op_arrow());
                        let mut str_ = Tagged_String_::new();
                        if TryCast_String__Object_Tagged(source_name, &raw mut str_) {
                            if String_::length(str_.op_arrow()) > 0 {
                                StringStream::Add(accumulator, string_view { __data_: c" <".as_ptr(), __size_: 2 });
                                StringStream::Put_Tagged_String_(accumulator, str_);
                                StringStream::Add(accumulator, string_view { __data_: c">".as_ptr(), __size_: 1 });
                            }
                        }
                    }
                }
                StringStream::Add_void_ptr(accumulator, string_view { __data_: c" (sfi = %p)".as_ptr(), __size_: 11 }, JSFunction::shared(function.op_arrow()).base.base.ptr() as *mut rt::c_void);
                StringStream::Put(accumulator, b'>' as i8);
            }
            2110 /* JS_GENERATOR_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSGenerator>".as_ptr(), __size_: 13 });
            }
            2111 /* JS_ASYNC_FUNCTION_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSAsyncFunctionObject>".as_ptr(), __size_: 23 });
            }
            2112 /* JS_ASYNC_GENERATOR_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JS AsyncGenerator>".as_ptr(), __size_: 19 });
            }
            2134 /* JS_MESSAGE_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSMessageObject>".as_ptr(), __size_: 17 });
            }
            2130 /* JS_EXTERNAL_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<JSExternalObject>".as_ptr(), __size_: 18 });
            }
            263 /* CPP_HEAP_EXTERNAL_OBJECT_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<CppHeapExternalObject>".as_ptr(), __size_: 23 });
            }
            262 /* CPP_GCMANAGED_BASE_TYPE */ => {
                StringStream::Add(accumulator, string_view { __data_: c"<CppGCManagedBase>".as_ptr(), __size_: 18 });
            }
            _ => {
                let map_of_this = HeapObject::map(&raw const (*this).base.base);
                let constructor = Map::GetConstructor(map_of_this.op_arrow());
                let mut printed: bool = false;
                let is_global_proxy = Is_JSGlobalProxy(&raw const (*this).base.base);
                if IsJSFunction(constructor) {
                    let sfi = JSFunction::shared(Cast_JSFunction_Object_Tagged(constructor, SourceLocation::CurrentIfDebug()).op_arrow());
                    let constructor_name = SharedFunctionInfo::Name(sfi.op_arrow());
                    if String_::length(constructor_name.op_arrow()) > 0 {
                        StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(if is_global_proxy { c"<GlobalObject ".as_ptr() } else { c"<".as_ptr() }));
                        StringStream::Put_Tagged_String_(accumulator, constructor_name);
                        StringStream::Add_const_i8_ptr_Tagged_Map(accumulator, string_view { __data_: c" %smap = %p".as_ptr(), __size_: 11 }, if Map::is_deprecated(map_of_this.op_arrow()) { c"deprecated-".as_ptr() } else { rt::EMPTY.as_ptr() }, map_of_this);
                        printed = true;
                    }
                } else if IsFunctionTemplateInfo(constructor) {
                    StringStream::Add(accumulator, string_view { __data_: c"<RemoteObject>".as_ptr(), __size_: 14 });
                    printed = true;
                }
                if !printed {
                    StringStream::Add(accumulator, string_view { __data_: c"<JS".as_ptr(), __size_: 3 });
                    if is_global_proxy {
                        StringStream::Add(accumulator, string_view { __data_: c"GlobalProxy".as_ptr(), __size_: 11 });
                    } else if Is_JSGlobalObject(&raw const (*this).base.base) {
                        StringStream::Add(accumulator, string_view { __data_: c"GlobalObject".as_ptr(), __size_: 12 });
                    } else {
                        StringStream::Add(accumulator, string_view { __data_: c"Object".as_ptr(), __size_: 6 });
                    }
                }
                if Is_JSPrimitiveWrapper(&raw const (*this).base.base) {
                    StringStream::Add(accumulator, string_view { __data_: c" value = ".as_ptr(), __size_: 9 });
                    ShortPrint_StringStream_ptr(JSPrimitiveWrapper::value(Cast_JSPrimitiveWrapper_JSObject(this, SourceLocation::CurrentIfDebug()).op_arrow()).base, accumulator);
                }
                StringStream::Put(accumulator, b'>' as i8);
            }
        }
    }

    pub unsafe fn PrintElementsTransition(
        file: *mut _IO_FILE,
        object: DirectHandle_JSObject,
        from_kind: ElementsKind,
        from_elements: DirectHandle_FixedArrayBase,
        to_kind: ElementsKind,
        to_elements: DirectHandle_FixedArrayBase,
    ) {
        if from_kind != to_kind {
            rt::large!(os, OFStream);
            OFStream::ctor(os, file);
            let _os = rt::guard(os);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"elements transition [".as_ptr()),
                            ElementsKindToString(from_kind),
                        ),
                        c" -> ".as_ptr(),
                    ),
                    ElementsKindToString(to_kind),
                ),
                c"] in ".as_ptr(),
            );
            JavaScriptFrame::PrintTop(Isolate::Current(), file, false, true);
            PrintF__IO_FILE_ptr(file, c" for ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(object.op_deref().base.base, file);
            PrintF__IO_FILE_ptr(file, c" from ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(from_elements.op_deref().base.base, file);
            PrintF__IO_FILE_ptr(file, c" to ".as_ptr(), rt::va!());
            ShortPrint_1_usize__IO_FILE_ptr(to_elements.op_deref().base.base, file);
            PrintF__IO_FILE_ptr(file, c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn PrintInstanceMigration(
        this: *mut Self,
        file: *mut _IO_FILE,
        original_map: Tagged_Map,
        new_map: Tagged_Map,
    ) {
        if Map::is_dictionary_map(new_map.op_arrow()) {
            PrintF__IO_FILE_ptr(file, c"[migrating to slow]\n".as_ptr(), rt::va!());
            return;
        }
        PrintF__IO_FILE_ptr(file, c"[migrating]".as_ptr(), rt::va!());
        let o = Map::instance_descriptors(original_map.op_arrow());
        let n = Map::instance_descriptors(new_map.op_arrow());
        let mut range_1 = Map::IterateOwnDescriptors(original_map.op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let o_r: Representation = DescriptorArray::GetDetails(o.op_arrow(), i).representation();
            let n_r: Representation = DescriptorArray::GetDetails(n.op_arrow(), i).representation();
            let name = DescriptorArray::GetKey(o.op_arrow(), i);
            if IsString_Tagged_HeapObject(name.base) {
                String_::PrintOn__IO_FILE_ptr(
                    Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow(),
                    file,
                );
            } else {
                PrintF__IO_FILE_ptr(file, c"{symbol %p}".as_ptr(), rt::va!(name.base.base.ptr() as *mut rt::c_void));
            }
            if !o_r.Equals(n_r) {
                PrintF__IO_FILE_ptr(file, c":%s->%s ".as_ptr(), rt::va!(o_r.Mnemonic(), n_r.Mnemonic()));
            } else if DescriptorArray::GetDetails(o.op_arrow(), i).location() == property_location::kDescriptor
                && DescriptorArray::GetDetails(n.op_arrow(), i).location() == property_location::kField
            {
                PrintF__IO_FILE_ptr(file, c" ".as_ptr(), rt::va!());
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if Map::elements_kind(original_map.op_arrow()) != Map::elements_kind(new_map.op_arrow()) {
            PrintF__IO_FILE_ptr(
                file,
                c"elements_kind[%i->%i]".as_ptr(),
                rt::va!(
                    Map::elements_kind(original_map.op_arrow()) as i32,
                    Map::elements_kind(new_map.op_arrow()) as i32
                ),
            );
        }
        PrintF__IO_FILE_ptr(file, c"\n".as_ptr(), rt::va!());
    }

    // static
    pub unsafe fn IsUnmodifiedApiObject(o: FullObjectSlot) -> bool {
        let object: Tagged_Object = o.op_deref();
        if HeapObject::IsSmi_Object(object) {
            return false;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let map = HeapObject::map(heap_object.op_arrow());
        if !IsJSObject(map) {
            return false;
        }
        if !Self::IsDroppableApiObject(map) {
            return false;
        }
        let maybe_constructor = Map::GetConstructor(map.op_arrow());
        if !IsJSFunction(maybe_constructor) {
            return false;
        }
        let js_object = Cast_JSObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            Self::elements(js_object.op_arrow()).op_arrow(),
        )) != 0
        {
            return false;
        }
        // Check that the object is not a key in a WeakMap (over-approximation).
        if !IsUndefined(JSReceiver::GetIdentityHash(js_object.op_arrow() as *mut JSReceiver)) {
            return false;
        }
        let constructor = Cast_JSFunction_Object_Tagged(maybe_constructor, SourceLocation::CurrentIfDebug());
        JSFunction::initial_map(constructor.op_arrow()).base.base.op_eq_1_usize(map.base.base)
    }

    // static
    pub unsafe fn UpdatePrototypeUserRegistration(
        old_map: DirectHandle_Map,
        new_map: DirectHandle_Map,
        isolate: *mut Isolate,
    ) {
        let was_registered = Self::UnregisterPrototypeUser(old_map, isolate);
        if HeapObject::map(old_map.op_arrow().op_arrow().op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne_1_usize(HeapObject::map(new_map.op_arrow().op_arrow().op_arrow() as *const HeapObject).base.base)
        {
            let mut proto_info = Tagged_PrototypeInfo::new();
            if Map::TryGetPrototypeInfo(old_map.op_arrow().op_arrow().op_arrow(), &raw mut proto_info) {
                PrototypeInfo::ClearObjectCreateMap(proto_info.op_arrow());
            }
        }
        Map::set_prototype_info(
            new_map.op_arrow().op_arrow().op_arrow(),
            Map::prototype_info(old_map.op_arrow().op_arrow().op_arrow()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_info(
            old_map.op_arrow().op_arrow().op_arrow(),
            Tagged_b0e7::new_Smi(Smi::zero()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if (*v8_flags.p()).trace_prototype_users.to_bool() {
            PrintF(
                c"Moving prototype_info %p from map %p to map %p.\n".as_ptr(),
                rt::va!(
                    Map::prototype_info(new_map.op_arrow().op_arrow().op_arrow()).base.base.ptr() as *mut rt::c_void,
                    HeapObject::ptr(old_map.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void,
                    HeapObject::ptr(new_map.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void
                ),
            );
        }
        if was_registered {
            if Map::has_prototype_info(new_map.op_arrow().op_arrow().op_arrow()) {
                // The new map isn't registered with its prototype yet; reflect this fact
                // in the PrototypeInfo it just inherited from the old map.
                PrototypeInfo::set_registry_slot(
                    Cast_PrototypeInfo_7e68(
                        Map::prototype_info(new_map.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    PrototypeInfo::UNREGISTERED,
                );
            }
            Self::LazyRegisterPrototypeUser(new_map, isolate);
        }
    }

    // static
    pub unsafe fn NotifyMapChange(old_map: DirectHandle_Map, new_map: DirectHandle_Map, isolate: *mut Isolate) {
        if !Map::is_prototype_map(old_map.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        Self::InvalidatePrototypeChains(old_map.op_deref());
        // If the map was registered with its prototype before, ensure that it
        // registers with its new prototype now. This preserves the invariant that
        // when a map on a prototype chain is registered with its prototype, then
        // all prototypes further up the chain are also registered with their
        // respective prototypes.
        Self::UpdatePrototypeUserRegistration(old_map, new_map, isolate);
    }
}

// To migrate a fast instance to a fast map:
// - First check whether the instance needs to be rewritten. If not, simply
//   change the map.
// - Otherwise, allocate a fixed array large enough to hold all fields, in
//   addition to unused space.
// - Copy all existing properties in, in the following order: backing store
//   properties, unused fields, inobject properties.
// - If all allocation succeeded, commit the state atomically:
//   * Copy inobject properties from the backing store back into the object.
//   * Trim the difference in instance size of the object. This also cleanly
//     frees inobject properties that moved to the backing store.
//   * If there are properties left in the backing store, trim of the space used
//     to temporarily store the inobject properties.
//   * If there are properties left in the backing store, install the backing
//     store.
pub unsafe fn MigrateFastToFast(isolate: *mut Isolate, object: DirectHandle_JSObject, new_map: DirectHandle_Map) {
    let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    // In case of a regular transition.
    if Map::GetBackPointer(new_map.op_arrow().op_arrow().op_arrow()).base.op_eq_1_usize(old_map.op_deref().base.base) {
        // If the map does not add named properties, simply set the map.
        if Map::NumberOfOwnDescriptors(old_map.op_arrow().op_arrow().op_arrow())
            == Map::NumberOfOwnDescriptors(new_map.op_arrow().op_arrow().op_arrow())
        {
            HeapObject::set_map_Isolate(
                &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
                isolate,
                new_map.op_deref(),
                kReleaseStore,
            );
            return;
        }
        // If the map adds a new kDescriptor property, simply set the map.
        let details = Map::GetLastDescriptorDetails(new_map.op_arrow().op_arrow().op_arrow());
        if details.location() == property_location::kDescriptor {
            HeapObject::set_map_Isolate(
                &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
                isolate,
                new_map.op_deref(),
                kReleaseStore,
            );
            return;
        }
        // Check if we still have space in the {object}, in which case we
        // can also simply set the map (modulo a special case for mutable
        // double boxes).
        let index = FieldIndex::ForDetails(new_map.op_deref(), details);
        if index.is_inobject()
            || (index.outobject_array_index() as u32)
                < *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length(
                    JSReceiver::property_array(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver).op_arrow(),
                ))
        {
            // Allocate HeapNumbers for double fields.
            if index.is_double() {
                let mut value = FactoryBase_Factory::NewUninitializedHeapNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                );
                JSObject::FastPropertyAtPut(
                    object.op_arrow().op_arrow().op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            }
            HeapObject::set_map_Isolate(
                &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
                isolate,
                new_map.op_deref(),
                kReleaseStore,
            );
            return;
        }
        // This migration is a transition from a map that has run out of property
        // space. Extend the backing store.
        let grow_by: i32 = Map::UnusedPropertyFields(new_map.op_arrow().op_arrow().op_arrow()).wrapping_add(1);
        let old_storage = DirectHandle_PropertyArray::new(
            JSReceiver::property_array(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            isolate,
        );
        let new_storage = Factory::CopyPropertyArrayAndGrow(Isolate::factory(isolate), old_storage, grow_by as u32);
        // Properly initialize newly added property.
        let mut value = DirectHandle_Object::new();
        if details.representation().IsDouble() {
            value = DirectHandle_Object::new_UninitializedHeapNumber(
                FactoryBase_Factory::NewUninitializedHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            );
        } else {
            value = DirectHandle_Object::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        PropertyArray::set(
            new_storage.op_arrow().op_arrow().op_arrow(),
            index.outobject_array_index(),
            value.op_deref(),
        );
        // From here on we cannot fail and we shouldn't GC anymore.
        // Set the new property value and do the map transition.
        JSReceiver::SetProperties(
            object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
            Tagged_3308::new_PropertyArray(new_storage.op_deref()),
        );
        HeapObject::set_map_Isolate(
            &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            new_map.op_deref(),
            kReleaseStore,
        );
        return;
    }
    let mut old_number_of_fields: i32 = 0;
    let number_of_fields =
        Map::NumberOfFields(new_map.op_arrow().op_arrow().op_arrow(), concurrency_mode::kSynchronous);
    let inobject = Map::GetInObjectProperties(new_map.op_arrow().op_arrow().op_arrow());
    let unused = Map::UnusedPropertyFields(new_map.op_arrow().op_arrow().op_arrow());
    // Nothing to do if no functions were converted to fields and no smis were
    // converted to doubles.
    if !Map::InstancesNeedRewriting_i32(
        old_map.op_arrow().op_arrow().op_arrow(),
        new_map.op_deref(),
        number_of_fields,
        inobject,
        unused,
        &raw mut old_number_of_fields,
        concurrency_mode::kSynchronous,
    ) {
        HeapObject::set_map_Isolate(
            &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            new_map.op_deref(),
            kReleaseStore,
        );
        return;
    }
    let total_size: i32 = number_of_fields.wrapping_add(unused);
    let external: i32 = total_size.wrapping_sub(inobject);
    let array = Factory::NewPropertyArray(Isolate::factory(isolate), external as u32, allocation_type::kYoung);
    let inobject_props = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        inobject as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let old_descriptors =
        DirectHandle_DescriptorArray::new(Map::instance_descriptors(old_map.op_arrow().op_arrow().op_arrow()), isolate);
    let new_descriptors =
        DirectHandle_DescriptorArray::new(Map::instance_descriptors(new_map.op_arrow().op_arrow().op_arrow()), isolate);
    let old_nof = Map::NumberOfOwnDescriptors(old_map.op_arrow().op_arrow().op_arrow());
    let new_nof = Map::NumberOfOwnDescriptors(new_map.op_arrow().op_arrow().op_arrow());
    let mut range_1 = InternalIndex_Range::new(old_nof as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let details = DescriptorArray::GetDetails(new_descriptors.op_arrow().op_arrow().op_arrow(), i);
            if details.location() != property_location::kField {
                break 'next;
            }
            let old_details = DescriptorArray::GetDetails(old_descriptors.op_arrow().op_arrow().op_arrow(), i);
            let old_representation: Representation = old_details.representation();
            let representation: Representation = details.representation();
            let mut value = Handle_fe3d::new();
            if old_details.location() == property_location::kDescriptor {
                if old_details.kind() == property_kind::kAccessor {
                    if details.representation().IsDouble() {
                        value = Handle_fe3d::new_UninitializedHeapNumber(
                            FactoryBase_Factory::NewUninitializedHeapNumber_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory
                            ),
                        );
                    } else {
                        value = Handle_fe3d::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        ));
                    }
                } else {
                    value = Handle_fe3d::new_JSAny(handle_JSAny(
                        Cast_JSAny_Object_Tagged(
                            DescriptorArray::GetStrongValue(old_descriptors.op_arrow().op_arrow().op_arrow(), i),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ));
                }
            } else {
                let index = FieldIndex::ForDetails(old_map.op_deref(), old_details);
                value = Handle_fe3d::new_JSAny(handle_JSAny(
                    JSObject::RawFastPropertyAt(object.op_arrow().op_arrow().op_arrow(), index),
                    isolate,
                ));
                if !old_representation.IsDouble() && representation.IsDouble() {
                    value = Object::NewStorageFor(isolate, value, representation);
                } else if old_representation.IsDouble() && !representation.IsDouble() {
                    if IsUninitializedHeapNumber(value.op_deref().base) {
                        value = Handle_fe3d::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        ));
                    } else {
                        value = Handle_fe3d::new_JSAny(Object::WrapForRead_0_Isolate(
                            isolate,
                            Cast_JSAny_ac83(value, SourceLocation::CurrentIfDebug()),
                            old_representation,
                        ));
                    }
                }
            }
            let target_offset = DescriptorArray::GetOffsetInWords(new_descriptors.op_arrow().op_arrow().op_arrow(), i);
            if details.is_in_object() {
                let target_index: i32 = target_offset.wrapping_sub(Map::GetInObjectPropertiesStartInWords(
                    new_map.op_arrow().op_arrow().op_arrow(),
                ) as i32);
                TaggedArrayBase_FixedArray_Object::set(
                    inobject_props.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    target_index as u32,
                    value.op_deref().base,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                let target_index = PropertyArray::OffsetInWordsToIndex(target_offset);
                PropertyArray::set(array.op_arrow().op_arrow().op_arrow(), target_index, value.op_deref().base);
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let mut range_2 = InternalIndex_Range::new_usize(old_nof as usize, new_nof as usize);
    let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
    let end_2 = InternalIndex_Range::end(&raw mut range_2);
    while begin_2.op_ne(end_2) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_2);
            let details = DescriptorArray::GetDetails(new_descriptors.op_arrow().op_arrow().op_arrow(), i);
            if details.location() != property_location::kField {
                break 'next;
            }
            let mut value = DirectHandle_Object::new();
            if details.representation().IsDouble() {
                value = DirectHandle_Object::new_UninitializedHeapNumber(
                    FactoryBase_Factory::NewUninitializedHeapNumber_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    ),
                );
            } else {
                value = DirectHandle_Object::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            let target_offset = DescriptorArray::GetOffsetInWords(new_descriptors.op_arrow().op_arrow().op_arrow(), i);
            if details.is_in_object() {
                let target_index: i32 = target_offset.wrapping_sub(Map::GetInObjectPropertiesStartInWords(
                    new_map.op_arrow().op_arrow().op_arrow(),
                ) as i32);
                TaggedArrayBase_FixedArray_Object::set(
                    inobject_props.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    target_index as u32,
                    value.op_deref(),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                let target_index = PropertyArray::OffsetInWordsToIndex(target_offset);
                PropertyArray::set(array.op_arrow().op_arrow().op_arrow(), target_index, value.op_deref());
            }
        }
        InternalIndex::op_inc(&raw mut begin_2);
    }
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Copy (real) inobject properties. If necessary, stop at number_of_fields to
    // avoid overwriting |one_pointer_filler_map|.
    let limit: i32 = inobject.min(number_of_fields);
    for i in 0..limit {
        let index = FieldIndex::ForPropertyIndex(new_map.op_deref(), i, Representation::Tagged());
        let mut value = TaggedArrayBase_FixedArray_Object::get(
            inobject_props.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i as u32,
        );
        JSObject::FastPropertyAtPut(object.op_arrow().op_arrow().op_arrow(), index, value, UPDATE_WRITE_BARRIER);
    }
    JSReceiver::SetProperties(
        object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
        Tagged_3308::new_PropertyArray(array.op_deref()),
    );
    // Create filler object past the new instance size.
    let old_instance_size = Map::instance_size(old_map.op_arrow().op_arrow().op_arrow());
    let new_instance_size = Map::instance_size(new_map.op_arrow().op_arrow().op_arrow());
    let instance_size_delta: i32 = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::NotifyObjectSizeChange(
            heap,
            object.op_deref().base,
            old_instance_size,
            new_instance_size,
            ClearRecordedSlots::new(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_Isolate(
        &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
        isolate,
        new_map.op_deref(),
        kReleaseStore,
    );
}

pub unsafe fn MigrateFastToSlow(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    new_map: DirectHandle_Map,
    expected_additional_properties: i32,
) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    // Allocate new content.
    let real_size = Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
    let mut property_count = real_size;
    if expected_additional_properties > 0 {
        property_count = property_count.wrapping_add(expected_additional_properties);
    } else {
        // Make space for two more properties.
        let initial_capacity: i32 = NameDictionary::kInitialCapacity;
        property_count = property_count.wrapping_add(initial_capacity);
    }
    let mut dictionary = DirectHandle_NameDictionary::new();
    let ord_dictionary = DirectHandle_SwissNameDictionary::new();
    dictionary = Factory::NewNameDictionary(Isolate::factory(isolate), property_count);
    let descs =
        DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
    let mut range_1 = InternalIndex_Range::new(real_size as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
        let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i),
            isolate,
        );
        let mut value = DirectHandle_Object::new();
        if details.location() == property_location::kField {
            let index = FieldIndex::ForDetails(map.op_deref(), details);
            if details.kind() == property_kind::kData {
                value = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    JSObject::RawFastPropertyAt(object.op_arrow().op_arrow().op_arrow(), index),
                    isolate,
                ));
                if details.representation().IsDouble() {
                    if IsUninitializedHeapNumber(value.op_deref()) {
                        // This might happen when we are migrating a half-initialized
                        // object literal in order to replace this property with an
                        // accessor pair.
                        value = DirectHandle_Object::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        ));
                    } else {
                        let old_value = HeapNumber::value(
                            Cast_HeapNumber_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
                                .op_arrow()
                                .op_arrow()
                                .op_arrow(),
                        );
                        value = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            old_value,
                        ));
                    }
                }
            } else {
                value = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    JSObject::RawFastPropertyAt(object.op_arrow().op_arrow().op_arrow(), index),
                    isolate,
                ));
            }
        } else {
            value = direct_handle_Object(
                DescriptorArray::GetStrongValue(descs.op_arrow().op_arrow().op_arrow(), i),
                isolate,
            );
        }
        let constness: PropertyConstness = property_constness::kMutable;
        let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            details.kind(),
            details.attributes(),
            constness,
            0,
        );
        dictionary = BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
            isolate,
            dictionary,
            key,
            value,
            d,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        InternalIndex::op_inc(&raw mut begin_1);
    }
    // Copy the next enumeration index from instance descriptor.
    BaseNameDictionary_NameDictionary_b017::set_next_enumeration_index(
        dictionary.op_arrow().op_arrow().op_arrow() as *mut BaseNameDictionary_NameDictionary_b017,
        real_size.wrapping_add(1),
    );
    // TODO(pthier): Add flags to swiss dictionaries.
    NameDictionary::set_may_have_interesting_properties(
        dictionary.op_arrow().op_arrow().op_arrow(),
        Map::may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow()),
    );
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Resize the object in the heap if necessary.
    let old_instance_size = Map::instance_size(map.op_arrow().op_arrow().op_arrow());
    let new_instance_size = Map::instance_size(new_map.op_arrow().op_arrow().op_arrow());
    let instance_size_delta: i32 = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::NotifyObjectSizeChange(
            heap,
            object.op_deref().base,
            old_instance_size,
            new_instance_size,
            ClearRecordedSlots::new(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_Isolate(
        &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
        isolate,
        new_map.op_deref(),
        kReleaseStore,
    );
    JSReceiver::SetProperties(
        object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
        Tagged_3308::new_NameDictionary(dictionary.op_deref()),
    );
    // Ensure that in-object space of slow-mode object does not contain random
    // garbage.
    let inobject_properties = Map::GetInObjectProperties(new_map.op_arrow().op_arrow().op_arrow());
    if inobject_properties != 0 {
        for i in 0..inobject_properties {
            let index = FieldIndex::ForPropertyIndex(new_map.op_deref(), i, Representation::Tagged());
            JSObject::FastPropertyAtPut(
                object.op_arrow().op_arrow().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl JSObject {
    pub unsafe fn MigrateToMap(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        new_map: DirectHandle_Map,
        expected_additional_properties: i32,
    ) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base)
            .base
            .base
            .op_eq_1_usize(new_map.op_deref().base.base)
        {
            return;
        }
        let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        Self::NotifyMapChange(old_map, new_map, isolate);
        if Map::is_dictionary_map(old_map.op_arrow().op_arrow().op_arrow()) {
            rt::check!(
                Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()),
                V8_Fatal,
                c"new_map->is_dictionary_map()"
            );
            // Slow-to-slow migration is trivial.
            HeapObject::set_map_Isolate(
                &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
                isolate,
                new_map.op_deref(),
                kReleaseStore,
            );
        } else if !Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
            MigrateFastToFast(isolate, object, new_map);
            if Map::is_prototype_map(old_map.op_arrow().op_arrow().op_arrow()) {
                // Transfer ownership to the new map. Keep the descriptor pointer of the
                // old map intact because the concurrent marker might be iterating the
                // object with the old map.
                Map::set_owns_descriptors(old_map.op_arrow().op_arrow().op_arrow(), false);
            }
        } else {
            MigrateFastToSlow(isolate, object, new_map, expected_additional_properties);
        }
    }

    pub unsafe fn ForceSetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        proto: DirectHandle_JSPrototype,
    ) {
        // object.__proto__ = proto;
        let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let new_map =
            DirectHandle_Map::new_Map(Map::Copy_(isolate, old_map, c"ForceSetPrototype".as_ptr(), SPECIAL_TRANSITION));
        Map::SetPrototype(isolate, new_map, proto, true);
        Self::MigrateToMap(isolate, object, new_map, 0);
    }
}

impl JSGlobalProxy {
    // static
    pub unsafe fn MigrateToContextlessMap(
        isolate: *mut Isolate,
        global_proxy: DirectHandle_JSGlobalProxy,
        prototype: DirectHandle_JSPrototype,
        constructor: DirectHandle_Union_FunctionTemplateInfo_Null,
        reason: *const i8,
    ) {
        // NOTE: Turbofan's JSNativeContextSpecialization and Maglev depend on
        // DetachGlobal or navigation causing a map change.
        let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*global_proxy.op_arrow().op_arrow().op_arrow()).base.base.base.base.base),
            isolate,
        );
        let new_map = DirectHandle_Map::new_Map(Map::Copy_(isolate, old_map, reason, SPECIAL_TRANSITION));
        // Detach the new map from the native context (by using the contextless
        // meta_map) before migrating so UpdatePrototypeUserRegistration detects the
        // context change and clears the cached ObjectCreateMap in PrototypeInfo.
        HeapObject::set_map(
            new_map.op_arrow().op_arrow().op_arrow() as *mut HeapObject,
            isolate,
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).meta_map()),
        );
        Map::SetConstructor(
            new_map.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(isolate, new_map, prototype, true);
        JSObject::MigrateToMap(isolate, DirectHandle_JSObject::new_JSGlobalProxy(global_proxy), new_map, 0);
    }
}

impl JSObject {
    pub unsafe fn SetPropertyWithInterceptor(
        it: *mut LookupIterator,
        should_throw: Maybe_ShouldThrow,
        value: DirectHandle_Object,
    ) -> Maybe_InterceptorResult {
        SetPropertyWithInterceptorInternal(it, LookupIterator::GetInterceptor(it), should_throw, value)
    }

    pub unsafe fn GetElementsTransitionMap(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        to_kind: ElementsKind,
    ) -> DirectHandle_Map {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        Map::TransitionElementsTo(isolate, map, to_kind)
    }

    pub unsafe fn AllocateStorageForMap(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mut map: DirectHandle_Map,
    ) {
        let obj_kind = Map::elements_kind(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        let map_kind = Map::elements_kind(map.op_arrow().op_arrow().op_arrow());
        if map_kind != obj_kind {
            let mut to_kind = GetMoreGeneralElementsKind(map_kind, obj_kind);
            if IsDictionaryElementsKind(obj_kind) {
                to_kind = obj_kind;
            }
            if IsDictionaryElementsKind(to_kind) {
                Self::NormalizeElements(isolate, object);
            } else {
                Self::TransitionElementsKind(isolate, object, to_kind);
            }
            {
                rt::large!(t_1, MapUpdater);
                MapUpdater::ctor(t_1, isolate, map);
                map = MapUpdater::ReconfigureElementsKind(t_1, to_kind);
            }
        }
        let number_of_fields =
            Map::NumberOfFields(map.op_arrow().op_arrow().op_arrow(), concurrency_mode::kSynchronous);
        let inobject = Map::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow());
        let unused = Map::UnusedPropertyFields(map.op_arrow().op_arrow().op_arrow());
        let total_size: i32 = number_of_fields.wrapping_add(unused);
        let external: i32 = total_size.wrapping_sub(inobject);
        let descriptors =
            DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
        let storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            inobject as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let array = Factory::NewPropertyArray(Isolate::factory(isolate), external as u32, allocation_type::kYoung);
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), i);
                let representation: Representation = details.representation();
                if !representation.IsDouble() {
                    break 'next;
                }
                let index = FieldIndex::ForDetails(map.op_deref(), details);
                let box_ = FactoryBase_Factory::NewUninitializedHeapNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                );
                if index.is_inobject() {
                    TaggedArrayBase_FixedArray_Object::set(
                        storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index.property_index() as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(box_.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                } else {
                    PropertyArray::set(
                        array.op_arrow().op_arrow().op_arrow(),
                        index.outobject_array_index(),
                        Tagged_Object::new_TaggedImpl_1_usize(box_.op_deref().base.base),
                    );
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        JSReceiver::SetProperties(
            object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
            Tagged_3308::new_PropertyArray(array.op_deref()),
        );
        for i in 0..inobject {
            let index = FieldIndex::ForPropertyIndex(map.op_deref(), i, Representation::Tagged());
            let value = TaggedArrayBase_FixedArray_Object::get(
                storage.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            );
            Self::FastPropertyAtPut(object.op_arrow().op_arrow().op_arrow(), index, value, UPDATE_WRITE_BARRIER);
        }
        HeapObject::set_map_Isolate(
            &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            map.op_deref(),
            kReleaseStore,
        );
    }

    pub unsafe fn MigrateInstance(isolate: *mut Isolate, object: DirectHandle_JSObject) {
        let original_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let map = Map::Update(isolate, DirectHandle_Map::new_Map(original_map));
        Map::set_is_migration_target(map.op_arrow().op_arrow().op_arrow(), true);
        Self::MigrateToMap(isolate, object, map, 0);
        if (*v8_flags.p()).trace_migration.to_bool() {
            Self::PrintInstanceMigration(
                object.op_arrow().op_arrow().op_arrow(),
                *stdout.p(),
                original_map.op_deref(),
                map.op_deref(),
            );
        }
    }

    // static
    pub unsafe fn TryMigrateInstance(isolate: *mut Isolate, object: DirectHandle_JSObject) -> bool {
        let mut no_deoptimization = rt::room!(DisallowDeoptimization);
        DisallowDeoptimization::ctor_Isolate_ptr(&raw mut no_deoptimization, isolate);
        let _no_deoptimization = rt::guard(&raw mut no_deoptimization);
        let original_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let mut new_map = DirectHandle_Map::new();
        if !Map::TryUpdate(isolate, original_map).ToHandle_Map_DirectHandle_Map_ptr(&raw mut new_map) {
            return false;
        }
        Self::MigrateToMap(isolate, object, new_map, 0);
        if (*v8_flags.p()).trace_migration.to_bool()
            && original_map.op_deref().base.base.op_ne_1_usize(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).base.base,
            )
        {
            Self::PrintInstanceMigration(
                object.op_arrow().op_arrow().op_arrow(),
                *stdout.p(),
                original_map.op_deref(),
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            );
        }
        true
    }
}

pub unsafe fn TryFastAddDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    name: DirectHandle_Name,
    value: DirectHandle_Object,
    attributes: PropertyAttributes,
) -> bool {
    if IsSpecialReceiverMap(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base)) {
        return false;
    }
    let map = TransitionsAccessor::SearchTransition(
        &mut TransitionsAccessor::new(
            isolate,
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            false,
        ),
        name.op_deref(),
        property_kind::kData,
        attributes,
    );
    if map.base.is_null() {
        return false;
    }
    let mut new_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(map, isolate);
    if Map::is_deprecated(map.op_arrow()) {
        new_map = Map::Update(isolate, new_map);
        if Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
    }
    let descriptor = Map::LastAdded(new_map.op_arrow().op_arrow().op_arrow());
    new_map = Map::PrepareForDataProperty(isolate, new_map, descriptor, property_constness::kConst, value);
    if Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
        return false;
    }
    JSObject::MigrateToMap(isolate, object, new_map, 0);
    // TODO(leszeks): Avoid re-loading the property details, which we already
    // loaded in PrepareForDataProperty.
    let details = DescriptorArray::GetDetails(
        Map::instance_descriptors(new_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
        descriptor,
    );
    JSObject::WriteToField(object.op_arrow().op_arrow().op_arrow(), descriptor, details, value.op_deref());
    true
}

impl JSObject {
    pub unsafe fn AddProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mut name: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) {
        name = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), name);
        if TryFastAddDataProperty(isolate, object, name, value, attributes) {
            return;
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            name,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let _cmp = CmpNEImpl_State_State(LookupIterator::ACCESS_CHECK, LookupIterator::state(&raw const it));
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
        rt::check!(Object::AddDataProperty(&raw mut it, value, attributes, Just_ShouldThrow_148(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).IsJust(), V8_Fatal, c"Object::AddDataProperty(&it, value, attributes, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
    }

    pub unsafe fn AddProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        name: *const i8,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) {
        Self::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(name),
            )),
            value,
            attributes,
        );
    }

    // Reconfigures a property to a data property with attributes, even if it is not
    // reconfigurable.
    // Requires a LookupIterator that does not look at the prototype chain beyond
    // hidden prototypes.
    pub unsafe fn DefineOwnPropertyIgnoreAttributes(
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
        should_throw: Maybe_ShouldThrow,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
        store_origin: StoreOrigin,
        old_value: MaybeDirectHandle_Object,
    ) -> Maybe_bool {
        LookupIterator::UpdateProtector(it, MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value), old_value);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::JSPROXY
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT
                    | LookupIterator::MODULE_NAMESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => break 'next,
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder_JSObject(it))
                                .IsEmpty()
                            {
                                return Nothing_bool();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    LookupIterator::INTERCEPTOR => {
                        let mut result: InterceptorResult = 0;
                        if semantics == enforce_define_semantics::kDefine {
                            let mut descriptor = PropertyDescriptor::new();
                            PropertyDescriptor::set_configurable(
                                &raw mut descriptor,
                                (attributes as i32 & DONT_DELETE as i32) == 0,
                            );
                            PropertyDescriptor::set_enumerable(
                                &raw mut descriptor,
                                (attributes as i32 & DONT_ENUM as i32) == 0,
                            );
                            PropertyDescriptor::set_writable(
                                &raw mut descriptor,
                                (attributes as i32 & READ_ONLY as i32) == 0,
                            );
                            PropertyDescriptor::set_value(
                                &raw mut descriptor,
                                Cast_JSAny_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
                            );
                            if !Maybe_InterceptorResult::To(
                                &DefinePropertyWithInterceptorInternal(
                                    it,
                                    LookupIterator::GetInterceptor(it),
                                    should_throw,
                                    &raw mut descriptor,
                                ),
                                &raw mut result,
                            ) {
                                // An exception was thrown in the interceptor. Propagate.
                                return Nothing_bool();
                            }
                        } else if handling as i32 == Self::DONT_FORCE_FIELD as i32 {
                            if !Maybe_InterceptorResult::To(
                                &Self::SetPropertyWithInterceptor(it, should_throw, value),
                                &raw mut result,
                            ) {
                                // An exception was thrown in the interceptor. Propagate.
                                return Nothing_bool();
                            }
                        } else {
                            result = interceptor_result::kNotIntercepted;
                        }
                        match result {
                            interceptor_result::kFalse => {
                                // Throw TypeError if necessary in case the callback failed
                                // to define the property.
                                return Object::CannotCreateProperty(
                                    LookupIterator::isolate(it),
                                    LookupIterator::GetReceiver(it),
                                    DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(it)),
                                    should_throw,
                                );
                            }
                            interceptor_result::kTrue => return Just_bool_148(true),
                            interceptor_result::kNotIntercepted => {
                                // Proceed lookup.
                            }
                            _ => {}
                        }
                        if semantics == enforce_define_semantics::kDefine {
                            LookupIterator::Restart(it);
                            let can_define = Self::CheckIfCanDefineAsConfigurable(
                                LookupIterator::isolate(it),
                                it,
                                value,
                                should_throw,
                            );
                            if can_define.IsNothing() || !Maybe_bool::FromJust_const(&raw const can_define) {
                                return can_define;
                            }
                        }
                        // The interceptor declined to handle the operation, so proceed defining
                        // own property without the interceptor.
                        let isolate = LookupIterator::isolate(it);
                        let receiver = LookupIterator::GetReceiver(it);
                        let mut own_lookup = rt::room!(LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                            &raw mut own_lookup,
                            isolate,
                            receiver,
                            LookupIterator::GetKey(it),
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        return Self::DefineOwnPropertyIgnoreAttributes(
                            &raw mut own_lookup,
                            value,
                            attributes,
                            should_throw,
                            handling,
                            semantics,
                            store_origin,
                            MaybeDirectHandle_Object::new(),
                        );
                    }
                    LookupIterator::ACCESSOR => {
                        let accessors = LookupIterator::GetAccessors(it);
                        // Special handling for AccessorInfo, which behaves like a data
                        // property.
                        if IsAccessorInfo(accessors.op_deref()) && handling as i32 == Self::DONT_FORCE_FIELD as i32 {
                            let current_attributes = LookupIterator::property_attributes(it);
                            // Ensure the context isn't changed after calling into accessors.
                            // Update the attributes before calling the setter. The setter may
                            // later change the shape of the property.
                            if current_attributes as i32 != attributes as i32 {
                                if LookupIterator::TransitionToAccessorPair(it, accessors, attributes).IsEmpty() {
                                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                                }
                            }
                            return Object::SetPropertyWithAccessor_DirectHandle_AccessorInfo(
                                it,
                                Cast_AccessorInfo_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug()),
                                value,
                                should_throw,
                            );
                        }
                        LookupIterator::ReconfigureDataProperty(it, value, attributes);
                        return Just_bool_148(true);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Object::RedefineIncompatibleProperty(
                            LookupIterator::isolate(it),
                            DirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(it)),
                            value,
                            should_throw,
                        );
                    }
                    LookupIterator::DATA => {
                        // Regular property update if the attributes match.
                        if LookupIterator::property_attributes(it) as i32 == attributes as i32 {
                            return Object::SetDataProperty(it, value);
                        }
                        // Reconfigure the data property if the attributes mismatch.
                        LookupIterator::ReconfigureDataProperty(it, value, attributes);
                        return Just_bool_148(true);
                    }
                    LookupIterator::NOT_FOUND => {
                        return Object::AddDataProperty(it, value, attributes, should_throw, store_origin, semantics);
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn SetOwnPropertyIgnoreAttributes(
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            Isolate::Current(),
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            name,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            &raw mut it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    pub unsafe fn SetOwnElementIgnoreAttributes(
        object: DirectHandle_JSObject,
        index: usize,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let isolate = Isolate::Current();
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            index,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            &raw mut it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    pub unsafe fn DefinePropertyOrElementIgnoreAttributes(
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let isolate = Isolate::Current();
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            &raw mut it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    pub unsafe fn GetPropertyAttributesWithInterceptor(it: *mut LookupIterator) -> Maybe_PropertyAttributes {
        GetPropertyAttributesWithInterceptorInternal(it, LookupIterator::GetInterceptor(it))
    }

    pub unsafe fn NormalizeProperties_bool(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        use_cache: bool,
        reason: *const i8,
    ) {
        if !JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            return;
        }
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let new_map = DirectHandle_Map::new_Map(Map::Normalize_ElementsKind(
            isolate,
            map,
            Map::elements_kind(map.op_arrow().op_arrow().op_arrow()),
            DirectHandle_JSPrototype::new(),
            mode,
            use_cache,
            reason,
        ));
        Self::MigrateToMap(isolate, object, new_map, expected_additional_properties);
    }

    pub unsafe fn MigrateSlowToFast(object: DirectHandle_JSObject, mut unused_property_fields: i32, reason: *const i8) {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            return;
        }
        let factory = Isolate::factory(isolate);
        let mut dictionary = DirectHandle_NameDictionary::new();
        let swiss_dictionary = DirectHandle_SwissNameDictionary::new();
        dictionary = direct_handle_NameDictionary(
            JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            isolate,
        );
        let number_of_elements: i32 = HashTableBase::NumberOfElements(
            &raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
        ) as i32;
        // Make sure we preserve dictionary representation if there are too many
        // descriptors.
        if number_of_elements > kMaxNumberOfDescriptors {
            return;
        }
        let mut iteration_order = DirectHandle_FixedArray::new();
        iteration_order = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, dictionary);
        let iteration_length: i32 = HashTableBase::NumberOfElements(
            &raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
        ) as i32;
        let mut number_of_fields: i32 = 0;
        // Compute the length of the instance descriptor.
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        for i in 0..iteration_length {
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                iteration_order.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            let kind: PropertyKind = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                index,
            )
            .kind();
            if kind == property_kind::kData {
                number_of_fields = number_of_fields.wrapping_add(1);
            }
        }
        let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let inobject_props = Map::GetInObjectProperties(old_map.op_arrow().op_arrow().op_arrow());
        // Allocate new map.
        let new_map = DirectHandle_Map::new_Map(Map::CopyDropDescriptors(isolate, old_map));
        // We should not only set this bit if we need to. We should not retain the
        // old bit because turning a map into dictionary always sets this bit.
        Map::set_may_have_interesting_properties(
            new_map.op_arrow().op_arrow().op_arrow(),
            Map::has_named_interceptor(new_map.op_arrow().op_arrow().op_arrow())
                || Map::is_access_check_needed(new_map.op_arrow().op_arrow().op_arrow()),
        );
        Map::set_is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow(), false);
        Self::NotifyMapChange(old_map, new_map, isolate);
        if number_of_elements == 0 {
            // Transform the object.
            Map::SetInObjectUnusedPropertyFields(new_map.op_arrow().op_arrow().op_arrow(), inobject_props);
            HeapObject::set_map_Isolate(
                &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
                isolate,
                new_map.op_deref(),
                kReleaseStore,
            );
            JSReceiver::SetProperties(
                object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
                Tagged_3308::new_ReadOnly_FixedArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array()),
            );
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
                        Isolate::v8_file_logger(isolate),
                        c"SlowToFast".as_ptr(),
                        old_map,
                        new_map,
                        reason,
                        DirectHandle_HeapObject::new(),
                    );
                }
            }
            return;
        }
        // Allocate the instance descriptor.
        let descriptors = DirectHandle_DescriptorArray::new_DescriptorArray(DescriptorArray::Allocate_Isolate(
            isolate,
            number_of_elements,
            0,
            allocation_type::kYoung,
        ));
        let mut number_of_allocated_fields: i32 =
            number_of_fields.wrapping_add(unused_property_fields).wrapping_sub(inobject_props);
        if number_of_allocated_fields < 0 {
            // There is enough inobject space for all fields (including unused).
            number_of_allocated_fields = 0;
            unused_property_fields = inobject_props.wrapping_sub(number_of_fields);
        }
        // Allocate the property array for the fields.
        let fields = Factory::NewPropertyArray(factory, number_of_allocated_fields as u32, allocation_type::kYoung);
        let is_transitionable_elements_kind =
            IsTransitionableFastElementsKind(Map::elements_kind(old_map.op_arrow().op_arrow().op_arrow()));
        // Fill in the instance descriptor and the fields.
        let instance_size_in_words = Map::instance_size_in_words(new_map.op_arrow().op_arrow().op_arrow());
        let mut field_storage = FieldStorageLocation::First(
            Map::GetInObjectPropertiesStartInWords(new_map.op_arrow().op_arrow().op_arrow()),
            instance_size_in_words,
        );
        let mut descriptor_index: i32 = 0;
        for i in 0..iteration_length {
            let mut k = Tagged_Name::new();
            let mut value = Tagged_Object::new();
            let mut details = PropertyDetails::Empty(property_cell_type::kNoCell);
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                iteration_order.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            k = NameDictionary::NameAt(dictionary.op_arrow().op_arrow().op_arrow(), index);
            value = Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                index,
            );
            details = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                index,
            );
            rt::check!(IsUniqueName(k), V8_Fatal, c"IsUniqueName(k)");
            let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(k, isolate);
            // Properly mark the {new_map} if the {key} is an "interesting symbol".
            if Name::IsInteresting(key.op_arrow().op_arrow().op_arrow(), isolate) {
                Map::set_may_have_interesting_properties(new_map.op_arrow().op_arrow().op_arrow(), true);
            }
            let mut d = rt::room!(Descriptor);
            Descriptor::ctor(&raw mut d);
            if details.kind() == property_kind::kData {
                // Ensure that we make constant field only when elements kind is not
                // transitionable.
                let constness: PropertyConstness = if is_transitionable_elements_kind {
                    property_constness::kMutable
                } else {
                    property_constness::kConst
                };
                // TODO(v8:11248): Consider always setting constness to kMutable
                // once all prototypes stay in dictionary mode and we are not interested
                // in tracking constness for fast mode properties anymore.
                d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
                    key,
                    field_storage,
                    details.attributes(),
                    constness,
                    Representation::Tagged(),
                    &MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_FieldType(
                        FieldType::Any_Isolate_ptr(isolate),
                    )),
                );
            } else {
                d = Descriptor::AccessorConstant(key, direct_handle_Object(value, isolate), details.attributes());
            }
            details = Descriptor::GetDetails(&raw const d);
            if details.location() == property_location::kField {
                if field_storage.is_in_object {
                    Self::InObjectPropertyPutAtOffset(
                        object.op_arrow().op_arrow().op_arrow(),
                        (field_storage.offset_in_words as i32).wrapping_mul(kTaggedSize),
                        value,
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    let property_array_index =
                        PropertyArray::OffsetInWordsToIndex(field_storage.offset_in_words as i32);
                    PropertyArray::set(fields.op_arrow().op_arrow().op_arrow(), property_array_index, value);
                }
                field_storage = field_storage.Next(instance_size_in_words, details.field_width_in_words());
            }
            DescriptorArray::Set(
                descriptors.op_arrow().op_arrow().op_arrow(),
                InternalIndex::new(descriptor_index as usize),
                &raw mut d,
            );
            descriptor_index = descriptor_index.wrapping_add(1);
        }
        DescriptorArray::Sort(descriptors.op_arrow().op_arrow().op_arrow());
        Map::InitializeDescriptors(new_map.op_arrow().op_arrow().op_arrow(), descriptors.op_deref());
        if number_of_allocated_fields == 0 {
            Map::SetInObjectUnusedPropertyFields(new_map.op_arrow().op_arrow().op_arrow(), unused_property_fields);
        } else {
            Map::SetOutOfObjectUnusedPropertyFields(new_map.op_arrow().op_arrow().op_arrow(), unused_property_fields);
        }
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"SlowToFast".as_ptr(),
                    old_map,
                    new_map,
                    reason,
                    DirectHandle_HeapObject::new(),
                );
            }
        }
        // Transform the object.
        HeapObject::set_map_Isolate(
            &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            new_map.op_deref(),
            kReleaseStore,
        );
        JSReceiver::SetProperties(
            object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
            Tagged_3308::new_PropertyArray(fields.op_deref()),
        );
    }

    pub unsafe fn RequireSlowElements(this: *mut Self, dictionary: Tagged_NumberDictionary) {
        if NumberDictionary::requires_slow_elements(dictionary.op_arrow()) {
            return;
        }
        NumberDictionary::set_requires_slow_elements(dictionary.op_arrow());
        if Map::is_prototype_map(HeapObject::map(&raw const (*this).base.base).op_arrow()) {
            // If this object is a prototype (the callee will check), invalidate any
            // prototype chains involving it.
            Self::InvalidatePrototypeChains(HeapObject::map(&raw const (*this).base.base));
        }
    }

    pub unsafe fn NormalizeElements(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
    ) -> DirectHandle_NumberDictionary {
        let is_sloppy_arguments = Self::HasSloppyArgumentsElements(object.op_arrow().op_arrow().op_arrow());
        let mut elements = Self::elements(object.op_arrow().op_arrow().op_arrow());
        if is_sloppy_arguments {
            Tagged_FixedArrayBase::op_assign_d2e5(
                &raw mut elements,
                SloppyArgumentsElements::arguments(Cast_d283(elements, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
        }
        if IsNumberDictionary_Tagged_HeapObject(elements.base) {
            return direct_handle_NumberDictionary(
                Cast_NumberDictionary_16ea(elements, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        let this_1 = Self::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        let dictionary: DirectHandle_NumberDictionary =
            ((**(this_1 as *const *const ElementsAccessor_vtable)).Normalize)(this_1, isolate, rt::same_bytes(object));
        // Switch to using the dictionary as the backing storage for elements.
        let target_kind: ElementsKind = if is_sloppy_arguments {
            SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        } else if Self::HasFastStringWrapperElements(object.op_arrow().op_arrow().op_arrow()) {
            SLOW_STRING_WRAPPER_ELEMENTS
        } else {
            DICTIONARY_ELEMENTS
        };
        let new_map = Self::GetElementsTransitionMap(isolate, object, target_kind);
        // Set the new map first to satisfy the elements type assert in
        // set_elements().
        Self::MigrateToMap(isolate, object, new_map, 0);
        if is_sloppy_arguments {
            SloppyArgumentsElements::set_arguments(
                Cast_d283(Self::elements(object.op_arrow().op_arrow().op_arrow()), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
                Tagged_803d::new_NumberDictionary(dictionary.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_elements(
                object.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_NumberDictionary(dictionary.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        dictionary
    }

    pub unsafe fn DeletePropertyWithInterceptor(
        it: *mut LookupIterator,
        should_throw: ShouldThrow,
    ) -> Maybe_InterceptorResult {
        let isolate = LookupIterator::isolate(it);
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        let interceptor = LookupIterator::GetInterceptor(it);
        if !InterceptorInfo::has_deleter(interceptor.op_arrow().op_arrow().op_arrow()) {
            return Just_InterceptorResult(interceptor_result::kNotIntercepted);
        }
        let holder = LookupIterator::GetHolder_JSObject(it);
        rt::large!(args, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor_Maybe_ShouldThrow(
            args,
            isolate,
            LookupIterator::GetHolderForApi(it),
            Just_ShouldThrow(should_throw),
        );
        let _args = rt::guard(args);
        let intercepted: Intercepted =
            if LookupIterator::IsElement_Tagged_JSReceiver(it, Tagged_JSReceiver::new_JSObject(holder.op_deref())) {
                PropertyCallbackArguments::CallIndexedDeleter(
                    args,
                    isolate,
                    interceptor,
                    LookupIterator::array_index(it),
                )
            } else {
                PropertyCallbackArguments::CallNamedDeleter(args, isolate, interceptor, LookupIterator::name(it))
            };
        PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Deleter".as_ptr(), false)
    }

    pub unsafe fn CreateDataProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        key: PropertyKey,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        if !key.is_element() {
            if TryFastAddDataProperty(isolate, object, key.name(), value, NONE) {
                return Just_bool_148(true);
            }
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            LookupIterator::OWN,
        );
        let can_define = Self::CheckIfCanDefineAsConfigurable(isolate, &raw mut it, value, should_throw);
        if can_define.IsNothing() || !Maybe_bool::FromJust_const(&raw const can_define) {
            return can_define;
        }
        if Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            &raw mut it,
            value,
            NONE,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
        .IsEmpty()
        {
            return Nothing_bool();
        }
        Just_bool_148(true)
    }
}

pub unsafe fn TestDictionaryPropertiesIntegrityLevel_NameDictionary(
    dict: Tagged_NameDictionary,
    roots: ReadOnlyRoots,
    level_: PropertyAttributes,
) -> bool {
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dict.op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_NameDictionary_bcd9::ToKey_ReadOnlyRoots(
                &raw mut (*dict.op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::FilterKey(key, ALL_PROPERTIES) {
                break 'next;
            }
            let details = Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dict.op_arrow()).base.base, i);
            if details.IsConfigurable() {
                return false;
            }
            if level_ as i32 == FROZEN as i32
                && (details.kind() == property_kind::kData
                    || IsAccessorInfo(Dictionary_NameDictionary_67b6::ValueAt(
                        &raw mut (*dict.op_arrow()).base.base,
                        i,
                    )))
                && !details.IsReadOnly()
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn TestDictionaryPropertiesIntegrityLevel_NumberDictionary(
    dict: Tagged_NumberDictionary,
    roots: ReadOnlyRoots,
    level_: PropertyAttributes,
) -> bool {
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dict.op_arrow()).base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_NumberDictionary_b611::ToKey_ReadOnlyRoots(
                &raw mut (*dict.op_arrow()).base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::FilterKey(key, ALL_PROPERTIES) {
                break 'next;
            }
            let details = Dictionary_NumberDictionary_34b2::DetailsAt(
                dict.op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                i,
            );
            if details.IsConfigurable() {
                return false;
            }
            if level_ as i32 == FROZEN as i32
                && (details.kind() == property_kind::kData
                    || IsAccessorInfo(Dictionary_NumberDictionary_34b2::ValueAt(
                        dict.op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        i,
                    )))
                && !details.IsReadOnly()
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn TestFastPropertiesIntegrityLevel(map: Tagged_Map, level_: PropertyAttributes) -> bool {
    let descriptors = Map::instance_descriptors(map.op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if Name::IsAnyPrivate(DescriptorArray::GetKey(descriptors.op_arrow(), i).op_arrow()) {
                break 'next;
            }
            let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
            if details.IsConfigurable() {
                return false;
            }
            if level_ as i32 == FROZEN as i32
                && (details.kind() == property_kind::kData
                    || IsAccessorInfo(DescriptorArray::GetStrongValue(descriptors.op_arrow(), i)))
                && !details.IsReadOnly()
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn TestPropertiesIntegrityLevel(object: Tagged_JSObject, level_: PropertyAttributes) -> bool {
    if JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
        return TestFastPropertiesIntegrityLevel(HeapObject::map(&raw const (*object.op_arrow()).base.base), level_);
    }
    TestDictionaryPropertiesIntegrityLevel_NameDictionary(
        JSReceiver::property_dictionary(object.op_arrow() as *const JSReceiver),
        GetReadOnlyRoots(),
        level_,
    )
}

pub unsafe fn TestElementsIntegrityLevel(
    isolate: *mut Isolate,
    object: Tagged_JSObject,
    level_: PropertyAttributes,
) -> bool {
    let kind = JSObject::GetElementsKind(object.op_arrow());
    if IsDictionaryElementsKind(kind) {
        return TestDictionaryPropertiesIntegrityLevel_NumberDictionary(
            Cast_NumberDictionary_16ea(JSObject::elements(object.op_arrow()), SourceLocation::CurrentIfDebug()),
            GetReadOnlyRoots(),
            level_,
        );
    }
    if IsTypedArrayOrRabGsabTypedArrayElementsKind(kind) {
        if level_ as i32 == FROZEN as i32
            && JSArrayBufferView::byte_length(Cast_1058(object, SourceLocation::CurrentIfDebug()).op_arrow()) > 0
        {
            return false;
        }
        return TestPropertiesIntegrityLevel(object, level_);
    }
    if IsFrozenElementsKind(kind) {
        return true;
    }
    if IsSealedElementsKind(kind) && level_ as i32 != FROZEN as i32 {
        return true;
    }
    if IsNonextensibleElementsKind(kind) && level_ as i32 == NONE as i32 {
        return true;
    }
    let accessor = ElementsAccessor::ForKind(kind);
    // Only DICTIONARY_ELEMENTS and SLOW_SLOPPY_ARGUMENTS_ELEMENTS have
    // PropertyAttributes so just test if empty
    ((**(accessor as *const *const ElementsAccessor_vtable)).NumberOfElements)(
        accessor,
        isolate,
        rt::same_bytes(object),
    ) == 0
}

pub unsafe fn FastTestIntegrityLevel(
    isolate: *mut Isolate,
    object: Tagged_JSObject,
    level_: PropertyAttributes,
) -> bool {
    !Map::is_extensible(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow())
        && TestElementsIntegrityLevel(isolate, object, level_)
        && TestPropertiesIntegrityLevel(object, level_)
}

impl JSObject {
    pub unsafe fn TestIntegrityLevel(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        level_: PropertyAttributes,
    ) -> Maybe_bool {
        if !IsCustomElementsReceiverMap(HeapObject::map(
            &raw const (*object.op_arrow().op_arrow().op_arrow()).base.base,
        )) && !Self::HasSloppyArgumentsElements(object.op_arrow().op_arrow().op_arrow())
        {
            return Just_bool_148(FastTestIntegrityLevel(isolate, object.op_deref(), level_));
        }
        GenericTestIntegrityLevel(
            isolate,
            Cast_JSReceiver_JSObject_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            level_,
        )
    }

    pub unsafe fn PreventExtensions(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if !Self::HasSloppyArgumentsElements(object.op_arrow().op_arrow().op_arrow()) {
            return Self::PreventExtensionsWithTransition_0(isolate, object, should_throw);
        }
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return Nothing_bool();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if !Map::is_extensible(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            return Just_bool_148(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return Just_bool_148(true);
            }
            return Self::PreventExtensions(
                isolate,
                PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(&raw const iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kCannotPreventExt)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        // Normalize fast elements.
        let dictionary = Self::NormalizeElements(isolate, object);
        // Make sure that we never go back to fast case.
        if dictionary
            .op_deref()
            .base
            .base
            .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            Self::RequireSlowElements(object.op_arrow().op_arrow().op_arrow(), dictionary.op_deref());
        }
        // Do a map transition, other objects with this map may still
        // be extensible.
        // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
        let new_map = DirectHandle_Map::new_Map(Map::Copy_(
            isolate,
            direct_handle_Map(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                isolate,
            ),
            c"PreventExtensions".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_extensible(new_map.op_arrow().op_arrow().op_arrow(), false);
        Self::MigrateToMap(isolate, object, new_map, 0);
        Just_bool_148(true)
    }

    pub unsafe fn IsExtensible(isolate: *mut Isolate, object: DirectHandle_JSObject) -> bool {
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                object,
            )
        {
            return true;
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor(
                &raw mut iter,
                isolate,
                Tagged_JSReceiver::new_JSObject(object.op_deref()),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return false;
            }
            return Map::is_extensible(
                HeapObject::map(
                    &raw const (*PrototypeIterator::GetCurrent_JSObject(&raw const iter).op_arrow()).base.base,
                )
                .op_arrow(),
            );
        }
        Map::is_extensible(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow())
    }

    // static
    pub unsafe fn ReadFromOptionsBag(
        options: DirectHandle_Object,
        option_name: DirectHandle_String_,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle_Object {
        if IsJSReceiver(options.op_deref()) {
            let js_options = Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug());
            return MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                js_options,
                DirectHandle_Name::new_String__DirectHandle_String_(option_name),
            ));
        }
        MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn ApplyAttributesToDictionary_GlobalDictionary(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle_GlobalDictionary,
        attributes: PropertyAttributes,
    ) {
        let mut range_1 = HashTableBase::IterateEntries(
            &raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable_GlobalDictionary_a754::ToKey_ReadOnlyRoots(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::FilterKey(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = Dictionary_GlobalDictionary_84a6::DetailsAt(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes as i32 & READ_ONLY as i32) != 0 && details.kind() == property_kind::kAccessor {
                    let v = GlobalDictionary::ValueAt(dictionary.op_arrow().op_arrow().op_arrow(), i);
                    if IsAccessorPair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.CopyAddAttributes(PropertyAttributesFromInt(attrs));
                Dictionary_GlobalDictionary_84a6::DetailsAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                    details,
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ApplyAttributesToDictionary_NameDictionary(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle_NameDictionary,
        attributes: PropertyAttributes,
    ) {
        let mut range_1 = HashTableBase::IterateEntries(
            &raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable_NameDictionary_bcd9::ToKey_ReadOnlyRoots(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::FilterKey(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = Dictionary_NameDictionary_67b6::DetailsAt(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes as i32 & READ_ONLY as i32) != 0 && details.kind() == property_kind::kAccessor {
                    let v = Dictionary_NameDictionary_67b6::ValueAt(
                        &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                        i,
                    );
                    if IsAccessorPair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.CopyAddAttributes(PropertyAttributesFromInt(attrs));
                Dictionary_NameDictionary_67b6::DetailsAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                    details,
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ApplyAttributesToDictionary_NumberDictionary(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle_NumberDictionary,
        attributes: PropertyAttributes,
    ) {
        let mut range_1 =
            HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable_NumberDictionary_b611::ToKey_ReadOnlyRoots(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::FilterKey(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = Dictionary_NumberDictionary_34b2::DetailsAt(
                    dictionary.op_arrow().op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes as i32 & READ_ONLY as i32) != 0 && details.kind() == property_kind::kAccessor {
                    let v = Dictionary_NumberDictionary_34b2::ValueAt(
                        dictionary.op_arrow().op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        i,
                    );
                    if IsAccessorPair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.CopyAddAttributes(PropertyAttributesFromInt(attrs));
                Dictionary_NumberDictionary_34b2::DetailsAtPut(
                    dictionary.op_arrow().op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    i,
                    details,
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn CreateElementDictionary(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
) -> DirectHandle_NumberDictionary {
    let mut new_element_dictionary = DirectHandle_NumberDictionary::new();
    if !JSObject::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
        && !JSObject::HasDictionaryElements(object.op_arrow().op_arrow().op_arrow())
        && !JSObject::HasSlowStringWrapperElements(object.op_arrow().op_arrow().op_arrow())
    {
        let length: u32 = if IsJSArray_Tagged_HeapObject(object.op_deref().base) {
            Smi::ToUInt(
                JSArray::length(
                    Cast_JSArray_JSObject_DirectHandle(object, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .base,
            )
        } else {
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                JSObject::elements(object.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
        };
        new_element_dictionary = if length == 0 {
            DirectHandle_NumberDictionary::new_NumberDictionary(FactoryBase_Factory::empty_slow_element_dictionary(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ))
        } else {
            let this_1 = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
            ((**(this_1 as *const *const ElementsAccessor_vtable)).Normalize)(this_1, isolate, rt::same_bytes(object))
        };
    }
    new_element_dictionary
}

impl JSObject {
    pub unsafe fn PreventExtensionsWithTransition_4(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return Nothing_bool();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if 4 == NONE as i32
            && !Map::is_extensible(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            )
        {
            return Just_bool_148(true);
        }
        let old_elements_kind = Map::elements_kind(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        if IsFrozenElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if 4 != FROZEN as i32 && IsSealedElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return Just_bool_148(true);
            }
            return Self::PreventExtensionsWithTransition_4(
                isolate,
                PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(&raw const iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || (Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
            && JSArrayBufferView::IsVariableLength(
                Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const JSArrayBufferView,
            ))
        {
            let mut message: MessageTemplate = message_template::kNone;
            match 4 as PropertyAttributes {
                NONE => {
                    message = message_template::kCannotPreventExt;
                }
                SEALED => {
                    message = message_template::kCannotSeal;
                }
                FROZEN => {
                    message = message_template::kCannotFreeze;
                }
                _ => {}
            }
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message).op_deref().base.base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        let mut transition_marker = DirectHandle_Symbol::new();
        if 4 == NONE as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::nonextensible_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        } else if 4 == SEALED as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::sealed_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        } else {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::frozen_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::MigrateToMap doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow()) as i32 {
            0 /* PACKED_SMI_ELEMENTS */ | 4 /* PACKED_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, PACKED_ELEMENTS);
            }
            1 /* HOLEY_SMI_ELEMENTS */ | 5 /* HOLEY_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, HOLEY_ELEMENTS);
            }
            _ => {}
        }
        // Make sure we only use this element dictionary in case we can't transition
        // to sealed, frozen elements kind.
        let mut new_element_dictionary = DirectHandle_NumberDictionary::new();
        let mut old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        old_map = Map::Update(isolate, old_map);
        let mut transition_map = DirectHandle_Map::new();
        let maybe_transition_map = MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(
            TransitionsAccessor::SearchSpecial_Isolate_ptr(isolate, old_map, transition_marker.op_deref()),
        );
        if maybe_transition_map.ToHandle_Map(&raw mut transition_map) {
            if !Map::has_any_nonextensible_elements(transition_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::CanHaveMoreTransitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = DirectHandle_Map::new_Map(Map::CopyForPreventExtensions(
                isolate,
                old_map,
                4,
                transition_marker,
                c"CopyForPreventExtensions".as_ptr(),
                false,
            ));
            if !Map::has_any_nonextensible_elements(new_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        } else {
            // Slow path: need to normalize properties for safety
            Self::NormalizeProperties(isolate, object, CLEAR_INOBJECT_PROPERTIES, 0, c"SlowPreventExtensions".as_ptr());
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = DirectHandle_Map::new_Map(Map::Copy_(
                isolate,
                direct_handle_Map(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                ),
                c"SlowCopyForPreventExtensions".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_extensible(new_map.op_arrow().op_arrow().op_arrow(), false);
            new_element_dictionary = CreateElementDictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind =
                    if IsStringWrapperElementsKind(Map::elements_kind(old_map.op_arrow().op_arrow().op_arrow())) {
                        SLOW_STRING_WRAPPER_ELEMENTS
                    } else {
                        DICTIONARY_ELEMENTS
                    };
                Map::set_elements_kind(new_map.op_arrow().op_arrow().op_arrow(), new_kind);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
            if 4 != NONE as i32 {
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
                    let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                        JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            kAcquireLoad,
                        ),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_GlobalDictionary(isolate, roots, dictionary, 4);
                } else {
                    let dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                        JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_NameDictionary(isolate, roots, dictionary, 4);
                }
            }
        }
        if Map::has_any_nonextensible_elements(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            return Just_bool_148(true);
        }
        // PreventExtensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow()) {
            if 4 != NONE as i32
                && JSTypedArray::GetLength(
                    Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ) > 0
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(isolate),
                            if 4 == SEALED as i32 {
                                message_template::kCannotSealArrayBufferView
                            } else {
                                message_template::kCannotFreezeArrayBufferView
                            },
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        if !new_element_dictionary.is_null() {
            Self::set_elements(
                object.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_NumberDictionary(new_element_dictionary.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::elements(object.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            let dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                Self::element_dictionary(object.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            // Make sure we never go back to the fast case
            Self::RequireSlowElements(object.op_arrow().op_arrow().op_arrow(), dictionary.op_deref());
            if 4 != NONE as i32 {
                Self::ApplyAttributesToDictionary_NumberDictionary(
                    isolate,
                    ReadOnlyRoots::new_Isolate_ptr(isolate),
                    dictionary,
                    4,
                );
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn PreventExtensionsWithTransition_5(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return Nothing_bool();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if 5 == NONE as i32
            && !Map::is_extensible(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            )
        {
            return Just_bool_148(true);
        }
        let old_elements_kind = Map::elements_kind(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        if IsFrozenElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if 5 != FROZEN as i32 && IsSealedElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return Just_bool_148(true);
            }
            return Self::PreventExtensionsWithTransition_5(
                isolate,
                PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(&raw const iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || (Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
            && JSArrayBufferView::IsVariableLength(
                Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const JSArrayBufferView,
            ))
        {
            let mut message: MessageTemplate = message_template::kNone;
            match 5 as PropertyAttributes {
                NONE => {
                    message = message_template::kCannotPreventExt;
                }
                SEALED => {
                    message = message_template::kCannotSeal;
                }
                FROZEN => {
                    message = message_template::kCannotFreeze;
                }
                _ => {}
            }
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message).op_deref().base.base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        let mut transition_marker = DirectHandle_Symbol::new();
        if 5 == NONE as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::nonextensible_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        } else if 5 == SEALED as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::sealed_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        } else {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::frozen_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::MigrateToMap doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow()) as i32 {
            0 /* PACKED_SMI_ELEMENTS */ | 4 /* PACKED_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, PACKED_ELEMENTS);
            }
            1 /* HOLEY_SMI_ELEMENTS */ | 5 /* HOLEY_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, HOLEY_ELEMENTS);
            }
            _ => {}
        }
        // Make sure we only use this element dictionary in case we can't transition
        // to sealed, frozen elements kind.
        let mut new_element_dictionary = DirectHandle_NumberDictionary::new();
        let mut old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        old_map = Map::Update(isolate, old_map);
        let mut transition_map = DirectHandle_Map::new();
        let maybe_transition_map = MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(
            TransitionsAccessor::SearchSpecial_Isolate_ptr(isolate, old_map, transition_marker.op_deref()),
        );
        if maybe_transition_map.ToHandle_Map(&raw mut transition_map) {
            if !Map::has_any_nonextensible_elements(transition_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::CanHaveMoreTransitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = DirectHandle_Map::new_Map(Map::CopyForPreventExtensions(
                isolate,
                old_map,
                5,
                transition_marker,
                c"CopyForPreventExtensions".as_ptr(),
                false,
            ));
            if !Map::has_any_nonextensible_elements(new_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        } else {
            // Slow path: need to normalize properties for safety
            Self::NormalizeProperties(isolate, object, CLEAR_INOBJECT_PROPERTIES, 0, c"SlowPreventExtensions".as_ptr());
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = DirectHandle_Map::new_Map(Map::Copy_(
                isolate,
                direct_handle_Map(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                ),
                c"SlowCopyForPreventExtensions".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_extensible(new_map.op_arrow().op_arrow().op_arrow(), false);
            new_element_dictionary = CreateElementDictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind =
                    if IsStringWrapperElementsKind(Map::elements_kind(old_map.op_arrow().op_arrow().op_arrow())) {
                        SLOW_STRING_WRAPPER_ELEMENTS
                    } else {
                        DICTIONARY_ELEMENTS
                    };
                Map::set_elements_kind(new_map.op_arrow().op_arrow().op_arrow(), new_kind);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
            if 5 != NONE as i32 {
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
                    let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                        JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            kAcquireLoad,
                        ),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_GlobalDictionary(isolate, roots, dictionary, 5);
                } else {
                    let dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                        JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_NameDictionary(isolate, roots, dictionary, 5);
                }
            }
        }
        if Map::has_any_nonextensible_elements(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            return Just_bool_148(true);
        }
        // PreventExtensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow()) {
            if 5 != NONE as i32
                && JSTypedArray::GetLength(
                    Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ) > 0
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(isolate),
                            if 5 == SEALED as i32 {
                                message_template::kCannotSealArrayBufferView
                            } else {
                                message_template::kCannotFreezeArrayBufferView
                            },
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        if !new_element_dictionary.is_null() {
            Self::set_elements(
                object.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_NumberDictionary(new_element_dictionary.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::elements(object.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            let dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                Self::element_dictionary(object.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            // Make sure we never go back to the fast case
            Self::RequireSlowElements(object.op_arrow().op_arrow().op_arrow(), dictionary.op_deref());
            if 5 != NONE as i32 {
                Self::ApplyAttributesToDictionary_NumberDictionary(
                    isolate,
                    ReadOnlyRoots::new_Isolate_ptr(isolate),
                    dictionary,
                    5,
                );
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn PreventExtensionsWithTransition_0(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return Nothing_bool();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if 0 == NONE as i32
            && !Map::is_extensible(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            )
        {
            return Just_bool_148(true);
        }
        let old_elements_kind = Map::elements_kind(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        if IsFrozenElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if 0 != FROZEN as i32 && IsSealedElementsKind(old_elements_kind) {
            return Just_bool_148(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(&raw const iter) {
                return Just_bool_148(true);
            }
            return Self::PreventExtensionsWithTransition_0(
                isolate,
                PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(&raw const iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) || (Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
            && JSArrayBufferView::IsVariableLength(
                Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const JSArrayBufferView,
            ))
        {
            let mut message: MessageTemplate = message_template::kNone;
            match 0 as PropertyAttributes {
                NONE => {
                    message = message_template::kCannotPreventExt;
                }
                SEALED => {
                    message = message_template::kCannotSeal;
                }
                FROZEN => {
                    message = message_template::kCannotFreeze;
                }
                _ => {}
            }
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message).op_deref().base.base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        let mut transition_marker = DirectHandle_Symbol::new();
        if 0 == NONE as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::nonextensible_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        } else if 0 == SEALED as i32 {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::sealed_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        } else {
            transition_marker = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::frozen_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::MigrateToMap doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match Map::elements_kind(HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow()) as i32 {
            0 /* PACKED_SMI_ELEMENTS */ | 4 /* PACKED_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, PACKED_ELEMENTS);
            }
            1 /* HOLEY_SMI_ELEMENTS */ | 5 /* HOLEY_DOUBLE_ELEMENTS */ => {
                Self::TransitionElementsKind(isolate, object, HOLEY_ELEMENTS);
            }
            _ => {}
        }
        // Make sure we only use this element dictionary in case we can't transition
        // to sealed, frozen elements kind.
        let mut new_element_dictionary = DirectHandle_NumberDictionary::new();
        let mut old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        old_map = Map::Update(isolate, old_map);
        let mut transition_map = DirectHandle_Map::new();
        let maybe_transition_map = MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(
            TransitionsAccessor::SearchSpecial_Isolate_ptr(isolate, old_map, transition_marker.op_deref()),
        );
        if maybe_transition_map.ToHandle_Map(&raw mut transition_map) {
            if !Map::has_any_nonextensible_elements(transition_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::CanHaveMoreTransitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = DirectHandle_Map::new_Map(Map::CopyForPreventExtensions(
                isolate,
                old_map,
                0,
                transition_marker,
                c"CopyForPreventExtensions".as_ptr(),
                false,
            ));
            if !Map::has_any_nonextensible_elements(new_map.op_arrow().op_arrow().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        } else {
            // Slow path: need to normalize properties for safety
            Self::NormalizeProperties(isolate, object, CLEAR_INOBJECT_PROPERTIES, 0, c"SlowPreventExtensions".as_ptr());
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = DirectHandle_Map::new_Map(Map::Copy_(
                isolate,
                direct_handle_Map(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                ),
                c"SlowCopyForPreventExtensions".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_extensible(new_map.op_arrow().op_arrow().op_arrow(), false);
            new_element_dictionary = CreateElementDictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind =
                    if IsStringWrapperElementsKind(Map::elements_kind(old_map.op_arrow().op_arrow().op_arrow())) {
                        SLOW_STRING_WRAPPER_ELEMENTS
                    } else {
                        DICTIONARY_ELEMENTS
                    };
                Map::set_elements_kind(new_map.op_arrow().op_arrow().op_arrow(), new_kind);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
            if 0 != NONE as i32 {
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
                    let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                        JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            kAcquireLoad,
                        ),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_GlobalDictionary(isolate, roots, dictionary, 0);
                } else {
                    let dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                        JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_NameDictionary(isolate, roots, dictionary, 0);
                }
            }
        }
        if Map::has_any_nonextensible_elements(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            return Just_bool_148(true);
        }
        // PreventExtensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow()) {
            if 0 != NONE as i32
                && JSTypedArray::GetLength(
                    Cast_JSTypedArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ) > 0
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(isolate),
                            if 0 == SEALED as i32 {
                                message_template::kCannotSealArrayBufferView
                            } else {
                                message_template::kCannotFreezeArrayBufferView
                            },
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        if !new_element_dictionary.is_null() {
            Self::set_elements(
                object.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_NumberDictionary(new_element_dictionary.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::elements(object.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            let dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                Self::element_dictionary(object.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            // Make sure we never go back to the fast case
            Self::RequireSlowElements(object.op_arrow().op_arrow().op_arrow(), dictionary.op_deref());
            if 0 != NONE as i32 {
                Self::ApplyAttributesToDictionary_NumberDictionary(
                    isolate,
                    ReadOnlyRoots::new_Isolate_ptr(isolate),
                    dictionary,
                    0,
                );
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn FastPropertyAt(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        representation: Representation,
        index: FieldIndex,
    ) -> Handle_JSAny {
        let raw_value = Handle_JSAny::new_Tagged_JSAny(
            Self::RawFastPropertyAt(object.op_arrow().op_arrow().op_arrow(), index),
            isolate,
        );
        Object::WrapForRead_0_Isolate(isolate, raw_value, representation)
    }

    // static
    pub unsafe fn DictionaryPropertyAt_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        dict_index: InternalIndex,
    ) -> Handle_Object {
        let dict = JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver);
        handle_Object(
            Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dict.op_arrow()).base.base, dict_index),
            isolate,
        )
    }

    // static
    pub unsafe fn DictionaryPropertyAt(
        object: DirectHandle_JSObject,
        dict_index: InternalIndex,
        heap: *mut Heap,
    ) -> optional_Tagged_Object {
        let backing_store = JSReceiver::raw_properties_or_hash_RelaxedLoadTag(
            object.op_arrow().op_arrow().op_arrow() as *const JSReceiver,
            kRelaxedLoad,
        );
        if !HeapObject::IsHeapObject_0a81(backing_store) {
            return optional_Tagged_Object::new();
        }
        if Heap::IsPendingAllocation_Tagged_HeapObject(
            heap,
            Cast_HeapObject_43a7(backing_store, SourceLocation::CurrentIfDebug()),
        ) {
            return optional_Tagged_Object::new();
        }
        if !IsPropertyDictionary(backing_store.base) {
            return optional_Tagged_Object::new();
        }
        let mut maybe_obj = Dictionary_NameDictionary_67b6::TryValueAt(
            &raw mut (*Cast_NameDictionary_9df1(backing_store, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            dict_index,
        );
        if !maybe_obj.to_bool() {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_ref_0(*optional_Tagged_Object::value(&raw mut maybe_obj))
    }

    // TODO(cbruni/jkummerow): Consider moving this into elements.cc.
    pub unsafe fn HasEnumerableElements(this: *mut Self) -> bool {
        // TODO(cbruni): cleanup
        let object = Tagged_JSObject::new_JSObject_ptr(this);
        match Self::GetElementsKind(object.op_arrow()) {
            PACKED_SMI_ELEMENTS
            | PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | PACKED_DOUBLE_ELEMENTS => {
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        Self::elements(object.op_arrow()).op_arrow(),
                    ))
                };
                return length > 0;
            }
            HOLEY_SMI_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                    Self::elements(object.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*elements.op_arrow()).base.base,
                    ))
                };
                let isolate = Isolate::Current();
                for i in 0..length {
                    if !FixedArray::is_the_hole(elements.op_arrow(), isolate, i) {
                        return true;
                    }
                }
                return false;
            }
            HOLEY_DOUBLE_ELEMENTS => {
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        Self::elements(object.op_arrow()).op_arrow(),
                    ))
                };
                // Zero-length arrays would use the empty FixedArray...
                if length == 0 {
                    return false;
                }
                // ...so only cast to FixedDoubleArray otherwise.
                let elements =
                    Cast_FixedDoubleArray_e8c4(Self::elements(object.op_arrow()), SourceLocation::CurrentIfDebug());
                for i in 0..length {
                    if !FixedDoubleArray::is_the_hole(elements.op_arrow(), i) {
                        return true;
                    }
                }
                return false;
            }
            UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS => {
                let byte_length = JSArrayBufferView::byte_length(
                    Cast_JSTypedArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const JSArrayBufferView,
                );
                return byte_length > 0;
            }
            RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                let length = JSTypedArray::GetLength(
                    Cast_JSTypedArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                );
                return length > 0;
            }
            DICTIONARY_ELEMENTS => {
                let elements =
                    Cast_NumberDictionary_16ea(Self::elements(object.op_arrow()), SourceLocation::CurrentIfDebug());
                return Dictionary_NumberDictionary_34b2::NumberOfEnumerableProperties(
                    elements.op_arrow() as *mut Dictionary_NumberDictionary_34b2
                ) > 0;
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                // We're approximating non-empty arguments objects here.
                return true;
            }
            FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS => {
                if String_::length(
                    Cast_String__JSAny_Tagged(
                        JSPrimitiveWrapper::value(Cast_ba99(object, SourceLocation::CurrentIfDebug()).op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) > 0
                {
                    return true;
                }
                return *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    Self::elements(object.op_arrow()).op_arrow(),
                )) > 0;
            }
            WASM_ARRAY_ELEMENTS => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            NO_ELEMENTS => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let isolate = Isolate::Current();
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        Self::DefineOwnAccessorIgnoreAttributes(&raw mut it, getter, setter, attributes)
    }

    pub unsafe fn DefineOwnAccessorIgnoreAttributes(
        it: *mut LookupIterator,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let isolate = LookupIterator::isolate(it);
        LookupIterator::UpdateProtector(it, MaybeDirectHandle_Object::new(), MaybeDirectHandle_Object::new());
        if PerformAccessCheck(it).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let object =
            Cast_JSObject_JSAny_DirectHandle(LookupIterator::GetReceiver(it), SourceLocation::CurrentIfDebug());
        // Ignore accessors on typed arrays.
        if LookupIterator::IsElement(it)
            && Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
        {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase_Factory,
            ));
        }
        if LookupIterator::TransitionToAccessorProperty(it, getter, setter, attributes).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn SetAccessor(
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
        info: DirectHandle_AccessorInfo,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle_Object {
        let isolate = Isolate::Current();
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        // Ignore accessors on typed arrays.
        if LookupIterator::IsElement(&raw const it)
            && Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().op_arrow().op_arrow())
        {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                LookupIterator::factory(&raw const it) as *mut FactoryBase_Factory,
            ));
        }
        let can_define = Self::CheckIfCanDefineAsConfigurable(
            isolate,
            &raw mut it,
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(info),
            Nothing_ShouldThrow(),
        );
        if can_define.IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_bool::FromJust_const(&raw const can_define) {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                LookupIterator::factory(&raw const it) as *mut FactoryBase_Factory,
            ));
        }
        if LookupIterator::TransitionToAccessorPair(
            &raw mut it,
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(info),
            attributes,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new();
        }
        MaybeDirectHandle_Object::new_JSObject_DirectHandle_JSObject(object)
    }

    // static
    pub unsafe fn CheckIfCanDefineAsConfigurable(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        if PerformAccessCheck(it).IsEmpty() {
            return Nothing_bool();
        }
        if LookupIterator::IsFound(it) {
            let attributes = JSReceiver::GetPropertyAttributes(it);
            if attributes.IsEmpty() {
                return Nothing_bool();
            }
            if Maybe_PropertyAttributes::FromJust(&raw const attributes) as i32 != ABSENT as i32 {
                if (Maybe_PropertyAttributes::FromJust(&raw const attributes) as i32 & DONT_DELETE as i32) != 0 {
                    if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                        return Just_bool_148(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_DirectHandle_Name(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    LookupIterator::GetName(it),
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Nothing_bool();
                    }
                }
                return Just_bool_148(true);
            }
        }
        if !Self::IsExtensible(
            isolate,
            Cast_JSObject_JSAny_DirectHandle(LookupIterator::GetReceiver(it), SourceLocation::CurrentIfDebug()),
        ) {
            if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Name(
                            Isolate::factory(isolate),
                            message_template::kDefineDisallowed,
                            LookupIterator::GetName(it),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn SlowReverseLookup(this: *mut Self, value: Tagged_Object) -> Tagged_Object {
        if JSReceiver::HasFastProperties(this as *const JSReceiver) {
            let descs = Map::instance_descriptors(HeapObject::map(&raw const (*this).base.base).op_arrow());
            let value_is_number = IsNumber(value);
            let mut range_1 = Map::IterateOwnDescriptors(HeapObject::map(&raw const (*this).base.base).op_arrow());
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descs.op_arrow(), i);
                if details.location() == property_location::kField {
                    let field_index = FieldIndex::ForDetails(HeapObject::map(&raw const (*this).base.base), details);
                    let property = Self::RawFastPropertyAt(this, field_index).base;
                    if field_index.is_double() {
                        if value_is_number
                            && HeapNumber::value(
                                Cast_HeapNumber_Object_Tagged(property, SourceLocation::CurrentIfDebug()).op_arrow(),
                            ) == Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
                                value,
                                SourceLocation::CurrentIfDebug(),
                            ))
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                            );
                        }
                    } else if property.base.op_eq_1_usize(value.base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                        );
                    }
                } else if details.kind() == property_kind::kData {
                    if DescriptorArray::GetStrongValue(descs.op_arrow(), i).base.op_eq_1_usize(value.base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                        );
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
            Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base)
        } else if Is_JSGlobalObject(&raw const (*this).base.base) {
            Dictionary_GlobalDictionary_84a6::SlowReverseLookup(
                &raw mut (*JSGlobalObject::global_dictionary(
                    Cast_JSGlobalObject_JSObject(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    kAcquireLoad,
                )
                .op_arrow())
                .base
                .base,
                value,
            )
        } else {
            Dictionary_NameDictionary_67b6::SlowReverseLookup(
                &raw mut (*JSReceiver::property_dictionary(this as *const JSReceiver).op_arrow()).base.base,
                value,
            )
        }
    }

    pub unsafe fn PrototypeRegistryCompactionCallback(value: Tagged_HeapObject, old_index: i32, new_index: i32) {
        let map = Cast_Map_HeapObject_Tagged(value, SourceLocation::CurrentIfDebug());
        let proto_info = Cast_PrototypeInfo_7e68(Map::prototype_info(map.op_arrow()), SourceLocation::CurrentIfDebug());
        PrototypeInfo::set_registry_slot(proto_info.op_arrow(), new_index);
    }

    // static
    pub unsafe fn MakePrototypesFast(
        receiver: DirectHandle_Object,
        where_to_start: WhereToStart,
        isolate: *mut Isolate,
    ) {
        if !IsJSReceiver(receiver.op_deref()) {
            return;
        }
        {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                Cast_JSReceiver_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
                where_to_start,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                'next: {
                    let current = DirectHandle_Object::new_JSPrototype(
                        PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(&raw const iter),
                    );
                    if IsWasmObject(current.op_deref()) {
                        break 'next;
                    }
                    if !IsJSObjectThatCanBeTrackedAsPrototype(current.op_deref()) {
                        return;
                    }
                    let current_obj = Cast_JSObject_Object_DirectHandle(current, SourceLocation::CurrentIfDebug());
                    let current_map =
                        HeapObject::map(&raw const (*current_obj.op_arrow().op_arrow().op_arrow()).base.base);
                    if Map::is_prototype_map(current_map.op_arrow()) {
                        // If the map is already marked as should be fast, we're done. Its
                        // prototypes will have been marked already as well.
                        if Map::should_be_fast_prototype_map(current_map.op_arrow()) {
                            return;
                        }
                        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(current_map, isolate);
                        Map::SetShouldBeFastPrototypeMap(map, true, isolate);
                        Self::OptimizeAsPrototype(current_obj, true);
                    }
                }
                PrototypeIterator::Advance(&raw mut iter);
            }
        }
    }
}

pub unsafe fn PrototypeBenefitsFromNormalization(object: Tagged_JSObject) -> bool {
    if !JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
        return false;
    }
    if IsJSGlobalProxy_Tagged_HeapObject(object.base) {
        return false;
    }
    // TODO(v8:11248) make bootstrapper create dict mode prototypes, too?
    if Bootstrapper::IsActive(Isolate::bootstrapper(Isolate::Current())) {
        return false;
    }
    !Map::is_prototype_map(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow())
        || !Map::should_be_fast_prototype_map(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow())
}

impl JSObject {
    // static
    pub unsafe fn OptimizeAsPrototype(object: DirectHandle_JSObject, enable_setup_mode: bool) {
        if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            return;
        }
        let isolate = Isolate::Current();
        let mut closure_info = DirectHandle_PrototypeSharedClosureInfo::new();
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut tagged_closure_info = Tagged_PrototypeSharedClosureInfo::new();
            if Map::TryGetPrototypeSharedClosureInfo(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                &raw mut tagged_closure_info,
            ) {
                closure_info = direct_handle_PrototypeSharedClosureInfo_Tagged_PrototypeSharedClosureInfo(
                    tagged_closure_info,
                    isolate,
                );
            }
        }
        if Map::is_prototype_map(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        ) {
            if enable_setup_mode && PrototypeBenefitsFromNormalization(object.op_deref()) {
                // First normalize to ensure all JSFunctions are DATA_CONSTANT.
                let kUseCache: bool = true;
                Self::NormalizeProperties_bool(
                    isolate,
                    object,
                    KEEP_INOBJECT_PROPERTIES,
                    0,
                    kUseCache,
                    c"NormalizeAsPrototype".as_ptr(),
                );
            }
            if Map::should_be_fast_prototype_map(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) && !JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver)
            {
                Self::MigrateSlowToFast(object, 0, c"OptimizeAsPrototype".as_ptr());
            }
        } else {
            let mut new_map = DirectHandle_Map::new();
            if enable_setup_mode && PrototypeBenefitsFromNormalization(object.op_deref()) {
                // First normalize to ensure all JSFunctions are DATA_CONSTANT. Don't use
                // the cache, since we're going to use the normalized version directly,
                // without making a copy.
                let kUseCache: bool = false;
                Self::NormalizeProperties_bool(
                    isolate,
                    object,
                    KEEP_INOBJECT_PROPERTIES,
                    0,
                    kUseCache,
                    c"NormalizeAndCopyAsPrototype".as_ptr(),
                );
                new_map = direct_handle_Map(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                );
            } else {
                new_map = DirectHandle_Map::new_Map(Map::Copy_(
                    isolate,
                    direct_handle_Map(
                        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                        isolate,
                    ),
                    c"CopyAsPrototype".as_ptr(),
                    SPECIAL_TRANSITION,
                ));
            }
            Map::set_is_prototype_map(new_map.op_arrow().op_arrow().op_arrow(), true);
            // Replace the pointer to the exact constructor with the Object function
            // from the same context if undetectable from JS. This is to avoid keeping
            // memory alive unnecessarily.
            let maybe_constructor = Map::GetConstructorRaw(new_map.op_arrow().op_arrow().op_arrow());
            if IsJSFunction(maybe_constructor) {
                let constructor = Cast_JSFunction_Object_Tagged(maybe_constructor, SourceLocation::CurrentIfDebug());
                if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(constructor.op_arrow()).op_arrow()) {
                    let context = JSFunction::native_context(constructor.op_arrow());
                    let object_function = Context::object_function(context.op_arrow() as *const Context);
                    Map::SetConstructor(
                        new_map.op_arrow().op_arrow().op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(object_function.base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        }
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            if !closure_info.is_null() {
                let mut proto_info = Tagged_PrototypeInfo::new();
                if TryCast_PrototypeInfo_7a39(
                    Map::prototype_info(
                        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                    ),
                    &raw mut proto_info,
                ) {
                    PrototypeInfo::set_prototype_shared_closure_info(
                        proto_info.op_arrow(),
                        Tagged_faf3::new_PrototypeSharedClosureInfo(closure_info.op_deref()),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }

    // static
    pub unsafe fn ReoptimizeIfPrototype(object: DirectHandle_JSObject) {
        let map = HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base);
        if !Map::is_prototype_map(map.op_arrow()) {
            return;
        }
        if !Map::should_be_fast_prototype_map(map.op_arrow()) {
            return;
        }
        Self::OptimizeAsPrototype(object, true);
    }

    // static
    pub unsafe fn LazyRegisterPrototypeUser(user: DirectHandle_Map, isolate: *mut Isolate) {
        let mut current_user = user;
        let mut current_user_info = Map::GetOrCreatePrototypeInfo(user, isolate);
        let mut iter = PrototypeIterator::new_DirectHandle_Map(isolate, user, PrototypeIterator::END_AT_NULL);
        'outer: while !PrototypeIterator::IsAtEnd(&raw const iter) {
            'next: {
                // Walk up the prototype chain as far as links haven't been registered yet.
                if PrototypeInfo::registry_slot(current_user_info.op_arrow().op_arrow().op_arrow())
                    != PrototypeInfo::UNREGISTERED
                {
                    break 'outer;
                }
                let maybe_proto = DirectHandle_Object::new_JSPrototype(
                    PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(&raw const iter),
                );
                // This checks for both proxies and shared objects.
                //
                // Proxies on the prototype chain are not supported. They make it
                // impossible to make any assumptions about the prototype chain anyway.
                //
                // Objects in the shared heap have fixed layouts and their maps never
                // change, so they don't need to be tracked as prototypes
                // anyway. Additionally, registering users of shared objects is not
                // threadsafe.
                if !IsAnyObjectThatCanBeTrackedAsPrototype(maybe_proto.op_deref()) {
                    break 'next;
                }
                let proto = Cast_JSReceiver_Object_DirectHandle(maybe_proto, SourceLocation::CurrentIfDebug());
                let proto_info = Map::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(proto, isolate);
                let maybe_registry = Handle_Object::new_Tagged_Object_Isolate_ptr(
                    PrototypeInfo::prototype_users(proto_info.op_arrow().op_arrow().op_arrow()).base,
                    isolate,
                );
                let registry: Handle_WeakArrayList = if HeapObject::IsSmi_Object(maybe_registry.op_deref()) {
                    Handle_WeakArrayList::new_ReadOnly_WeakArrayList(handle_ReadOnly_WeakArrayList(
                        ReadOnlyRoots::new(Isolate::heap(isolate)).empty_weak_array_list(),
                        isolate,
                    ))
                } else {
                    Cast_WeakArrayList_Object_Handle(maybe_registry, SourceLocation::CurrentIfDebug())
                };
                let mut slot: i32 = 0;
                let new_array = PrototypeUsers::Add(isolate, registry, current_user, &raw mut slot);
                PrototypeInfo::set_registry_slot(current_user_info.op_arrow().op_arrow().op_arrow(), slot);
                if !maybe_registry.base.is_identical_to(new_array.base) {
                    PrototypeInfo::set_prototype_users(
                        proto_info.op_arrow().op_arrow().op_arrow(),
                        Tagged_Union_Smi_WeakArrayList::new_WeakArrayList(new_array.op_deref()),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                if (*v8_flags.p()).trace_prototype_users.to_bool() {
                    PrintF(
                        c"Registering %p as a user of prototype %p (map=%p).\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(current_user.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                as *mut rt::c_void,
                            HeapObject::ptr(proto.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                as *mut rt::c_void,
                            HeapObject::map(proto.op_arrow().op_arrow().op_arrow() as *const HeapObject).base.base.ptr()
                                as *mut rt::c_void
                        ),
                    );
                }
                current_user = direct_handle_Map(
                    HeapObject::map(proto.op_arrow().op_arrow().op_arrow() as *const HeapObject),
                    isolate,
                );
                current_user_info = proto_info;
            }
            PrototypeIterator::Advance(&raw mut iter);
        }
    }

    // Can be called regardless of whether |user| was actually registered with
    // |prototype|. Returns true when there was a registration.
    // static
    pub unsafe fn UnregisterPrototypeUser(user: DirectHandle_Map, isolate: *mut Isolate) -> bool {
        // If it doesn't have a PrototypeInfo, it was never registered.
        if !Map::has_prototype_info(user.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        // If it had no prototype before, see if it had users that might expect
        // registration.
        if !IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(
            Map::prototype(user.op_arrow().op_arrow().op_arrow()).base,
        ) {
            let users = PrototypeInfo::prototype_users(
                Cast_PrototypeInfo_7e68(
                    Map::prototype_info(user.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base;
            return IsWeakArrayList(users);
        }
        let prototype = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Cast_JSReceiver_JSPrototype_Tagged(
                Map::prototype(user.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let user_info = Map::GetOrCreatePrototypeInfo(user, isolate);
        let slot = PrototypeInfo::registry_slot(user_info.op_arrow().op_arrow().op_arrow());
        if slot == PrototypeInfo::UNREGISTERED {
            return false;
        }
        let maybe_proto_info = Map::prototype_info(
            HeapObject::map(prototype.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        )
        .base;
        let proto_info = DirectHandle_PrototypeInfo::new_Tagged_PrototypeInfo(
            Cast_PrototypeInfo_Object_Tagged(maybe_proto_info, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let prototype_users = DirectHandle_WeakArrayList::new_Tagged_WeakArrayList(
            Cast_WeakArrayList_113e(
                PrototypeInfo::prototype_users(proto_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        PrototypeUsers::MarkSlotEmpty(prototype_users.op_deref(), slot);
        if (*v8_flags.p()).trace_prototype_users.to_bool() {
            PrintF(
                c"Unregistering %p as a user of prototype %p.\n".as_ptr(),
                rt::va!(
                    HeapObject::ptr(user.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void,
                    HeapObject::ptr(prototype.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void
                ),
            );
        }
        true
    }
}

// This function must be kept in sync with
// AccessorAssembler::InvalidateValidityCellIfPrototype() which does pre-checks
// before jumping here.
pub unsafe fn InvalidateOnePrototypeValidityCellInternal(map: Tagged_Map) {
    if (*v8_flags.p()).trace_prototype_users.to_bool() {
        PrintF(c"Invalidating prototype map %p 's cell\n".as_ptr(), rt::va!(map.base.base.ptr() as *mut rt::c_void));
    }
    let maybe_cell = Map::prototype_validity_cell(map.op_arrow(), kRelaxedLoad).base;
    if maybe_cell.base.op_ne_1_usize(Map::kNoValidityCellSentinel.base) {
        // Just set the value; the cell will be replaced lazily.
        let cell = Cast_Cell_Object_Tagged(maybe_cell, SourceLocation::CurrentIfDebug());
        if Cell::maybe_value(cell.op_arrow()).base.op_ne_0_usize(Map::kPrototypeChainInvalid.base) {
            Cell::set_maybe_value(
                cell.op_arrow(),
                Tagged_MaybeObject::new_ClearedWeakValue(Map::kPrototypeChainInvalid),
                SKIP_WRITE_BARRIER,
            );
        }
    }
    let mut prototype_info = Tagged_PrototypeInfo::new();
    if Map::TryGetPrototypeInfo(map.op_arrow(), &raw mut prototype_info) {
        PrototypeInfo::set_prototype_chain_enum_cache(
            prototype_info.op_arrow(),
            Tagged_Union_Smi_FixedArray_Undefined::new_Smi(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        // Previously created non-existent data handlers might no longer be valid,
        // ensure they are re-created if necessary.
        for i in 0..PrototypeInfo::kCachedHandlerCount as i32 {
            PrototypeInfo::set_cached_handler(
                prototype_info.op_arrow(),
                i,
                Tagged_Union_Smi_LoadHandler::new_Smi(Smi::zero()),
                SKIP_WRITE_BARRIER,
            );
        }
    }
    // We may inline accesses to constants stored in dictionary mode prototypes in
    // optimized code. When doing so, we install dependencies of group
    // |kPrototypeCheckGroup| on each prototype between the receiver's immediate
    // prototype and the holder of the constant property. This dependency is used
    // both to detect changes to the constant value itself, and other changes to
    // the prototype chain that invalidate the access to the given property from
    // the given receiver (like adding the property to another prototype between
    // the receiver and the (previous) holder). This works by de-opting this group
    // whenever the validity cell would be invalidated. However, the actual value
    // of the validity cell is not used. Therefore, we always trigger the de-opt
    // here, even if the cell was already invalid.
}

pub unsafe fn InvalidatePrototypeChainsInternal(mut map: Tagged_Map) {
    // We handle linear prototype chains by looping, and multiple children
    // by recursion, in order to reduce the likelihood of running into stack
    // overflows. So, conceptually, the outer loop iterates the depth of the
    // prototype tree, and the inner loop iterates the breadth of a node.
    let mut next_map = Tagged_Map::new();
    while !map.base.is_null() {
        InvalidateOnePrototypeValidityCellInternal(map);
        let mut proto_info = Tagged_PrototypeInfo::new();
        if !Map::TryGetPrototypeInfo(map.op_arrow(), &raw mut proto_info) {
            return;
        }
        if !IsWeakArrayList(PrototypeInfo::prototype_users(proto_info.op_arrow()).base) {
            return;
        }
        let prototype_users = Cast_WeakArrayList_113e(
            PrototypeInfo::prototype_users(proto_info.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let prototype_users_len =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(prototype_users.op_arrow()));
        // For now, only maps register themselves as users.
        for i in PrototypeUsers::kFirstIndex as u32..prototype_users_len {
            let mut heap_object = Tagged_HeapObject::new();
            if WeakArrayList::Get(prototype_users.op_arrow(), i).base.GetHeapObjectIfWeak(&raw mut heap_object)
                && IsMap_Tagged_HeapObject(heap_object)
            {
                // Walk the prototype chain (backwards, towards leaf objects) if
                // necessary.
                if next_map.base.is_null() {
                    next_map = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                } else {
                    InvalidatePrototypeChainsInternal(Cast_Map_HeapObject_Tagged(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    ));
                }
            }
        }
        map = next_map;
        next_map = Tagged_Map::new();
    }
}

impl JSObject {
    // static
    pub unsafe fn InvalidatePrototypeChains(map: Tagged_Map) -> Tagged_Map {
        InvalidatePrototypeChainsInternal(map);
        map
    }

    // We also invalidate global objects validity cell when a new lexical
    // environment variable is added. This is necessary to ensure that
    // Load/StoreGlobalIC handlers that load/store from global object's prototype
    // get properly invalidated.
    // Note, that the normal Load/StoreICs that load/store through the global object
    // in the prototype chain are not affected by appearance of a new lexical
    // variable and therefore we don't propagate invalidation down.
    // static
    pub unsafe fn InvalidatePrototypeValidityCell(global: Tagged_JSGlobalObject) {
        InvalidateOnePrototypeValidityCellInternal(HeapObject::map(
            &raw const (*global.op_arrow()).base.base.base.base.base,
        ));
    }

    pub unsafe fn SetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        value_obj: DirectHandle_Object,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe_bool {
        if from_javascript {
            if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
                && !Isolate::MayAccess(
                    isolate,
                    DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                    object,
                )
            {
                if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                    return Nothing_bool();
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // Silently ignore the change if value is not a JSReceiver or null.
        // SpiderMonkey behaves this way.
        let mut value = DirectHandle_JSPrototype::new();
        if !TryCast_JSPrototype_Object_DirectHandle(value_obj, &raw mut value) {
            return Just_bool_148(true);
        }
        let mut all_extensible = Map::is_extensible(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        let mut real_receiver = object;
        if from_javascript {
            // Find the first object in the chain whose prototype object is not
            // hidden.
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(real_receiver),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NON_HIDDEN,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                // Casting to JSObject is fine because hidden prototypes are never
                // JSProxies.
                real_receiver = PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(&raw const iter);
                PrototypeIterator::Advance(&raw mut iter);
                all_extensible = all_extensible
                    && Map::is_extensible(
                        HeapObject::map(&raw const (*real_receiver.op_arrow().op_arrow().op_arrow()).base.base)
                            .op_arrow(),
                    );
            }
        }
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*real_receiver.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::prototype(map.op_arrow().op_arrow().op_arrow()).base.base.op_eq_1_usize(value.op_deref().base.base) {
            return Just_bool_148(true);
        }
        let immutable_proto = Map::is_immutable_proto(map.op_arrow().op_arrow().op_arrow());
        if immutable_proto {
            let mut msg = DirectHandle_Object::new();
            if IsJSObjectPrototype(object.op_deref().base) {
                msg = DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::Object_prototype_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            } else {
                msg = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(object);
            }
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Object(
                            Isolate::factory(isolate),
                            message_template::kImmutablePrototypeSet,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        // From 6.1.7.3 Invariants of the Essential Internal Methods
        //
        // [[SetPrototypeOf]] ( V )
        // * ...
        // * If target is non-extensible, [[SetPrototypeOf]] must return false,
        //   unless V is the SameValue as the target's observed [[GetPrototypeOf]]
        //   value.
        if !all_extensible {
            if should_throw as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_JSObject(
                            Isolate::factory(isolate),
                            message_template::kNonExtensibleProto,
                            object,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        // Before we can set the prototype we need to be sure prototype cycles are
        // prevented.  It is sufficient to validate that the receiver is not in the
        // new prototype chain.
        let mut receiver = Tagged_JSReceiver::new();
        if TryCast_JSReceiver_JSPrototype_Tagged(value.op_deref(), &raw mut receiver) {
            {
                let mut iter = rt::room!(PrototypeIterator);
                PrototypeIterator::ctor(
                    &raw mut iter,
                    isolate,
                    receiver,
                    kStartAtReceiver,
                    PrototypeIterator::END_AT_NULL,
                );
                while !PrototypeIterator::IsAtEnd(&raw const iter) {
                    if PrototypeIterator::GetCurrent_JSReceiver(&raw const iter)
                        .base
                        .base
                        .op_eq_1_usize(object.op_deref().base.base)
                    {
                        if should_throw as i32 == kDontThrow as i32 {
                            return Just_bool_148(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kCyclicProto)
                                        .op_deref()
                                        .base
                                        .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Nothing_bool();
                        }
                    }
                    PrototypeIterator::Advance(&raw mut iter);
                }
            }
        }
        Isolate::UpdateProtectorsOnSetPrototype(isolate, real_receiver, DirectHandle_Object::new_JSPrototype(value));
        let new_map: DirectHandle_Map = {
            rt::large!(t_1, MapUpdater);
            MapUpdater::ctor(t_1, isolate, map);
            DirectHandle_Map::new_Map(MapUpdater::ApplyPrototypeTransition(t_1, value))
        };
        Self::MigrateToMap(isolate, real_receiver, new_map, 0);
        Just_bool_148(true)
    }

    // static
    pub unsafe fn SetImmutableProto(isolate: *mut Isolate, object: DirectHandle_JSObject) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::is_immutable_proto(map.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        let new_map = Map::TransitionToImmutableProto(isolate, map);
        HeapObject::set_map_Isolate(
            &raw mut (*object.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            new_map.op_deref(),
            kReleaseStore,
        );
    }

    pub unsafe fn EnsureCanContainElements(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        args: *mut JavaScriptArguments,
        arg_count: u32,
        mode: EnsureElementsMode,
    ) {
        Self::EnsureCanContainElements_FullObjectSlot(
            isolate,
            object,
            FullObjectSlot::new_usize_ptr(JavaScriptArguments::address_of_arg_at(args, 0)),
            arg_count,
            mode,
        );
    }

    pub unsafe fn ValidateElements(isolate: *mut Isolate, object: Tagged_JSObject) {}

    pub unsafe fn WouldConvertToSlowElements(this: *mut Self, index: u32) -> bool {
        if !Self::HasFastElements(this) {
            return false;
        }
        let capacity =
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(Self::elements(this).op_arrow()));
        let mut new_capacity: u32 = 0;
        ShouldConvertToSlowElements_Tagged_JSObject(
            Tagged_JSObject::new_JSObject_ptr(this),
            capacity,
            index,
            &raw mut new_capacity,
        )
    }
}

pub unsafe fn ShouldConvertToFastElements(
    object: Tagged_JSObject,
    dictionary: Tagged_NumberDictionary,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    // If properties with non-standard attributes or accessors were added, we
    // cannot go back to fast elements.
    if NumberDictionary::requires_slow_elements(dictionary.op_arrow()) {
        return false;
    }
    // Adding a property with this index will require slow elements.
    if index >= Smi::kMaxValue as u32 {
        return false;
    }
    if IsJSArray_Tagged_HeapObject(object.base) {
        let length =
            JSArray::length(Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()).base;
        if !IsSmi_Tagged_Object(length) {
            return false;
        }
        *new_capacity = Smi::ToInt(length) as u32;
    } else if IsJSArgumentsObject_Tagged_HeapObject(object.base) {
        return false;
    } else {
        *new_capacity = NumberDictionary::max_number_key(dictionary.op_arrow()).wrapping_add(1);
    }
    *new_capacity = index.wrapping_add(1).max(*new_capacity);
    let dictionary_size: u32 = HashTableBase::Capacity(&raw const (*dictionary.op_arrow()).base.base.base)
        .wrapping_mul(HashTable_NumberDictionary_b611::kEntrySize as u32);
    // Turn fast if the dictionary only saves 50% space.
    2u32.wrapping_mul(dictionary_size) >= *new_capacity
}

pub unsafe fn BestFittingFastElementsKind(object: Tagged_JSObject) -> ElementsKind {
    if !Map::CanHaveFastTransitionableElementsKind(
        HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow(),
    ) {
        return HOLEY_ELEMENTS;
    }
    if JSObject::HasSloppyArgumentsElements(object.op_arrow()) {
        return FAST_SLOPPY_ARGUMENTS_ELEMENTS;
    }
    if JSObject::HasStringWrapperElements(object.op_arrow()) {
        return FAST_STRING_WRAPPER_ELEMENTS;
    }
    let dictionary = JSObject::element_dictionary(object.op_arrow());
    let mut kind: ElementsKind = HOLEY_SMI_ELEMENTS;
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_NumberDictionary_b611::ToKey_ReadOnlyRoots(
                &raw mut (*dictionary.op_arrow()).base.base,
                GetReadOnlyRoots(),
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if IsNumber(key) {
                let value = Dictionary_NumberDictionary_34b2::ValueAt(
                    dictionary.op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    i,
                );
                if !IsNumber(value) {
                    return HOLEY_ELEMENTS;
                }
                if !IsSmi_Tagged_Object(value) {
                    if !(*v8_flags.p()).unbox_double_arrays.to_bool() {
                        return HOLEY_ELEMENTS;
                    }
                    kind = HOLEY_DOUBLE_ELEMENTS;
                }
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    kind
}

impl JSObject {
    // static
    pub unsafe fn AddDataElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        index: u32,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> Maybe_bool {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let mut old_length: u32 = 0;
        let mut new_capacity: u32 = 0;
        if IsJSArray_Tagged_HeapObject(object.op_deref().base) {
            rt::check!(
                Object::ToArrayLength(
                    JSArray::length(
                        Cast_JSArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    )
                    .base,
                    &raw mut old_length
                ),
                V8_Fatal,
                c"Object::ToArrayLength(Cast<JSArray>(*object)->length(), &old_length)"
            );
        }
        let mut kind = Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
        let mut elements = Self::elements(object.op_arrow().op_arrow().op_arrow());
        let mut dictionary_kind: ElementsKind = DICTIONARY_ELEMENTS;
        if IsSloppyArgumentsElementsKind(kind) {
            Tagged_FixedArrayBase::op_assign_d2e5(
                &raw mut elements,
                SloppyArgumentsElements::arguments(Cast_d283(elements, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
            dictionary_kind = SLOW_SLOPPY_ARGUMENTS_ELEMENTS;
        } else if IsStringWrapperElementsKind(kind) {
            dictionary_kind = SLOW_STRING_WRAPPER_ELEMENTS;
        }
        if attributes as i32 != NONE as i32 {
            kind = dictionary_kind;
        } else if IsNumberDictionary_Tagged_HeapObject(elements.base) {
            kind = if ShouldConvertToFastElements(
                object.op_deref(),
                Cast_NumberDictionary_16ea(elements, SourceLocation::CurrentIfDebug()),
                index,
                &raw mut new_capacity,
            ) {
                BestFittingFastElementsKind(object.op_deref())
            } else {
                dictionary_kind
            };
        } else if ShouldConvertToSlowElements_Tagged_JSObject(
            object.op_deref(),
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(elements.op_arrow())),
            index,
            &raw mut new_capacity,
        ) {
            kind = dictionary_kind;
        }
        let mut to = Object::OptimalElementsKind(value.op_deref());
        if IsHoleyElementsKind(kind) || !IsJSArray_Tagged_HeapObject(object.op_deref().base) || index > old_length {
            to = GetHoleyElementsKind(to);
            kind = GetHoleyElementsKind(kind);
        }
        to = GetMoreGeneralElementsKind(kind, to);
        let accessor = ElementsAccessor::ForKind(to);
        if ((**(accessor as *const *const ElementsAccessor_vtable)).Add)(
            accessor,
            isolate,
            rt::same_bytes(object),
            index,
            rt::same_bytes(value),
            attributes,
            new_capacity,
        )
        .IsEmpty()
        {
            return Nothing_bool();
        }
        if IsJSArray_Tagged_HeapObject(object.op_deref().base) && index >= old_length {
            let new_length = DirectHandle_Number::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                index.wrapping_add(1),
            ));
            JSArray::set_length_Tagged_Number(
                Cast_JSArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                new_length.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        Just_bool_148(true)
    }

    pub unsafe fn UpdateAllocationSite_1(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        to_kind: ElementsKind,
    ) -> bool {
        if !IsJSArray_Tagged_HeapObject(object.op_deref().base) {
            return false;
        }
        let mut site = DirectHandle_AllocationSite::new();
        let mut raw_site = Tagged_AllocationSite::new();
        if !AllocationSiteCache::Lookup(
            Isolate::allocation_site_cache(isolate),
            Cast_JSArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
            &raw mut raw_site,
        ) {
            return false;
        }
        site = direct_handle_AllocationSite(raw_site, isolate);
        AllocationSite::DigestTransitionFeedback_1(isolate, site, to_kind)
    }

    pub unsafe fn UpdateAllocationSite_0(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        to_kind: ElementsKind,
    ) -> bool {
        if !IsJSArray_Tagged_HeapObject(object.op_deref().base) {
            return false;
        }
        let mut site = DirectHandle_AllocationSite::new();
        let mut raw_site = Tagged_AllocationSite::new();
        if !AllocationSiteCache::Lookup(
            Isolate::allocation_site_cache(isolate),
            Cast_JSArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
            &raw mut raw_site,
        ) {
            return false;
        }
        site = direct_handle_AllocationSite(raw_site, isolate);
        AllocationSite::DigestTransitionFeedback_0(isolate, site, to_kind)
    }

    pub unsafe fn TransitionElementsKind(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mut to_kind: ElementsKind,
    ) {
        let from_kind = Self::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
        if IsHoleyElementsKind(from_kind) {
            to_kind = GetHoleyElementsKind(to_kind);
        }
        if from_kind == to_kind {
            return;
        }
        Self::UpdateAllocationSite_0(isolate, object, to_kind);
        if Self::elements(object.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
            || IsDoubleElementsKind(from_kind) == IsDoubleElementsKind(to_kind)
        {
            // No change is needed to the elements() buffer, the transition
            // only requires a map change.
            let new_map = Self::GetElementsTransitionMap(isolate, object, to_kind);
            Self::MigrateToMap(isolate, object, new_map, 0);
            if FlagValues::trace_elements_transitions.to_bool() {
                let elms = DirectHandle_FixedArrayBase::new_Tagged_FixedArrayBase(
                    Self::elements(object.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                Self::PrintElementsTransition(*stdout.p(), object, from_kind, elms, to_kind, elms);
            }
        } else {
            let c = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                Self::elements(object.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ));
            let this_1 = ElementsAccessor::ForKind(to_kind);
            if ((**(this_1 as *const *const ElementsAccessor_vtable)).GrowCapacityAndConvert)(
                this_1,
                isolate,
                rt::same_bytes(object),
                c,
            )
            .IsNothing()
            {
                rt::fatal!(V8_Fatal, c"Fatal JavaScript invalid size error when transitioning elements kind");
            }
        }
    }
}

pub unsafe fn HoleyElementsUsage_FixedArray(object: Tagged_JSObject, store: Tagged_FixedArray) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
        Smi::ToUInt(
            JSArray::length(Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()).base,
        )
    } else {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*store.op_arrow()).base.base))
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !FixedArray::is_the_hole(store.op_arrow(), isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

pub unsafe fn HoleyElementsUsage_FixedDoubleArray(object: Tagged_JSObject, store: Tagged_FixedDoubleArray) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
        Smi::ToUInt(
            JSArray::length(Cast_JSArray_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()).base,
        )
    } else {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*store.op_arrow()).base.base))
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !FixedDoubleArray::is_the_hole_Isolate_ptr(store.op_arrow(), isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

impl JSObject {
    pub unsafe fn GetFastElementsUsage(this: *mut Self) -> u32 {
        let mut store = Self::elements(this);
        let on_1 = Self::GetElementsKind(this);
        match on_1 {
            PACKED_SMI_ELEMENTS
            | PACKED_DOUBLE_ELEMENTS
            | PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS => {
                return if Is_JSArray(&raw const (*this).base.base) {
                    Smi::ToUInt(
                        JSArray::length(Cast_JSArray_JSObject(this, SourceLocation::CurrentIfDebug()).op_arrow()).base,
                    )
                } else {
                    *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(store.op_arrow()))
                };
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS
            | HOLEY_SMI_ELEMENTS
            | HOLEY_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | FAST_STRING_WRAPPER_ELEMENTS => {
                if on_1 == FAST_SLOPPY_ARGUMENTS_ELEMENTS {
                    Tagged_FixedArrayBase::op_assign_d2e5(
                        &raw mut store,
                        SloppyArgumentsElements::arguments(
                            Cast_d283(store, SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                    );
                }
                return HoleyElementsUsage_FixedArray(
                    Tagged_JSObject::new_JSObject_ptr(this),
                    Cast_FixedArray_FixedArrayBase_Tagged(store, SourceLocation::CurrentIfDebug()),
                );
            }
            HOLEY_DOUBLE_ELEMENTS => {
                if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(Self::elements(this).op_arrow()))
                    == 0
                {
                    return 0;
                }
                return HoleyElementsUsage_FixedDoubleArray(
                    Tagged_JSObject::new_JSObject_ptr(this),
                    Cast_FixedDoubleArray_e8c4(store, SourceLocation::CurrentIfDebug()),
                );
            }
            SLOW_SLOPPY_ARGUMENTS_ELEMENTS
            | SLOW_STRING_WRAPPER_ELEMENTS
            | DICTIONARY_ELEMENTS
            | WASM_ARRAY_ELEMENTS
            | NO_ELEMENTS
            | UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS
            | RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        0
    }

    pub unsafe fn GetPropertyWithInterceptor(it: *mut LookupIterator, done: *mut bool) -> MaybeHandle_JSAny {
        GetPropertyWithInterceptorInternal(it, LookupIterator::GetInterceptor(it), done)
    }

    pub unsafe fn HasRealNamedProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
    ) -> Maybe_bool {
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        JSReceiver::HasProperty(&raw mut it)
    }

    pub unsafe fn HasRealElementProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        index: u32,
    ) -> Maybe_bool {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            index as usize,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        JSReceiver::HasProperty(&raw mut it)
    }

    pub unsafe fn HasRealNamedCallbackProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        name: DirectHandle_Name,
    ) -> Maybe_bool {
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(object),
            key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let maybe_result = JSReceiver::GetPropertyAttributes(&raw mut it);
        if maybe_result.IsJust() {
            Just_bool_148(LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESSOR as i32)
        } else {
            Nothing_bool()
        }
    }
}

impl JSGlobalObject {
    pub unsafe fn InvalidatePropertyCell(global: DirectHandle_JSGlobalObject, name: DirectHandle_Name) {
        let isolate = Isolate::Current();
        // Regardless of whether the property is there or not invalidate
        // Load/StoreGlobalICs that load/store through global object's prototype.
        JSObject::InvalidatePrototypeValidityCell(global.op_deref());
        let dictionary = direct_handle_GlobalDictionary(
            Self::global_dictionary(global.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
            isolate,
        );
        let entry = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
            &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            name,
        );
        if entry.is_not_found() {
            return;
        }
        let cell = DirectHandle_PropertyCell::new(
            GlobalDictionary::CellAt(dictionary.op_arrow().op_arrow().op_arrow(), entry),
            isolate,
        );
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            PropertyCell::value(cell.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut details = PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow());
        details = details.set_cell_type(property_cell_type::kMutable);
        PropertyCell::InvalidateAndReplaceEntry(isolate, dictionary, entry, details, value);
    }

    // static
    pub unsafe fn HasRestrictedGlobalProperty(
        isolate: *mut Isolate,
        global: DirectHandle_JSGlobalObject,
        name: DirectHandle_Name,
    ) -> Maybe_bool {
        let mut config: LookupIterator_Configuration = LookupIterator::OWN_SKIP_INTERCEPTOR;
        if JSObject::HasNamedInterceptor(&raw const (*global.op_arrow().op_arrow().op_arrow()).base.base.base)
            && InterceptorInfo::has_dont_delete_property(
                JSObject::GetNamedInterceptor(&raw const (*global.op_arrow().op_arrow().op_arrow()).base.base.base)
                    .op_arrow(),
            )
        {
            config = LookupIterator::OWN;
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
            name,
            DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
            config,
        );
        let maybe = JSReceiver::GetPropertyAttributes(&raw mut it);
        if maybe.IsNothing() {
            return Nothing_bool();
        }
        // Global var and function bindings (except those that are introduced by
        // non-strict direct eval) are non-configurable and are therefore restricted
        // global properties.
        Just_bool_148((Maybe_PropertyAttributes::FromJust(&raw const maybe) as i32 & DONT_DELETE as i32) != 0)
    }
}

impl JSDate {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        constructor: DirectHandle_JSFunction,
        new_target: DirectHandle_JSReceiver,
        mut tv: f64,
    ) -> MaybeDirectHandle_JSDate {
        let mut result = DirectHandle_JSDate::new();
        if !Cast_JSDate_JSObject_MaybeHandle(
            JSObject::New(
                constructor,
                new_target,
                DirectHandle_AllocationSite::new(),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .To_JSDate(&raw mut result)
        {
            return MaybeDirectHandle_JSDate::new_NullMaybeType(kNullMaybe);
        }
        if DateCache::TryTimeClip(&raw mut tv) {
            Self::SetValue(result.op_arrow().op_arrow().op_arrow(), isolate, tv);
        } else {
            Self::SetNanValue(result.op_arrow().op_arrow().op_arrow());
        }
        MaybeDirectHandle_JSDate::new_JSDate(result)
    }

    // static
    pub unsafe fn CurrentTimeValue(isolate: *mut Isolate) -> isize {
        if (*v8_flags.p()).log_timer_events.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::CurrentTimeEvent(Isolate::v8_file_logger(isolate));
            }
        }
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return 4;
        }
        // According to ECMA-262, section 15.9.1, page 117, the precision of
        // the number in a Date object representing a particular instant in
        // time is milliseconds. Therefore, we floor the result of getting
        // the OS time.
        let this_1 = V8::GetCurrentPlatform();
        Platform::CurrentClockTimeMilliseconds(this_1)
    }

    // static
    pub unsafe fn GetField(isolate: *mut Isolate, raw_object: usize, smi_index: usize) -> usize {
        // Called through CallCFunction.
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let object = Tagged_Object::new_usize(raw_object);
        let index = Tagged_Smi::new_usize(smi_index);
        Self::DoGetField(
            Cast_JSDate_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
            index.value() as JSDate_FieldIndex,
        )
        .base
        .ptr()
    }

    pub unsafe fn DoGetField(this: *mut Self, isolate: *mut Isolate, index: JSDate_FieldIndex) -> Tagged_Object {
        let date_cache = Isolate::date_cache(isolate);
        if (index as i32) < Self::kFirstUncachedField as i32 {
            let stamp = Self::cache_stamp(this).base;
            if stamp.base.op_ne_1_usize(Isolate::date_cache_stamp(isolate).base) && HeapObject::IsSmi_Object(stamp) {
                // Since the stamp is not NaN, the value is also not NaN.
                let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(Self::value(this)));
                Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
            }
            match index {
                Self::kYear => return Self::year(this).base,
                Self::kMonth => return Self::month(this).base,
                Self::kDay => return Self::day(this).base,
                Self::kWeekday => return Self::weekday(this).base,
                Self::kHour => return Self::hour(this).base,
                Self::kMinute => return Self::min(this).base,
                Self::kSecond => return Self::sec(this).base,
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if index as i32 >= Self::kFirstUTCField as i32 {
            return Self::GetUTCField(this, index, Self::value(this), date_cache);
        }
        let time = Self::value(this);
        if isnan_f64(time) {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().nan_value().base.base.base);
        }
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(time));
        let days = DateCache::DaysFromTime(local_time_ms);
        if index as i32 == Self::kDays as i32 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(days).base);
        }
        let time_in_day_ms = DateCache::TimeInDay(local_time_ms, days);
        if index as i32 == Self::kMillisecond as i32 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms % 1000).base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms).base)
    }

    pub unsafe fn GetUTCField(
        this: *mut Self,
        index: JSDate_FieldIndex,
        value: f64,
        date_cache: *mut DateCache,
    ) -> Tagged_Object {
        if isnan_f64(value) {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().nan_value().base.base.base);
        }
        let time_ms: isize = rt::f64_to_isize(value);
        if index as i32 == Self::kTimezoneOffset as i32 {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromInt(DateCache::TimezoneOffsetMs(date_cache, time_ms)).base,
            );
        }
        let days = DateCache::DaysFromTime(time_ms);
        if index as i32 == Self::kWeekdayUTC as i32 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(DateCache::Weekday(date_cache, days)).base);
        }
        if index as i32 <= Self::kDayUTC as i32 {
            let mut year: i32 = 0;
            let mut month: i32 = 0;
            let mut day: i32 = 0;
            DateCache::YearMonthDayFromDays(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
            if index as i32 == Self::kYearUTC as i32 {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(year).base);
            }
            if index as i32 == Self::kMonthUTC as i32 {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(month).base);
            }
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(day).base);
        }
        let time_in_day_ms = DateCache::TimeInDay(time_ms, days);
        match index {
            Self::kHourUTC => {
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / (60 * 60 * 1000)).base)
            }
            Self::kMinuteUTC => {
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / (60 * 1000) % 60).base)
            }
            Self::kSecondUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / 1000 % 60).base),
            Self::kMillisecondUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms % 1000).base),
            Self::kDaysUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(days).base),
            Self::kTimeInDayUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms).base),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    // static
    pub unsafe fn SetValue(this: *mut Self, isolate: *mut Isolate, value: f64) {
        Self::set_value(this, value);
        let date_cache = Isolate::date_cache(isolate);
        // Since the stamp is not NaN, the value is also not NaN.
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(value));
        Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
    }

    pub unsafe fn SetNanValue(this: *mut Self) {
        Self::set_value(this, f64::NAN);
        let nan = Tagged_HeapNumber::new_ReadOnly_HeapNumber(GetReadOnlyRoots().nan_value());
        Self::set_cache_stamp(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_year(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_month(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_day(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_hour(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_min(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_sec(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
        Self::set_weekday(this, Tagged_Number::new_HeapNumber(nan), SKIP_WRITE_BARRIER);
    }

    pub unsafe fn UpdateFieldsAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        let time = Self::value(this);
        if isnan_f64(time) {
            // In this case all the cached fields are set to NaNs, thus no updates
            // necessary.
            return;
        }
        let date_cache = Isolate::date_cache(isolate);
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(time));
        Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
    }

    #[inline]
    pub unsafe fn SetCachedFields(
        this: *mut Self,
        isolate: *mut Isolate,
        local_time_ms: isize,
        date_cache: *mut DateCache,
    ) {
        let days = DateCache::DaysFromTime(local_time_ms);
        let time_in_day_ms = DateCache::TimeInDay(local_time_ms, days);
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        DateCache::YearMonthDayFromDays(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
        let weekday = DateCache::Weekday(date_cache, days);
        let hour: i32 = time_in_day_ms / (60 * 60 * 1000);
        let min: i32 = time_in_day_ms / (60 * 1000) % 60;
        let sec: i32 = time_in_day_ms / 1000 % 60;
        Self::set_cache_stamp(
            this,
            Tagged_Number::new_Smi(Isolate::GetDateCacheStampAndRecordUsage(isolate)),
            SKIP_WRITE_BARRIER,
        );
        Self::set_year(this, Tagged_Number::new_Smi(Smi::FromInt(year)), SKIP_WRITE_BARRIER);
        Self::set_month(this, Tagged_Number::new_Smi(Smi::FromInt(month)), SKIP_WRITE_BARRIER);
        Self::set_day(this, Tagged_Number::new_Smi(Smi::FromInt(day)), SKIP_WRITE_BARRIER);
        Self::set_weekday(this, Tagged_Number::new_Smi(Smi::FromInt(weekday)), SKIP_WRITE_BARRIER);
        Self::set_hour(this, Tagged_Number::new_Smi(Smi::FromInt(hour)), SKIP_WRITE_BARRIER);
        Self::set_min(this, Tagged_Number::new_Smi(Smi::FromInt(min)), SKIP_WRITE_BARRIER);
        Self::set_sec(this, Tagged_Number::new_Smi(Smi::FromInt(sec)), SKIP_WRITE_BARRIER);
    }
}

impl JSMessageObject {
    // static
    pub unsafe fn InitializeSourcePositions(isolate: *mut Isolate, message: DirectHandle_JSMessageObject) {
        Script::InitLineEnds(
            isolate,
            direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                Self::script(message.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
        );
        if Self::shared_info(message.op_arrow().op_arrow().op_arrow()).base.op_eq_1_usize(Smi::FromInt(-1).base) {
            Self::set_shared_info(
                message.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let shared_info = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Cast_SharedFunctionInfo_Object_Tagged(
                Self::shared_info(message.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::EnsureBytecodeArrayAvailable(
            isolate,
            shared_info,
            &raw mut is_compiled_scope,
            CreateSourcePositions::new(true),
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
        );
        let position = AbstractCode::SourcePosition(
            SharedFunctionInfo::abstract_code(shared_info.op_arrow().op_arrow(), isolate).op_arrow(),
            isolate,
            Self::bytecode_offset(message.op_arrow().op_arrow().op_arrow()).value(),
        );
        Self::set_start_position(message.op_arrow().op_arrow().op_arrow(), position);
        Self::set_end_position(message.op_arrow().op_arrow().op_arrow(), position.wrapping_add(1));
        Self::set_shared_info(
            message.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetLineNumber(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return Message::kNoLineNumberInfo;
        }
        let the_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(Self::script(this), Isolate::Current());
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return Message::kNoLineNumberInfo;
        }
        info.line.wrapping_add(1)
    }

    pub unsafe fn GetColumnNumber(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return -1;
        }
        let the_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(Self::script(this), Isolate::Current());
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return -1;
        }
        info.column
    }

    pub unsafe fn GetSource(this: *const Self) -> Tagged_String_ {
        let script_object = Self::script(this);
        if Script::HasValidSource(script_object.op_arrow()) {
            let source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script_object.op_arrow()).base.base);
            if IsString(source) {
                return Cast_String__Object_Tagged(source, SourceLocation::CurrentIfDebug());
            }
        }
        Tagged_String_::new_ReadOnly_InternalizedString(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).empty_string(),
        )
    }

    pub unsafe fn GetSourceLine(this: *const Self) -> DirectHandle_String_ {
        let isolate = Isolate::Current();
        if Script::type_(Self::script(this).op_arrow()) == script_type::kWasm {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let src = Handle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__c240(Script::source(Self::script(this).op_arrow()), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        DirectHandle_String_::new_String_(Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            src,
            info.line_start as u32,
            info.line_end as u32,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiver {
    pub base: HeapObject,
    pub properties_or_hash_: TaggedMember_9463,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject {
    pub base: JSReceiver,
    pub elements_: TaggedMember_FixedArrayBase,
}

impl JSObject {
    pub const kMapOffset: i32 = offset_of!(HeapObject, map_) as i32;
}

// The API currently still wants DefineOwnPropertyIgnoreAttributes to convert
// AccessorInfo objects to data fields. We allow FORCE_FIELD as an exception
// to the default behavior that calls the setter.
pub type JSObject_AccessorInfoHandling = u32;
impl JSObject {
    pub const FORCE_FIELD: JSObject_AccessorInfoHandling = 0;
    pub const DONT_FORCE_FIELD: JSObject_AccessorInfoHandling = 1;

    pub unsafe fn PrototypeRegistryCompactionCallback_plain(p0: usize, p1: i32, p2: i32) {
        Self::PrototypeRegistryCompactionCallback(rt::same_bytes(p0), p1, p2)
    }

    pub const kMinAddedElementsCapacity: u32 = 16;

    // Computes the new capacity when expanding the elements of a JSObject.
    #[inline]
    pub unsafe fn NewElementsCapacity(old_capacity: u32) -> u32 {
        // (old_capacity + 50%) + kMinAddedElementsCapacity
        let new_capacity: u32 =
            old_capacity.wrapping_add(old_capacity >> 1).wrapping_add(Self::kMinAddedElementsCapacity);
        // If we go past kMaxFixedArrayCapacity, but kMaxFixedArrayCapacity is still
        // more than the old_capacity plus the minimum growth amount, limit the
        // capacity to kMinAddedElementsCapacity.
        if new_capacity > kMaxFixedArrayCapacity
            && old_capacity.wrapping_add(Self::kMinAddedElementsCapacity) <= kMaxFixedArrayCapacity
        {
            return kMaxFixedArrayCapacity;
        }
        new_capacity
    }

    #[inline]
    pub unsafe fn NormalizeProperties(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        reason: *const i8,
    ) {
        let kUseCache: bool = true;
        Self::NormalizeProperties_bool(isolate, object, mode, expected_additional_properties, kUseCache, reason);
    }

    // Maximal number of elements (numbered 0 .. kMaxElementCount - 1).
    // Also maximal value of JSArray's length property.
    pub const kMaxElementCount: u32 = kMaxUInt32;

    pub const kMaxElementIndex: u32 = Self::kMaxElementCount - 1;

    // Maximal gap that can be introduced by adding an element beyond
    // the current elements length.
    pub const kMaxGap: u32 = 1024;

    // Maximal length of fast elements array that won't be checked for
    // being dense enough on expansion.
    pub const kMaxUncheckedFastElementsLength: i32 = 5000;

    // Same as above but for old arrays. This limit is more strict. We
    // don't want to be wasteful with long lived objects.
    pub const kMaxUncheckedOldFastElementsLength: i32 = 500;

    // This constant applies only to the initial map of "global.Object" and
    // not to arbitrary other JSObject maps.
    pub const kInitialGlobalObjectUnusedPropertiesCount: i32 = 4;

    pub const kMaxInstanceSize: i32 = 255 * kTaggedSize;

    pub const kMapCacheSize: i32 = 128;

    // When extending the backing storage for property values, we increase
    // its size by more than the 1 entry necessary, so sequentially adding fields
    // to the same object requires fewer allocations and copies.
    pub const kFieldsAdded: i32 = 3;

    pub const kMaxFirstInobjectPropertyOffset: i32 = (1 << kFirstInobjectPropertyOffsetBitCount) - 1;

    pub const kEndOfStrongFieldsOffset: i32 = (offset_of!(Self, elements_) + kTaggedSize as usize) as i32;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kMaxInObjectProperties: i32 = (Self::kMaxInstanceSize - Self::kHeaderSize) >> kTaggedSizeLog2;

    pub const kMaxJSApiObjectInObjectProperties: i32 =
        (Self::kMaxInstanceSize - Self::kHeaderSize - kCppHeapPointerSlotSize) >> kTaggedSizeLog2;

    pub const kMaxJSApiObjectEmbedderFields: i32 =
        (Self::kMaxFirstInobjectPropertyOffset - Self::kHeaderSize - kCppHeapPointerSlotSize) / kEmbedderDataSlotSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectExact {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWithEmbedderSlots {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlots {
    pub base: JSObject,
    pub cpp_heap_wrappable_: CppHeapPointerMember,
}

impl JSAPIObjectWithEmbedderSlots {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCustomElementsObject {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialObject {
    pub base: JSCustomElementsObject,
    pub cpp_heap_wrappable_: CppHeapPointerMember,
}

impl JSSpecialObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

// The set of tags that a JSExternalObject's value may carry. Any user-
// facing v8::External pointer maps to a tag in [kFirstExternalTypeTag,
// kLastExternalTypeTag]. Defined here so the ExternalPointerMember field
// below can reference it at template-argument position.
pub const kExternalObjectValueTagRange: ExternalPointerTagRange =
    ExternalPointerTagRange { first: kFirstExternalTypeTag, last: 57 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObject {
    pub base: JSObject,
    pub value_: ExternalPointerMember_18_57,
}

// JSAccessorPropertyDescriptor is just a JSObject with a specific initial
// map. This initial map adds in-object properties for "get", "set",
// "enumerable" and "configurable" properties, as assigned by the
// FromPropertyDescriptor function for regular accessor properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAccessorPropertyDescriptor {
    pub base: JSObject,
}

pub type JSAccessorPropertyDescriptor_Enum = u32;
impl JSAccessorPropertyDescriptor {
    pub const JS_ACCESSOR_PROPERTY_DESCRIPTOR_FIELDS_StartOffset: JSAccessorPropertyDescriptor_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kGetOffset: JSAccessorPropertyDescriptor_Enum = 12;
    pub const kGetOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kGetOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSetOffset: JSAccessorPropertyDescriptor_Enum = 16;
    pub const kSetOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kSetOffset as i32 + kTaggedSize - 1) as u32;
    pub const kEnumerableOffset: JSAccessorPropertyDescriptor_Enum = 20;
    pub const kEnumerableOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kEnumerableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kConfigurableOffset: JSAccessorPropertyDescriptor_Enum = 24;
    pub const kConfigurableOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kConfigurableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSAccessorPropertyDescriptor_Enum = 28;
    pub const kSizeEnd: JSAccessorPropertyDescriptor_Enum = (JSAccessorPropertyDescriptor::kSize as i32 + 0 - 1) as u32;
}

// JSDataPropertyDescriptor is just a JSObject with a specific initial map.
// This initial map adds in-object properties for "value", "writable",
// "enumerable" and "configurable" properties, as assigned by the
// FromPropertyDescriptor function for regular data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataPropertyDescriptor {
    pub base: JSObject,
}

pub type JSDataPropertyDescriptor_Enum = u32;
impl JSDataPropertyDescriptor {
    pub const JS_DATA_PROPERTY_DESCRIPTOR_FIELDS_StartOffset: JSDataPropertyDescriptor_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kValueOffset: JSDataPropertyDescriptor_Enum = 12;
    pub const kValueOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kValueOffset as i32 + kTaggedSize - 1) as u32;
    pub const kWritableOffset: JSDataPropertyDescriptor_Enum = 16;
    pub const kWritableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kWritableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kEnumerableOffset: JSDataPropertyDescriptor_Enum = 20;
    pub const kEnumerableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kEnumerableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kConfigurableOffset: JSDataPropertyDescriptor_Enum = 24;
    pub const kConfigurableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kConfigurableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSDataPropertyDescriptor_Enum = 28;
    pub const kSizeEnd: JSDataPropertyDescriptor_Enum = (JSDataPropertyDescriptor::kSize as i32 + 0 - 1) as u32;
}

// JSIteratorResult is just a JSObject with a specific initial map.
// This initial map adds in-object properties for "done" and "value",
// as specified by ES6 section 25.1.1.3 The IteratorResult Interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorResult {
    pub base: JSObject,
}

pub type JSIteratorResult_Enum = u32;
impl JSIteratorResult {
    pub const JS_ITERATOR_RESULT_FIELDS_StartOffset: JSIteratorResult_Enum = (JSObject::kHeaderSize - 1) as u32;
    pub const kValueOffset: JSIteratorResult_Enum = 12;
    pub const kValueOffsetEnd: JSIteratorResult_Enum = (JSIteratorResult::kValueOffset as i32 + kTaggedSize - 1) as u32;
    pub const kDoneOffset: JSIteratorResult_Enum = 16;
    pub const kDoneOffsetEnd: JSIteratorResult_Enum = (JSIteratorResult::kDoneOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSIteratorResult_Enum = 20;
    pub const kSizeEnd: JSIteratorResult_Enum = (JSIteratorResult::kSize as i32 + 0 - 1) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxy {
    pub base: JSSpecialObject,
}

impl JSGlobalProxy {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObject {
    pub base: JSSpecialObject,
    pub global_proxy_: TaggedMember_JSGlobalProxy,
    pub global_proxy_for_api_: TaggedMember_JSGlobalProxy,
}

impl JSGlobalObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapper {
    pub base: JSCustomElementsObject,
    pub value_: TaggedMember_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDate {
    pub base: JSObject,
    pub value_: UnalignedDoubleMember,
    pub year_: TaggedMember_Number,
    pub month_: TaggedMember_Number,
    pub day_: TaggedMember_Number,
    pub weekday_: TaggedMember_Number,
    pub hour_: TaggedMember_Number,
    pub min_: TaggedMember_Number,
    pub sec_: TaggedMember_Number,
    pub cache_stamp_: TaggedMember_Number,
}

// The order is important. It must be kept in sync with date macros
// in macros.py.
pub type JSDate_FieldIndex = u32;
impl JSDate {
    pub const kYear: JSDate_FieldIndex = 0;
    pub const kMonth: JSDate_FieldIndex = 1;
    pub const kDay: JSDate_FieldIndex = 2;
    pub const kWeekday: JSDate_FieldIndex = 3;
    pub const kHour: JSDate_FieldIndex = 4;
    pub const kMinute: JSDate_FieldIndex = 5;
    pub const kSecond: JSDate_FieldIndex = 6;
    pub const kFirstUncachedField: JSDate_FieldIndex = 7;
    pub const kMillisecond: JSDate_FieldIndex = JSDate::kFirstUncachedField;
    pub const kDays: JSDate_FieldIndex = 8;
    pub const kTimeInDay: JSDate_FieldIndex = 9;
    pub const kFirstUTCField: JSDate_FieldIndex = 10;
    pub const kYearUTC: JSDate_FieldIndex = JSDate::kFirstUTCField;
    pub const kMonthUTC: JSDate_FieldIndex = 11;
    pub const kDayUTC: JSDate_FieldIndex = 12;
    pub const kWeekdayUTC: JSDate_FieldIndex = 13;
    pub const kHourUTC: JSDate_FieldIndex = 14;
    pub const kMinuteUTC: JSDate_FieldIndex = 15;
    pub const kSecondUTC: JSDate_FieldIndex = 16;
    pub const kMillisecondUTC: JSDate_FieldIndex = 17;
    pub const kDaysUTC: JSDate_FieldIndex = 18;
    pub const kTimeInDayUTC: JSDate_FieldIndex = 19;
    pub const kTimezoneOffset: JSDate_FieldIndex = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMessageObject {
    pub base: JSObject,
    pub message_type_: TaggedMember_Smi,
    pub argument_: TaggedMember_Object,
    pub script_: TaggedMember_Script,
    pub stack_trace_: TaggedMember_Union_StackTraceInfo_TheHole,
    pub shared_info_: TaggedMember_Union_Smi_SharedFunctionInfo,
    // Raw data fields below (treated as non-pointers by BodyDescriptor).
    pub bytecode_offset_: TaggedMember_Smi,
    pub start_position_: TaggedMember_Smi,
    pub end_position_: TaggedMember_Smi,
    pub error_level_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFromSyncIterator {
    pub base: JSObject,
    pub sync_iterator_: TaggedMember_JSReceiver,
    pub next_: TaggedMember_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIterator {
    pub base: JSObject,
    pub string_: TaggedMember_String_,
    pub index_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper {
    pub base: JSObject,
    pub underlying_: JSValidIteratorWrapper_IteratorRecord,
}

// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper_IteratorRecord {
    pub object_: TaggedMember_JSReceiver,
    pub next_: TaggedMember_JSAny,
}

// JSPromiseWithResolversResult is just a JSObject with a specific initial map.
// This initial map adds in-object properties for "promise", "resolve", and
// "reject", in that order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseWithResolversResult {
    pub base: JSObject,
}

pub type JSPromiseWithResolversResult_Enum = u32;
impl JSPromiseWithResolversResult {
    pub const JS_PROMISE_WITHRESOLVERS_RESULT_FIELDS_StartOffset: JSPromiseWithResolversResult_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kPromiseOffset: JSPromiseWithResolversResult_Enum = 12;
    pub const kPromiseOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kPromiseOffset as i32 + kTaggedSize - 1) as u32;
    pub const kResolveOffset: JSPromiseWithResolversResult_Enum = 16;
    pub const kResolveOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kResolveOffset as i32 + kTaggedSize - 1) as u32;
    pub const kRejectOffset: JSPromiseWithResolversResult_Enum = 20;
    pub const kRejectOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kRejectOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSPromiseWithResolversResult_Enum = 24;
    pub const kSizeEnd: JSPromiseWithResolversResult_Enum = (JSPromiseWithResolversResult::kSize as i32 + 0 - 1) as u32;
}

// JSUint8ArraySetFromResult is just a JSObject with a specific initial map.
// This initial map adds in-object properties for "read" and "written",
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSUint8ArraySetFromResult {
    pub base: JSObject,
}

pub type JSUint8ArraySetFromResult_Enum = u32;
impl JSUint8ArraySetFromResult {
    pub const JS_UINT8_ARRAY_SET_FROM_RESULT_FIELDS_StartOffset: JSUint8ArraySetFromResult_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kReadOffset: JSUint8ArraySetFromResult_Enum = 12;
    pub const kReadOffsetEnd: JSUint8ArraySetFromResult_Enum =
        (JSUint8ArraySetFromResult::kReadOffset as i32 + kTaggedSize - 1) as u32;
    pub const kWrittenOffset: JSUint8ArraySetFromResult_Enum = 16;
    pub const kWrittenOffsetEnd: JSUint8ArraySetFromResult_Enum =
        (JSUint8ArraySetFromResult::kWrittenOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSUint8ArraySetFromResult_Enum = 20;
    pub const kSizeEnd: JSUint8ArraySetFromResult_Enum = (JSUint8ArraySetFromResult::kSize as i32 + 0 - 1) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInternalPrototypeBase {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromisePrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSApiObject {
    pub base: JSAPIObjectWithEmbedderSlots,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLastDummyApiObject {
    pub base: JSApiObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialApiObject {
    pub base: JSSpecialObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextExtensionObject {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSError {
    pub base: JSObject,
}
