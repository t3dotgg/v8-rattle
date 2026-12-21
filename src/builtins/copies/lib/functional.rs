// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use std::marker::PhantomData;
use crate::lib::functional;
use crate::lib::functional::{
    CREATE_POLICY, __is_null_fn_3, __is_null_member, __policy, __policy_func, __policy_func_10, __policy_func_100,
    __policy_func_107, __policy_func_108, __policy_func_109, __policy_func_110, __policy_func_111, __policy_func_112,
    __policy_func_113, __policy_func_114, __policy_func_115, __policy_func_116, __policy_func_84, __policy_func_86,
    __policy_func_87, __policy_func_88, __policy_func_90, __policy_func_91, __policy_func_95, __policy_func_96,
    __policy_func_98, __policy_storage, function, function_26, function_27, function_3, function_37, function_5,
    function_7,
};
use crate::lib::type_traits::{__invoke_r_map, __invoke_r_move, false_type};
use crate::lib::utility::pair;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_array_gen::{
    ArrayBuiltinsAssembler, CloneElementsOfFixedArrayClosure, GenerateArrayPrototypePushImplClosure,
    GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
};
use crate::src::builtins::builtins_async_generator_gen::GenerateAsyncGeneratorReturnImplClosure;
use crate::src::builtins::builtins_async_iterator_gen::{
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
    GenerateAsyncFromSyncIteratorPrototypeNextImplClosure, GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
    GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
};
use crate::src::builtins::builtins_call_gen::CallReceiverClosure;
use crate::src::builtins::builtins_collections_gen::{
    AddConstructorEntriesFromSetClosure, BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2, FindKeyIndexForInsertionClosure,
    FindKeyIndexForKeyClosure, FindOrderedHashTableEntryForBigIntKeyClosure,
    FindOrderedHashTableEntryForHeapNumberKeyClosure, FindOrderedHashTableEntryForOtherKeyClosure,
    FindOrderedHashTableEntryForSmiKeyClosure, FindOrderedHashTableEntryForStringKeyClosure,
    GenerateWeakCollectionSetImplClosure, GenerateWeakMapPrototypeGetOrInsertImplClosure,
    LoadAndNormalizeFixedArrayElementClosure, TransitionAndUpdateClosure,
};
use crate::src::builtins::builtins_constructor_gen::{
    GenerateConstructBaselineImplClosure, GenerateConstructForwardAllArgsBaselineImplClosure,
    GenerateConstructForwardAllArgsWithFeedbackImplClosure, GenerateConstructWithFeedbackImplClosure,
    GenerateConstructWithSpreadBaselineImplClosure, GenerateConstructWithSpreadWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_internal_gen::{
    GetPropertyAssemblerGenerateGetPropertyImplClosure, GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
};
use crate::src::builtins::builtins_intl_gen::{
    GenerateStringToLowerCaseIntlImplClosure, GenerateWasmStringToLowerCaseIntlImplClosure,
};
use crate::src::builtins::builtins_microtask_queue_gen::RunPromiseHookClosure;
use crate::src::builtins::builtins_number_gen::{
    GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
};
use crate::src::builtins::builtins_object_gen::{
    GenerateObjectAssignImplClosure, ObjectToStringAssemblerGenerateObjectToStringImplClosure,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
};
use crate::src::builtins::builtins_regexp_gen::{
    ConstructNewResultFromMatchInfoClosure, FlatSubject, RegExpBuiltinsAssemblerMatches,
    RegExpBuiltinsAssemblerRegExpInitializeClosure, RegExpBuiltinsAssemblerRegExpInitializeClosure_2,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_3, RegExpBuiltinsAssemblerRegExpInitializeClosure_4,
    RegExpMatchGlobalClosure, ReplaceMatchesClosure,
};
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, AllocateConsStringClosure, AllocateConsStringClosure_2,
    CopyStringCharactersClosure, GenerateStringPrototypeMatchAllImplClosure, GenerateStringPrototypeReplaceImplClosure,
    GenerateStringPrototypeSplitImplClosure, StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
};
use crate::src::builtins::copies::lib::type_traits::{
    __invoke_r_get_function_context_slot_initial_value_closure, __invoke_r_is_prototype_typed_array_prototype_closure,
    __invoke_r_load_fast_properties_closure, __invoke_r_negate_closure,
};
use crate::src::builtins::copies::src::codegen::code_stub_assembler::{CopyRangeClosureObject, CopyRangeClosureSmi};
use crate::src::builtins::setup_builtins_internal::SetupBuiltinsInternalClosure;
use crate::src::codegen::code_stub_assembler::{
    BuildAppendJSArrayClosure, BuildFastArrayForEachClosure, CallIteratorNextClosure, CheckClosure,
    CodeStubAssemblerFillFixedArrayWithValueClosure, CodeStubAssemblerFillFixedArrayWithValueClosure_2,
    CodeStubAssemblerFillFixedArrayWithValueClosure_3, CodeStubAssemblerFillFixedArrayWithValueClosure_4,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2, CodeStubAssemblerHasPropertyClosure,
    CodeStubAssemblerHasPropertyClosure_2, CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
    CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2, CodeStubAssemblerLoadFastPropertiesClosure,
    CodeStubAssemblerLoadFastPropertiesClosure_2, CodeStubAssemblerLoadMapBackPointerClosure,
    CodeStubAssemblerLoadMapBackPointerClosure_2, CodeStubAssemblerToLengthInlineClosure,
    CodeStubAssemblerToLengthInlineClosure_2, CodeStubAssemblerToNumberInlineClosure,
    CodeStubAssemblerToNumberInlineClosure_2, CopyToFixedArrayWithHolesClosure, ExtractToFixedArrayClosure,
    FastCloneJSObjectClosure, ForOfNextHelperClosure, GenerateBinaryOpAndTryPatchCodeClosure,
    GenerateUnaryOpAndTryPatchCodeClosure, GetResultValueForHoleClosure, LookupLinearClosure, MetaTableAccessor,
    MoveElementsClosure, SelectConstantClosure, SelectConstantClosure_2,
};
use crate::src::codegen::interface_descriptors::{
    CallTrampolineBaselineCompactDescriptor, CallTrampolineBaselineDescriptor,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, RawPtrT, TNode, Uint16T, Uint32T, UintPtrT};
use crate::src::codegen::turboshaft_builtins_assembler::TaggedToWord32OrBigIntImplClosure;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerState, TypedCodeAssemblerVariable};
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::handles::handles::Handle_2;
use crate::src::ic::accessor_assembler::{
    AccessorAssemblerLazyLoadICParametersClosure, AccessorAssemblerLazyLoadICParametersClosure_2,
    AccessorAssemblerLazyLoadICParametersClosure_3, ExitPointClosure, GenerateCloneObjectICSlowClosure,
    HandleLoadFieldClosure, HandleStoreFieldAndReturnClosure, HandleStoreICProtoHandlerClosure, LoadICFieldClosure,
    StoreICFrequentHandlerClosure,
};
use crate::src::ic::binary_op_assembler::{
    BinaryOpAssemblerGenerateDivideWithFeedbackClosure, BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2, BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
    BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2, BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
    BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2, BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
    BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2, MakeVectorSlotFeedbackUpdaterClosure,
};
use crate::src::ic::unary_op_assembler::{
    ADD_VALUE_DECREMENT, ADD_VALUE_INCREMENT, NegateClosure, UnaryOpAssemblerImplIncrementOrDecrementClosure,
    UnaryOpAssemblerImplIncrementOrDecrementClosure_2, UnaryOpAssemblerImplIncrementOrDecrementClosure_3,
};
use crate::src::interpreter::interpreter_assembler::CallJSWithSpreadAndDispatchClosure;
use crate::src::interpreter::interpreter_generator::{BinaryOpWithFeedbackWithoutDispatchClosure, GenerateImplClosure};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSMapIterator, JSSetIterator};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, JSPrototype, Number, Union};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __is_null(__f: Ptr<function_3<TNode<Name>>>) -> bool { !__f.to_bool() }

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __create_fast_clone_js_object_closure() -> Ptr<Self> {
        CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE_2.p()
    }

    #[inline]
    pub unsafe fn __create_member() -> Ptr<Self> { CREATE_POLICY.p() }
}

