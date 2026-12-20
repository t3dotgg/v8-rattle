// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::gen_::torque_generated::torque_border::{RunLazy_Lambda, RunLazy_Lazy_JSAny_Lambda};
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_fn_ref_T_88_8ddcf, __invoke_member_ref, __invoke_void_return_wrapper,
    __invoke_void_return_wrapper_V_Word32_0, __invoke_void_return_wrapper_void_1,
};
use crate::lib::__utility::pair::pair_TNode_JSFunction_3615;
use crate::lib::tuple::{tuple_V_Float64, tuple_V_Word32};
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_array_gen::{
    ArrayBuiltinsAssembler, ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda,
    ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda,
    CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda,
    SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda,
};
use crate::src::builtins::builtins_async_gen::{
    AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda, AsyncBuiltinsAssembler_Await_Lambda,
};
use crate::src::builtins::builtins_async_generator_gen::AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda;
use crate::src::builtins::builtins_async_iterator_gen::{
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181,
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182,
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50,
    AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda,
    AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda,
    AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda,
};
use crate::src::builtins::builtins_call_gen::{
    CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822,
    CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823,
    CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda,
    CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda,
    CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda,
    Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda,
    Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda,
    Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda,
};
use crate::src::builtins::builtins_collections_gen::{
    BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217,
    BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245,
    BaseCollectionsAssembler_AllocateJSCollection_Lambda_351, BaseCollectionsAssembler_AllocateJSCollection_Lambda_352,
    BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544,
    BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545,
    CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda,
    CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda, CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082,
    CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091,
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680,
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699,
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda,
    CollectionsBuiltinsAssembler_TableSet_Lambda_1764, CollectionsBuiltinsAssembler_TableSet_Lambda_1770,
    CollectionsBuiltinsAssembler_TableSet_Lambda_1777, CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda,
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815,
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821,
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829,
    SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053,
    SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060,
    SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda,
    WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda,
    WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda,
    WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda,
    WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda,
    WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda,
    WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda,
};
use crate::src::builtins::builtins_constructor_gen::{
    ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176,
    ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177,
    ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189,
    ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190,
    ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129,
    ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130,
    ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145,
    ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146,
    Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61,
    Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62,
    Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75,
    Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76,
    ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda,
    ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda,
    ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419,
    ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447,
};
use crate::src::builtins::builtins_conversion_gen::{
    ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda,
    ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda,
};
use crate::src::builtins::builtins_generator_gen::{
    ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda,
    SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254,
    SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272,
};
use crate::src::builtins::builtins_handler_gen::{
    HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda,
    HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda,
};
use crate::src::builtins::builtins_internal_gen::{
    DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113,
    DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116,
    GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573, GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590,
    GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632,
    GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647,
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128,
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137,
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda,
};
use crate::src::builtins::builtins_intl_gen::{
    IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda,
    StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda,
    StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda,
    WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda,
};
use crate::src::builtins::builtins_iterator_gen::{
    IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda, IteratorBuiltinsAssembler_Iterate_Lambda,
    IteratorBuiltinsAssembler_StringListFromIterable_Lambda,
};
use crate::src::builtins::builtins_microtask_queue_gen::{
    MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742,
    MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747,
};
use crate::src::builtins::builtins_number_gen::{
    AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280,
    AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281,
    AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266,
    AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267,
    AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309,
    AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310,
    AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295,
    AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296,
    AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda,
    Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda,
    Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda,
    BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda,
    BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda,
    BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda,
    BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda,
    BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda,
    BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda,
    BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda,
    BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda,
    BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda,
    DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda,
    Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda,
    Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda,
    Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda,
    Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda,
    Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda,
    Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda,
    Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda,
    ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda,
    Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda,
    Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda,
    GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda,
    GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda,
    LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda,
    LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda,
    ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda,
    Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda,
    Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda,
    MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda,
    Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda,
    Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda,
    ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda,
    ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda,
    ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda,
    ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda,
    ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda,
    ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda,
    ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda,
    ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda,
    ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda,
    StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda,
    StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda,
    StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda,
    SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda,
    Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda,
    Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda,
    internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1,
    internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c,
    internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b,
    internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc,
    internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750,
    internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0,
    internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad,
    internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c,
};
use crate::src::builtins::builtins_object_gen::{
    ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616,
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191,
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192,
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195,
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196,
};
use crate::src::builtins::builtins_proxy_gen::{
    ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490,
    ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491,
};
use crate::src::builtins::builtins_regexp_gen::{
    RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122, RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123,
    RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda,
    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309, RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310,
    RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda, RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549,
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550, RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554,
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555, RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378,
    RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382,
    RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439,
};
use crate::src::builtins::builtins_shadow_realm_gen::CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda;
use crate::src::builtins::builtins_string_gen::{
    StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124,
    StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125,
    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338, StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351,
    StringBuiltinsAssembler_StringEqual_Loop_Lambda, StringBuiltinsAssembler_StringToArray_Lambda_1577,
    StringBuiltinsAssembler_StringToArray_Lambda_1578, StringBuiltinsAssembler_StringToArray_Lambda_1602,
    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113,
    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159,
    StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523,
    StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531,
    StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304,
    StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308,
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665,
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669,
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687,
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688,
    internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233,
    internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b,
};
use crate::src::builtins::builtins_typed_array_gen::{
    TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda,
    TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda,
    TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda,
};
use crate::src::builtins::setup_builtins_internal::{
    CompileBytecodeHandler_Lambda, SetupIsolateDelegate_SetupBuiltinsInternal_Lambda,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments_ForEach_Lambda, CodeStubAssembler_AllocateArrayList_Lambda,
    CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21241,
    CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21279,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15513,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15551,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15518,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15545,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15556,
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15560,
    CodeStubAssembler_BranchIfSameValue_Lambda_18144, CodeStubAssembler_BranchIfSameValue_Lambda_18157,
    CodeStubAssembler_BranchIfSameValue_Lambda_18165, CodeStubAssembler_BuildAppendJSArray_Lambda,
    CodeStubAssembler_CallIteratorNext_Lambda, CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8022,
    CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8025, CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8043,
    CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8044, CodeStubAssembler_Check_Lambda_181,
    CodeStubAssembler_Check_Lambda_193, CodeStubAssembler_CopyElements_Lambda,
    CodeStubAssembler_CopyPropertyArrayValues_Lambda, CodeStubAssembler_CopyRange_Object_Lambda,
    CodeStubAssembler_CopyRange_Smi_Lambda, CodeStubAssembler_CopySwissNameDictionary_Lambda_21373,
    CodeStubAssembler_CopySwissNameDictionary_Lambda_21418, CodeStubAssembler_EmitElementStore_Lambda_14908,
    CodeStubAssembler_EmitElementStore_Lambda_14913, CodeStubAssembler_Equal_Lambda,
    CodeStubAssembler_FillPropertyArrayWithUndefined_Lambda, CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda,
    CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda_call_Lambda, CodeStubAssembler_ForOfNextHelper_Lambda,
    CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16933,
    CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16934,
    CodeStubAssembler_GenerateEqualAndTryPatchCode_Lambda, CodeStubAssembler_GenerateGreaterThanAndTryPatchCode_Lambda,
    CodeStubAssembler_GenerateGreaterThanOrEqualAndTryPatchCode_Lambda,
    CodeStubAssembler_GenerateLessThanAndTryPatchCode_Lambda,
    CodeStubAssembler_GenerateLessThanOrEqualAndTryPatchCode_Lambda,
    CodeStubAssembler_GenerateUnaryOpAndTryPatchCode_Lambda,
    CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3866,
    CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3867,
    CodeStubAssembler_GetResultValueForHole_Lambda_19065, CodeStubAssembler_GetResultValueForHole_Lambda_19066,
    CodeStubAssembler_HasProperty_Lambda_18254, CodeStubAssembler_HasProperty_Lambda_18263,
    CodeStubAssembler_InitializeFieldsWithRoot_Lambda, CodeStubAssembler_IsHeapNumberUint32_Lambda_9472,
    CodeStubAssembler_IsHeapNumberUint32_Lambda_9477, CodeStubAssembler_IsInteger_Lambda_9451,
    CodeStubAssembler_IsInteger_Lambda_9452, CodeStubAssembler_IsInteger_Lambda_call_Lambda_9455,
    CodeStubAssembler_IsInteger_Lambda_call_Lambda_9456, CodeStubAssembler_IsNotAnyHole_Lambda_9009,
    CodeStubAssembler_IsNotAnyHole_Lambda_9010, CodeStubAssembler_IsNumberArrayIndex_Lambda_9482,
    CodeStubAssembler_IsNumberArrayIndex_Lambda_9483, CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9408,
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9409,
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9413,
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9414,
    CodeStubAssembler_IsNumberPositive_Lambda_9393, CodeStubAssembler_IsNumberPositive_Lambda_9394,
    CodeStubAssembler_IsNumeric_Lambda_9361, CodeStubAssembler_IsNumeric_Lambda_9362,
    CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8493,
    CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8494, CodeStubAssembler_IsSafeInteger_Lambda_9420,
    CodeStubAssembler_IsSafeInteger_Lambda_9421, CodeStubAssembler_IsSafeInteger_Lambda_9441,
    CodeStubAssembler_IsSafeInteger_Lambda_9446, CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9424,
    CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9427, CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9163,
    CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9167, CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9144,
    CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9149, CodeStubAssembler_IsUniqueName_Lambda_9132,
    CodeStubAssembler_IsUniqueName_Lambda_9133, CodeStubAssembler_IsZeroOrContext_Lambda_4966,
    CodeStubAssembler_IsZeroOrContext_Lambda_4967, CodeStubAssembler_LoadFastProperties_Lambda_2517,
    CodeStubAssembler_LoadFastProperties_Lambda_2518, CodeStubAssembler_LoadMapBackPointer_Lambda_2717,
    CodeStubAssembler_LoadMapBackPointer_Lambda_2718, CodeStubAssembler_LoadSlowProperties_Lambda_2526,
    CodeStubAssembler_LoadSlowProperties_Lambda_2533,
    CodeStubAssembler_LoadSwissNameDictionaryNumberOfDeletedElements_Lambda,
    CodeStubAssembler_LoadSwissNameDictionaryNumberOfElements_Lambda, CodeStubAssembler_LookupLinear_Lambda,
    CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2668, CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2669,
    CodeStubAssembler_MoveElements_Lambda, CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11811,
    CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11812, CodeStubAssembler_RelationalComparison_Lambda,
    CodeStubAssembler_StoreFieldsNoWriteBarrier_Lambda,
    CodeStubAssembler_StoreSwissNameDictionaryEnumToEntryMapping_Lambda,
    CodeStubAssembler_SwissNameDictionaryIncreaseElementCountOrBailout_Lambda,
    CodeStubAssembler_SwissNameDictionaryUpdateCountsForDeletion_Lambda,
    CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2476,
    CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2477, CodeStubAssembler_TaggedIsCallable_Lambda_8541,
    CodeStubAssembler_TaggedIsCallable_Lambda_8542, CodeStubAssembler_TaggedIsCode_Lambda_8553,
    CodeStubAssembler_TaggedIsCode_Lambda_8554, CodeStubAssembler_ToLength_Inline_Lambda_10749,
    CodeStubAssembler_ToLength_Inline_Lambda_10750, CodeStubAssembler_ToNumber_Inline_Lambda_10361,
    CodeStubAssembler_ToNumber_Inline_Lambda_10362, CodeStubAssembler_ToNumber_Lambda,
    CodeStubAssembler_TransitionElementsKind_Lambda_15072, CodeStubAssembler_TransitionElementsKind_Lambda_15076,
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7610, CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7611,
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7691, CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7692,
    CodeStubAssembler_TryTaggedToFloat64_Lambda_7218, CodeStubAssembler_TryTaggedToFloat64_Lambda_7219,
    CodeStubAssembler_WordIsPowerOfTwo_Lambda_396, CodeStubAssembler_WordIsPowerOfTwo_Lambda_397, MetaTableAccessor,
    ScopeInfoContextLocalNamesOffset_Lambda_3787, ScopeInfoContextLocalNamesOffset_Lambda_3791,
    internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_7fe85,
    internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_b8f07,
};
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, RawPtrT, TNode, TNode_JSPrototype, TNode_Number,
    TNode_Union_FeedbackVector_Undefined, TNode_Union_Undefined_FeedbackVector, Uint16T, Uint32T, UintPtrT,
};
use crate::src::codegen::turboshaft_builtins_assembler::BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda;
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, CodeAssembler_CheckedNode_Number_1,
    TypedCodeAssemblerVariable,
};
use crate::src::compiler::turboshaft::assembler::{ResolveAll_be5b_Lambda, ResolveAll_cd98_Lambda};
use crate::src::compiler::turboshaft::index::{ConstOrV_Float64_f64, ConstOrV_Word32_u32, V, WordWithBits};
use crate::src::handles::handles::Handle;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda, AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119,
    AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121, AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123,
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939,
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941,
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943,
    AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196,
    AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198,
    AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186,
    AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188,
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249,
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251,
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253,
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240,
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242,
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244,
    AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229, AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231,
    AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233, AccessorAssembler_HandleLoadField_Lambda_617,
    AccessorAssembler_HandleLoadField_Lambda_618, AccessorAssembler_HandleLoadICProtoHandler_Lambda,
    AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074,
    AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085,
    AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444, AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445,
    AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033, AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064,
    AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203, AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204,
    AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205, AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843,
    AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844, AccessorAssembler_LoadIC_Field_Lambda_3606,
    AccessorAssembler_LoadIC_Field_Lambda_3607, ExitPoint_new_Lambda,
};
use crate::src::ic::binary_op_assembler::{
    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54,
    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55,
    BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda, BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889,
    BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913,
    BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945,
    BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951,
    BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925,
    BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933,
    BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869,
    BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877,
    BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834,
    BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858, BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
    BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda,
};
use crate::src::ic::keyed_store_generic::KeyedStoreGenericAssembler_StoreProperty_Lambda;
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImpl_Negate_Lambda_103, UnaryOpAssemblerImpl_Negate_Lambda_106,
    UnaryOpAssemblerImpl_Negate_Lambda_76, UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
};
use crate::src::interpreter::interpreter_assembler::{
    InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda, InterpreterAssembler_ctor_Lambda_59,
    InterpreterAssembler_ctor_Lambda_60,
};
use crate::src::interpreter::interpreter_generator::{
    GetNamedPropertyAssembler_GenerateImpl_Lambda_617, GetNamedPropertyAssembler_GenerateImpl_Lambda_620,
    GetNamedPropertyAssembler_GenerateImpl_Lambda_623,
    InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda,
    InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda,
    InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026,
    InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027,
    InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda,
    InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda,
    InterpreterJSCallAssembler_JSCallN_Lambda, InterpreterJSCallAssembler_JSCall_Lambda,
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196, InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201,
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205, InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSMapIterator, JSSetIterator};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, internal_Union_e13b5};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ff119(__args: *mut RunLazy_Lambda) -> TNode<Smi> {
    RunLazy_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_579fa(__args: *mut RunLazy_Lazy_JSAny_Lambda) -> TNode<JSAny> {
    RunLazy_Lazy_JSAny_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_eb38b(
    __args: *mut SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_6dd14(
    __args: *mut CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_UintPtrT(
    __args: *mut ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda,
    __args_2: TNode<UintPtrT>,
) {
    ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_33a99(
    __args: *mut ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda::call(
        __args,
        TNode::<Object>::new_T::<JSAny>(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_f5ff6(
    __args: *mut AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_703dc(
    __args: *mut AsyncBuiltinsAssembler_Await_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    AsyncBuiltinsAssembler_Await_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_3e7ec(
    __args: *mut AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1e521(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181,
) -> TNode<ReadOnly<Undefined>> {
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fbf65(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182,
) -> TNode<JSFunction> {
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_88_6e937(
    __args: *mut AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda,
    __args_2: TNode<JSReceiver>,
) -> TNode<Object> {
    AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda::call(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_bacb(
    __args: *mut AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: *mut CodeAssemblerLabel,
) {
    AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda::call(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0488(
    __args: *mut AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: *mut CodeAssemblerLabel,
) {
    AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda::call(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_88_faeb9(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50,
    __args_2: TNode<JSReceiver>,
) -> TNode<JSAny> {
    AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_096fb(
    __args: *mut Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d425f(
    __args: *mut Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d3121(
    __args: *mut Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5caca(
    __args: *mut CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e5158(
    __args: *mut CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda,
) -> TNode<JSAny> {
    CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_88a1b(
    __args: *mut CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5e84a(
    __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822,
) -> TNode<JSReceiver> {
    CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8e1ac(
    __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823,
) -> TNode<JSReceiver> {
    CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_51dd(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashMap>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda::<OrderedHashMap>::internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_61429(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ebca(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashSet>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda::<OrderedHashSet>::internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_97623(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_60ff(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashSet>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda::<OrderedHashSet>::internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_a10a6(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6694(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashMap>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda::<OrderedHashMap>::internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_0cdbc(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_21f7(
    __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSMapIterator, OrderedHashMap>,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda::<JSMapIterator, OrderedHashMap>::call(
        __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7d95(
    __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSSetIterator, OrderedHashSet>,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda::<JSSetIterator, OrderedHashSet>::call_TNode_OrderedHashSet(
        __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_303a8(
    __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1764,
) -> TNode<OrderedHashMap> {
    CollectionsBuiltinsAssembler_TableSet_Lambda_1764::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b43e(
    __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1770,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_TableSet_Lambda_1770::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e6fc(
    __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1777,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_TableSet_Lambda_1777::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_15efa(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815,
) -> TNode<OrderedHashMap> {
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_77f6(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8338(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4e7d9(
    __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053,
) -> TNode<OrderedHashSet> {
    SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1fb6(
    __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e08e2(
    __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082,
) -> TNode<OrderedHashSet> {
    CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a7e1(
    __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e4089(
    __args: *mut SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_d7342(
    __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217,
    __args_2: TNode<IntPtrT>,
) {
    BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_c28df(
    __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245,
    __args_2: TNode<IntPtrT>,
) {
    BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_13906(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680,
) -> TNode<OrderedHashMap> {
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a4c9(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_712c(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9b8f(
    __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
) {
    WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a9e3(
    __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
) {
    WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_38c0(
    __args: *mut WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_96894(
    __args: *mut WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_deae(
    __args: *mut WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_75743(
    __args: *mut WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fe39a(
    __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_351,
) -> TNode<JSObject> {
    BaseCollectionsAssembler_AllocateJSCollection_Lambda_351::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b40b5(
    __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_352,
) -> TNode<JSObject> {
    BaseCollectionsAssembler_AllocateJSCollection_Lambda_352::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cc696(
    __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544,
) -> TNode<ReadOnly<Undefined>> {
    BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3c894(
    __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545,
) -> TNode<Object> {
    BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_67799(
    __args: *mut CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_47d5(
    __args: *mut CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2ee92(
    __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129,
) -> TNode<Context> {
    ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_935b3(
    __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130,
) -> TNode<FeedbackVector> {
    ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9a4b6(
    __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145,
) -> TNode<Context> {
    ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7685a(
    __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146,
) -> TNode<FeedbackVector> {
    ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_478f2(
    __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176,
) -> TNode<Context> {
    ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ed1ca(
    __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177,
) -> TNode<FeedbackVector> {
    ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e1789(
    __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189,
) -> TNode<Context> {
    ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a95bf(
    __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190,
) -> TNode<FeedbackVector> {
    ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_57c73(
    __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419,
    __args_2: TNode<IntPtrT>,
) {
    ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_54298(
    __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447,
    __args_2: TNode<IntPtrT>,
) {
    ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_69844(
    __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61,
) -> TNode<Context> {
    Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a615a(
    __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62,
) -> TNode<FeedbackVector> {
    Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_cabc3(
    __args: *mut ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_bc239(
    __args: *mut ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f51c4(
    __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75,
) -> TNode<Context> {
    Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_da578(
    __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76,
) -> TNode<FeedbackVector> {
    Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1d99d(
    __args: *mut ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda,
) -> TNode<Context> {
    ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0b750(
    __args: *mut ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda,
) -> TNode<Context> {
    ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_ab168(
    __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254,
    __args_2: TNode<IntPtrT>,
) {
    SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_696c6(
    __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272,
    __args_2: TNode<IntPtrT>,
) {
    SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_0a21e(
    __args: *mut ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c9d3(
    __args: *mut HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda,
    __args_2: ElementsKind,
    __args_3: ElementsKind,
) {
    HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ElementsKind(
    __args: *mut HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda,
    __args_2: ElementsKind,
) {
    HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_aa95(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128::call(
        __args,
        __args_2,
        &mut rt::scoped(__Cr_function_7c2b3::<TNode<Object>>::__Cr_new_function_fn_ref_21cfd(__args_3)).0,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0e4a(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137::call(
        __args,
        __args_2,
        &mut rt::scoped(__Cr_function_7c2b3::<TNode<Object>>::__Cr_new_function_fn_ref_21cfd(__args_3)).0,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_450ba(
    __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113,
) -> TNode<Object> {
    DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_e3faf(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4d9e3(
    __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116,
) -> TNode<Object> {
    DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_add3(
    __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4560(
    __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_be29(
    __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d75a(
    __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_a4841(
    __args: *mut WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda::call(
        __args,
        TNode::<Object>::new_T::<JSAny>(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_cfcb6(
    __args: *mut StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_23403(
    __args: *mut IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_5c378(
    __args: *mut StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda::call(
        __args,
        TNode::<Object>::new_T::<JSAny>(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1dec0(
    __args: *mut IteratorBuiltinsAssembler_Iterate_Lambda,
) -> TNode<BoolT> {
    IteratorBuiltinsAssembler_Iterate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_5efcb(
    __args: *mut IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda,
    __args_2: TNode<Object>,
) {
    IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_b2baa(
    __args: *mut IteratorBuiltinsAssembler_StringListFromIterable_Lambda,
    __args_2: TNode<Object>,
) {
    IteratorBuiltinsAssembler_StringListFromIterable_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b4a8c(
    __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742,
) -> CodeAssembler_CheckedNode<Object, true> {
    MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5fba5(
    __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747,
) -> TNode<HeapObject> {
    MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b48d1(
    __args: *mut Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2da04(
    __args: *mut Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0f6c1(
    __args: *mut Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6364d(
    __args: *mut Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1df59(
    __args: *mut Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9d8d0(
    __args: *mut Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ce5b8(
    __args: *mut BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_29c84(
    __args: *mut BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_71e91(
    __args: *mut BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_643d2(
    __args: *mut ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8872f(
    __args: *mut ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0eca4(
    __args: *mut ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_713df(
    __args: *mut AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_bb98b(
    __args: *mut SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_15f2f(
    __args: *mut MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c5178(
    __args: *mut DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_887ab(
    __args: *mut ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8cfd4(
    __args: *mut ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_73c01(
    __args: *mut BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6055e(
    __args: *mut BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f1ffc(
    __args: *mut BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_38625(
    __args: *mut ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e27a1(
    __args: *mut ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a854f(
    __args: *mut ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9eed2(
    __args: *mut LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e8490(
    __args: *mut LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b285e(
    __args: *mut GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_14bd2(
    __args: *mut GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9c0e7(
    __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266,
) -> TNode<Context> {
    AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ce9d3(
    __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267,
) -> TNode<HeapObject> {
    AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7bcf(
    __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280,
) -> TNode<Context> {
    AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e04bc(
    __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281,
) -> TNode<FeedbackVector> {
    AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f9389(
    __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295,
) -> TNode<Context> {
    AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_aadf7(
    __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296,
) -> TNode<HeapObject> {
    AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d4b4a(
    __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309,
) -> TNode<Context> {
    AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8a27f(
    __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310,
) -> TNode<FeedbackVector> {
    AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9e17c(
    __args: *mut Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda,
) -> TNode<Context> {
    Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_686db(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b,
) -> TNode<FeedbackVector> {
    internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4312f(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc,
) -> TNode<Context> {
    internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_00103(
    __args: *mut Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_80416(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c,
) -> TNode<FeedbackVector> {
    internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7e888(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad,
) -> TNode<Context> {
    internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_53365(
    __args: *mut StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_443ea(
    __args: *mut StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_3631d(
    __args: *mut StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda::call(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_ba9ed(
    __args: *mut Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_dd107(
    __args: *mut Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda::call(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5f139(
    __args: *mut Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda,
) -> TNode<Context> {
    Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_adc14(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c,
) -> TNode<Context> {
    internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d7532(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1,
) -> TNode<FeedbackVector> {
    internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f3198(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750,
) -> TNode<Context> {
    internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_115aa(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0,
) -> TNode<FeedbackVector> {
    internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_54826(
    __args: *mut Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5c537(
    __args: *mut Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0de84(
    __args: *mut Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2998d(
    __args: *mut Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1590a(
    __args: *mut Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_447eb(
    __args: *mut Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ae4b0(
    __args: *mut BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_60984(
    __args: *mut BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_40cda(
    __args: *mut BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7254f(
    __args: *mut ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_61825(
    __args: *mut ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1ff86(
    __args: *mut ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f20ca(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191,
) -> TNode<ReadOnly<InternalizedString>> {
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_164d2(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192,
) -> TNode<String_> {
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3f0a9(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195,
) -> TNode<ReadOnly<InternalizedString>> {
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2005e(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196,
) -> TNode<ReadOnly<InternalizedString>> {
    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_958ca(
    __args: *mut ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616,
    __args_2: TNode<JSAny>,
) {
    ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616::call(__args, TNode::<Object>::new_T::<JSAny>(__args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7863(
    __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490,
) -> TNode<HeapObject> {
    ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_db822(
    __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491,
) -> TNode<HeapObject> {
    ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1adef(
    __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122,
) -> CodeAssembler_CheckedNode_Number_1 {
    RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_32717(
    __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123,
) -> TNode<Smi> {
    RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6b345(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549,
) -> TNode<ReadOnly<InternalizedString>> {
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_65eca(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550,
) -> TNode<String_> {
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c41d4(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554,
) -> TNode<ReadOnly<InternalizedString>> {
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2f25d(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555,
) -> TNode<String_> {
    RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_c6a86(
    __args: *mut RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_2c9dd(
    __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378,
    __args_2: TNode<IntPtrT>,
) {
    RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7677(
    __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382,
    __args_2: TNode<RawPtrT>,
    __args_3: TNode<Int32T>,
    __args_4: TNode<Int32T>,
) {
    RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a705(
    __args: *mut RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439,
    __args_2: TNode<RawPtrT>,
    __args_3: TNode<Int32T>,
    __args_4: TNode<Int32T>,
) {
    RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d787b(
    __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309,
) -> TNode<Smi> {
    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2f092(
    __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310,
) -> TNode<Smi> {
    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_a63ac(
    __args: *mut RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_72222(
    __args: *mut CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_ee172(
    __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113,
    __args_2: TNode<JSAny>,
) {
    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113::call(
        __args,
        TNode::<Object>::new_T::<JSAny>(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_87929(
    __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159,
    __args_2: TNode<JSAny>,
) {
    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159::call(
        __args,
        TNode::<Object>::new_T::<JSAny>(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_db3b1(
    __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124,
) -> TNode<IntPtrT> {
    StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_21f8b(
    __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125,
) -> TNode<IntPtrT> {
    StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0d0b6(
    __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304,
) {
    StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_5d4ca(
    __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308,
    __args_2: TNode<Object>,
) {
    StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a8c57(
    __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523,
) {
    StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_bc984(
    __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531,
    __args_2: TNode<Object>,
) {
    StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eaabc(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1577,
) -> TNode<Smi> {
    StringBuiltinsAssembler_StringToArray_Lambda_1577::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e32a0(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1578,
) -> TNode<Smi> {
    StringBuiltinsAssembler_StringToArray_Lambda_1578::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_750e6(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1602,
    __args_2: TNode<IntPtrT>,
) {
    StringBuiltinsAssembler_StringToArray_Lambda_1602::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6d35c(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665,
) {
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_8c8eb(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669,
    __args_2: TNode<Object>,
) {
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_df287(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687,
) -> TNode_Number {
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d3105(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688,
) -> TNode_Number {
    StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_692c8(
    __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338,
    __args_2: TNode<RawPtrT>,
) {
    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_c3605(
    __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351,
    __args_2: TNode<RawPtrT>,
) {
    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_26abc(
    __args: *mut StringBuiltinsAssembler_StringEqual_Loop_Lambda,
    __args_2: TNode<RawPtrT>,
) {
    StringBuiltinsAssembler_StringEqual_Loop_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_46251(
    __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233,
) -> TNode<ReadOnly<Map>> {
    internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_71220(
    __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b,
) -> TNode<ReadOnly<Map>> {
    internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_4a7e7(
    __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_943ff(
    __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_4a292(
    __args: *mut TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_69a6(__args: *mut CompileBytecodeHandler_Lambda, __args_2: *mut CodeAssemblerState) {
    CompileBytecodeHandler_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Builtin_Handle_Code(
    __args: *mut SetupIsolateDelegate_SetupBuiltinsInternal_Lambda,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    SetupIsolateDelegate_SetupBuiltinsInternal_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5dee8(
    __args: *mut CodeStubAssembler_ToNumber_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_ToNumber_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_82610(
    __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10361,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_ToNumber_Inline_Lambda_10361::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_31c29(
    __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10362,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_ToNumber_Inline_Lambda_10362::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_bbf89(
    __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10749,
) -> TNode<Smi> {
    CodeStubAssembler_ToLength_Inline_Lambda_10749::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_da104(
    __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10750,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_ToLength_Inline_Lambda_10750::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_4e154(
    __args: *mut CodeStubAssembler_LookupLinear_Lambda<TransitionArray>,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_LookupLinear_Lambda::<TransitionArray>::internal_call_TNode_IntPtrT_const_c3f8f(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_3539f(
    __args: *mut CodeStubAssembler_LookupLinear_Lambda<DescriptorArray>,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_LookupLinear_Lambda::<DescriptorArray>::internal_call_TNode_IntPtrT_const_0fd5e(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_14712(
    __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11811,
) -> TNode<Uint32T> {
    CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11811::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1cd95(
    __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11812,
) -> TNode<Uint32T> {
    CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11812::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_b418b(
    __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fb4af(
    __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda_call_Lambda,
) -> TNode<Object> {
    CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda_call_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_daf54(
    __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14908,
) -> TNode<UintPtrT> {
    CodeStubAssembler_EmitElementStore_Lambda_14908::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3b969(
    __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14913,
) -> TNode<UintPtrT> {
    CodeStubAssembler_EmitElementStore_Lambda_14913::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0806a(
    __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15072,
) -> TNode<IntPtrT> {
    CodeStubAssembler_TransitionElementsKind_Lambda_15072::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6dedd(
    __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15076,
) -> TNode<IntPtrT> {
    CodeStubAssembler_TransitionElementsKind_Lambda_15076::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_aee60(
    __args: *mut CodeStubAssembler_InitializeFieldsWithRoot_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_InitializeFieldsWithRoot_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f6820(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15513,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15513::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9f0d2(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15518,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15518::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f4773(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15545,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15545::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4dc4a(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15551,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15551::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2df84(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15556,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15556::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7a692(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15560,
) {
    CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15560::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a4a70(
    __args: *mut CodeStubAssembler_GenerateEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_GenerateEqualAndTryPatchCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c28de(
    __args: *mut CodeStubAssembler_GenerateLessThanAndTryPatchCode_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_GenerateLessThanAndTryPatchCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8b008(
    __args: *mut CodeStubAssembler_GenerateLessThanOrEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_GenerateLessThanOrEqualAndTryPatchCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_67210(
    __args: *mut CodeStubAssembler_GenerateGreaterThanAndTryPatchCode_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_GenerateGreaterThanAndTryPatchCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_60a1b(
    __args: *mut CodeStubAssembler_GenerateGreaterThanOrEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_GenerateGreaterThanOrEqualAndTryPatchCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_db926(
    __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16933,
) -> TNode<Context> {
    CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16933::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_5730a(
    __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16934,
    __args_2: TNode<Smi>,
) {
    CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16934::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_bcde9(
    __args: *mut CodeStubAssembler_GenerateUnaryOpAndTryPatchCode_Lambda,
    __args_2: TNode<Smi>,
) {
    CodeStubAssembler_GenerateUnaryOpAndTryPatchCode_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_94aef(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18144,
) {
    CodeStubAssembler_BranchIfSameValue_Lambda_18144::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2c7b4(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18157,
) {
    CodeStubAssembler_BranchIfSameValue_Lambda_18157::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8c4aa(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18165,
) {
    CodeStubAssembler_BranchIfSameValue_Lambda_18165::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c5ae(
    __args: *mut CodeStubAssembler_Check_Lambda_181,
    __args_2: *mut CodeAssemblerLabel,
    __args_3: *mut CodeAssemblerLabel,
) {
    CodeStubAssembler_Check_Lambda_181::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7acc(
    __args: *mut CodeStubAssembler_HasProperty_Lambda_18254,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    CodeStubAssembler_HasProperty_Lambda_18254::call(
        __args,
        TNode::<HeapObject>::new_T::<JSAnyNotSmi>(__args_2),
        TNode::<HeapObject>::new_T::<JSAnyNotSmi>(__args_3),
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e2bd(
    __args: *mut CodeStubAssembler_HasProperty_Lambda_18263,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    CodeStubAssembler_HasProperty_Lambda_18263::call(
        __args,
        TNode::<HeapObject>::new_T::<JSAnyNotSmi>(__args_2),
        TNode::<HeapObject>::new_T::<JSAnyNotSmi>(__args_3),
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_308c7(
    __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19065,
) -> TNode<ReadOnly<Undefined>> {
    CodeStubAssembler_GetResultValueForHole_Lambda_19065::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_439cb(
    __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19066,
) -> TNode<JSAny> {
    CodeStubAssembler_GetResultValueForHole_Lambda_19066::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9f1d8(
    __args: *mut CodeStubAssembler_CallIteratorNext_Lambda,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_CallIteratorNext_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7b7b5(
    __args: *mut CodeStubAssembler_ForOfNextHelper_Lambda,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_ForOfNextHelper_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a251(
    __args: *mut CodeStubAssembler_Check_Lambda_193,
    __args_2: *mut CodeAssemblerLabel,
    __args_3: *mut CodeAssemblerLabel,
) {
    CodeStubAssembler_Check_Lambda_193::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_2b449(
    __args: *mut CodeStubArguments_ForEach_Lambda,
    __args_2: TNode<RawPtrT>,
) {
    CodeStubArguments_ForEach_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_96093(
    __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfElements_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_LoadSwissNameDictionaryNumberOfElements_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_27840(
    __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfDeletedElements_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_LoadSwissNameDictionaryNumberOfDeletedElements_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_e742f(
    __args: *mut CodeStubAssembler_StoreSwissNameDictionaryEnumToEntryMapping_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_StoreSwissNameDictionaryEnumToEntryMapping_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_bc376(
    __args: *mut CodeStubAssembler_SwissNameDictionaryIncreaseElementCountOrBailout_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_SwissNameDictionaryIncreaseElementCountOrBailout_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_713cb(
    __args: *mut CodeStubAssembler_SwissNameDictionaryUpdateCountsForDeletion_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_SwissNameDictionaryUpdateCountsForDeletion_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_8074d(
    __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21241,
    __args_2: *mut MetaTableAccessor,
) {
    CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21241::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_a5932(
    __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21279,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21279::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_8a1a5(
    __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21373,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopySwissNameDictionary_Lambda_21373::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_e9d6c(
    __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21418,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopySwissNameDictionary_Lambda_21418::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_78afd(
    __args: *mut CodeStubAssembler_AllocateArrayList_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_AllocateArrayList_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d54c5(
    __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2476,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2476::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_34b65(
    __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2477,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2477::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_05e9d(
    __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2517,
) -> TNode<ReadOnly<FixedArray>> {
    CodeStubAssembler_LoadFastProperties_Lambda_2517::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9aca4(
    __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2518,
) -> CodeAssembler_CheckedNode<Object, true> {
    CodeStubAssembler_LoadFastProperties_Lambda_2518::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_906d3(
    __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2526,
) -> TNode<HeapObject> {
    CodeStubAssembler_LoadSlowProperties_Lambda_2526::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1a97c(
    __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2533,
) -> TNode<HeapObject> {
    CodeStubAssembler_LoadSlowProperties_Lambda_2533::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_31620(
    __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2668,
) -> TNode<IntPtrT> {
    CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2668::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cbd5a(
    __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2669,
) -> TNode<IntPtrT> {
    CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2669::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0be51(
    __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2717,
) -> TNode<HeapObject> {
    CodeStubAssembler_LoadMapBackPointer_Lambda_2717::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4b81f(
    __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2718,
) -> TNode<ReadOnly<Undefined>> {
    CodeStubAssembler_LoadMapBackPointer_Lambda_2718::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9fd43(
    __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3787,
) -> TNode<IntPtrT> {
    ScopeInfoContextLocalNamesOffset_Lambda_3787::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_99b8e(
    __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3791,
) -> TNode<IntPtrT> {
    ScopeInfoContextLocalNamesOffset_Lambda_3791::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_91cab(
    __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_7fe85,
) -> TNode<IntPtrT> {
    internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_7fe85::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_78e43(
    __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_b8f07,
) -> TNode<IntPtrT> {
    internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_b8f07::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9ffee(
    __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3866,
) -> TNode<ReadOnly<ContextCell>> {
    CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3866::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_12a58(
    __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3867,
) -> TNode<ReadOnly<Undefined>> {
    CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3867::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5f14c(
    __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_396,
) -> TNode<IntPtrT> {
    CodeStubAssembler_WordIsPowerOfTwo_Lambda_396::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5abc5(
    __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_397,
) -> TNode<IntPtrT> {
    CodeStubAssembler_WordIsPowerOfTwo_Lambda_397::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_55387(
    __args: *mut CodeStubAssembler_BuildAppendJSArray_Lambda,
    __args_2: TNode<JSAny>,
) {
    CodeStubAssembler_BuildAppendJSArray_Lambda::call(__args, TNode::<Object>::new_T::<JSAny>(__args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4d050(
    __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4966,
) -> TNode<BoolT> {
    CodeStubAssembler_IsZeroOrContext_Lambda_4966::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_46e7c(
    __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4967,
) -> TNode<BoolT> {
    CodeStubAssembler_IsZeroOrContext_Lambda_4967::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_eb85d(
    __args: *mut CodeStubAssembler_StoreFieldsNoWriteBarrier_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_StoreFieldsNoWriteBarrier_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1512(
    __args: *mut CodeStubAssembler_FillPropertyArrayWithUndefined_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_FillPropertyArrayWithUndefined_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_26b6(
    __args: *mut CodeStubAssembler_MoveElements_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_MoveElements_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8437(
    __args: *mut CodeStubAssembler_CopyElements_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopyElements_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_f7a0a(
    __args: *mut CodeStubAssembler_CopyRange_Object_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopyRange_Object_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_93cb8(
    __args: *mut CodeStubAssembler_CopyRange_Smi_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopyRange_Smi_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d711(
    __args: *mut CodeStubAssembler_CopyPropertyArrayValues_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_CopyPropertyArrayValues_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fac57(
    __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7218,
) -> TNode<Float64T> {
    CodeStubAssembler_TryTaggedToFloat64_Lambda_7218::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d5a21(
    __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7219,
) -> TNode<Float64T> {
    CodeStubAssembler_TryTaggedToFloat64_Lambda_7219::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fb435(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7610,
) -> TNode<Uint16T> {
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7610::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9cd2b(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7611,
) -> TNode<Uint16T> {
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7611::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_61057(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7691,
) -> TNode<Uint16T> {
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7691::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d0a3(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7692,
) -> TNode<Uint16T> {
    CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7692::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b62f9(
    __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8022,
) -> TNode<Int32T> {
    CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8022::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8bf4b(
    __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8025,
) -> TNode<Int32T> {
    CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8025::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ca075(
    __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8043,
) -> TNode<Float64T> {
    CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8043::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cf094(
    __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8044,
) -> TNode<Float64T> {
    CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8044::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0c07a(
    __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8493,
) -> TNode_JSPrototype {
    CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8493::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_908e5(
    __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8494,
) -> TNode<ReadOnly<Null>> {
    CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8494::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8d39a(
    __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8541,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedIsCallable_Lambda_8541::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_172f0(
    __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8542,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedIsCallable_Lambda_8542::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f2a51(
    __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8553,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedIsCode_Lambda_8553::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1ced4(
    __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8554,
) -> TNode<BoolT> {
    CodeStubAssembler_TaggedIsCode_Lambda_8554::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4885a(
    __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9009,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNotAnyHole_Lambda_9009::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_be5fa(
    __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9010,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNotAnyHole_Lambda_9010::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3dd6f(
    __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9132,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueName_Lambda_9132::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5ff11(
    __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9133,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueName_Lambda_9133::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cb946(
    __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9144,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9144::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3cbe7(
    __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9149,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9149::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b6a5e(
    __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9163,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9163::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9974e(
    __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9167,
) -> TNode<BoolT> {
    CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9167::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_87242(
    __args: *mut CodeStubAssembler_IsNumeric_Lambda_9361,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumeric_Lambda_9361::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d5d4e(
    __args: *mut CodeStubAssembler_IsNumeric_Lambda_9362,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumeric_Lambda_9362::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_53959(
    __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9393,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberPositive_Lambda_9393::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7bd02(
    __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9394,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberPositive_Lambda_9394::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5e357(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9408,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9408::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_209ee(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9409,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9409::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ea9c3(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9413,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9413::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ea669(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9414,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9414::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ace2d(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9420,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_9420::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_43758(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9421,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_9421::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ecf20(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9424,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9424::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_37495(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9427,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9427::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8dc10(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9441,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_9441::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dd7b9(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9446,
) -> TNode<BoolT> {
    CodeStubAssembler_IsSafeInteger_Lambda_9446::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b8218(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_9451,
) -> TNode<BoolT> {
    CodeStubAssembler_IsInteger_Lambda_9451::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_09dbb(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_9452,
) -> TNode<BoolT> {
    CodeStubAssembler_IsInteger_Lambda_9452::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b41dd(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9455,
) -> TNode<BoolT> {
    CodeStubAssembler_IsInteger_Lambda_call_Lambda_9455::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_669bf(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9456,
) -> TNode<BoolT> {
    CodeStubAssembler_IsInteger_Lambda_call_Lambda_9456::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0ceab(
    __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9472,
) -> TNode<BoolT> {
    CodeStubAssembler_IsHeapNumberUint32_Lambda_9472::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_bfb1a(
    __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9477,
) -> TNode<BoolT> {
    CodeStubAssembler_IsHeapNumberUint32_Lambda_9477::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e5e01(
    __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9482,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberArrayIndex_Lambda_9482::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fe5df(
    __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9483,
) -> TNode<BoolT> {
    CodeStubAssembler_IsNumberArrayIndex_Lambda_9483::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3e9a7(
    __args: *mut CodeStubAssembler_RelationalComparison_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_RelationalComparison_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5e841(
    __args: *mut CodeStubAssembler_Equal_Lambda,
) -> TNode<Context> {
    CodeStubAssembler_Equal_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_364bd(
    __args: *mut BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda,
) -> V<WordWithBits<32>> {
    BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ConstOrV_Float64_f64_ref(
    __args: *mut ResolveAll_be5b_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_be5b_Lambda::detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_a17ae(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ConstOrV_Word32_u32_ref(
    __args: *mut ResolveAll_cd98_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_cd98_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_4ab45(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c3ceb(
    __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074,
) -> TNode<Object> {
    AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1eddb(
    __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085,
) -> TNode<Object> {
    AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b8bf(
    __args: *mut AccessorAssembler_HandleLoadICProtoHandler_Lambda,
    __args_2: TNode<NameDictionary>,
    __args_3: TNode<IntPtrT>,
) {
    AccessorAssembler_HandleLoadICProtoHandler_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Code(
    __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033,
    __args_2: TNode<Code>,
) {
    AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f292(
    __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064,
    __args_2: TNode<NameDictionary>,
    __args_3: TNode<IntPtrT>,
) {
    AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6b8a1(
    __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444,
) -> TNode<JSObject> {
    AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d60bb(
    __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445,
) -> TNode<HeapObject> {
    AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_95cf3(
    __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3606,
) -> CodeAssembler_CheckedNode<Object, true> {
    AccessorAssembler_LoadIC_Field_Lambda_3606::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1556d(
    __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3607,
) -> TNode<HeapObject> {
    AccessorAssembler_LoadIC_Field_Lambda_3607::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_83c37(
    __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843,
) -> TNode<Context> {
    AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b6210(
    __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844,
) -> TNode<TaggedIndex> {
    AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_48ab0(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939,
) -> TNode<Context> {
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_38d16(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941,
) -> TNode<Object> {
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4cb5b(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ad322(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8c9cd(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121,
) -> TNode<Context> {
    AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cb4c2(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123,
) -> TNode<Name> {
    AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ca9f2(
    __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186,
) -> TNode<Object> {
    AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9b11a(
    __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_26ea3(
    __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196,
) -> TNode<Object> {
    AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c7da6(
    __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1966a(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229,
) -> TNode<Object> {
    AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eccea(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_54827(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233,
) -> TNode<FeedbackVector> {
    AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_04342(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240,
) -> TNode<Object> {
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4cd4c(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d67da(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244,
) -> TNode<FeedbackVector> {
    AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4cfc3(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249,
) -> TNode<Object> {
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3c7c6(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251,
) -> TNode<TaggedIndex> {
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9d111(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253,
) -> TNode<FeedbackVector> {
    AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_52de(
    __args: *mut AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda::call(
        __args,
        __args_2,
        &mut rt::scoped(__Cr_function_7c2b3::<TNode<Object>>::__Cr_new_function_fn_ref_21cfd(__args_3)).0,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2c900(
    __args: *mut AccessorAssembler_HandleLoadField_Lambda_617,
) -> TNode<JSObject> {
    AccessorAssembler_HandleLoadField_Lambda_617::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_971ce(
    __args: *mut AccessorAssembler_HandleLoadField_Lambda_618,
) -> TNode<HeapObject> {
    AccessorAssembler_HandleLoadField_Lambda_618::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_17905(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203,
) -> TNode<TaggedIndex> {
    AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_bbbc8(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204,
) -> TNode<Context> {
    AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ab09f(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205,
) -> TNode<Object> {
    AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_f6362(
    __args: *mut ExitPoint_new_Lambda,
    __args_2: TNode<Object>,
) {
    ExitPoint_new_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fcee1(
    __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54,
) -> TNode<BoolT> {
    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cfaf1(
    __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55,
) -> TNode<BoolT> {
    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6d7c(
    __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode_Number {
    BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c310(
    __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_36d9(
    __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode_Number {
    BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7c12(
    __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b6ed(
    __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4f7f(
    __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2d1a(
    __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode_Number {
    BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fb62(
    __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6d7f(
    __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<HeapNumber> {
    BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3443(
    __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dcfda(
    __args: *mut BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda,
) -> TNode<Context> {
    BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_91ce9(
    __args: *mut BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_9d028(
    __args: *mut BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_78d02(
    __args: *mut KeyedStoreGenericAssembler_StoreProperty_Lambda,
    __args_2: TNode<Object>,
) {
    KeyedStoreGenericAssembler_StoreProperty_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Float64T(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_103,
    __args_2: TNode<Float64T>,
) -> TNode<Float64T> {
    UnaryOpAssemblerImpl_Negate_Lambda_103::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4914(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_106,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> CodeAssembler_CheckedNode<Object, true> {
    UnaryOpAssemblerImpl_Negate_Lambda_106::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_bfb5(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_76,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode_Number {
    UnaryOpAssemblerImpl_Negate_Lambda_76::call(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_5a390(
    __args: *mut UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0989f(__args: *mut InterpreterAssembler_ctor_Lambda_59) {
    InterpreterAssembler_ctor_Lambda_59::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_973e3(__args: *mut InterpreterAssembler_ctor_Lambda_60) {
    InterpreterAssembler_ctor_Lambda_60::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4506d(
    __args: *mut InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda,
) -> CodeAssembler_CheckedNode<Object, true> {
    InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f0e53(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda,
) -> TNode<Context> {
    InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e0608(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026,
) -> TNode<Context> {
    InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_afa44(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027,
) -> TNode_Union_FeedbackVector_Undefined {
    InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_80c8f(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_47eb2(
    __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_27bc2(
    __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9d0b7(
    __args: *mut InterpreterJSCallAssembler_JSCall_Lambda,
) -> TNode<JSAny> {
    InterpreterJSCallAssembler_JSCall_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d166(
    __args: *mut InterpreterJSCallAssembler_JSCallN_Lambda,
) -> TNode<JSAny> {
    InterpreterJSCallAssembler_JSCallN_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_d772a(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196,
    __args_2: TNode<Object>,
) {
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a7e11(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201,
) -> TNode<TaggedIndex> {
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dbc54(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205,
) -> TNode<Context> {
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a4603(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207,
) -> TNode<Name> {
    InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7e954(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_617,
) -> TNode<TaggedIndex> {
    GetNamedPropertyAssembler_GenerateImpl_Lambda_617::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0cb54(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_620,
) -> CodeAssembler_CheckedNode<Object, true> {
    GetNamedPropertyAssembler_GenerateImpl_Lambda_620::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d70ef(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_623,
) -> TNode<Context> {
    GetNamedPropertyAssembler_GenerateImpl_Lambda_623::call(__args)
}

#[inline]
pub unsafe fn __invoke_function_fn_ref(__args: *mut __Cr_function_7c2b3<TNode<Name>>) -> TNode<Name> {
    __Cr_function_7c2b3::<TNode<Name>>::call(__args)
}

#[inline]
pub unsafe fn __invoke_member_ref_c6a0(
    __args: *mut rt::MemberFn,
    __args_2: *mut ArrayBuiltinsAssembler,
    __args_3: TNode<Object>,
    __args_4: TNode<UintPtrT>,
) -> TNode<JSAny> {
    (*__args).get::<unsafe fn(*mut ArrayBuiltinsAssembler, usize, usize) -> TNode<JSAny>, _>(__args_2)(
        (*__args).adjust(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
    )
}

impl __invoke_void_return_wrapper<TNode<OrderedHashMap>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_20820(
        __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1764,
    ) -> TNode<OrderedHashMap> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_303a8(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c3a49(
        __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815,
    ) -> TNode<OrderedHashMap> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_15efa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b762b(
        __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680,
    ) -> TNode<OrderedHashMap> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_13906(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<OrderedHashSet>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b46b0(
        __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053,
    ) -> TNode<OrderedHashSet> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4e7d9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_83fe5(
        __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082,
    ) -> TNode<OrderedHashSet> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e08e2(__args)
    }
}

impl __invoke_void_return_wrapper<pair_TNode_JSFunction_3615> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_f8ce9(
        __args: *mut AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda,
        __args_2: TNode<NativeContext>,
    ) -> pair_TNode_JSFunction_3615 {
        __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_f5ff6(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_2dc2e(
        __args: *mut AsyncBuiltinsAssembler_Await_Lambda,
        __args_2: TNode<NativeContext>,
    ) -> pair_TNode_JSFunction_3615 {
        __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_703dc(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_93a28(
        __args: *mut AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda,
        __args_2: TNode<NativeContext>,
    ) -> pair_TNode_JSFunction_3615 {
        __Cr___invoke_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_88_3e7ec(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<TNode<BoolT>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_26b2b(
        __args: *mut SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e4089(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ee38d(
        __args: *mut WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_96894(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_90dfe(
        __args: *mut WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_75743(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_40655(
        __args: *mut IteratorBuiltinsAssembler_Iterate_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1dec0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_9aa41(
        __args: *mut StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda,
        __args_2: TNode<HeapObject>,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_53365(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_70393(
        __args: *mut StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda,
        __args_2: TNode<HeapObject>,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_443ea(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_74902(
        __args: *mut StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda,
        __args_2: TNode<HeapObject>,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_3631d(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_ac88d(
        __args: *mut Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda,
        __args_2: TNode<HeapObject>,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_ba9ed(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_add8b(
        __args: *mut Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda,
        __args_2: TNode<HeapObject>,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_88_dd107(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ebbd7(
        __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2476,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d54c5(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_adaa8(
        __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2477,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_34b65(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_91c4d(
        __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4966,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4d050(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dd6b9(
        __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4967,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_46e7c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5f782(
        __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8541,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8d39a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3b52b(
        __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8542,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_172f0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a8bb1(
        __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8553,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f2a51(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_46cbc(
        __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8554,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1ced4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2fbe(
        __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9009,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4885a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d47ea(
        __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9010,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_be5fa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_af0c6(
        __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9132,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3dd6f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_108f2(
        __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9133,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5ff11(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_247f0(
        __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9144,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cb946(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e5c85(
        __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9149,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3cbe7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a35dc(
        __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9163,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b6a5e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dc82a(
        __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9167,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9974e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_49aa9(
        __args: *mut CodeStubAssembler_IsNumeric_Lambda_9361,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_87242(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5ab4d(
        __args: *mut CodeStubAssembler_IsNumeric_Lambda_9362,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d5d4e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_827d3(
        __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9393,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_53959(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ffaab(
        __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9394,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7bd02(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_98c04(
        __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9408,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5e357(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_269c0(
        __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9409,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_209ee(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_25353(
        __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9413,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ea9c3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2746(
        __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9414,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ea669(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_054b9(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9420,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ace2d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bedc0(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9421,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_43758(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e7547(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9424,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ecf20(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_89ee1(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9427,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_37495(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9d03e(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9441,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8dc10(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a390f(
        __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9446,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dd7b9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dd1b7(
        __args: *mut CodeStubAssembler_IsInteger_Lambda_9451,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b8218(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a4403(
        __args: *mut CodeStubAssembler_IsInteger_Lambda_9452,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_09dbb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e0178(
        __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9455,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b41dd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8b59d(
        __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9456,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_669bf(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_75517(
        __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9472,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0ceab(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f0f3a(
        __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9477,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_bfb1a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e37e6(
        __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9482,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e5e01(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_fcd80(
        __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9483,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fe5df(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_db744(
        __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fcee1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_576b9(
        __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cfaf1(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Context>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0e903(
        __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2ee92(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_356a0(
        __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9a4b6(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_90bb1(
        __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_478f2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dfda4(
        __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e1789(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6345d(
        __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_69844(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f25d8(
        __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f51c4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bfa14(
        __args: *mut ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1d99d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_faa5b(
        __args: *mut ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0b750(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_10142(
        __args: *mut Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b48d1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e8aeb(
        __args: *mut Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2da04(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a39d3(
        __args: *mut Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0f6c1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4dcb7(
        __args: *mut Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6364d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5504f(
        __args: *mut Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1df59(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3cdc5(
        __args: *mut Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9d8d0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6476f(
        __args: *mut BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ce5b8(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cf2c8(
        __args: *mut BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_29c84(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9f3a5(
        __args: *mut BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_71e91(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_87d87(
        __args: *mut ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_643d2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8fcdc(
        __args: *mut ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8872f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_418a7(
        __args: *mut ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0eca4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_46865(
        __args: *mut AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_713df(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d6663(
        __args: *mut SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_bb98b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_830f0(
        __args: *mut MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_15f2f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74928(
        __args: *mut DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c5178(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_985c6(
        __args: *mut ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_887ab(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2f394(
        __args: *mut ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8cfd4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a6949(
        __args: *mut BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_73c01(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f17a2(
        __args: *mut BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6055e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ea7cd(
        __args: *mut BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f1ffc(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1146d(
        __args: *mut ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_38625(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f8488(
        __args: *mut ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e27a1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0e47b(
        __args: *mut ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a854f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e3ea7(
        __args: *mut LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9eed2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_522a4(
        __args: *mut LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e8490(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a3b92(
        __args: *mut GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b285e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_588ed(
        __args: *mut GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_14bd2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4977f(
        __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9c0e7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_abf61(
        __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7bcf(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cbf24(
        __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f9389(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_70b77(
        __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d4b4a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_694e4(
        __args: *mut Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9e17c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3f50c(
        __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4312f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3f7d0(
        __args: *mut Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_00103(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4e845(
        __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7e888(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f5f08(
        __args: *mut Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5f139(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7f6d9(
        __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_adc14(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_13acb(
        __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f3198(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1501b(
        __args: *mut Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_54826(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4feec(
        __args: *mut Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5c537(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dc434(
        __args: *mut Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0de84(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8c7de(
        __args: *mut Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2998d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bbccc(
        __args: *mut Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1590a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0d065(
        __args: *mut Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_447eb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_96eb5(
        __args: *mut BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ae4b0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_533c9(
        __args: *mut BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_60984(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6965c(
        __args: *mut BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_40cda(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8c228(
        __args: *mut ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7254f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_93f6b(
        __args: *mut ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_61825(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_83a1b(
        __args: *mut ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1ff86(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c70dc(
        __args: *mut CodeStubAssembler_ToNumber_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5dee8(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2a98f(
        __args: *mut CodeStubAssembler_GenerateEqualAndTryPatchCode_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a4a70(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6abd6(
        __args: *mut CodeStubAssembler_GenerateLessThanAndTryPatchCode_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c28de(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d1b66(
        __args: *mut CodeStubAssembler_GenerateLessThanOrEqualAndTryPatchCode_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8b008(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_de94c(
        __args: *mut CodeStubAssembler_GenerateGreaterThanAndTryPatchCode_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_67210(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_54adc(
        __args: *mut CodeStubAssembler_GenerateGreaterThanOrEqualAndTryPatchCode_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_60a1b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0358e(
        __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16933,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_db926(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2472b(
        __args: *mut CodeStubAssembler_RelationalComparison_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3e9a7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7b4f0(
        __args: *mut CodeStubAssembler_Equal_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5e841(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_76967(
        __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_83c37(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f1464(
        __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_48ab0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6fa19(
        __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8c9cd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1f61b(
        __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_bbbc8(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c3437(
        __args: *mut BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dcfda(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_66986(
        __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f0e53(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_560e4(
        __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e0608(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_01254(
        __args: *mut InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_80c8f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d2f90(
        __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_47eb2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_33772(
        __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_27bc2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0f6fd(
        __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dbc54(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b78f9(
        __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_623,
    ) -> TNode<Context> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d70ef(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<FeedbackVector>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f0e93(
        __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233,
    ) -> TNode<FeedbackVector> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_54827(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c0cb8(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244,
    ) -> TNode<FeedbackVector> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d67da(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_06d4e(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253,
    ) -> TNode<FeedbackVector> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9d111(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Float64T>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_da64a(
        __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7218,
    ) -> TNode<Float64T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fac57(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_aa6f3(
        __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7219,
    ) -> TNode<Float64T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d5a21(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_705bd(
        __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8043,
    ) -> TNode<Float64T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ca075(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a21d9(
        __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8044,
    ) -> TNode<Float64T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cf094(__args)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_6063(
        __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858,
        __args_2: TNode<Float64T>,
        __args_3: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_c310(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_beea(
        __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877,
        __args_2: TNode<Float64T>,
        __args_3: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_7c12(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d043(
        __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913,
        __args_2: TNode<Float64T>,
        __args_3: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_4f7f(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7e21(
        __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933,
        __args_2: TNode<Float64T>,
        __args_3: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_fb62(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7015(
        __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951,
        __args_2: TNode<Float64T>,
        __args_3: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_3443(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_TNode_Float64T(
        __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_103,
        __args_2: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_TNode_Float64T(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d3b4a(
        __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742,
    ) -> TNode<HeapObject> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
            &mut __Cr___invoke_Lambda_ref_Lambda_ref_88_b4a8c(__args),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e42ce(
        __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5fba5(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_47804(
        __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ce9d3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6cbb9(
        __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_e04bc(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f428f(
        __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_aadf7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9dee4(
        __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_8a27f(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_da1ac(
        __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_686db(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_43a69(
        __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_80416(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c1a73(
        __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_d7532(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f65e5(
        __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_115aa(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b1776(
        __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7863(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_857a9(
        __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_db822(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_99ecc(
        __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2517,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<ReadOnly<FixedArray>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_05e9d(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_94925(
        __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2518,
    ) -> TNode<HeapObject> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
            &mut __Cr___invoke_Lambda_ref_Lambda_ref_88_9aca4(__args),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_35a52(
        __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2526,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_906d3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ec600(
        __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2533,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1a97c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eeedc(
        __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8493,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            __Cr___invoke_Lambda_ref_Lambda_ref_88_0c07a(__args),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_63216(
        __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8494,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<ReadOnly<Null>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_908e5(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_77f4e(
        __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<JSObject>(__Cr___invoke_Lambda_ref_Lambda_ref_88_6b8a1(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_46426(
        __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d60bb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d38c7(
        __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3606,
    ) -> TNode<HeapObject> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
            &mut __Cr___invoke_Lambda_ref_Lambda_ref_88_95cf3(__args),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5000e(
        __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3607,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1556d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e9f1d(
        __args: *mut AccessorAssembler_HandleLoadField_Lambda_617,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<JSObject>(__Cr___invoke_Lambda_ref_Lambda_ref_88_2c900(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_adb58(
        __args: *mut AccessorAssembler_HandleLoadField_Lambda_618,
    ) -> TNode<HeapObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_971ce(__args)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_64e1(
        __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_106,
        __args_2: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut __invoke_Lambda_ref_4914(
            __args, __args_2, __args_3,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_41c84(
        __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027,
    ) -> TNode<HeapObject> {
        TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            __Cr___invoke_Lambda_ref_Lambda_ref_88_afa44(__args),
        )
    }
}

impl __invoke_void_return_wrapper<TNode<Int32T>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a70cb(
        __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8022,
    ) -> TNode<Int32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b62f9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_37b3e(
        __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8025,
    ) -> TNode<Int32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8bf4b(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_deb35(
        __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_db3b1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8497e(
        __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_21f8b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_65a7e(
        __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15072,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0806a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f892f(
        __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15076,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6dedd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_59fd2(
        __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2668,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_31620(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_19c20(
        __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2669,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cbd5a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d4674(
        __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3787,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9fd43(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1218d(
        __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3791,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_99b8e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5dd6b(
        __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_7fe85,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_91cab(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2a4c6(
        __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_b8f07,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_78e43(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_49935(
        __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_396,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5f14c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_fb59a(
        __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_397,
    ) -> TNode<IntPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5abc5(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<JSObject>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_82c5b(
        __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_351,
    ) -> TNode<JSObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fe39a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c18e9(
        __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_352,
    ) -> TNode<JSObject> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b40b5(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<JSReceiver>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_587cc(
        __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822,
    ) -> TNode<JSReceiver> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5e84a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_61cfd(
        __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823,
    ) -> TNode<JSReceiver> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8e1ac(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Name>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e4545(
        __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123,
    ) -> TNode<Name> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cb4c2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_57b8d(
        __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207,
    ) -> TNode<Name> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a4603(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b2136(
        __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_620,
    ) -> TNode<Name> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_0cb54(
            __args,
        ))
    }
}

impl __invoke_void_return_wrapper<TNode<Object>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d958e(
        __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_1e521(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1bbf9(
        __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<JSFunction>(__Cr___invoke_Lambda_ref_Lambda_ref_88_fbf65(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_341_006ec(
        __args: *mut AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda,
        __args_2: TNode<JSReceiver>,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_88_6e937(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_341_cac74(
        __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50,
        __args_2: TNode<JSReceiver>,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<JSAny>(
            __Cr___invoke_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_88_faeb9(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_27e9d(
        __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_cc696(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c1598(
        __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3c894(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_29f44(
        __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_450ba(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7472b(
        __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4d9e3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f3edc(
        __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<InternalizedString>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_6b345(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_85248(
        __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<String_>(__Cr___invoke_Lambda_ref_Lambda_ref_88_65eca(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_82466(
        __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<InternalizedString>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_c41d4(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9b880(
        __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<String_>(__Cr___invoke_Lambda_ref_Lambda_ref_88_2f25d(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c35ae(
        __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Map>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_46251(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3a30a(
        __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Map>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_71220(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c1053(
        __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda_call_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fb4af(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f34d3(
        __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2717,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<HeapObject>(__Cr___invoke_Lambda_ref_Lambda_ref_88_0be51(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_385d3(
        __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2718,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_4b81f(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1af2c(
        __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3866,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<ContextCell>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_9ffee(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8a23d(
        __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3867,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_12a58(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_42990(
        __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c3ceb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a6981(
        __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1eddb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7b1b3(
        __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_38d16(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5f5af(
        __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ca9f2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ef257(
        __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_26ea3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9f4b5(
        __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1966a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_344f6(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_04342(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_fe1d5(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4cfc3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_34b44(
        __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ab09f(__args)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_215c(
        __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(__invoke_Lambda_ref_6d7c(
            __args, __args_2, __args_3, __args_4,
        ))
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_da3b(
        __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(__invoke_Lambda_ref_36d9(
            __args, __args_2, __args_3, __args_4,
        ))
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3284(
        __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        __invoke_Lambda_ref_b6ed(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e8db(
        __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(__invoke_Lambda_ref_2d1a(
            __args, __args_2, __args_3, __args_4,
        ))
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_354f(
        __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<HeapNumber>(__invoke_Lambda_ref_6d7f(__args, __args_2, __args_3, __args_4))
    }

    #[inline]
    pub unsafe fn __call_function_fn_ref(__args: *mut __Cr_function_7c2b3<TNode<Name>>) -> TNode<Object> {
        TNode::<Object>::new_T::<Name>(__invoke_function_fn_ref(__args))
    }
}

impl __invoke_void_return_wrapper<TNode<Smi>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_96b27(__args: *mut RunLazy_Lambda) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ff119(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_20659(
        __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122,
    ) -> TNode<Smi> {
        CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_1adef(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_055be(
        __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123,
    ) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_32717(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2aab4(
        __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309,
    ) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d787b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_91d04(
        __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310,
    ) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2f092(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4a5ab(
        __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1577,
    ) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_eaabc(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2b0ea(
        __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1578,
    ) -> TNode<Smi> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e32a0(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<String_>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d6ad8(
        __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191,
    ) -> TNode<String_> {
        TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_f20ca(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_71766(
        __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_164d2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8cf1a(
        __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195,
    ) -> TNode<String_> {
        TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_3f0a9(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5cd5f(
        __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196,
    ) -> TNode<String_> {
        TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_2005e(__args))
    }
}

impl __invoke_void_return_wrapper<TNode<TaggedIndex>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e1cb8(
        __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b6210(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9c57b(
        __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4cb5b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a9e31(
        __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ad322(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3bb59(
        __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9b11a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8ba6d(
        __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c7da6(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b81be(
        __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_eccea(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f7ff1(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4cd4c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_510a5(
        __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3c7c6(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_93c93(
        __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_17905(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_173aa(
        __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a7e11(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2a124(
        __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_617,
    ) -> TNode<TaggedIndex> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7e954(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Uint16T>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_19717(
        __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7610,
    ) -> TNode<Uint16T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fb435(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_20cdc(
        __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7611,
    ) -> TNode<Uint16T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9cd2b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_05e53(
        __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7691,
    ) -> TNode<Uint16T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_61057(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eec56(
        __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7692,
    ) -> TNode<Uint16T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5d0a3(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Uint32T>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_dbe0d(
        __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11811,
    ) -> TNode<Uint32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_14712(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9f805(
        __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11812,
    ) -> TNode<Uint32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1cd95(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3cb48(
        __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14908,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_daf54(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e875c(
        __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14913,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3b969(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<JSAny>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_14353(__args: *mut RunLazy_Lazy_JSAny_Lambda) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_579fa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3a36b(
        __args: *mut Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_096fb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4e17b(
        __args: *mut Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d425f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_88887(
        __args: *mut Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d3121(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cab7f(
        __args: *mut CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5caca(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_85d24(
        __args: *mut CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e5158(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_169ad(
        __args: *mut CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_88a1b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a7e6b(
        __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19065,
    ) -> TNode<JSAny> {
        TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_308c7(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_87655(
        __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19066,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_439cb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_de19d(
        __args: *mut CodeStubAssembler_CallIteratorNext_Lambda,
    ) -> TNode<JSAny> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_9f1d8(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_18437(
        __args: *mut CodeStubAssembler_ForOfNextHelper_Lambda,
    ) -> TNode<JSAny> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_7b7b5(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d508b(
        __args: *mut InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda,
    ) -> TNode<JSAny> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_4506d(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_18e1b(
        __args: *mut InterpreterJSCallAssembler_JSCall_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9d0b7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f8a5f(
        __args: *mut InterpreterJSCallAssembler_JSCallN_Lambda,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5d166(__args)
    }

    #[inline]
    pub unsafe fn __call_member_ref_8413(
        __args: *mut rt::MemberFn,
        __args_2: *mut ArrayBuiltinsAssembler,
        __args_3: TNode<Object>,
        __args_4: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        __invoke_member_ref_c6a0(__args, __args_2, __args_3, __args_4)
    }
}

impl __invoke_void_return_wrapper<TNode_Number> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_81e64(
        __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_df287(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74ce3(
        __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d3105(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_df39b(
        __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10361,
    ) -> TNode_Number {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_82610(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a3a1c(
        __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10362,
    ) -> TNode_Number {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_31c29(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_021b3(
        __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10749,
    ) -> TNode_Number {
        TNode_Number::new_T::<Smi>(__Cr___invoke_Lambda_ref_Lambda_ref_88_bbf89(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b1057(
        __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10750,
    ) -> TNode_Number {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Number(&mut __Cr___invoke_Lambda_ref_Lambda_ref_88_da104(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8eba(
        __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_76,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode_Number {
        __invoke_Lambda_ref_bfb5(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

impl __invoke_void_return_wrapper<TNode_Union_Undefined_FeedbackVector> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a11bb(
        __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_935b3(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b40a6(
        __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_7685a(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a484d(
        __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_ed1ca(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0bdb7(
        __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_a95bf(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_639ee(
        __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_a615a(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_37821(
        __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76,
    ) -> TNode_Union_Undefined_FeedbackVector {
        TNode_Union_Undefined_FeedbackVector::new_T::<FeedbackVector>(__Cr___invoke_Lambda_ref_Lambda_ref_88_da578(
            __args,
        ))
    }
}

impl __invoke_void_return_wrapper_V_Word32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ff25b(
        __args: *mut BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_364bd(__args)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_49bec(
        __args: *mut SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_eb38b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_97bc4(
        __args: *mut CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_6dd14(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_TNode_UintPtrT(
        __args: *mut ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda,
        __args_2: TNode<UintPtrT>,
    ) {
        __invoke_Lambda_ref_TNode_UintPtrT(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e21a5(
        __args: *mut ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_33a99(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3104(
        __args: *mut AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda,
        __args_2: TNode<NativeContext>,
        __args_3: TNode<JSPromise>,
        __args_4: TNode<JSReceiver>,
        __args_5: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_bacb(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_dcc4(
        __args: *mut AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda,
        __args_2: TNode<NativeContext>,
        __args_3: TNode<JSPromise>,
        __args_4: TNode<JSReceiver>,
        __args_5: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_0488(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0488(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashMap>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_51dd(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_57d6(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashSet>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_ebca(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f75d(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashSet>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_60ff(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1611(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashMap>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_6694(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8bbb(
        __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSMapIterator, OrderedHashMap>,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_21f7(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4162(
        __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSSetIterator, OrderedHashSet>,
        __args_2: TNode<OrderedHashSet>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_7d95(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e9e1(
        __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1770,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_b43e(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1622(
        __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1777,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_e6fc(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_bae8(
        __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_77f6(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_df7b(
        __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_8338(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f7e0(
        __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060,
        __args_2: TNode<OrderedHashSet>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_1fb6(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4d8d(
        __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091,
        __args_2: TNode<OrderedHashSet>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_a7e1(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_0161c(
        __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_d7342(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_b92bf(
        __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_c28df(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_afe7(
        __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_a4c9(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d277(
        __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709,
        __args_2: TNode<OrderedHashMap>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_712c(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_32df(
        __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_9b8f(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d0cf(
        __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_a9e3(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_da63(
        __args: *mut WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda,
        __args_2: TNode<EphemeronHashTable>,
        __args_3: TNode<IntPtrT>,
        __args_4: TNode<JSAny>,
    ) {
        __invoke_Lambda_ref_38c0(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3f0c(
        __args: *mut WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda,
        __args_2: TNode<EphemeronHashTable>,
        __args_3: TNode<IntPtrT>,
        __args_4: TNode<JSAny>,
    ) {
        __invoke_Lambda_ref_deae(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_546ea(
        __args: *mut CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_67799(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e58d(
        __args: *mut CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda,
        __args_2: TNode<OrderedHashSet>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_47d5(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_d42e4(
        __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_57c73(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_cd16d(
        __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_54298(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_9a7a2(
        __args: *mut ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_cabc3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_d82b6(
        __args: *mut ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_bc239(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_9ed6f(
        __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_ab168(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_c64d0(
        __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_696c6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_5feed(
        __args: *mut ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_0a21e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b841(
        __args: *mut HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda,
        __args_2: ElementsKind,
        __args_3: ElementsKind,
    ) {
        __invoke_Lambda_ref_c9d3(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ElementsKind(
        __args: *mut HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda,
        __args_2: ElementsKind,
    ) {
        __invoke_Lambda_ref_ElementsKind(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_dae4(
        __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128,
        __args_2: TNode<Name>,
        __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
    ) {
        __invoke_Lambda_ref_aa95(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f338(
        __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137,
        __args_2: TNode<Name>,
        __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
    ) {
        __invoke_Lambda_ref_0e4a(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_92bcd(
        __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_e3faf(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_910c(
        __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<Name>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_add3(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_37ca(
        __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<IntPtrT>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_4560(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0a3f(
        __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<Name>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_be29(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7ac1(
        __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<IntPtrT>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_d75a(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_2cdf3(
        __args: *mut WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_a4841(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e7338(
        __args: *mut StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_cfcb6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_4f4ca(
        __args: *mut IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_23403(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_52d58(
        __args: *mut StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_5c378(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_baa99(
        __args: *mut IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_5efcb(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_26f1e(
        __args: *mut IteratorBuiltinsAssembler_StringListFromIterable_Lambda,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_b2baa(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_3bde1(
        __args: *mut ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_958ca(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_41584(
        __args: *mut RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_c6a86(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_89ff6(
        __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_2c9dd(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c2ba(
        __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382,
        __args_2: TNode<RawPtrT>,
        __args_3: TNode<Int32T>,
        __args_4: TNode<Int32T>,
    ) {
        __invoke_Lambda_ref_7677(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5934(
        __args: *mut RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439,
        __args_2: TNode<RawPtrT>,
        __args_3: TNode<Int32T>,
        __args_4: TNode<Int32T>,
    ) {
        __invoke_Lambda_ref_a705(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_0a49a(
        __args: *mut RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_a63ac(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_ba47b(
        __args: *mut CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_72222(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_9fb46(
        __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_ee172(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_98f53(
        __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_87929(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_bca62(
        __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0d0b6(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_011a4(
        __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_5d4ca(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_13094(
        __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a8c57(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_e4512(
        __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_bc984(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_c25c8(
        __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1602,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_750e6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_7f365(
        __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6d35c(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_7ec53(
        __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_8c8eb(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_c3b07(
        __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338,
        __args_2: TNode<RawPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_692c8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_133ac(
        __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351,
        __args_2: TNode<RawPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_c3605(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_4070c(
        __args: *mut StringBuiltinsAssembler_StringEqual_Loop_Lambda,
        __args_2: TNode<RawPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_26abc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_34859(
        __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda,
        __args_2: ElementsKind,
        __args_3: i32,
        __args_4: i32,
    ) {
        __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_4a7e7(
            __args, __args_2, __args_3, __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_0f902(
        __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda,
        __args_2: ElementsKind,
        __args_3: i32,
        __args_4: i32,
    ) {
        __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_943ff(
            __args, __args_2, __args_3, __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_9e0c1(
        __args: *mut TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda,
        __args_2: ElementsKind,
        __args_3: i32,
        __args_4: i32,
    ) {
        __Cr___invoke_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_88_4a292(
            __args, __args_2, __args_3, __args_4,
        );
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_dcaf(
        __args: *mut CompileBytecodeHandler_Lambda,
        __args_2: *mut CodeAssemblerState,
    ) {
        __invoke_Lambda_ref_69a6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_62e97(
        __args: *mut SetupIsolateDelegate_SetupBuiltinsInternal_Lambda,
        __args_2: Builtin,
        __args_3: Handle<Code>,
    ) {
        __invoke_Lambda_ref_Builtin_Handle_Code(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_7b1ae(
        __args: *mut CodeStubAssembler_LookupLinear_Lambda<TransitionArray>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_4e154(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_137e5(
        __args: *mut CodeStubAssembler_LookupLinear_Lambda<DescriptorArray>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_3539f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_25ab5(
        __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_b418b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_6c6fd(
        __args: *mut CodeStubAssembler_InitializeFieldsWithRoot_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_aee60(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_01c3f(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15513,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f6820(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_b3fd2(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15518,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9f0d2(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_26694(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15545,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f4773(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_bb96c(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15551,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4dc4a(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_00050(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15556,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2df84(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_94a86(
        __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15560,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7a692(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_57e3b(
        __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16934,
        __args_2: TNode<Smi>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_5730a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_bc0b7(
        __args: *mut CodeStubAssembler_GenerateUnaryOpAndTryPatchCode_Lambda,
        __args_2: TNode<Smi>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_bcde9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e86bd(
        __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18144,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_94aef(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_204f7(
        __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18157,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2c7b4(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_27194(
        __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18165,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8c4aa(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_07de(
        __args: *mut CodeStubAssembler_Check_Lambda_181,
        __args_2: *mut CodeAssemblerLabel,
        __args_3: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_c5ae(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_fa8c(
        __args: *mut CodeStubAssembler_HasProperty_Lambda_18254,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<Name>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_7acc(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0d07(
        __args: *mut CodeStubAssembler_HasProperty_Lambda_18263,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<IntPtrT>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_e2bd(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_344f(
        __args: *mut CodeStubAssembler_Check_Lambda_193,
        __args_2: *mut CodeAssemblerLabel,
        __args_3: *mut CodeAssemblerLabel,
    ) {
        __invoke_Lambda_ref_a251(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_baf0f(
        __args: *mut CodeStubArguments_ForEach_Lambda,
        __args_2: TNode<RawPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_88_2b449(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_ea1aa(
        __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfElements_Lambda,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_96093(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_c53ca(
        __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfDeletedElements_Lambda,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_27840(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_5c9b4(
        __args: *mut CodeStubAssembler_StoreSwissNameDictionaryEnumToEntryMapping_Lambda,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_e742f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_2dd78(
        __args: *mut CodeStubAssembler_SwissNameDictionaryIncreaseElementCountOrBailout_Lambda,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_bc376(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_c3502(
        __args: *mut CodeStubAssembler_SwissNameDictionaryUpdateCountsForDeletion_Lambda,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_713cb(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_9f230(
        __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21241,
        __args_2: *mut MetaTableAccessor,
    ) {
        __Cr___invoke_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_88_8074d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_43a28(
        __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21279,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_a5932(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_48cbe(
        __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21373,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_8a1a5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_eca71(
        __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21418,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_e9d6c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_2c04c(
        __args: *mut CodeStubAssembler_AllocateArrayList_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_78afd(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_76d10(
        __args: *mut CodeStubAssembler_BuildAppendJSArray_Lambda,
        __args_2: TNode<JSAny>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_88_55387(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_bbd0c(
        __args: *mut CodeStubAssembler_StoreFieldsNoWriteBarrier_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_eb85d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_fe96(
        __args: *mut CodeStubAssembler_FillPropertyArrayWithUndefined_Lambda,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_1512(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f72f(
        __args: *mut CodeStubAssembler_MoveElements_Lambda,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_26b6(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_6d04(
        __args: *mut CodeStubAssembler_CopyElements_Lambda,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_8437(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_759d1(
        __args: *mut CodeStubAssembler_CopyRange_Object_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_f7a0a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_e54e7(
        __args: *mut CodeStubAssembler_CopyRange_Smi_Lambda,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_88_93cb8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b77a(
        __args: *mut CodeStubAssembler_CopyPropertyArrayValues_Lambda,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_d711(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_17f1(
        __args: *mut AccessorAssembler_HandleLoadICProtoHandler_Lambda,
        __args_2: TNode<NameDictionary>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_b8bf(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_TNode_Code(
        __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033,
        __args_2: TNode<Code>,
    ) {
        __invoke_Lambda_ref_TNode_Code(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_fbc4(
        __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064,
        __args_2: TNode<NameDictionary>,
        __args_3: TNode<IntPtrT>,
    ) {
        __invoke_Lambda_ref_f292(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2d25(
        __args: *mut AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda,
        __args_2: TNode<Name>,
        __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
    ) {
        __invoke_Lambda_ref_52de(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_dae22(
        __args: *mut ExitPoint_new_Lambda,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_f6362(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_ce319(
        __args: *mut BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda,
        __args_2: TNode<Smi>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_91ce9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_81d55(
        __args: *mut BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
        __args_2: TNode<Smi>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_9d028(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_e9a0a(
        __args: *mut KeyedStoreGenericAssembler_StoreProperty_Lambda,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_78d02(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_58de0(
        __args: *mut UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
        __args_2: TNode<Smi>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_88_5a390(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_814ba(__args: *mut InterpreterAssembler_ctor_Lambda_59) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0989f(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_2dbbc(__args: *mut InterpreterAssembler_ctor_Lambda_60) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_973e3(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_46437(
        __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196,
        __args_2: TNode<Object>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_88_d772a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_fn_ref_CodeAssemblerState_ptr(
        __args: Option<unsafe fn(*mut CodeAssemblerState)>,
        __args_2: *mut CodeAssemblerState,
    ) {
        __Cr___invoke_fn_ref_T_88_8ddcf::<CodeAssemblerState>(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_member_ref_58b3(__args: *mut rt::MemberFn, __args_2: *mut ArrayBuiltinsAssembler) {
        __invoke_member_ref::<ArrayBuiltinsAssembler>(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_0c5a(__args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1764) -> TNode<OrderedHashMap> {
    __invoke_void_return_wrapper::<TNode<OrderedHashMap>>::__Cr___call_Lambda_ref_Lambda_ref_341_20820(__args)
}

#[inline]
pub unsafe fn __invoke_r_aa74(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815,
) -> TNode<OrderedHashMap> {
    __invoke_void_return_wrapper::<TNode<OrderedHashMap>>::__Cr___call_Lambda_ref_Lambda_ref_341_c3a49(__args)
}

#[inline]
pub unsafe fn __invoke_r_a61b(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680,
) -> TNode<OrderedHashMap> {
    __invoke_void_return_wrapper::<TNode<OrderedHashMap>>::__Cr___call_Lambda_ref_Lambda_ref_341_b762b(__args)
}

#[inline]
pub unsafe fn __invoke_r_4d57(
    __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053,
) -> TNode<OrderedHashSet> {
    __invoke_void_return_wrapper::<TNode<OrderedHashSet>>::__Cr___call_Lambda_ref_Lambda_ref_341_b46b0(__args)
}

#[inline]
pub unsafe fn __invoke_r_47ed(
    __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082,
) -> TNode<OrderedHashSet> {
    __invoke_void_return_wrapper::<TNode<OrderedHashSet>>::__Cr___call_Lambda_ref_Lambda_ref_341_83fe5(__args)
}

#[inline]
pub unsafe fn __invoke_r_e7f2(
    __args: *mut AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    __invoke_void_return_wrapper::<pair_TNode_JSFunction_3615>::__Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_f8ce9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_57de(
    __args: *mut AsyncBuiltinsAssembler_Await_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    __invoke_void_return_wrapper::<pair_TNode_JSFunction_3615>::__Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_2dc2e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_e2f5(
    __args: *mut AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda,
    __args_2: TNode<NativeContext>,
) -> pair_TNode_JSFunction_3615 {
    __invoke_void_return_wrapper::<pair_TNode_JSFunction_3615>::__Cr___call_Lambda_ref_TNode_NativeContext_Lambda_ref_TNode_NativeContext_ref_341_93a28(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_4c0be(
    __args: *mut SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_26b2b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_04b92(
    __args: *mut WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_ee38d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_b944a(
    __args: *mut WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_90dfe(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_21e22(
    __args: *mut IteratorBuiltinsAssembler_Iterate_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_40655(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_BoolT_4c42(
    __args: *mut StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_9aa41(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_BoolT_b099(
    __args: *mut StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_70393(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_BoolT_5df2(
    __args: *mut StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_74902(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_BoolT_6ca1(
    __args: *mut Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_ac88d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_BoolT_5049(
    __args: *mut Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda,
    __args_2: TNode<HeapObject>,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_TNode_HeapObject_Lambda_ref_TNode_HeapObject_ref_341_add8b(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_a21ab(
    __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2476,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_ebbd7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_55b8c(
    __args: *mut CodeStubAssembler_TaggedDoesntHaveInstanceType_Lambda_2477,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_adaa8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_0b4a9(
    __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4966,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_91c4d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_75e84(
    __args: *mut CodeStubAssembler_IsZeroOrContext_Lambda_4967,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_dd6b9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_158c6(
    __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8541,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_5f782(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e785f(
    __args: *mut CodeStubAssembler_TaggedIsCallable_Lambda_8542,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_3b52b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_80e79(
    __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8553,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_a8bb1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_56ca8(
    __args: *mut CodeStubAssembler_TaggedIsCode_Lambda_8554,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_46cbc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_bb299(
    __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9009,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_c2fbe(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_c7c93(
    __args: *mut CodeStubAssembler_IsNotAnyHole_Lambda_9010,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_d47ea(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_a58ed(
    __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9132,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_af0c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_231f7(
    __args: *mut CodeStubAssembler_IsUniqueName_Lambda_9133,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_108f2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_25d36(
    __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9144,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_247f0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_27611(
    __args: *mut CodeStubAssembler_IsUniqueNameNoIndex_Lambda_9149,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_e5c85(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_01e10(
    __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9163,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_a35dc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_6e073(
    __args: *mut CodeStubAssembler_IsUniqueNameNoCachedIndex_Lambda_9167,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_dc82a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_4dfe0(
    __args: *mut CodeStubAssembler_IsNumeric_Lambda_9361,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_49aa9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_47859(
    __args: *mut CodeStubAssembler_IsNumeric_Lambda_9362,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_5ab4d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_79845(
    __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9393,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_827d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e0791(
    __args: *mut CodeStubAssembler_IsNumberPositive_Lambda_9394,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_ffaab(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_d139f(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9408,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_98c04(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_0baca(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_9409,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_269c0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_b13d8(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9413,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_25353(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_6e78e(
    __args: *mut CodeStubAssembler_IsNumberNonNegativeSafeInteger_Lambda_call_Lambda_9414,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_c2746(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_80415(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9420,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_054b9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_572fa(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9421,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_bedc0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_2f918(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9424,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_e7547(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e8183(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_call_Lambda_9427,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_89ee1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_8279b(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9441,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_9d03e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_d3be0(
    __args: *mut CodeStubAssembler_IsSafeInteger_Lambda_9446,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_a390f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_d7584(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_9451,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_dd1b7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_ff26f(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_9452,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_a4403(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e1df9(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9455,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_e0178(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_788c8(
    __args: *mut CodeStubAssembler_IsInteger_Lambda_call_Lambda_9456,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_8b59d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_6e62a(
    __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9472,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_75517(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_0331e(
    __args: *mut CodeStubAssembler_IsHeapNumberUint32_Lambda_9477,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_f0f3a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_b7d17(
    __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9482,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_e37e6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e04ca(
    __args: *mut CodeStubAssembler_IsNumberArrayIndex_Lambda_9483,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_fcd80(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_5bf0c(
    __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_db744(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_a149a(
    __args: *mut BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_576b9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_2cdb9(
    __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_0e903(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_ac491(
    __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_356a0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_bf907(
    __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_90bb1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_6fdeb(
    __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_dfda4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_c0d62(
    __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_6345d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_11a63(
    __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_f25d8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_22b08(
    __args: *mut ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_bfa14(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_58846(
    __args: *mut ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_faa5b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_ac527(
    __args: *mut Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_10142(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_8b4ee(
    __args: *mut Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_e8aeb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_cba2b(
    __args: *mut Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_a39d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_7beb1(
    __args: *mut Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_4dcb7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_382f1(
    __args: *mut Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_5504f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_cf1fa(
    __args: *mut Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_3cdc5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_47fb4(
    __args: *mut BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_6476f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_156d5(
    __args: *mut BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_cf2c8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_945d6(
    __args: *mut BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_9f3a5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_6cd53(
    __args: *mut ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_87d87(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_a0b4a(
    __args: *mut ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_8fcdc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_a0957(
    __args: *mut ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_418a7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_a747c(
    __args: *mut AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_46865(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_589ef(
    __args: *mut SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_d6663(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_faf37(
    __args: *mut MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_830f0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_0ac4c(
    __args: *mut DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_74928(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_9a00f(
    __args: *mut ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_985c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_9a624(
    __args: *mut ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_2f394(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_b6a4d(
    __args: *mut BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_a6949(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_cc26a(
    __args: *mut BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_f17a2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_c2ea1(
    __args: *mut BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_ea7cd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_5d614(
    __args: *mut ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_1146d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_7baf0(
    __args: *mut ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_f8488(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_85c3d(
    __args: *mut ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_0e47b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_92ff9(
    __args: *mut LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_e3ea7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_ba7bc(
    __args: *mut LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_522a4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_b7a9f(
    __args: *mut GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_a3b92(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_67b6f(
    __args: *mut GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_588ed(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_a3a3a(
    __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_4977f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_e35b9(
    __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_abf61(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_1d3a3(
    __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_cbf24(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_47f73(
    __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_70b77(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_49914(
    __args: *mut Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_694e4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_4717a(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_3f50c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_be7ef(
    __args: *mut Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_3f7d0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_50a13(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_4e845(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_e0b53(
    __args: *mut Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_f5f08(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_ad335(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_7f6d9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_277be(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_13acb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_2bcf0(
    __args: *mut Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_1501b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_57c5b(
    __args: *mut Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_4feec(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_9074d(
    __args: *mut Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_dc434(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_b0840(
    __args: *mut Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_8c7de(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_e4484(
    __args: *mut Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_bbccc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_2cbf6(
    __args: *mut Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_0d065(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_4611c(
    __args: *mut BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_96eb5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_d7f7d(
    __args: *mut BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_533c9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_8ba49(
    __args: *mut BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_6965c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_205b0(
    __args: *mut ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_8c228(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_2f6d8(
    __args: *mut ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_93f6b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_c66aa(
    __args: *mut ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_83a1b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_af913(
    __args: *mut CodeStubAssembler_ToNumber_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_c70dc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_25308(
    __args: *mut CodeStubAssembler_GenerateEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_2a98f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_da95b(
    __args: *mut CodeStubAssembler_GenerateLessThanAndTryPatchCode_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_6abd6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_a5dc0(
    __args: *mut CodeStubAssembler_GenerateLessThanOrEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_d1b66(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_36228(
    __args: *mut CodeStubAssembler_GenerateGreaterThanAndTryPatchCode_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_de94c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_df7d3(
    __args: *mut CodeStubAssembler_GenerateGreaterThanOrEqualAndTryPatchCode_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_54adc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_e3f6a(
    __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16933,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_0358e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_dd56c(
    __args: *mut CodeStubAssembler_RelationalComparison_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_2472b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_28e7c(
    __args: *mut CodeStubAssembler_Equal_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_7b4f0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_edafd(
    __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3843,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_76967(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_464a2(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4939,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_f1464(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_dd454(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5121,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_6fa19(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_696ad(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_204,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_1f61b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_573c7(
    __args: *mut BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_c3437(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_548f6(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_66986(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_75e8c(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_560e4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_f3df9(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_01254(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_faec5(
    __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_d2f90(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_4ec82(
    __args: *mut InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_33772(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_0b681(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_0f6fd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Context_Lambda_ref_Lambda_ref_355_bde18(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_623,
) -> TNode<Context> {
    __invoke_void_return_wrapper::<TNode<Context>>::__Cr___call_Lambda_ref_Lambda_ref_341_b78f9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_FeedbackVector_Lambda_ref_Lambda_ref_355_4a8ce(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5233,
) -> TNode<FeedbackVector> {
    __invoke_void_return_wrapper::<TNode<FeedbackVector>>::__Cr___call_Lambda_ref_Lambda_ref_341_f0e93(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_FeedbackVector_Lambda_ref_Lambda_ref_355_7a2fc(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5244,
) -> TNode<FeedbackVector> {
    __invoke_void_return_wrapper::<TNode<FeedbackVector>>::__Cr___call_Lambda_ref_Lambda_ref_341_c0cb8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_FeedbackVector_Lambda_ref_Lambda_ref_355_19382(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5253,
) -> TNode<FeedbackVector> {
    __invoke_void_return_wrapper::<TNode<FeedbackVector>>::__Cr___call_Lambda_ref_Lambda_ref_341_06d4e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Float64T_Lambda_ref_Lambda_ref_355_899a0(
    __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7218,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__Cr___call_Lambda_ref_Lambda_ref_341_da64a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Float64T_Lambda_ref_Lambda_ref_355_35aa4(
    __args: *mut CodeStubAssembler_TryTaggedToFloat64_Lambda_7219,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__Cr___call_Lambda_ref_Lambda_ref_341_aa6f3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Float64T_Lambda_ref_Lambda_ref_355_33e35(
    __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8043,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__Cr___call_Lambda_ref_Lambda_ref_341_705bd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Float64T_Lambda_ref_Lambda_ref_355_3ad7e(
    __args: *mut CodeStubAssembler_ChangeTaggedToFloat64_Lambda_8044,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__Cr___call_Lambda_ref_Lambda_ref_341_a21d9(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_f282(
    __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_6063(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_df89(
    __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_beea(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_b9b4(
    __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_d043(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_75c2(
    __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_7e21(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_ca25(
    __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951,
    __args_2: TNode<Float64T>,
    __args_3: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_7015(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_1de9(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_103,
    __args_2: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_Lambda_ref_TNode_Float64T(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_92e0d(
    __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_d3b4a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_e5da6(
    __args: *mut MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_e42ce(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_28a92(
    __args: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_47804(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_5611d(
    __args: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_6cbb9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_a0866(
    __args: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_f428f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_9d8de(
    __args: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_9dee4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_1b356(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_da1ac(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_c17d6(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_43a69(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_72df7(
    __args: *mut internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_c1a73(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_d4868(
    __args: *mut internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_f65e5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_c5ee0(
    __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_b1776(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_80742(
    __args: *mut ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_857a9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_76cd3(
    __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2517,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_99ecc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_6ec70(
    __args: *mut CodeStubAssembler_LoadFastProperties_Lambda_2518,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_94925(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_4965b(
    __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2526,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_35a52(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_4fa93(
    __args: *mut CodeStubAssembler_LoadSlowProperties_Lambda_2533,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_ec600(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_22bff(
    __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8493,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_eeedc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_f148a(
    __args: *mut CodeStubAssembler_IsPrototypeTypedArrayPrototype_Lambda_8494,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_63216(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_a2bad(
    __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2444,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_77f4e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_e95d2(
    __args: *mut AccessorAssembler_HandleStoreFieldAndReturn_Lambda_2445,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_46426(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_b4b43(
    __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3606,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_d38c7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_6541a(
    __args: *mut AccessorAssembler_LoadIC_Field_Lambda_3607,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_5000e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_71898(
    __args: *mut AccessorAssembler_HandleLoadField_Lambda_617,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_e9f1d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_fb1cf(
    __args: *mut AccessorAssembler_HandleLoadField_Lambda_618,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_adb58(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_HeapObject_4660(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_106,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_Lambda_ref_64e1(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_HeapObject_Lambda_ref_Lambda_ref_355_1018a(
    __args: *mut InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_41c84(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Int32T_Lambda_ref_Lambda_ref_355_abbcd(
    __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8022,
) -> TNode<Int32T> {
    __invoke_void_return_wrapper::<TNode<Int32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_a70cb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Int32T_Lambda_ref_Lambda_ref_355_f773d(
    __args: *mut CodeStubAssembler_ChangeTaggedNonSmiToInt32_Lambda_8025,
) -> TNode<Int32T> {
    __invoke_void_return_wrapper::<TNode<Int32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_37b3e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_ce187(
    __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_deb35(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_9ccd7(
    __args: *mut StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_8497e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_6e57c(
    __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15072,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_65a7e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_2d260(
    __args: *mut CodeStubAssembler_TransitionElementsKind_Lambda_15076,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_f892f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_ff8db(
    __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2668,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_59fd2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_91741(
    __args: *mut CodeStubAssembler_MapUsedInstanceSizeInWords_Lambda_2669,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_19c20(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_0ddf8(
    __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3787,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_d4674(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_f6f00(
    __args: *mut ScopeInfoContextLocalNamesOffset_Lambda_3791,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_1218d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_a1a48(
    __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_7fe85,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_5dd6b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_f4318(
    __args: *mut internal_CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3857_b8f07,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_2a4c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_df12e(
    __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_396,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_49935(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_IntPtrT_Lambda_ref_Lambda_ref_355_0f225(
    __args: *mut CodeStubAssembler_WordIsPowerOfTwo_Lambda_397,
) -> TNode<IntPtrT> {
    __invoke_void_return_wrapper::<TNode<IntPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_fb59a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSObject_Lambda_ref_Lambda_ref_355_7002e(
    __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_351,
) -> TNode<JSObject> {
    __invoke_void_return_wrapper::<TNode<JSObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_82c5b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSObject_Lambda_ref_Lambda_ref_355_1a4eb(
    __args: *mut BaseCollectionsAssembler_AllocateJSCollection_Lambda_352,
) -> TNode<JSObject> {
    __invoke_void_return_wrapper::<TNode<JSObject>>::__Cr___call_Lambda_ref_Lambda_ref_341_c18e9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSReceiver_Lambda_ref_Lambda_ref_355_a953f(
    __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822,
) -> TNode<JSReceiver> {
    __invoke_void_return_wrapper::<TNode<JSReceiver>>::__Cr___call_Lambda_ref_Lambda_ref_341_587cc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSReceiver_Lambda_ref_Lambda_ref_355_4c2a7(
    __args: *mut CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823,
) -> TNode<JSReceiver> {
    __invoke_void_return_wrapper::<TNode<JSReceiver>>::__Cr___call_Lambda_ref_Lambda_ref_341_61cfd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Name_Lambda_ref_Lambda_ref_355_a8d8c(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5123,
) -> TNode<Name> {
    __invoke_void_return_wrapper::<TNode<Name>>::__Cr___call_Lambda_ref_Lambda_ref_341_e4545(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Name_Lambda_ref_Lambda_ref_355_a6f83(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207,
) -> TNode<Name> {
    __invoke_void_return_wrapper::<TNode<Name>>::__Cr___call_Lambda_ref_Lambda_ref_341_57b8d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Name_Lambda_ref_Lambda_ref_355_d582a(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_620,
) -> TNode<Name> {
    __invoke_void_return_wrapper::<TNode<Name>>::__Cr___call_Lambda_ref_Lambda_ref_341_b2136(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f9aad(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_d958e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_a9c34(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_1bbf9(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_9caa(
    __args: *mut AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda,
    __args_2: TNode<JSReceiver>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_341_006ec(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_0d63(
    __args: *mut AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50,
    __args_2: TNode<JSReceiver>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_TNode_JSReceiver_Lambda_ref_TNode_JSReceiver_ref_341_cac74(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_46ccc(
    __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_27e9d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_45c0a(
    __args: *mut BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_c1598(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_13d10(
    __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_29f44(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_ee0a2(
    __args: *mut DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_7472b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_c21ce(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_f3edc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_d1a75(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_85248(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0d95c(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_82466(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_2b57a(
    __args: *mut RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_9b880(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_c8a38(
    __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_c35ae(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_209b1(
    __args: *mut internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_3a30a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_154ba(
    __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda_call_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_c1053(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_a7702(
    __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2717,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_f34d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_3b535(
    __args: *mut CodeStubAssembler_LoadMapBackPointer_Lambda_2718,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_385d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_d0029(
    __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3866,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_1af2c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0b52a(
    __args: *mut CodeStubAssembler_GetFunctionContextSlotInitialValue_Lambda_3867,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_8a23d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_028d8(
    __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1074,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_42990(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_d1975(
    __args: *mut AccessorAssembler_HandleLoadICSmiHandlerLoadNamedCase_Lambda_1085,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_a6981(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_1a865(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4941,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_7b1b3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_bb1a1(
    __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5186,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_5f5af(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_76bad(
    __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5196,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_ef257(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_2e964(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5229,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_9f4b5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_50d85(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5240,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_344f6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_5687b(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5249,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_fe1d5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_2c321(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_205,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_34b44(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_fc55(
    __args: *mut BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_Lambda_ref_215c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_b163(
    __args: *mut BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_Lambda_ref_da3b(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_b6fd(
    __args: *mut BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_Lambda_ref_3284(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_681f(
    __args: *mut BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_Lambda_ref_e8db(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_73d6(
    __args: *mut BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_Lambda_ref_354f(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Object_function_fn_ref(__args: *mut __Cr_function_7c2b3<TNode<Name>>) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__call_function_fn_ref(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_ab5e9(__args: *mut RunLazy_Lambda) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_96b27(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_36132(
    __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_20659(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_9a087(
    __args: *mut RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_055be(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_3e1a3(
    __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_2aab4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_0bc94(
    __args: *mut RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_91d04(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_5ca23(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1577,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_4a5ab(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Smi_Lambda_ref_Lambda_ref_355_9461d(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1578,
) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__Cr___call_Lambda_ref_Lambda_ref_341_2b0ea(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_d213f(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_d6ad8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_77b43(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_71766(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_f57f0(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_8cf1a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_9163e(
    __args: *mut ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_5cd5f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_a60f4(
    __args: *mut AccessorAssembler_LoadGlobalIC_TryHandlerCase_Lambda_3844,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_e1cb8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_b327b(
    __args: *mut AccessorAssembler_GenerateLoadICFieldBaseline_Lambda_4943,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_9c57b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_cc53d(
    __args: *mut AccessorAssembler_GenerateLoadGlobalIC_Lambda_5119,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_a9e31(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_b89c4(
    __args: *mut AccessorAssembler_GenerateLookupContextTrampoline_Lambda_5188,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_3bb59(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_2d8ac(
    __args: *mut AccessorAssembler_GenerateLookupContextBaseline_Lambda_5198,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_8ba6d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_baeb8(
    __args: *mut AccessorAssembler_GenerateLookupGlobalIC_Lambda_5231,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_b81be(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_3714c(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICTrampoline_Lambda_5242,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_f7ff1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_d30f8(
    __args: *mut AccessorAssembler_GenerateLookupGlobalICBaseline_Lambda_5251,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_510a5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_312a7(
    __args: *mut AccessorAssembler_LazyLoadICParameters_ctor_Lambda_203,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_93c93(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_f8e1f(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_173aa(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_TaggedIndex_Lambda_ref_Lambda_ref_355_bb2cb(
    __args: *mut GetNamedPropertyAssembler_GenerateImpl_Lambda_617,
) -> TNode<TaggedIndex> {
    __invoke_void_return_wrapper::<TNode<TaggedIndex>>::__Cr___call_Lambda_ref_Lambda_ref_341_2a124(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint16T_Lambda_ref_Lambda_ref_355_f2b9b(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7610,
) -> TNode<Uint16T> {
    __invoke_void_return_wrapper::<TNode<Uint16T>>::__Cr___call_Lambda_ref_Lambda_ref_341_19717(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint16T_Lambda_ref_Lambda_ref_355_06fa5(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7611,
) -> TNode<Uint16T> {
    __invoke_void_return_wrapper::<TNode<Uint16T>>::__Cr___call_Lambda_ref_Lambda_ref_341_20cdc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint16T_Lambda_ref_Lambda_ref_355_9a1a5(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7691,
) -> TNode<Uint16T> {
    __invoke_void_return_wrapper::<TNode<Uint16T>>::__Cr___call_Lambda_ref_Lambda_ref_341_05e53(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint16T_Lambda_ref_Lambda_ref_355_7ac24(
    __args: *mut CodeStubAssembler_TruncateFloat64ToFloat16_Lambda_7692,
) -> TNode<Uint16T> {
    __invoke_void_return_wrapper::<TNode<Uint16T>>::__Cr___call_Lambda_ref_Lambda_ref_341_eec56(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint32T_Lambda_ref_Lambda_ref_355_f90ad(
    __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11811,
) -> TNode<Uint32T> {
    __invoke_void_return_wrapper::<TNode<Uint32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_dbe0d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Uint32T_Lambda_ref_Lambda_ref_355_efb82(
    __args: *mut CodeStubAssembler_NumberOfEntries_TransitionArray_Lambda_11812,
) -> TNode<Uint32T> {
    __invoke_void_return_wrapper::<TNode<Uint32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_9f805(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_7f577(
    __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14908,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_3cb48(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_d1000(
    __args: *mut CodeStubAssembler_EmitElementStore_Lambda_14913,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_e875c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_60910(
    __args: *mut RunLazy_Lazy_JSAny_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_14353(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_2305d(
    __args: *mut Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_3a36b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_1766c(
    __args: *mut Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_4e17b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_29545(
    __args: *mut Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_88887(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_43bee(
    __args: *mut CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_cab7f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_a21ee(
    __args: *mut CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_85d24(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_2b7d7(
    __args: *mut CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_169ad(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_4d4fd(
    __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19065,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_a7e6b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_41297(
    __args: *mut CodeStubAssembler_GetResultValueForHole_Lambda_19066,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_87655(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_14acb(
    __args: *mut CodeStubAssembler_CallIteratorNext_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_de19d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_9fdbe(
    __args: *mut CodeStubAssembler_ForOfNextHelper_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_18437(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_35e76(
    __args: *mut InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_d508b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_3d06d(
    __args: *mut InterpreterJSCallAssembler_JSCall_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_18e1b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_JSAny_Lambda_ref_Lambda_ref_355_a5e1d(
    __args: *mut InterpreterJSCallAssembler_JSCallN_Lambda,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_Lambda_ref_341_f8a5f(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_JSAny_b2be(
    __args: *mut rt::MemberFn,
    __args_2: *mut ArrayBuiltinsAssembler,
    __args_3: TNode<Object>,
    __args_4: TNode<UintPtrT>,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__call_member_ref_8413(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_b0a6c(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_81e64(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_bcd7e(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_74ce3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_0a70b(
    __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10361,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_df39b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dfa33(
    __args: *mut CodeStubAssembler_ToNumber_Inline_Lambda_10362,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_a3a1c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_98c6b(
    __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10749,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_021b3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3e892(
    __args: *mut CodeStubAssembler_ToLength_Inline_Lambda_10750,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_b1057(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_3f83(
    __args: *mut UnaryOpAssemblerImpl_Negate_Lambda_76,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__call_Lambda_ref_8eba(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_r_58a1(
    __args: *mut ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_a11bb(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_1186(
    __args: *mut ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_b40a6(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_796c(
    __args: *mut ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_a484d(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_3602(
    __args: *mut ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_0bdb7(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_0c51(
    __args: *mut Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_639ee(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_c6a8(
    __args: *mut Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76,
) -> TNode_Union_Undefined_FeedbackVector {
    __invoke_void_return_wrapper::<TNode_Union_Undefined_FeedbackVector>::__Cr___call_Lambda_ref_Lambda_ref_341_37821(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_r_V_Word32_Lambda_ref(
    __args: *mut BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_ff25b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_51450(
    __args: *mut SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_49bec(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_08be7(
    __args: *mut CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_97bc4(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_TNode_UintPtrT(
    __args: *mut ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda,
    __args_2: TNode<UintPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_TNode_UintPtrT(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_4f3d1(
    __args: *mut ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e21a5(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_91d5(
    __args: *mut AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_3104(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ab73(
    __args: *mut AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_dcc4(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2858(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashMap>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0488(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5744(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashSet>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_57d6(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6c46(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashSet>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f75d(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fa55(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashMap>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1611(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f765(
    __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSMapIterator, OrderedHashMap>,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8bbb(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0f42(
    __args: *mut CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSSetIterator, OrderedHashSet>,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4162(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5848(
    __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1770,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_e9e1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b9ca(
    __args: *mut CollectionsBuiltinsAssembler_TableSet_Lambda_1777,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1622(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2351(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_bae8(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ec8c(
    __args: *mut MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_df7b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7e47(
    __args: *mut SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f7e0(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1c46(
    __args: *mut CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4d8d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_fe333(
    __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_0161c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_b744e(
    __args: *mut BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_b92bf(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ae6c(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_afe7(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1d32(
    __args: *mut CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709,
    __args_2: TNode<OrderedHashMap>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d277(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0b5f(
    __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_32df(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7f9c(
    __args: *mut WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d0cf(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cea0(
    __args: *mut WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_da63(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d353(
    __args: *mut WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda,
    __args_2: TNode<EphemeronHashTable>,
    __args_3: TNode<IntPtrT>,
    __args_4: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_3f0c(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_ae271(
    __args: *mut CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_546ea(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ff95(
    __args: *mut CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda,
    __args_2: TNode<OrderedHashSet>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_e58d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_e2b79(
    __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_d42e4(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_bf6d1(
    __args: *mut ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_cd16d(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_fc9fa(
    __args: *mut ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_9a7a2(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_66c26(
    __args: *mut ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_d82b6(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_034c5(
    __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_9ed6f(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_77197(
    __args: *mut SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_c64d0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_b7035(
    __args: *mut ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_5feed(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c5c1(
    __args: *mut HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda,
    __args_2: ElementsKind,
    __args_3: ElementsKind,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b841(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ElementsKind(
    __args: *mut HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda,
    __args_2: ElementsKind,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ElementsKind(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6b56(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_dae4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4a62(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f338(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_edef3(
    __args: *mut SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_92bcd(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b438(
    __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_910c(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f439(
    __args: *mut GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_37ca(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3157(
    __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0a3f(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4ee4(
    __args: *mut GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7ac1(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_9d3b9(
    __args: *mut WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_2cdf3(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_63933(
    __args: *mut StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e7338(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_24896(
    __args: *mut IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_4f4ca(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_cd156(
    __args: *mut StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_52d58(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_9b246(
    __args: *mut IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_baa99(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_cea64(
    __args: *mut IteratorBuiltinsAssembler_StringListFromIterable_Lambda,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_26f1e(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_9b999(
    __args: *mut ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_3bde1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_3ba6f(
    __args: *mut RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_41584(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_bc7af(
    __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_89ff6(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c037(
    __args: *mut RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382,
    __args_2: TNode<RawPtrT>,
    __args_3: TNode<Int32T>,
    __args_4: TNode<Int32T>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c2ba(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_bc85(
    __args: *mut RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439,
    __args_2: TNode<RawPtrT>,
    __args_3: TNode<Int32T>,
    __args_4: TNode<Int32T>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5934(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_4048a(
    __args: *mut RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_0a49a(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_3deb3(
    __args: *mut CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_ba47b(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_546b2(
    __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_9fb46(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_0e3c4(
    __args: *mut StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_98f53(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_1aa02(
    __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_bca62(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_aa49e(
    __args: *mut StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_011a4(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_efef2(
    __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_13094(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_003a9(
    __args: *mut StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_e4512(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_80cdf(
    __args: *mut StringBuiltinsAssembler_StringToArray_Lambda_1602,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_c25c8(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0ef4d(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_7f365(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_01e12(
    __args: *mut StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_7ec53(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_355_c0580(
    __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338,
    __args_2: TNode<RawPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_c3b07(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_355_72052(
    __args: *mut StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351,
    __args_2: TNode<RawPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_133ac(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_355_6c65e(
    __args: *mut StringBuiltinsAssembler_StringEqual_Loop_Lambda,
    __args_2: TNode<RawPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_4070c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_089e(
    __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_34859(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a79c(
    __args: *mut TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_0f902(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_56ca(
    __args: *mut TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda,
    __args_2: ElementsKind,
    __args_3: i32,
    __args_4: i32,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ElementsKind_i32_i32_Lambda_ref_ElementsKind_ref_i32_ref_i32_ref_349_9e0c1(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d81d(
    __args: *mut CompileBytecodeHandler_Lambda,
    __args_2: *mut CodeAssemblerState,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_dcaf(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ac45(
    __args: *mut SetupIsolateDelegate_SetupBuiltinsInternal_Lambda,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_62e97(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_6780a(
    __args: *mut CodeStubAssembler_LookupLinear_Lambda<TransitionArray>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_7b1ae(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_4d9f6(
    __args: *mut CodeStubAssembler_LookupLinear_Lambda<DescriptorArray>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_137e5(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_516f0(
    __args: *mut CodeStubAssembler_ForEachEnumerableOwnProperty_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_25ab5(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_7496d(
    __args: *mut CodeStubAssembler_InitializeFieldsWithRoot_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_6c6fd(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_e1584(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15513,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_01c3f(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_39dac(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15518,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_b3fd2(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4f447(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15545,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_26694(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_d6c01(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_15551,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_bb96c(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_9f2da(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15556,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_00050(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f51e9(
    __args: *mut CodeStubAssembler_BranchIfNumberRelationalComparison_Lambda_call_Lambda_15560,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_94a86(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_355_df057(
    __args: *mut CodeStubAssembler_GenerateBinaryOpAndTryPatchCode_Lambda_16934,
    __args_2: TNode<Smi>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_57e3b(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_355_9a0e2(
    __args: *mut CodeStubAssembler_GenerateUnaryOpAndTryPatchCode_Lambda,
    __args_2: TNode<Smi>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_bc0b7(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0f745(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18144,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e86bd(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0edae(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18157,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_204f7(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_510ec(
    __args: *mut CodeStubAssembler_BranchIfSameValue_Lambda_18165,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_27194(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0641(
    __args: *mut CodeStubAssembler_Check_Lambda_181,
    __args_2: *mut CodeAssemblerLabel,
    __args_3: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_07de(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8d6b(
    __args: *mut CodeStubAssembler_HasProperty_Lambda_18254,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<Name>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_fa8c(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5115(
    __args: *mut CodeStubAssembler_HasProperty_Lambda_18263,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<IntPtrT>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0d07(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1fc2(
    __args: *mut CodeStubAssembler_Check_Lambda_193,
    __args_2: *mut CodeAssemblerLabel,
    __args_3: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_344f(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_355_e330d(
    __args: *mut CodeStubArguments_ForEach_Lambda,
    __args_2: TNode<RawPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_RawPtrT_Lambda_ref_TNode_RawPtrT_ref_349_baf0f(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ce25(
    __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfElements_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_ea1aa(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2226(
    __args: *mut CodeStubAssembler_LoadSwissNameDictionaryNumberOfDeletedElements_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_c53ca(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3e17(
    __args: *mut CodeStubAssembler_StoreSwissNameDictionaryEnumToEntryMapping_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_5c9b4(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_09ce(
    __args: *mut CodeStubAssembler_SwissNameDictionaryIncreaseElementCountOrBailout_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_2dd78(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2efb(
    __args: *mut CodeStubAssembler_SwissNameDictionaryUpdateCountsForDeletion_Lambda,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_c3502(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5991(
    __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21241,
    __args_2: *mut MetaTableAccessor,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_MetaTableAccessor_ref_Lambda_ref_MetaTableAccessor_ref_349_9f230(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_e9b1e(
    __args: *mut CodeStubAssembler_AllocateSwissNameDictionaryWithCapacity_Lambda_21279,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_43a28(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_62511(
    __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21373,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_48cbe(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_1f6f3(
    __args: *mut CodeStubAssembler_CopySwissNameDictionary_Lambda_21418,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_eca71(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_73508(
    __args: *mut CodeStubAssembler_AllocateArrayList_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_2c04c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_355_05890(
    __args: *mut CodeStubAssembler_BuildAppendJSArray_Lambda,
    __args_2: TNode<JSAny>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_76d10(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_181e4(
    __args: *mut CodeStubAssembler_StoreFieldsNoWriteBarrier_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_bbd0c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9d9b(
    __args: *mut CodeStubAssembler_FillPropertyArrayWithUndefined_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_fe96(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fdb5(
    __args: *mut CodeStubAssembler_MoveElements_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f72f(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a311(
    __args: *mut CodeStubAssembler_CopyElements_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_6d04(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_a9cb0(
    __args: *mut CodeStubAssembler_CopyRange_Object_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_759d1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_355_8b517(
    __args: *mut CodeStubAssembler_CopyRange_Smi_Lambda,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_e54e7(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_42c2(
    __args: *mut CodeStubAssembler_CopyPropertyArrayValues_Lambda,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b77a(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cf3b(
    __args: *mut AccessorAssembler_HandleLoadICProtoHandler_Lambda,
    __args_2: TNode<NameDictionary>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_17f1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_TNode_Code(
    __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2033,
    __args_2: TNode<Code>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_TNode_Code(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_712b(
    __args: *mut AccessorAssembler_HandleStoreICProtoHandler_Lambda_2064,
    __args_2: TNode<NameDictionary>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_fbc4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fa7d(
    __args: *mut AccessorAssembler_GenerateCloneObjectIC_Slow_Lambda,
    __args_2: TNode<Name>,
    __args_3: *mut __Cr_function_7c2b3<TNode<Object>>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2d25(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_98bcd(
    __args: *mut ExitPoint_new_Lambda,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_dae22(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_355_f6e4e(
    __args: *mut BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_ce319(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_355_360c0(
    __args: *mut BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_81d55(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_21171(
    __args: *mut KeyedStoreGenericAssembler_StoreProperty_Lambda,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_e9a0a(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_355_89bdc(
    __args: *mut UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda,
    __args_2: TNode<Smi>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Smi_Lambda_ref_TNode_Smi_ref_349_58de0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_87770(__args: *mut InterpreterAssembler_ctor_Lambda_59) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_814ba(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_04dcb(__args: *mut InterpreterAssembler_ctor_Lambda_60) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_2dbbc(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_355_ac09f(
    __args: *mut InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_46437(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_fn_ref_9d47(
    __args: Option<unsafe fn(*mut CodeAssemblerState)>,
    __args_2: *mut CodeAssemblerState,
) {
    __invoke_void_return_wrapper_void_1::__call_fn_ref_CodeAssemblerState_ptr(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_member_ref_8ba5(__args: *mut rt::MemberFn, __args_2: *mut ArrayBuiltinsAssembler) {
    __invoke_void_return_wrapper_void_1::__call_member_ref_58b3(__args, __args_2);
}