pub static CREATE_POLICY_FN: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fn),
    __destroy: Some(__policy::__large_destroy_c_fn),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fill_fixed_array_with_value_closure),
    __destroy: Some(__policy::__large_destroy_c_fill_fixed_array_with_value_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REPLACE_MATCHES_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_replace_matches_closure),
    __destroy: Some(__policy::__large_destroy_c_replace_matches_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_initialize_closure_2),
    __destroy: Some(__policy::__large_destroy_c_regexp_initialize_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FIND_KEY_INDEX_FOR_KEY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_find_key_index_for_key_closure),
    __destroy: Some(__policy::__large_destroy_c_find_key_index_for_key_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_length_inline_closure_2),
    __destroy: Some(__policy::__large_destroy_c_to_length_inline_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_BUILD_APPEND_JS_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_append_js_array_closure),
    __destroy: Some(__policy::__large_destroy_c_build_append_js_array_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CONSTRUCT_NEW_RESULT_FROM_MATCH_INFO_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_construct_new_result_from_match_info_closure),
    __destroy: Some(__policy::__large_destroy_c_construct_new_result_from_match_info_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_alloc_and_copy_string_characters_closure),
    __destroy: Some(__policy::__large_destroy_c_alloc_and_copy_string_characters_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_OBJECT_ASSIGN_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_object_assign_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_object_assign_impl_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_COPY_RANGE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_range_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_range_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fill_fixed_array_with_value_closure_2),
    __destroy: Some(__policy::__large_destroy_c_fill_fixed_array_with_value_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_set_or_copy_data_properties_closure_2),
    __destroy: Some(__policy::__large_destroy_c_set_or_copy_data_properties_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_RETURN_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_prototype_return_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_prototype_return_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_method_closure_2),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_method_closure_2),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_alloc_and_copy_string_characters_closure_2),
    __destroy: Some(__policy::__large_destroy_c_alloc_and_copy_string_characters_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_GENERATOR_RETURN_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_async_generator_return_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_async_generator_return_impl_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_extract_to_fixed_array_closure),
    __destroy: Some(__policy::__large_destroy_c_extract_to_fixed_array_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_fast_js_array_closure_2),
        __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_fast_js_array_closure_2),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_method_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_method_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_CLONE_ELEMENTS_OF_FIXED_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_clone_elements_of_fixed_array_closure),
    __destroy: Some(__policy::__large_destroy_c_clone_elements_of_fixed_array_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_REPLACE_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_replace_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_replace_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_from_char_code_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_from_char_code_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_CHECK_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_check_closure),
    __destroy: Some(__policy::__large_destroy_c_check_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_COPY_RANGE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_range_closure_2),
    __destroy: Some(__policy::__large_destroy_c_copy_range_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_fast_js_array_closure),
        __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_fast_js_array_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_string_prototype_split_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_split_impl_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_set_or_copy_data_properties_closure),
    __destroy: Some(__policy::__large_destroy_c_set_or_copy_data_properties_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_LOOKUP_LINEAR_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_lookup_linear_closure),
    __destroy: Some(__policy::__large_destroy_c_lookup_linear_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_SET_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_constructor_entries_from_set_closure),
    __destroy: Some(__policy::__large_destroy_c_add_constructor_entries_from_set_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_CLONE_OBJECT_IC_SLOW_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_clone_object_ic_slow_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_clone_object_ic_slow_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_HAS_PROPERTY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_has_property_closure),
    __destroy: Some(__policy::__large_destroy_c_has_property_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_HANDLE_STORE_IC_PROTO_HANDLER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_handle_store_ic_proto_handler_closure),
    __destroy: Some(__policy::__large_destroy_c_handle_store_ic_proto_handler_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_string_characters_closure),
    __destroy: Some(__policy::__large_destroy_c_copy_string_characters_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REGEXP_MATCH_GLOBAL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_match_global_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_match_global_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CALL_RECEIVER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_receiver_closure),
    __destroy: Some(__policy::__large_destroy_c_call_receiver_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_extract_to_fixed_array_closure_2),
    __destroy: Some(__policy::__large_destroy_c_extract_to_fixed_array_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_clone_js_object_closure),
    __destroy: Some(__policy::__large_destroy_c_fast_clone_js_object_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CALL_RECEIVER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_receiver_closure_2),
    __destroy: Some(__policy::__large_destroy_c_call_receiver_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_copy_string_characters_closure_2),
    __destroy: Some(__policy::__large_destroy_c_copy_string_characters_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_regexp_initialize_closure),
    __destroy: Some(__policy::__large_destroy_c_regexp_initialize_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_MAKE_VECTOR_SLOT_FEEDBACK_UPDATER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_make_vector_slot_feedback_updater_closure),
    __destroy: Some(__policy::__large_destroy_c_make_vector_slot_feedback_updater_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_LOOKUP_LINEAR_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_lookup_linear_closure_2),
    __destroy: Some(__policy::__large_destroy_c_lookup_linear_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_STRING_PROTOTYPE_MATCH_ALL_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_string_prototype_match_all_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_string_prototype_match_all_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_ARRAY_PROTOTYPE_PUSH_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_array_prototype_push_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_array_prototype_push_impl_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_CREATE_OBJECT_FROM_SLOW_BOILERPLATE_HELPER_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_create_object_from_slow_boilerplate_helper_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_create_object_from_slow_boilerplate_helper_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_length_inline_closure),
    __destroy: Some(__policy::__large_destroy_c_to_length_inline_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fast_clone_js_object_closure_2),
    __destroy: Some(__policy::__large_destroy_c_fast_clone_js_object_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_THROW_IMPL_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_generate_async_from_sync_iterator_prototype_throw_impl_closure),
        __destroy: Some(__policy::__large_destroy_c_generate_async_from_sync_iterator_prototype_throw_impl_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_string_from_char_code_impl_closure_2),
    __destroy: Some(__policy::__large_destroy_c_generate_string_from_char_code_impl_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_EXIT_POINT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_exit_point_closure),
    __destroy: Some(__policy::__large_destroy_c_exit_point_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TO_NUMBER_INLINE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_to_number_inline_closure),
    __destroy: Some(__policy::__large_destroy_c_to_number_inline_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_clone_elements_of_fixed_array_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CloneElementsOfFixedArrayClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_array_prototype_push_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateArrayPrototypePushImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_generator_return_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncGeneratorReturnImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_method_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(Ptr::new(p0))
            .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_async_from_sync_iterator_method_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(Ptr::new(p0))
            .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_call_receiver_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_call_receiver_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_fast_js_array_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_find_key_index_for_key_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FindKeyIndexForKeyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_add_constructor_entries_from_set_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AddConstructorEntriesFromSetClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_set_or_copy_data_properties_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_set_or_copy_data_properties_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_object_assign_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateObjectAssignImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_initialize_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_initialize_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_regexp_match_global_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RegExpMatchGlobalClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_replace_matches_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ReplaceMatchesClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_construct_new_result_from_match_info_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ConstructNewResultFromMatchInfoClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_from_char_code_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_from_char_code_impl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_replace_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateStringPrototypeReplaceImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_match_all_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateStringPrototypeMatchAllImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_string_prototype_split_impl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateStringPrototypeSplitImplClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_copy_string_characters_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CopyStringCharactersClosure<String>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_copy_string_characters_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyStringCharactersClosure<RawPtrT>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_alloc_and_copy_string_characters_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AllocAndCopyStringCharactersClosure<String>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_alloc_and_copy_string_characters_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<AllocAndCopyStringCharactersClosure<RawPtrT>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fast_clone_js_object_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FastCloneJSObjectClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fast_clone_js_object_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FastCloneJSObjectClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_to_number_inline_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToNumberInlineClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_to_length_inline_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToLengthInlineClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_to_length_inline_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerToLengthInlineClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_lookup_linear_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LookupLinearClosure<DescriptorArray>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_lookup_linear_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<LookupLinearClosure<TransitionArray>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_check_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<CheckClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_has_property_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerHasPropertyClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_build_append_js_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<BuildAppendJSArrayClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_extract_to_fixed_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ExtractToFixedArrayClosure<IntPtrT>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_extract_to_fixed_array_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ExtractToFixedArrayClosure<Smi>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fill_fixed_array_with_value_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fill_fixed_array_with_value_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_copy_range_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyRangeClosureSmi>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_copy_range_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CopyRangeClosureObject>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_handle_store_ic_proto_handler_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<HandleStoreICProtoHandlerClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_clone_object_ic_slow_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<GenerateCloneObjectICSlowClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_exit_point_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ExitPointClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_make_vector_slot_feedback_updater_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<MakeVectorSlotFeedbackUpdaterClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fn(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<function_3<TNode<Name>>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_destroy_c_clone_elements_of_fixed_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CloneElementsOfFixedArrayClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_array_prototype_push_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateArrayPrototypePushImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_generator_return_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateAsyncGeneratorReturnImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_method_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(Ptr::new(
            p0,
        ))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_async_from_sync_iterator_method_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_call_receiver_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_call_receiver_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_fast_js_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_find_key_index_for_key_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FindKeyIndexForKeyClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_add_constructor_entries_from_set_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AddConstructorEntriesFromSetClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_set_or_copy_data_properties_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_set_or_copy_data_properties_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_object_assign_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateObjectAssignImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_initialize_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_initialize_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_regexp_match_global_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RegExpMatchGlobalClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_replace_matches_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReplaceMatchesClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_construct_new_result_from_match_info_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ConstructNewResultFromMatchInfoClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_from_char_code_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_from_char_code_impl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_replace_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateStringPrototypeReplaceImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_match_all_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateStringPrototypeMatchAllImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_string_prototype_split_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateStringPrototypeSplitImplClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_string_characters_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyStringCharactersClosure<String>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_string_characters_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyStringCharactersClosure<RawPtrT>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_alloc_and_copy_string_characters_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<AllocAndCopyStringCharactersClosure<RawPtrT>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_alloc_and_copy_string_characters_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AllocAndCopyStringCharactersClosure<String>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_clone_js_object_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FastCloneJSObjectClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_fast_clone_js_object_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<FastCloneJSObjectClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_to_number_inline_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToNumberInlineClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_to_length_inline_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToLengthInlineClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_to_length_inline_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerToLengthInlineClosure_2>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_lookup_linear_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<LookupLinearClosure<DescriptorArray>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_lookup_linear_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<LookupLinearClosure<TransitionArray>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_check_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<CheckClosure>().is_null() {
            __s.cast::<CheckClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_check_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_check_closure(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_has_property_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerHasPropertyClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_build_append_js_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BuildAppendJSArrayClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_extract_to_fixed_array_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExtractToFixedArrayClosure<Smi>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_extract_to_fixed_array_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExtractToFixedArrayClosure<IntPtrT>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_fill_fixed_array_with_value_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_fill_fixed_array_with_value_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_range_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyRangeClosureSmi>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_copy_range_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CopyRangeClosureObject>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_handle_store_ic_proto_handler_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<HandleStoreICProtoHandlerClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_clone_object_ic_slow_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<GenerateCloneObjectICSlowClosure>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_exit_point_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ExitPointClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_make_vector_slot_feedback_updater_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<MakeVectorSlotFeedbackUpdaterClosure>().is_null() {
            __s.cast::<MakeVectorSlotFeedbackUpdaterClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_make_vector_slot_feedback_updater_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_make_vector_slot_feedback_updater_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_fn(__s: Ptr<rt::c_void>) {
        if !__s.cast::<function_3<TNode<Name>>>().is_null() {
            __s.cast::<function_3<TNode<Name>>>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_fn(p0: *mut rt::c_void) { Self::__large_destroy_fn(Ptr::new(p0)) }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> {
    pub unsafe fn __empty_func_plain_91(p0: *const __policy_storage) -> TNode<Context> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_lazy_load_ic_parameters_closure(p0: *const __policy_storage) -> TNode<Context> {
        Self::__call_func_3::<AccessorAssemblerLazyLoadICParametersClosure_2>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_108() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_91),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure(
        &self,
        __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_lazy_load_ic_parameters_closure);
        self.m().__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AccessorAssemblerLazyLoadICParametersClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure_2>())
                    .cast::<AccessorAssemblerLazyLoadICParametersClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_118(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_174(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> {
    pub unsafe fn __empty_func_plain_94(p0: *const __policy_storage) -> TNode<TaggedIndex> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_lazy_load_ic_parameters_closure_3(
        p0: *const __policy_storage,
    ) -> TNode<TaggedIndex> {
        Self::__call_func_3::<AccessorAssemblerLazyLoadICParametersClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_111() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_94),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure_3(
        &self,
        __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_lazy_load_ic_parameters_closure_3);
        self.m().__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AccessorAssemblerLazyLoadICParametersClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure>())
                    .cast::<AccessorAssemblerLazyLoadICParametersClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_124(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_196(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)> {
    pub unsafe fn __empty_func_plain_code(p0: *const __policy_storage, p1: *mut TNode<Code>) {
        Self::__empty_func_4::<Ptr<TNode<Code>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_handle_store_ic_proto_handler_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Code>,
    ) {
        Self::__call_func_with_arg_2::<HandleStoreICProtoHandlerClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn new_129() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_code),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_ic_proto_handler_closure(
        &self,
        __f: Ptr<HandleStoreICProtoHandlerClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_handle_store_ic_proto_handler_closure);
        self.m().__policy = __policy::__create::<HandleStoreICProtoHandlerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<HandleStoreICProtoHandlerClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<HandleStoreICProtoHandlerClosure>())
                    .cast::<HandleStoreICProtoHandlerClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_262(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_111 {
    pub unsafe fn __empty_func_plain_native_context(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
        p2: *mut TNode<JSPromise>,
        p3: *mut TNode<JSReceiver>,
        p4: *mut CodeAssemblerLabel,
    ) {
        Self::__empty_func_7::<Ptr<TNode<NativeContext>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            Ptr::new(p4),
        )
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_return_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
        p2: *mut TNode<JSPromise>,
        p3: *mut TNode<JSReceiver>,
        p4: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_native_context::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            Ptr::new(p4),
        )
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
        p2: *mut TNode<JSPromise>,
        p3: *mut TNode<JSReceiver>,
        p4: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_native_context::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            Ptr::new(p4),
        )
    }

    #[inline]
    pub unsafe fn new_130() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_native_context),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_return_impl_closure(
        &self,
        __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_return_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>())
                    .cast::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_throw_impl_closure(
        &self,
        __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_throw_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>())
                    .cast::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_268(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> {
    pub unsafe fn __empty_func_plain_object(p0: *const __policy_storage, p1: *mut TNode<Object>) {
        Self::__empty_func_4::<Ptr<TNode<Object>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_replace_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_with_arg_2::<GenerateStringPrototypeReplaceImplClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_match_all_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_with_arg_2::<GenerateStringPrototypeMatchAllImplClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_prototype_split_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_with_arg_2::<GenerateStringPrototypeSplitImplClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_exit_point_closure(p0: *const __policy_storage, p1: *mut TNode<Object>) {
        Self::__call_func_with_arg_2::<ExitPointClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn new_131() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_replace_impl_closure(
        &self,
        __f: Ptr<GenerateStringPrototypeReplaceImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_prototype_replace_impl_closure);
        self.m().__policy = __policy::__create::<GenerateStringPrototypeReplaceImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateStringPrototypeReplaceImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringPrototypeReplaceImplClosure>())
                    .cast::<GenerateStringPrototypeReplaceImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_match_all_impl_closure(
        &self,
        __f: Ptr<GenerateStringPrototypeMatchAllImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_prototype_match_all_impl_closure);
        self.m().__policy = __policy::__create::<GenerateStringPrototypeMatchAllImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateStringPrototypeMatchAllImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringPrototypeMatchAllImplClosure>())
                    .cast::<GenerateStringPrototypeMatchAllImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_prototype_split_impl_closure(
        &self,
        __f: Ptr<GenerateStringPrototypeSplitImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_prototype_split_impl_closure);
        self.m().__policy = __policy::__create::<GenerateStringPrototypeSplitImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateStringPrototypeSplitImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringPrototypeSplitImplClosure>())
                    .cast::<GenerateStringPrototypeSplitImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_exit_point_closure(&self, __f: Ptr<ExitPointClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_exit_point_closure);
        self.m().__policy = __policy::__create::<ExitPointClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ExitPointClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ExitPointClosure>()).cast::<ExitPointClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_157(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>)> {
    pub unsafe fn __empty_func_plain_raw_ptr_t(p0: *const __policy_storage, p1: *mut TNode<RawPtrT>) {
        Self::__empty_func_4::<Ptr<TNode<RawPtrT>>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_132() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_raw_ptr_t),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_274(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_10 {
    pub unsafe fn __call_func_plain_generate_async_generator_return_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<NativeContext>,
    ) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
        Self::__call_func_with_arg_4::<GenerateAsyncGeneratorReturnImplClosure, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_generator_return_impl_closure(
        &self,
        __f: Ptr<GenerateAsyncGeneratorReturnImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_generator_return_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAsyncGeneratorReturnImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateAsyncGeneratorReturnImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncGeneratorReturnImplClosure>())
                    .cast::<GenerateAsyncGeneratorReturnImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_45(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> {
    pub unsafe fn __call_func_plain_select_constant_closure(p0: *const __policy_storage) -> TNode<Boolean> {
        Self::__call_func_3::<SelectConstantClosure<Boolean>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_2(p0: *const __policy_storage) -> TNode<Boolean> {
        Self::__call_func_3::<SelectConstantClosure_2<Boolean>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure(&self, __f: Ptr<SelectConstantClosure<Boolean>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure);
        self.m().__policy = __policy::__create::<SelectConstantClosure<Boolean>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<Boolean>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Boolean>>()).cast::<SelectConstantClosure<Boolean>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_2(&self, __f: Ptr<SelectConstantClosure_2<Boolean>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_2);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<Boolean>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<Boolean>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Boolean>>())
                    .cast::<SelectConstantClosure_2<Boolean>>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<FixedArray>> {
    pub unsafe fn __call_func_plain_copy_to_fixed_array_with_holes_closure(
        p0: *const __policy_storage,
    ) -> TNode<FixedArray> {
        Self::__call_func::<CopyToFixedArrayWithHolesClosure, ReadOnly<FixedArray>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_copy_to_fixed_array_with_holes_closure(
        &self,
        __f: Ptr<CopyToFixedArrayWithHolesClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_copy_to_fixed_array_with_holes_closure);
        self.m().__policy = __policy::__create::<CopyToFixedArrayWithHolesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CopyToFixedArrayWithHolesClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CopyToFixedArrayWithHolesClosure>())
                    .cast::<CopyToFixedArrayWithHolesClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_176(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_86 {
    pub unsafe fn __call_func_plain_increment_or_decrement_closure_float64_t_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_arg_3::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
            _,
            _,
            _,
            { ADD_VALUE_INCREMENT },
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_arg_3::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
            _,
            _,
            _,
            { ADD_VALUE_DECREMENT },
        >(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_float64_t_2);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_2(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_float64_t);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_178(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_87 {
    pub unsafe fn __call_func_plain_generate_subtract_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_2_args::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2, _, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_generate_multiply_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_2_args::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2, _, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_generate_divide_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_2_args::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2, _, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_generate_modulus_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_2_args::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2, _, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_generate_exponentiate_with_feedback_closure_float64_t(
        p0: *const __policy_storage,
        p1: *mut TNode<Float64T>,
        p2: *mut TNode<Float64T>,
    ) -> TNode<Float64T> {
        Self::__call_func_with_2_args::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2, _, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_with_feedback_closure(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_subtract_with_feedback_closure_float64_t);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>())
                    .cast::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_with_feedback_closure(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_multiply_with_feedback_closure_float64_t);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>())
                    .cast::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_with_feedback_closure(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_divide_with_feedback_closure_float64_t);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>())
                    .cast::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_with_feedback_closure(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_modulus_with_feedback_closure_float64_t);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>())
                    .cast::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_with_feedback_closure(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_exponentiate_with_feedback_closure_float64_t);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>())
                    .cast::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_179(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> {
    pub unsafe fn __call_func_plain_run_promise_hook_closure(p0: *const __policy_storage) -> TNode<HeapObject> {
        Self::__call_func_6::<RunPromiseHookClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure, FeedbackVector>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure, FeedbackVector>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure, FeedbackVector>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure, FeedbackVector>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __call_func_load_fast_properties_closure(__buf: Ptr<__policy_storage>) -> TNode<HeapObject> {
        let func = __buf.__small.p().cast::<CodeStubAssemblerLoadFastPropertiesClosure>();
        __invoke_r_load_fast_properties_closure(func)
    }

    pub unsafe fn __call_func_plain_load_fast_properties_closure(p0: *const __policy_storage) -> TNode<HeapObject> {
        Self::__call_func_load_fast_properties_closure(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_load_fast_properties_closure_2(p0: *const __policy_storage) -> TNode<HeapObject> {
        Self::__call_func_6::<CodeStubAssemblerLoadFastPropertiesClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_is_prototype_typed_array_prototype_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2, JSPrototype>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __call_func_is_prototype_typed_array_prototype_closure(
        __buf: Ptr<__policy_storage>,
    ) -> TNode<HeapObject> {
        let func = __buf.__small.p().cast::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>();
        __invoke_r_is_prototype_typed_array_prototype_closure(func)
    }

    pub unsafe fn __call_func_plain_is_prototype_typed_array_prototype_closure_2(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func_is_prototype_typed_array_prototype_closure(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_handle_store_field_and_return_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<HandleStoreFieldAndReturnClosure, JSObject>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_store_ic_frequent_handler_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<StoreICFrequentHandlerClosure, JSObject>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_load_ic_field_closure(p0: *const __policy_storage) -> TNode<HeapObject> {
        Self::__call_func_6::<LoadICFieldClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_handle_load_field_closure(p0: *const __policy_storage) -> TNode<HeapObject> {
        Self::__call_func::<HandleLoadFieldClosure, JSObject>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_binary_op_with_feedback_without_dispatch_closure(
        p0: *const __policy_storage,
    ) -> TNode<HeapObject> {
        Self::__call_func::<BinaryOpWithFeedbackWithoutDispatchClosure, Union<FeedbackVector, Undefined>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_run_promise_hook_closure(&self, __f: Ptr<RunPromiseHookClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_promise_hook_closure);
        self.m().__policy = __policy::__create::<RunPromiseHookClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RunPromiseHookClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunPromiseHookClosure>()).cast::<RunPromiseHookClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure(
        &self,
        __f: Ptr<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>())
                    .cast::<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure(
        &self,
        __f: Ptr<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>())
                    .cast::<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure(
        &self,
        __f: Ptr<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>())
                    .cast::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure(
        &self,
        __f: Ptr<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>())
                    .cast::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure(
        &self,
        __f: Ptr<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>())
                    .cast::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure(
        &self,
        __f: Ptr<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>())
                    .cast::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_fast_properties_closure(
        &self,
        __f: Ptr<CodeStubAssemblerLoadFastPropertiesClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_fast_properties_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerLoadFastPropertiesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerLoadFastPropertiesClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadFastPropertiesClosure>())
                    .cast::<CodeStubAssemblerLoadFastPropertiesClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_fast_properties_closure_2(
        &self,
        __f: Ptr<CodeStubAssemblerLoadFastPropertiesClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_fast_properties_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerLoadFastPropertiesClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerLoadFastPropertiesClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadFastPropertiesClosure_2>())
                    .cast::<CodeStubAssemblerLoadFastPropertiesClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_prototype_typed_array_prototype_closure(
        &self,
        __f: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_is_prototype_typed_array_prototype_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>())
                    .cast::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_prototype_typed_array_prototype_closure_2(
        &self,
        __f: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_is_prototype_typed_array_prototype_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>())
                    .cast::<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_store_field_and_return_closure(
        &self,
        __f: Ptr<HandleStoreFieldAndReturnClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_handle_store_field_and_return_closure);
        self.m().__policy = __policy::__create::<HandleStoreFieldAndReturnClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<HandleStoreFieldAndReturnClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<HandleStoreFieldAndReturnClosure>())
                    .cast::<HandleStoreFieldAndReturnClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_store_ic_frequent_handler_closure(&self, __f: Ptr<StoreICFrequentHandlerClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_store_ic_frequent_handler_closure);
        self.m().__policy = __policy::__create::<StoreICFrequentHandlerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<StoreICFrequentHandlerClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<StoreICFrequentHandlerClosure>()).cast::<StoreICFrequentHandlerClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_ic_field_closure(&self, __f: Ptr<LoadICFieldClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_ic_field_closure);
        self.m().__policy = __policy::__create::<LoadICFieldClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LoadICFieldClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<LoadICFieldClosure>()).cast::<LoadICFieldClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_load_field_closure(&self, __f: Ptr<HandleLoadFieldClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_handle_load_field_closure);
        self.m().__policy = __policy::__create::<HandleLoadFieldClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<HandleLoadFieldClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<HandleLoadFieldClosure>()).cast::<HandleLoadFieldClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_binary_op_with_feedback_without_dispatch_closure(
        &self,
        __f: Ptr<BinaryOpWithFeedbackWithoutDispatchClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_binary_op_with_feedback_without_dispatch_closure);
        self.m().__policy = __policy::__create::<BinaryOpWithFeedbackWithoutDispatchClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpWithFeedbackWithoutDispatchClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpWithFeedbackWithoutDispatchClosure>())
                    .cast::<BinaryOpWithFeedbackWithoutDispatchClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_119(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_180(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_88 {
    #[inline]
    pub unsafe fn __call_func_negate_closure(
        __buf: Ptr<__policy_storage>,
        __args: TNode<Context>,
        __args_2: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let func = __buf.__small.p().cast::<NegateClosure>();
        __invoke_r_negate_closure(func, __args, __args_2)
    }

    pub unsafe fn __call_func_plain_negate_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_negate_closure(Ptr::new(p0), *p1, *p2)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_context(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_with_2_args::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
            _,
            _,
            TNode<HeapObject>,
            { ADD_VALUE_DECREMENT },
        >(Ptr::new(p0), *p1, *p2)
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_context_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Context>,
        p2: *mut TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        Self::__call_func_with_2_args::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
            _,
            _,
            TNode<HeapObject>,
            { ADD_VALUE_INCREMENT },
        >(Ptr::new(p0), *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_negate_closure(&self, __f: Ptr<NegateClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_negate_closure);
        self.m().__policy = __policy::__create::<NegateClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<NegateClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<NegateClosure>()).cast::<NegateClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_3(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_context_2);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_4(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_context);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_181(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>> {
    pub unsafe fn __call_func_plain_select_constant_closure_3(p0: *const __policy_storage) -> TNode<Int32T> {
        Self::__call_func_3::<SelectConstantClosure<Int32T>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_4(p0: *const __policy_storage) -> TNode<Int32T> {
        Self::__call_func_3::<SelectConstantClosure_2<Int32T>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_3(&self, __f: Ptr<SelectConstantClosure<Int32T>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_3);
        self.m().__policy = __policy::__create::<SelectConstantClosure<Int32T>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<Int32T>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Int32T>>()).cast::<SelectConstantClosure<Int32T>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_4(&self, __f: Ptr<SelectConstantClosure_2<Int32T>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_4);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<Int32T>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<Int32T>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Int32T>>())
                    .cast::<SelectConstantClosure_2<Int32T>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_182(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>> {
    pub unsafe fn __call_func_plain_select_constant_closure_5(p0: *const __policy_storage) -> TNode<IntPtrT> {
        Self::__call_func_3::<SelectConstantClosure<IntPtrT>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_6(p0: *const __policy_storage) -> TNode<IntPtrT> {
        Self::__call_func_3::<SelectConstantClosure_2<IntPtrT>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_5(&self, __f: Ptr<SelectConstantClosure<IntPtrT>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_5);
        self.m().__policy = __policy::__create::<SelectConstantClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<IntPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<IntPtrT>>()).cast::<SelectConstantClosure<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_6(&self, __f: Ptr<SelectConstantClosure_2<IntPtrT>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_6);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<IntPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<IntPtrT>>())
                    .cast::<SelectConstantClosure_2<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_183(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> {
    pub unsafe fn __call_func_plain_generate_impl_closure(p0: *const __policy_storage) -> TNode<Name> {
        Self::__call_func_6::<GenerateImplClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_generate_impl_closure(&self, __f: Ptr<GenerateImplClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_impl_closure);
        self.m().__policy = __policy::__create::<GenerateImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<GenerateImplClosure>()).cast::<GenerateImplClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_120(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_98(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_186(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> {
    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_method_closure(
        p0: *const __policy_storage,
    ) -> TNode<Object> {
        Self::__call_func_8::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_method_closure_2(
        p0: *const __policy_storage,
    ) -> TNode<Object> {
        Self::__call_func_9::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2, _>(Ptr::new(
            p0,
        ))
    }

    pub unsafe fn __call_func_plain_load_and_normalize_fixed_array_element_closure(
        p0: *const __policy_storage,
    ) -> TNode<Object> {
        Self::__call_func_8::<LoadAndNormalizeFixedArrayElementClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_regexp_initialize_closure(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_10::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_regexp_initialize_closure_2(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_9::<RegExpBuiltinsAssemblerRegExpInitializeClosure, _>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_regexp_initialize_closure_3(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_10::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_regexp_initialize_closure_4(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_9::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2, _>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_allocate_cons_string_closure(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_allocate_cons_string_closure::<AllocateConsStringClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_allocate_cons_string_closure_2(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_allocate_cons_string_closure::<AllocateConsStringClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_load_map_back_pointer_closure(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func::<CodeStubAssemblerLoadMapBackPointerClosure, HeapObject>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_load_map_back_pointer_closure_2(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_8::<CodeStubAssemblerLoadMapBackPointerClosure_2>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __call_func_get_function_context_slot_initial_value_closure(
        __buf: Ptr<__policy_storage>,
    ) -> TNode<Object> {
        let func = __buf.__small.p().cast::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>();
        __invoke_r_get_function_context_slot_initial_value_closure(func)
    }

    pub unsafe fn __call_func_plain_get_function_context_slot_initial_value_closure(
        p0: *const __policy_storage,
    ) -> TNode<Object> {
        Self::__call_func_get_function_context_slot_initial_value_closure(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_get_function_context_slot_initial_value_closure_2(
        p0: *const __policy_storage,
    ) -> TNode<Object> {
        Self::__call_func_8::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_7(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_3::<SelectConstantClosure<Object>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_8(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_3::<SelectConstantClosure_2<Object>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_lazy_load_ic_parameters_closure_2(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_3::<AccessorAssemblerLazyLoadICParametersClosure_3>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_fn_function(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func_9::<function_3<TNode<Name>>, _>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure(
        &self,
        __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_method_closure);
        self.m().__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>(),
                )
                .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure_2(
        &self,
        __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_method_closure_2);
        self.m().__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(),
                )
                .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_and_normalize_fixed_array_element_closure(
        &self,
        __f: Ptr<LoadAndNormalizeFixedArrayElementClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_and_normalize_fixed_array_element_closure);
        self.m().__policy = __policy::__create::<LoadAndNormalizeFixedArrayElementClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<LoadAndNormalizeFixedArrayElementClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LoadAndNormalizeFixedArrayElementClosure>())
                    .cast::<LoadAndNormalizeFixedArrayElementClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure(
        &self,
        __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_regexp_initialize_closure);
        self.m().__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>())
                    .cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_2(
        &self,
        __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_regexp_initialize_closure_2);
        self.m().__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure>())
                    .cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_3(
        &self,
        __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_regexp_initialize_closure_3);
        self.m().__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>())
                    .cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_regexp_initialize_closure_4(
        &self,
        __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_regexp_initialize_closure_4);
        self.m().__policy = __policy::__create::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>())
                    .cast::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_cons_string_closure_2(&self, __f: Ptr<AllocateConsStringClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_allocate_cons_string_closure);
        self.m().__policy = __policy::__create::<AllocateConsStringClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AllocateConsStringClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AllocateConsStringClosure>()).cast::<AllocateConsStringClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_allocate_cons_string_closure(&self, __f: Ptr<AllocateConsStringClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_allocate_cons_string_closure_2);
        self.m().__policy = __policy::__create::<AllocateConsStringClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AllocateConsStringClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AllocateConsStringClosure_2>()).cast::<AllocateConsStringClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_map_back_pointer_closure(
        &self,
        __f: Ptr<CodeStubAssemblerLoadMapBackPointerClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_map_back_pointer_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerLoadMapBackPointerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerLoadMapBackPointerClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadMapBackPointerClosure>())
                    .cast::<CodeStubAssemblerLoadMapBackPointerClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_load_map_back_pointer_closure_2(
        &self,
        __f: Ptr<CodeStubAssemblerLoadMapBackPointerClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_load_map_back_pointer_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerLoadMapBackPointerClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerLoadMapBackPointerClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerLoadMapBackPointerClosure_2>())
                    .cast::<CodeStubAssemblerLoadMapBackPointerClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure(
        &self,
        __f: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_function_context_slot_initial_value_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>())
                    .cast::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_function_context_slot_initial_value_closure_2(
        &self,
        __f: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_function_context_slot_initial_value_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>())
                    .cast::<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_7(&self, __f: Ptr<SelectConstantClosure<Object>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_7);
        self.m().__policy = __policy::__create::<SelectConstantClosure<Object>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<Object>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Object>>()).cast::<SelectConstantClosure<Object>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_8(&self, __f: Ptr<SelectConstantClosure_2<Object>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_8);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<Object>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<Object>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Object>>())
                    .cast::<SelectConstantClosure_2<Object>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_lazy_load_ic_parameters_closure_2(
        &self,
        __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_lazy_load_ic_parameters_closure_2);
        self.m().__policy = __policy::__create::<AccessorAssemblerLazyLoadICParametersClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AccessorAssemblerLazyLoadICParametersClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AccessorAssemblerLazyLoadICParametersClosure_3>())
                    .cast::<AccessorAssemblerLazyLoadICParametersClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_function(&self, __f: Ptr<function_3<TNode<Name>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_function);
        self.m().__policy = __policy::__create::<function_3<TNode<Name>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<function_3<TNode<Name>>>(), function_3::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<function_3<TNode<Name>>>()).cast::<function_3<TNode<Name>>>(),
                function_3::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_move_99(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }
}

impl __policy_func_90 {
    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_prototype_next_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSReceiver>,
    ) -> TNode<Object> {
        Self::__call_func_with_arg_3::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure, _, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    #[inline]
    pub unsafe fn __call_func_generate_async_from_sync_iterator_method_closure(
        __buf: Ptr<__policy_storage>,
        __args: TNode<JSReceiver>,
    ) -> TNode<Object> {
        let func =
            (*__buf.__large()).cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>();
        __invoke_r_move(func, __args)
    }

    pub unsafe fn __call_func_plain_generate_async_from_sync_iterator_method_closure_js_receiver(
        p0: *const __policy_storage,
        p1: *mut TNode<JSReceiver>,
    ) -> TNode<Object> {
        Self::__call_func_generate_async_from_sync_iterator_method_closure(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_prototype_next_impl_closure(
        &self,
        __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_prototype_next_impl_closure);
        self.m().__policy = __policy::__create::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>())
                    .cast::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_async_from_sync_iterator_method_closure_3(
        &self,
        __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_async_from_sync_iterator_method_closure_js_receiver);
        self.m().__policy =
            __policy::__create::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>())
                    .cast::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_189(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_91 {
    pub unsafe fn __call_func_plain_generate_subtract_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_with_3_args::<
            BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
            _,
            _,
            Ptr<TypedCodeAssemblerVariable<Smi>>,
        >(Ptr::new(p0), *p1, *p2, Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_generate_multiply_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_with_3_args::<
            BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
            _,
            _,
            Ptr<TypedCodeAssemblerVariable<Smi>>,
        >(Ptr::new(p0), *p1, *p2, Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_generate_divide_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_with_3_args::<
            BinaryOpAssemblerGenerateDivideWithFeedbackClosure,
            _,
            _,
            Ptr<TypedCodeAssemblerVariable<Smi>>,
        >(Ptr::new(p0), *p1, *p2, Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_generate_modulus_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_with_3_args::<
            BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
            _,
            _,
            Ptr<TypedCodeAssemblerVariable<Smi>>,
        >(Ptr::new(p0), *p1, *p2, Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_generate_exponentiate_with_feedback_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TNode<Smi>,
        p3: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        Self::__call_func_with_3_args::<
            BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
            _,
            _,
            Ptr<TypedCodeAssemblerVariable<Smi>>,
        >(Ptr::new(p0), *p1, *p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn construct_from_generate_subtract_with_feedback_closure_2(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_subtract_with_feedback_closure_smi);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>())
                    .cast::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_multiply_with_feedback_closure_2(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_multiply_with_feedback_closure_smi);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>())
                    .cast::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_divide_with_feedback_closure_2(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_divide_with_feedback_closure_smi);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>())
                    .cast::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_modulus_with_feedback_closure_2(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_modulus_with_feedback_closure_smi);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>())
                    .cast::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exponentiate_with_feedback_closure_2(
        &self,
        __f: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_exponentiate_with_feedback_closure_smi);
        self.m().__policy = __policy::__create::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>())
                    .cast::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_190(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> {
    pub unsafe fn __call_func_plain_select_constant_closure_9(p0: *const __policy_storage) -> TNode<Smi> {
        Self::__call_func_3::<SelectConstantClosure<Smi>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_10(p0: *const __policy_storage) -> TNode<Smi> {
        Self::__call_func_3::<SelectConstantClosure_2<Smi>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_9(&self, __f: Ptr<SelectConstantClosure<Smi>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_9);
        self.m().__policy = __policy::__create::<SelectConstantClosure<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Smi>>()).cast::<SelectConstantClosure<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_10(&self, __f: Ptr<SelectConstantClosure_2<Smi>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_10);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Smi>>()).cast::<SelectConstantClosure_2<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_122(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_100(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_194(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> {
    pub unsafe fn __call_func_plain_generate_object_to_string_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<String> {
        Self::__call_func_10::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_object_to_string_impl_closure_2(
        p0: *const __policy_storage,
    ) -> TNode<String> {
        Self::__call_func_10::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_object_to_string_impl_closure_3(
        p0: *const __policy_storage,
    ) -> TNode<String> {
        Self::__call_func_10::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure(
        &self,
        __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_object_to_string_impl_closure);
        self.m().__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>())
                    .cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure_2(
        &self,
        __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_object_to_string_impl_closure_2);
        self.m().__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>())
                    .cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_to_string_impl_closure_3(
        &self,
        __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_object_to_string_impl_closure_3);
        self.m().__policy = __policy::__create::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>())
                    .cast::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>> {
    pub unsafe fn __call_func_plain_select_constant_closure_11(p0: *const __policy_storage) -> TNode<Uint32T> {
        Self::__call_func_3::<SelectConstantClosure<Uint32T>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_12(p0: *const __policy_storage) -> TNode<Uint32T> {
        Self::__call_func_3::<SelectConstantClosure_2<Uint32T>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_11(&self, __f: Ptr<SelectConstantClosure<Uint32T>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_11);
        self.m().__policy = __policy::__create::<SelectConstantClosure<Uint32T>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<Uint32T>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<Uint32T>>()).cast::<SelectConstantClosure<Uint32T>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_12(&self, __f: Ptr<SelectConstantClosure_2<Uint32T>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_12);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<Uint32T>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<Uint32T>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<Uint32T>>())
                    .cast::<SelectConstantClosure_2<Uint32T>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_198(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> {
    pub unsafe fn __call_func_plain_select_constant_closure_13(p0: *const __policy_storage) -> TNode<UintPtrT> {
        Self::__call_func_3::<SelectConstantClosure<UintPtrT>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_select_constant_closure_14(p0: *const __policy_storage) -> TNode<UintPtrT> {
        Self::__call_func_3::<SelectConstantClosure_2<UintPtrT>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_13(&self, __f: Ptr<SelectConstantClosure<UintPtrT>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_13);
        self.m().__policy = __policy::__create::<SelectConstantClosure<UintPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure<UintPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure<UintPtrT>>())
                    .cast::<SelectConstantClosure<UintPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_select_constant_closure_14(&self, __f: Ptr<SelectConstantClosure_2<UintPtrT>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_select_constant_closure_14);
        self.m().__policy = __policy::__create::<SelectConstantClosure_2<UintPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SelectConstantClosure_2<UintPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SelectConstantClosure_2<UintPtrT>>())
                    .cast::<SelectConstantClosure_2<UintPtrT>>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> {
    pub unsafe fn __call_func_plain_call_receiver_closure_2(p0: *const __policy_storage) -> TNode<JSAny> {
        Self::__call_func_4::<CallReceiverClosure<CallTrampolineBaselineDescriptor>, (), ()>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_call_receiver_closure(p0: *const __policy_storage) -> TNode<JSAny> {
        Self::__call_func_4::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>, (), ()>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_get_result_value_for_hole_closure(p0: *const __policy_storage) -> TNode<JSAny> {
        Self::__call_func_8::<GetResultValueForHoleClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_call_iterator_next_closure(p0: *const __policy_storage) -> TNode<JSAny> {
        Self::__call_func_6::<CallIteratorNextClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_for_of_next_helper_closure(p0: *const __policy_storage) -> TNode<JSAny> {
        Self::__call_func_6::<ForOfNextHelperClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_call_js_with_spread_and_dispatch_closure(
        p0: *const __policy_storage,
    ) -> TNode<JSAny> {
        Self::__call_func_6::<CallJSWithSpreadAndDispatchClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_call_receiver_closure_2(
        &self,
        __f: Ptr<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_receiver_closure);
        self.m().__policy = __policy::__create::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>())
                    .cast::<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_receiver_closure(
        &self,
        __f: Ptr<CallReceiverClosure<CallTrampolineBaselineDescriptor>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_receiver_closure_2);
        self.m().__policy = __policy::__create::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>())
                    .cast::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_result_value_for_hole_closure(&self, __f: Ptr<GetResultValueForHoleClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_result_value_for_hole_closure);
        self.m().__policy = __policy::__create::<GetResultValueForHoleClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetResultValueForHoleClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetResultValueForHoleClosure>()).cast::<GetResultValueForHoleClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_iterator_next_closure(&self, __f: Ptr<CallIteratorNextClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_iterator_next_closure);
        self.m().__policy = __policy::__create::<CallIteratorNextClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallIteratorNextClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallIteratorNextClosure>()).cast::<CallIteratorNextClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_of_next_helper_closure(&self, __f: Ptr<ForOfNextHelperClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_for_of_next_helper_closure);
        self.m().__policy = __policy::__create::<ForOfNextHelperClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ForOfNextHelperClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ForOfNextHelperClosure>()).cast::<ForOfNextHelperClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_js_with_spread_and_dispatch_closure(
        &self,
        __f: Ptr<CallJSWithSpreadAndDispatchClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_js_with_spread_and_dispatch_closure);
        self.m().__policy = __policy::__create::<CallJSWithSpreadAndDispatchClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallJSWithSpreadAndDispatchClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallJSWithSpreadAndDispatchClosure>())
                    .cast::<CallJSWithSpreadAndDispatchClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_126(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_101(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_200(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_95 {
    pub unsafe fn __call_func_plain_member_object(
        p0: *const __policy_storage,
        p1: *mut ArrayBuiltinsAssembler,
        p2: *mut TNode<Object>,
        p3: *mut TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        Self::__call_func_with_3_args::<rt::MemberFn, Ptr<ArrayBuiltinsAssembler>, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
            *p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_member(&self, __f: Ptr<rt::MemberFn>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_member(*__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_member_object);
        self.m().__policy = __policy::__create::<rt::MemberFn>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<rt::MemberFn>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<rt::MemberFn>()).cast::<rt::MemberFn>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_201(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> {
    pub unsafe fn __call_func_plain_to_number_inline_closure(p0: *const __policy_storage) -> TNode<Number> {
        Self::__call_func_6::<CodeStubAssemblerToNumberInlineClosure_2>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_to_number_inline_closure_2(p0: *const __policy_storage) -> TNode<Number> {
        Self::__call_func_13::<CodeStubAssemblerToNumberInlineClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_to_length_inline_closure(p0: *const __policy_storage) -> TNode<Number> {
        Self::__call_func_9::<CodeStubAssemblerToLengthInlineClosure, _>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_to_length_inline_closure_2(p0: *const __policy_storage) -> TNode<Number> {
        Self::__call_func_13::<CodeStubAssemblerToLengthInlineClosure_2>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_to_number_inline_closure(&self, __f: Ptr<CodeStubAssemblerToNumberInlineClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_to_number_inline_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerToNumberInlineClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerToNumberInlineClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToNumberInlineClosure_2>())
                    .cast::<CodeStubAssemblerToNumberInlineClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_number_inline_closure_2(&self, __f: Ptr<CodeStubAssemblerToNumberInlineClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_to_number_inline_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerToNumberInlineClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerToNumberInlineClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToNumberInlineClosure>())
                    .cast::<CodeStubAssemblerToNumberInlineClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_length_inline_closure(&self, __f: Ptr<CodeStubAssemblerToLengthInlineClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_to_length_inline_closure);
        self.m().__policy = __policy::__create::<CodeStubAssemblerToLengthInlineClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerToLengthInlineClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToLengthInlineClosure>())
                    .cast::<CodeStubAssemblerToLengthInlineClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_length_inline_closure_2(&self, __f: Ptr<CodeStubAssemblerToLengthInlineClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_to_length_inline_closure_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerToLengthInlineClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerToLengthInlineClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerToLengthInlineClosure_2>())
                    .cast::<CodeStubAssemblerToLengthInlineClosure_2>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func_96 {
    pub unsafe fn __call_func_plain_increment_or_decrement_closure_smi(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TypedCodeAssemblerVariable<Smi>,
        p3: *mut CodeAssemblerLabel,
        p4: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        Self::__call_func_increment_or_decrement_closure::<{ Operation::Increment as u8 }, { ADD_VALUE_INCREMENT }>(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
            Ptr::new(p3),
            Ptr::new(p4),
        )
    }

    pub unsafe fn __call_func_plain_increment_or_decrement_closure_smi_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
        p2: *mut TypedCodeAssemblerVariable<Smi>,
        p3: *mut CodeAssemblerLabel,
        p4: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        Self::__call_func_increment_or_decrement_closure::<{ Operation::Decrement as u8 }, { ADD_VALUE_DECREMENT }>(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
            Ptr::new(p3),
            Ptr::new(p4),
        )
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_6(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_smi_2);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_increment_or_decrement_closure_5(
        &self,
        __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_increment_or_decrement_closure_smi);
        self.m().__policy =
            __policy::__create::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>,
                >())
                .cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_203(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_smi(
        &self,
        __args: Ptr<TNode<Smi>>,
        __args_2: Ptr<TypedCodeAssemblerVariable<Smi>>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<TypedCodeAssemblerVariable<Float64T>>,
    ) -> TNode<Number> {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3.raw(), __args_4.raw())
    }
}

impl __policy_func_98 {
    pub unsafe fn __call_func_plain_generate_construct_with_spread_baseline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructWithSpreadBaselineImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_construct_with_spread_with_feedback_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructWithSpreadWithFeedbackImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_construct_forward_all_args_baseline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructForwardAllArgsBaselineImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_construct_forward_all_args_with_feedback_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructForwardAllArgsWithFeedbackImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_construct_baseline_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructBaselineImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_generate_construct_with_feedback_impl_closure(
        p0: *const __policy_storage,
    ) -> TNode<Union<Undefined, FeedbackVector>> {
        Self::__call_func::<GenerateConstructWithFeedbackImplClosure, FeedbackVector>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_baseline_impl_closure(
        &self,
        __f: Ptr<GenerateConstructWithSpreadBaselineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_with_spread_baseline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructWithSpreadBaselineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructWithSpreadBaselineImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructWithSpreadBaselineImplClosure>())
                    .cast::<GenerateConstructWithSpreadBaselineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_spread_with_feedback_impl_closure(
        &self,
        __f: Ptr<GenerateConstructWithSpreadWithFeedbackImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_with_spread_with_feedback_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructWithSpreadWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructWithSpreadWithFeedbackImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructWithSpreadWithFeedbackImplClosure>())
                    .cast::<GenerateConstructWithSpreadWithFeedbackImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_baseline_impl_closure(
        &self,
        __f: Ptr<GenerateConstructForwardAllArgsBaselineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_forward_all_args_baseline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructForwardAllArgsBaselineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructForwardAllArgsBaselineImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructForwardAllArgsBaselineImplClosure>())
                    .cast::<GenerateConstructForwardAllArgsBaselineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_forward_all_args_with_feedback_impl_closure(
        &self,
        __f: Ptr<GenerateConstructForwardAllArgsWithFeedbackImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_forward_all_args_with_feedback_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructForwardAllArgsWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructForwardAllArgsWithFeedbackImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructForwardAllArgsWithFeedbackImplClosure>())
                    .cast::<GenerateConstructForwardAllArgsWithFeedbackImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_baseline_impl_closure(
        &self,
        __f: Ptr<GenerateConstructBaselineImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_baseline_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructBaselineImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructBaselineImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructBaselineImplClosure>())
                    .cast::<GenerateConstructBaselineImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_construct_with_feedback_impl_closure(
        &self,
        __f: Ptr<GenerateConstructWithFeedbackImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_construct_with_feedback_impl_closure);
        self.m().__policy = __policy::__create::<GenerateConstructWithFeedbackImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateConstructWithFeedbackImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateConstructWithFeedbackImplClosure>())
                    .cast::<GenerateConstructWithFeedbackImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_205(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    pub unsafe fn __call_func_plain_tagged_to_word32_or_bigint_impl_closure(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_3::<TaggedToWord32OrBigIntImplClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_tagged_to_word32_or_bigint_impl_closure(
        &self,
        __f: Ptr<TaggedToWord32OrBigIntImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_tagged_to_word32_or_bigint_impl_closure);
        self.m().__policy = __policy::__create::<TaggedToWord32OrBigIntImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TaggedToWord32OrBigIntImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TaggedToWord32OrBigIntImplClosure>())
                    .cast::<TaggedToWord32OrBigIntImplClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    pub unsafe fn __call_func_plain_extract_to_fixed_array_closure(p0: *const __policy_storage) {
        Self::__call_func_5::<ExtractToFixedArrayClosure<Smi>>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_extract_to_fixed_array_closure_2(p0: *const __policy_storage) {
        Self::__call_func_5::<ExtractToFixedArrayClosure<IntPtrT>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_extract_to_fixed_array_closure(&self, __f: Ptr<ExtractToFixedArrayClosure<Smi>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_extract_to_fixed_array_closure);
        self.m().__policy = __policy::__create::<ExtractToFixedArrayClosure<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ExtractToFixedArrayClosure<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ExtractToFixedArrayClosure<Smi>>())
                    .cast::<ExtractToFixedArrayClosure<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_extract_to_fixed_array_closure_2(
        &self,
        __f: Ptr<ExtractToFixedArrayClosure<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_extract_to_fixed_array_closure_2);
        self.m().__policy = __policy::__create::<ExtractToFixedArrayClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ExtractToFixedArrayClosure<IntPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ExtractToFixedArrayClosure<IntPtrT>>())
                    .cast::<ExtractToFixedArrayClosure<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const FlatSubject)> {
    pub unsafe fn __call_func_plain_regexp_match_global_closure(p0: *const __policy_storage, p1: *const FlatSubject) {
        Self::__call_func_with_arg_2::<RegExpMatchGlobalClosure, Ptr<FlatSubject>, _, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_replace_matches_closure(p0: *const __policy_storage, p1: *const FlatSubject) {
        Self::__call_func_with_arg_2::<ReplaceMatchesClosure, Ptr<FlatSubject>, _, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_construct_new_result_from_match_info_closure(
        p0: *const __policy_storage,
        p1: *const FlatSubject,
    ) {
        Self::__call_func_with_arg_2::<ConstructNewResultFromMatchInfoClosure, Ptr<FlatSubject>, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_regexp_match_global_closure(&self, __f: Ptr<RegExpMatchGlobalClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_regexp_match_global_closure);
        self.m().__policy = __policy::__create::<RegExpMatchGlobalClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RegExpMatchGlobalClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RegExpMatchGlobalClosure>()).cast::<RegExpMatchGlobalClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_replace_matches_closure(&self, __f: Ptr<ReplaceMatchesClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_replace_matches_closure);
        self.m().__policy = __policy::__create::<ReplaceMatchesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ReplaceMatchesClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ReplaceMatchesClosure>()).cast::<ReplaceMatchesClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_construct_new_result_from_match_info_closure(
        &self,
        __f: Ptr<ConstructNewResultFromMatchInfoClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_construct_new_result_from_match_info_closure);
        self.m().__policy = __policy::__create::<ConstructNewResultFromMatchInfoClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ConstructNewResultFromMatchInfoClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ConstructNewResultFromMatchInfoClosure>())
                    .cast::<ConstructNewResultFromMatchInfoClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_225(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ArrayBuiltinsAssembler)> {
    pub unsafe fn __call_func_plain_member(p0: *const __policy_storage, p1: *mut ArrayBuiltinsAssembler) {
        Self::__call_func_with_arg::<rt::MemberFn, Ptr<ArrayBuiltinsAssembler>, _>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_member_2(&self, __f: Ptr<rt::MemberFn>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_member(*__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_member);
        self.m().__policy = __policy::__create_member();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<rt::MemberFn>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<rt::MemberFn>()).cast::<rt::MemberFn>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_250(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> {
    pub unsafe fn __call_func_plain_setup_builtins_internal_closure(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_2<Code>,
    ) {
        Self::__call_func_with_2_args_2::<SetupBuiltinsInternalClosure, _, _>(Ptr::new(p0), p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_setup_builtins_internal_closure(&self, __f: Ptr<SetupBuiltinsInternalClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_setup_builtins_internal_closure);
        self.m().__policy = __policy::__create::<SetupBuiltinsInternalClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<SetupBuiltinsInternalClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SetupBuiltinsInternalClosure>()).cast::<SetupBuiltinsInternalClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, *mut TNode<IntPtrT>)> {
    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_machine_representation_2(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_3::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>, _, _, _>(
            Ptr::new(p0),
            MachineRepresentation::from_raw(p1),
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_machine_representation(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_3::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>, _, _, _>(
            Ptr::new(p0),
            MachineRepresentation::from_raw(p1),
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_2(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_machine_representation_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_machine_representation);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_261(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_machine_representation(&self, __args: MachineRepresentation, __args_2: Ptr<TNode<IntPtrT>>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8, __args_2.raw());
    }
}

impl __policy_func_107 {
    pub unsafe fn __call_func_plain_generate_weak_collection_set_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<EphemeronHashTable>,
        p2: *mut TNode<IntPtrT>,
        p3: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_3_args_2::<GenerateWeakCollectionSetImplClosure, _, _, _>(Ptr::new(p0), *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_generate_weak_map_prototype_get_or_insert_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<EphemeronHashTable>,
        p2: *mut TNode<IntPtrT>,
        p3: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_3_args_2::<GenerateWeakMapPrototypeGetOrInsertImplClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_collection_set_impl_closure(
        &self,
        __f: Ptr<GenerateWeakCollectionSetImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_weak_collection_set_impl_closure);
        self.m().__policy = __policy::__create::<GenerateWeakCollectionSetImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateWeakCollectionSetImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakCollectionSetImplClosure>())
                    .cast::<GenerateWeakCollectionSetImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_weak_map_prototype_get_or_insert_impl_closure(
        &self,
        __f: Ptr<GenerateWeakMapPrototypeGetOrInsertImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_weak_map_prototype_get_or_insert_impl_closure);
        self.m().__policy = __policy::__create::<GenerateWeakMapPrototypeGetOrInsertImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateWeakMapPrototypeGetOrInsertImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateWeakMapPrototypeGetOrInsertImplClosure>())
                    .cast::<GenerateWeakMapPrototypeGetOrInsertImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_263(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_108 {
    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object_2(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object_4(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object_3(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object_5(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_fill_fixed_array_with_value_closure_heap_object_6(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    pub unsafe fn __call_func_plain_move_elements_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<HeapObject>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<MoveElementsClosure, _, _>(Ptr::new(p0), *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_3(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_4(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object_2);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_5(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object_3);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_6(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object_4);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_7(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object_6);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fill_fixed_array_with_value_closure_8(
        &self,
        __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fill_fixed_array_with_value_closure_heap_object_5);
        self.m().__policy = __policy::__create::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>())
                    .cast::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_move_elements_closure(&self, __f: Ptr<MoveElementsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_move_elements_closure);
        self.m().__policy = __policy::__create::<MoveElementsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MoveElementsClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<MoveElementsClosure>()).cast::<MoveElementsClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_264(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> {
    pub unsafe fn __call_func_plain_clone_elements_of_fixed_array_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<CloneElementsOfFixedArrayClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_fast_js_array_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_fast_js_array_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_add_constructor_entries_from_set_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<AddConstructorEntriesFromSetClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_copy_string_characters_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<CopyStringCharactersClosure<String>, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_copy_string_characters_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<CopyStringCharactersClosure<RawPtrT>, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_alloc_and_copy_string_characters_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<AllocAndCopyStringCharactersClosure<String>, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_alloc_and_copy_string_characters_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<AllocAndCopyStringCharactersClosure<RawPtrT>, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_fast_clone_js_object_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_with_arg_2::<FastCloneJSObjectClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_fast_clone_js_object_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<FastCloneJSObjectClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_lookup_linear_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_with_arg_2::<LookupLinearClosure<DescriptorArray>, _, _, DescriptorArray>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_lookup_linear_closure_2(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_with_arg_2::<LookupLinearClosure<TransitionArray>, _, _, WeakFixedArray>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_build_fast_array_for_each_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg::<BuildFastArrayForEachClosure<IntPtrT>, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_build_fast_array_for_each_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg::<BuildFastArrayForEachClosure<Smi>, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_copy_range_closure_2(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_with_arg_2::<CopyRangeClosureSmi, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_copy_range_closure(p0: *const __policy_storage, p1: *mut TNode<IntPtrT>) {
        Self::__call_func_with_arg_2::<CopyRangeClosureObject, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_clone_elements_of_fixed_array_closure(
        &self,
        __f: Ptr<CloneElementsOfFixedArrayClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_clone_elements_of_fixed_array_closure);
        self.m().__policy = __policy::__create::<CloneElementsOfFixedArrayClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CloneElementsOfFixedArrayClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CloneElementsOfFixedArrayClosure>())
                    .cast::<CloneElementsOfFixedArrayClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_create_object_from_slow_boilerplate_helper_impl_closure(
        &self,
        __f: Ptr<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_generate_create_object_from_slow_boilerplate_helper_impl_closure);
        self.m().__policy = __policy::__create::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>())
                    .cast::<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_fast_js_array_closure(
        &self,
        __f: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_add_constructor_entries_from_fast_js_array_closure);
        self.m().__policy = __policy::__create::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>())
                    .cast::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_fast_js_array_closure_2(
        &self,
        __f: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_add_constructor_entries_from_fast_js_array_closure_2);
        self.m().__policy =
            __policy::__create::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>())
                    .cast::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_constructor_entries_from_set_closure(
        &self,
        __f: Ptr<AddConstructorEntriesFromSetClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_add_constructor_entries_from_set_closure);
        self.m().__policy = __policy::__create::<AddConstructorEntriesFromSetClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<AddConstructorEntriesFromSetClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AddConstructorEntriesFromSetClosure>())
                    .cast::<AddConstructorEntriesFromSetClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_string_characters_closure_2(
        &self,
        __f: Ptr<CopyStringCharactersClosure<RawPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_copy_string_characters_closure_2);
        self.m().__policy = __policy::__create::<CopyStringCharactersClosure<RawPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CopyStringCharactersClosure<RawPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CopyStringCharactersClosure<RawPtrT>>())
                    .cast::<CopyStringCharactersClosure<RawPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_string_characters_closure(&self, __f: Ptr<CopyStringCharactersClosure<String>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_copy_string_characters_closure);
        self.m().__policy = __policy::__create::<CopyStringCharactersClosure<String>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CopyStringCharactersClosure<String>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CopyStringCharactersClosure<String>>())
                    .cast::<CopyStringCharactersClosure<String>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_alloc_and_copy_string_characters_closure_2(
        &self,
        __f: Ptr<AllocAndCopyStringCharactersClosure<RawPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_alloc_and_copy_string_characters_closure);
        self.m().__policy = __policy::__create::<AllocAndCopyStringCharactersClosure<RawPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<AllocAndCopyStringCharactersClosure<RawPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AllocAndCopyStringCharactersClosure<RawPtrT>>())
                    .cast::<AllocAndCopyStringCharactersClosure<RawPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_alloc_and_copy_string_characters_closure(
        &self,
        __f: Ptr<AllocAndCopyStringCharactersClosure<String>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_alloc_and_copy_string_characters_closure_2);
        self.m().__policy = __policy::__create::<AllocAndCopyStringCharactersClosure<String>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<AllocAndCopyStringCharactersClosure<String>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AllocAndCopyStringCharactersClosure<String>>())
                    .cast::<AllocAndCopyStringCharactersClosure<String>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure_2(&self, __f: Ptr<FastCloneJSObjectClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fast_clone_js_object_closure);
        self.m().__policy = __policy::__create_fast_clone_js_object_closure();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<FastCloneJSObjectClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FastCloneJSObjectClosure>()).cast::<FastCloneJSObjectClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure(&self, __f: Ptr<FastCloneJSObjectClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fast_clone_js_object_closure_2);
        self.m().__policy = __policy::__create::<FastCloneJSObjectClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<FastCloneJSObjectClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FastCloneJSObjectClosure>()).cast::<FastCloneJSObjectClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_lookup_linear_closure_2(&self, __f: Ptr<LookupLinearClosure<TransitionArray>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_lookup_linear_closure_2);
        self.m().__policy = __policy::__create::<LookupLinearClosure<TransitionArray>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<LookupLinearClosure<TransitionArray>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LookupLinearClosure<TransitionArray>>())
                    .cast::<LookupLinearClosure<TransitionArray>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_lookup_linear_closure(&self, __f: Ptr<LookupLinearClosure<DescriptorArray>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_lookup_linear_closure);
        self.m().__policy = __policy::__create::<LookupLinearClosure<DescriptorArray>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<LookupLinearClosure<DescriptorArray>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<LookupLinearClosure<DescriptorArray>>())
                    .cast::<LookupLinearClosure<DescriptorArray>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_fast_array_for_each_closure_2(
        &self,
        __f: Ptr<BuildFastArrayForEachClosure<Smi>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_build_fast_array_for_each_closure_2);
        self.m().__policy = __policy::__create::<BuildFastArrayForEachClosure<Smi>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BuildFastArrayForEachClosure<Smi>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BuildFastArrayForEachClosure<Smi>>())
                    .cast::<BuildFastArrayForEachClosure<Smi>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_fast_array_for_each_closure(
        &self,
        __f: Ptr<BuildFastArrayForEachClosure<IntPtrT>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_build_fast_array_for_each_closure);
        self.m().__policy = __policy::__create::<BuildFastArrayForEachClosure<IntPtrT>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<BuildFastArrayForEachClosure<IntPtrT>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BuildFastArrayForEachClosure<IntPtrT>>())
                    .cast::<BuildFastArrayForEachClosure<IntPtrT>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_range_closure(&self, __f: Ptr<CopyRangeClosureSmi>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_copy_range_closure_2);
        self.m().__policy = __policy::__create::<CopyRangeClosureSmi>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CopyRangeClosureSmi>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<CopyRangeClosureSmi>()).cast::<CopyRangeClosureSmi>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_range_closure_2(&self, __f: Ptr<CopyRangeClosureObject>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_copy_range_closure);
        self.m().__policy = __policy::__create::<CopyRangeClosureObject>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CopyRangeClosureObject>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CopyRangeClosureObject>()).cast::<CopyRangeClosureObject>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_265(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_109 {
    pub unsafe fn __call_func_plain_set_or_copy_data_properties_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_3<TNode<Object>>,
    ) {
        Self::__call_func_with_2_args_3::<
            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
            _,
            Ptr<function_3<TNode<Object>>>,
            _,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_set_or_copy_data_properties_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_3<TNode<Object>>,
    ) {
        Self::__call_func_with_2_args_3::<
            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
            _,
            Ptr<function_3<TNode<Object>>>,
            _,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_generate_clone_object_ic_slow_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Name>,
        p2: *mut function_3<TNode<Object>>,
    ) {
        Self::__call_func_with_2_args_3::<GenerateCloneObjectICSlowClosure, _, Ptr<function_3<TNode<Object>>>, _>(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn construct_from_set_or_copy_data_properties_closure(
        &self,
        __f: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_set_or_copy_data_properties_closure);
        self.m().__policy = __policy::__create::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>())
                    .cast::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_or_copy_data_properties_closure_2(
        &self,
        __f: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_set_or_copy_data_properties_closure_2);
        self.m().__policy = __policy::__create::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>())
                    .cast::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_clone_object_ic_slow_closure(
        &self,
        __f: Ptr<GenerateCloneObjectICSlowClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_clone_object_ic_slow_closure);
        self.m().__policy = __policy::__create::<GenerateCloneObjectICSlowClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateCloneObjectICSlowClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateCloneObjectICSlowClosure>())
                    .cast::<GenerateCloneObjectICSlowClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_266(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)> {
    pub unsafe fn __call_func_plain_find_key_index_for_insertion_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_2_args_2::<FindKeyIndexForInsertionClosure, _, Ptr<CodeAssemblerLabel>>(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
        )
    }

    pub unsafe fn __call_func_plain_find_key_index_for_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_2_args_3::<FindKeyIndexForKeyClosure, _, Ptr<CodeAssemblerLabel>, _>(
            Ptr::new(p0),
            *p1,
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn construct_from_find_key_index_for_insertion_closure(
        &self,
        __f: Ptr<FindKeyIndexForInsertionClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_key_index_for_insertion_closure);
        self.m().__policy = __policy::__create::<FindKeyIndexForInsertionClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<FindKeyIndexForInsertionClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindKeyIndexForInsertionClosure>())
                    .cast::<FindKeyIndexForInsertionClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_key_index_for_key_closure(&self, __f: Ptr<FindKeyIndexForKeyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_key_index_for_key_closure);
        self.m().__policy = __policy::__create::<FindKeyIndexForKeyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<FindKeyIndexForKeyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindKeyIndexForKeyClosure>()).cast::<FindKeyIndexForKeyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_270(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_112 {
    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_string_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_string_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_other_key_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    pub unsafe fn __call_func_plain_find_ordered_hash_table_entry_for_other_key_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
        p2: *mut CodeAssemblerLabel,
        p3: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_3_args_2::<
            FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>,
            _,
            Ptr<CodeAssemblerLabel>,
            Ptr<CodeAssemblerLabel>,
        >(Ptr::new(p0), *p1, Ptr::new(p2), Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_smi_key_closure_2(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure_2);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>())
                    .cast::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_smi_key_closure(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_smi_key_closure);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>())
                    .cast::<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_string_key_closure_2(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_string_key_closure_2);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>())
                    .cast::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_string_key_closure(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_string_key_closure);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>())
                    .cast::<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>())
                    .cast::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure_2(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_heap_number_key_closure_2);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>())
                    .cast::<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_bigint_key_closure_2(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure_2);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>())
                    .cast::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_bigint_key_closure(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_bigint_key_closure);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>())
                    .cast::<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_other_key_closure_2(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_other_key_closure);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>())
                    .cast::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_find_ordered_hash_table_entry_for_other_key_closure(
        &self,
        __f: Ptr<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_find_ordered_hash_table_entry_for_other_key_closure_2);
        self.m().__policy = __policy::__create::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>())
                    .cast::<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_271(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_113 {
    pub unsafe fn __call_func_plain_transition_and_update_closure_ordered_hash_map(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashMap>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_transition_and_update_closure(
        &self,
        __f: Ptr<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_transition_and_update_closure_ordered_hash_map);
        self.m().__policy = __policy::__create::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>())
                    .cast::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_272(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_114 {
    pub unsafe fn __call_func_plain_transition_and_update_closure_ordered_hash_set(
        p0: *const __policy_storage,
        p1: *mut TNode<OrderedHashSet>,
        p2: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_2_args_2::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_transition_and_update_closure_2(
        &self,
        __f: Ptr<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_transition_and_update_closure_ordered_hash_set);
        self.m().__policy = __policy::__create::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>())
                    .cast::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_273(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> {
    pub unsafe fn __call_func_plain_generate_binary_op_and_try_patch_code_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_with_arg::<GenerateBinaryOpAndTryPatchCodeClosure, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_unary_op_and_try_patch_code_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_with_arg::<GenerateUnaryOpAndTryPatchCodeClosure, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_make_vector_slot_feedback_updater_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Smi>,
    ) {
        Self::__call_func_with_arg_2::<MakeVectorSlotFeedbackUpdaterClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_binary_op_and_try_patch_code_closure(
        &self,
        __f: Ptr<GenerateBinaryOpAndTryPatchCodeClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_binary_op_and_try_patch_code_closure);
        self.m().__policy = __policy::__create::<GenerateBinaryOpAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateBinaryOpAndTryPatchCodeClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateBinaryOpAndTryPatchCodeClosure>())
                    .cast::<GenerateBinaryOpAndTryPatchCodeClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_unary_op_and_try_patch_code_closure(
        &self,
        __f: Ptr<GenerateUnaryOpAndTryPatchCodeClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_unary_op_and_try_patch_code_closure);
        self.m().__policy = __policy::__create::<GenerateUnaryOpAndTryPatchCodeClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateUnaryOpAndTryPatchCodeClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateUnaryOpAndTryPatchCodeClosure>())
                    .cast::<GenerateUnaryOpAndTryPatchCodeClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_make_vector_slot_feedback_updater_closure(
        &self,
        __f: Ptr<MakeVectorSlotFeedbackUpdaterClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_make_vector_slot_feedback_updater_closure);
        self.m().__policy = __policy::__create::<MakeVectorSlotFeedbackUpdaterClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<MakeVectorSlotFeedbackUpdaterClosure>(),
                MakeVectorSlotFeedbackUpdaterClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MakeVectorSlotFeedbackUpdaterClosure>())
                    .cast::<MakeVectorSlotFeedbackUpdaterClosure>(),
                MakeVectorSlotFeedbackUpdaterClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_275(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_115 {
    pub unsafe fn __call_func_plain_generate_get_property_impl_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<IntPtrT>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_js_any_not_smi::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            *p4,
            *p5,
            Ptr::new(p6),
            Ptr::new(p7),
        )
    }

    pub unsafe fn __call_func_plain_generate_get_property_with_receiver_impl_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<IntPtrT>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_js_any_not_smi::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            *p4,
            *p5,
            Ptr::new(p6),
            Ptr::new(p7),
        )
    }

    #[inline]
    pub unsafe fn __call_func_has_property_closure(
        __buf: Ptr<__policy_storage>,
        __args: TNode<JSAnyNotSmi>,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<Map>,
        __args_4: TNode<Int32T>,
        __args_5: TNode<IntPtrT>,
        __args_6: Ptr<CodeAssemblerLabel>,
        __args_7: Ptr<CodeAssemblerLabel>,
    ) {
        let func = (*__buf.__large()).cast::<CodeStubAssemblerHasPropertyClosure>();
        __invoke_r_map(func, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
    }

    pub unsafe fn __call_func_plain_has_property_closure_int_ptr_t(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<IntPtrT>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_has_property_closure(Ptr::new(p0), *p1, *p2, *p3, *p4, *p5, Ptr::new(p6), Ptr::new(p7))
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_impl_closure(
        &self,
        __f: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_get_property_impl_closure_int_ptr_t);
        self.m().__policy = __policy::__create::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>())
                    .cast::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_with_receiver_impl_closure(
        &self,
        __f: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_get_property_with_receiver_impl_closure_int_ptr_t);
        self.m().__policy =
            __policy::__create::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(),
                )
                .cast::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_has_property_closure(&self, __f: Ptr<CodeStubAssemblerHasPropertyClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_has_property_closure_int_ptr_t);
        self.m().__policy = __policy::__create::<CodeStubAssemblerHasPropertyClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerHasPropertyClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerHasPropertyClosure>())
                    .cast::<CodeStubAssemblerHasPropertyClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_277(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_116 {
    pub unsafe fn __call_func_plain_generate_get_property_impl_closure_name(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<Name>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_js_any_not_smi::<GetPropertyAssemblerGenerateGetPropertyImplClosure>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            *p4,
            *p5,
            Ptr::new(p6),
            Ptr::new(p7),
        )
    }

    pub unsafe fn __call_func_plain_generate_get_property_with_receiver_impl_closure_name(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<Name>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_js_any_not_smi::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            *p4,
            *p5,
            Ptr::new(p6),
            Ptr::new(p7),
        )
    }

    pub unsafe fn __call_func_plain_has_property_closure_name(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAnyNotSmi>,
        p2: *mut TNode<JSAnyNotSmi>,
        p3: *mut TNode<Map>,
        p4: *mut TNode<Int32T>,
        p5: *mut TNode<Name>,
        p6: *mut CodeAssemblerLabel,
        p7: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_js_any_not_smi::<CodeStubAssemblerHasPropertyClosure_2>(
            Ptr::new(p0),
            *p1,
            *p2,
            *p3,
            *p4,
            *p5,
            Ptr::new(p6),
            Ptr::new(p7),
        )
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_impl_closure_2(
        &self,
        __f: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_get_property_impl_closure_name);
        self.m().__policy = __policy::__create::<GetPropertyAssemblerGenerateGetPropertyImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetPropertyAssemblerGenerateGetPropertyImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetPropertyAssemblerGenerateGetPropertyImplClosure>())
                    .cast::<GetPropertyAssemblerGenerateGetPropertyImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_get_property_with_receiver_impl_closure_2(
        &self,
        __f: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_get_property_with_receiver_impl_closure_name);
        self.m().__policy =
            __policy::__create::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(
                    size_of::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>(),
                )
                .cast::<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_has_property_closure_2(&self, __f: Ptr<CodeStubAssemblerHasPropertyClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_has_property_closure_name);
        self.m().__policy = __policy::__create::<CodeStubAssemblerHasPropertyClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeStubAssemblerHasPropertyClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeStubAssemblerHasPropertyClosure_2>())
                    .cast::<CodeStubAssemblerHasPropertyClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_278(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> {
    pub unsafe fn __call_func_plain_generate_array_prototype_push_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg_2::<GenerateArrayPrototypePushImplClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_wasm_string_to_lower_case_intl_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg::<GenerateWasmStringToLowerCaseIntlImplClosure, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_to_lower_case_intl_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg::<GenerateStringToLowerCaseIntlImplClosure, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_object_assign_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg_2::<GenerateObjectAssignImplClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_generate_string_from_char_code_impl_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg_2::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_generate_string_from_char_code_impl_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg_2::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_build_append_js_array_closure(p0: *const __policy_storage, p1: *mut TNode<JSAny>) {
        Self::__call_func_with_arg_2::<BuildAppendJSArrayClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_generate_array_prototype_push_impl_closure(
        &self,
        __f: Ptr<GenerateArrayPrototypePushImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_array_prototype_push_impl_closure);
        self.m().__policy = __policy::__create::<GenerateArrayPrototypePushImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateArrayPrototypePushImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateArrayPrototypePushImplClosure>())
                    .cast::<GenerateArrayPrototypePushImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_wasm_string_to_lower_case_intl_impl_closure(
        &self,
        __f: Ptr<GenerateWasmStringToLowerCaseIntlImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_wasm_string_to_lower_case_intl_impl_closure);
        self.m().__policy = __policy::__create::<GenerateWasmStringToLowerCaseIntlImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateWasmStringToLowerCaseIntlImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateWasmStringToLowerCaseIntlImplClosure>())
                    .cast::<GenerateWasmStringToLowerCaseIntlImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_to_lower_case_intl_impl_closure(
        &self,
        __f: Ptr<GenerateStringToLowerCaseIntlImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_to_lower_case_intl_impl_closure);
        self.m().__policy = __policy::__create::<GenerateStringToLowerCaseIntlImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateStringToLowerCaseIntlImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateStringToLowerCaseIntlImplClosure>())
                    .cast::<GenerateStringToLowerCaseIntlImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_object_assign_impl_closure(&self, __f: Ptr<GenerateObjectAssignImplClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_object_assign_impl_closure);
        self.m().__policy = __policy::__create::<GenerateObjectAssignImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<GenerateObjectAssignImplClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateObjectAssignImplClosure>())
                    .cast::<GenerateObjectAssignImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_from_char_code_impl_closure(
        &self,
        __f: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_from_char_code_impl_closure);
        self.m().__policy = __policy::__create::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>())
                    .cast::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_string_from_char_code_impl_closure_2(
        &self,
        __f: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_string_from_char_code_impl_closure_2);
        self.m().__policy = __policy::__create::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>())
                    .cast::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_append_js_array_closure(&self, __f: Ptr<BuildAppendJSArrayClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_build_append_js_array_closure);
        self.m().__policy = __policy::__create::<BuildAppendJSArrayClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<BuildAppendJSArrayClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<BuildAppendJSArrayClosure>()).cast::<BuildAppendJSArrayClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_279(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel)> {
    pub unsafe fn __call_func_plain_check_closure(
        p0: *const __policy_storage,
        p1: *mut CodeAssemblerLabel,
        p2: *mut CodeAssemblerLabel,
    ) {
        Self::__call_func_with_2_args_3::<CheckClosure, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn construct_from_check_closure(&self, __f: Ptr<CheckClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_check_closure);
        self.m().__policy = __policy::__create::<CheckClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CheckClosure>(), CheckClosure::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CheckClosure>()).cast::<CheckClosure>(),
                CheckClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_286(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    pub unsafe fn __call_func_plain_fn_code_assembler_state(p0: *const __policy_storage, p1: *mut CodeAssemblerState) {
        Self::__call_func_with_arg_fn_2::<Ptr<CodeAssemblerState>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_fn_11(&self, __f: Option<unsafe fn(*mut CodeAssemblerState)>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn_3::<CodeAssemblerState>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_code_assembler_state);
        self.m().__policy = __policy::__create::<Option<unsafe fn(*mut CodeAssemblerState)>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(*mut CodeAssemblerState)>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut CodeAssemblerState)>>())
                    .cast::<Option<unsafe fn(*mut CodeAssemblerState)>>(),
                __f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> {
    #[inline]
    pub unsafe fn new_copy_115(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_170(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut MetaTableAccessor)> {
    #[inline]
    pub unsafe fn new_copy_152(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_248(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashMap>> {
    #[inline]
    pub unsafe fn destroy_25(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashSet>> {
    #[inline]
    pub unsafe fn destroy_26(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_84 {
    #[inline]
    pub unsafe fn destroy_171(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<FeedbackVector>> {
    #[inline]
    pub unsafe fn destroy_175(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Float64T>> {
    #[inline]
    pub unsafe fn destroy_177(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSObject>> {
    #[inline]
    pub unsafe fn destroy_184(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSReceiver>> {
    #[inline]
    pub unsafe fn destroy_185(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint16T>> {
    #[inline]
    pub unsafe fn destroy_197(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_100 {
    #[inline]
    pub unsafe fn destroy_226(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_regexp_builtins_assembler_matches(
        &self,
        __args: Ptr<RegExpBuiltinsAssemblerMatches>,
        __args_2: bool,
        __args_3: Ptr<TNode<BoolT>>,
    ) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2, __args_3.raw());
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8)> {
    #[inline]
    pub unsafe fn destroy_252(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind(&self, __args: ElementsKind) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, i32, i32)> {
    #[inline]
    pub unsafe fn destroy_253(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind_i32(&self, __args: ElementsKind, __args_2: i32, __args_3: i32) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8, __args_2, __args_3);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, u8)> {
    #[inline]
    pub unsafe fn destroy_254(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_elements_kind_elements_kind(&self, __args: ElementsKind, __args_2: ElementsKind) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8, __args_2 as u8);
    }
}

impl __policy_func_110 {
    #[inline]
    pub unsafe fn destroy_267(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<UintPtrT>)> {
    #[inline]
    pub unsafe fn destroy_276(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl function<*const __policy_storage, *mut TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn construct_from_fast_clone_js_object_closure(&self, mut __f: FastCloneJSObjectClosure) {
        self.__f.construct_from_fast_clone_js_object_closure(__f.p());
    }
}

impl function_5<*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn construct_from_check_closure(&self, __f: Ptr<CheckClosure>) {
        self.__f.construct_from_check_closure(__f);
    }
}

impl function_26 {
    /// function invocation:
    #[inline]
    pub unsafe fn call_object(
        &self,
        __args: Ptr<ArrayBuiltinsAssembler>,
        mut __args_2: TNode<Object>,
        mut __args_3: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        self.__f.call_t_node(__args, __args_2.p(), __args_3.p())
    }
}

impl function_27 {
    #[inline]
    pub unsafe fn call(
        &self,
        mut __args: TNode<Smi>,
        __args_2: Ptr<TypedCodeAssemblerVariable<Smi>>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<TypedCodeAssemblerVariable<Float64T>>,
    ) -> TNode<Number> {
        self.__f.call_smi(__args.p(), __args_2, __args_3, __args_4)
    }
}

impl function_7<*const RegExpBuiltinsAssemblerMatches, bool, *mut TNode<BoolT>> {
    #[inline]
    pub unsafe fn call_regexp_builtins_assembler_matches(
        &self,
        __args: Ptr<RegExpBuiltinsAssemblerMatches>,
        __args_2: bool,
        mut __args_3: TNode<BoolT>,
    ) {
        self.__f.call_regexp_builtins_assembler_matches(__args, __args_2, __args_3.p());
    }
}

impl function_37 {
    #[inline]
    pub unsafe fn call_fn(
        &self,
        mut __args: TNode<NativeContext>,
        mut __args_2: TNode<JSPromise>,
        mut __args_3: TNode<JSReceiver>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        self.__f.call_move_move_2(__args.p(), __args_2.p(), __args_3.p(), __args_4);
    }
}

impl function_7<*mut TNode<Object>, *mut CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn call_object(
        &self,
        mut __args: TNode<Object>,
        __args_2: Ptr<CodeAssemblerLabel>,
        __args_3: Ptr<CodeAssemblerLabel>,
    ) {
        self.__f.call_with_3_args(__args.p(), __args_2, __args_3);
    }
}

impl rt::Destroy for function<*const __policy_storage, *const FlatSubject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const FlatSubject>) {
        function::<*const __policy_storage, *const FlatSubject>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut MetaTableAccessor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut MetaTableAccessor>) {
        function::<*const __policy_storage, *mut MetaTableAccessor>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut ArrayBuiltinsAssembler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut ArrayBuiltinsAssembler>) {
        function::<*const __policy_storage, *mut ArrayBuiltinsAssembler>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, u8>) {
        function::<*const __policy_storage, u8>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<Code>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<Code>>) {
        function::<*const __policy_storage, *mut TNode<Code>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<IntPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<IntPtrT>>) {
        function::<*const __policy_storage, *mut TNode<IntPtrT>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<RawPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<RawPtrT>>) {
        function::<*const __policy_storage, *mut TNode<RawPtrT>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<Smi>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<Smi>>) {
        function::<*const __policy_storage, *mut TNode<Smi>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<UintPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<UintPtrT>>) {
        function::<*const __policy_storage, *mut TNode<UintPtrT>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut TNode<JSAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut TNode<JSAny>>) {
        function::<*const __policy_storage, *mut TNode<JSAny>>::destroy(&*this)
    }
}
